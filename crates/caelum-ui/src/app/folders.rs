// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! The user's folders in the list of conversations: their rows, their menu,
//! and moving conversations into them and out.

use caelum_core::{Conversation, ConversationId, NotifyLevel};
use gpui::{
    AnyElement, AppContext as _, Bounds, Context, FontWeight, InteractiveElement, IntoElement,
    ParentElement as _, Pixels, Point, Render, SharedString, Styled, Window, div,
    prelude::FluentBuilder as _,
};

use super::add::AddBox;
use super::sidebar::{Activity, name_row};
use super::{CaelumApp, MenuKind};
use crate::i18n::{t, tr};
use crate::icons::{Icon, icon};
use crate::motion::HoverFadeExt as _;
use crate::state::{FolderId, JustClosed};
use crate::theme::{Palette, Type as _};
use crate::widgets::{Button, MenuItem, badge, checkbox_row, on_long_press};
use crate::zoom::px;

/// How much further in the rows of a folder start than others.
pub(super) const INDENT: f32 = 14.;

/// A conversation dragged from the list, which shows as its name.
pub(super) struct DraggedChat {
    pub id: ConversationId,
    pub name: SharedString,
    pub folder: Option<FolderId>,
}

/// What follows the pointer while a conversation is dragged.
struct DraggedName(SharedString);

impl Render for DraggedName {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::get(cx);
        div()
            .max_w(px(220.))
            .px_3()
            .py_1()
            .rounded(px(6.))
            .border_1()
            .border_color(palette.border)
            .bg(palette.elevated)
            .shadow(palette.popover_shadow())
            .t_name()
            .text_color(palette.foreground)
            .child(div().truncate().child(self.0.clone()))
    }
}

impl DraggedChat {
    /// Draws it under the pointer.
    pub fn drawn(&self, cx: &mut gpui::App) -> gpui::Entity<impl Render + use<>> {
        let name = self.name.clone();
        cx.new(|_| DraggedName(name))
    }
}

/// Has conversations dropped on `row` go in `folder`, or out of theirs with
/// `None`. `of` is the conversation the row is of, if any: dropped where it
/// was, it opens, as the pointer only slipped during a click.
pub(super) fn takes_chats<E: InteractiveElement>(
    row: E,
    of: Option<ConversationId>,
    folder: Option<FolderId>,
    palette: &Palette,
    cx: &Context<CaelumApp>,
) -> E {
    let wash = palette.brand.opacity(0.15);
    let own = of.clone();
    row.can_drop(move |dragged, _, _| {
        let dragged = dragged.downcast_ref::<DraggedChat>();
        dragged.is_some_and(|dragged| dragged.folder != folder || own.as_ref() == Some(&dragged.id))
    })
    .drag_over::<DraggedChat>(move |style, dragged, _, _| match dragged.folder == folder {
        true => style,
        false => style.bg(wash),
    })
    .on_drop(cx.listener(move |this, dragged: &DraggedChat, _, cx| {
        if of.as_ref() == Some(&dragged.id) {
            return this.open_conversation(dragged.id.clone(), cx);
        }
        this.chat
            .update(cx, |chat, cx| chat.move_to_folder(&dragged.id, folder, cx));
    }))
}

