// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! The menu of a conversation in the list, and of a space on the rail: what
//! can be done with it without opening it.

use caelum_core::{
    Conversation, ConversationCommand, ConversationId, ConversationKind, ConversationTag,
    NotifyLevel,
};
use gpui::{
    Bounds, Context, IntoElement as _, ParentElement as _, Pixels, Point, Styled as _, div,
};

use super::{CaelumApp, MenuKind};
use crate::i18n::{t, tr};
use crate::icons::Icon;
use crate::theme::{Palette, Type as _};
use crate::widgets::MenuItem;

impl CaelumApp {
    /// Opens `id`'s menu at `at`, as a right click or a held touch asks.
    pub(super) fn open_row_menu(
        &mut self,
        id: ConversationId,
        at: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.menus.row = Some(id);
        self.menus.held = false;
        self.open.menu = Some((MenuKind::Row, Bounds::new(at, Default::default())));
        cx.notify();
    }

    /// Opens the menu of the top-level space `id` at `at`, if there is
    /// another to move it past.
    pub(super) fn open_space_menu(
        &mut self,
        id: ConversationId,
        at: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        if self.chat.read(cx).space_can_move(&id) == (false, false) {
            return;
        }
        self.menus.row = Some(id);
        self.menus.held = false;
        self.open.menu = Some((MenuKind::Space, Bounds::new(at, Default::default())));
        cx.notify();
    }

    pub(super) fn space_menu(&self, cx: &Context<Self>) -> Vec<MenuItem> {
        let Some(space) = &self.menus.row else {
            return Vec::new();
        };
        let (up, down) = self.chat.read(cx).space_can_move(space);
        let step = |id: &'static str, glyph, label: &'static str, up| {
            let space = space.clone();
            let action = self.menu_action(cx, move |this, _, cx| {
                this.chat
                    .update(cx, |chat, cx| chat.move_space(&space, up, cx))
            });
            MenuItem::action(id, glyph, label, action)
        };
        let mut items = Vec::new();
        if up {
            items.push(step("space-up", Icon::ChevronUp, t("row-move-up"), true));
        }
        if down {
            items.push(step(
                "space-down",
                Icon::ChevronDown,
                t("row-move-down"),
                false,
            ));
        }
        items
    }

    /// Whether `id`'s menu is open.
    pub(super) fn row_menu_open_for(&self, id: &ConversationId) -> bool {
        self.open.menu.is_some_and(|(kind, _)| {
            matches!(
                kind,
                MenuKind::Row | MenuKind::RowNotify | MenuKind::RowMove | MenuKind::RowLeave
            )
        }) && self.menus.row.as_ref() == Some(id)
    }

