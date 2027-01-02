// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Grey shapes that hold the place of rows on their way, laid out like those
//! rows.

use std::time::Duration;

use gpui::{
    AnimationExt as _, AnyElement, App, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, div, prelude::FluentBuilder as _, relative,
};

use crate::theme::Palette;
use crate::zoom::px;

/// Widths of the names, as parts of the room there is: uneven, as names are.
const NAMES: [f32; 7] = [0.45, 0.6, 0.35, 0.52, 0.7, 0.4, 0.58];

/// Widths of what a message says, line by line.
const WORDS: [&[f32]; 5] = [
    &[0.72, 0.4],
    &[0.55],
    &[0.9, 0.8, 0.3],
    &[0.35],
    &[0.64, 0.5],
];

/// How long the shapes take to fade and come back.
const PULSE: Duration = Duration::from_millis(1600);

fn bar(height: f32, palette: &Palette) -> gpui::Div {
    div()
        .h(px(height))
        .rounded(px(height / 2.))
        .bg(palette.muted)
}

fn circle(side: f32, palette: &Palette) -> gpui::Div {
    div()
        .flex_none()
        .size(px(side))
        .rounded_full()
        .bg(palette.muted)
}

/// The shapes as one thing that says `label` aloud, and pulses unless the
/// system asks for less motion.
fn waiting(id: &'static str, label: &'static str, rows: gpui::Div, cx: &App) -> AnyElement {
    let rows = rows
        .id(id)
        .role(gpui::Role::Status)
        .aria_label(label)
        .debug_selector(|| id.into());
    if cx.reduce_motion() {
        return rows.into_any_element();
    }
    rows.with_animation(
        (id, 0u32),
        gpui::Animation::new(PULSE).repeat(),
        |rows, t| rows.opacity(0.75 + 0.25 * (t * std::f32::consts::TAU).cos()),
    )
    .into_any_element()
}

/// People in a list: a picture and a name.
pub fn people(label: &'static str, palette: &Palette, cx: &App) -> AnyElement {
    let rows = NAMES.map(|width| {
        div()
            .flex()
            .items_center()
            .gap_2()
            .h(px(36.))
            .child(circle(28., palette))
            .child(bar(10., palette).w(relative(width)))
    });
    let rows = div().flex().flex_col().gap_1().children(rows);
    waiting("people-loading", label, rows, cx)
}

/// Conversations in the sidebar, in rows `height` high with pictures `side`
/// wide. In tall ones, what was last said is under the name.
pub fn conversations(
    label: &'static str,
    (height, side): (f32, f32),
    tall: bool,
    palette: &Palette,
    cx: &App,
) -> AnyElement {
    let rows = NAMES.iter().enumerate().map(|(ix, width)| {
        let said = NAMES[(ix + 3) % NAMES.len()];
        div()
            .flex()
            .items_center()
            .gap_2()
            .h(px(height))
            .px_2()
            .child(circle(side, palette))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap_2()
                    .child(bar(10., palette).w(relative(*width)))
                    .when(tall, |d| {
                        d.child(bar(8., palette).w(relative(said)).opacity(0.7))
                    }),
            )
    });
    let rows = div().flex().flex_col().px_2().pt_2().children(rows);
    waiting("list-loading", label, rows, cx)
}

/// Messages at the end of a conversation, with the pictures in a column
/// `gutter` wide.
pub fn messages(label: &'static str, gutter: f32, palette: &Palette, cx: &App) -> AnyElement {
    let rows = WORDS.iter().enumerate().map(|(ix, lines)| {
        let name = NAMES[ix] * 0.35;
        div()
            .flex()
            .items_start()
            .gap_3()
            .child(circle(gutter, palette))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .max_w(px(560.))
                    .gap_2()
                    .pt_1()
                    .child(bar(10., palette).w(relative(name)))
                    .children(
                        lines
                            .iter()
                            .map(|width| bar(10., palette).w(relative(*width)).opacity(0.7)),
                    ),
            )
    });
    let rows = div()
        .size_full()
        .flex()
        .flex_col()
        .justify_end()
        .gap_5()
        .px_4()
        .pb_5()
        .overflow_hidden()
        .children(rows);
    waiting("messages-loading", label, rows, cx)
}

/// Threads in their list: who started one, and what it is about.
pub fn threads(label: &'static str, palette: &Palette, cx: &App) -> AnyElement {
    let rows = NAMES[..4].iter().map(|width| {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .px_4()
            .py_4()
            .border_b_1()
            .border_color(palette.border)
            .child(bar(10., palette).w(relative(width * 0.5)))
            .child(bar(10., palette).w(relative(*width)).opacity(0.7))
    });
    let rows = div().flex().flex_col().children(rows);
    waiting("threads-loading", label, rows, cx)
}