impl CaelumApp {
    /// A folder's row in the list, which opens and closes it. `open` is
    /// whether what is in it shows under it, and `activity` what waits there.
    pub(super) fn render_folder(
        &self,
        id: FolderId,
        open: bool,
        activity: Activity,
        motion: Option<crate::motion::RowMotion>,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let chat = self.chat.read(cx);
        let Some(folder) = chat.folder(id) else {
            return div().into_any_element();
        };
        let name = folder.name.clone();
        let muted = chat.folder_notify(folder) == Some(NotifyLevel::Off);
        // What was looked for shows, however the folder is.
        let folds = !self.list_narrowed(cx);
        let menu_open = self.folder_menu_open_for(id);
        // Open, its conversations say so themselves.
        let unread = activity.unread && !open;
        let waiting = if open { 0 } else { activity.mentions };
        let spoken = match (open, waiting, unread) {
            (true, ..) => tr!("folder-open-label", name = name.as_str()),
            (false, 0, false) => tr!("folder-closed-label", name = name.as_str()),
            (false, ..) => tr!("folder-unread-label", name = name.as_str()),
        };
        let (glyph, chevron) = match open {
            true => (Icon::FolderOpen, Icon::ChevronDown),
            false => (Icon::Folder, Icon::ChevronRight),
        };
        let ink = match unread {
            true => palette.foreground,
            false => palette.muted_foreground,
        };
        let row = Button::new(gpui::ElementId::Name(format!("folder-{id}").into()))
            .accessibility_label(spoken)
            .flex()
            .items_center()
            .gap_2()
            .w_full()
            .h(px(name_row() - 2.))
            .px_2()
            .rounded(px(6.))
            .when(folds, |d| d.cursor_pointer())
            .hover_fade(
                match menu_open {
                    true => palette.fill_hover,
                    false => gpui::transparent_black(),
                },
                palette.fill_hover,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                if !this.list_narrowed(cx) {
                    this.chat.update(cx, |chat, cx| chat.toggle_folder(id, cx));
                }
            }))
            .child(icon(glyph, 18., ink))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .t_name()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(ink)
                    .child(name),
            )
            .when(muted, |d| d.child(icon(Icon::BellOff, 12., palette.faint)))
            .when(waiting > 0, |d| {
                d.child(badge(
                    waiting.min(999).to_string(),
                    palette.primary,
                    palette.primary_foreground,
                ))
            })
            .when(folds, |d| d.child(icon(chevron, 14., palette.faint)));
        let app = cx.entity().downgrade();
        let frame = div()
            .relative()
            .flex()
            .items_center()
            .w_full()
            .h(px(name_row()))
            .px_2()
            .when_some(motion, |d, motion| {
                d.top(motion.offset).opacity(motion.opacity)
            })
            .child(div().flex_1().min_w_0().child(row))
            .on_mouse_down(
                gpui::MouseButton::Right,
                cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                    this.open_folder_menu(id, event.position, cx);
                    cx.stop_propagation();
                }),
            )
            .child(on_long_press(move |at, _, cx| {
                app.update(cx, |this, cx| {
                    this.open_folder_menu(id, at, cx);
                    this.menus.held = true;
                })
                .ok();
            }));
        takes_chats(frame, None, Some(id), palette, cx).into_any_element()
    }

    /// Opens a folder's menu at `at`, as a right click or a held touch asks.
    pub(super) fn open_folder_menu(
        &mut self,
        id: FolderId,
        at: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.menus.folder = Some(id);
        self.menus.close_chats = false;
        self.menus.held = false;
        self.open.menu = Some((MenuKind::Folder, Bounds::new(at, Default::default())));
        cx.notify();
    }

    fn folder_menu_open_for(&self, id: FolderId) -> bool {
        self.open.menu.is_some_and(|(kind, _)| {
            matches!(
                kind,
                MenuKind::Folder | MenuKind::FolderNotify | MenuKind::FolderDelete
            )
        }) && self.menus.folder == Some(id)
    }

    pub(super) fn folder_menu(&self, cx: &Context<Self>) -> Vec<MenuItem> {
        let Some(id) = self.menus.folder else {
            return Vec::new();
        };
        vec![
            MenuItem::page(
                "folder-notify",
                Icon::Bell,
                t("notifications"),
                self.turn_menu(MenuKind::FolderNotify, cx),
            ),
            MenuItem::action(
                "folder-rename",
                Icon::Pencil,
                t("folder-rename"),
                self.menu_action(cx, move |this, window, cx| {
                    this.add.folder = Some(id);
                    this.open_add_box(AddBox::RenameFolder, window, cx);
                }),
            ),
            MenuItem::Separator,
            MenuItem::danger(
                "folder-delete",
                Icon::Trash2,
                t("folder-delete"),
                self.turn_menu(MenuKind::FolderDelete, cx),
            ),
        ]
    }

    /// What of everything in the folder notifies the user, with what they
    /// chose for it checked once that is so.
    pub(super) fn folder_notify_menu(&self, cx: &Context<Self>) -> Vec<MenuItem> {
        let chat = self.chat.read(cx);
        let Some(folder) = self.menus.folder.and_then(|id| chat.folder(id)) else {
            return Vec::new();
        };
        let (id, chosen) = (folder.id, chat.folder_notify(folder));
        let mut items = vec![
            self.back_item(
                "folder-notify-back",
                t("notifications"),
                MenuKind::Folder,
                cx,
            ),
            MenuItem::Separator,
        ];
        items.extend(super::row_menu::notify_levels().map(|(level, label)| {
            MenuItem::choice(
                format!("folder-notify-{label}"),
                label,
                chosen == Some(level),
                self.menu_action(cx, move |this, _, cx| {
                    this.chat
                        .update(cx, |chat, cx| chat.set_folder_notify(id, level, cx))
                }),
            )
        }));
        items
    }

    /// Asks whether to delete the folder, and what becomes of what is in it.
    pub(super) fn folder_delete_menu(&self, cx: &Context<Self>) -> Vec<MenuItem> {
        let folder = self.menus.folder;
        let Some(folder) = folder.and_then(|id| self.chat.read(cx).folder(id)) else {
            return Vec::new();
        };
        let palette = Palette::get(cx);
        let id = folder.id;
        let close = self.menus.close_chats;
        let question = tr!("folder-delete-ask", name = folder.name.as_str());
        let mut items = vec![MenuItem::Element(
            div()
                .px_2()
                .py_1()
                .t_small()
                .text_color(palette.muted_foreground)
                .child(question)
                .into_any_element(),
        )];
        if !folder.chats.is_empty() {
            let checkbox = checkbox_row(
                "folder-close-chats",
                t("folder-close-chats"),
                match close {
                    true => t("folder-close-chats-on"),
                    false => t("folder-close-chats-off"),
                },
                close,
                &palette,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.menus.close_chats = !close;
                cx.notify();
            }));
            items.push(MenuItem::Element(checkbox.into_any_element()));
        }
        items.extend([
            MenuItem::danger(
                "folder-delete-confirm",
                Icon::Trash2,
                t("delete"),
                self.menu_action(cx, move |this, window, cx| {
                    this.delete_folder(id, window, cx)
                }),
            ),
            MenuItem::action(
                "folder-delete-cancel",
                Icon::X,
                t("cancel"),
                self.turn_menu(MenuKind::Folder, cx),
            ),
        ]);
        items
    }

    fn delete_folder(&mut self, id: FolderId, window: &mut Window, cx: &mut Context<Self>) {
        let close = std::mem::take(&mut self.menus.close_chats);
        let chat = self.chat.read(cx);
        let open = chat.active_conversation.as_ref();
        if close && open.is_some_and(|open| chat.folder_of(open) == Some(id)) {
            self.close_open(window, cx);
        }
        self.chat
            .update(cx, |chat, cx| chat.delete_folder(id, close, cx));
    }

    /// The folders that the conversation of the open menu can go in, with the
    /// one it is in checked.
    pub(super) fn row_move_menu(&self, cx: &Context<Self>) -> Vec<MenuItem> {
        let Some(row) = self.menus.row.clone() else {
            return Vec::new();
        };
        let chat = self.chat.read(cx);
        let current = chat.folder_of(&row);
        let to = |folder: Option<FolderId>| {
            let row = row.clone();
            self.menu_action(cx, move |this, _, cx| {
                this.chat
                    .update(cx, |chat, cx| chat.move_to_folder(&row, folder, cx))
            })
        };
        let mut items = vec![
            self.back_item("row-move-back", t("row-move"), MenuKind::Row, cx),
            MenuItem::Separator,
        ];
        items.extend(chat.folders().iter().map(|folder| {
            MenuItem::choice(
                format!("row-move-{}", folder.id),
                folder.name.clone(),
                current == Some(folder.id),
                to(Some(folder.id)),
            )
        }));
        if !chat.folders().is_empty() {
            items.push(MenuItem::Separator);
        }
        if current.is_some() {
            items.push(MenuItem::action(
                "row-move-out",
                Icon::FolderOutput,
                t("row-move-out"),
                to(None),
            ));
        }
        items.push(MenuItem::action(
            "row-move-new",
            Icon::FolderPlus,
            t("folder-new"),
            self.menu_action(cx, move |this, window, cx| {
                this.add.chat = Some(row.clone());
                this.open_add_box(AddBox::Folder, window, cx);
            }),
        ));
        items
    }

    /// Hides a conversation from the list, and says how it comes back.
    pub(super) fn close_chat(
        &mut self,
        conversation: &Conversation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = &conversation.id;
        let chat = self.chat.read(cx);
        let Some(account) = chat.active_account.clone() else {
            return;
        };
        let open = chat.active_conversation.as_ref() == Some(id);
        if open {
            self.close_open(window, cx);
        }
        let name = conversation.name.as_str();
        // Nothing that happens in a muted one brings it back.
        let told = match conversation.notify {
            NotifyLevel::Off => tr!("chat-closed-muted", name = name),
            _ => tr!("chat-closed", name = name),
        };
        self.chat.update(cx, |chat, cx| {
            chat.close_chats(std::slice::from_ref(id), cx);
            let closed = JustClosed {
                account,
                chat: id.clone(),
                open,
            };
            chat.offer_undo(told, closed, cx);
        });
    }

    /// Lists a conversation again that the user closed, and shows it if it
    /// was open.
    pub(super) fn undo_close(&mut self, closed: &JustClosed, cx: &mut Context<Self>) {
        self.chat.update(cx, |chat, cx| chat.undo_close(closed, cx));
        let here = self.chat.read(cx).active_account.as_ref() == Some(&closed.account);
        if closed.open && here {
            self.open_conversation(closed.chat.clone(), cx);
        }
    }

    /// Makes or renames the folder that the dialog names.
    pub(super) fn submit_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.fields.folder_name.read(cx).value().trim().to_owned();
        if name.is_empty() {
            self.fields
                .folder_name
                .update(cx, |s, cx| s.focus(window, cx));
            return;
        }
        let (folder, row) = (self.add.folder.take(), self.add.chat.take());
        if let Some(account) = self.add.account.take() {
            // An empty folder matches nothing that narrows the list, and
            // would not show.
            let shows = folder.is_some() || row.is_some();
            if !shows && self.chat.read(cx).active_account.as_ref() == Some(&account) {
                self.widen_list(window, cx);
            }
            self.chat.update(cx, |chat, cx| match folder {
                Some(id) => chat.rename_folder(&account, id, name, cx),
                None => chat.create_folder(&account, name, row.as_ref(), cx),
            });
        }
        self.finish_add_box(window, cx);
    }
}
