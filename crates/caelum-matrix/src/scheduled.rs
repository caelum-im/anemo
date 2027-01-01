// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Messages the homeserver sends at a later time ([MSC4140]).
//!
//! The homeserver has the list of them, for all of the user's devices. In an
//! encrypted room it can't tell what they say, so the device that wrote one
//! keeps its text, in the SDK's encrypted store, until it is sent.
//!
//! A message is encrypted when it is written: who joins the room after that
//! can't read it.
//!
//! [MSC4140]: https://github.com/matrix-org/matrix-spec-proposals/pull/4140

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use caelum_core::rt::{self, JoinHandle};
use caelum_core::{ConversationId, EventSink, ScheduledMessage, TimelineEvent, now_ms};
use matrix_sdk::ruma::api::client::delayed_events::update_delayed_event::UpdateAction;
use matrix_sdk::ruma::api::client::delayed_events::{DelayedEventData, get_all_delayed_events};
use matrix_sdk::ruma::events::room::message::RoomMessageEventContent;
use matrix_sdk::{Client, Room};
use serde_json::Value;
use tokio::sync::{Mutex, Notify};

use crate::error::SdkResult as _;

/// What a homeserver that can do this says.
const FEATURE: &str = "org.matrix.msc4140";
/// What it says to a time too far off.
const TOO_LATE: &str = "ORG.MATRIX.MSC4140_DELAY_TOO_LARGE";
/// Where the store has the texts.
const TEXTS: &[u8] = b"im.caelum.anemo.scheduled";
/// A message this close to its time might as well be sent now.
const SOONEST: i64 = 5_000;
/// How long after a message is due to look whether it is gone.
const GRACE: i64 = 2_000;
/// The least time between two looks at the list: servers limit them.
const PACE: Duration = Duration::from_secs(2);
/// When to look again after that failed.
const RETRY: Duration = Duration::from_secs(60);

/// What messages from this device say, by what the server calls them.
type Texts = BTreeMap<String, String>;

/// The messages of an account that are yet to be sent.
pub(crate) struct Scheduled {
    client: Client,
    /// Held while a message is scheduled and the list is read, so that the
    /// text of a new one is not taken for that of one long gone.
    texts: Arc<Mutex<()>>,
    look: Arc<Notify>,
    task: JoinHandle<()>,
}

impl Drop for Scheduled {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Scheduled {
    pub(crate) fn start(client: Client, events: EventSink) -> Self {
        let texts = Arc::new(Mutex::new(()));
        let look = Arc::new(Notify::new());
        let task = rt::spawn(follow(client.clone(), events, texts.clone(), look.clone()));
        Self {
            client,
            texts,
            look,
            task,
        }
    }

    /// Looks what is on the list now: another device may have changed it.
    pub(crate) fn look(&self) {
        self.look.notify_one();
    }

    /// Has the server send a message at `at_ms`.
    pub(crate) fn add(
        &self,
        room: Room,
        content: RoomMessageEventContent,
        text: String,
        at_ms: i64,
    ) -> impl Future<Output = Result<()>> + use<> {
        let (texts, look, client) = (self.texts.clone(), self.look.clone(), self.client.clone());
        async move {
            let _held = texts.lock().await;
            let Some(delay) = delay(at_ms, now_ms()) else {
                bail!("That time is past, or about to be. Choose a later one.");
            };
            let content = serde_json::to_value(content)?;
            let sending = room.send_raw("m.room.message", content).into_delayed(delay);
            // On the heap for the reason `send_event` gives.
            let sent = Box::pin(async move { sending.await }).await;
            let id = match sent {
                Ok(sent) => sent.delay_id,
                Err(e) => {
                    let too_late = e
                        .client_api_error_kind()
                        .is_some_and(|kind| kind.errcode().as_str() == TOO_LATE);
                    if too_late {
                        bail!(
                            "Your server does not keep messages for that long. Choose an earlier time."
                        );
                    }
                    return Err(e).into_anyhow();
                }
            };
            let mut kept = read(&client).await;
            kept.insert(id, text);
            write(&client, &kept).await;
            look.notify_one();
            Ok(())
        }
    }

