// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Pages that list rooms to open or join, a space's or a server's, or the
//! messages found in all of them, in the place of a conversation: beside the list on wide windows, a screen of
//! their own on phones.

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
};

use super::CaelumApp;
use crate::i18n::{t, tr};
use crate::icons::Icon;
use crate::layout::{button_inset, header};
use crate::motion::HoverFade;
use crate::theme::{Palette, Type as _, space};
use crate::widgets::{ButtonKind, button, icon_button, selectable};
use crate::zoom::px;

/// How wide what is on a page gets: a room's name and the button to join it
/// stay near each other.
const WIDTH: f32 = 960.;

/// What a page of rooms or messages shows, and where loading them is at.
pub(super) struct RoomsPage {
    pub title: String,
    /// Buttons at the end of the header.
    pub actions: Vec<HoverFade<gpui_base::Button>>,
    /// What stands over them.
    pub top: gpui::Div,
    pub rows: Vec<AnyElement>,
    /// What to say while they load.
    pub loading: Option<&'static str>,
    /// What to say of why they did not.
    pub error: Option<String>,
    /// What to say when there are none.
    pub nothing: String,
    /// The server has more of them.
    pub more: bool,
}

impl CaelumApp {
    /// The page that is open, if one is.
    pub(super) fn render_page(
        &self,
        palette: &Palette,
        narrow: bool,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let chat = self.chat.read(cx);
        let account = chat.active()?;
        let pages = &chat.pages;
        let page = if let Some(listing) = &pages.space_rooms {
            self.space_page(account, listing, palette, window, cx)
        } else if let Some(directory) = &pages.directory {
            self.directory_page(account, directory, palette, window, cx)
        } else {
            let search = pages.messages.as_ref()?;
            self.search_all_page(account, search, palette, window, cx)
        };
        Some(self.render_rooms_page(page, palette, narrow, cx))
    }

    fn render_rooms_page(
        &self,
        page: RoomsPage,
        palette: &Palette,
        narrow: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let muted = palette.muted_foreground;
        let line = |text: String, color| div().p_4().t_small().text_color(color).child(text);
        let none = page.rows.is_empty() && page.loading.is_none() && page.error.is_none();
        let head = header()
            .gap_1()
            .pr(button_inset())
            .border_color(palette.border)
            .map(|d| match narrow {
                true => d.pl(button_inset()),
                false => d.pl(px(space::GUTTER)),
            })
            .when(narrow, |d| {
                d.child(icon_button(
                    "page-back",
                    Icon::ArrowLeft,
                    t("back-to-conversations"),
                    palette,
                    cx.listener(|this, _, _, cx| this.close_page(cx)),
                ))
            })
            .child(
                selectable("page-title", page.title)
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .t_title()
                    .text_color(palette.foreground),
            )
            .children(page.actions)
            .when(!narrow, |d| {
                d.child(icon_button(
                    "page-close",
                    Icon::X,
                    t("close"),
                    palette,
                    cx.listener(|this, _, _, cx| this.close_page(cx)),
                ))
            });
        let list = div()
            .w_full()
            .max_w(px(WIDTH))
            .mx_auto()
            .child(page.top)
            .children(page.rows)
            .children(page.loading.map(|text| line(text.into(), muted)))
            .children(page.error.map(|text| line(text, palette.destructive)))
            .when(none, |d| d.child(line(page.nothing, muted)))
            .when(page.more && page.loading.is_none(), |d| {
                d.child(div().px_4().py_3().child(button(
                    "page-more",
                    t("load-more"),
                    ButtonKind::Secondary,
                    palette,
                    cx.listener(|this, _, _, cx| {
                        this.chat.update(cx, |chat, cx| chat.more_of_page(cx));
                    }),
                )))
            });
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .pb(px(self.hooks.keyboard_height()))
            .bg(palette.background)
            .child(head)
            .child(
                div()
                    .id("page-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(list),
            )
            .into_any_element()
    }
}

/// What a page says when its rooms do not load.
pub(super) fn rooms_failed(error: &str) -> String {
    tr!("page-failed", error = error)
}

/// How many are in a room.
pub(super) fn member_count(members: u64) -> SharedString {
    tr!("members", count = members).into()
}
