// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Notifications that say only how many messages are new, where the user
//! wants nobody to read more over their shoulder.
//!
//! One notification stands for all of them. What it counts is kept in a
//! file, as each push may start the app anew in the background.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{
    AccountId, Conversation, ConversationId, Notification, app, notification_tag,
    parse_notification_tag, saved,
};

pub(crate) const FILE: &str = "hidden-notifications.json";

/// The tag of the notification that stands for all. It names no
/// conversation.
pub const HIDDEN_TAG: &str = "new-messages";

/// The tag of the one that stands for all of an account's, for the browser,
/// where each account's service worker counts its own. One tag for all of them
/// would not do: Chromium shows only one notification under a tag, whichever
/// worker it is from. The service worker's script (sw.js) knows it too.
pub fn hidden_tag_of(account: &AccountId) -> String {
    format!("{HIDDEN_TAG} {}", account.0)
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    /// The browser's service worker (sw.js) reads this too.
    on: bool,
    /// What is new under each notification tag.
    new: BTreeMap<String, New>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct New {
    /// How many messages came.
    came: u64,
    /// How many the account last said are unread there, where it still knows
    /// that in the next run.
    unread: Option<u64>,
}

impl New {
    /// How many of them are new still. Some may have been read elsewhere
    /// while nothing ran here, and what is left is unread. Not everything
    /// that notifies counts as unread, so none at all says nothing.
    fn count(&self) -> u64 {
        match self.unread {
            Some(unread @ 1..) => self.came.min(unread),
            _ => self.came,
        }
    }
}

/// Whether notifications hide what they are about, and how many messages
/// came since the user last looked. Saved whenever it changes.
pub struct HiddenNotifications {
    path: PathBuf,
    kept: Kept,
    /// Accounts know in their next run what was unread in this one.
    keeps_unread: bool,
}

impl HiddenNotifications {
    /// The choice kept in the data directory `root`.
    pub fn load(root: &Path) -> Self {
        let path = root.join(FILE);
        let kept = saved::load(&path).unwrap_or_default();
        Self {
            path,
            kept,
            keeps_unread: app().protocol.capabilities().keeps_unread,
        }
    }

    pub fn on(&self) -> bool {
        self.kept.on
    }

    pub fn set(&mut self, on: bool) {
        self.kept = Kept {
            on,
            new: BTreeMap::new(),
        };
        self.save();
    }

    /// Counts a message whose own notification would be under `tag`.
    pub fn add(&mut self, tag: &str) {
        if let Some(account) = account_of(tag) {
            // The account has caught up, and tells of those one by one.
            self.kept.new.remove(&unknown(&account));
        }
        self.kept.new.entry(tag.to_owned()).or_default().came += 1;
        self.save();
    }

    /// Counts a message of which nothing is known, as the account could not
    /// fetch it.
    pub fn add_unknown(&mut self, account: &AccountId) {
        let new = self.kept.new.entry(unknown(account)).or_default();
        new.came += 1;
        self.save();
    }

    /// The account has caught up: what it could not fetch before is counted
    /// by now, or was nothing to notify.
    pub fn caught_up(&mut self, account: &AccountId) {
        self.read(&unknown(account));
    }

    /// Those under `tag` were read. Returns whether there were any.
    pub fn read(&mut self, tag: &str) -> bool {
        let any = self.kept.new.remove(tag).is_some();
        if any {
            self.save();
        }
        any
    }

    /// The account told what `room` is like now, and in this run `before`.
    /// Fewer unread messages than there were means that some were read
    /// elsewhere. Returns whether another number is new now.
    pub fn follow(
        &mut self,
        account: &AccountId,
        before: Option<&Conversation>,
        room: &Conversation,
    ) -> bool {
        let count = self.count();
        let mut changed = false;
        let keeps = self.keeps_unread;
        self.kept.new.retain(|tag, new| {
            let thread = match parse_notification_tag(tag) {
                Some((of, id, thread)) if of == *account && id == room.id => thread,
                _ => return true,
            };
            let unread = room.unread_in(thread.as_deref());
            let last = before.map(|before| before.unread_in(thread.as_deref()));
            if last.or(new.unread).is_some_and(|last| unread < last) {
                changed |= new.came > unread;
                new.came = new.came.min(unread);
            }
            if keeps && new.unread != Some(unread) {
                new.unread = Some(unread);
                changed = true;
            }
            new.came > 0
        });
        if changed {
            self.save();
        }
        self.count() != count
    }

    /// The account is gone. Returns whether it had any new messages.
    pub fn forget_account(&mut self, account: &AccountId) -> bool {
        let before = self.kept.new.len();
        self.kept
            .new
            .retain(|tag, _| account_of(tag).as_ref() != Some(account));
        let any = self.kept.new.len() != before;
        if any {
            self.save();
        }
        any
    }

    /// The user looked. Returns whether there was anything new.
    pub fn clear(&mut self) -> bool {
        let any = self.any();
        if any {
            self.kept.new.clear();
            self.save();
        }
        any
    }

    /// Whether anything is new.
    pub fn any(&self) -> bool {
        !self.kept.new.is_empty()
    }

    /// What is new now.
    pub fn count(&self) -> NewMessages {
        let mut count = BTreeMap::new();
        for (tag, new) in &self.kept.new {
            if let Some(account) = account_of(tag) {
                *count.entry(account).or_default() += new.count();
            }
        }
        NewMessages(count)
    }

    fn save(&self) {
        if let Err(e) = saved::save(&self.path, &self.kept) {
            log::warn!("could not save {}: {e}", self.path.display());
        }
    }
}

/// How many messages are new in each account that has any.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewMessages(BTreeMap<AccountId, u64>);

impl NewMessages {
    pub fn of(&self, account: &AccountId) -> u64 {
        self.0.get(account).copied().unwrap_or_default()
    }

    pub fn accounts(&self) -> impl Iterator<Item = (&AccountId, u64)> {
        self.0.iter().map(|(account, count)| (account, *count))
    }

    /// The notification to show for all of them under [`HIDDEN_TAG`], or
    /// `None` if nothing is new.
    pub fn notification(&self) -> Option<Notification> {
        count_notification(self.0.values().sum())
    }
}

/// The notification that says no more than that `count` messages are new, or
/// `None` if none are.
pub fn count_notification(count: u64) -> Option<Notification> {
    Some(match count {
        0 => return None,
        1 => silent("You have 1 new message"),
        _ => silent(&format!("You have {count} new messages")),
    })
}

/// What to show for a moment where the browser wants to see a notification,
/// though nothing is new.
pub fn nothing_new() -> Notification {
    silent("No new messages")
}

fn silent(text: &str) -> Notification {
    let nowhere = ConversationId(String::new());
    let mut told = Notification::new(nowhere, app().name, None, text, false).open_only();
    told.sound = false;
    told
}

/// The tag that counts an account's messages of which nothing is known.
fn unknown(account: &AccountId) -> String {
    notification_tag(account, &ConversationId(String::new()), None)
}

fn account_of(tag: &str) -> Option<AccountId> {
    parse_notification_tag(tag).map(|(account, ..)| account)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ConversationKind;

    fn account(id: &str) -> AccountId {
        AccountId(id.into())
    }

    fn text(hidden: &HiddenNotifications) -> Option<String> {
        hidden.count().notification().map(|n| n.body())
    }

    /// The room "room" with so many unread messages of its own, and in a
    /// thread.
    fn room(own: u64, thread: u64) -> Conversation {
        let mut room = Conversation::new("room", "Room", ConversationKind::Group);
        room.unread = own + thread;
        if thread > 0 {
            room.thread_unread.insert("$thread".into(), thread);
        }
        room
    }

    #[test]
    fn it_counts_what_is_new_across_restarts() {
        let dir = tempfile::tempdir().unwrap();
        let load = || HiddenNotifications::load(dir.path());
        assert!(!load().on());
        load().set(true);

        load().add("a\nromeo");
        let told = load().count().notification().unwrap();
        assert_eq!(told.body(), "You have 1 new message");
        assert_eq!(told.title, app().name);
        assert!(!told.sound && !told.actionable);

        load().add("a\nromeo");
        load().add("a\nroom\n$thread");
        load().add("ab\njuliet");
        let mut hidden = load();
        assert!(hidden.on());
        assert_eq!(text(&hidden).unwrap(), "You have 4 new messages");
        let (a, ab) = (account("a"), account("ab"));
        let count = hidden.count();
        assert_eq!(
            count.accounts().collect::<Vec<_>>(),
            [(&a, 3), (&ab, 1)],
            "each account has its own"
        );
        assert_eq!((count.of(&a), count.of(&account("b"))), (3, 0));
        assert_eq!(hidden_tag_of(&a), "new-messages a");
        assert!(parse_notification_tag(&hidden_tag_of(&a)).is_none());

        assert!(hidden.read("a\nromeo"));
        assert!(!hidden.read("a\nromeo"));
        assert_eq!(text(&load()).unwrap(), "You have 2 new messages");
        assert!(hidden.forget_account(&a));
        assert_eq!(text(&load()).unwrap(), "You have 1 new message");
        assert!(hidden.clear() && !hidden.clear());
        assert_eq!(text(&load()), None);
        assert!(load().on());
    }

    #[test]
    fn what_could_not_be_fetched_counts_until_the_account_catches_up() {
        let dir = tempfile::tempdir().unwrap();
        let mut hidden = HiddenNotifications::load(dir.path());
        let (a, b) = (account("a"), account("b"));
        hidden.add_unknown(&a);
        hidden.add_unknown(&a);
        hidden.add_unknown(&b);
        assert_eq!((hidden.count().of(&a), hidden.count().of(&b)), (2, 1));
        // It tells of both now, and of another.
        for _ in 0..3 {
            hidden.add("a\nromeo");
        }
        assert_eq!((hidden.count().of(&a), hidden.count().of(&b)), (3, 1));
        hidden.caught_up(&a);
        hidden.caught_up(&b);
        assert_eq!((hidden.count().of(&a), hidden.count().of(&b)), (3, 0));
    }

    #[test]
    fn messages_read_elsewhere_while_nothing_ran_do_not_count() {
        let dir = tempfile::tempdir().unwrap();
        let load = || {
            let mut hidden = HiddenNotifications::load(dir.path());
            hidden.keeps_unread = true;
            hidden
        };
        let a = account("a");
        let mut hidden = load();
        for unread in 1..=3 {
            hidden.follow(&a, None, &room(unread, 0));
            hidden.add("a\nroom");
            hidden.follow(&a, None, &room(unread, 0));
        }
        assert_eq!(hidden.count().of(&a), 3);

        // The next run hears of the fourth at once, alone unread.
        let mut hidden = load();
        assert!(hidden.follow(&a, None, &room(1, 0)));
        hidden.add("a\nroom");
        hidden.follow(&a, Some(&room(1, 0)), &room(1, 0));
        assert_eq!(hidden.count().of(&a), 1);

        // The fifth notifies before the unread count is there.
        let mut hidden = load();
        hidden.add("a\nroom");
        assert!(hidden.follow(&a, Some(&room(1, 0)), &room(2, 0)));
        assert_eq!(hidden.count().of(&a), 2);

        // All read, while something came elsewhere.
        assert!(load().follow(&a, None, &room(0, 0)));
        assert_eq!(text(&load()), None);

        // An invitation is new though nothing is unread.
        let mut hidden = load();
        hidden.add("a\nroom");
        assert!(!hidden.follow(&a, None, &room(0, 0)));
        assert_eq!(hidden.count().of(&a), 1);
    }

    #[test]
    fn a_thread_and_its_room_are_read_apart() {
        let dir = tempfile::tempdir().unwrap();
        let mut hidden = HiddenNotifications::load(dir.path());
        let a = account("a");
        for tag in ["a\nroom", "a\nroom", "a\nroom\n$thread", "a\nother"] {
            hidden.add(tag);
        }
        hidden.add("b\nroom");
        assert!(!hidden.follow(&a, None, &room(2, 1)));
        assert!(hidden.follow(&a, Some(&room(2, 1)), &room(1, 1)));
        assert_eq!(hidden.count().of(&a), 3);
        assert!(hidden.follow(&a, Some(&room(1, 1)), &room(1, 0)));
        assert_eq!(hidden.count().of(&a), 2);
        assert_eq!(hidden.count().of(&account("b")), 1);
    }

    #[test]
    fn unread_counts_that_start_anew_say_nothing_of_earlier_messages() {
        let dir = tempfile::tempdir().unwrap();
        let load = || {
            let mut hidden = HiddenNotifications::load(dir.path());
            hidden.keeps_unread = false;
            hidden
        };
        let a = account("a");
        for _ in 0..3 {
            // Each run counts from none.
            let mut hidden = load();
            hidden.follow(&a, None, &room(0, 0));
            hidden.follow(&a, Some(&room(0, 0)), &room(1, 0));
            hidden.add("a\nroom");
            hidden.follow(&a, Some(&room(1, 0)), &room(1, 0));
        }
        assert_eq!(load().count().of(&a), 3);
        // Within one, fewer are fewer.
        assert!(load().follow(&a, Some(&room(3, 0)), &room(1, 0)));
        assert_eq!(load().count().of(&a), 1);
    }
}
