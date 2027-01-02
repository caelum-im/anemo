// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! A room to look at before joining it, and a person to look at before
//! writing to them.

use caelum_core::{ChatLink, JoinRule};
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _,
};

use super::CaelumApp;
use super::rooms::typed_reason;
use crate::dialog::dialog;
use crate::i18n::{t, tr};
use crate::icons::{Icon, icon};
use crate::theme::{Palette, Type as _};
use crate::widgets::{ButtonKind, Face, avatar_or_image, button, selectable, text_field};
use crate::zoom::px;

/// Who may join a room, to someone who is not in it.
fn who_can_join(rule: JoinRule) -> &'static str {
    match rule {
        JoinRule::Public => t("preview-anyone-join"),
        JoinRule::Invite => t("preview-people-invited-join"),
        JoinRule::Knock => t("preview-members-let-people-ask"),
        JoinRule::Restricted => t("preview-members-certain-spaces-people"),
        JoinRule::KnockRestricted => t("preview-members-certain-spaces-join"),
        JoinRule::Other => t("preview-own-rule-join"),
    }
}

impl CaelumApp {
    /// The dialog about the room the user may join.
    pub(super) fn render_room_preview(
        &self,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let chat = self.chat.read(cx);
        let account = chat.active()?;
        let previewed = chat.pages.previewed.as_ref()?;
        let muted = palette.muted_foreground;
        let line = |text: String| div().t_small().text_color(muted).child(text);
        let fact = |glyph: Icon, text: String| {
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(icon(glyph, 18., muted))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .t_small()
                        .text_color(palette.foreground)
                        .child(text),
                )
        };
        let body = match &previewed.result {
            None => div().child(line(tr!(
                "preview-looking-up",
                address = previewed.target.as_str()
            ))),
            Some(Err(error)) => div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .t_title()
                        .text_color(palette.foreground)
                        .child(previewed.target.clone()),
                )
                .child(line(t("preview-server-says-nothing-about").to_owned()))
                .child(line(error.clone())),
            Some(Ok(preview)) => {
                let room = &preview.room;
                let members = tr!("members", count = room.members);
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(avatar_or_image(
                                account.avatar_image(room.avatar.as_deref()),
                                Face::Room(&room.id.0),
                                &room.name,
                                48.,
                                palette,
                            ))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .t_title()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(palette.foreground)
                                            .child(room.name.clone()),
                                    )
                                    .children(room.alias.clone().map(|alias| {
                                        selectable("preview-alias", alias)
                                            .t_small()
                                            .text_color(muted)
                                    })),
                            ),
                    )
                    .children(room.topic.clone().map(|topic| {
                        div()
                            .id("preview-topic")
                            .max_h(px(160.))
                            .overflow_y_scroll()
                            .child(
                                selectable("preview-topic-text", topic)
                                    .t_small()
                                    .text_color(palette.foreground),
                            )
                    }))
                    .child(fact(
                        if room.space {
                            Icon::Layers
                        } else {
                            Icon::Users
                        },
                        match room.space {
                            true => tr!("preview-a-space-with", members = members),
                            false => members,
                        },
                    ))
                    .children(
                        preview
                            .join_rule
                            .map(|rule| fact(Icon::DoorOpen, who_can_join(rule).to_owned())),
                    )
                    .children(
                        preview
                            .warning
                            .clone()
                            .map(|warning| fact(Icon::ShieldAlert, warning)),
                    )
                    .when(preview.world_readable, |d| {
                        d.child(fact(
                            Icon::Eye,
                            t("preview-anyone-read-messages-members").to_owned(),
                        ))
                    })
            }
        };
        let found = previewed.result.as_ref().and_then(|r| r.as_ref().ok());
        let joined = found
            .filter(|p| account.is_in(p))
            .map(|p| p.room.id.clone());
        // Its members see why the user would like to join, if they decide.
        let rule = found.and_then(|p| p.join_rule).filter(|_| joined.is_none());
        let reason = match rule {
            Some(JoinRule::Knock) => Some(t("reason")),
            Some(JoinRule::KnockRestricted) => Some(t("preview-reason-ask")),
            _ => None,
        };
        let body = body.children(reason.map(|label| {
            let input = &self.rooms.join_reason;
            text_field("preview-reason", label, input, palette, window, cx)
        }));
        let action = match (&joined, found) {
            (Some(_), _) => t("open"),
            (None, Some(p)) if p.join_rule == Some(JoinRule::Knock) => t("ask-to-join"),
            _ => t("join"),
        };
        let go = button(
            "preview-join",
            action,
            ButtonKind::Primary,
            palette,
            cx.listener(move |this, _, window, cx| match joined.clone() {
                Some(id) => {
                    this.chat.update(cx, |chat, cx| chat.close_preview(cx));
                    this.finish_add_box(window, cx);
                    this.open_known(id, window, cx);
                }
                None => {
                    let reason = typed_reason(&this.rooms.join_reason, cx);
                    this.chat
                        .update(cx, |chat, cx| chat.join_previewed(reason, cx));
                    this.wait_for_conversation(cx);
                }
            }),
        );
        let read = found.filter(|p| chat.can_visit(p)).map(|_| {
            button(
                "preview-read",
                t("preview-read-first"),
                ButtonKind::Secondary,
                palette,
                cx.listener(|this, _, window, cx| {
                    this.finish_add_box(window, cx);
                    this.chat.update(cx, |chat, cx| chat.visit_previewed(cx));
                }),
            )
            .into_any_element()
        });
        let actions = read.into_iter().chain([go.into_any_element()]).collect();
        let name = match &previewed.result {
            Some(Ok(preview)) => preview.room.name.clone(),
            _ => previewed.target.clone(),
        };
        Some(self.preview_dialog(name, body, t("cancel"), actions, palette, cx))
    }

    /// The dialog about the person whom the user followed a link to.
    pub(super) fn render_person_preview(
        &self,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let chat = self.chat.read(cx);
        let account = chat.active()?;
        let id = chat.pages.previewed_person.clone()?;
        let member = chat
            .open_members()
            .and_then(|members| members.iter().find(|m| m.id == id));
        let chat_with = account
            .conversations
            .items()
            .iter()
            .find(|c| c.peer.as_ref().is_some_and(|peer| peer.user_id == id));
        let (name, avatar) = match (member, chat_with) {
            (Some(member), _) => (member.name.clone(), member.avatar.clone()),
            (None, Some(chat)) => (chat.name.clone(), chat.avatar.clone()),
            (None, None) => (id.clone(), None),
        };
        let you = account.user_id == id;
        let muted = palette.muted_foreground;
        // A direct chat's comes by itself; anyone else's was asked for.
        let status = match chat_with {
            Some(chat) => (chat.presence, chat.status.as_deref()),
            None => {
                let known = account.people.presence.get(&id);
                known.map_or((None, None), |(now, status)| (*now, status.as_deref()))
            }
        };
        let status = super::info::people::presence_line(status.0, status.1);
        let status = (!status.is_empty()).then_some(status);
        let time = chat_with.and_then(|chat| chat.time_zone.as_deref());
        let pronouns = chat_with.and_then(|chat| chat.about.pronouns.clone());
        let about = pronouns
            .into_iter()
            .chain(status)
            .chain(super::clock::time_in(time));
        let body = div()
            .flex()
            .items_center()
            .gap_3()
            .child(avatar_or_image(
                account.shown_avatar(avatar.as_deref()),
                Face::Person(&id),
                &name,
                48.,
                palette,
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .t_title()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(palette.foreground)
                            .child(match you {
                                true => tr!("name-you", name = name.as_str()),
                                false => name.clone(),
                            }),
                    )
                    .when(name != id, |d| {
                        d.child(
                            selectable("person-address", id.clone())
                                .t_small()
                                .text_color(muted),
                        )
                    })
                    .children(about.map(|line| div().t_small().text_color(muted).child(line))),
            );
        let link = chat.capabilities().makes_links.then(|| {
            let link = ChatLink::Person(id.clone());
            button(
                "person-link",
                t("copy-link"),
                ButtonKind::Secondary,
                palette,
                cx.listener(move |this, _, _, cx| this.copy_link(&link, cx)),
            )
            .into_any_element()
        });
        // With nothing to do about them but to look, it does not cancel.
        let close = match you {
            true => t("close"),
            false => t("cancel"),
        };
        let write = (!you).then(|| {
            button(
                "person-message",
                t("message-them"),
                ButtonKind::Primary,
                palette,
                cx.listener(move |this, _, window, cx| {
                    this.leave_timeline(window, cx);
                    this.chat.update(cx, |chat, cx| {
                        chat.close_preview(cx);
                        // Opens the chat there is, if there is one.
                        chat.add_contact(id.clone());
                    });
                    this.wait_for_conversation(cx);
                }),
            )
            .into_any_element()
        });
        let actions = link.into_iter().chain(write).collect();
        Some(self.preview_dialog(name, body, close, actions, palette, cx))
    }

    /// A dialog about someone or something, with what the user may do about
    /// it, and what the button says that closes it.
    fn preview_dialog(
        &self,
        name: String,
        body: gpui::Div,
        close: &'static str,
        actions: Vec<AnyElement>,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> AnyElement {
        let overlay = div()
            .id("preview-overlay")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center();
        let layer = self
            .hooks
            .pad_dialog(overlay, 16.)
            .bg(gpui::black().opacity(0.5))
            .occlude()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .w_full()
                    .max_w(px(440.))
                    .p_5()
                    .rounded(px(12.))
                    .bg(palette.surface)
                    .border_1()
                    .border_color(palette.border)
                    .shadow_lg()
                    .child(body)
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            .child(button(
                                "preview-cancel",
                                close,
                                ButtonKind::Ghost,
                                palette,
                                cx.listener(|this, _, window, cx| this.leave_preview(window, cx)),
                            ))
                            .children(actions),
                    ),
            );
        dialog("preview-overlay", name, layer).into_any_element()
    }

    /// Opens a conversation the user is in, or a space's rooms.
    pub(super) fn open_known(
        &mut self,
        id: caelum_core::ConversationId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let space = self
            .chat
            .read(cx)
            .active()
            .is_some_and(|a| a.spaces.iter().any(|s| s.id == id));
        match space {
            true => self.open_space_page(id, window, cx),
            false => self.open_conversation(id, cx),
        }
    }
}
