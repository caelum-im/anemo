// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! What shows in place of everything else while the app is locked.

use std::time::Duration;

use caelum_core::LockKind;
use gpui::{
    AnyElement, AppContext as _, Context, Entity, FocusHandle, Focusable as _,
    InteractiveElement as _, IntoElement, ParentElement as _, Styled as _, Window, div,
};
use gpui_base::input::InputState;
use web_time::Instant;

use super::CaelumApp;
use crate::i18n::t;
use crate::icons::{Icon, icon};
use crate::theme::{Palette, Type as _};
use crate::widgets::{ButtonKind, announced, button, text_field};
use crate::zoom::px;
use crate::{DeviceAnswer, PlatformHooks, app_name};

/// The window may get the focus back from the device's own dialog this long
/// after the user turned that down. Later, they come back to the app.
const DIALOG_CLOSES: Duration = Duration::from_secs(1);

pub(super) struct LockScreen {
    pub password: Entity<InputState>,
    /// Why the app did not unlock.
    problem: Option<String>,
    /// The device is asking for what unlocks it.
    asking: bool,
    /// The user turned that down, so it asks again only once they want it
    /// to or come back to the app.
    waits: bool,
    /// When the user turned it down; `None` if the system did.
    refused: Option<Instant>,
    shown: bool,
    /// What had the focus before.
    beneath: Option<FocusHandle>,
}

impl LockScreen {
    pub fn new(hooks: &PlatformHooks, window: &mut Window, cx: &mut Context<CaelumApp>) -> Self {
        let password = cx.new(|cx| InputState::new(window, cx).masked(true));
        hooks.bind_input(&password, crate::ime::Field::Secret, window, cx);
        Self {
            password,
            problem: None,
            asking: false,
            waits: false,
            refused: None,
            shown: false,
            beneath: None,
        }
    }

    /// Whether [`CaelumApp::follow_lock`] knows that the app is locked.
    pub fn shows(&self) -> bool {
        self.shown
    }
}

impl CaelumApp {
    /// The window gained or lost focus. Whoever comes back to the app is asked
    /// again, but not as the dialog that they just turned down closes.
    pub(super) fn lock_seen(&mut self, active: bool, cx: &mut Context<Self>) {
        if self.lock.asking {
            return;
        }
        let now = cx.background_executor().now();
        let closes = |at: Instant| now.saturating_duration_since(at) < DIALOG_CLOSES;
        // Without the dialog, losing the focus is leaving the app.
        if !active || !self.lock.refused.is_some_and(closes) {
            self.lock.waits = false;
        }
    }

    /// Shows the lock or takes it away, and has the device ask for what
    /// unlocks it once the user is there.
    pub(super) fn follow_lock(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chat = self.chat.read(cx);
        let (locked, kind) = (chat.locked(), chat.lock_kind());
        if self.lock.shown != locked {
            self.lock.shown = locked;
            self.lock.problem = None;
            self.lock
                .password
                .update(cx, |input, cx| input.set_value("", window, cx));
            if locked {
                self.lock.waits = false;
                self.lock.beneath = match self.camera.is_some() {
                    true => self.close_camera_to_lock(),
                    false => window.focused(cx),
                };
                // Nothing is left to stop them with.
                self.pause_film(cx);
                self.end_media();
                self.focus_idle(window, cx);
            } else {
                let before = self.lock.beneath.take();
                window.focus(before.as_ref().unwrap_or(&self.focus), cx);
            }
            cx.notify();
        }
        let asks = matches!(kind, Some(LockKind::Device | LockKind::Damaged));
        if window.is_window_active() && locked && asks && !self.lock.waits {
            self.ask_device(window, cx);
        }
    }

    /// Focuses what keys go to when nothing else has the focus.
    pub(super) fn focus_idle(&self, window: &mut Window, cx: &mut Context<Self>) {
        let chat = self.chat.read(cx);
        let types = chat.locked() && chat.lock_kind() == Some(LockKind::Password);
        let focus = match types {
            true => self.lock.password.focus_handle(cx),
            false => self.focus.clone(),
        };
        window.focus(&focus, cx);
    }

