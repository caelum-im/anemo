// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Saving GIFs from messages, and the saved ones in the emoji picker.

use std::collections::HashMap;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;

use caelum_core::Message;
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, Styled as _,
    Window, div,
};

use super::CaelumApp;
use super::emoji::{EmojiRow, EmojiTarget, STICKER_CELL};
use crate::icons::{Icon, icon};
use crate::images::Picture;
use crate::motion::HoverFadeExt as _;
use crate::state::{Avatar, SavedGif};
use crate::theme::Palette;
use crate::widgets::{Button, icon_button_in};
use crate::zoom::px;

/// Side of a saved GIF in its cell.
const GIF: f32 = STICKER_CELL - 8.;
/// Side of the button in its corner.
const STAR: f32 = 28.;

/// What the app knows of GIFs beyond the list of saved ones.
#[derive(Default)]
pub(super) struct GifState {
    /// Those on this device that the picker shows, by their files, once read;
    /// `None` until then or if they cannot be.
    pictures: HashMap<PathBuf, Option<Picture>>,
    /// The picker asked for others.
    loaded: bool,
}

/// The star of a GIF that is saved.
pub(super) fn starred() -> gpui::Hsla {
    gpui::hsla(45. / 360., 1., 0.55, 1.)
}

/// The saved GIFs whose names have every word of `query`, in rows of so many.
pub(super) fn gif_rows(query: &str, saved: &[SavedGif], columns: usize) -> Vec<EmojiRow> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    let found: Vec<SavedGif> = saved
        .iter()
        .filter(|gif| {
            let name = gif.name.to_lowercase();
            words.iter().all(|word| name.contains(word.as_str()))
        })
        .cloned()
        .collect();
    let rows = found.chunks((columns / 2).max(1));
    rows.map(|row| EmojiRow::Gifs(row.to_vec())).collect()
}

impl CaelumApp {
    /// Saves the GIF of a message, or takes it out of the saved ones.
    pub(super) fn toggle_gif(&mut self, message: &Message, cx: &mut Context<Self>) {
        self.chat
            .update(cx, |chat, cx| match chat.saved_gif(message).cloned() {
                Some(gif) => chat.remove_gif(&gif, cx),
                None => chat.save_gif(message, cx),
            });
        cx.notify();
    }

    /// Whether the picker can switch to the saved GIFs: it writes in the
    /// composer, and there are some.
    pub(super) fn offers_gifs(&self, cx: &Context<Self>) -> bool {
        self.open.emoji == Some(EmojiTarget::Composer)
            && (self.picker.gifs || !self.chat.read(cx).saved_gifs().is_empty())
    }

    /// Lets go of the pictures the picker showed.
    pub(super) fn forget_gif_pictures(&mut self, cx: &mut Context<Self>) {
        self.gifs.pictures = HashMap::new();
        if std::mem::take(&mut self.gifs.loaded) {
            self.chat.update(cx, |chat, _| chat.forget_gif_pictures());
        }
    }

    /// Sends a saved GIF, which answers the message that the composer replies
    /// to, as a sticker does.
    fn pick_gif(&mut self, gif: &SavedGif, cx: &mut Context<Self>) {
        self.open.emoji = None;
        let replying_to = self.writing.along.replying_to.as_ref();
        let replying_to = replying_to.filter(|_| self.open.editing.is_none());
        let reply_to = replying_to.map(|(id, _)| id.clone());
        let answers = reply_to.is_some();
        let sent = self
            .chat
            .update(cx, |chat, cx| chat.send_gif(gif, reply_to, cx));
        if sent && answers {
            self.writing.along.replying_to = None;
        }
        self.forget_gif_pictures(cx);
        self.messages.jump_to_end();
        cx.notify();
    }

