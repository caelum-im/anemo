// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Locking the app on this device, and keeping it out of screenshots.

use caelum_core::LockKind;
use gpui::{
    AppContext as _, Context, Entity, ParentElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _,
};
use gpui_base::input::InputState;

use super::SettingsPanel;
use crate::i18n::t;
use crate::theme::{Palette, Type as _};
use crate::widgets::{ButtonKind, button, radio_list, switch_row, text_field};
use crate::{DeviceAnswer, PlatformHooks, app_name};

/// The fewest characters an app password has.
const SHORTEST: usize = 4;

/// What the password fields are open for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Form {
    TurnOn,
    Change,
    TurnOff,
}

pub(super) struct LockForm {
    open: Option<Form>,
    /// The password there is, a new one, and that again.
    fields: [Entity<InputState>; 3],
    /// What came of the last change, and whether that went wrong.
    result: Option<(String, bool)>,
    /// The device is asking for what unlocks it.
    asking: bool,
}

impl LockForm {
    pub fn new(
        hooks: &PlatformHooks,
        window: &mut Window,
        cx: &mut Context<SettingsPanel>,
    ) -> Self {
        Self {
            open: None,
            fields: std::array::from_fn(|_| {
                let input = cx.new(|cx| InputState::new(window, cx).masked(true));
                hooks.bind_input(&input, crate::ime::Field::Secret, window, cx);
                input
            }),
            result: None,
            asking: false,
        }
    }

    /// The fields that Enter submits the form from.
    pub fn fields(&self) -> &[Entity<InputState>; 3] {
        &self.fields
    }
}

impl SettingsPanel {
    /// Closes the password fields, and forgets what was typed there. Returns
    /// whether they were open.
    pub(super) fn close_lock_form(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.app_lock.result = None;
        for input in &self.app_lock.fields {
            input.update(cx, |input, cx| input.set_value("", window, cx));
        }
        cx.notify();
        self.app_lock.open.take().is_some()
    }

    fn open_lock_form(&mut self, form: Form, window: &mut Window, cx: &mut Context<Self>) {
        self.close_lock_form(window, cx);
        self.app_lock.open = Some(form);
        let first = &self.app_lock.fields[(form == Form::TurnOn) as usize];
        first.update(cx, |input, cx| input.focus(window, cx));
    }

    /// Turns the lock on or off, which takes what unlocks the app.
    pub(crate) fn toggle_lock(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.app_lock.asking {
            return;
        }
        if self.close_lock_form(window, cx) {
            return;
        }
        match self.chat.read(cx).lock_kind() {
            Some(LockKind::Password) => self.open_lock_form(Form::TurnOff, window, cx),
            Some(LockKind::Device) => self.ask_device(false, window, cx),
            Some(LockKind::Damaged) => self.ask_device(false, window, cx),
            None if self.hooks.device_lock.is_some() => self.ask_device(true, window, cx),
            None => self.open_lock_form(Form::TurnOn, window, cx),
        }
    }

