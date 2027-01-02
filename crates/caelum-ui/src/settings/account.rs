// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! The account itself: its addresses, its password, help with it and closing it.

use caelum_core::{AccountCommand, BackendCommand, LinkedAddress, ServerSupport, SupportRole};
use gpui::IntoElement as _;
use gpui::{
    Context, FontWeight, InteractiveElement as _, ParentElement as _, SharedString, Styled as _,
    Window, div,
};

use super::{SettingsEvent, SettingsPanel, answers, field_with_button};
use crate::i18n::{t, tr};
use crate::icons::{Icon, icon};
use crate::layout::{Edge as _, row_gap};
use crate::motion::HoverFadeExt as _;
use crate::state::{Account, Linking};
use crate::theme::{Palette, Type as _, space};
use crate::widgets::{ButtonKind, button, selectable, text_field};
use crate::zoom::px;

impl SettingsPanel {
    /// Has the server send a message to the address typed.
    pub(super) fn add_address(&mut self, cx: &mut Context<Self>) {
        let typed = self.address.read(cx).value().to_string();
        let Some(id) = self.open.clone().filter(|_| !typed.trim().is_empty()) else {
            return;
        };
        self.chat.update(cx, |chat, cx| {
            match LinkedAddress::parse(&typed) {
                Some(address) => chat.link_address(&id, AccountCommand::AddAddress(address)),
                None => chat.linking_failed(&id, t("account-enter-email-address-phone")),
            }
            cx.notify();
        });
    }

    /// Links the address, with the code and the password typed.
    pub(super) fn confirm_address(&mut self, cx: &mut Context<Self>) {
        let code = self.address_code.read(cx).value().trim().to_owned();
        let password = self.address_password.read(cx).value().to_string();
        let Some(id) = self.open.clone().filter(|_| !password.is_empty()) else {
            return;
        };
        let command = AccountCommand::ConfirmAddress {
            code: (!code.is_empty()).then_some(code),
            password,
        };
        self.chat.update(cx, |chat, cx| {
            chat.link_address(&id, command);
            cx.notify();
        });
    }

    #[cfg(test)]
    pub fn try_address(&mut self, address: &str, window: &mut Window, cx: &mut Context<Self>) {
        let address = address.to_owned();
        self.address
            .update(cx, |input, cx| input.set_value(address, window, cx));
        self.add_address(cx);
    }

    pub(super) fn change_password(&mut self, cx: &mut Context<Self>) {
        let current = self.current_password.read(cx).value().to_string();
        let new = self.new_password.read(cx).value().to_string();
        let repeat = self.repeat_password.read(cx).value().to_string();
        self.password_problem = if current.is_empty() {
            Some(t("account-enter-current-password"))
        } else if new.chars().count() < 8 {
            Some(t("account-choose-new-password-least"))
        } else if new != repeat {
            Some(t("new-passwords-not-match"))
        } else if new == current {
            Some(t("account-new-password"))
        } else {
            None
        };
        if self.password_problem.is_none() {
            if let Some(id) = self.open.clone() {
                self.chat
                    .update(cx, |chat, _| chat.clear_account_results(&id));
            }
            self.send(
                BackendCommand::Account(AccountCommand::ChangePassword { current, new }),
                cx,
            );
        }
        cx.notify();
    }

    pub(super) fn delete_account(&mut self, cx: &mut Context<Self>) {
        let password = self.delete_password.read(cx).value().to_string();
        if password.is_empty() {
            return;
        }
        if let Some(id) = self.open.clone() {
            self.chat
                .update(cx, |chat, _| chat.clear_account_results(&id));
        }
        self.send(
            BackendCommand::Account(AccountCommand::DeleteAccount { password }),
            cx,
        );
        cx.notify();
    }

