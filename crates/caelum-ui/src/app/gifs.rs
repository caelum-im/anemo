// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Saving GIFs from messages, and the saved ones in the emoji picker.

use std::collections::HashMap;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use caelum_core::Message;
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, Styled as _,
    Window, div,
};

use super::CaelumApp;
use super::emoji::{EmojiRow, EmojiTarget, STICKER_CELL};
use crate::i18n::{t, tr};
use crate::icons::{Icon, icon};
use crate::images::Picture;
use crate::motion::HoverFadeExt as _;
use crate::state::{Preview, SavedGif};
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
    /// Those the picker shows, by their files, once read; `None` until then
    /// or if they cannot be.
    pictures: HashMap<PathBuf, Option<Picture>>,
    /// Those saved from a file in the media cache, as their messages only show
    /// a smaller copy that does not tell.
    from: HashMap<PathBuf, SavedGif>,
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
    /// A message's picture, if the timeline has it whole.
    fn whole_picture(&self, message: &Message, cx: &Context<Self>) -> Option<Picture> {
        match self.chat.read(cx).preview(&message.id)? {
            Preview::Ready {
                image, whole: true, ..
            } => Some(image.clone()),
            _ => None,
        }
    }

    /// Where the file of a message's GIF is cached.
    fn gif_cache(&self, message: &Message, cx: &Context<Self>) -> Option<PathBuf> {
        let mime = super::media::openable_mime(message.attachment.as_ref()?)?;
        Some(self.media_path(&self.media_key(message, cx)?, &mime, cx))
    }

    /// The saved GIF that a message's file is.
    pub(super) fn saved_gif(&self, message: &Message, cx: &Context<Self>) -> Option<SavedGif> {
        let chat = self.chat.read(cx);
        if let Some(picture) = self.whole_picture(message, cx) {
            return chat.saved_gif(&picture).cloned();
        }
        let gif = self.gifs.from.get(&self.gif_cache(message, cx)?)?;
        chat.saved_gifs().contains(gif).then(|| gif.clone())
    }

    /// Saves the GIF of a message, downloading it first where only a smaller
    /// copy is here, or takes it out of the saved ones.
    pub(super) fn toggle_gif(&mut self, message: &Message, cx: &mut Context<Self>) {
        if let Some(gif) = self.saved_gif(message, cx) {
            self.chat.update(cx, |chat, cx| chat.remove_gif(&gif, cx));
            cx.notify();
            return;
        }
        let Some(attachment) = &message.attachment else {
            return;
        };
        let name = attachment.name.clone();
        if let Some(picture) = self.whole_picture(message, cx) {
            let (_, bytes) = picture.data();
            self.chat
                .update(cx, |chat, cx| chat.save_gif(name, &bytes, cx));
            cx.notify();
            return;
        }
        let (Some(key), Some(path)) = (self.media_key(message, cx), self.gif_cache(message, cx))
        else {
            return;
        };
        if caelum_core::fs::is_file(&path) {
            self.keep_gif(name, &path, cx);
        } else {
            self.fetch(&key, path, super::media::Then::KeepGif(name), cx);
        }
    }

    /// Saves the GIF in the media cache at `path`.
    pub(super) fn keep_gif(&mut self, name: String, path: &Path, cx: &mut Context<Self>) {
        let read = caelum_core::fs::read(path);
        let gif = self.chat.update(cx, |chat, cx| match read {
            Ok(bytes) => chat.save_gif(name, &bytes, cx),
            Err(e) => {
                chat.error = Some(tr!("gifs-could-not-save-gif", error = e.to_string()));
                cx.notify();
                None
            }
        });
        if let Some(gif) = gif {
            self.gifs.from.insert(path.to_owned(), gif);
        }
        cx.notify();
    }

    /// Whether the picker can switch to the saved GIFs: it writes in the
    /// composer, and there are some.
    pub(super) fn offers_gifs(&self, cx: &Context<Self>) -> bool {
        self.open.emoji == Some(EmojiTarget::Composer)
            && (self.picker.gifs || !self.chat.read(cx).saved_gifs().is_empty())
    }

    /// Lets go of the pictures the picker showed.
    pub(super) fn forget_gif_pictures(&mut self) {
        self.gifs.pictures = HashMap::new();
    }

    /// Sends a saved GIF, which answers the message that the composer replies
    /// to, as a sticker does.
    fn pick_gif(&mut self, gif: &SavedGif, cx: &mut Context<Self>) {
        self.open.emoji = None;
        self.forget_gif_pictures();
        let reply_to = match self.open.editing {
            Some(_) => None,
            None => self.writing.along.replying_to.take().map(|(id, _)| id),
        };
        self.chat
            .update(cx, |chat, cx| chat.send_gif(gif, reply_to, cx));
        self.messages.jump_to_end();
        cx.notify();
    }

    /// Reads the GIFs in these rows of the picker that were not yet.
    pub(super) fn read_gifs(&mut self, rows: Range<usize>, cx: &mut Context<Self>) {
        let chat = self.chat.read(cx);
        let shown = self.picker.rows.get(rows).unwrap_or_default();
        let wanted: Vec<PathBuf> = shown
            .iter()
            .filter_map(|row| match row {
                EmojiRow::Gifs(gifs) => Some(gifs),
                _ => None,
            })
            .flatten()
            .map(|gif| chat.gif_path(gif))
            .filter(|path| !self.gifs.pictures.contains_key(path))
            .collect();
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
                let path = self.chat.read(cx).gif_path(gif);
                let picture = match self.gifs.pictures.get(&path) {
                    Some(Some(picture)) => picture
                        .clone()
                        .cover(GIF, GIF)
                        .rounded(px(8.))
                        .into_any_element(),
                    _ => icon(Icon::ImagePlay, 22., palette.muted_foreground).into_any_element(),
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
                                t("menu-remove-gif"),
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
        self.picker.stickers = false;
        self.picker.editor = None;
        self.show_picker_page(window, cx);
    }
}
