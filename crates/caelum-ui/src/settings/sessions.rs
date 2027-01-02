// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Where the user is signed in, and what happens while they are nowhere.

use caelum_core::{AccountCommand, BackendCommand, Device, EncryptionCommand, ResetAuth};
use gpui::IntoElement as _;
use gpui::prelude::FluentBuilder as _;
use gpui::{AnyElement, Context, FontWeight, ParentElement as _, Styled as _, Window, div};

use super::{SettingsPanel, answers, field_with_button, save_field};
use crate::i18n::{t, tr};
use crate::icons::{Icon, icon};
use crate::state::{Account, WhileAway};
use crate::theme::{Palette, Type as _};
use crate::widgets::{ButtonKind, button, selectable, tag, text_field};
use crate::zoom::px;

/// "active today 14:05", "active yesterday" or "active on Mar 3": when a
/// session was last in use.
pub(crate) fn last_seen(ms: i64) -> String {
    use crate::times::written;
    use chrono::{Datelike as _, Local};
    let Some(at) = crate::times::local(ms) else {
        return String::new();
    };
    let now = Local::now();
    match (now.date_naive() - at.date_naive()).num_days() {
        ..=0 => tr!("seen-today", time = crate::times::format_time(ms)),
        1 => t("seen-yesterday").to_owned(),
        2..=6 => tr!("seen-on", day = written(at, "%A")),
        _ if at.year() == now.year() => tr!("seen-on", day = written(at, t("date-short"))),
        _ => tr!("seen-on", day = crate::times::format_date(ms)),
    }
}

impl SettingsPanel {
    pub(super) fn save_device_name(&mut self, cx: &mut Context<Self>) {
        let Some(device) = self.renaming.take() else {
            return;
        };
        let name = self.device_name.read(cx).value().trim().to_owned();
        if !name.is_empty() {
            self.send(
                BackendCommand::Account(AccountCommand::RenameDevice { device, name }),
                cx,
            );
        }
        cx.notify();
    }

    fn sign_out(&mut self, device: String, password: Option<String>, cx: &mut Context<Self>) {
        self.send(
            AccountCommand::SignOutDevices {
                devices: vec![device],
                password,
            },
            cx,
        );
    }

    pub(super) fn sign_out_with_password(&mut self, cx: &mut Context<Self>) {
        let password = self.password.read(cx).value().to_string();
        if let (Some(device), false) = (self.signing_out.clone(), password.is_empty()) {
            self.sign_out(device, Some(password), cx);
        }
    }