    pub(super) fn render_password(
        &self,
        account: &Account,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let muted = palette.muted_foreground;
        let mut column = div().flex().flex_col().gap_3();
        match &account.login.page {
            None => return column.child(div().t_small().text_color(muted).child(t("loading"))),
            Some(Some(url)) => {
                let url = url.clone();
                return column
                    .child(
                        div()
                            .t_small()
                            .text_color(muted)
                            .child(t("account-server-manages-password-own")),
                    )
                    .child(div().flex().child(button(
                        "settings-password-page",
                        t("account-open-servers-page"),
                        ButtonKind::Secondary,
                        palette,
                        cx.listener(move |this, _, _, cx| this.hooks.open_url(&url, cx)),
                    )));
            }
            Some(None) => {}
        }
        let others = t("account-other-sessions-signed-out");
        column = column.child(div().t_small().text_color(muted).child(others));
        for (id, label, input) in [
            (
                "settings-password-current",
                t("account-current-password"),
                &self.current_password,
            ),
            (
                "settings-password-new",
                t("new-password"),
                &self.new_password,
            ),
            (
                "settings-password-repeat",
                t("account-new-password-again"),
                &self.repeat_password,
            ),
        ] {
            column = column.child(text_field(id, label, input, palette, window, cx));
        }
        let outcome = match (&self.password_problem, &account.login.password_changed) {
            (Some(problem), _) => Some((problem.to_string(), palette.destructive)),
            (None, Some(Err(e))) => Some((e.clone(), palette.destructive)),
            (None, Some(Ok(()))) => Some((t("account-password-changed").to_owned(), palette.brand)),
            (None, None) => None,
        };
        if let Some((text, color)) = outcome {
            column = column.child(div().t_small().text_color(color).child(text));
        }
        column.child(div().flex().child(button(
            "settings-password-change",
            t("change-password"),
            ButtonKind::Secondary,
            palette,
            cx.listener(|this, _, _, cx| this.change_password(cx)),
        )))
    }

    /// The email addresses and phone numbers linked to the account.
    pub(super) fn render_addresses(
        &self,
        account: &Account,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let muted = palette.muted_foreground;
        let small = |text: SharedString, color| div().t_small().text_color(color).child(text);
        let mut column = div().flex().flex_col().gap_3();
        match &account.login.page {
            None => return column.child(small(t("loading").into(), muted)),
            Some(Some(url)) => {
                let url = url.clone();
                return column
                    .child(small(t("account-servers-page").into(), muted))
                    .child(div().flex().child(button(
                        "settings-addresses-page",
                        t("account-open-servers-page"),
                        ButtonKind::Secondary,
                        palette,
                        cx.listener(move |this, _, _, cx| this.hooks.open_url(&url, cx)),
                    )));
            }
            Some(None) => {}
        }
        column = column.child(small(t("account-server-use-let-reset").into(), muted));
        match &account.login.addresses {
            None => column = column.child(small(t("loading").into(), muted)),
            Some(Err(e)) => {
                let text = tr!("account-couldnt-list-addresses", error = e);
                column = column.child(small(text.into(), palette.destructive));
            }
            Some(Ok(addresses)) => {
                for address in addresses {
                    column = column.child(self.render_address(address, palette, cx));
                }
            }
        }
        let linking = &account.login.linking;
        let working = linking.is_working();
        match linking {
            Linking::Enter { .. } => {
                column = column.child(field_with_button(
                    "settings-address",
                    t("account-add-email-address-phone"),
                    &self.address,
                    if working {
                        t("account-adding")
                    } else {
                        t("add")
                    },
                    palette,
                    window,
                    cx,
                    |this, cx| this.add_address(cx),
                ));
            }
            Linking::Confirm { address, code, .. } => {
                let shown = address.shown();
                let explain = if *code {
                    tr!("account-server-sent-code-enter", shown = shown)
                } else {
                    tr!("account-server-sent-message-open", shown = shown)
                };
                column = column.child(small(explain.into(), palette.foreground));
                if *code {
                    column = column.child(text_field(
                        "settings-address-code",
                        t("account-code"),
                        &self.address_code,
                        palette,
                        window,
                        cx,
                    ));
                }
                column = column
                    .child(text_field(
                        "settings-address-password",
                        t("part-password"),
                        &self.address_password,
                        palette,
                        window,
                        cx,
                    ))
                    .child(answers(vec![
                        button(
                            "settings-address-cancel",
                            t("cancel"),
                            ButtonKind::Outline,
                            palette,
                            cx.listener(|this, _, _, cx| {
                                this.send(AccountCommand::CancelAddress, cx)
                            }),
                        )
                        .into_any_element(),
                        button(
                            "settings-address-confirm",
                            if working {
                                t("account-adding")
                            } else {
                                t("account-add-address")
                            },
                            ButtonKind::Primary,
                            palette,
                            cx.listener(|this, _, _, cx| this.confirm_address(cx)),
                        )
                        .into_any_element(),
                    ]));
            }
        }
        match linking.error() {
            Some(e) => column.child(small(e.to_owned().into(), palette.destructive)),
            None => column,
        }
    }

