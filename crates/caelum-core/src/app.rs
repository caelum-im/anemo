// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! What the app is called and looks like, which the rest of the code asks
//! [`app`] for, and the [`Backend`] it came with, which runs its accounts.
//! That way only the programs themselves link the Matrix SDK.

use std::sync::OnceLock;

use crate::backend::BackendContext;
use crate::model::{AccountId, ConversationId, Protocol};
use crate::storage::Storage;

/// What identifies the app. What it keeps goes by the names in here:
/// changing one loses the data of whoever has the app.
pub struct AppInfo {
    pub name: &'static str,
    /// The name of its program, its data directory and its browser storage.
    pub slug: &'static str,
    /// Its identity towards the desktop: the desktop entry, macOS bundle
    /// identifier, Windows AppUserModelID, notification source, and the
    /// service its secrets are under in the credential store.
    pub id: &'static str,
    /// The id it had before, which older installs have their secrets under.
    pub former_id: Option<&'static str>,
    /// What its accounts speak.
    pub protocol: Protocol,
    /// The scheme of the links to people and rooms that it opens, if it
    /// opens any.
    pub scheme: Option<&'static str>,
    /// The accent on the light theme and on the dark one.
    pub accent: (u32, u32),
    /// The icon, as SVG.
    pub logo: &'static [u8],
    /// The same as PNG, 32, 64 and 128 pixels wide.
    pub icons: [&'static [u8]; 3],
}

macro_rules! artwork {
    ($file:literal) => {
        include_bytes!(concat!("../../../apps/anemo/icons/", $file))
    };
}

pub static ANEMO: AppInfo = AppInfo {
    name: "Anemo",
    slug: "anemo",
    id: "im.caelum.Anemo",
    former_id: Some("im.anemo.Anemo"),
    protocol: Protocol::Matrix,
    scheme: Some("matrix"),
    accent: (0x007A77, 0x1CC4BF),
    logo: artwork!("icon.svg"),
    icons: [
        artwork!("icon-32.png"),
        artwork!("icon-64.png"),
        artwork!("icon-128.png"),
    ],
};

/// A running account.
pub type BackendFuture = crate::rt::BoxedFuture<()>;

/// What runs the app's accounts.
pub struct Backend {
    /// Runs one account until it is told to stop.
    pub run: fn(BackendContext) -> BackendFuture,
    /// Until when the account shares the user's live location, in
    /// milliseconds since 1970, if it does.
    pub live_share_until: fn(&Storage, &AccountId) -> Option<i64>,
    /// What a link leads to, if that is something in a chat.
    pub chat_link: fn(&str) -> Option<ChatLink>,
    /// The link that leads there, for others to open in the app they use, if
    /// the protocol has such links.
    pub link_to: fn(&ChatLink) -> Option<String>,
    /// Which files in an account's directory hold only what the user chose
    /// in the settings, and nothing of its session or its keys: what a
    /// [`backup`](crate::backup) takes along.
    pub settings_files: &'static [&'static str],
}

/// What a link between users of a protocol leads to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChatLink {
    /// A person, by their address.
    Person(String),
    Room {
        /// Its id or alias.
        room: String,
        /// Servers to reach it through.
        via: Vec<String>,
        /// The message in it that the link is to.
        message: Option<String>,
    },
}

impl ChatLink {
    /// To a room: by its alias, which may move to another room, if it has
    /// one.
    pub fn to_room(id: &ConversationId, alias: Option<&str>, via: &[String]) -> Self {
        match alias {
            Some(alias) => Self::Room {
                room: alias.to_owned(),
                via: Vec::new(),
                message: None,
            },
            None => Self::Room {
                room: id.0.clone(),
                via: via.to_vec(),
                message: None,
            },
        }
    }

    /// To a message, by its server's id, in the room it was sent to.
    pub fn to_message(room: &ConversationId, message: &str, via: &[String]) -> Self {
        Self::Room {
            room: room.0.clone(),
            via: via.to_vec(),
            message: Some(message.to_owned()),
        }
    }
}

impl Backend {
    /// Runs nothing, for tests and demos: an account stops at once, and links
    /// are made up.
    pub const NONE: Self = Self {
        run: |ctx| Box::pin(async move { drop(ctx) }),
        live_share_until: |_, _| None,
        chat_link: |_| None,
        link_to: |to| {
            Some(match to {
                ChatLink::Person(id) => format!("https://example.org/{id}"),
                ChatLink::Room { room, message, .. } => {
                    let message = message.iter().map(|id| format!("/{id}"));
                    format!("https://example.org/{room}{}", message.collect::<String>())
                }
            })
        },
        settings_files: &[],
    };
}

static STARTED: OnceLock<(&'static AppInfo, Backend)> = OnceLock::new();

/// Says which app this is, before anything else runs. Only the first call
/// counts.
pub fn start_app(app: &'static AppInfo, backend: Backend) {
    let _ = STARTED.set((app, backend));
}

/// The app this is. Tests, which start none, are Anemo.
pub fn app() -> &'static AppInfo {
    STARTED.get().map_or(&ANEMO, |(app, _)| app)
}

static LICENSES: OnceLock<&'static str> = OnceLock::new();

/// Gives the licenses of what the app is built from, `apps/<app>/licenses.json`,
/// to those programs that can show them. Only the first call counts.
pub fn set_licenses(json: &'static str) {
    let _ = LICENSES.set(json);
}

/// See [`set_licenses`].
pub fn licenses() -> Option<&'static str> {
    LICENSES.get().copied()
}

fn backend() -> &'static Backend {
    STARTED.get().map_or(&Backend::NONE, |(_, backend)| backend)
}

/// Runs an account until it is told to stop.
pub fn run_account(ctx: BackendContext) -> BackendFuture {
    (backend().run)(ctx)
}

/// See [`Backend::live_share_until`].
pub fn live_share_until(storage: &Storage, account: &AccountId) -> Option<i64> {
    (backend().live_share_until)(storage, account)
}

/// See [`Backend::chat_link`].
pub fn chat_link(url: &str) -> Option<ChatLink> {
    (backend().chat_link)(url)
}

/// See [`Backend::link_to`].
pub fn link_to(to: &ChatLink) -> Option<String> {
    (backend().link_to)(to)
}

/// See [`Backend::settings_files`].
pub(crate) fn settings_files() -> &'static [&'static str] {
    backend().settings_files
}
