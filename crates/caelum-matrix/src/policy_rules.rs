// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Writing a moderation policy list (MSC2313, MSC3784): making a room for
//! one, and adding rules to it and taking them back. What lists do is in
//! [`crate::policies`].

use anyhow::{Context as _, Result, bail};
use caelum_core::{ConversationId, PolicyRule, PolicyRules, RoomEvent};
use matrix_sdk::Room;
use matrix_sdk::ruma::api::client::room::create_room;
use matrix_sdk::ruma::events::StateEventType;
use matrix_sdk::ruma::room::RoomType;
use matrix_sdk::ruma::serde::Raw;
use matrix_sdk::ruma::{RoomOrAliasId, ServerName, UserId};
use serde_json::json;

use crate::error::SdkResult as _;
use crate::permissions::current_levels;
use crate::policies::{self, Entity, Rules};
use crate::server::Server;
use crate::strangers::matches;

/// The longest state key a server takes, in bytes.
const LONGEST_KEY: usize = 255;

/// What to change about a list.
pub(crate) enum Change {
    Add(PolicyRule),
    /// Everything about someone or something.
    Remove(String),
}

/// What `entity`, which may be a pattern, is the name of, unless the rule
/// would make no sense.
fn read_entity(entity: &str) -> Result<Entity> {
    let pattern = entity.contains(['*', '?']);
    if entity.is_empty() || entity.contains(char::is_whitespace) {
        bail!("Write the address of a person or a room, or the name of a server.");
    }
    let (kind, valid) = match entity.chars().next() {
        Some('@') => (Entity::User, <&UserId>::try_from(entity).is_ok()),
        Some('!' | '#') => (Entity::Room, <&RoomOrAliasId>::try_from(entity).is_ok()),
        // One with a colon could be meant for people, whom it never fits.
        _ if pattern && entity.contains(':') => {
            bail!("“{entity}” fits no server. For people, start with @, such as @spam*:*.")
        }
        _ => (Entity::Server, <&ServerName>::try_from(entity).is_ok()),
    };
    if !valid && !pattern {
        bail!("“{entity}” is not the address of a person or a room, nor the name of a server.");
    }
    Ok(kind)
}

/// Turns down a rule that would ban the user themselves.
fn check_spares(kind: Entity, entity: &str, own: &UserId) -> Result<()> {
    match kind {
        Entity::User if matches(entity, own.as_str()) => bail!("“{entity}” would ban yourself."),
        Entity::Server if matches(entity, own.server_name().host()) => {
            bail!("“{entity}” would ban your own server.")
        }
        _ => Ok(()),
    }
}

/// The rule's event: its type, state key and content.
fn add(rules: &Rules, rule: &PolicyRule, own: &UserId) -> Result<Event> {
    let entity = rule.entity.trim();
    let kind = read_entity(entity)?;
    check_spares(kind, entity, own)?;
    let kind = match kind {
        Entity::User => "m.policy.rule.user",
        Entity::Server => "m.policy.rule.server",
        Entity::Room => "m.policy.rule.room",
    };
    // One there is about the same changes, also if older apps wrote it.
    let known = rules.events_about(entity);
    let known = known.iter().find(|(of, _)| of == kind).or(known.first());
    // A key that starts with an `@` would be for that person only to set.
    let key = known.map_or_else(|| format!("rule:{entity}"), |(_, key)| (*key).to_owned());
    if key.len() > LONGEST_KEY {
        bail!("“{entity}” is too long for a rule.");
    }
    let content = json!({
        "entity": entity,
        "recommendation": "m.ban",
        "reason": rule.reason.trim(),
    });
    Ok((kind.to_owned(), key, content))
}

/// An event's type, state key and content.
type Event = (String, String, serde_json::Value);

/// What to send for a change to `rules`.
fn events(rules: &Rules, change: &Change, own: &UserId) -> Result<Vec<Event>> {
    Ok(match change {
        Change::Add(rule) => vec![add(rules, rule, own)?],
        Change::Remove(entity) => {
            let known = rules.events_about(entity).into_iter();
            known
                .map(|(kind, key)| (kind, key.to_owned(), json!({})))
                .collect()
        }
    })
}

/// The rules as the UI lists them, by what they are about.
fn describe(rules: &Rules, can_change: bool) -> PolicyRules {
    let mut described: Vec<_> = rules
        .current()
        .map(|(_, rule)| PolicyRule {
            entity: rule.entity.clone(),
            reason: rule.reason.clone(),
        })
        .collect();
    described.sort_by(|a, b| a.entity.cmp(&b.entity));
    described.dedup_by(|a, b| a.entity == b.entity);
    PolicyRules {
        rules: described,
        can_change,
    }
}

async fn can_change(room: &Room) -> Result<bool> {
    let levels = current_levels(room).await?;
    let own = room.own_user_id();
    let kinds = [
        StateEventType::PolicyRuleUser,
        StateEventType::PolicyRuleServer,
        StateEventType::PolicyRuleRoom,
    ];
    let mut kinds = kinds.into_iter();
    Ok(kinds.all(|kind| levels.user_can_send_state(own, kind)))
}

