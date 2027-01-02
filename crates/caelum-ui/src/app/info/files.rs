// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! The pictures, videos and files of a conversation, in a tab of the side
//! panel: those among the messages that are loaded, and a button that looks
//! for earlier ones.

use std::ops::Range;
use std::rc::Rc;

use caelum_core::{AttachmentKind, ConversationKind, Message, MessageKind, format_size};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div,
};

use super::{CaelumApp, SideTab};
use crate::app::{WIDE_LAYOUT, choice_chip, format_day, media};
use crate::i18n::t;
use crate::icons::{Icon, icon};
use crate::layout::{Edge as _, card_tile, chip_row};
use crate::motion::HoverFadeExt as _;
use crate::theme::{Palette, Type as _, space};
use crate::widgets::{Button, ButtonKind, button, icon_button_in, rows_in_sight};
use crate::zoom::{self, px};

/// A picture's side is at least this, as many in a row as fit.
const LEAST_TILE: f32 = 84.;
const TILE_GAP: f32 = 4.;
/// The height of a file's row.
const FILE_ROW: f32 = 52.;
/// A search for earlier ones goes on until it found as many as this, or
/// has gone through so many pages of messages.
const ENOUGH: usize = 6;
const PAGES: usize = 20;

/// Which of them show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::app) enum FileKind {
    /// Pictures and videos.
    #[default]
    Pictures,
    /// All others.
    Files,
}

impl FileKind {
    fn has(self, kind: AttachmentKind) -> bool {
        let seen = matches!(kind, AttachmentKind::Image | AttachmentKind::Video);
        seen == (self == Self::Pictures)
    }
}

/// A search for earlier files under way.
#[derive(Clone, Copy, Debug)]
pub(in crate::app) struct Looking {
    /// How many there were before it.
    had: usize,
    /// How many pages of messages it has loaded.
    pages: usize,
}

/// The files of this kind in `messages`, the latest first.
fn files(messages: &[Message], kind: FileKind) -> Vec<Message> {
    let of = |message: &Message| -> Vec<Message> {
        let mut files: Vec<_> = message.further_files().collect();
        files.reverse();
        files.push(message.clone());
        files
    };
    messages
        .iter()
        .rev()
        .filter(|m| m.attachment.is_some() && m.kind != MessageKind::Redacted)
        .flat_map(of)
        .filter(|m| {
            let file = m.attachment.as_ref();
            file.is_some_and(|a| kind.has(a.kind) && !a.sticker)
        })
        .collect()
}

impl CaelumApp {
    fn shared_files(&self, cx: &gpui::App) -> Vec<Message> {
        let timeline = self.chat.read(cx).active_timeline();
        let messages = timeline.map(|t| t.messages()).unwrap_or_default();
        files(messages, self.open.files_shown)
    }

    /// Looks for files in earlier messages than are loaded.
    fn look_for_files(&mut self, cx: &mut Context<Self>) {
        let had = self.shared_files(cx).len();
        self.open.files_sought = Some(Looking { had, pages: 0 });
        self.chat.update(cx, |chat, _| chat.error = None);
        self.seek_files(cx);
        cx.notify();
    }

    /// Goes on with that, if it is under way, once a page of messages is in.
    pub(in crate::app) fn seek_files(&mut self, cx: &mut Context<Self>) {
        let Some(Looking { had, pages }) = self.open.files_sought else {
            return;
        };
        let chat = self.chat.read(cx);
        let timeline = chat.active_timeline();
        if timeline.is_some_and(|t| t.loading_older) {
            return;
        }
        let ends = chat.error.is_some() || timeline.is_none_or(|t| t.at_start);
        if ends || pages == PAGES || self.shared_files(cx).len() >= had + ENOUGH {
            self.open.files_sought = None;
            cx.notify();
            return;
        }
        self.open.files_sought = Some(Looking {
            had,
            pages: pages + 1,
        });
        self.chat.update(cx, |chat, cx| chat.load_older(cx));
    }

