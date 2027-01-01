//! Caelum patch: presence in sliding sync (MSC4559).
//!
//! Ruma has types for it, but only together with those of MSC4532, which
//! change how presence is set: Synapse refuses the request as Ruma then writes
//! it. So this reads the extension by itself.

use std::collections::{BTreeMap, BTreeSet};

use ruma::{
    OwnedUserId, TransactionId,
    api::{
        IncomingResponse, client::sync::sync_events::msc4186, error::DeserializationError,
    },
    events::presence::PresenceEvent,
    exports::http,
    presence::PresenceState,
    serde::Raw,
};
use serde::Deserialize;
use serde_json::json;
use tracing::warn;

use crate::Client;

/// What the extension is called until the proposal is accepted.
pub(super) const KEY: &str = "org.continuwuity.presence_v2.msc4559.presence";

/// What a server says that has it.
const FEATURE: &str = "org.continuwuity.presence_v2.msc4559";

/// Under what the state store has the name of the connection that the presence
/// in it has to be from.
const CONNECTION: &[u8] = b"caelum.presence_connection";

/// News of people's presence, which the state store has by then.
#[derive(Clone, Debug, Default)]
pub struct PresenceNews {
    /// The server began anew: what it said before no longer holds. It may
    /// leave out those who are offline.
    pub anew: bool,
    /// Those it told of.
    pub users: BTreeSet<OwnedUserId>,
}

/// The people whose presence came with a response, each as it is now.
pub(super) type Updates = BTreeMap<OwnedUserId, Update>;

/// The presence of someone. What it leaves out has its default, whatever was
/// said before.
#[derive(Clone, Debug, Deserialize)]
pub(super) struct Update {
    #[serde(default = "offline")]
    presence: PresenceState,
    #[serde(default)]
    status: Status,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct Status {
    msg: Option<String>,
}

fn offline() -> PresenceState {
    PresenceState::Offline
}

/// As much of a response as this needs.
#[derive(Default, Deserialize)]
struct Body {
    #[serde(default)]
    extensions: Extensions,
}

#[derive(Default, Deserialize)]
struct Extensions {
    #[serde(default, rename = "org.continuwuity.presence_v2.msc4559.presence")]
    presence: Presence,
}

#[derive(Default, Deserialize)]
struct Presence {
    #[serde(default)]
    user_ids: Updates,
}

/// Adds the extension to those a request has, for the people in these lists
/// and rooms. A room is an ID, or `*` for all that are subscribed to.
pub(super) fn ask(
    extensions: &mut msc4186::request::Extensions,
    lists: &[&str],
    rooms: &[&str],
) -> serde_json::Result<()> {
    let mut asked = serde_json::to_value(&*extensions)?;
    asked[KEY] = json!({ "enabled": true, "lists": lists, "rooms": rooms });
    *extensions = serde_json::from_value(asked)?;
    Ok(())
}

/// Whether a request has the extension.
pub(super) fn is_asked(extensions: &msc4186::request::Extensions) -> bool {
    serde_json::to_value(extensions).is_ok_and(|asked| asked.get(KEY).is_some())
}

/// A sync response, with the presence in it.
#[derive(Clone, Debug)]
pub(crate) struct Response {
    pub(super) response: msc4186::Response,
    pub(super) presence: Updates,
}

impl IncomingResponse for Response {
    type EndpointError = <msc4186::Response as IncomingResponse>::EndpointError;

    fn try_from_http_response_inner(
        response: http::Response<&[u8]>,
    ) -> Result<Self, DeserializationError> {
        // Few responses have it, and the others need not be read twice.
        let body = *response.body();
        let has_it = body.windows(KEY.len()).any(|part| part == KEY.as_bytes());
        let presence = if has_it {
            // Nothing else must wait for what a server got wrong here.
            let body = serde_json::from_slice::<Body>(body)
                .inspect_err(|error| warn!("Failed to read the presence in a sync: {error}"));
            body.unwrap_or_default().extensions.presence.user_ids
        } else {
            Updates::default()
        };
        let response = msc4186::Response::try_from_http_response_inner(response)?;
        Ok(Self { response, presence })
    }
}

impl Client {
    /// Whether the server can send presence with sliding sync (MSC4559).
    ///
    /// Caelum patch: this method.
    pub async fn has_presence_in_sliding_sync(&self) -> crate::HttpResult<bool> {
        Ok(self.unstable_features().await?.contains(&FEATURE.into()))
    }

    /// Keeps the presence that came with a sync, and tells of whom there is
    /// news. The server says each only once per connection, also if that goes
    /// on after a restart. When one begins `anew`, all from before is void. So
    /// it is when one that began before presence was asked for has it at last.
    pub(super) async fn take_in_presence(&self, updates: Updates, anew: bool) -> crate::Result<()> {
        if updates.is_empty() && !anew {
            return Ok(());
        }
        let store = self.state_store();
        let known = if anew { None } else { self.presence_connection().await? };
        let anew = known.is_none();
        let connection = match known {
            Some(connection) => connection,
            None => {
                let connection = TransactionId::new().to_string();
                let name = connection.clone().into_bytes();
                store.set_custom_value_no_read(CONNECTION, name).await?;
                connection
            }
        };
        let mut changes = matrix_sdk_base::StateChanges::default();
        let mut users = BTreeSet::new();
        for (user, update) in updates {
            let event = json!({
                "type": "m.presence",
                "sender": user,
                "content": { "presence": update.presence, "status_msg": update.status.msg },
                "connection": connection,
            });
            changes.presence.insert(user.clone(), Raw::new(&event)?.cast_unchecked());
            users.insert(user);
        }
        store.save_changes(&changes).await?;
        // Perhaps nobody listens.
        let _ = self.inner.presence_updates.send(PresenceNews { anew, users });
        Ok(())
    }

