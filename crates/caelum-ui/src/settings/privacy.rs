// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! What others learn of the user, and whom to keep away from.

use caelum_core::{
    AccountCommand, DeviceTrust, InviteFilter, InviteRules, MediaPreviews, PolicyList, ShowPictures,
};
use gpui::prelude::FluentBuilder as _;
use gpui::{Context, Entity, ParentElement as _, Styled as _, Window, div};
use gpui_base::input::InputState;

use super::{SettingsEvent, SettingsPanel};
use crate::i18n::{t, tr};
use crate::icons::{Icon, icon};
use crate::layout::form_row;
use crate::state::Account;
use crate::theme::{Palette, Type as _};
use crate::widgets::{ButtonKind, button, selectable, text_field};
use crate::zoom::px;

/// What [`SettingsPanel::render_addresses_of`] shows.
pub(super) struct Addresses<'a> {
    pub id: &'static str,
    /// What the field is for.
    pub label: &'static str,
    /// The buttons that add an address and take one out.
    pub add: &'static str,
    pub undo: &'static str,
    pub note: Option<&'static str>,
    pub input: &'a Entity<InputState>,
    pub entries: &'a [String],
}

/// How many a list bans, as "12 people, 3 servers".
fn banned_by(list: &PolicyList) -> String {
    let counts = [
        (list.people > 0).then(|| tr!("count-people", count = list.people)),
        (list.servers > 0).then(|| tr!("count-servers", count = list.servers)),
        (list.rooms > 0).then(|| tr!("count-rooms", count = list.rooms)),
    ];
    let counts: Vec<_> = counts.into_iter().flatten().collect();
    match counts.is_empty() {
        true => t("privacy-bans-nobody-far").to_owned(),
        false => counts.join(", "),
    }
}

impl SettingsPanel {
    /// The field for a person or a server to filter the invitations of.
    fn filter_input(&self, filter: InviteFilter) -> &Entity<InputState> {
        match filter {
            InviteFilter::Block => &self.refused,
            InviteFilter::Allow => &self.allowed,
        }
    }

    /// Takes no invitations from the person or the server typed, or always.
    pub(super) fn filter_invites(
        &mut self,
        filter: InviteFilter,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = self.filter_input(filter).clone();
        let from = input.read(cx).value().trim().to_owned();
        if from.is_empty() {
            return;
        }
        let filter = Some(filter);
        self.send(AccountCommand::FilterInvites { from, filter }, cx);
        input.update(cx, |input, cx| input.set_value("", window, cx));
    }

