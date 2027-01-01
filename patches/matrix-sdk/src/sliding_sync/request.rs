//! Caelum patch: a sync request as more servers understand it.
//!
//! It asks for message retention (MSC1763) by both of its names. Synapse knows the state event as `m.room.retention` only. A
//! `StateEventType` reads that name, but always writes
//! `org.matrix.msc1763.retention`, so the server would not find it.
//!
//! It says how available the user is in its body, too. The accepted proposal
//! (MSC4186) has that there, and so does Palpo, but Ruma puts it in the URL.

use bytes::BufMut;
use http::HeaderValue;
use ruma::{
    api::{
        Metadata, OutgoingBody, OutgoingRequest, client::sync::sync_events::msc4186,
        error::IntoHttpError, path_builder::PathBuilder,
    },
    exports::http,
    presence::PresenceState,
};

/// How a request has it among the state it requires. No room ID or other
/// text in it can look like this, as the quotes would be escaped.
const ASKED: &str = r#"["org.matrix.msc1763.retention",""]"#;
const ASKED_BY_BOTH: &str = r#"["org.matrix.msc1763.retention",""],["m.room.retention",""]"#;

/// A sync request, written as above.
#[derive(Clone, Debug)]
pub(super) struct Request(pub(super) msc4186::Request);

impl Metadata for Request {
    const METHOD: http::Method = msc4186::Request::METHOD;
    const RATE_LIMITED: bool = msc4186::Request::RATE_LIMITED;
    type Authentication = <msc4186::Request as Metadata>::Authentication;
    type PathBuilder = <msc4186::Request as Metadata>::PathBuilder;
    const PATH_BUILDER: Self::PathBuilder = msc4186::Request::PATH_BUILDER;
}

impl OutgoingRequest for Request {
    type Body = Body<<msc4186::Request as OutgoingRequest>::Body>;
    type EndpointError = <msc4186::Request as OutgoingRequest>::EndpointError;
    type IncomingResponse = super::presence::Response;

    fn try_into_http_request_inner(
        self,
        base_url: &str,
        path_builder_input: <Self::PathBuilder as PathBuilder>::Input<'_>,
    ) -> Result<http::Request<Self::Body>, IntoHttpError> {
        let presence = self.0.set_presence.clone();
        let request = self.0.try_into_http_request_inner(base_url, path_builder_input)?;
        Ok(request.map(|body| Body { body, presence }))
    }
}

pub(super) struct Body<B> {
    body: B,
    presence: PresenceState,
}

impl<B: OutgoingBody> OutgoingBody for Body<B> {
    type Error = B::Error;

    fn content_type(&self) -> Option<HeaderValue> {
        self.body.content_type()
    }

    fn try_into_buf<T: Default + BufMut + AsRef<[u8]>>(self) -> Result<T, Self::Error> {
        let json = self.body.try_into_buf::<Vec<u8>>()?;
        let mut buf = T::default();
        let Ok(json) = std::str::from_utf8(&json) else {
            buf.put_slice(&json);
            return Ok(buf);
        };
        let mut json = json.replace(ASKED, ASKED_BY_BOTH);
        // Online is what a server takes it for by itself.
        if self.presence != PresenceState::Online && json.starts_with('{') {
            let presence = serde_json::Value::from(self.presence.as_str());
            let more = if json == "{}" { "" } else { "," };
            json.insert_str(1, &format!(r#""set_presence":{presence}{more}"#));
        }
        buf.put_slice(json.as_bytes());
        Ok(buf)
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use ruma::{api::SupportedVersions, assign, events::StateEventType, owned_room_id};

    use super::*;

    fn body(request: msc4186::Request) -> serde_json::Value {
        let versions = SupportedVersions::from_parts(&["v1.11".to_owned()], &Default::default());
        let request = Request(request)
            .try_into_http_request_inner("https://example.org", Cow::Owned(versions))
            .unwrap();
        let body: Vec<u8> = request.into_body().try_into_buf().unwrap_or_default();
        serde_json::from_slice(&body).unwrap()
    }

    #[test]
    fn test_the_body_says_how_available_the_user_is() {
        let mut request = msc4186::Request::new();
        assert_eq!(body(request.clone()), serde_json::json!({}));
        request.set_presence = PresenceState::Unavailable;
        let away = serde_json::json!({ "set_presence": "unavailable" });
        assert_eq!(body(request.clone()), away);
        request.conn_id = Some("rooms".to_owned());
        let away = serde_json::json!({ "set_presence": "unavailable", "conn_id": "rooms" });
        assert_eq!(body(request), away);
    }

    #[test]
    fn test_retention_is_asked_for_by_both_names() {
        let mut request = msc4186::Request::new();
        request.room_subscriptions.insert(
            owned_room_id!("!a:example.org"),
            assign!(msc4186::request::RoomSubscription::default(), {
                required_state: vec![
                    (StateEventType::RoomRetention, String::new()),
                    (StateEventType::RoomName, String::new()),
                ],
            }),
        );
        assert_eq!(
            body(request)["room_subscriptions"]["!a:example.org"]["required_state"],
            serde_json::json!([
                ["org.matrix.msc1763.retention", ""],
                ["m.room.retention", ""],
                ["m.room.name", ""],
            ])
        );
    }
}