    async fn presence_connection(&self) -> crate::Result<Option<String>> {
        let name = self.state_store().get_custom_value(CONNECTION).await?;
        Ok(name.and_then(|name| String::from_utf8(name).ok()))
    }

    /// The presence of these people, of those the server told of with sliding
    /// sync since the connection began.
    ///
    /// Caelum patch: this method.
    pub async fn synced_presence(
        &self,
        users: &[OwnedUserId],
    ) -> crate::Result<Vec<PresenceEvent>> {
        #[derive(Deserialize)]
        struct From {
            connection: Option<String>,
        }
        let Some(connection) = self.presence_connection().await? else {
            return Ok(Vec::new());
        };
        let events = self.state_store().get_presence_events(users).await?;
        let current = events.iter().filter(|event| {
            let from = event.deserialize_as_unchecked::<From>();
            from.is_ok_and(|from| from.connection.as_ref() == Some(&connection))
        });
        Ok(current.filter_map(|event| event.deserialize().ok()).collect())
    }
}

#[cfg(test)]
mod tests {
    use ruma::{assign, user_id};

    use super::*;

    #[test]
    fn test_the_extension_is_asked_for_beside_the_others() {
        let mut extensions = assign!(msc4186::request::Extensions::default(), {
            typing: assign!(msc4186::request::Typing::default(), { enabled: Some(true) }),
        });
        ask(&mut extensions, &["dms"], &["*"]).unwrap();
        assert!(is_asked(&extensions));
        assert!(!is_asked(&Default::default()));
        // What is set later leaves it in place.
        extensions.e2ee.enabled = true;
        assert_eq!(
            serde_json::to_value(&extensions).unwrap(),
            json!({
                "typing": { "enabled": true },
                "e2ee": { "enabled": true },
                KEY: { "enabled": true, "lists": ["dms"], "rooms": ["*"] },
            })
        );
    }

    fn read(extensions: serde_json::Value) -> Response {
        let body = json!({ "pos": "1", "extensions": extensions }).to_string();
        let response = http::Response::new(body.as_bytes());
        Response::try_from_http_response_inner(response).unwrap()
    }

    #[test]
    fn test_presence_is_read_with_its_defaults() {
        let presence = json!({ "user_ids": {
            "@ana:example.org": { "presence": "online", "status": { "msg": "Hi", "x": 1 } },
            "@ben:example.org": {},
        }});
        let read = read(json!({ KEY: presence }));
        assert_eq!(read.response.pos, "1");
        let ana = &read.presence[user_id!("@ana:example.org")];
        assert_eq!(ana.presence, PresenceState::Online);
        assert_eq!(ana.status.msg.as_deref(), Some("Hi"));
        let ben = &read.presence[user_id!("@ben:example.org")];
        assert_eq!(ben.presence, PresenceState::Offline);
        assert_eq!(ben.status.msg, None);
    }

    #[test]
    fn test_a_response_counts_whatever_its_presence_is() {
        assert!(read(json!({ KEY: "nonsense" })).presence.is_empty());
        assert!(read(json!({})).presence.is_empty());
    }

    #[matrix_sdk_test::async_test]
    async fn test_what_an_earlier_connection_said_is_void() {
        let client = crate::test_utils::logged_in_client(None).await;
        let mut news = client.subscribe_to_presence_updates();
        let (ana, ben) = (user_id!("@ana:example.org"), user_id!("@ben:example.org"));
        let both = [ana.to_owned(), ben.to_owned()];
        let online = |user: &ruma::UserId| {
            let ids = json!({ user: { "presence": "online" } });
            read(json!({ KEY: { "user_ids": ids } })).presence
        };
        let known = async || {
            let events = client.synced_presence(&both).await.unwrap();
            events.into_iter().map(|event| event.sender).collect::<BTreeSet<_>>()
        };

        client.take_in_presence(online(ana), true).await.unwrap();
        client.take_in_presence(online(ben), false).await.unwrap();
        assert_eq!(known().await, both.iter().cloned().collect());
        assert!(news.try_recv().unwrap().anew);
        assert!(!news.try_recv().unwrap().anew);

        // Nobody is there now, which a server need not say.
        client.take_in_presence(Updates::default(), true).await.unwrap();
        assert!(known().await.is_empty());
        assert!(news.try_recv().unwrap().anew);

        // Nothing new is no news.
        client.take_in_presence(Updates::default(), false).await.unwrap();
        assert!(news.try_recv().is_err());
        client.take_in_presence(online(ben), false).await.unwrap();
        assert_eq!(known().await, BTreeSet::from([ben.to_owned()]));
    }

    #[matrix_sdk_test::async_test]
    async fn test_a_connection_from_before_it_was_asked_for_counts() {
        let client = crate::test_utils::logged_in_client(None).await;
        let mut news = client.subscribe_to_presence_updates();
        let ana = user_id!("@ana:example.org");
        let ids = json!({ ana: { "presence": "online" } });
        let online = read(json!({ KEY: { "user_ids": ids } })).presence;

        client.take_in_presence(online.clone(), false).await.unwrap();
        let known = client.synced_presence(&[ana.to_owned()]).await.unwrap();
        assert_eq!(known.len(), 1);
        // Nothing is known of those it left out.
        assert!(news.try_recv().unwrap().anew);
        client.take_in_presence(online, false).await.unwrap();
        assert!(!news.try_recv().unwrap().anew);
    }
}
