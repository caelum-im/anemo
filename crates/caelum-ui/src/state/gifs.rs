// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! The GIFs the user saved to send again, for all accounts. This device keeps
//! a list of where they are, not their files, which are large. Some saved by
//! earlier versions are files here, named after what is in them.
//! "GIF" means a WebP picture that moves too.

use std::path::{Path, PathBuf};

use caelum_core::links::is_web;
use caelum_core::{
    AccountId, AttachmentKind, MediaCommand, Message, MessageCommand, Storage, fs, saved,
};
use gpui::Context;
use imagesize::ImageType;
use serde::{Deserialize, Serialize};

use super::account::{Account, Avatar};
use super::pictures::linked_in;
use super::{ChatState, Preview};

const LIST: &str = "saved-gifs.json";
const FOLDER: &str = "saved-gifs";

/// A GIF the user saved.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedGif {
    #[serde(flatten)]
    at: Place,
    /// What it was called where it is from, to search it by.
    pub name: String,
    /// The account it was saved with, whose server has seen it already.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    account: Option<AccountId>,
}

/// Where a saved GIF is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Place {
    /// The name of its file in the folder of them.
    File(String),
    /// Its web address, or the [`link`](caelum_core::Attachment::link) of the
    /// attachment it was.
    Link(String),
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
        saved.retain(|gif| match &gif.at {
            Place::File(file) => fs::is_file(root.join(FOLDER).join(file)),
            Place::Link(_) => true,
        });
        Self { saved }
    }
}