    /// The files of the open conversation, for their pane: beside it, or on a
    /// phone in its place.
    pub(in crate::app) fn render_files(
        &self,
        palette: &Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let chat = self.chat.read(cx);
        let account = chat.active()?;
        let open = account
            .conversations
            .get(chat.active_conversation.as_ref()?)?;
        let group = open.kind == ConversationKind::Group;
        let at_start = chat.active_timeline().is_none_or(|t| t.at_start);
        let narrow = zoom::viewport_width(window) < WIDE_LAYOUT;
        let width = match narrow {
            true => zoom::viewport_width(window),
            false => self.side_width(window, cx),
        } - 2. * space::GUTTER;
        let kind = self.open.files_shown;
        let files = Rc::new(self.shared_files(cx));
        let none = files.is_empty();
        let chip = |id: &'static str, label: &'static str, this: FileKind| {
            choice_chip(id.into(), label, None, this == kind, palette)
                .debug_selector(move || id.into())
                .on_click(cx.listener(move |app, _, _, cx| {
                    app.open.files_shown = this;
                    app.open.files_sought = None;
                    cx.notify();
                }))
        };
        let list = match kind {
            FileKind::Pictures => {
                let columns = (width / LEAST_TILE).floor().max(2.);
                let side = ((width - (columns - 1.) * TILE_GAP) / columns).floor();
                let columns = columns as usize;
                rows_in_sight(
                    files.len().div_ceil(columns),
                    px(side),
                    px(TILE_GAP),
                    cx.processor(move |this, rows: Range<usize>, _, cx| {
                        let palette = Palette::get(cx);
                        rows.map(|row| {
                            let end = ((row + 1) * columns).min(files.len());
                            let tiles = files[row * columns..end]
                                .iter()
                                .map(|file| this.render_picture_tile(file, side, &palette, cx))
                                .collect::<Vec<_>>();
                            let row = div().flex().gap(px(TILE_GAP)).children(tiles);
                            row.into_any_element()
                        })
                        .collect()
                    }),
                )
            }
            FileKind::Files => rows_in_sight(
                files.len(),
                px(FILE_ROW),
                px(0.),
                cx.processor(move |this, rows: Range<usize>, _, cx| {
                    let palette = Palette::get(cx);
                    files[rows]
                        .iter()
                        .map(|file| this.render_file_row(file, &palette, cx))
                        .collect()
                }),
            ),
        };
        let looking = self.open.files_sought.is_some();
        let about = match (none, at_start, kind) {
            (_, _, _) if looking => t("files-looking"),
            (true, true, FileKind::Pictures) => t("files-no-pictures"),
            (true, true, FileKind::Files) => t("files-none"),
            (true, false, FileKind::Pictures) => t("files-no-recent-pictures"),
            (true, false, FileKind::Files) => t("files-none-recent"),
            (false, true, _) => t("files-all"),
            (false, false, _) => t("files-recent"),
        };
        let foot = div()
            .flex()
            .flex_col()
            .items_start()
            .gap_2()
            .child(
                div()
                    .debug_selector(|| "files-about".into())
                    .t_small()
                    .text_color(palette.muted_foreground)
                    .child(about),
            )
            .when(!at_start, |d| {
                let look = cx.listener(|this, _, _, cx| this.look_for_files(cx));
                let label = t("files-earlier");
                let button = button("files-earlier", label, ButtonKind::Secondary, palette, look);
                d.child(
                    button
                        .debug_selector(|| "files-earlier".into())
                        .disabled(looking),
                )
            });
        Some(
            div()
                .flex()
                .flex_col()
                .size_full()
                .when(!narrow, |d| d.border_l_1().border_color(palette.border))
                .bg(palette.sidebar)
                .child(self.render_side_header(SideTab::Files, group, narrow, palette, cx))
                .child(
                    chip_row()
                        .flex_none()
                        .px_4()
                        .pt_4()
                        .pb_2()
                        .child(chip(
                            "files-pictures",
                            t("files-pictures"),
                            FileKind::Pictures,
                        ))
                        .child(chip("files-others", t("files-others"), FileKind::Files)),
                )
                .child(
                    div()
                        // Each kind scrolls by itself.
                        .id(("files-scroll", kind as usize))
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .px_4()
                        .pt_2()
                        .pb_6()
                        .child(list)
                        .child(foot),
                )
                .into_any_element(),
        )
    }

