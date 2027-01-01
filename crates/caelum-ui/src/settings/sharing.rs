// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Whom the user lets see how available they are, on servers that show it to
//! nobody else.

use caelum_core::{AccountCommand, ConversationId, PresenceAudience, PresenceSharing};
use gpui::prelude::*;
use gpui::{Context, Entity, FontWeight, Window, div};
use gpui_base::input::InputState;

use super::privacy::Addresses;
use super::{Page, SettingsPanel};
use crate::state::Account;
use crate::theme::{Palette, Type as _};
use crate::widgets::{ButtonKind, button, radio_list, switch_row};

/// Nobody was chosen yet, as it is at first.
const NOBODY: &str = "Nobody sees it for now: your server shows it only to those you choose.";

fn leave(address: String) -> AccountCommand {
    AccountCommand::SharePresence {
        with: PresenceAudience::Address(address),
        share: None,
    }
}

impl SettingsPanel {
    fn sharing_input(&self, share: bool) -> &Entity<InputState> {
        match share {
            true => &self.shown_to,
            false => &self.hidden_from,
        }
    }

    /// Shows the user's availability to the one typed, or hides it from them.
    pub(super) fn share_presence(
        &mut self,
        share: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = self.sharing_input(share).clone();
        let address = input.read(cx).value().trim().to_owned();
        if address.is_empty() {
            return;
        }
        let command = AccountCommand::SharePresence {
            with: PresenceAudience::Address(address),
            share: Some(share),
        };
        self.send(command, cx);
        input.update(cx, |input, cx| input.set_value("", window, cx));
    }

    #[cfg(test)]
    pub fn try_share(
        &mut self,
        share: bool,
        address: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let address = address.to_owned();
        self.sharing_input(share)
            .update(cx, |input, cx| input.set_value(address, window, cx));
        self.share_presence(share, window, cx);
    }

    /// Says beside the user's availability that nobody sees it, and leads to
    /// where they choose who does.
    pub(super) fn render_who_sees(
        &self,
        sharing: &PresenceSharing,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let text = match sharing.nobody() {
            true => NOBODY,
            false => "Your server shows it only to those you choose.",
        };
        let choose = button(
            "settings-who-sees",
            "Choose who sees it",
            ButtonKind::Outline,
            palette,
            cx.listener(|this, _, _, cx| {
                this.show(Some(Page::Privacy), cx);
                this.first = Some("part-who-sees");
            }),
        )
        .debug_selector(|| "settings-who-sees".into());
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .t_meta()
                    .text_color(palette.muted_foreground)
                    .child(text),
            )
            .child(div().flex().child(choose))
    }

    pub(super) fn render_sharing(
        &self,
        sharing: &PresenceSharing,
        account: &Account,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let on = sharing.own_server;
        let server = match account.user_id.split_once(':') {
            Some((_, server)) => format!("People on {server}"),
            None => "People on your server".to_owned(),
        };
        let own_server = switch_row(
            "share-own-server",
            server,
            "Everyone there who is in a room or a chat with you",
            on,
            palette,
        )
        .debug_selector(|| "share-own-server".into())
        .on_click(cx.listener(move |this, _, _, cx| {
            let command = AccountCommand::SharePresence {
                with: PresenceAudience::OwnServer,
                share: Some(!on),
            };
            this.send(command, cx)
        }));
        let shown = Addresses {
            id: "shown-to",
            label: "Show it to a person",
            add: "Show",
            undo: "Remove",
            note: Some("Once you are in a room or a chat with them."),
            input: &self.shown_to,
            entries: &sharing.shown,
        };
        let hidden = Addresses {
            id: "hidden-from",
            label: "Hide it from a person or a server",
            add: "Hide",
            undo: "Remove",
            note: Some(
                "A person never sees it then. Hiding it from a server covers its people in the \
                 rooms above, but not those you add by name.",
            ),
            input: &self.hidden_from,
            entries: &sharing.hidden,
        };
        div()
            .flex()
            .flex_col()
            .gap_5()
            .when(sharing.nobody(), |d| {
                d.child(
                    div()
                        .debug_selector(|| "shares-with-nobody".into())
                        .t_small()
                        .text_color(palette.muted_foreground)
                        .child(NOBODY),
                )
            })
            .child(radio_list().child(own_server))
            .child(self.render_addresses_of(
                shown,
                |this, window, cx| this.share_presence(true, window, cx),
                leave,
                palette,
                window,
                cx,
            ))
            .child(self.render_shared_rooms(&sharing.rooms, account, palette, cx))
            .child(self.render_addresses_of(
                hidden,
                |this, window, cx| this.share_presence(false, window, cx),
                leave,
                palette,
                window,
                cx,
            ))
    }

    /// The rooms whose members see it, and how to add one.
    fn render_shared_rooms(
        &self,
        rooms: &[ConversationId],
        account: &Account,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let rows = rooms.iter().map(|room| {
            let known = account.conversations.get(room);
            let name = known.map_or(room.0.clone(), |c| c.name.clone());
            let with = room.clone();
            div()
                .flex()
                .items_center()
                .gap_3()
                .py_1()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .t_small()
                        .text_color(palette.foreground)
                        .child(name),
                )
                .child(button(
                    gpui::ElementId::Name(format!("shared-room-remove-{}", room.0).into()),
                    "Remove",
                    ButtonKind::Outline,
                    palette,
                    cx.listener(move |this, _, _, cx| {
                        let command = AccountCommand::SharePresence {
                            with: PresenceAudience::Room(with.clone()),
                            share: None,
                        };
                        this.send(command, cx)
                    }),
                ))
        });
        let rows: Vec<_> = rows.collect();
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .t_meta()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(palette.muted_foreground)
                    .child("Members of rooms"),
            )
            .children(rows)
            .child(
                div()
                    .t_meta()
                    .text_color(palette.muted_foreground)
                    .child("Add a room from its info, if the room lets its members share it."),
            )
    }
}