    fn render_address(
        &self,
        address: &LinkedAddress,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let shown = address.shown();
        let remove = address.clone();
        if self.removing_address.as_ref() == Some(address) {
            return div()
                .flex()
                .flex_col()
                .gap_3()
                .p_3()
                .rounded(px(10.))
                .bg(palette.destructive.opacity(0.1))
                .child(
                    div()
                        .t_small()
                        .text_color(palette.foreground)
                        .child(tr!("account-remove-no-longer-reset", shown = shown)),
                )
                .child(answers(vec![
                    button(
                        "settings-address-keep",
                        t("cancel"),
                        ButtonKind::Outline,
                        palette,
                        cx.listener(|this, _, _, cx| this.back(false, cx)),
                    )
                    .into_any_element(),
                    button(
                        "settings-address-remove",
                        t("remove"),
                        ButtonKind::Danger,
                        palette,
                        cx.listener(move |this, _, _, cx| {
                            this.removing_address = None;
                            this.send(AccountCommand::RemoveAddress(remove.clone()), cx);
                            cx.notify();
                        }),
                    )
                    .into_any_element(),
                ]));
        }
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                selectable(
                    gpui::ElementId::Name(format!("address-{shown}").into()),
                    shown.clone(),
                )
                .flex_1()
                .min_w_0()
                .truncate()
                .t_small()
                .text_color(palette.foreground),
            )
            .child(button(
                gpui::ElementId::Name(format!("remove-address-{shown}").into()),
                t("remove"),
                ButtonKind::Outline,
                palette,
                cx.listener(move |this, _, _, cx| {
                    this.removing_address = Some(remove.clone());
                    cx.notify();
                }),
            ))
    }

    /// Whom to turn to about the server.
    pub(super) fn render_support(
        &self,
        support: &ServerSupport,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui::Div {
        // One way to reach someone, no wider than the page.
        const WAY: f32 = 28.;
        let way = |id: String, glyph: Icon, text: &str| {
            let selector = id.clone();
            crate::widgets::Button::new(gpui::ElementId::Name(id.into()))
                .debug_selector(move || selector)
                .accessibility_label(text.to_owned())
                .flex()
                .items_center()
                .justify_start()
                .gap_2()
                .max_w_full()
                .px(px(space::CHIP_PADDING))
                .rounded(px(6.))
                .cursor_pointer()
                .text_color(palette.brand)
                .hover_fade(gpui::transparent_black(), palette.accent)
                .tap_height(WAY)
                .child(icon(glyph, 14., palette.brand))
                .child(div().min_w_0().truncate().t_small().child(text.to_owned()))
        };
        let contacts = support.contacts.iter().enumerate().map(|(ix, contact)| {
            let role = match contact.role {
                SupportRole::Admin => t("account-administrator"),
                SupportRole::Security => t("account-security"),
                SupportRole::Moderator => t("role-moderator"),
                SupportRole::DataProtection => t("account-data-protection"),
                SupportRole::Other => t("account-contact"),
            };
            let address = contact.address.clone().map(|address| {
                let id = format!("support-address-{ix}");
                way(id, Icon::MessageCircle, &address).on_click(
                    cx.listener(move |_, _, _, cx| cx.emit(SettingsEvent::Person(address.clone()))),
                )
            });
            let email = contact.email.clone().map(|email| {
                let id = format!("support-email-{ix}");
                way(id, Icon::Mail, &email).on_click(cx.listener(move |this, _, _, cx| {
                    this.hooks.open_url(&format!("mailto:{email}"), cx)
                }))
            });
            div()
                .flex()
                .flex_col()
                .items_start()
                .child(
                    div()
                        .t_meta()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(palette.muted_foreground)
                        .child(role),
                )
                .child(
                    div()
                        .chip_words_at_start()
                        .max_w_full()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap(row_gap(WAY, 0.))
                        .children(address)
                        .children(email),
                )
        });
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .t_small()
                    .text_color(palette.muted_foreground)
                    .child(tr!(
                        "account-whom-says-turn",
                        server = support.server.as_str()
                    )),
            )
            .children(contacts)
            .children(support.page.clone().map(|page| {
                div().flex().child(button(
                    "support-page",
                    t("account-open-support-page"),
                    ButtonKind::Secondary,
                    palette,
                    cx.listener(move |this, _, _, cx| this.hooks.open_url(&page, cx)),
                ))
            }))
    }

    pub(super) fn render_close_account(
        &self,
        account: &Account,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let muted = palette.muted_foreground;
        let column = div().flex().flex_col().gap_3();
        let server_page = account.login.page.clone().flatten();
        if !self.deleting {
            let explain = if server_page.is_some() {
                t("account-close-account-servers-page")
            } else {
                t("account-close-account-server-good")
            };
            return column
                .child(div().t_small().text_color(muted).child(explain))
                .child(div().flex().child(button(
                    "settings-delete",
                    t("account-delete-account"),
                    ButtonKind::Danger,
                    palette,
                    cx.listener(move |this, _, window, cx| {
                        if server_page.is_some() {
                            // The backend opens the page for it.
                            this.send(
                                AccountCommand::DeleteAccount {
                                    password: String::new(),
                                },
                                cx,
                            );
                        } else {
                            this.deleting = true;
                            this.delete_password.update(cx, |input, cx| {
                                input.set_value("", window, cx);
                                input.focus(window, cx);
                            });
                        }
                        cx.notify();
                    }),
                )));
        }
        let mut column = column
            .p_3()
            .rounded(px(10.))
            .bg(palette.destructive.opacity(0.1))
            .child(div().t_small().text_color(palette.foreground).child(tr!(
                "account-delete-good-messages-contacts",
                user = account.user_id.as_str()
            )))
            .child(text_field(
                "settings-delete-password",
                t("part-password"),
                &self.delete_password,
                palette,
                window,
                cx,
            ));
        if let Some(reason) = &account.login.delete_failed {
            column = column.child(
                div()
                    .t_small()
                    .text_color(palette.destructive)
                    .child(reason.clone()),
            );
        }
        column.child(answers(vec![
            button(
                "settings-delete-cancel",
                t("cancel"),
                ButtonKind::Outline,
                palette,
                cx.listener(|this, _, _, cx| {
                    this.deleting = false;
                    cx.notify();
                }),
            )
            .into_any_element(),
            button(
                "settings-delete-confirm",
                t("account-delete-good"),
                ButtonKind::Danger,
                palette,
                cx.listener(|this, _, _, cx| this.delete_account(cx)),
            )
            .into_any_element(),
        ]))
    }
}
