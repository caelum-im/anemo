// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Whom the user lets see how available they are (MSC4495), on servers that
//! show it to nobody else. It is in the account data, so it holds on the
//! user's other devices too.

use std::collections::BTreeMap;

use anyhow::{Context as _, Result, bail};
use caelum_core::{AccountEvent, ConversationId, EventSink, PresenceAudience, PresenceSharing};
use futures_util::StreamExt as _;
use matrix_sdk::ruma::api::client::state::get_state_event_for_key;
use matrix_sdk::ruma::events::GlobalAccountDataEvent;
use matrix_sdk::ruma::events::macros::EventContent;
use matrix_sdk::ruma::{ServerName, UserId};
use matrix_sdk::{Client, Room};
use serde::{Deserialize, Serialize};

use crate::error::SdkResult as _;
use crate::permissions::is_missing;
use crate::server::{News, Server};

/// What a server says that has the user choose.
const FEATURE: &str = "org.continuwuity.presence_v2.msc4495";

/// The state of a room that says whether its members may share it there.
const HINT: &str = "org.continuwuity.presence_v2.msc4495.room.presence_sharing";

const ALLOW: &str = "allow";
const DENY: &str = "deny";

#[derive(Clone, Debug, Default, Deserialize, Serialize, EventContent, PartialEq)]
#[ruma_event(
    type = "org.continuwuity.presence_v2.msc4495.presence.sharing",
    kind = GlobalAccountData
)]
pub(crate) struct PresenceSharingEventContent {
    #[serde(default)]
    share_locally: bool,
    /// Whether each of these sees it, whatever the rest says.
    #[serde(default)]
    users: BTreeMap<String, String>,
    /// Rooms whose members see it: they can only be allowed.
    #[serde(default)]
    rooms: BTreeMap<String, String>,
    /// Servers whose people do not see it for being in one of the rooms: they
    /// can only be denied.
    #[serde(default)]
    servers: BTreeMap<String, String>,
    /// What other clients keep here besides.
    #[serde(flatten)]
    other: BTreeMap<String, serde_json::Value>,
}

impl PresenceSharingEventContent {
    fn set(&mut self, with: &PresenceAudience, share: Option<bool>) -> Result<()> {
        let (map, key) = match with {
            PresenceAudience::OwnServer => {
                self.share_locally = share == Some(true);
                return Ok(());
            }
            PresenceAudience::Room(room) => (&mut self.rooms, room.0.as_str()),
            PresenceAudience::Address(address) => match address.trim() {
                user if user.starts_with('@') => (&mut self.users, user),
                server => (&mut self.servers, server),
            },
        };
        let Some(share) = share else {
            // What another client put there can always be taken out.
            map.remove(key);
            return Ok(());
        };
        if let PresenceAudience::Address(_) = with {
            let user = <&UserId>::try_from(key).is_ok();
            match share {
                true if !user => bail!("enter a user ID like @friend:example.org"),
                false if !user && <&ServerName>::try_from(key).is_err() => {
                    bail!("enter a user ID like @someone:example.org, or a server like example.org")
                }
                _ => {}
            }
        }
        let state = if share { ALLOW } else { DENY };
        map.insert(key.to_owned(), state.to_owned());
        Ok(())
    }

    fn describe(&self) -> PresenceSharing {
        let those = |map: &BTreeMap<String, String>, state: &str| {
            let those = map.iter().filter(|(_, is)| *is == state);
            those.map(|(key, _)| key.clone()).collect::<Vec<_>>()
        };
        let mut hidden = those(&self.users, DENY);
        hidden.extend(those(&self.servers, DENY));
        let rooms = those(&self.rooms, ALLOW);
        PresenceSharing {
            own_server: self.share_locally,
            shown: those(&self.users, ALLOW),
            hidden,
            rooms: rooms.into_iter().map(ConversationId).collect(),
        }
    }
}

/// Whether the server has the user choose.
async fn lets_choose(client: &Client) -> bool {
    match client.unstable_features().await {
        Ok(features) => features.contains(&FEATURE.into()),
        Err(e) => {
            log::warn!("whether the server shares presence as the user says: {e}");
            false
        }
    }
}

/// Tells the UI with whom the user shares their presence, now and when that
/// changes on any of their devices.
pub(crate) fn follow(client: &Client, events: EventSink) {
    let client = client.clone();
    let changes =
        client.observe_events::<GlobalAccountDataEvent<PresenceSharingEventContent>, ()>();
    caelum_core::rt::spawn(async move {
        let mut stream = changes.subscribe();
        if !lets_choose(&client).await {
            return;
        }
        let account = client.account();
        let known = account.account_data::<PresenceSharingEventContent>().await;
        let known = known.ok().flatten().and_then(|raw| raw.deserialize().ok());
        let mut sharing = known.unwrap_or_default();
        while events.send(AccountEvent::PresenceSharing(sharing.describe())) {
            let Some((event, ())) = stream.next().await else {
                break;
            };
            sharing = event.content;
        }
    });
}

