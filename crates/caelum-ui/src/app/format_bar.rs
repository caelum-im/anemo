// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! The bar over the composer that marks what is selected in it: bold, in a
//! colour, hidden until tapped. It writes the marks that could be typed.

use std::ops::Range;

use gpui::{
    Context, Focusable as _, InteractiveElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _,
};

use super::CaelumApp;
use crate::i18n::t;
use crate::icons::{Icon, icon};
use crate::layout::target_size;
use crate::markup::{self, Mark};
use crate::theme::{Palette, space};
use crate::widgets::{Button, icon_button_in, with_tooltip};
use crate::zoom::px;

/// The colours to choose from, as the marks name them. Others are typed, and
/// whoever reads them sees a shade that is legible there.
const COLORS: [(&str, u32); 6] = [
    ("red", 0xff0000),
    ("orange", 0xffa500),
    ("gold", 0xffd700),
    ("green", 0x008000),
    ("blue", 0x0000ff),
    ("purple", 0x800080),
];

impl CaelumApp {
    /// What is selected in the composer, while the user writes there or goes
    /// through the buttons around it with Tab, as this bar is among them.
    fn composer_selection(&self, window: &Window, cx: &gpui::App) -> Option<Range<usize>> {
        let composer = self.composer.read(cx);
        let range = composer.selected_range();
        let beside = || {
            let other_field = self.writing.along.hides_attached.as_ref();
            self.composing.contains_focused(window, cx)
                && !other_field.is_some_and(|d| d.reason.focus_handle(cx).is_focused(window))
                && self.open.menu.is_none()
                && self.open.emoji.is_none()
                && !self.media.recording()
        };
        ((composer.focus_handle(cx).is_focused(window) || beside())
            && !composer
                .text()
                .slice(range.clone())
                .to_string()
                .trim()
                .is_empty())
        .then_some(range)
    }

    /// Marks what is selected in the composer, or takes the mark away. The
    /// user writes on there, also when the keyboard was on a button.
    pub(super) fn mark_written(&mut self, mark: Mark, window: &mut Window, cx: &mut Context<Self>) {
        let composer = self.composer.read(cx);
        let writing = composer.focus_handle(cx).is_focused(window);
        let range = match writing {
            true => composer.selected_range(),
            false => match self.composer_selection(window, cx) {
                Some(range) => range,
                None => return,
            },
        };
        let change = markup::toggle(&composer.value(), range, mark);
        self.replace_typed(change.range, change.text, window, cx);
        self.composer.update(cx, |composer, cx| {
            composer.set_selected_range(change.selected, cx);
            if !writing {
                composer.focus(window, cx);
            }
        });
        self.open.coloring = false;
        cx.notify();
    }

    /// The bar, while something is selected and nothing else is in its place.
    pub(super) fn render_format_bar(
        &self,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<gpui::Div> {
        let range = self.composer_selection(window, cx)?;
        let text = self.composer.read(cx).value();
        let has = |mark| markup::has(&text, range.clone(), mark);
        let button = |id: &'static str, glyph: Icon, label: &'static str, mark: Mark| {
            let on = has(mark);
            let color = if on {
                palette.brand
            } else {
                palette.foreground
            };
            icon_button_in(
                id,
                glyph,
                18.,
                color,
                label,
                palette,
                cx.listener(move |this, _, window, cx| this.mark_written(mark, window, cx)),
            )
            .selected(on)
            .debug_selector(move || id.to_owned())
        };
        let coloring = self.open.coloring;
        // The padding is in what scrolls, which would cut off the ring around
        // the button with the focus.
        let bar = div().id("format-bar").flex().p_1().overflow_x_scroll();
        let bar = match coloring {
            false => bar
                .child(button(
                    "format-bold",
                    Icon::Bold,
                    t("format-bold"),
                    Mark::Bold,
                ))
                .child(button(
                    "format-italic",
                    Icon::Italic,
                    t("format-italic"),
                    Mark::Italic,
                ))
                .child(button(
                    "format-strike",
                    Icon::Strikethrough,
                    t("format-strike"),
                    Mark::Strike,
                ))
                .child(button(
                    "format-code",
                    Icon::Code,
                    t("format-code"),
                    Mark::Code,
                ))
                .child(button(
                    "format-link",
                    Icon::Link,
                    t("format-link"),
                    Mark::Link,
                ))
                .child(button(
                    "format-quote",
                    Icon::TextQuote,
                    t("format-quote"),
                    Mark::Quote,
                ))
                .child(button(
                    "format-spoiler",
                    Icon::EyeOff,
                    t("spoiler"),
                    Mark::Spoiler,
                ))
                .child(
                    icon_button_in(
                        "format-color",
                        Icon::Palette,
                        18.,
                        palette.foreground,
                        t("format-color"),
                        palette,
                        cx.listener(|this, _, _, cx| {
                            this.open.coloring = true;
                            cx.notify();
                        }),
                    )
                    .map(|button| button.track_focus(&self.coloring))
                    .debug_selector(|| "format-color".into()),
                ),
            true => bar
                .child(
                    icon_button_in(
                        "format-back",
                        Icon::ArrowLeft,
                        18.,
                        palette.foreground,
                        t("back"),
                        palette,
                        cx.listener(|this, _, _, cx| {
                            this.open.coloring = false;
                            cx.notify();
                        }),
                    )
                    .map(|button| button.track_focus(&self.coloring)),
                )
                .children(COLORS.map(|(name, rgb)| {
                    let mark = Mark::Color(name);
                    let on = has(mark);
                    let fill = gpui::rgb(rgb).into();
                    let swatch = Button::new(format!("format-color-{name}"))
                        .debug_selector(move || format!("format-color-{name}"))
                        .accessibility_label(color_name(name))
                        .selected(on)
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(target_size(space::ICON_BUTTON))
                        .rounded(px(8.))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.mark_written(mark, window, cx)
                        }))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(20.))
                                .rounded_full()
                                .border_1()
                                .border_color(palette.border_strong)
                                .bg(fill)
                                .when(on, |d| {
                                    let ink = crate::theme::contrasting_ink(fill);
                                    d.child(icon(Icon::Check, 12., ink))
                                }),
                        );
                    with_tooltip(swatch, color_name(name))
                })),
        };
        Some(
            div()
                .absolute()
                .bottom(gpui::relative(1.))
                .left(gpui::px(-1.))
                .max_w_full()
                .mb_2()
                .occlude()
                // A press would give a button the focus, and with that close
                // the on-screen keyboard, and this.
                .capture_any_mouse_down(|_, window, _| window.prevent_default())
                .rounded(px(10.))
                .border_1()
                .border_color(palette.border)
                .bg(palette.elevated)
                .shadow(palette.popover_shadow())
                .child(bar),
        )
    }
}

fn color_name(name: &str) -> &'static str {
    match name {
        "red" => t("color-red"),
        "orange" => t("color-orange"),
        "gold" => t("color-gold"),
        "green" => t("color-green"),
        "blue" => t("color-blue"),
        _ => t("color-purple"),
    }
}