    /// Asks for the recovery key, to keep messages readable that come while
    /// the user is signed out.
    fn ask_recovery_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.keeping_messages = true;
        self.recovery_key.update(cx, |input, cx| {
            input.set_value("", window, cx);
            input.focus(window, cx);
        });
        cx.notify();
    }

    /// Does so with the recovery key typed.
    pub(super) fn keep_messages(&mut self, cx: &mut Context<Self>) {
        let recovery_key = self.recovery_key.read(cx).value().trim().to_owned();
        if !recovery_key.is_empty() {
            self.set_while_away(EncryptionCommand::TakeKeysWhileAway { recovery_key }, cx);
        }
    }

    fn set_while_away(&mut self, command: EncryptionCommand, cx: &mut Context<Self>) {
        if let Some(id) = &self.open {
            self.chat.update(cx, |chat, cx| {
                chat.set_while_away(id, command);
                cx.notify();
            });
        }
    }

    /// Types a recovery key to keep messages readable, and submits it.
    #[cfg(test)]
    pub fn try_keeping_messages(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.ask_recovery_key(window, cx);
        self.recovery_key
            .update(cx, |input, cx| input.set_value(key.to_owned(), window, cx));
        self.keep_messages(cx);
    }

    pub(super) fn render_sessions(
        &self,
        account: &Account,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let muted = palette.muted_foreground;
        let mut list = div().flex().flex_col().gap_2();
        match &account.login.devices {
            None => {
                list = list.child(div().t_small().text_color(muted).child(t("loading")));
            }
            Some(Err(error)) => {
                list = list.child(
                    div()
                        .t_small()
                        .text_color(palette.destructive)
                        .child(tr!("sessions-couldnt-list-sessions", error = error)),
                );
            }
            Some(Ok(devices)) => {
                for device in devices {
                    list = list.child(self.render_device(device, account, palette, window, cx));
                }
            }
        }
        list
    }

    /// Whether messages that come while the user is signed out everywhere can
    /// be read later.
    pub(super) fn render_while_away(
        &self,
        state: &WhileAway,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui::Div {
        // Turned on by now.
        let asking = self.keeping_messages && !state.on;
        let list = self.render_switch_in(
            "while-away",
            t("sessions-keep-new-messages-readable"),
            t("sessions-server-holds-keys-recovery"),
            state.on || asking,
            palette,
            cx,
            move |this, on, window, cx| {
                this.keeping_messages = false;
                if on {
                    this.ask_recovery_key(window, cx);
                } else if !asking {
                    this.set_while_away(EncryptionCommand::StopKeysWhileAway, cx);
                }
            },
        );
        let mut column = div().flex().flex_col().gap_3().child(list);
        if asking && !state.busy {
            column = column.child(field_with_button(
                "while-away-key",
                t("sessions-recovery-key"),
                &self.recovery_key,
                t("turn-on"),
                palette,
                window,
                cx,
                |this, cx| this.keep_messages(cx),
            ));
        }
        let note = match &state.failed {
            _ if state.busy => Some((t("sessions-moment"), palette.muted_foreground)),
            Some(reason) => Some((reason.as_str(), palette.destructive)),
            None => None,
        };
        column.when_some(note, |d, (text, color)| {
            d.child(div().t_small().text_color(color).child(text.to_owned()))
        })
    }

    pub(super) fn render_sign_out_everywhere(
        &self,
        account: &Account,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let column = div().flex().flex_col().gap_3();
        if !self.ending_all {
            return column
                .child(
                    div()
                        .t_small()
                        .text_color(palette.muted_foreground)
                        .child(t("sessions-end-sessions-once-device")),
                )
                .child(div().flex().child(button(
                    "settings-sign-out-everywhere",
                    t("sessions-sign-out-everywhere"),
                    ButtonKind::Danger,
                    palette,
                    cx.listener(|this, _, _, cx| {
                        this.ending_all = true;
                        cx.notify();
                    }),
                )));
        }
        let mut question = tr!("sessions-end-all-ask", user = account.user_id.as_str());
        // The server drops all that signing in made.
        let away = account.crypto.while_away.as_ref();
        if away.is_some_and(|away| away.on) {
            question = format!("{question} {}", t("sessions-end-all-away"));
        }
        column
            .p_3()
            .rounded(px(10.))
            .bg(palette.destructive.opacity(0.1))
            .child(
                div()
                    .t_small()
                    .text_color(palette.foreground)
                    .child(question),
            )
            .child(answers(vec![
                button(
                    "settings-sign-out-everywhere-cancel",
                    t("cancel"),
                    ButtonKind::Outline,
                    palette,
                    cx.listener(|this, _, _, cx| this.back(false, cx)),
                )
                .into_any_element(),
                button(
                    "settings-sign-out-everywhere-confirm",
                    t("part-sign-out-everywhere"),
                    ButtonKind::Danger,
                    palette,
                    cx.listener(|this, _, _, cx| {
                        this.ending_all = false;
                        this.send(AccountCommand::SignOutEverywhere, cx);
                        cx.notify();
                    }),
                )
                .into_any_element(),
            ]))
    }

    fn render_device(
        &self,
        device: &Device,
        account: &Account,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let muted = palette.muted_foreground;
        let name = device.name.clone().unwrap_or_else(|| device.id.clone());
        // A session without a name goes by its ID, which then is not
        // repeated under it.
        let mut detail: Vec<String> = device.name.iter().map(|_| device.id.clone()).collect();
        if let Some(ms) = device.last_seen_ms {
            detail.push(last_seen(ms));
        }
        if let Some(ip) = &device.last_seen_ip {
            detail.push(ip.clone());
        }
        let (badge_icon, badge_color, badge) = match device.verified {
            Some(true) => (Icon::ShieldCheck, palette.brand, t("sessions-verified")),
            Some(false) => (
                Icon::ShieldAlert,
                palette.destructive,
                t("sessions-not-verified"),
            ),
            None => (Icon::Shield, muted, t("unknown")),
        };
        let id = device.id.clone();
        let renaming = self.renaming.as_ref() == Some(&device.id);
        let signing_out = self.signing_out.as_ref() == Some(&device.id);
        let mut row = div()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded(px(10.))
            .border_1()
            .border_color(palette.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(icon(Icon::MonitorSmartphone, 18., palette.foreground))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .truncate()
                                            .t_small()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(palette.foreground)
                                            .child(name.clone()),
                                    )
                                    .when(device.current, |d| {
                                        d.child(tag(
                                            t("page-device"),
                                            palette.brand_wash,
                                            palette.brand,
                                        ))
                                    }),
                            )
                            .child(
                                selectable(
                                    gpui::ElementId::Name(format!("device-{}", device.id).into()),
                                    detail.join(" · "),
                                )
                                .truncate()
                                .t_meta()
                                .text_color(muted),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap_1()
                            .child(icon(badge_icon, 14., badge_color))
                            .child(div().t_meta().text_color(badge_color).child(badge)),
                    ),
            );
        if renaming {
            row = row.child(save_field(
                "device-name",
                t("sessions-session-name"),
                &self.device_name,
                &name,
                palette,
                window,
                cx,
                |this, cx| this.save_device_name(cx),
            ));
        } else if signing_out {
            let needs = account.login.sign_out_needs.clone();
            let mut confirm = div()
                .flex()
                .flex_col()
                .gap_3()
                .p_3()
                .rounded(px(10.))
                .bg(palette.destructive.opacity(0.1));
            match needs {
                Some(ResetAuth::Password { retry }) => {
                    confirm = confirm
                        .child(
                            div()
                                .t_small()
                                .text_color(palette.foreground)
                                .child(if retry {
                                    t("sessions-password-not-right-try")
                                } else {
                                    t("sessions-enter-password-sign-session")
                                }),
                        )
                        .child(text_field(
                            "device-password",
                            t("part-password"),
                            &self.password,
                            palette,
                            window,
                            cx,
                        ))
                        .child(answers(vec![
                            button(
                                "device-signout-cancel",
                                t("cancel"),
                                ButtonKind::Outline,
                                palette,
                                cx.listener(|this, _, _, cx| this.back(false, cx)),
                            )
                            .into_any_element(),
                            button(
                                "device-signout-password",
                                t("sign-out"),
                                ButtonKind::Danger,
                                palette,
                                cx.listener(|this, _, _, cx| this.sign_out_with_password(cx)),
                            )
                            .into_any_element(),
                        ]));
                }
                Some(ResetAuth::Approve(url)) => {
                    confirm = confirm
                        .child(
                            div()
                                .t_small()
                                .text_color(palette.foreground)
                                .child(t("sessions-server-signs-sessions-out")),
                        )
                        .child(answers(vec![
                            button(
                                "device-signout-open",
                                t("open-again"),
                                ButtonKind::Outline,
                                palette,
                                cx.listener(move |this, _, _, cx| this.hooks.open_url(&url, cx)),
                            )
                            .into_any_element(),
                            button(
                                "device-signout-refresh",
                                t("sessions-refresh"),
                                ButtonKind::Primary,
                                palette,
                                cx.listener(|this, _, _, cx| {
                                    this.signing_out = None;
                                    if let Some(id) = this.open.clone() {
                                        this.chat.update(cx, |chat, cx| chat.list_devices(&id, cx));
                                    }
                                }),
                            )
                            .into_any_element(),
                        ]));
                }
                None => {
                    let id = id.clone();
                    confirm = confirm
                        .child(
                            div()
                                .t_small()
                                .text_color(palette.foreground)
                                .child(tr!("sessions-sign-out-stops-getting", name = name)),
                        )
                        .child(answers(vec![
                            button(
                                "device-signout-cancel",
                                t("cancel"),
                                ButtonKind::Outline,
                                palette,
                                cx.listener(|this, _, _, cx| this.back(false, cx)),
                            )
                            .into_any_element(),
                            button(
                                "device-signout-confirm",
                                t("sign-out"),
                                ButtonKind::Danger,
                                palette,
                                cx.listener(move |this, _, _, cx| {
                                    this.sign_out(id.clone(), None, cx)
                                }),
                            )
                            .into_any_element(),
                        ]));
                }
            }
            row = row.child(confirm);
        } else {
            let rename_id = id.clone();
            let rename_name = name.clone();
            row = row.child(
                div()
                    .flex()
                    .gap_2()
                    .child(button(
                        gpui::ElementId::Name(format!("device-rename-{id}").into()),
                        t("rename"),
                        ButtonKind::Outline,
                        palette,
                        cx.listener(move |this, _, window, cx| {
                            this.renaming = Some(rename_id.clone());
                            this.signing_out = None;
                            let name = rename_name.clone();
                            this.device_name.update(cx, |input, cx| {
                                input.set_value(name, window, cx);
                                input.focus(window, cx);
                            });
                            cx.notify();
                        }),
                    ))
                    .when(!device.current, |d| {
                        let id = id.clone();
                        d.child(
                            button(
                                gpui::ElementId::Name(format!("device-signout-{id}").into()),
                                t("sign-out"),
                                ButtonKind::Outline,
                                palette,
                                cx.listener(move |this, _, window, cx| {
                                    this.signing_out = Some(id.clone());
                                    this.renaming = None;
                                    this.password.update(cx, |input, cx| {
                                        input.set_value("", window, cx);
                                    });
                                    if let Some(account) = this.open.clone() {
                                        this.chat.update(cx, |chat, cx| {
                                            chat.cancel_sign_out(&account, cx)
                                        });
                                    }
                                    cx.notify();
                                }),
                            )
                            .text_color(palette.destructive),
                        )
                    }),
            );
        }
        row.into_any_element()
    }
}