    /// Goes to another page of the open menu, where it is.
    pub(super) fn turn_menu(
        &self,
        kind: MenuKind,
        cx: &Context<Self>,
    ) -> impl Fn(&mut gpui::Window, &mut gpui::App) + 'static {
        let entity = cx.entity();
        move |_, cx| {
            entity.update(cx, |this, cx| {
                if let Some((open, _)) = &mut this.open.menu {
                    *open = kind;
                }
                cx.notify();
            })
        }
    }

    /// The line at the top of a menu's further page, which leads back.
    pub(super) fn back_item(
        &self,
        id: &'static str,
        label: &'static str,
        to: MenuKind,
        cx: &Context<Self>,
    ) -> MenuItem {
        MenuItem::action(id, Icon::ArrowLeft, label, self.turn_menu(to, cx))
    }

    /// The conversation [`Self::menu_row`].
    fn row_of_menu(&self, cx: &gpui::App) -> Option<Conversation> {
        let account = self.chat.read(cx).active()?;
        account.conversations.get(self.menus.row.as_ref()?).cloned()
    }

    /// Closes the menu and has the server do `command`.
    fn row_action(
        &self,
        command: ConversationCommand,
        cx: &Context<Self>,
    ) -> impl Fn(&mut gpui::Window, &mut gpui::App) + 'static {
        self.menu_action(cx, move |this, _, cx| {
            this.chat.read(cx).send_active(command.clone())
        })
    }

    pub(super) fn row_menu(&self, cx: &Context<Self>) -> Vec<MenuItem> {
        let Some(conversation) = self.row_of_menu(cx) else {
            return Vec::new();
        };
        let id = conversation.id.clone();
        let mut items = Vec::new();
        let can = self.chat.read(cx).capabilities();
        if can.organize {
            items.push(self.unread_item(&conversation, cx));
        }
        if can.favourites && conversation.invite.is_none() {
            let tag = |name: &'static str, glyph, label: &'static str, tag, on: bool| {
                let conversation = id.clone();
                let command = ConversationCommand::SetTag {
                    conversation,
                    tag,
                    on,
                };
                MenuItem::action(name, glyph, label, self.row_action(command, cx))
            };
            items.push(match conversation.favourite {
                true => tag(
                    "row-favourite",
                    Icon::StarOff,
                    t("row-remove-favourite"),
                    ConversationTag::Favourite,
                    false,
                ),
                false => tag(
                    "row-favourite",
                    Icon::Star,
                    t("row-add-favourite"),
                    ConversationTag::Favourite,
                    true,
                ),
            });
            if can.organize {
                items.push(match conversation.low_priority {
                    true => tag(
                        "row-low-priority",
                        Icon::ChevronsUp,
                        t("row-normal-priority"),
                        ConversationTag::LowPriority,
                        false,
                    ),
                    false => tag(
                        "row-low-priority",
                        Icon::ChevronsDown,
                        t("row-low-priority"),
                        ConversationTag::LowPriority,
                        true,
                    ),
                });
            }
        }
        items.push(MenuItem::page(
            "row-notify",
            Icon::Bell,
            t("notifications"),
            self.turn_menu(MenuKind::RowNotify, cx),
        ));
        // One the user reads without being in it has a place of its own, and
        // is gone once closed.
        let visited = conversation.visit.is_some();
        if !visited {
            items.push(MenuItem::page(
                "row-move",
                Icon::FolderInput,
                t("row-move"),
                self.turn_menu(MenuKind::RowMove, cx),
            ));
        }
        items.push(MenuItem::Separator);
        if !visited {
            items.push(MenuItem::action("row-close", Icon::X, t("row-close"), {
                let conversation = conversation.clone();
                self.menu_action(cx, move |this, window, cx| {
                    this.close_chat(&conversation, window, cx)
                })
            }));
        }
        if self.can_leave(&conversation, cx) {
            items.push(MenuItem::danger(
                "row-leave",
                Icon::DoorOpen,
                leave_label(&conversation),
                self.turn_menu(MenuKind::RowLeave, cx),
            ));
        }
        items
    }

    /// Marks it unread, or read where it has something to read.
    fn unread_item(&self, conversation: &Conversation, cx: &Context<Self>) -> MenuItem {
        let id = conversation.id.clone();
        if conversation.looks_unread() {
            return MenuItem::action(
                "row-read",
                Icon::CheckCheck,
                t("row-mark-read"),
                self.menu_action(cx, move |this, _, cx| {
                    this.chat
                        .update(cx, |chat, cx| chat.mark_conversation_read(&id, cx))
                }),
            );
        }
        MenuItem::action(
            "row-unread",
            Icon::CircleDot,
            t("row-mark-unread"),
            self.menu_action(cx, move |this, window, cx| {
                let conversation = id.clone();
                let chat = this.chat.read(cx);
                chat.send_active(ConversationCommand::SetMarkedUnread {
                    conversation,
                    unread: true,
                });
                // Being read, it would not stay unread.
                if chat.active_conversation.as_ref() == Some(&id) {
                    this.close_open(window, cx);
                }
            }),
        )
    }

    /// What of the conversation notifies the user, the level it is at
    /// checked.
    pub(super) fn row_notify_menu(&self, cx: &Context<Self>) -> Vec<MenuItem> {
        let Some(conversation) = self.row_of_menu(cx) else {
            return Vec::new();
        };
        let mut items = vec![
            self.back_item("row-notify-back", t("notifications"), MenuKind::Row, cx),
            MenuItem::Separator,
        ];
        items.extend(notify_levels().map(|(level, label)| {
            let command = ConversationCommand::SetNotify {
                conversation: conversation.id.clone(),
                level,
            };
            MenuItem::choice(
                format!("row-notify-{label}"),
                label,
                conversation.notify == level,
                self.row_action(command, cx),
            )
        }));
        items
    }

    /// Whether the user can leave a conversation: a group chat, or a direct
    /// one that is a room too.
    pub(super) fn can_leave(&self, conversation: &Conversation, cx: &gpui::App) -> bool {
        match conversation.kind {
            ConversationKind::Group => true,
            ConversationKind::Direct => self.chat.read(cx).capabilities().leaves_direct_chats,
        }
    }

    /// Asks whether to leave the conversation.
    pub(super) fn row_leave_menu(&self, cx: &Context<Self>) -> Vec<MenuItem> {
        let Some(conversation) = self.row_of_menu(cx) else {
            return Vec::new();
        };
        let palette = Palette::get(cx);
        let question = self.leave_question(&conversation, cx);
        let id = conversation.id.clone();
        vec![
            MenuItem::Element(
                div()
                    .px_2()
                    .py_1()
                    .t_small()
                    .text_color(palette.muted_foreground)
                    .child(question)
                    .into_any_element(),
            ),
            MenuItem::danger(
                "row-leave-confirm",
                Icon::DoorOpen,
                t("leave"),
                self.row_action(
                    ConversationCommand::LeaveConversation {
                        conversation: id,
                        reason: None,
                    },
                    cx,
                ),
            ),
            MenuItem::action(
                "row-leave-cancel",
                Icon::X,
                t("cancel"),
                self.turn_menu(MenuKind::Row, cx),
            ),
        ]
    }

    /// What leaving a conversation means, as a question.
    pub(super) fn leave_question(&self, conversation: &Conversation, cx: &gpui::App) -> String {
        let can = self.chat.read(cx).capabilities();
        let name = conversation.name.as_str();
        let mut said = match conversation.kind {
            ConversationKind::Group => tr!("leave-room-ask", name = name),
            ConversationKind::Direct => tr!("leave-chat-ask", name = name),
        };
        if can.forgets_left_rooms {
            said = format!("{said} {}", t("leave-forgotten"));
        }
        said
    }
}

/// What of a conversation can notify the user, and what each is called.
pub(super) fn notify_levels() -> [(NotifyLevel, &'static str); 4] {
    [
        (NotifyLevel::Default, t("notify-default")),
        (NotifyLevel::All, t("notify-all")),
        (NotifyLevel::Mentions, t("notify-mentions")),
        (NotifyLevel::Off, t("notify-off")),
    ]
}

/// The menu item that asks whether to leave a conversation.
pub(super) fn leave_label(conversation: &Conversation) -> String {
    match conversation.kind {
        ConversationKind::Group => tr!("leave-room", name = conversation.name.as_str()),
        ConversationKind::Direct => t("leave-chat").to_owned(),
    }
}
