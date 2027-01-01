// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! What each thing in a room takes: its power levels, and the servers that
//! may take part (`m.room.server_acl`), as a form for the UI to show. What
//! the user may not change shows as it is.

use std::collections::BTreeMap;
use std::time::Duration;

use anyhow::{Context as _, Result, anyhow, bail};
use caelum_core::{ConversationId, RoomEvent, SettingsField, SettingsForm, SettingsInput};
use matrix_sdk::ruma::api::client::state::get_state_event_for_key;
use matrix_sdk::ruma::events::room::power_levels::{RoomPowerLevels, RoomPowerLevelsEventContent};
use matrix_sdk::ruma::events::room::server_acl::RoomServerAclEventContent;
use matrix_sdk::ruma::events::{StateEventType, TimelineEventType};
use matrix_sdk::ruma::{Int, ServerName};
use matrix_sdk::{HttpError, Room};

use crate::error::SdkResult as _;
use crate::manage::power;
use crate::server::Server;

/// Something in a room that takes a level.
#[derive(Clone, Debug, PartialEq)]
enum Right {
    /// The level of people without one of their own.
    Newcomers,
    Messages,
    Invite,
    Kick,
    Ban,
    Redact,
    /// `@room` mentions.
    NotifyRoom,
    /// Sending events of these types, which are names of the same thing.
    /// Without a level of their own, they take what other messages do.
    Message(&'static [&'static str]),
    /// Changing this about the room.
    State(StateEventType),
    /// Changing anything about it that has no level of its own.
    OtherState,
}

/// Every right the form shows: its name there, and what people read.
fn rights() -> Vec<(&'static str, &'static str, Right)> {
    use StateEventType as S;
    vec![
        ("newcomers", "Level everyone starts with", Right::Newcomers),
        ("messages", "Send messages", Right::Messages),
        (
            "reactions",
            "React to messages",
            Right::Message(&["m.reaction"]),
        ),
        ("stickers", "Send stickers", Right::Message(&["m.sticker"])),
        (
            "polls",
            "Start polls",
            Right::Message(&["m.poll.start", "org.matrix.msc3381.poll.start"]),
        ),
        ("invite", "Invite people", Right::Invite),
        ("kick", "Remove people", Right::Kick),
        ("ban", "Ban people", Right::Ban),
        ("redact", "Delete others’ messages", Right::Redact),
        ("notify", "Notify everyone with @room", Right::NotifyRoom),
        ("name", "Change the name", Right::State(S::RoomName)),
        ("topic", "Change the topic", Right::State(S::RoomTopic)),
        ("avatar", "Change the picture", Right::State(S::RoomAvatar)),
        ("pins", "Pin messages", Right::State(S::RoomPinnedEvents)),
        (
            "live_location",
            "Share a live location",
            Right::State(S::BeaconInfo),
        ),
        ("calls", "Join calls", Right::State(S::CallMember)),
        (
            "addresses",
            "Change the addresses",
            Right::State(S::RoomCanonicalAlias),
        ),
        (
            "access",
            "Change who can join",
            Right::State(S::RoomJoinRules),
        ),
        (
            "history",
            "Change who can read the history",
            Right::State(S::RoomHistoryVisibility),
        ),
        (
            "encryption",
            "Turn on encryption",
            Right::State(S::RoomEncryption),
        ),
        (
            "servers",
            "Change which servers take part",
            Right::State(S::RoomServerAcl),
        ),
        (
            "upgrade",
            "Upgrade the room",
            Right::State(S::RoomTombstone),
        ),
        (
            "permissions",
            "Change permissions",
            Right::State(S::RoomPowerLevels),
        ),
        ("state", "Change anything else", Right::OtherState),
    ]
}

/// The levels of types that no right above is about, a line for each.
const TYPES: &str = "types";
const ALLOW: &str = "acl_allow";
const DENY: &str = "acl_deny";
const IP_LITERALS: &str = "acl_ip";