/// The name a GIF is kept under, by the hash of its bytes. `None` for a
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

    /// The file of a saved GIF, if that is on this device.
    pub fn gif_path(&self, gif: &SavedGif) -> Option<PathBuf> {
        match &gif.at {
            Place::File(file) => Some(self.storage.root().join(FOLDER).join(file)),
            Place::Link(_) => None,
        }
    }

    /// What a saved GIF is loaded by, with the account it was saved with, or
    /// the open one if that is gone or signed out: another's server need not
    /// know of it.
    fn gif_source<'g>(&self, gif: &'g SavedGif) -> Option<(&Account, &'g String)> {
        let Place::Link(link) = &gif.at else {
            return None;
        };
        let own = gif.account.as_ref().and_then(|id| self.account(id));
        let own = own.filter(|account| account.ended.is_none());
        Some((own.or_else(|| self.active())?, link))
    }

    /// The picture of a saved GIF that is not on this device, once asked for
    /// with [`Self::load_gif`].
    pub fn gif_picture(&self, gif: &SavedGif) -> Option<&Avatar> {
        let (account, link) = self.gif_source(gif)?;
        account.pictures.known.get(link)
    }

    /// Asks for the picture of a saved GIF that is not on this device, unless
    /// it was already.
    pub fn load_gif(&mut self, gif: &SavedGif) {
        let Some((account, link)) = self.gif_source(gif) else {
            return;
        };
        if account.pictures.known.contains_key(link) {
            return;
        }
        account.handle.send(MediaCommand::FetchGif(link.clone()));
        let (id, link) = (account.id.clone(), link.clone());
        if let Some(account) = self.account_mut(&id) {
            account.pictures.known.insert(link, Avatar::Loading);
        }
    }

    /// Lets go of the pictures [`Self::load_gif`] asked for.
    pub fn forget_gif_pictures(&mut self) {
        for account in &mut self.accounts {
            for gif in &self.gifs.saved {
                if let Place::Link(link) = &gif.at {
                    account.pictures.known.remove(link);
                }
            }
        }
    }

    /// Where the GIF of a message of the open conversation can be found
    /// again: the link in the message, or what its attachment goes by. `None`
    /// until it is on the server.
    fn place_of(message: &Message) -> Option<Place> {
        let link = match linked_in(&message.id) {
            (_, Some(url)) => url.to_owned(),
            (_, None) => message.attachment.as_ref()?.link.clone()?,
        };
        Some(Place::Link(link))
    }

    /// Whether the file of a message of the open conversation is a GIF that
    /// can be saved, as far as can be told: a small copy of one may stand still.
    pub fn is_gif(&self, message: &Message) -> bool {
        let Some(attachment) = &message.attachment else {
            return false;
        };
        if attachment.kind != AttachmentKind::Image || attachment.sticker || self.covers(message) {
            return false;
        }
        if Self::place_of(message).is_none() {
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

    /// The saved GIF that the file of a message of the open conversation is.
    /// Asked for with every frame of one that moves, so it does not go
    /// through its bytes.
    pub fn saved_gif(&self, message: &Message) -> Option<&SavedGif> {
        let link = Self::place_of(message);
        let file = match self.preview(&message.id) {
            Some(Preview::Ready {
                image, whole: true, ..
            }) => file_for(image.kind(), image.hash()).map(Place::File),
            _ => None,
        };
        let mut saved = self.gifs.saved.iter();
        saved.find(|gif| Some(&gif.at) == link.as_ref() || Some(&gif.at) == file.as_ref())
    }

    /// Saves where the GIF of a message of the open conversation is, and says
    /// so.
    pub fn save_gif(&mut self, message: &Message, cx: &mut Context<Self>) {
        let (Some(at), Some(attachment)) = (Self::place_of(message), &message.attachment) else {
            return;
        };
        if self.saved_gif(message).is_some() {
            return;
        }
        let gif = SavedGif {
            at,
            name: attachment.name.clone(),
            account: self.active_account.clone(),
        };
        self.gifs.saved.insert(0, gif);
        self.list_gifs();
        self.set_notice("Saved to your GIFs, in the emoji picker.".to_owned(), cx);
    }

    /// Takes a GIF out of the saved ones.
    pub fn remove_gif(&mut self, gif: &SavedGif, cx: &mut Context<Self>) {
        self.gifs.saved.retain(|other| other.at != gif.at);
        self.list_gifs();
        if let Place::Link(link) = &gif.at {
            for account in &mut self.accounts {
                account.pictures.known.remove(link);
            }
        }
        if let Some(path) = self.gif_path(gif)
            && let Err(e) = fs::remove_file(path)
        {
            log::warn!("removing a saved GIF: {e}");
        }
        cx.notify();
    }

    fn list_gifs(&self) {
        self.save_prefs(LIST, &self.gifs.saved);
    }

    /// Sends a saved GIF to the open conversation: a link to a page as a
    /// text, one to a file on the server as that file, without uploading it
    /// again. One on this device goes as any file: from a copy among the
    /// media, so that it can be removed while it is on its way. Gives whether
    /// it goes, and says why if not.
    pub fn send_gif(
        &mut self,
        gif: &SavedGif,
        reply_to: Option<String>,
        cx: &mut Context<Self>,
    ) -> bool {
        // Nobody else would see it either.
        if let Some(Avatar::Failed) = self.gif_picture(gif) {
            self.error = Some("Could not load the GIF, so it was not sent.".to_owned());
            cx.notify();
            return false;
        }
        let file = match &gif.at {
            Place::Link(url) if is_web(url) => {
                self.send_text(url.clone(), reply_to, Vec::new(), None);
                return true;
            }
            Place::Link(link) => {
                let (link, thread) = (link.clone(), self.thread_root());
                self.send_to_open(|conversation| MessageCommand::SendGif {
                    conversation,
                    link,
                    reply_to,
                    thread,
                });
                return true;
            }
            Place::File(file) => file,
        };
        let from = self.storage.root().join(FOLDER).join(file);
        let copy = self.media_dir().join(file);
        match copy_file(&from, &copy) {
            Ok(()) => {
                self.send_file(copy, String::new(), None, reply_to, Vec::new());
                true
            }
            Err(e) => {
                self.error = Some(format!("Could not send the GIF: {e}"));
                cx.notify();
                false
            }
        }
    }
}

fn copy_file(from: &Path, to: &Path) -> std::io::Result<()> {
    let bytes = fs::read(from)?;
    to.parent().map_or(Ok(()), fs::create_dir_all)?;
    fs::write_atomic(to, &bytes)
}
