// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! The GIFs the user saved to send again. They are kept on this device, for
//! all accounts: each as a file named after what is in it, and a list of them.
//! "GIF" means a WebP picture that moves too.

use std::path::{Path, PathBuf};

use caelum_core::{AttachmentKind, Message, Storage, fs, saved};
use gpui::Context;
use imagesize::ImageType;
use serde::{Deserialize, Serialize};

use super::{ChatState, Preview};
use crate::i18n::{t, tr};
use crate::images::{Picture, hash_of};

const LIST: &str = "saved-gifs.json";
const FOLDER: &str = "saved-gifs";

/// A GIF the user saved.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedGif {
    /// The name of its file in the folder of them.
    file: String,
    /// What it was called where it is from, to search it by.
    pub name: String,
}

/// The saved GIFs, the latest first.
#[derive(Default)]
pub(super) struct Gifs {
    saved: Vec<SavedGif>,
}

impl Gifs {
    pub fn load(storage: &Storage) -> Self {
        let root = storage.root();
        let mut saved: Vec<SavedGif> = saved::load(&root.join(LIST)).unwrap_or_default();
        saved.retain(|gif| fs::is_file(root.join(FOLDER).join(&gif.file)));
        Self { saved }
    }
}

/// The name a GIF is kept under, by the [`hash_of`] its bytes. `None` for a
/// file of another kind.
fn file_for(kind: ImageType, hash: u64) -> Option<String> {
    let extension = match kind {
        ImageType::Gif => "gif",
        ImageType::Webp => "webp",
        _ => return None,
    };
    Some(format!("{hash:016x}.{extension}"))
}

impl ChatState {
    /// The GIFs the user saved, the latest first.
    pub fn saved_gifs(&self) -> &[SavedGif] {
        &self.gifs.saved
    }

    /// Where a saved GIF is.
    pub fn gif_path(&self, gif: &SavedGif) -> PathBuf {
        self.storage.root().join(FOLDER).join(&gif.file)
    }

    /// Whether the file of a message of the open conversation is a GIF, as far
    /// as can be told: a small copy of one may stand still.
    pub fn is_gif(&self, message: &Message) -> bool {
        let Some(attachment) = &message.attachment else {
            return false;
        };
        if attachment.kind != AttachmentKind::Image || attachment.sticker || self.covers(message) {
            return false;
        }
        if let Some(Preview::Ready {
            image, whole: true, ..
        }) = self.preview(&message.id)
        {
            let (kind, bytes) = image.data();
            return match kind {
                ImageType::Gif => true,
                ImageType::Webp => caelum_image::animated(&bytes) == Some(true),
                _ => false,
            };
        }
        let guessed = || caelum_core::media::guess_mime(&attachment.name);
        attachment.mime.clone().or_else(guessed).as_deref() == Some("image/gif")
    }

    /// The saved GIF that this picture is. Asked for with every frame of one
    /// that moves, so it does not go through its bytes.
    pub fn saved_gif(&self, picture: &Picture) -> Option<&SavedGif> {
        let file = file_for(picture.kind(), picture.hash())?;
        self.gifs.saved.iter().find(|gif| gif.file == file)
    }

    /// Saves a GIF, called `name` where it is from, and says so. Gives the
    /// saved one, which may have been there before.
    pub fn save_gif(
        &mut self,
        name: String,
        bytes: &[u8],
        cx: &mut Context<Self>,
    ) -> Option<SavedGif> {
        let kind = imagesize::image_type(bytes).ok();
        let Some(file) = kind.and_then(|kind| file_for(kind, hash_of(bytes))) else {
            self.error = Some(t("gifs-gif-webp-pictures-saved").to_owned());
            cx.notify();
            return None;
        };
        if let Some(gif) = self.gifs.saved.iter().find(|gif| gif.file == file) {
            return Some(gif.clone());
        }
        let gif = SavedGif { file, name };
        let path = self.gif_path(&gif);
        let written = path
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write_atomic(&path, bytes));
        if let Err(e) = written {
            self.error = Some(tr!("gifs-could-not-save-gif", error = e.to_string()));
            cx.notify();
            return None;
        }
        self.gifs.saved.insert(0, gif.clone());
        self.list_gifs();
        self.set_notice(t("gifs-saved-gifs-emoji-picker").to_owned(), cx);
        Some(gif)
    }

    /// Takes a GIF out of the saved ones.
    pub fn remove_gif(&mut self, gif: &SavedGif, cx: &mut Context<Self>) {
        self.gifs.saved.retain(|other| other.file != gif.file);
        self.list_gifs();
        if let Err(e) = fs::remove_file(self.gif_path(gif)) {
            log::warn!("removing a saved GIF: {e}");
        }
        cx.notify();
    }

    fn list_gifs(&self) {
        self.save_prefs(LIST, &self.gifs.saved);
    }

    /// Sends a saved GIF to the open conversation, as any file: from a copy
    /// among the media, so that it can be removed while it is on its way.
    pub fn send_gif(&mut self, gif: &SavedGif, reply_to: Option<String>, cx: &mut Context<Self>) {
        let copy = self.media_dir().join(&gif.file);
        match copy_file(&self.gif_path(gif), &copy) {
            Ok(()) => self.send_file(copy, String::new(), None, reply_to, Vec::new()),
            Err(e) => {
                self.error = Some(tr!("gifs-could-not-send-gif", error = e.to_string()));
                cx.notify();
            }
        }
    }
}

fn copy_file(from: &Path, to: &Path) -> std::io::Result<()> {
    let bytes = fs::read(from)?;
    to.parent().map_or(Ok(()), fs::create_dir_all)?;
    fs::write_atomic(to, &bytes)
}
