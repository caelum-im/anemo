// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Notifications on their way to the user, which wait a moment for the
//! picture they show.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{mpsc, oneshot, watch};

use crate::rt;
use crate::rt::time::{Instant, timeout};
use crate::{BackendEvent, EventSink, Notification};

/// How long a notification waits for its picture to download. It then shows
/// without one.
const PICTURE_WAIT: Duration = Duration::from_secs(3);
/// Side of the pictures, in pixels: enough for a large icon on a phone with
/// a dense screen.
const PICTURE_SIZE: u32 = 192;

/// The preference and the timestamp travel separately so a late activity
/// update can never enable the preference again. None means still loading.
#[derive(Clone, Copy, Default)]
struct Desktop {
    pause: Option<bool>,
    last_ms: Option<i64>,
}

impl Desktop {
    fn ready(self) -> bool {
        self.pause == Some(false) || (self.pause.is_some() && self.last_ms.is_some())
    }

    fn suppress(self, now: i64) -> bool {
        self.pause == Some(true)
            && self
                .last_ms
                .is_some_and(|at| NotificationQueue::recent_desktop_activity(at, now))
    }
}

/// Sends an account's notifications in the order they came, each with its
/// picture where that arrives in time. In order, as a conversation's newer
/// notification replaces the one before.
#[derive(Clone)]
pub struct NotificationQueue {
    events: EventSink,
    mobile: bool,
    desktop: Arc<watch::Sender<Desktop>>,
    queue: mpsc::UnboundedSender<Queued>,
    /// How many wait in the queue.
    waiting: Arc<watch::Sender<usize>>,
}

struct Queued {
    notification: Notification,
    picture: Option<oneshot::Receiver<Vec<u8>>>,
    until: Instant,
}

impl NotificationQueue {
    /// Starts the queue, on the runtime this is called in. It ends once
    /// nothing can send to it.
    pub fn start(events: EventSink) -> Self {
        Self::for_device(events, cfg!(target_os = "android"))
    }

    fn for_device(events: EventSink, mobile: bool) -> Self {
        let (desktop, mut activity) = watch::channel(Desktop::default());
        let (queue, mut queued) = mpsc::unbounded_channel::<Queued>();
        let waiting = Arc::new(watch::Sender::new(0));
        let this = Self {
            events: events.clone(),
            mobile,
            desktop: Arc::new(desktop),
            queue,
            waiting: waiting.clone(),
        };
        rt::spawn(async move {
            while let Some(next) = queued.recv().await {
                let mut notification = next.notification;
                if let Some(picture) = next.picture {
                    let left = next.until.saturating_duration_since(Instant::now());
                    if let Ok(Ok(bytes)) = timeout(left, picture).await {
                        notification.picture = round(bytes).await.map(Arc::new);
                    }
                }
                // A push can wake the account before its settings arrive.
                // Share the picture deadline and fail open if sync stalls.
                if mobile && !notification.call {
                    let left = next.until.saturating_duration_since(Instant::now());
                    let _ = timeout(left, activity.wait_for(|d| d.ready())).await;
                }
                if !mobile || notification.call || !activity.borrow().suppress(crate::now_ms()) {
                    events.send(BackendEvent::Notify(notification));
                }
                waiting.send_modify(|waiting| *waiting -= 1);
            }
        });
        this
    }

    /// Refresh both values on a new stream.
    pub fn refresh_desktop(&self) {
        self.desktop.send_replace(Desktop::default());
    }

    /// A startup fetch must not replace a newer live update.
    pub fn pause_mobile(&self, enabled: bool, initial: bool) {
        if self.desktop.send_if_modified(|d| {
            if initial && d.pause.is_some() {
                return false;
            }
            d.pause = Some(enabled);
            true
        }) {
            self.events.send(crate::AccountEvent::PauseMobile(enabled));
        }
    }

    pub fn desktop_activity(&self, at: i64, initial: bool) {
        self.desktop.send_modify(|d| {
            if !initial || d.last_ms.is_none() {
                d.last_ms = Some(at);
            }
        });
    }

    /// None while the account's preference is still loading.
    pub fn mobile_pause_setting(&self) -> Option<bool> {
        self.desktop.borrow().pause
    }

    pub fn pauses_mobile(&self) -> bool {
        self.mobile_pause_setting() == Some(true)
    }

    /// Use the same window for delayed reports and for silencing alerts.
    pub fn recent_desktop_activity(at: i64, now: i64) -> bool {
        at > 0 && (0..60_000).contains(&now.saturating_sub(at))
    }

    /// Sends a notification, with the picture file whose content `picture`
    /// brings, if any. Dropping its sender says that there is none after
    /// all.
    pub fn send(&self, notification: Notification, picture: Option<oneshot::Receiver<Vec<u8>>>) {
        let check = self.mobile && !notification.call;
        let desktop = *self.desktop.borrow();
        if check && desktop.suppress(crate::now_ms()) {
            return;
        }
        if picture.is_none() && *self.waiting.borrow() == 0 && (!check || desktop.ready()) {
            self.events.send(BackendEvent::Notify(notification));
            return;
        }
        self.waiting.send_modify(|waiting| *waiting += 1);
        let _ = self.queue.send(Queued {
            notification,
            picture,
            until: Instant::now() + PICTURE_WAIT,
        });
    }