impl Right {
    fn get(&self, levels: &RoomPowerLevels) -> i64 {
        match self {
            Right::Newcomers => levels.users_default,
            Right::Messages => levels.events_default,
            Right::Invite => levels.invite,
            Right::Kick => levels.kick,
            Right::Ban => levels.ban,
            Right::Redact => levels.redact,
            Right::NotifyRoom => levels.notifications.room,
            // One by any of its names can be sent by whoever may use that.
            Right::Message(types) => {
                let level = |kind: &&str| {
                    let own = levels.events.get(&TimelineEventType::from(*kind));
                    own.copied().unwrap_or(levels.events_default)
                };
                let lowest = types.iter().map(level).min();
                lowest.unwrap_or(levels.events_default)
            }
            Right::State(kind) => levels
                .events
                .get(&TimelineEventType::from(kind.clone()))
                .copied()
                .unwrap_or(levels.state_default),
            Right::OtherState => levels.state_default,
        }
        .into()
    }

    fn set(&self, levels: &mut RoomPowerLevels, level: Int) {
        match self {
            Right::Newcomers => levels.users_default = level,
            Right::Messages => levels.events_default = level,
            Right::Invite => levels.invite = level,
            Right::Kick => levels.kick = level,
            Right::Ban => levels.ban = level,
            Right::Redact => levels.redact = level,
            Right::NotifyRoom => levels.notifications.room = level,
            Right::Message(types) => {
                for kind in *types {
                    levels.events.insert(TimelineEventType::from(*kind), level);
                }
            }
            Right::State(kind) => {
                levels.events.insert(kind.clone().into(), level);
            }
            Right::OtherState => levels.state_default = level,
        }
    }

    /// Whether this is about events of the type.
    fn covers(&self, kind: &TimelineEventType) -> bool {
        match self {
            Right::State(own) => TimelineEventType::from(own.clone()) == *kind,
            Right::Message(types) => types
                .iter()
                .any(|own| TimelineEventType::from(*own) == *kind),
            _ => false,
        }
    }
}

/// The types with a level of their own that no right in the form is about.
fn other_types(levels: &RoomPowerLevels) -> BTreeMap<TimelineEventType, Int> {
    let rights = rights();
    let others = levels.events.iter().filter(|(kind, _)| {
        let mut rights = rights.iter();
        !rights.any(|(_, _, right)| right.covers(kind))
    });
    others.map(|(kind, level)| (kind.clone(), *level)).collect()
}

