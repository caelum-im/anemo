// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! The window's parts that redraw apart from each other. GPUI redraws a
//! view, and every view around it, when it is notified, and each frame of
//! an animation notifies the view it is in. Were the window one view, a
//! pulsing dot or a fading button would rebuild the conversation list and
//! every message on screen for each frame.
//!
//! The state stays in [`CaelumApp`], and a change to it redraws every pane.
//! What moves by itself only redraws the pane it is in: nothing is drawn in
//! the app's own view, as notifying that one counts as a change.

use gpui::{
    AnyElement, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render,
    StyleRefinement, Styled as _, Subscription, WeakEntity, Window, div,
};

use super::{CaelumApp, RAIL_WIDTH};
use crate::theme::Palette;
use crate::zoom::px;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// The whole window, with the other panes in it. Never kept between
    /// frames: a view that is drawn again draws the kept ones inside it
    /// again too, so only the innermost can be kept.
    Window,
    /// The rail, the conversation list and the account panel.
    Side { narrow: bool },
    /// The open conversation's messages.
    Timeline,
    /// The member list beside a group chat.
    Members,
    /// The files of a conversation, there too.
    Files,
}

pub(super) struct Pane {
    app: WeakEntity<CaelumApp>,
    kind: Kind,
    /// Frames drawn, for tests.
    #[cfg(test)]
    pub(super) drawn: usize,
    _app_changes: Subscription,
}

impl Render for Pane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(test)]
        {
            self.drawn += 1;
        }
        let Some(app) = self.app.upgrade() else {
            return div().into_any_element();
        };
        let palette = Palette::get(cx);
        let content = app.update(cx, |app, cx| match self.kind {
            Kind::Window => Some(app.render_window(window, cx)),
            Kind::Side { narrow } => Some(app.render_side(&palette, narrow, window, cx)),
            Kind::Timeline => app.render_open_timeline(&palette, window, cx),
            Kind::Members => app.render_members(&palette, window, cx),
            Kind::Files => app.render_files(&palette, window, cx),
        });
        // A kept view is laid out from its own root, which must fill it.
        let root = div().flex().size_full();
        match self.kind {
            Kind::Window | Kind::Timeline => root.flex_col(),
            Kind::Side { .. } | Kind::Members | Kind::Files => root,
        }
        .children(content)
        .into_any_element()
    }
}

pub(super) struct Panes {
    pub(super) window: Entity<Pane>,
    pub(super) wide_side: Entity<Pane>,
    narrow_side: Entity<Pane>,
    pub(super) timeline: Entity<Pane>,
    pub(super) members: Entity<Pane>,
    files: Entity<Pane>,
}

impl Panes {
    pub(super) fn new(cx: &mut Context<CaelumApp>) -> Self {
        let app = cx.entity();
        let mut pane = |kind| {
            cx.new(|cx| Pane {
                app: app.downgrade(),
                kind,
                #[cfg(test)]
                drawn: 0,
                _app_changes: cx.observe(&app, |_, _, cx| cx.notify()),
            })
        };
        Self {
            window: pane(Kind::Window),
            wide_side: pane(Kind::Side { narrow: false }),
            narrow_side: pane(Kind::Side { narrow: true }),
            timeline: pane(Kind::Timeline),
            members: pane(Kind::Members),
            files: pane(Kind::Files),
        }
    }

    /// The rail and the conversation list, as a phone's screen.
    pub(super) fn narrow_side(&self, window: &Window) -> AnyElement {
        let style = StyleRefinement::default();
        keep(&self.narrow_side, style.size_full(), window)
    }

    /// The same beside a conversation, with the list `width` wide.
    pub(super) fn wide_side(&self, width: f32, window: &Window) -> AnyElement {
        let style = StyleRefinement::default();
        let style = style.flex_none().w(px(RAIL_WIDTH + width)).h_full();
        keep(&self.wide_side, style, window)
    }

    pub(super) fn timeline(&self, window: &Window) -> AnyElement {
        let style = StyleRefinement::default();
        keep(&self.timeline, style.flex_1().min_h_0().w_full(), window)
    }

    pub(super) fn members(&self, width: Option<f32>, window: &Window) -> AnyElement {
        beside(&self.members, width, window)
    }

    pub(super) fn files(&self, width: Option<f32>, window: &Window) -> AnyElement {
        beside(&self.files, width, window)
    }
}

/// `pane` filling a phone's screen, or `width` wide beside a conversation.
fn beside(pane: &Entity<Pane>, width: Option<f32>, window: &Window) -> AnyElement {
    let style = StyleRefinement::default();
    let style = match width {
        None => style.size_full(),
        Some(width) => style.flex_none().w(px(width)).h_full(),
    };
    keep(pane, style, window)
}

/// `pane` laid out as `style` says, and kept from frame to frame until it
/// changes. With a screen reader connected it is drawn for each: GPUI leaves
/// what is in a kept view out of what that is told, as if it were gone.
fn keep(pane: &Entity<Pane>, style: StyleRefinement, window: &Window) -> AnyElement {
    if !window.is_a11y_active() {
        return pane.clone().cached(style).into_any_element();
    }
    let mut frame = div();
    *frame.style() = style;
    frame.child(pane.clone()).into_any_element()
}
