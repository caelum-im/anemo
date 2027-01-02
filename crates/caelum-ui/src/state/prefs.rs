// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! How the app looks and what it remembers of the user's picks, kept on this
//! device.

use std::collections::HashMap;

use caelum_core::{AccountCommand, AccountId, ConversationId, Storage, saved};
use gpui::{App, Context};

use super::{ChatState, folders};
use crate::i18n::Language;
use crate::theme::{Accent, Look, ThemeChoice};

/// Keeps the emojis picked lately and their skin tone.
pub(super) const EMOJI: &str = "emoji.json";

/// Keeps how the app looks.
pub(super) const DISPLAY: &str = "display.json";

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct EmojiPrefs {
    pub recent: Vec<String>,
    pub tone: Option<u8>,
}

/// A pane whose width the user can change.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PaneWidth {
    /// The conversation list.
    List,
    /// The panel beside a conversation.
    Side,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(super) struct DisplayPrefs {
    pub compact: bool,
    pub account_colors: HashMap<AccountId, u32>,
    /// The notices of an account's server that the user hid, by event ID,
    /// the last hidden first.
    pub hidden_notices: HashMap<AccountId, Vec<String>>,
    /// The pinned messages of each room that the user put away, by event ID.
    pub put_away_pins: HashMap<AccountId, HashMap<ConversationId, Vec<String>>>,
    /// Those on a list whom the user was told of, by address, and did not
    /// want to hear about in the conversation list any more.
    pub seen_listed: HashMap<AccountId, Vec<String>>,
    /// How much larger than normal the interface is drawn, if zoomed.
    pub zoom: Option<f32>,
    /// How wide the conversation list is, and the panel beside a
    /// conversation, where the user dragged their edges.
    pub list_width: Option<f32>,
    pub side_width: Option<f32>,
    pub theme: ThemeChoice,
    pub accent: Accent,
    pub high_contrast: bool,
    /// The list shows the picture and the last message of rooms too, and
    /// when it was.
    pub detailed_list: bool,
    /// Times read as 9:51 PM.
    pub twelve_hours: bool,
    /// Emojis are drawn in the system's own font instead of Twemoji.
    pub system_emojis: bool,
    /// Links to GIFs load by themselves also where that tells someone about
    /// the user.
    pub load_gif_links: bool,
    /// The interface language's code, as `crate::i18n::Language::code`
    /// names it. English until the user picks another.
    #[serde(default = "default_language")]
    pub language: String,
}

fn default_language() -> String {
    Language::En.code().to_owned()
}

impl Default for DisplayPrefs {
    fn default() -> Self {
        Self {
            compact: false,
            account_colors: HashMap::new(),
            hidden_notices: HashMap::new(),
            put_away_pins: HashMap::new(),
            seen_listed: HashMap::new(),
            zoom: None,
            list_width: None,
            side_width: None,
            theme: Default::default(),
            accent: Default::default(),
            high_contrast: false,
            detailed_list: false,
            twelve_hours: false,
            system_emojis: false,
            load_gif_links: false,
            language: default_language(),
        }
    }
}

impl DisplayPrefs {
    fn look(&self) -> Look {
        Look {
            theme: self.theme,
            accent: self.accent,
            high_contrast: self.high_contrast,
        }
    }
}

/// What the app itself keeps on this device, besides its accounts.
pub(super) struct Kept {
    pub drafts: crate::drafts::Drafts,
    pub folders: folders::Folders,
    pub emoji_prefs: EmojiPrefs,
    pub display: DisplayPrefs,
}

impl Kept {
    /// Reads it, and has the app look as it says.
    pub(super) fn load(storage: &Storage, cx: &mut App) -> Self {
        let display: DisplayPrefs = saved::load(&storage.root().join(DISPLAY)).unwrap_or_default();
        if let Some(factor) = display.zoom {
            crate::zoom::set_factor(factor);
        }
        crate::times::set_twelve_hours(display.twelve_hours);
        crate::i18n::set_language(Language::from_code(&display.language));
        if display.system_emojis {
            crate::emoji_fonts::choose(true, cx);
        }
        if display.look() != Default::default() {
            crate::theme::choose(display.look(), cx);
        }
        Self {
            drafts: crate::drafts::Drafts::load(storage.root().join("drafts.json")),
            folders: folders::Folders::load(storage.root().join(folders::FILE)),
            emoji_prefs: saved::load(&storage.root().join(EMOJI)).unwrap_or_default(),
            display,
        }
    }
}

impl ChatState {
    pub(crate) fn compact(&self) -> bool {
        self.display.compact
    }

    pub(crate) fn toggle_compact(&mut self, cx: &mut Context<Self>) {
        self.display.compact = !self.display.compact;
        self.save_display();
        cx.notify();
    }

    pub(crate) fn detailed_list(&self) -> bool {
        self.display.detailed_list
    }

    pub(crate) fn set_detailed_list(&mut self, on: bool, cx: &mut Context<Self>) {
        self.display.detailed_list = on;
        self.save_display();
        cx.notify();
    }

    pub(crate) fn twelve_hours(&self) -> bool {
        self.display.twelve_hours
    }

    pub(crate) fn set_twelve_hours(&mut self, on: bool, cx: &mut Context<Self>) {
        self.display.twelve_hours = on;
        self.save_display();
        crate::times::set_twelve_hours(on);
        cx.notify();
    }

