// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! The bar over the messages that shows what is pinned in the room.

use caelum_core::Message;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    Styled as _, div,
};

use super::CaelumApp;
use crate::i18n::{t, tr};
use crate::icons::{Icon, icon};
use crate::layout::Edge as _;
use crate::motion::HoverFadeExt as _;
use crate::theme::{Palette, Type as _};
use crate::widgets::{Button, icon_button_in, target_size};
use crate::zoom::px;

/// Height of the bar where a mouse is used.
const BAR: f32 = 36.;

impl CaelumApp {
    /// One pinned message, the one pinned last first. A click goes to it, and
    /// the bar then shows the one pinned before it.
    pub(super) fn render_pinned_bar(
        &self,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let chat = self.chat.read(cx);
        let pinned = chat.last_pinned_first();
        if pinned.is_empty() || chat.hides_pinned() {
            return None;
        }
        let total = pinned.len();
        let at = self.open.pinned_at % total;
        let message = Message::clone(pinned.get(at)?);
        let (name, said) = (message.sender_name.clone(), message.preview());
        let place = (total > 1).then(|| format!("{}/{total}", at + 1));
        let go = Button::new("pinned-bar-go")
            .accessibility_label(tr!("pinned-go", name = name.as_str(), text = said.as_str()))
            .flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .items_center()
            .justify_start()
            .gap_2()
            .pl_4()
            .pr_2()
            .cursor_pointer()
            .hover_fade(gpui::transparent_black(), palette.fill_hover)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open.pinned_at = (at + 1) % total;
                this.go_to(&message, cx);
            }))
            .child(icon(Icon::Pin, 14., palette.brand))
            .child(
                div()
                    .flex_none()
                    .max_w(px(160.))
                    .truncate()
                    .t_small()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(palette.foreground)
                    .child(name),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .t_small()
                    .text_color(palette.muted_foreground)
                    .child(said),
            )
            .when_some(place, |d, place| {
                d.child(
                    div()
                        .flex_none()
                        .t_meta()
                        .text_color(palette.muted_foreground)
                        .child(place),
                )
            });
        Some(
            div()
                .debug_selector(|| "pinned-bar".into())
                .flex()
                .flex_none()
                .items_center()
                .h(target_size(BAR))
                .pr_2()
                .border_b_1()
                .border_color(palette.border)
                .child(go)
                .child(
                    icon_button_in(
                        "pinned-bar-hide",
                        Icon::X,
                        15.,
                        palette.muted_foreground,
                        t("pinned-hide"),
                        palette,
                        cx.listener(|this, _, _, cx| {
                            // It comes back with the one pinned last.
                            this.open.pinned_at = 0;
                            this.chat.update(cx, |chat, cx| chat.hide_pinned(cx))
                        }),
                    )
                    .icon_at_end(),
                )
                .into_any_element(),
        )
    }
}