    /// A picture or video, in a square.
    fn render_picture_tile(
        &self,
        file: &Message,
        side: f32,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(attachment) = &file.attachment else {
            return div().into_any_element();
        };
        if !self.chat.read(cx).covers(file) {
            let ink = palette.foreground;
            let picture =
                self.render_attachment(file, attachment, Some((side, side)), ink, palette, cx);
            return div()
                .debug_selector(|| "files-picture".into())
                .child(picture)
                .into_any_element();
        }
        // Its sender hides it until it is asked for.
        let hidden = file.clone();
        Button::new(gpui::ElementId::Name(
            format!("files-show-{}", file.id).into(),
        ))
        .accessibility_label(match attachment.kind {
            AttachmentKind::Video => t("show-video"),
            _ => t("show-picture"),
        })
        .flex()
        .items_center()
        .justify_center()
        .size(px(side))
        .rounded(px(8.))
        .cursor_pointer()
        .hover_fade(palette.muted, palette.fill_hover)
        .on_click(cx.listener(move |this, _, _, cx| this.uncover(&hidden, cx)))
        .child(icon(Icon::EyeOff, 18., palette.muted_foreground))
        .into_any_element()
    }

    /// Any other file: its name, and who sent it when. Leads to its message.
    fn render_file_row(
        &self,
        file: &Message,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(attachment) = &file.attachment else {
            return div().into_any_element();
        };
        let covered = self.chat.read(cx).covers(file);
        let name = match (covered, attachment.voice) {
            (true, _) => t("spoiler").to_owned(),
            (false, true) => t("files-voice").to_owned(),
            (false, false) => attachment.name.clone(),
        };
        let size = match self.chat.read(cx).download(&file.id) {
            Some((received, total)) => Some(media::progress(received, total)),
            None if attachment.kind == AttachmentKind::Audio => {
                attachment.duration_ms.map(caelum_core::format_duration)
            }
            None => attachment.size.map(format_size),
        };
        let detail = size
            .into_iter()
            .chain([file.sender_name.clone(), format_day(file.timestamp_ms)])
            .collect::<Vec<_>>()
            .join(" · ");
        let element = |what: &str| gpui::ElementId::Name(format!("{what}-{}", file.id).into());
        let glyph = match attachment.kind {
            AttachmentKind::Audio => Icon::Music,
            _ => Icon::File,
        };
        let (shown, saved) = (file.clone(), file.clone());
        div()
            .id(element("file-row"))
            .debug_selector(|| "file-row".into())
            .flex()
            .items_center()
            .gap_3()
            .h(px(FILE_ROW))
            .fill_past_edges()
            .px_2()
            .rounded(px(8.))
            .cursor_pointer()
            .hover_fade(gpui::transparent_black(), palette.accent)
            .on_click(cx.listener(move |this, _, window, cx| this.show_listed(&shown, window, cx)))
            .child(card_tile(
                icon(glyph, 18., palette.muted_foreground),
                palette,
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .t_small()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(palette.foreground)
                            .child(name),
                    )
                    .child(
                        div()
                            .truncate()
                            .t_meta()
                            .text_color(palette.muted_foreground)
                            .child(detail),
                    ),
            )
            .when(!covered, |d| {
                d.child(icon_button_in(
                    element("file-save"),
                    Icon::Download,
                    16.,
                    palette.muted_foreground,
                    t("files-save"),
                    palette,
                    cx.listener(move |this, _, _, cx| {
                        this.save(&saved, cx);
                        cx.stop_propagation();
                    }),
                ))
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use caelum_core::Attachment;

    use super::*;

    #[test]
    fn the_latest_file_of_each_kind_comes_first() {
        let file = |kind| Attachment {
            kind,
            ..Default::default()
        };
        let said = |id: &str, files: Vec<Attachment>| {
            let mut message = Message::text(id, "@ann:example.org", "", 5);
            let mut files = files.into_iter();
            message.attachment = files.next();
            message.more_files = files.collect();
            message
        };
        let (image, video) = (file(AttachmentKind::Image), file(AttachmentKind::Video));
        let (audio, other) = (file(AttachmentKind::Audio), file(AttachmentKind::File));
        let sticker = Attachment {
            sticker: true,
            ..image.clone()
        };
        let mut gone = said("gone", vec![image.clone()]);
        gone.kind = MessageKind::Redacted;
        let messages = [
            said("words", Vec::new()),
            said("old", vec![image.clone(), other, video.clone()]),
            gone,
            said("sticker", vec![sticker]),
            said("voice", vec![audio]),
            said("new", vec![video]),
        ];
        let ids = |kind| {
            files(&messages, kind)
                .iter()
                .map(|m| m.id.clone())
                .collect::<Vec<_>>()
        };
        let of_old = |n| caelum_core::file_id("old", n);
        assert_eq!(
            ids(FileKind::Pictures),
            ["new".to_owned(), of_old(2), "old".to_owned()]
        );
        assert_eq!(ids(FileKind::Files), ["voice".to_owned(), of_old(1)]);
    }
}