    /// Reads or loads the GIFs in these rows of the picker that were not yet.
    pub(super) fn read_gifs(&mut self, rows: Range<usize>, cx: &mut Context<Self>) {
        // It still shows while it fades away.
        if self.open.emoji.is_none() {
            return;
        }
        let chat = self.chat.read(cx);
        let shown = self.picker.rows.get(rows).unwrap_or_default();
        let shown = shown.iter().filter_map(|row| match row {
            EmojiRow::Gifs(gifs) => Some(gifs),
            _ => None,
        });
        let (here, elsewhere): (Vec<_>, Vec<_>) = shown
            .flatten()
            .partition(|gif| chat.gif_path(gif).is_some());
        let elsewhere: Vec<SavedGif> = elsewhere
            .into_iter()
            .filter(|gif| chat.gif_picture(gif).is_none())
            .cloned()
            .collect();
        let wanted: Vec<PathBuf> = here
            .into_iter()
            .filter_map(|gif| chat.gif_path(gif))
            .filter(|path| !self.gifs.pictures.contains_key(path))
            .collect();
        if !elsewhere.is_empty() {
            self.gifs.loaded = true;
            self.chat.update(cx, |chat, _| {
                elsewhere.iter().for_each(|gif| chat.load_gif(gif))
            });
        }
        for path in wanted {
            self.gifs.pictures.insert(path.clone(), None);
            let file = path.clone();
            let read = cx.background_executor().spawn(async move {
                let bytes = caelum_core::fs::read(&file).ok()?;
                let kind = imagesize::image_type(&bytes).ok()?;
                Some(Picture::new(kind, Arc::new(bytes)))
            });
            cx.spawn(async move |this, cx| {
                let picture = read.await;
                let _ = this.update(cx, |this, cx| {
                    // Unless the picker closed meanwhile.
                    if let Some(shown) = this.gifs.pictures.get_mut(&path) {
                        *shown = picture;
                        cx.notify();
                    }
                });
            })
            .detach();
        }
    }

    /// A row of saved GIFs, each with a star that takes it out of them.
    pub(super) fn render_gif_row(
        &self,
        ix: usize,
        gifs: &[SavedGif],
        palette: &Palette,
        cx: &Context<Self>,
    ) -> AnyElement {
        div()
            .h(px(STICKER_CELL))
            .flex()
            .children(gifs.iter().enumerate().map(|(n, gif)| {
                let chat = self.chat.read(cx);
                let (picture, failed) = match (chat.gif_path(gif), chat.gif_picture(gif)) {
                    (Some(path), _) => (self.gifs.pictures.get(&path).cloned().flatten(), false),
                    (None, Some(Avatar::Ready(picture))) => (Some(picture.clone()), false),
                    (None, picture) => (None, matches!(picture, Some(Avatar::Failed))),
                };
                let picture = match picture {
                    Some(picture) => picture.cover(GIF, GIF).rounded(px(8.)).into_any_element(),
                    None => {
                        let glyph = if failed { Icon::Ban } else { Icon::ImagePlay };
                        icon(glyph, 22., palette.muted_foreground).into_any_element()
                    }
                };
                let (sent, removed) = (gif.clone(), gif.clone());
                div()
                    .relative()
                    .size(px(STICKER_CELL))
                    .child(
                        Button::new(gpui::ElementId::Name(format!("gif-{ix}-{n}").into()))
                            .accessibility_label(gif.name.clone())
                            .debug_selector(move || format!("gif-{ix}-{n}"))
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(STICKER_CELL))
                            .rounded(px(8.))
                            .cursor_pointer()
                            .hover_fade(gpui::transparent_black(), palette.accent)
                            .on_click(cx.listener(move |this, _, _, cx| this.pick_gif(&sent, cx)))
                            .child(picture),
                    )
                    .child(
                        div().absolute().top(px(6.)).right(px(6.)).occlude().child(
                            icon_button_in(
                                gpui::ElementId::Name(format!("gif-remove-{ix}-{n}").into()),
                                Icon::Star,
                                16.,
                                starred(),
                                "Remove from saved GIFs",
                                palette,
                                cx.listener(move |this, _, _, cx| {
                                    this.chat
                                        .update(cx, |chat, cx| chat.remove_gif(&removed, cx));
                                    this.refresh_emoji(cx);
                                    cx.notify();
                                }),
                            )
                            .size(px(STAR))
                            .colors(gpui::black().opacity(0.55), gpui::black().opacity(0.75)),
                        ),
                    )
            }))
            .into_any_element()
    }

    /// Switches between emoji and saved GIFs.
    pub(super) fn toggle_gifs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.picker.gifs = !self.picker.gifs;
        if self.picker.gifs {
            // One that came, or failed to, after the picker closed the last
            // time is asked for anew.
            self.chat.update(cx, |chat, _| chat.forget_gif_pictures());
        }
        self.picker.stickers = false;
        self.picker.editor = None;
        self.show_picker_page(window, cx);
    }
}