    /// Sends a message now, or not at all.
    pub(crate) fn settle(
        &self,
        id: String,
        send: bool,
    ) -> impl Future<Output = Result<()>> + use<> {
        let (look, client) = (self.look.clone(), self.client.clone());
        async move {
            let action = match send {
                true => UpdateAction::Send,
                false => UpdateAction::Cancel,
            };
            let done = client.update_delayed_event(id, action, None).await;
            look.notify_one();
            match done {
                Ok(_) => Ok(()),
                Err(e) => {
                    let status = e.as_client_api_error().map(|e| e.status_code.as_u16());
                    match status {
                        // The user learns that from the list.
                        Some(404 | 409) if send => Ok(()),
                        Some(404 | 409) => {
                            Err(anyhow!("That message was sent or removed already."))
                        }
                        _ => Err(e).into_anyhow(),
                    }
                }
            }
        }
    }
}

/// How long the server is to wait.
fn delay(at_ms: i64, now: i64) -> Option<Duration> {
    let left = at_ms.checked_sub(now).filter(|left| *left >= SOONEST)?;
    Some(Duration::from_millis(left.try_into().ok()?))
}

async fn read(client: &Client) -> Texts {
    match client.state_store().get_custom_value(TEXTS).await {
        Ok(kept) => kept
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default(),
        Err(e) => {
            log::warn!("reading the texts of scheduled messages: {e}");
            Texts::new()
        }
    }
}

async fn write(client: &Client, texts: &Texts) {
    let bytes = serde_json::to_vec(texts).expect("strings are JSON");
    let store = client.state_store();
    if let Err(e) = store.set_custom_value_no_read(TEXTS, bytes).await {
        log::warn!("keeping the texts of scheduled messages: {e}");
    }
}

/// Tells the UI what is on the list, as that changes.
async fn follow(client: Client, events: EventSink, texts: Arc<Mutex<()>>, look: Arc<Notify>) {
    loop {
        match client.unstable_features().await {
            Ok(features) if features.iter().any(|f| f.as_str() == FEATURE) => break,
            Ok(_) => return,
            Err(e) => {
                log::info!("whether the server sends messages later: {e}");
                rt::time::sleep(RETRY).await;
            }
        }
    }
    let mut told = None;
    loop {
        let next = match list(&client, &texts).await {
            Ok(messages) => {
                let first = messages.iter().map(|m| m.at_ms).min();
                if told.as_ref() != Some(&messages) {
                    events.send(TimelineEvent::Scheduled(messages.clone()));
                    told = Some(messages);
                }
                first.map(|at| {
                    let left = at.saturating_add(GRACE).saturating_sub(now_ms());
                    Duration::from_millis(left.try_into().unwrap_or(0))
                })
            }
            Err(e) => {
                log::info!("listing the scheduled messages: {e:#}");
                Some(RETRY)
            }
        };
        let due = async {
            match next {
                Some(next) => rt::time::sleep(next).await,
                None => std::future::pending().await,
            }
        };
        // No sooner, whoever asks.
        rt::time::sleep(PACE).await;
        tokio::select! {
            () = look.notified() => {}
            () = due => {}
        }
    }
}

/// The user's messages the server is yet to send, the next one first.
async fn list(client: &Client, texts: &Mutex<()>) -> Result<Vec<ScheduledMessage>> {
    let _held = texts.lock().await;
    let request = get_all_delayed_events::msc4140::Request::new();
    let listed = client.send(request).await.into_anyhow()?.delayed_events;
    let kept = read(client).await;
    let still: Texts = kept
        .iter()
        .filter(|(id, _)| listed.iter().any(|event| event.delay_id == **id))
        .map(|(id, text)| (id.clone(), text.clone()))
        .collect();
    if still.len() < kept.len() {
        write(client, &still).await;
    }
    let mut messages: Vec<_> = listed.iter().filter_map(|e| message(e, &still)).collect();
    messages.sort_by_key(|message| message.at_ms);
    Ok(messages)
}

/// What there is to show of an event, if it is a message.
fn message(event: &DelayedEventData, texts: &Texts) -> Option<ScheduledMessage> {
    let kind = event.event_type.to_string();
    let message = matches!(&kind[..], "m.room.message" | "m.room.encrypted");
    if !message || event.state_key.is_some() || event.finalized_ts.is_some() {
        return None;
    }
    let content: Value = event.content.deserialize_as_unchecked().ok()?;
    let relation = &content["m.relates_to"];
    let thread = (relation["rel_type"] == "m.thread")
        .then(|| relation["event_id"].as_str().map(str::to_owned))
        .flatten();
    let said = || content["body"].as_str().map(str::to_owned);
    Some(ScheduledMessage {
        id: event.delay_id.clone(),
        conversation: ConversationId(event.room_id.to_string()),
        thread,
        text: texts.get(&event.delay_id).cloned().or_else(said),
        at_ms: i64::from(event.running_since.get())
            .saturating_add(event.delay.as_millis().try_into().ok()?),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn event(kind: &str, content: Value) -> DelayedEventData {
        serde_json::from_value(json!({
            "delay_id": "one",
            "room_id": "!room:example.org",
            "type": kind,
            "content": content,
            "delay": 60_000,
            "running_since": 1_000,
        }))
        .unwrap()
    }

    #[test]
    fn a_message_is_scheduled_for_later() {
        assert_eq!(delay(70_000, 10_000), Some(Duration::from_secs(60)));
        assert_eq!(delay(10_001, 10_000), None);
        assert_eq!(delay(1, 10_000), None);
    }

    #[test]
    fn only_messages_are_listed_with_what_is_known_of_them() {
        let none = Texts::new();
        let plain = event("m.room.message", json!({"msgtype": "m.text", "body": "hi"}));
        let shown = message(&plain, &none).unwrap();
        assert_eq!((shown.text.as_deref(), shown.at_ms), (Some("hi"), 61_000));
        assert_eq!(shown.thread, None);

        let locked = json!({
            "algorithm": "m.megolm.v1.aes-sha2",
            "m.relates_to": {"rel_type": "m.thread", "event_id": "$root"},
        });
        let locked = event("m.room.encrypted", locked);
        let shown = message(&locked, &none).unwrap();
        assert_eq!((shown.text, shown.thread.as_deref()), (None, Some("$root")));
        let texts = Texts::from([("one".to_owned(), "secret".to_owned())]);
        assert_eq!(message(&locked, &texts).unwrap().text.unwrap(), "secret");

        // As calls have.
        let mut leave = event("org.matrix.msc3401.call.member", json!({}));
        leave.state_key = Some("_@me:example.org_DEVICE_m.call".to_owned());
        assert_eq!(message(&leave, &none), None);
        assert_eq!(message(&event("m.reaction", json!({})), &none), None);
    }
}
