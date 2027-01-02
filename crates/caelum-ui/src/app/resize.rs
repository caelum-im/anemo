// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Dragging the edges of the conversation list and of the panel beside a
//! conversation, to make them wider or narrower.

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, ParentElement as _, Pixels, Styled as _, Window, div,
};

use super::{CaelumApp, RAIL_WIDTH};
use crate::state::PaneWidth;
use crate::theme::Palette;
use crate::zoom::{self, px};

/// What the messages keep of the window, unless it is too narrow for that.
const TIMELINE: f32 = 360.;
/// How wide the strip is that takes the pointer, over the edge.
const GRIP: f32 = 8.;

/// An edge that is being dragged.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Dragged {
    pane: PaneWidth,
    /// Where the pointer took it, and how wide the pane was.
    from: Pixels,
    width: f32,
}

impl PaneWidth {
    /// The narrowest, the widest, and what it is until the user drags it.
    const fn limits(self) -> (f32, f32, f32) {
        match self {
            Self::List => (200., 420., 240.),
            Self::Side => (240., 480., 300.),
        }
    }
}

/// How wide `pane` shows where there are `room` pixels for it: as wide as the
/// user `chose`, if the window has room for that.
fn fitted(pane: PaneWidth, chose: Option<f32>, room: f32) -> f32 {
    let (least, most, usual) = pane.limits();
    let width = chose.unwrap_or(usual).clamp(least, most);
    // What it is at first always fits, as the layout counts on it.
    width.min(room.max(usual.min(width)))
}

impl CaelumApp {
    /// How wide the conversation list beside a conversation is.
    pub(super) fn list_width(&self, window: &Window, cx: &gpui::App) -> f32 {
        let width = zoom::viewport_width(window);
        let chose = |pane| self.chat.read(cx).pane_width(pane);
        // The panel beside the conversation gives way first, but not below
        // what it is at first.
        let side = self.side_shown(width, cx).map_or(0., |_| {
            let (.., usual) = PaneWidth::Side.limits();
            fitted(PaneWidth::Side, chose(PaneWidth::Side), usual)
        });
        let room = width - RAIL_WIDTH - side - TIMELINE;
        fitted(PaneWidth::List, chose(PaneWidth::List), room)
    }

    /// How wide the panel beside a conversation is, whichever tab it shows.
    pub(super) fn side_width(&self, window: &Window, cx: &gpui::App) -> f32 {
        let chose = self.chat.read(cx).pane_width(PaneWidth::Side);
        let list = self.list_width(window, cx);
        let room = zoom::viewport_width(window) - RAIL_WIDTH - list - TIMELINE;
        fitted(PaneWidth::Side, chose, room)
    }

    /// The edges that can be dragged, over the panes. Fingers would take
    /// them by mistake.
    pub(super) fn render_edges(
        &self,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        if crate::layout::touch_screen() {
            return Vec::new();
        }
        let list = self.list_width(window, cx);
        let side = self
            .side_shown(zoom::viewport_width(window), cx)
            .map(|_| self.side_width(window, cx));
        let edge = |pane: PaneWidth, width: f32| {
            let name = match pane {
                PaneWidth::List => "list-edge",
                PaneWidth::Side => "side-edge",
            };
            let dragged = self.dragged.is_some_and(|dragged| dragged.pane == pane);
            let brand = palette.brand;
            div()
                .id(name)
                .debug_selector(|| name.into())
                .group(name)
                .absolute()
                .top_0()
                .bottom_0()
                .w(px(GRIP))
                .map(|d| match pane {
                    PaneWidth::List => d.left(px(RAIL_WIDTH + width - GRIP / 2.)),
                    PaneWidth::Side => d.right(px(width - GRIP / 2.)),
                })
                .flex()
                .justify_center()
                .cursor_col_resize()
                .occlude()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        if event.click_count > 1 {
                            // As it was at first.
                            this.dragged = None;
                            this.chat.update(cx, |chat, cx| {
                                chat.set_pane_width(pane, None, cx);
                                chat.keep_pane_widths();
                            });
                        } else {
                            this.dragged = Some(Dragged {
                                pane,
                                from: event.position.x,
                                width,
                            });
                        }
                        cx.notify();
                    }),
                )
                .child(
                    div()
                        .w(px(2.))
                        .h_full()
                        .when(dragged, |d| d.bg(brand))
                        .group_hover(name, move |s| s.bg(brand)),
                )
                .into_any_element()
        };
        let mut edges = vec![edge(PaneWidth::List, list)];
        edges.extend(side.map(|side| edge(PaneWidth::Side, side)));
        edges
    }

    /// Over everything while an edge is dragged, so that the pointer may
    /// leave the edge and lights nothing up on its way.
    pub(super) fn render_dragging(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let dragged = self.dragged?;
        Some(
            div()
                .id("dragging-edge")
                .absolute()
                .inset_0()
                .occlude()
                .cursor_col_resize()
                .on_mouse_move(
                    cx.listener(move |this, event: &MouseMoveEvent, window, cx| {
                        if event.pressed_button != Some(MouseButton::Left) {
                            return this.drop_edge(cx);
                        }
                        let moved = f32::from(event.position.x - dragged.from) / zoom::factor();
                        let width = match dragged.pane {
                            PaneWidth::List => dragged.width + moved,
                            PaneWidth::Side => dragged.width - moved,
                        };
                        this.chat.update(cx, |chat, cx| {
                            chat.set_pane_width(dragged.pane, Some(width), cx)
                        });
                        // Only as wide as the pane can be is kept. Past that, the
                        // edge waits for the pointer to come back to it.
                        let got = match dragged.pane {
                            PaneWidth::List => this.list_width(window, cx),
                            PaneWidth::Side => this.side_width(window, cx),
                        };
                        this.chat.update(cx, |chat, cx| {
                            chat.set_pane_width(dragged.pane, Some(got), cx)
                        });
                    }),
                )
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.drop_edge(cx)),
                )
                .on_mouse_up_out(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.drop_edge(cx)),
                )
                .into_any_element(),
        )
    }

    fn drop_edge(&mut self, cx: &mut Context<Self>) {
        self.dragged = None;
        self.chat.read(cx).keep_pane_widths();
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panes_leave_room_for_the_messages() {
        use PaneWidth::{List, Side};
        // Nothing chosen: as they always were, however little room there is.
        assert_eq!(fitted(List, None, 900.), 240.);
        assert_eq!(fitted(Side, None, 50.), 300.);
        // What the user chose, within limits.
        assert_eq!(fitted(List, Some(350.), 900.), 350.);
        assert_eq!(fitted(List, Some(50.), 900.), 200.);
        assert_eq!(fitted(Side, Some(2000.), 900.), 480.);
        // In a narrow window a wide one gives way, and a narrow one stays.
        assert_eq!(fitted(List, Some(400.), 288.), 288.);
        assert_eq!(fitted(List, Some(400.), 100.), 240.);
        assert_eq!(fitted(Side, Some(260.), 50.), 260.);
    }
}
