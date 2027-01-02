// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Searching the messages of every conversation, on a page in the place of
//! the open one.

use caelum_core::{ConversationId, ConversationKind, Message};
use gpui::{
    Context, InteractiveElement as _, IntoElement as _, ParentElement as _, SharedString,
    Styled as _, Window, div,
};
use gpui_base::Button;

use super::CaelumApp;
use super::page::RoomsPage;
use super::search::{SEARCH_PAUSE, count_line, found_row, mark, went};
use crate::i18n::{t, tr};
use crate::icons::Icon;
use crate::motion::{HoverFade, HoverFadeExt as _};
use crate::state::{Account, MessageSearch};
use crate::theme::{Palette, Type as _};
use crate::widgets::{bare_text_field, icon_button_in, target_size};
use crate::zoom::px;

impl CaelumApp {
    /// Opens the search of every conversation, for `query`, or else for what
    /// was searched for last.
    pub(super) fn open_search_all(
        &mut self,
        query: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.chat.read(cx).active().is_none() {
            return;
        }
        if self.chat.read(cx).active_conversation.is_some() {
            self.leave_timeline(window, cx);
        }
        self.open = Default::default();
        self.fields.search_all.update(cx, |input, cx| {
            if let Some(query) = query {
                input.set_value(query, window, cx);
            }
            input.focus(window, cx);
        });
        self.submit_search_all(cx);
    }

    pub(super) fn submit_search_all(&mut self, cx: &mut Context<Self>) {
        self.search_debounce = None;
        let query = self.fields.search_all.read(cx).value().to_string();
        self.chat
            .update(cx, |chat, cx| chat.search_everywhere(query, cx));
    }

    /// Searches a moment after the user stops typing.
    pub(super) fn search_all_typed(&mut self, cx: &mut Context<Self>) {
        // What is set as the page opens is searched for at once.
        let query = self.fields.search_all.read(cx).value();
        let page = self.chat.read(cx).pages.messages.as_ref();
        if page.is_none_or(|page| page.query == query.trim()) {
            return;
        }
        self.search_debounce = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SEARCH_PAUSE).await;
            let _ = this.update(cx, |this, cx| {
                if this.chat.read(cx).pages.messages.is_some() {
                    this.submit_search_all(cx);
                }
            });
        }));
    }

    /// Opens the conversation a message was found in, at it.
    fn show_found_in(
        &mut self,
        conversation: ConversationId,
        message: &Message,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = message.event_id.as_ref().unwrap_or(&message.id);
        self.open_linked(conversation, Some(id.clone()), window, cx);
    }

    pub(super) fn search_all_page(
        &self,
        account: &Account,
        search: &MessageSearch,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> RoomsPage {
        let mark = mark(palette);
        let rows = search
            .found
            .iter()
            .enumerate()
            .map(|(ix, (id, message))| {
                let conversation = account.conversations.get(id);
                // A chat with someone has their name already.
                let place = conversation
                    .filter(|c| c.kind == ConversationKind::Group || message.own)
                    .map(|c| tr!("search-in", place = c.name.as_str()));
                let key = message.sender_avatar.as_deref();
                let picture = account.picture_in(id, &message.sender_id, key);
                let (id, tap) = (id.clone(), message.clone());
                found_row(
                    ("found", ix),
                    message,
                    place,
                    picture,
                    &search.query,
                    mark,
                    palette,
                )
                .debug_selector(move || format!("found-{ix}"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.show_found_in(id.clone(), &tap, window, cx)
                }))
                .into_any_element()
            })
            .collect::<Vec<_>>();
        let has_query = !self.fields.search_all.read(cx).value().is_empty();
        let clear = has_query.then(|| {
            icon_button_in(
                "search-all-clear",
                Icon::X,
                14.,
                palette.muted_foreground,
                t("clear"),
                palette,
                cx.listener(|this, _, window, cx| {
                    this.fields.search_all.update(cx, |input, cx| {
                        input.set_value("", window, cx);
                        input.focus(window, cx);
                    });
                    this.submit_search_all(cx);
                }),
            )
            // layout: without a fill, in a field that is as high as a finger
            .size(target_size(24.))
            .into_any_element()
        });
        let found = search.found.len();
        let searched = !search.query.is_empty() && !search.loading;
        let top = div()
            .child(div().px_4().pt_4().pb_2().child(bare_text_field(
                "search-all-field",
                t("search-all"),
                &self.fields.search_all,
                clear,
                false,
                palette,
                window,
                cx,
            )))
            .children(search.reach.filter(|_| searched).map(|reach| {
                div()
                    .px_4()
                    .pb_2()
                    .t_meta()
                    .text_color(palette.muted_foreground)
                    .child(went(reach))
            }))
            .children((found > 0).then(|| {
                count_line(found, palette)
                    .border_b_1()
                    .border_color(palette.border)
                    .pb_2()
            }));
        RoomsPage {
            title: t("search-all").to_owned(),
            actions: Vec::new(),
            top,
            rows,
            loading: search.loading.then(|| t("searching")),
            error: search
                .error
                .as_ref()
                .map(|error| tr!("search-failed", error = error.as_str())),
            nothing: match search.query.is_empty() {
                true => t("search-all-about").to_owned(),
                false => tr!("search-all-nothing", query = search.query.as_str()),
            },
            more: false,
        }
    }
}

/// Leads from a list that `query` narrows to the names with it, to the
/// messages that have it. `on` while the keys have chosen it.
pub(super) fn messages_with(
    id: &'static str,
    query: &str,
    on: bool,
    palette: &Palette,
) -> HoverFade<Button> {
    let label: SharedString = tr!("search-all-for", query = query).into();
    let plain = match on {
        true => palette.accent,
        false => gpui::transparent_black(),
    };
    Button::new(id)
        .debug_selector(move || id.into())
        .accessibility_label(label.clone())
        .flex()
        .items_center()
        .w_full()
        .rounded(px(8.))
        .cursor_pointer()
        .hover_fade(plain, palette.accent)
        .t_small()
        .text_color(palette.foreground)
        .child(div().flex_1().min_w_0().truncate().child(label))
}