    /// Waits until none waits for its picture any more.
    pub async fn all_sent(&self) {
        let mut waiting = self.waiting.subscribe();
        // The sender is here, so this is no error.
        let _ = waiting.wait_for(|waiting| *waiting == 0).await;
    }
}

/// The picture as a notification shows it, or `None` if it cannot be read.
async fn round(bytes: Vec<u8>) -> Option<Vec<u8>> {
    #[cfg(not(target_family = "wasm"))]
    let picture =
        tokio::task::spawn_blocking(move || caelum_image::round_png_now(&bytes, PICTURE_SIZE))
            .await
            .map_err(anyhow::Error::from)
            .flatten();
    #[cfg(target_family = "wasm")]
    let picture = caelum_image::round_png(&bytes, PICTURE_SIZE).await;
    picture
        .inspect_err(|e| log::debug!("a notification's picture: {e:#}"))
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AccountId, ConversationId, Protocol};

    const PICTURE: &[u8] = include_bytes!("../../caelum-image/tests/images/two.png");

    fn notification(text: &str) -> Notification {
        Notification::new(ConversationId("room".into()), "Room", None, text, false)
    }

    #[test]
    fn desktop_pause_expires_and_rejects_future_activity() {
        let mut desktop = Desktop {
            pause: Some(true),
            last_ms: Some(100_000),
        };
        assert!(!desktop.suppress(99_999));
        assert!(desktop.suppress(100_000));
        assert!(desktop.suppress(159_999));
        assert!(!desktop.suppress(160_000));
        desktop.pause = Some(false);
        assert!(!desktop.suppress(100_000));
    }

    #[tokio::test]
    async fn desktop_pause_checks_early_pushes_and_only_silences_mobile_messages() {
        for mobile in [true, false] {
            let (tx, rx) = async_channel::unbounded();
            let queue = NotificationQueue::for_device(
                EventSink::new(AccountId::generate(Protocol::Matrix), tx),
                mobile,
            );
            queue.send(notification("push"), None);
            tokio::task::yield_now().await;
            queue.pause_mobile(true, false);
            queue.pause_mobile(false, true);
            queue.desktop_activity(crate::now_ms(), false);
            queue.desktop_activity(0, true);
            queue.all_sent().await;
            queue.send(notification("live"), None);
            let mut call = notification("call");
            call.call = true;
            queue.send(call, None);
            queue.pause_mobile(false, false);
            queue.send(notification("again"), None);
            queue.all_sent().await;
            let messages: Vec<_> = std::iter::from_fn(|| rx.try_recv().ok())
                .filter_map(|(_, event)| match event {
                    BackendEvent::Notify(n) => Some(n.text),
                    _ => None,
                })
                .collect();
            if mobile {
                assert_eq!(messages, ["call", "again"]);
            } else {
                assert_eq!(messages, ["push", "live", "call", "again"]);
            }
        }
    }

    #[tokio::test]
    async fn notifications_keep_their_order_and_do_not_wait_forever() {
        let (tx, rx) = async_channel::unbounded();
        let queue =
            NotificationQueue::start(EventSink::new(AccountId::generate(Protocol::Matrix), tx));
        let next = || async {
            match rx.recv().await.unwrap().1 {
                BackendEvent::Notify(n) => (n.text, n.picture.is_some()),
                other => panic!("{other:?}"),
            }
        };

        // Without a picture there is nothing to wait for.
        queue.send(notification("at once"), None);
        queue.all_sent().await;
        assert!(matches!(rx.try_recv(), Ok((_, BackendEvent::Notify(_)))));

        let (picture, first) = oneshot::channel();
        let (never, second) = oneshot::channel::<Vec<u8>>();
        let (broken, third) = oneshot::channel();
        let (failed, fourth) = oneshot::channel::<Vec<u8>>();
        queue.send(notification("picture"), Some(first));
        queue.send(notification("too slow"), Some(second));
        queue.send(notification("broken"), Some(third));
        queue.send(notification("failed"), Some(fourth));
        queue.send(notification("none"), None);
        broken.send(b"no picture".to_vec()).unwrap();
        drop(failed);
        tokio::task::yield_now().await;
        assert!(rx.try_recv().is_err());
        let moment = Duration::from_millis(20);
        assert!(timeout(moment, queue.all_sent()).await.is_err());
        picture.send(PICTURE.to_vec()).unwrap();
        assert_eq!(next().await, ("picture".into(), true));
        assert_eq!(next().await, ("too slow".into(), false));
        assert_eq!(next().await, ("broken".into(), false));
        assert_eq!(next().await, ("failed".into(), false));
        assert_eq!(next().await, ("none".into(), false));
        queue.all_sent().await;
        drop(never);
    }
}
