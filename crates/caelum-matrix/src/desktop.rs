// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Private, account-wide mobile notification preference and last desktop input.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::Result;
use caelum_core::NotificationQueue;
use caelum_core::rt;
use matrix_sdk::Client;
use matrix_sdk::ruma::events::{GlobalAccountDataEvent, macros::EventContent};
use serde::{Deserialize, Serialize};
use tokio::sync::watch;

use crate::error::SdkResult as _;

#[derive(Clone, Debug, Deserialize, Serialize, EventContent)]
#[ruma_event(type = "im.caelum.pause_mobile", kind = GlobalAccountData)]
struct PauseMobileEventContent {
    enabled: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, EventContent)]
#[ruma_event(type = "im.caelum.desktop_activity", kind = GlobalAccountData)]
struct DesktopActivityEventContent {
    at_ms: i64,
}

pub struct Desktop {
    pub preference: Arc<Preference>,
    activity: watch::Sender<i64>,
    // Dropping the session stops both the startup retries and the writer.
    _tasks: rt::JoinSet<()>,
}

pub struct Preference {
    queue: NotificationQueue,
    revision: Mutex<u64>,
}

impl Preference {
    fn revision(&self) -> u64 {
        *self.revision.lock().unwrap()
    }

    // Even an event repeating the same value supersedes an in-flight write.
    fn apply(&self, enabled: bool, expected: Option<u64>) {
        let mut revision = self.revision.lock().unwrap();
        if expected.is_none_or(|expected| expected == *revision) {
            *revision += 1;
            self.queue.pause_mobile(enabled, false);
        }
    }

    async fn load<F: Future<Output = Result<bool>>>(&self, fetch: impl Fn() -> F) {
        let mut delay = crate::SYNC_AGAIN;
        while self.revision() == 0 {
            match fetch().await {
                Ok(enabled) => {
                    self.apply(enabled, Some(0));
                    return;
                }
                Err(error) => log::debug!("reading mobile notification preference: {error}"),
            }
            rt::time::sleep(delay).await;
            delay = (delay * 2).min(Duration::from_secs(60));
        }
    }

    pub async fn set(&self, client: &Client, enabled: bool) -> Result<()> {
        let before = self.revision();
        client
            .account()
            .set_account_data(PauseMobileEventContent { enabled })
            .await
            .into_anyhow()?;
        self.apply(enabled, Some(before));
        Ok(())
    }
}

impl Desktop {
    pub fn active(&self, at: i64) {
        if self.preference.queue.pauses_mobile() {
            self.activity.send_replace(at);
        }
    }
}

// Only one PUT at a time. While it is pending, keep just the newest sample.
async fn publish<F: Future<Output = ()>>(
    mut samples: watch::Receiver<i64>,
    mut write: impl FnMut(i64) -> F,
) {
    while samples.changed().await.is_ok() {
        let at = *samples.borrow_and_update();
        write(at).await;
    }
}

pub fn follow(client: &Client, queue: NotificationQueue) -> Desktop {
    let mut tasks = rt::JoinSet::new();
    let preference = Arc::new(Preference {
        queue: queue.clone(),
        revision: Mutex::new(0),
    });
    let settings = preference.clone();
    client.add_event_handler(
        move |event: GlobalAccountDataEvent<PauseMobileEventContent>| {
            settings.apply(event.content.enabled, None);
            async {}
        },
    );
    // A push may be processed before the first incremental sync, which
    // also omits unchanged account data.
    let account = client.account();
    if cfg!(target_os = "android") {
        let activity = queue.clone();
        client.add_event_handler(
            move |event: GlobalAccountDataEvent<DesktopActivityEventContent>| {
                activity.desktop_activity(event.content.at_ms, false);
                async {}
            },
        );
        let account = client.account();
        let activity = queue.clone();
        tasks.spawn(async move {
            let data = account
                .fetch_account_data_static::<DesktopActivityEventContent>()
                .await;
            let at = data.ok().flatten().and_then(|raw| raw.deserialize().ok());
            activity.desktop_activity(at.map_or(0, |c| c.at_ms), true);
        });
    }
    let startup = preference.clone();
    tasks.spawn(async move {
        startup
            .load(|| async {
                let data = account
                    .fetch_account_data_static::<PauseMobileEventContent>()
                    .await
                    .into_anyhow()?;
                Ok(data
                    .map(|raw| raw.deserialize())
                    .transpose()?
                    .is_some_and(|c| c.enabled))
            })
            .await;
    });

    let (activity, samples) = watch::channel(0);
    let client = client.clone();
    tasks.spawn(async move {
        publish(samples, |at| write_activity(&client, &queue, at)).await;
    });
    Desktop {
        preference,
        activity,
        _tasks: tasks,
    }
}

async fn write_activity(client: &Client, queue: &NotificationQueue, at_ms: i64) {
    if queue.pauses_mobile()
        && let Err(error) = client
            .account()
            .set_account_data(DesktopActivityEventContent { at_ms })
            .await
    {
        log::debug!("sharing desktop activity: {error}");
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use caelum_core::{AccountEvent, AccountId, BackendEvent, EventSink};

    use super::*;

    fn preference() -> (
        Preference,
        async_channel::Receiver<(AccountId, BackendEvent)>,
    ) {
        let (tx, rx) = async_channel::unbounded();
        let events = EventSink::new(AccountId("mx-1".into()), tx);
        (
            Preference {
                queue: NotificationQueue::start(events),
                revision: Mutex::new(0),
            },
            rx,
        )
    }

    #[tokio::test(start_paused = true)]
    async fn startup_retries_without_reporting_a_failed_read_as_disabled() {
        let (setting, events) = preference();
        let attempts = Cell::new(0);
        setting
            .load(|| async {
                attempts.set(attempts.get() + 1);
                if attempts.get() == 1 {
                    anyhow::bail!("offline");
                }
                assert!(events.is_empty());
                Ok(true)
            })
            .await;
        assert_eq!(attempts.get(), 2);
        assert!(matches!(
            events.try_recv(),
            Ok((_, BackendEvent::Account(AccountEvent::PauseMobile(true))))
        ));
    }

    #[tokio::test]
    async fn sync_supersedes_both_pending_reads_and_delayed_saves() {
        let (setting, _) = preference();
        setting
            .load(|| async {
                setting.apply(false, None);
                Ok(true)
            })
            .await;
        assert!(!setting.queue.pauses_mobile());
        let before = setting.revision();
        setting.apply(false, None);
        setting.apply(true, Some(before));
        assert!(!setting.queue.pauses_mobile());
        setting.apply(true, Some(setting.revision()));
        assert!(setting.queue.pauses_mobile());
    }

    #[tokio::test]
    async fn a_slow_write_is_followed_by_only_the_latest_sample() {
        let (tx, rx) = watch::channel(0);
        tx.send_replace(1);
        let mut sender = Some(tx);
        let mut written = Vec::new();
        publish(rx, |at| {
            if let Some(tx) = sender.take() {
                tx.send_replace(2);
                tx.send_replace(3);
            }
            written.push(at);
            tokio::task::yield_now()
        })
        .await;
        assert_eq!(written, [1, 3]);
    }
}