    /// Follows the list in the room typed.
    pub(super) fn follow_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let list = self.policy_list.read(cx).value().trim().to_owned();
        if list.is_empty() {
            return;
        }
        self.send(AccountCommand::FollowPolicyList { list, follow: true }, cx);
        self.policy_list
            .update(cx, |input, cx| input.set_value("", window, cx));
    }

    /// Makes a list with the name typed, which opens.
    pub(super) fn make_list(&mut self, cx: &mut Context<Self>) {
        let name = self.new_list.read(cx).value().trim().to_owned();
        if !name.is_empty() {
            cx.emit(SettingsEvent::NewList(name));
        }
    }

    #[cfg(test)]
    pub fn try_new_list(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        let name = name.to_owned();
        self.new_list
            .update(cx, |input, cx| input.set_value(name, window, cx));
        self.make_list(cx);
    }

    #[cfg(test)]
    pub fn try_filter(
        &mut self,
        filter: InviteFilter,
        from: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let from = from.to_owned();
        self.filter_input(filter)
            .update(cx, |input, cx| input.set_value(from, window, cx));
        self.filter_invites(filter, window, cx);
    }

    #[cfg(test)]
    pub fn try_list(&mut self, list: &str, window: &mut Window, cx: &mut Context<Self>) {
        let list = list.to_owned();
        self.policy_list
            .update(cx, |input, cx| input.set_value(list, window, cx));
        self.follow_list(window, cx);
    }

    /// Whether the user's profile says when they are in a call.
    pub(super) fn render_shares_calls(
        &self,
        shares: bool,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui::Div {
        self.render_switch(
            "share-calls",
            t("privacy-show-am-call"),
            t("privacy-anyone-see-call-since"),
            shares,
            palette,
            cx,
            |this, on, cx| this.send(AccountCommand::ShareCalls(on), cx),
        )
    }

    pub(super) fn render_privacy(
        &self,
        account: &Account,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let sends = !account.privacy.private_receipts;
        let meaning = match sends {
            true => t("read-receipts-send-about"),
            false => t("read-receipts-private-about"),
        };
        self.render_switch(
            "read-receipts",
            t("read-receipts-send"),
            meaning,
            sends,
            palette,
            cx,
            |this, on, cx| this.send(AccountCommand::SetPrivateReceipts(!on), cx),
        )
    }

    /// Which devices can read what the user sends in encrypted chats.
    pub(super) fn render_key_recipients(
        &self,
        account: &Account,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui::Div {
        self.render_switch(
            "verified-only",
            t("privacy-send-verified-devices"),
            t("privacy-keeps-out-devices-someone"),
            account.crypto.verified_only,
            palette,
            cx,
            |this, on, cx| this.send(AccountCommand::SetVerifiedOnly(on), cx),
        )
    }

    pub(super) fn render_ignored(
        &self,
        account: &Account,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let mut list = div().flex().flex_col().gap_1();
        if account.privacy.ignored.is_empty() {
            return list.child(
                div()
                    .t_small()
                    .text_color(palette.muted_foreground)
                    .child(t("privacy-nobody-ignore-someone-rooms")),
            );
        }
        for user in &account.privacy.ignored {
            let id = user.clone();
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .py_1()
                    .child(crate::widgets::avatar(
                        crate::widgets::Face::Person(user),
                        user,
                        28.,
                        palette,
                    ))
                    .child(
                        selectable(
                            gpui::ElementId::Name(format!("ignored-{user}").into()),
                            user.clone(),
                        )
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .t_small()
                        .text_color(palette.foreground),
                    )
                    .child(button(
                        gpui::ElementId::Name(format!("unignore-{user}").into()),
                        t("stop-ignoring"),
                        ButtonKind::Outline,
                        palette,
                        cx.listener(move |this, _, _, cx| {
                            this.send(
                                AccountCommand::SetIgnored {
                                    user: id.clone(),
                                    ignored: false,
                                },
                                cx,
                            )
                        }),
                    )),
            );
        }
        list
    }

    /// Whose invitations the user takes.
    pub(super) fn render_invitations(
        &self,
        rules: &InviteRules,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let mut section = div().flex().flex_col().gap_3();
        if let Some(refuses) = rules.refuse_all {
            section = section.child(self.render_switch(
                "take-invites",
                t("privacy-let-people-invite"),
                match refuses {
                    false => t("privacy-except-ones-block-below"),
                    true => t("privacy-server-turns-invitations-down"),
                },
                !refuses,
                palette,
                cx,
                |this, on, cx| this.send(AccountCommand::RefuseAllInvites(!on), cx),
            ));
        }
        section
            .child(self.render_invite_filter(
                InviteFilter::Block,
                &rules.refused,
                palette,
                window,
                cx,
            ))
            .child(self.render_invite_filter(
                InviteFilter::Allow,
                &rules.allowed,
                palette,
                window,
                cx,
            ))
    }

    /// The people and servers whose invitations are blocked, or always
    /// taken, and a field to add to them.
    fn render_invite_filter(
        &self,
        filter: InviteFilter,
        entries: &[String],
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let input = self.filter_input(filter);
        let addresses = match filter {
            InviteFilter::Block => Addresses {
                id: "refused",
                label: t("privacy-block-invitations-person-server"),
                add: t("privacy-block"),
                undo: t("privacy-unblock"),
                note: None,
                input,
                entries,
            },
            InviteFilter::Allow => Addresses {
                id: "allowed",
                label: t("privacy-make-exception-person-server"),
                add: t("privacy-allow"),
                undo: t("remove"),
                note: Some(t("privacy-invitations-show-although-server")),
                input,
                entries,
            },
        };
        self.render_addresses_of(
            addresses,
            move |this, window, cx| this.filter_invites(filter, window, cx),
            |from| AccountCommand::FilterInvites { from, filter: None },
            palette,
            window,
            cx,
        )
    }

    /// People and servers by address, each with a button that takes it out,
    /// and a field to add to them.
    pub(super) fn render_addresses_of(
        &self,
        addresses: Addresses,
        add: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        remove: fn(String) -> AccountCommand,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let id = addresses.id;
        let rows = addresses.entries.iter().map(|address| {
            let entry = address.clone();
            let name = selectable(
                gpui::ElementId::Name(format!("{id}-{address}").into()),
                address.clone(),
            );
            div()
                .flex()
                .items_center()
                .gap_3()
                .py_1()
                .child(
                    name.flex_1()
                        .min_w_0()
                        .truncate()
                        .t_small()
                        .text_color(palette.foreground),
                )
                .child(button(
                    gpui::ElementId::Name(format!("{id}-remove-{address}").into()),
                    addresses.undo,
                    ButtonKind::Outline,
                    palette,
                    cx.listener(move |this, _, _, cx| this.send(remove(entry.clone()), cx)),
                ))
        });
        let rows: Vec<_> = rows.collect();
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap_2()
                    .child(div().flex_1().min_w_0().child(text_field(
                        id,
                        addresses.label,
                        addresses.input,
                        palette,
                        window,
                        cx,
                    )))
                    .child(
                        button(
                            gpui::ElementId::Name(format!("{id}-submit").into()),
                            addresses.add,
                            ButtonKind::Secondary,
                            palette,
                            cx.listener(move |this, _, window, cx| add(this, window, cx)),
                        )
                        .min_w(px(crate::widgets::FIELD_ACTION_WIDTH)),
                    ),
            )
            .children(addresses.note.map(|note| {
                let line = div().t_meta().text_color(palette.muted_foreground);
                line.child(note)
            }))
            .when(!rows.is_empty(), |d| {
                d.child(div().flex().flex_col().gap_1().children(rows))
            })
    }

    /// The lists of people, servers and rooms the user keeps away from.
    pub(super) fn render_policy_lists(
        &self,
        lists: &[PolicyList],
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let followed = lists.iter().map(|list| {
            let id = list.id.0.clone();
            div()
                .flex()
                .items_center()
                .gap_3()
                .py_1()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .truncate()
                                .t_small()
                                .text_color(palette.foreground)
                                .child(list.name.clone()),
                        )
                        .child(
                            div()
                                .t_meta()
                                .text_color(palette.muted_foreground)
                                .child(banned_by(list)),
                        ),
                )
                .child(button(
                    gpui::ElementId::Name(format!("unfollow-{id}").into()),
                    t("privacy-stop-following"),
                    ButtonKind::Outline,
                    palette,
                    cx.listener(move |this, _, _, cx| {
                        let command = AccountCommand::FollowPolicyList {
                            list: id.clone(),
                            follow: false,
                        };
                        this.send(command, cx);
                    }),
                ))
        });
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .t_small()
                    .text_color(palette.muted_foreground)
                    .child(t("privacy-some-communities-keep-lists")),
            )
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap_2()
                    .child(div().flex_1().min_w_0().child(text_field(
                        "policy-list",
                        t("privacy-address-list"),
                        &self.policy_list,
                        palette,
                        window,
                        cx,
                    )))
                    .child(
                        button(
                            "policy-list-submit",
                            t("privacy-follow"),
                            ButtonKind::Secondary,
                            palette,
                            cx.listener(|this, _, window, cx| this.follow_list(window, cx)),
                        )
                        .min_w(px(crate::widgets::FIELD_ACTION_WIDTH)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap_2()
                    .child(div().flex_1().min_w_0().child(text_field(
                        "new-policy-list",
                        t("privacy-make-own-called"),
                        &self.new_list,
                        palette,
                        window,
                        cx,
                    )))
                    .child(
                        button(
                            "new-policy-list-submit",
                            t("create"),
                            ButtonKind::Secondary,
                            palette,
                            cx.listener(|this, _, _, cx| this.make_list(cx)),
                        )
                        .min_w(px(crate::widgets::FIELD_ACTION_WIDTH)),
                    ),
            )
            .when(!lists.is_empty(), |d| {
                d.child(div().flex().flex_col().gap_1().children(followed))
            })
    }

    /// Which pictures show before the user asks for them.
    pub(super) fn render_pictures(
        &self,
        chosen: MediaPreviews,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let mut list = crate::widgets::radio_list();
        for (show, label, meaning) in [
            (
                ShowPictures::Always,
                t("privacy-show-rooms"),
                t("pictures-load-read"),
            ),
            (
                ShowPictures::InPrivateRooms,
                t("privacy-hide-public-rooms"),
                t("privacy-rooms-anyone-join-picture"),
            ),
            (
                ShowPictures::Never,
                t("privacy-hide-everywhere"),
                t("privacy-picture-shows-once-ask"),
            ),
        ] {
            let on = chosen.show == show;
            let id = gpui::ElementId::Name(format!("show-pictures-{show:?}").into());
            list = list.child(
                crate::widgets::radio_row(id, label, meaning, on, palette).on_click(cx.listener(
                    move |this, _, _, cx| {
                        if !on {
                            let chosen = MediaPreviews { show, ..chosen };
                            this.send(AccountCommand::SetMediaPreviews(chosen), cx);
                        }
                    },
                )),
            );
        }
        let of_invites = self.render_switch(
            "invite-pictures",
            t("privacy-show-pictures-invitations"),
            t("privacy-people-rooms-invited"),
            chosen.of_invites,
            palette,
            cx,
            move |this, of_invites, cx| {
                let chosen = MediaPreviews {
                    of_invites,
                    ..chosen
                };
                this.send(AccountCommand::SetMediaPreviews(chosen), cx);
            },
        );
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(list)
            .child(of_invites)
    }

    /// Whether notifications say no more than how many messages are new.
    pub(super) fn render_hide_notifications(
        &self,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui::Div {
        self.render_switch(
            "hide-notifications",
            t("hide-notifications"),
            t("hide-notifications-about"),
            self.chat.read(cx).hides_notifications(),
            palette,
            cx,
            |this, on, cx| {
                this.chat
                    .update(cx, |chat, cx| chat.set_hide_notifications(on, cx));
                if let Some(tabs) = &this.hooks.hide_notifications {
                    (tabs.tell)(on);
                }
            },
        )
    }

    /// Whether links to GIFs load before the user asks, where that tells
    /// someone about them.
    pub(super) fn render_gif_links(&self, palette: &Palette, cx: &Context<Self>) -> gpui::Div {
        self.render_switch(
            "settings-gif-links",
            t("gif-links-load"),
            t("gif-links-about"),
            self.chat.read(cx).loads_gif_links(),
            palette,
            cx,
            |this, on, cx| {
                this.chat
                    .update(cx, |chat, cx| chat.set_load_gif_links(on, cx))
            },
        )
    }

    /// What the dialog about encryption does, and the way there.
    pub(super) fn render_encryption(
        &self,
        account: &Account,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let verified = account
            .crypto
            .status
            .is_some_and(|e| e.device == DeviceTrust::Verified);
        let (glyph, color, text) = if verified {
            (
                Icon::ShieldCheck,
                palette.brand,
                t("privacy-device-verified"),
            )
        } else {
            (
                Icon::Shield,
                palette.muted_foreground,
                t("privacy-device-not-verified-yet"),
            )
        };
        let id = account.id.clone();
        form_row()
            .child(icon(glyph, 18., color))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .t_small()
                    .text_color(palette.foreground)
                    .child(text),
            )
            .child(button(
                "settings-encryption",
                if verified { t("manage") } else { t("verify") },
                ButtonKind::Outline,
                palette,
                cx.listener(move |_, _, _, cx| cx.emit(SettingsEvent::Security(id.clone()))),
            ))
    }
}