    fn ask_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.lock.asking {
            return;
        }
        self.lock.asking = true;
        self.lock.problem = None;
        let answer = self.hooks.ask_device(&format!("Unlock {}", app_name()));
        cx.spawn_in(window, async move |this, cx| {
            let answer = answer.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.lock.asking = false;
                match answer {
                    DeviceAnswer::Unlocked => {
                        this.chat.update(cx, |chat, cx| chat.unlock(cx));
                        window.activate_window();
                    }
                    // It may have been a password that locked the app.
                    DeviceAnswer::NotSetUp | DeviceAnswer::Unavailable(_)
                        if this.chat.read(cx).lock_kind() == Some(LockKind::Damaged) =>
                    {
                        this.lock_refused(this.chat.read(cx).lock_damage(), cx);
                    }
                    // Whoever takes that away has to unlock the device for it.
                    DeviceAnswer::NotSetUp => this.chat.update(cx, |chat, cx| {
                        chat.notice = Some(format!(
                            "This device has nothing set up to unlock {} with, so it opened. \
                             Settings, App lock changes this.",
                            app_name()
                        ));
                        chat.unlock(cx);
                    }),
                    DeviceAnswer::Unavailable(why) => this.lock_refused(Some(why), cx),
                    DeviceAnswer::Refused(why) => this.lock_refused(why, cx),
                    // Asked again once they are back, rather than over and
                    // over.
                    DeviceAnswer::Interrupted => {
                        this.lock.waits = true;
                        this.lock.refused = None;
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn lock_refused(&mut self, why: Option<String>, cx: &mut Context<Self>) {
        self.lock.waits = true;
        self.lock.refused = Some(cx.background_executor().now());
        self.lock.problem = why;
    }

    /// Unlocks the app with the password typed, or has the device ask again.
    pub(super) fn try_unlock(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chat = self.chat.read(cx);
        if !chat.locked() {
            return;
        }
        match chat.lock_kind() {
            Some(LockKind::Device) => return self.ask_device(window, cx),
            Some(LockKind::Damaged) => {
                match self.chat.update(cx, |chat, _| chat.retry_lock()) {
                    None => self.chat.update(cx, |chat, cx| chat.unlock(cx)),
                    Some(LockKind::Password) => {
                        self.lock.problem = None;
                        self.focus_idle(window, cx);
                        cx.notify();
                    }
                    Some(LockKind::Device | LockKind::Damaged) => self.ask_device(window, cx),
                }
                return;
            }
            Some(LockKind::Password) | None => {}
        }
        let typed = self.lock.password.read(cx).value().to_string();
        match chat.is_app_password(&typed) {
            Ok(true) => self.chat.update(cx, |chat, cx| chat.unlock(cx)),
            Ok(false) => self.lock.problem = Some("That is not the app password.".to_owned()),
            Err(e) => self.lock.problem = Some(format!("{e:#}")),
        }
        self.lock
            .password
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    pub(super) fn render_lock(
        &self,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let password = self.chat.read(cx).lock_kind() == Some(LockKind::Password);
        let mut column = div()
            .flex()
            .flex_col()
            .gap_4()
            .w_full()
            .max_w(px(320.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(icon(Icon::LockKeyhole, 32., palette.muted_foreground))
                    .child(div().t_heading().child(app_name()))
                    .child(
                        div()
                            .t_small()
                            .text_color(palette.muted_foreground)
                            .child(t("lock-title")),
                    ),
            );
        if password {
            column = column.child(text_field(
                "unlock-password",
                t("lock-password"),
                &self.lock.password,
                palette,
                window,
                cx,
            ));
        }
        if let Some(problem) = &self.lock.problem {
            column = column.child(announced(
                div()
                    .id("unlock-problem")
                    .t_small()
                    .text_color(palette.destructive)
                    .child(problem.clone()),
            ));
        }
        let column = column.child(button(
            "unlock",
            t("lock-open"),
            ButtonKind::Primary,
            palette,
            cx.listener(|this, _, window, cx| this.try_unlock(window, cx)),
        ));
        let screen = div()
            .id("lock-screen")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(palette.background)
            .text_color(palette.foreground)
            .font(crate::theme::ui_font(cx));
        self.hooks
            .pad_dialog(screen, 24.)
            .child(column)
            .into_any_element()
    }
}
