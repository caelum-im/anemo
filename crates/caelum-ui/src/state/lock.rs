// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Locking the app once its window was out of focus for a while (see
//! [`caelum_core::AppLock`]).

use std::time::Duration;

use caelum_core::{AppLock, LockKind, Storage};
use gpui::{Context, Task};
use web_time::{Instant, SystemTime};

use super::ChatState;
use crate::i18n::tr;

/// How long the window may be out of focus, or closed, without locking.
pub(crate) const GRACE: Duration = Duration::from_secs(15);

pub(super) struct Lock {
    kept: AppLock,
    /// Nothing shows until the user unlocks the app.
    locked: bool,
    /// The window has focus, whether or not it is locked.
    in_front: bool,
    left: Option<Left>,
    /// Locks once the window was out of focus for long enough.
    timer: Option<Task<()>>,
}

/// When the window lost focus. The first clock may stand still while the
/// device sleeps, and the user can set the second one.
struct Left(Instant, SystemTime);

impl Lock {
    /// A lock starts locked, unless the user just typed the passphrase that
    /// the browser build asks for at each start.
    pub fn load(storage: &Storage) -> Self {
        let kept = AppLock::load(storage.root());
        let opened = cfg!(target_family = "wasm") && storage.has_passphrase();
        Self {
            locked: kept.kind().is_some() && !opened,
            kept,
            in_front: true,
            left: None,
            timer: None,
        }
    }
}

impl ChatState {
    /// Whether the user has to unlock the app before it shows anything.
    pub(crate) fn locked(&self) -> bool {
        self.lock.locked
    }

    /// What unlocks the app, or `None` if it does not lock.
    pub(crate) fn lock_kind(&self) -> Option<LockKind> {
        self.lock.kept.kind()
    }

    /// The window gained or lost focus. Regaining it marks what arrived in
    /// the open conversation meanwhile as read, unless the app is locked.
    pub fn set_window_active(&mut self, active: bool, cx: &mut Context<Self>) {
        if self.lock.in_front != active {
            self.lock.in_front = active;
            if active {
                if self.was_away(cx) {
                    self.lock_now(cx);
                }
                self.lock.left = None;
                self.lock.timer = None;
            } else {
                self.leave(cx);
            }
        }
        self.follow_attention(cx);
    }

    /// Messages count as seen only while the window has focus and shows
    /// them.
    pub(super) fn follow_attention(&mut self, cx: &mut Context<Self>) {
        self.set_attention(self.lock.in_front && !self.lock.locked, cx);
    }

    /// Locks the app if its window was out of focus for too long. A call
    /// stays in sight until the window has focus again.
    pub(crate) fn lock_if_away(&mut self, cx: &mut Context<Self>) {
        if !self.lock.locked && self.calls.current.is_none() && self.was_away(cx) {
            self.lock_now(cx);
            self.follow_attention(cx);
        }
    }

    fn was_away(&self, cx: &Context<Self>) -> bool {
        self.lock_kind().is_some()
            && self.lock.left.as_ref().is_some_and(|Left(at, clock)| {
                let now = cx.background_executor().now();
                now.saturating_duration_since(*at) >= GRACE
                    || clock.elapsed().is_ok_and(|away| away >= GRACE)
            })
    }

    fn lock_now(&mut self, cx: &mut Context<Self>) {
        self.lock.locked = true;
        self.notify_ringing(cx);
        cx.notify();
    }

    /// Counts from now on how long the window is out of focus.
    fn leave(&mut self, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        self.lock.left = Some(Left(now, SystemTime::now()));
        self.lock.timer = self.lock_kind().map(|_| {
            let over = cx.background_executor().timer(GRACE);
            cx.spawn(async move |this, cx| {
                over.await;
                let _ = this.update(cx, |chat, cx| chat.lock_if_away(cx));
            })
        });
    }

    pub(crate) fn unlock(&mut self, cx: &mut Context<Self>) {
        self.lock.locked = false;
        // The system's own dialog may still have the focus.
        if !self.lock.in_front {
            self.leave(cx);
        }
        self.follow_attention(cx);
        cx.notify();
    }

    /// Reads a lock that could not be read again, and says what unlocks the
    /// app now.
    pub(crate) fn retry_lock(&mut self) -> Option<LockKind> {
        self.lock.kept.retry();
        self.lock_kind()
    }

    /// What to tell the user about a lock that cannot be read.
    pub(crate) fn lock_damage(&self) -> Option<String> {
        let (path, why) = self.lock.kept.damage()?;
        Some(tr!(
            "lock-app-lock-cannot-read",
            error = why,
            path = path.display().to_string()
        ))
    }

    /// Whether `password` unlocks the app.
    pub(crate) fn is_app_password(&self, password: &str) -> anyhow::Result<bool> {
        self.lock.kept.opens(password)
    }

    /// Has the device ask for what unlocks it from now on.
    pub(crate) fn lock_with_device(&mut self, cx: &mut Context<Self>) -> anyhow::Result<()> {
        self.lock.kept.use_device()?;
        self.unlock(cx);
        Ok(())
    }

    /// Asks for `password` from now on.
    pub(crate) fn lock_with_password(
        &mut self,
        password: &str,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        self.lock.kept.use_password(password)?;
        self.unlock(cx);
        Ok(())
    }

    pub(crate) fn remove_lock(&mut self, cx: &mut Context<Self>) -> anyhow::Result<()> {
        self.lock.kept.turn_off()?;
        self.unlock(cx);
        Ok(())
    }
}