impl Server {
    /// Tells the UI what the list in a room bans, after a change to it if
    /// there is one.
    pub(crate) async fn tell_policy_rules(
        &self,
        conversation: ConversationId,
        change: Option<Change>,
    ) -> Result<()> {
        let result = self.policy_rules(&conversation, change).await;
        self.events.send(RoomEvent::PolicyRules {
            conversation,
            result: result.map_err(|e| crate::error::plain(&e)),
        });
        Ok(())
    }

    async fn policy_rules(
        &self,
        conversation: &ConversationId,
        change: Option<Change>,
    ) -> Result<PolicyRules> {
        let room = self.room(conversation)?;
        // As the server has them, so that changes by others are not undone.
        let mut rules = policies::all_rules(&self.client, room.room_id())
            .await?
            .rules;
        if let Some(change) = change {
            for (kind, key, content) in events(&rules, &change, room.own_user_id())? {
                room.send_state_event_raw(&kind, &key, content.clone())
                    .await
                    .into_anyhow()
                    .context("changing the list")?;
                let sent = json!({ "type": kind, "state_key": key, "content": content });
                rules.learn(&sent.to_string());
            }
        }
        Ok(describe(&rules, can_change(&room).await?))
    }

    /// Creates a room for a list, which its creator alone writes to and
    /// invites people to, and has the user follow it.
    pub(crate) async fn create_policy_list(&self, name: &str) -> Result<()> {
        let mut request = self.new_room(name, &[])?;
        let mut kind = create_room::v3::CreationContent::new();
        kind.room_type = Some(RoomType::Policy);
        request.creation_content = Some(Raw::new(&kind)?);
        request.preset = Some(create_room::v3::RoomPreset::PrivateChat);
        // It has rules, not messages.
        let levels = json!({ "events_default": 50, "invite": 50 });
        request.power_level_content_override = Some(Raw::new(&levels)?.cast_unchecked());
        let room = self
            .client
            .create_room(request)
            .await
            .into_anyhow()
            .with_context(|| format!("creating {}", name.trim()))?;
        let id = room.room_id().to_string();
        self.events
            .send(RoomEvent::ConversationReady(ConversationId(id.clone())));
        policies::set_followed(&self.client, &id, &[], true).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::policies::tests::{ban, event};
    use matrix_sdk::ruma::user_id;

    fn rule(entity: &str, reason: &str) -> Change {
        Change::Add(PolicyRule {
            entity: entity.into(),
            reason: reason.into(),
        })
    }

    #[test]
    fn a_rule_goes_by_what_it_is_about() {
        let own = user_id!("@me:good.example");
        let kind = |entity: &str| {
            let sent = events(&Rules::default(), &rule(entity, ""), own).ok()?;
            Some(sent[0].0.trim_start_matches("m.policy.rule.").to_owned())
        };
        for (entity, is) in [
            ("@pest:bad.example", "user"),
            (" @spam*:* ", "user"),
            ("!r:bad.example", "room"),
            ("#r:bad.example", "room"),
            ("bad.example", "server"),
            ("*.bad.example", "server"),
        ] {
            assert_eq!(kind(entity).as_deref(), Some(is), "{entity}");
        }
        for not in ["", "@pest", "a pest", "#", "*:bad.example", "bad/example"] {
            assert_eq!(kind(not), None, "{not}");
        }
        // Nobody bans themselves by mistake.
        for own in ["@me:good.example", "@*", "*", "good.example", "*.example"] {
            assert_eq!(kind(own), None, "{own}");
        }
    }

    #[test]
    fn rules_are_added_changed_and_taken_back() {
        let own = user_id!("@me:good.example");
        let mut rules = Rules::default();
        let make = |rules: &mut Rules, change: Change| {
            let sent = events(rules, &change, own).unwrap();
            for (kind, key, content) in &sent {
                rules.learn(&event(kind, key, content.clone()));
            }
            sent.into_iter()
                .map(|(kind, key, _)| (kind, key))
                .collect::<Vec<_>>()
        };
        let pest = "@pest:bad.example";
        let sent = make(&mut rules, rule(pest, " spam "));
        let of = |kind: &str, key: &str| (kind.to_owned(), key.to_owned());
        assert_eq!(sent, [of("m.policy.rule.user", "rule:@pest:bad.example")]);
        assert_eq!(describe(&rules, true).rules[0].reason, "spam");

        // One an older app wrote is replaced, and all of it is taken back.
        rules.learn(&event("m.room.rule.server", "old", ban("bad.example", "")));
        let sent = make(&mut rules, rule("bad.example", "abuse"));
        assert_eq!(sent, [of("m.policy.rule.server", "old")]);
        let entities = |rules: &Rules| -> Vec<_> {
            let rules = describe(rules, true).rules.into_iter();
            rules.map(|rule| (rule.entity, rule.reason)).collect()
        };
        let pest_only = (pest.to_owned(), "spam".to_owned());
        assert_eq!(
            entities(&rules),
            [pest_only.clone(), ("bad.example".into(), "abuse".into())]
        );
        let sent = make(&mut rules, Change::Remove("bad.example".into()));
        assert_eq!(sent.len(), 2);
        assert_eq!(entities(&rules), [pest_only]);
        assert!(make(&mut rules, Change::Remove("bad.example".into())).is_empty());
    }
}
