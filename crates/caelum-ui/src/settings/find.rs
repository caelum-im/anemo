// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Finding a setting by its words: among the parts of all pages, and the
//! settings in them.

use std::rc::Rc;

use caelum_core::matches_query;
use gpui::prelude::*;
use gpui::{Context, SharedString, Window};

use super::{Page, SettingsPanel, device};
use crate::i18n::t;
use crate::pages::{Find, Found};
use crate::state::{Account, ChatState};
use crate::theme::Palette;
use crate::widgets::find_field;

/// A part of the settings, by its page, the title it has there, and what the
/// settings in it are called.
struct Part {
    page: Page,
    /// What the page is called.
    label: &'static str,
    title: &'static str,
    names: Vec<&'static str>,
}

/// What the settings in the parts of the pages are called, beside the titles
/// of the parts. Those that only some accounts have are not here where a
/// search would lead to nothing.
fn names(account: &Account) -> Vec<(Page, &'static str, Vec<&'static str>)> {
    let profile = &account.profile;
    let about = profile.about.is_some();
    let zone = profile.time_zone.is_some();
    let calls = profile.shares_calls.is_some();
    let mut own = vec![
        t("profile-name-others-see"),
        t("profile-availability"),
        t("profile-status-message"),
    ];
    own.extend(about.then(|| t("profile-pronouns")));
    own.extend(about.then(|| t("profile-about")));
    own.extend(zone.then(|| t("profile-show-time-zone")));
    own.extend(calls.then(|| t("privacy-show-am-call")));
    vec![
        (Page::Profile, t("part-profile"), own),
        (
            Page::Notifications,
            t("part-notifies"),
            vec![
                t("notify-notify"),
                t("notify-chats-person"),
                t("list-rooms"),
                t("notify-mentions-of-you"),
                t("notify-mentions-everyone"),
                t("notify-keywords-notify"),
                t("notify-people-setting-own"),
                t("notify-sound"),
            ],
        ),
        (
            Page::Notifications,
            t("part-mobile"),
            vec![t("pause-mobile")],
        ),
        (
            Page::Privacy,
            t("part-key-recipients"),
            vec![t("privacy-send-verified-devices")],
        ),
        (
            Page::Privacy,
            t("notifications"),
            vec![t("hide-notifications")],
        ),
        (
            Page::Privacy,
            t("part-read-receipts"),
            vec![t("read-receipts-send")],
        ),
        (
            Page::Privacy,
            t("part-who-sees"),
            vec![
                t("sharing-show-person"),
                t("sharing-hide-person-server"),
                t("sharing-members-rooms"),
            ],
        ),
        (
            Page::Privacy,
            t("part-invitations"),
            vec![
                t("privacy-let-people-invite"),
                t("privacy-block-invitations-person-server"),
                t("privacy-make-exception-person-server"),
            ],
        ),
        (
            Page::Privacy,
            t("part-pictures"),
            vec![
                t("privacy-hide-everywhere"),
                t("privacy-show-pictures-invitations"),
            ],
        ),
        (
            Page::Privacy,
            t("part-gif-links"),
            vec![t("gif-links-load")],
        ),
        (
            Page::Sessions,
            t("part-signed-out"),
            vec![t("sessions-keep-new-messages-readable")],
        ),
        (
            Page::Account,
            t("part-password"),
            vec![t("change-password")],
        ),
        (
            Page::Appearance,
            t("part-theme"),
            vec![
                t("theme-system"),
                t("theme-light"),
                t("theme-dark"),
                t("theme-contrast"),
            ],
        ),
        (Page::Appearance, t("part-accent"), device::accent_names()),
        (
            Page::Appearance,
            t("part-size"),
            vec![t("size-smaller"), t("size-larger")],
        ),
        (
            Page::Appearance,
            t("part-messages"),
            vec![t("messages-roomy"), t("messages-compact")],
        ),
        (
            Page::Appearance,
            t("part-list"),
            vec![t("list-names"), t("list-pictures")],
        ),
        (
            Page::Appearance,
            t("part-clock"),
            vec![t("clock-24"), t("clock-12")],
        ),
        (
            Page::Appearance,
            t("part-emojis"),
            vec![t("emojis-twemoji"), t("emojis-system")],
        ),
        (
            Page::Appearance,
            t("part-avatar"),
            device::account_colors().map(|(name, _)| name).to_vec(),
        ),
        (
            Page::Data,
            t("part-search"),
            vec![t("device-load-older-messages")],
        ),
        (
            Page::Data,
            t("part-backup"),
            vec![t("backup-export"), t("backup-restore")],
        ),
        (
            Page::Lock,
            t("page-lock"),
            vec![t("lock-toggle"), t("lock-password")],
        ),
        (
            Page::Lock,
            t("part-screenshots"),
            vec![t("screenshots-toggle")],
        ),
    ]
}

/// What `query` finds in `parts`, in their order. Where it says what a part
/// is about, that is one result; otherwise there is one for each setting.
fn found(parts: &[Part], query: &str) -> Vec<Found<Page>> {
    let mut all = Vec::new();
    for part in parts {
        let result = |name: &'static str, place: SharedString| Found {
            page: part.page,
            part: part.title,
            name,
            place,
        };
        if matches_query(&format!("{} {}", part.title, part.label), query) {
            all.push(result(part.title, part.label.into()));
            continue;
        }
        // A word of the setting, and maybe others of where it is.
        let place = format!("{} {}", part.title, part.label);
        let names = part.names.iter().filter(|name| {
            let mut words = query.split_whitespace();
            matches_query(&format!("{name} {place}"), query)
                && words.any(|word| matches_query(name, word))
        });
        let path = format!("{} · {}", part.label, part.title);
        all.extend(names.map(|name| result(name, path.clone().into())));
    }
    all
}