/// Lets people see how available the user is, or not, or leaves them to what
/// else the user chose.
pub(crate) async fn share(
    client: &Client,
    with: &PresenceAudience,
    share: Option<bool>,
) -> Result<()> {
    let changing = "changing who sees your availability";
    let account = client.account();
    // As the server has it: another device may have just changed it.
    let mut content = account
        .fetch_account_data_static::<PresenceSharingEventContent>()
        .await
        .into_anyhow()
        .context(changing)?
        .map(|raw| raw.deserialize())
        .transpose()
        .context(changing)?
        .unwrap_or_default();
    content.set(with, share)?;
    account
        .set_account_data(content)
        .await
        .into_anyhow()
        .context(changing)?;
    Ok(())
}

impl Server {
    /// Finds out whether a room lets its members share their presence there,
    /// where that matters.
    pub(crate) async fn ask_suggests_presence(&self, room: Room) {
        #[derive(Deserialize)]
        struct Hint {
            presence_sharing: Option<String>,
        }
        if !lets_choose(&self.client).await {
            return;
        }
        let id = room.room_id().to_owned();
        let request =
            get_state_event_for_key::v3::Request::new(id.clone(), HINT.into(), String::new());
        let suggests = match self.client.send(request).await {
            Ok(response) => {
                let hint = response.into_content().deserialize_as_unchecked::<Hint>();
                hint.is_ok_and(|hint| hint.presence_sharing.as_deref() == Some("suggest"))
            }
            // Most rooms say nothing, which is no.
            Err(e) if is_missing(&e) => false,
            Err(e) => {
                log::info!("whether {id} suggests to share presence: {e}");
                return;
            }
        };
        self.tell(News::SuggestsPresence(id, suggests));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn address(address: &str) -> PresenceAudience {
        PresenceAudience::Address(address.into())
    }

    #[test]
    fn each_kind_goes_where_the_server_looks_for_it() {
        let mut content = PresenceSharingEventContent::default();
        assert_eq!(content.describe(), PresenceSharing::default());
        let room = PresenceAudience::Room(ConversationId("!a:example.org".into()));
        content
            .set(&PresenceAudience::OwnServer, Some(true))
            .unwrap();
        content.set(&room, Some(true)).unwrap();
        content
            .set(&address(" @ana:example.org "), Some(true))
            .unwrap();
        content
            .set(&address("@pest:example.org"), Some(false))
            .unwrap();
        content.set(&address("spam.example"), Some(false)).unwrap();
        assert_eq!(
            serde_json::to_value(&content).unwrap(),
            serde_json::json!({
                "share_locally": true,
                "users": { "@ana:example.org": "allow", "@pest:example.org": "deny" },
                "rooms": { "!a:example.org": "allow" },
                "servers": { "spam.example": "deny" },
            })
        );
        assert_eq!(
            content.describe(),
            PresenceSharing {
                own_server: true,
                shown: vec!["@ana:example.org".into()],
                hidden: vec!["@pest:example.org".into(), "spam.example".into()],
                rooms: vec![ConversationId("!a:example.org".into())],
            }
        );

        // Someone changes sides, and the rest is taken out again.
        content
            .set(&address("@ana:example.org"), Some(false))
            .unwrap();
        assert_eq!(content.describe().of("@ana:example.org"), Some(false));
        let all = [
            PresenceAudience::OwnServer,
            room,
            address("@ana:example.org"),
            address("@pest:example.org"),
            address("spam.example"),
        ];
        for with in all {
            content.set(&with, None).unwrap();
        }
        assert_eq!(content, PresenceSharingEventContent::default());
    }

    #[test]
    fn what_the_server_would_not_heed_is_refused() {
        let mut content = PresenceSharingEventContent::default();
        assert!(content.set(&address("example.org"), Some(true)).is_err());
        assert!(content.set(&address("@ana"), Some(true)).is_err());
        assert!(content.set(&address("not a server"), Some(false)).is_err());
        assert_eq!(content, PresenceSharingEventContent::default());
    }

    #[test]
    fn what_other_clients_keep_there_stays() {
        let kept = serde_json::json!({
            "share_locally": false,
            "users": { "@ana:example.org": "ask" },
            "rooms": {},
            "servers": {},
            "org.example.more": [1],
        });
        let content: PresenceSharingEventContent = serde_json::from_value(kept.clone()).unwrap();
        // A choice not known here counts for neither.
        assert_eq!(content.describe(), PresenceSharing::default());
        assert_eq!(serde_json::to_value(content).unwrap(), kept);
    }
}