    pub(crate) fn system_emojis(&self) -> bool {
        self.display.system_emojis
    }

    pub(crate) fn set_system_emojis(&mut self, on: bool, cx: &mut Context<Self>) {
        self.display.system_emojis = on;
        self.save_display();
        crate::emoji_fonts::choose(on, cx);
        cx.notify();
    }

    pub(crate) fn loads_gif_links(&self) -> bool {
        self.display.load_gif_links
    }

    /// Has links to GIFs load by themselves, or wait for the user. Those that
    /// waited load now; those that are here stay.
    pub(crate) fn set_load_gif_links(&mut self, on: bool, cx: &mut Context<Self>) {
        self.display.load_gif_links = on;
        self.save_display();
        if on {
            self.load_waiting_gifs();
        }
        cx.notify();
    }

    /// The interface language the user picked.
    pub(crate) fn language(&self) -> Language {
        Language::from_code(&self.display.language)
    }

    pub(crate) fn set_language(&mut self, language: Language, cx: &mut Context<Self>) {
        self.display.language = language.code().to_owned();
        self.save_display();
        crate::i18n::set_language(language);
        cx.notify();
    }

    pub(crate) fn look(&self) -> Look {
        self.display.look()
    }

    pub(crate) fn set_look(&mut self, look: Look, cx: &mut Context<Self>) {
        self.display.theme = look.theme;
        self.display.accent = look.accent;
        self.display.high_contrast = look.high_contrast;
        self.save_display();
        crate::theme::choose(look, cx);
        cx.notify();
    }

    /// How wide the user wants a pane.
    pub(crate) fn pane_width(&self, pane: PaneWidth) -> Option<f32> {
        match pane {
            PaneWidth::List => self.display.list_width,
            PaneWidth::Side => self.display.side_width,
        }
    }

    /// Takes effect at once. [`Self::keep_pane_widths`] keeps it for the next
    /// start, once the pane is as the user wants it.
    pub(crate) fn set_pane_width(
        &mut self,
        pane: PaneWidth,
        width: Option<f32>,
        cx: &mut Context<Self>,
    ) {
        match pane {
            PaneWidth::List => self.display.list_width = width,
            PaneWidth::Side => self.display.side_width = width,
        }
        cx.notify();
    }

    pub(crate) fn keep_pane_widths(&self) {
        self.save_display();
    }

    /// Keeps the zoom factor for the next start.
    pub(crate) fn save_zoom(&mut self, factor: f32) {
        self.display.zoom = (factor != 1.).then_some(factor);
        self.save_display();
    }

    pub(crate) fn account_color(&self, id: &AccountId) -> Option<u32> {
        self.display.account_colors.get(id).copied()
    }

    pub(crate) fn set_account_color(
        &mut self,
        id: AccountId,
        color: Option<u32>,
        cx: &mut Context<Self>,
    ) {
        if let Some(color) = color {
            self.display.account_colors.insert(id, color);
        } else {
            self.display.account_colors.remove(&id);
        }
        self.save_display();
        cx.notify();
    }

    pub(super) fn save_display(&self) {
        self.save_prefs(DISPLAY, &self.display);
    }

    /// The emojis the user picked lately, most recent first: those the
    /// account knows of, then others picked on this device.
    pub fn recent_emoji(&self) -> Vec<String> {
        let shared = self.active().map_or(&[][..], |a| &a.recent_emoji);
        let here = self.emoji_prefs.recent.iter();
        let here = here.filter(|emoji| !shared.contains(emoji));
        shared.iter().chain(here).cloned().collect()
    }

    /// The skin tone the user picked for emojis that have them, if any:
    /// 1 (light) to 5 (dark).
    pub fn skin_tone(&self) -> Option<u8> {
        self.emoji_prefs.tone
    }

    pub fn set_skin_tone(&mut self, tone: Option<u8>, cx: &mut Context<Self>) {
        self.emoji_prefs.tone = tone;
        self.save_emoji_prefs();
        cx.notify();
    }

    /// Puts `emoji` first among the recent ones.
    pub fn used_emoji(&mut self, emoji: &str) {
        const KEPT: usize = 24;
        let recent = &mut self.emoji_prefs.recent;
        recent.retain(|e| e != emoji);
        recent.insert(0, emoji.to_owned());
        recent.truncate(KEPT);
        self.save_emoji_prefs();
        let active = self.active_account.clone();
        if let Some(account) = active.and_then(|id| self.account_mut(&id))
            && account.protocol.capabilities().shares_recent_emoji
        {
            // The account's list says the same once it synced.
            account.recent_emoji.retain(|e| e != emoji);
            account.recent_emoji.insert(0, emoji.to_owned());
            account.send(AccountCommand::UsedEmoji(emoji.to_owned()));
        }
    }

    fn save_emoji_prefs(&self) {
        self.save_prefs(EMOJI, &self.emoji_prefs);
    }

    pub(super) fn save_prefs(&self, name: &str, prefs: &impl serde::Serialize) {
        let path = self.storage.root().join(name);
        if let Err(e) = saved::save(&path, prefs) {
            log::warn!("could not save {}: {e}", path.display());
        }
    }
}