/// Reads the lines of [`TYPES`], such as `com.example.game 50`.
fn read_types(lines: &[String]) -> Result<BTreeMap<TimelineEventType, Int>> {
    let mut read = BTreeMap::new();
    for line in lines.iter().map(|line| line.trim()) {
        if line.is_empty() {
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        let [kind, level] = words[..] else {
            bail!("“{line}” should be a type and its level, such as com.example.game 50");
        };
        let level = level.parse::<i64>().ok();
        let level = level.and_then(|level| Int::try_from(level).ok());
        let level = level.ok_or_else(|| anyhow!("“{line}” needs a whole number as its level"))?;
        let kind = TimelineEventType::from(kind);
        if let Some((_, label, _)) = rights().iter().find(|(_, _, right)| right.covers(&kind)) {
            bail!("{kind} has its level above, at “{label}”");
        }
        if read.insert(kind.clone(), level).is_some() {
            bail!("{kind} is there twice");
        }
    }
    Ok(read)
}

/// Gives the other types the levels in `lines` and no others, for someone
/// with the level `own`.
fn change_types(levels: &mut RoomPowerLevels, own: i64, lines: &[String]) -> Result<()> {
    let (before, now) = (other_types(levels), read_types(lines)?);
    for kind in before.keys().chain(now.keys()) {
        let (was, is) = (before.get(kind), now.get(kind));
        let above = |level: Option<&Int>| level.is_some_and(|level| i64::from(*level) > own);
        if was != is && (above(was) || above(is)) {
            bail!("you cannot change what {kind} takes above your own level, {own}");
        }
    }
    levels.events.retain(|kind, _| !before.contains_key(kind));
    levels.events.extend(now);
    Ok(())
}

/// The form, for someone with the level `own`.
fn form(
    levels: &RoomPowerLevels,
    own: i64,
    acl: &RoomServerAclEventContent,
    can_change_acl: bool,
) -> SettingsForm {
    let change = Right::State(StateEventType::RoomPowerLevels).get(levels);
    let mut fields = Vec::new();
    for (name, label, right) in rights() {
        let level = right.get(levels);
        fields.push(SettingsField {
            name: name.into(),
            label: label.into(),
            help: None,
            // Nobody changes a level above their own.
            input: if own >= change && own >= level {
                SettingsInput::Level(level)
            } else {
                SettingsInput::Fixed(level.to_string())
            },
        });
    }
    let types = other_types(levels);
    let types: Vec<String> = types
        .iter()
        .map(|(kind, level)| format!("{kind} {level}"))
        .collect();
    let help = "The type of an event and the level that sending it takes, such as \
         com.example.game 50. In an encrypted room nobody can tell stickers, polls and most \
         other messages apart, so a level of their own does nothing there.";
    fields.push(SettingsField {
        name: TYPES.into(),
        label: "Other types of events".into(),
        help: Some(help.into()),
        input: match (own >= change, &types[..]) {
            (true, _) => SettingsInput::Lines(types),
            (false, []) => SettingsInput::Fixed("None".into()),
            (false, _) => SettingsInput::Fixed(types.join(", ")),
        },
    });
    let mut servers = |name: &str, label: &str, help: &str, input: SettingsInput| {
        fields.push(SettingsField {
            name: name.into(),
            label: label.into(),
            help: (!help.is_empty()).then(|| help.into()),
            input,
        })
    };
    servers("acl", "Servers", "", SettingsInput::Note);
    let list = |names: &[String]| match (can_change_acl, names) {
        (true, names) => SettingsInput::Lines(names.to_vec()),
        (false, []) => SettingsInput::Fixed("None".into()),
        (false, names) => SettingsInput::Fixed(names.join(", ")),
    };
    servers(
        ALLOW,
        "Servers that may take part",
        "* stands for any text: * alone lets every server in.",
        list(&acl.allow),
    );
    servers(
        DENY,
        "Servers kept out",
        "Also those let in above. *.example.org is every server under example.org.",
        list(&acl.deny),
    );
    servers(
        IP_LITERALS,
        "Let in servers that are only an IP address",
        "",
        match can_change_acl {
            true => SettingsInput::Switch(acl.allow_ip_literals),
            false => {
                let text = if acl.allow_ip_literals { "Yes" } else { "No" };
                SettingsInput::Fixed(text.into())
            }
        },
    );
    let mut instructions = "Moderators usually have level 50, admins 100 and everyone else 0. \
         Each of these takes the level beside it, or a higher one."
        .to_owned();
    if own < change {
        instructions.push_str(&format!(" Changing them takes level {change}."));
    }
    SettingsForm {
        instructions: Some(instructions),
        fields,
    }
}

/// Sets the levels among `changes`, for someone with the level `own`, and
/// says whether there were any.
fn change_levels(
    levels: &mut RoomPowerLevels,
    own: i64,
    changes: &[(String, Vec<String>)],
) -> Result<bool> {
    let before = levels.clone();
    let mut changed = Vec::new();
    for (name, label, right) in rights() {
        let Some((_, values)) = changes.iter().find(|(n, _)| n == name) else {
            continue;
        };
        let value = values.first().map_or("", |v| v.trim());
        let level: i64 = value
            .parse()
            .map_err(|_| anyhow!("“{label}” takes a whole number, not “{value}”"))?;
        if level > own {
            bail!("“{label}” cannot take more than your own level, {own}");
        }
        right.set(
            levels,
            Int::try_from(level).map_err(|_| anyhow!("{level} is not a level a room can have"))?,
        );
        changed.push(right);
    }
    // What had no level of its own, but showed the common one, keeps it.
    if changed.contains(&Right::OtherState) {
        for (_, _, right) in rights() {
            if matches!(right, Right::State(_)) && !changed.contains(&right) {
                let level = Int::try_from(right.get(&before))?;
                right.set(levels, level);
            }
        }
    }
    if let Some((_, lines)) = changes.iter().find(|(name, _)| name == TYPES) {
        change_types(levels, own, lines)?;
        return Ok(true);
    }
    Ok(!changed.is_empty())
}

/// Sets which servers may take part from `changes`, and says whether any of
/// them did. `own` is the user's server, which has to stay.
fn change_acl(
    acl: &mut RoomServerAclEventContent,
    own: &ServerName,
    changes: &[(String, Vec<String>)],
) -> Result<bool> {
    let mut changed = false;
    for (name, values) in changes {
        match name.as_str() {
            ALLOW => acl.allow = values.clone(),
            DENY => acl.deny = values.clone(),
            IP_LITERALS => acl.allow_ip_literals = values.first().is_some_and(|v| v == "1"),
            _ => continue,
        }
        changed = true;
    }
    if changed && !acl.is_allowed(own) {
        bail!("that would keep out your own server, {own}");
    }
    Ok(changed)
}

/// Which servers may take part in a room, as its server knows: the sync
/// leaves this out. Without the event all may.
async fn server_acl(room: &Room) -> Result<RoomServerAclEventContent> {
    let request = get_state_event_for_key::v3::Request::new(
        room.room_id().to_owned(),
        StateEventType::RoomServerAcl,
        String::new(),
    );
    match room.client().send(request).await {
        Ok(response) => Ok(response
            .into_content()
            .deserialize_as_unchecked::<RoomServerAclEventContent>()?),
        Err(e) if is_missing(&e) => Ok(RoomServerAclEventContent::new(
            true,
            vec!["*".into()],
            Vec::new(),
        )),
        Err(e) => Err(e).into_anyhow(),
    }
}

/// How long to wait for the first sync of a room.
const FIRST_SYNC: Duration = Duration::from_secs(10);

/// Waits until it is known who created a room and which version it has. A
/// room the user made a moment ago is there before a sync tells of either.
async fn until_synced(room: &Room) -> Result<()> {
    let mut info = room.subscribe_info();
    let synced = async { while room.creators().is_none() && info.next().await.is_some() {} };
    caelum_core::rt::time::timeout(FIRST_SYNC, synced)
        .await
        .map_err(|_| anyhow!("the room is not loaded yet"))
}

/// The room's levels as its server has them. Changing those last synced
/// would undo a change made a moment ago.
pub(crate) async fn current_levels(room: &Room) -> Result<RoomPowerLevels> {
    until_synced(room).await?;
    let mut levels = room.power_levels_or_default().await;
    let request = get_state_event_for_key::v3::Request::new(
        room.room_id().to_owned(),
        StateEventType::RoomPowerLevels,
        String::new(),
    );
    let now = match room.client().send(request).await {
        Ok(response) => response
            .into_content()
            .deserialize_as_unchecked::<RoomPowerLevelsEventContent>()?,
        // The room has none.
        Err(e) if is_missing(&e) => return Ok(levels),
        Err(e) => return Err(e).into_anyhow(),
    };
    levels.ban = now.ban;
    levels.events = now.events;
    levels.events_default = now.events_default;
    levels.invite = now.invite;
    levels.kick = now.kick;
    levels.redact = now.redact;
    levels.state_default = now.state_default;
    levels.users = now.users;
    levels.users_default = now.users_default;
    levels.notifications = now.notifications;
    Ok(levels)
}

/// Whether the server says it does not have what was asked for.
pub(crate) fn is_missing(error: &HttpError) -> bool {
    error
        .as_client_api_error()
        .is_some_and(|e| e.status_code.as_u16() == 404)
}

impl Server {
    /// Tells the UI what each thing in the room takes.
    pub(crate) async fn fetch_permissions(&self, conversation: ConversationId) -> Result<()> {
        let result = self.permissions(&conversation).await;
        self.events.send(RoomEvent::SettingsForm {
            conversation,
            result: result.map_err(|e| crate::error::plain(&e)),
        });
        Ok(())
    }

    async fn permissions(&self, conversation: &ConversationId) -> Result<SettingsForm> {
        let room = self.room(conversation)?;
        let levels = current_levels(&room).await?;
        let acl = server_acl(&room).await?;
        let own = room.own_user_id();
        let can_change_acl = levels.user_can_send_state(own, StateEventType::RoomServerAcl);
        Ok(form(
            &levels,
            power(levels.for_user(own)),
            &acl,
            can_change_acl,
        ))
    }

    pub(crate) async fn save_permissions(
        &self,
        conversation: ConversationId,
        changes: Vec<(String, Vec<String>)>,
    ) -> Result<()> {
        let result = self.change_permissions(&conversation, &changes).await;
        self.events.send(RoomEvent::SettingsSaved {
            conversation,
            result: result.map_err(|e| crate::error::plain(&e)),
        });
        Ok(())
    }

    async fn change_permissions(
        &self,
        conversation: &ConversationId,
        changes: &[(String, Vec<String>)],
    ) -> Result<()> {
        let room = self.room(conversation)?;
        let own = room.own_user_id();
        // Both are checked before either is sent.
        let mut levels = current_levels(&room).await?;
        let own_power = power(levels.for_user(own));
        let levels_changed = change_levels(&mut levels, own_power, changes)?;
        let acl = if changes.iter().any(|(name, _)| name.starts_with("acl_")) {
            let mut acl = server_acl(&room).await?;
            change_acl(&mut acl, own.server_name(), changes)?.then_some(acl)
        } else {
            None
        };
        if let Some(acl) = acl {
            room.send_state_event(acl)
                .await
                .into_anyhow()
                .context("changing which servers take part")?;
        }
        if levels_changed {
            room.send_state_event(RoomPowerLevelsEventContent::try_from(levels)?)
                .await
                .into_anyhow()
                .context("changing the levels")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use matrix_sdk::ruma::room_version_rules::AuthorizationRules;
    use matrix_sdk::ruma::server_name;

    fn levels() -> RoomPowerLevels {
        RoomPowerLevels::new(
            matrix_sdk::ruma::events::room::power_levels::RoomPowerLevelsSource::None,
            &AuthorizationRules::V11,
            [],
        )
    }

    fn change(name: &str, value: &str) -> (String, Vec<String>) {
        (name.into(), vec![value.into()])
    }

    fn input<'a>(form: &'a SettingsForm, name: &str) -> &'a SettingsInput {
        &form.fields.iter().find(|f| f.name == name).unwrap().input
    }

    fn acl() -> RoomServerAclEventContent {
        RoomServerAclEventContent::new(true, vec!["*".into()], Vec::new())
    }

    #[test]
    fn levels_above_ones_own_cannot_be_changed() {
        let mut levels = levels();
        Right::Ban.set(&mut levels, Int::from(100));
        Right::State(StateEventType::RoomPowerLevels).set(&mut levels, Int::from(50));
        let shown = form(&levels, 50, &acl(), false);
        assert_eq!(*input(&shown, "ban"), SettingsInput::Fixed("100".into()));
        assert_eq!(*input(&shown, "kick"), SettingsInput::Level(50));
        assert_eq!(*input(&shown, DENY), SettingsInput::Fixed("None".into()));
        // A member sees everything and changes nothing.
        let shown = form(&levels, 0, &acl(), false);
        let fixed =
            |f: &SettingsField| matches!(f.input, SettingsInput::Fixed(_) | SettingsInput::Note);
        assert!(shown.fields.iter().all(fixed));
    }

    #[test]
    fn changed_levels_leave_the_others() {
        let mut now = levels();
        let name = Right::State(StateEventType::RoomName);
        assert!(!change_levels(&mut now, 100, &[]).unwrap());
        let changes = [change("state", "100"), change("topic", " 0 ")];
        assert!(change_levels(&mut now, 100, &changes).unwrap());
        assert_eq!(Right::OtherState.get(&now), 100);
        assert_eq!(Right::State(StateEventType::RoomTopic).get(&now), 0);
        // The name had the common level, which the form showed as its own.
        assert_eq!(name.get(&now), 50);
        assert_eq!(Right::Messages.get(&now), 0);
        for wrong in ["", "many", "101", "1.5"] {
            assert!(change_levels(&mut now, 100, &[change("ban", wrong)]).is_err());
        }
    }

    #[test]
    fn kinds_of_messages_have_levels_of_their_own() {
        let mut now = levels();
        let polls = Right::Message(&["m.poll.start", "org.matrix.msc3381.poll.start"]);
        let reactions = Right::Message(&["m.reaction"]);
        assert!(change_levels(&mut now, 100, &[change("reactions", "0")]).unwrap());
        // In a room for announcements, polls are such too; reacting has a
        // level of its own by now.
        assert!(change_levels(&mut now, 100, &[change("messages", "50")]).unwrap());
        assert_eq!((polls.get(&now), reactions.get(&now)), (50, 0));
        polls.set(&mut now, Int::from(20));
        assert_eq!(polls.get(&now), 20);
        // Whoever may start one by either name may start one.
        now.events.insert("m.poll.start".into(), Int::from(5));
        assert_eq!(polls.get(&now), 5);
        assert!(other_types(&now).is_empty());
    }

    #[test]
    fn other_types_are_listed_added_and_removed() {
        let mut now = levels();
        let lines = |lines: &[&str]| -> Vec<(String, Vec<String>)> {
            vec![(
                TYPES.into(),
                lines.iter().map(|l| (*l).to_owned()).collect(),
            )]
        };
        let game = " com.example.game   60 ";
        assert!(change_levels(&mut now, 100, &lines(&[game, "", "org.example.map 0"])).unwrap());
        let shown = |now: &_, own| input(&form(now, own, &acl(), false), TYPES).clone();
        assert_eq!(
            shown(&now, 100),
            SettingsInput::Lines(vec![
                "com.example.game 60".into(),
                "org.example.map 0".into()
            ])
        );
        assert!(matches!(shown(&now, 0), SettingsInput::Fixed(_)));
        for wrong in [
            "com.example.game",
            "com.example.game high",
            "com.example.game 1 2",
            "m.room.name 0",
            "m.reaction 0",
            "com.example.game 101",
        ] {
            assert!(change_levels(&mut now, 100, &lines(&[wrong])).is_err());
        }
        assert!(change_levels(&mut now, 100, &lines(&["a 1", "a 2"])).is_err());
        // Someone below its level leaves the game as it is.
        assert!(change_levels(&mut now, 50, &lines(&[])).is_err());
        assert!(change_levels(&mut now, 50, &lines(&["com.example.game 60"])).unwrap());
        assert_eq!(other_types(&now).len(), 1);
        assert!(change_levels(&mut now, 60, &lines(&[])).unwrap());
        assert!(other_types(&now).is_empty());
    }

    #[test]
    fn ones_own_server_cannot_be_kept_out() {
        let own = server_name!("matrix.example.org");
        let mut now = acl();
        assert!(!change_acl(&mut now, own, &[change("ban", "50")]).unwrap());
        assert!(change_acl(&mut now, own, &[change(DENY, "evil.example")]).unwrap());
        assert_eq!(now.deny, ["evil.example"]);
        assert!(change_acl(&mut now.clone(), own, &[change(DENY, "*.example.org")]).is_err());
        assert!(change_acl(&mut now, own, &[(ALLOW.into(), Vec::new())]).is_err());
    }
}