impl SettingsPanel {
    /// What the user looks for among the settings.
    fn looked_for(&self, cx: &gpui::App) -> String {
        self.find.read(cx).value().trim().to_owned()
    }

    /// Ends the search, if there is one that shows.
    pub(super) fn end_find(
        &mut self,
        narrow: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        // On a phone, a page is in the place of what was found.
        let shows = !narrow || self.page.is_none();
        let searching = shows && !self.looked_for(cx).is_empty();
        if searching {
            self.find
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
        searching
    }

    /// The parts there are for this account and on this device.
    fn parts(
        &self,
        account: &Account,
        chat: &ChatState,
        narrow: bool,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> Vec<Part> {
        let mut names = names(account);
        let mut parts = Vec::new();
        for entry in self
            .pages(account, chat)
            .into_iter()
            .flat_map(|g| g.entries)
        {
            let sections = self.sections(entry.page, account, narrow, palette, window, cx);
            if sections.is_empty() {
                // It has a dialog of its own.
                parts.push(Part {
                    page: entry.page,
                    label: "",
                    title: entry.label,
                    names: Vec::new(),
                });
            }
            for (title, _) in sections {
                let known = names
                    .iter_mut()
                    .find(|(page, part, _)| (*page, *part) == (entry.page, title));
                parts.push(Part {
                    page: entry.page,
                    label: entry.label,
                    title,
                    names: known.map_or(Vec::new(), |(.., names)| std::mem::take(names)),
                });
            }
        }
        parts
    }

    /// Goes to the first that was found, on Enter.
    pub(super) fn show_first_found(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let narrow = crate::zoom::viewport_width(window) < crate::app::WIDE_LAYOUT;
        let chat = self.chat.read(cx);
        let Some(account) = self.open.as_ref().and_then(|id| chat.account(id)) else {
            return;
        };
        let parts = self.parts(account, chat, narrow, &Palette::get(cx), window, cx);
        let first = found(&parts, &self.looked_for(cx)).into_iter().next();
        if let Some(Found { page, part, .. }) = first {
            self.show_part(page, part, cx);
        }
    }

    /// Looks for `query`, as typed into the field.
    #[cfg(any(test, feature = "demo"))]
    pub fn demo_find(&mut self, query: &str, window: &mut Window, cx: &mut Context<Self>) {
        let query = query.to_owned();
        self.find
            .update(cx, |input, cx| input.set_value(query, window, cx));
        cx.notify();
    }

    /// The search field over the list of pages, and what it found.
    pub(super) fn render_find(
        &self,
        account: &Account,
        chat: &ChatState,
        narrow: bool,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> Find<Page> {
        let query = self.looked_for(cx);
        let found = (!query.is_empty()).then(|| {
            let parts = self.parts(account, chat, narrow, palette, window, cx);
            found(&parts, &query)
        });
        let field = find_field(
            "settings-find",
            t("settings-find"),
            &self.find,
            palette,
            window,
            cx,
        );
        let this = cx.entity();
        Find {
            field: field.into_any_element(),
            nothing: crate::i18n::tr!("settings-find-nothing", query = query).into(),
            found,
            go: Rc::new(move |page, part, _, cx| {
                this.update(cx, |this, cx| this.show_part(page, part, cx))
            }),
        }
    }

    /// Goes to a part of a page, which comes first there.
    pub(super) fn show_part(&mut self, page: Page, part: &'static str, cx: &mut Context<Self>) {
        if page == Page::About {
            return cx.emit(super::SettingsEvent::About);
        }
        self.show(Some(page), cx);
        self.first = Some(part);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(query: &str) -> Vec<(&'static str, String)> {
        let parts = [
            Part {
                page: Page::Appearance,
                label: "Appearance",
                title: "Theme",
                names: vec!["Light", "Dark", "High contrast"],
            },
            Part {
                page: Page::Lock,
                label: "App lock",
                title: "App lock",
                names: vec!["Lock the app"],
            },
            Part {
                page: Page::About,
                label: "",
                title: "About",
                names: Vec::new(),
            },
        ];
        let found = found(&parts, query).into_iter();
        found.map(|f| (f.name, f.place.to_string())).collect()
    }

    #[test]
    fn a_word_finds_a_part_or_a_setting_in_it() {
        assert_eq!(told("theme"), [("Theme", "Appearance".to_owned())]);
        let dark = [("Dark", "Appearance · Theme".to_owned())];
        assert_eq!(told("dark"), dark);
        assert_eq!(told("DARK theme"), dark, "with where it is");
        assert_eq!(told("contrast"), [("High contrast", dark[0].1.clone())]);
        assert!(told("backup").is_empty());
    }

    #[test]
    fn a_part_is_found_once() {
        assert_eq!(told("lock"), [("App lock", "App lock".to_owned())]);
        assert_eq!(told("about"), [("About", String::new())]);
    }
}