    /// Has the device ask for what unlocks it, then turns the lock `on` or
    /// off. Where the device has nothing set up or cannot ask, a password
    /// locks the app.
    fn ask_device(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.app_lock.asking = true;
        let why = match on {
            true => format!("Lock {}", app_name()),
            false => format!("Stop locking {}", app_name()),
        };
        let answer = self.hooks.ask_device(&why);
        cx.spawn_in(window, async move |this, cx| {
            let answer = answer.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.app_lock.asking = false;
                let changed = match (answer, on) {
                    (DeviceAnswer::Unlocked, true) => {
                        this.chat.update(cx, |chat, cx| chat.lock_with_device(cx))
                    }
                    (DeviceAnswer::Unlocked | DeviceAnswer::NotSetUp, false) => {
                        this.chat.update(cx, |chat, cx| chat.remove_lock(cx))
                    }
                    (DeviceAnswer::NotSetUp, true) => {
                        this.open_lock_form(Form::TurnOn, window, cx);
                        return;
                    }
                    (DeviceAnswer::Unavailable(why), true) => {
                        this.open_lock_form(Form::TurnOn, window, cx);
                        this.app_lock.result = Some((why, true));
                        return;
                    }
                    (DeviceAnswer::Unavailable(why), false) => {
                        this.app_lock.result = Some((why, true));
                        cx.notify();
                        return;
                    }
                    (DeviceAnswer::Interrupted, _) => {
                        cx.notify();
                        return;
                    }
                    (DeviceAnswer::Refused(why), _) => {
                        this.app_lock.result = why.map(|why| (why, true));
                        cx.notify();
                        return;
                    }
                };
                this.app_lock.result = changed.err().map(|e| (format!("{e:#}"), true));
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Does what the password fields are open for.
    pub(super) fn submit_lock(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = self.app_lock.open else {
            return;
        };
        let [current, new, repeat] = self
            .app_lock
            .fields
            .each_ref()
            .map(|input| input.read(cx).value().to_string());
        let done = self.change_lock(form, &current, &new, &repeat, cx);
        if done.is_ok() {
            self.close_lock_form(window, cx);
        }
        self.app_lock.result = Some(match done {
            Ok(text) => (text.to_owned(), false),
            Err(e) => (format!("{e:#}"), true),
        });
        cx.notify();
    }

    fn change_lock(
        &mut self,
        form: Form,
        current: &str,
        new: &str,
        repeat: &str,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<&'static str> {
        if form != Form::TurnOff {
            if new.chars().count() < SHORTEST {
                anyhow::bail!("Choose a password of at least {SHORTEST} characters.");
            }
            if new != repeat {
                anyhow::bail!("The new passwords do not match.");
            }
        }
        if form != Form::TurnOn && !self.chat.read(cx).is_app_password(current)? {
            anyhow::bail!("That is not the current app password.");
        }
        self.chat.update(cx, |chat, cx| match form {
            Form::TurnOn => chat.lock_with_password(new, cx).map(|()| "The lock is on."),
            Form::Change => chat
                .lock_with_password(new, cx)
                .map(|()| "The app password is changed."),
            Form::TurnOff => chat.remove_lock(cx).map(|()| "The lock is off."),
        })
    }

    /// Types into the password fields and submits them.
    #[cfg(test)]
    pub fn try_lock(
        &mut self,
        fields: [&str; 3],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<String, String> {
        for (input, text) in self.app_lock.fields.iter().zip(fields) {
            input.update(cx, |input, cx| input.set_value(text.to_owned(), window, cx));
        }
        self.submit_lock(window, cx);
        let (text, wrong) = self.app_lock.result.clone().unwrap();
        if wrong { Err(text) } else { Ok(text) }
    }

    #[cfg(test)]
    pub fn asks_for_lock_password(&self) -> bool {
        self.app_lock.open.is_some()
    }

    pub(super) fn render_app_lock(
        &self,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let kind = self.chat.read(cx).lock_kind();
        let asks_for = match (&self.hooks.device_lock, kind) {
            (Some(device), None | Some(LockKind::Device | LockKind::Damaged)) => device.asks_for,
            _ => "your app password",
        };
        let seconds = crate::state::LOCK_GRACE.as_secs();
        let meaning = format!(
            "{} asks for {asks_for} when it starts, and when you come back to it after more \
             than {seconds} seconds. Notifications still show messages.",
            app_name()
        );
        let form = self.app_lock.open;
        let mut column = div().flex().flex_col().gap_3().child(
            radio_list().child(
                switch_row(
                    "app-lock",
                    t("lock-toggle"),
                    meaning,
                    kind.is_some(),
                    palette,
                )
                .on_click(cx.listener(|this, _, window, cx| this.toggle_lock(window, cx))),
            ),
        );
        if let Some(form) = form {
            if form != Form::TurnOff {
                column = column.child(div().t_small().text_color(palette.muted_foreground).child(
                    format!(
                        "{} cannot tell you this password, nor set a new one without it.",
                        app_name()
                    ),
                ));
            }
            let fields = [
                ("app-lock-current", "Current app password"),
                ("app-lock-new", "New app password"),
                ("app-lock-repeat", "New app password again"),
            ];
            let wanted = match form {
                Form::TurnOn => 1..3,
                Form::Change => 0..3,
                Form::TurnOff => 0..1,
            };
            for at in wanted {
                let (id, label) = fields[at];
                let input = &self.app_lock.fields[at];
                column = column.child(text_field(id, label, input, palette, window, cx));
            }
        }
        if let Some((text, wrong)) = &self.app_lock.result {
            let color = match wrong {
                true => palette.destructive,
                false => palette.brand,
            };
            column = column.child(div().t_small().text_color(color).child(text.clone()));
        }
        let buttons = div().flex().flex_wrap().gap_2();
        match form {
            Some(form) => column.child(
                buttons
                    .child(button(
                        "app-lock-submit",
                        match form {
                            Form::TurnOn => "Turn on",
                            Form::Change => "Change password",
                            Form::TurnOff => "Turn off",
                        },
                        ButtonKind::Secondary,
                        palette,
                        cx.listener(|this, _, window, cx| this.submit_lock(window, cx)),
                    ))
                    .child(button(
                        "app-lock-cancel",
                        t("cancel"),
                        ButtonKind::Outline,
                        palette,
                        cx.listener(|this, _, window, cx| {
                            this.close_lock_form(window, cx);
                        }),
                    )),
            ),
            None => column.when(kind == Some(LockKind::Password), |d| {
                d.child(buttons.child(button(
                    "app-lock-change",
                    "Change password",
                    ButtonKind::Secondary,
                    palette,
                    cx.listener(|this, _, window, cx| {
                        this.open_lock_form(Form::Change, window, cx)
                    }),
                )))
            }),
        }
    }

    pub(super) fn render_screenshots(
        &self,
        hooks: &crate::ScreenshotHooks,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let blocked = (hooks.blocked)();
        radio_list().child(
            switch_row(
                "block-screenshots",
                t("screenshots-toggle"),
                format!(
                    "{} is black in screenshots, recordings, shared screens and the recent apps",
                    app_name()
                ),
                blocked,
                palette,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(hooks) = &this.hooks.screenshots {
                    (hooks.block)(!blocked);
                }
                cx.notify();
            })),
        )
    }
}
