// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! How the user arranged their conversations: the folders they put them in,
//! and those they closed. It is kept on this device, and the server is told
//! which folder a conversation goes in, as one of the user's groups (a
//! Matrix `u.` tag), for their other devices to put it in the same one.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use caelum_core::{AccountId, Conversation, ConversationCommand, ConversationId, NotifyLevel};
use gpui::Context;
use serde::{Deserialize, Serialize};
use web_time::{Duration, Instant};

use super::ChatState;

/// Keeps the folders and the closed conversations, by account.
pub(super) const FILE: &str = "folders.json";

/// Tells the folders of an account apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FolderId(u64);

impl std::fmt::Display for FolderId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// Conversations the user put together in the list.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Folder {
    pub id: FolderId,
    pub name: String,
    /// Those in it, some of which the account may no longer have.
    pub chats: Vec<ConversationId>,
    /// The list shows its name only.
    #[serde(default)]
    pub collapsed: bool,
    /// What of its conversations notifies the user, once chosen for all of
    /// them.
    #[serde(default)]
    pub notify: Option<NotifyLevel>,
    /// It is here because the server had a group of its name, not because
    /// the user made it on this device.
    #[serde(default)]
    found: bool,
}

/// What there was in a conversation as the user closed it.
#[derive(Clone, Copy, Serialize, Deserialize)]
struct Closed {
    /// When something last happened in it.
    last_ms: i64,
    /// How many unread messages it had, or fewer once some were read
    /// elsewhere.
    unread: u64,
}

impl Closed {
    /// Whether something happened in `conversation` since. A message that
    /// arrives late, or from a server whose clock is behind, is older than
    /// the last one there, but unread all the same.
    fn has_news(&self, conversation: &Conversation) -> bool {
        let last = conversation.last_activity_ms;
        last.is_some_and(|last| last > self.last_ms) || conversation.unread > self.unread
    }
}

/// How the conversations of one account are arranged.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Arranged {
    /// In the order they were made in, which is the list's.
    folders: Vec<Folder>,
    /// The conversations the list leaves out.
    closed: HashMap<ConversationId, Closed>,
    /// The groups each conversation was in when the server last said, to
    /// tell what changed since.
    groups: HashMap<ConversationId, Vec<String>>,
    /// Invitations that the user moved, which the server can only be told of
    /// once they have joined.
    waiting: HashSet<ConversationId>,
    /// The conversations that the user moved here a moment ago.
    #[serde(skip)]
    moves: HashMap<ConversationId, Moves>,
}

/// How the user moved a conversation on this device, which the server tells
/// of step by step, and later.
struct Moves {
    /// The group it came from, those it was in on its way, and the one it is
    /// in now.
    path: Vec<Option<String>>,
    at: Instant,
    /// The last step was a new name for its folder.
    renamed: bool,
}

impl Moves {
    /// How long the server may take to tell of them. After that, something
    /// went wrong.
    const LAST: Duration = Duration::from_secs(30);

    /// Whether the server, which has the conversation in `groups` now and had
    /// it in `seen`, tells of these moves and of nobody else's.
    fn lead_to(&self, seen: &[String], groups: &[String]) -> bool {
        self.at.elapsed() < Self::LAST
            && groups
                .iter()
                .all(|group| seen.contains(group) || self.was_in(group))
    }

    fn was_in(&self, group: &String) -> bool {
        self.path.iter().flatten().any(|name| name == group)
    }

    /// The groups the server may still have it in, which is to be in `to`.
    fn left_for(&self, to: Option<&str>) -> Vec<String> {
        let mut left: Vec<String> = Vec::new();
        for name in self.path.iter().flatten() {
            if Some(name.as_str()) != to && !left.contains(name) {
                left.push(name.clone());
            }
        }
        left
    }

    /// Whether `groups` is what they end in.
    fn end_in(&self, groups: &[String]) -> bool {
        let of_these = groups.iter().filter(|group| self.was_in(group));
        of_these.eq(self.path.last().into_iter().flatten())
    }
}

impl Arranged {
    fn folder_mut(&mut self, id: FolderId) -> Option<&mut Folder> {
        self.folders.iter_mut().find(|f| f.id == id)
    }

    /// Puts a conversation in a folder, or in none.
    fn put(&mut self, chat: &ConversationId, folder: Option<FolderId>) {
        for folder in &mut self.folders {
            folder.chats.retain(|c| c != chat);
        }
        if let Some(folder) = folder.and_then(|id| self.folder_mut(id)) {
            folder.chats.push(chat.clone());
        }
    }

    /// The folder a conversation is in.
    fn holding(&self, chat: &ConversationId) -> Option<&Folder> {
        self.folders.iter().find(|f| f.chats.contains(chat))
    }

    /// Makes an empty folder, `found` on the server or made by the user.
    fn create(&mut self, name: String, found: bool) -> FolderId {
        let last = self.folders.iter().map(|f| f.id.0).max();
        let id = FolderId(last.map_or(0, |last| last + 1));
        self.folders.push(Folder {
            id,
            name,
            chats: Vec::new(),
            collapsed: false,
            notify: None,
            found,
        });
        id
    }

    /// Notes that the user moved a conversation here between these groups.
    /// Returns those that the server may have it in, other than the new one.
    fn moved(&mut self, chat: ConversationId, from: Option<&str>, to: Option<&str>) -> Vec<String> {
        // Only a new name takes the folder that it was in away.
        let renamed = to.is_some()
            && from.is_some_and(|from| self.folders.iter().all(|folder| folder.name != from));
        let moves = self.moves.entry(chat).or_insert_with(|| Moves {
            path: Vec::new(),
            at: Instant::now(),
            renamed,
        });
        for step in [from, to] {
            let step = step.map(str::to_owned);
            if moves.path.last() != Some(&step) {
                moves.path.push(step);
            }
        }
        moves.at = Instant::now();
        moves.renamed = renamed;
        moves.left_for(to)
    }

    /// Puts a conversation back that the server did not let into the group
    /// called `to`, or out of all. It stays where it is if the user has moved
    /// it on since.
    fn refused(&mut self, chat: &ConversationId, to: Option<&str>) {
        let (mut back, mut renamed) = (None, false);
        if let Some(moves) = self.moves.get_mut(chat) {
            // The first is where it came from.
            let mut steps = moves.path.iter().skip(1);
            let Some(step) = steps.position(|step| step.as_deref() == to) else {
                return;
            };
            moves.path.remove(step + 1);
            if step + 1 < moves.path.len() {
                return;
            }
            back.clone_from(&moves.path[step]);
            renamed = moves.renamed;
            if moves.path.iter().all(|step| *step == back) {
                self.moves.remove(chat);
            }
        } else if self.holding(chat).map(|f| f.name.as_str()) == to {
            let groups = self.groups.get(chat);
            back = groups.and_then(|groups| groups.first().cloned());
        } else {
            return;
        }
        let held = self.folders.iter().position(|f| f.chats.contains(chat));
        let folder = back.map(|name| {
            if let Some(known) = self.folders.iter().find(|f| f.name == name) {
                return known.id;
            }
            let id = self.create(name, true);
            // The one it had before, in its place.
            if let Some(held) = held.filter(|_| renamed) {
                let mut old = self.folders.pop().expect("it was just made");
                old.collapsed = self.folders[held].collapsed;
                old.notify = self.folders[held].notify;
                old.found = self.folders[held].found;
                self.folders.insert(held, old);
            }
            id
        });
        let held = self.holding(chat).map(|f| f.id);
        self.put(chat, folder);
        if renamed {
            self.folders
                .retain(|f| Some(f.id) != held || !f.chats.is_empty());
        }
    }

    /// Moves a conversation as another device did, which the `groups` show
    /// that the server has it in now. It stays where it is while that is one
    /// of them, and where only this device put it.
    fn follow(&mut self, chat: ConversationId, groups: Vec<String>) {
        let seen = self.groups.remove(&chat).unwrap_or_default();
        if let Some(moves) = self.moves.remove(&chat)
            && moves.lead_to(&seen, &groups)
        {
            if !moves.end_in(&groups) {
                self.moves.insert(chat.clone(), moves);
            }
            if !groups.is_empty() {
                self.groups.insert(chat, groups);
            }
            return;
        }
        let held = self.holding(&chat);
        let held = held.map(|f| (f.id, f.name.clone(), f.found));
        let to = match &held {
            Some((_, name, _)) if seen.is_empty() || groups.contains(name) => None,
            Some((_, name, _)) => {
                let new = groups.iter().find(|g| !seen.contains(g));
                let left = seen.contains(name).then(|| groups.first()).flatten();
                match new.or(left) {
                    Some(group) => Some(Some(group)),
                    None => seen.contains(name).then_some(None),
                }
            }
            None => groups.iter().find(|g| !seen.contains(g)).map(Some),
        };
        if let Some(to) = to {
            let to = to.map(|name| {
                let known = self.folders.iter().find(|f| &f.name == name);
                let known = known.map(|f| f.id);
                known.unwrap_or_else(|| self.create(name.clone(), true))
            });
            self.put(&chat, to);
            // Renamed or deleted there.
            if let Some((id, _, true)) = held {
                self.folders.retain(|f| f.id != id || !f.chats.is_empty());
            }
        }
        if !groups.is_empty() {
            self.groups.insert(chat, groups);
        }
    }
}

/// The arrangements of all accounts, saved in a file whenever one changes.
pub(super) struct Folders {
    path: PathBuf,
    accounts: HashMap<AccountId, Arranged>,
}

impl Folders {
    /// Those saved at `path`, if any.
    pub fn load(path: PathBuf) -> Self {
        let accounts = caelum_core::saved::load(&path).unwrap_or_default();
        Self { path, accounts }
    }

    /// Hands what an account has to the one that takes its place.
    pub fn move_account(&mut self, from: &AccountId, to: &AccountId) {
        if let Some(arranged) = self.accounts.remove(from) {
            self.accounts.insert(to.clone(), arranged);
            self.save();
        }
    }

    /// Forgets what an account that signed out had.
    pub fn remove_account(&mut self, account: &AccountId) {
        if self.accounts.remove(account).is_some() {
            self.save();
        }
        // A damaged file may name the account's conversations too.
        if let Err(e) = caelum_core::saved::forget_damaged(&self.path) {
            log::error!("removing damaged folders: {e}");
        }
    }

    fn save(&self) {
        if let Err(e) = caelum_core::saved::save(&self.path, &self.accounts) {
            log::warn!("saving folders: {e}");
        }
    }
}

impl ChatState {
    fn arranged(&self) -> Option<&Arranged> {
        self.folders.accounts.get(self.active_account.as_ref()?)
    }

    /// Changes how the active account's conversations are arranged.
    fn arrange<T>(
        &mut self,
        change: impl FnOnce(&mut Arranged) -> T,
        cx: &mut Context<Self>,
    ) -> Option<T> {
        let account = self.active_account.clone()?;
        self.arrange_in(&account, change, cx)
    }

    /// Changes how an account's conversations are arranged, if it is still
    /// there.
    fn arrange_in<T>(
        &mut self,
        account: &AccountId,
        change: impl FnOnce(&mut Arranged) -> T,
        cx: &mut Context<Self>,
    ) -> Option<T> {
        self.account(account)?;
        let done = change(self.folders.accounts.entry(account.clone()).or_default());
        self.folders.save();
        cx.notify();
        Some(done)
    }

    /// The active account's folders, in the list's order.
    pub fn folders(&self) -> &[Folder] {
        self.arranged().map_or(&[], |a| &a.folders)
    }

    pub fn folder(&self, id: FolderId) -> Option<&Folder> {
        self.folders().iter().find(|f| f.id == id)
    }

    /// The folder one of the active account's conversations is in.
    pub fn folder_of(&self, chat: &ConversationId) -> Option<FolderId> {
        self.arranged()?.holding(chat).map(|f| f.id)
    }

    /// What notifies the user of everything in a folder, if they chose it
    /// for all of it and that is so: the server may yet have to take it, or
    /// have refused, and each conversation can be set otherwise.
    pub fn folder_notify(&self, folder: &Folder) -> Option<NotifyLevel> {
        let account = self.active()?;
        let known = folder.chats.iter();
        let mut known = known.filter_map(|id| account.conversations.get(id));
        folder
            .notify
            .filter(|level| known.all(|c| !c.joined() || c.notify == *level))
    }

    /// Makes a folder in an account, with `chat` in it if one is given.
    pub fn create_folder(
        &mut self,
        account: &AccountId,
        name: String,
        chat: Option<&ConversationId>,
        cx: &mut Context<Self>,
    ) {
        let from = chat.and_then(|chat| self.folder_name_of(account, chat));
        self.arrange_in(
            account,
            |arranged| {
                let id = arranged.create(name.clone(), false);
                if let Some(chat) = chat {
                    arranged.put(chat, Some(id));
                }
            },
            cx,
        );
        if let Some(chat) = chat {
            let chats = std::slice::from_ref(chat);
            self.regroup(account, chats, from.as_deref(), Some(&name));
        }
    }

    fn folder_name_of(&self, account: &AccountId, chat: &ConversationId) -> Option<String> {
        let holding = self.folders.accounts.get(account)?.holding(chat)?;
        Some(holding.name.clone())
    }

    /// Tells the server that conversations went from the folder called
    /// `from` to the one called `to`, for the user's other devices.
    fn regroup(
        &mut self,
        account: &AccountId,
        chats: &[ConversationId],
        from: Option<&str>,
        to: Option<&str>,
    ) {
        let arranged = self.folders.accounts.get_mut(account);
        let account = self.accounts.iter().find(|a| &a.id == account);
        let Some((account, arranged)) = account.zip(arranged).filter(|_| from != to) else {
            return;
        };
        let mut waits = false;
        for conversation in chats.iter().filter_map(|id| account.conversations.get(id)) {
            let id = conversation.id.clone();
            if !conversation.joined() {
                waits |= match to {
                    Some(_) => arranged.waiting.insert(id),
                    None => arranged.waiting.remove(&id),
                };
                continue;
            }
            account.send(ConversationCommand::MoveToGroup {
                from: arranged.moved(id.clone(), from, to),
                to: to.map(str::to_owned),
                conversation: id,
            });
        }
        if waits {
            self.folders.save();
        }
    }

    /// Puts a conversation back where it was, as the server did not take it
    /// to where the user moved it.
    pub(super) fn move_refused(
        &mut self,
        account: &AccountId,
        chat: &ConversationId,
        to: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        self.arrange_in(account, |arranged| arranged.refused(chat, to), cx);
    }

    /// Moves conversations of an account as its other devices did, or `only`
    /// one of them.
    pub(super) fn follow_groups(&mut self, id: &AccountId, only: Option<&ConversationId>) {
        let Some(account) = self.accounts.iter().find(|a| &a.id == id) else {
            return;
        };
        let arranged = self.folders.accounts.get(id);
        let seen = |chat: &ConversationId| {
            let seen = arranged.and_then(|a| a.groups.get(chat));
            seen.map_or(&[][..], Vec::as_slice)
        };
        let conversations = match only {
            Some(only) => account
                .conversations
                .get(only)
                .map_or(&[][..], |c| std::slice::from_ref(c)),
            None => account.conversations.items(),
        };
        let changed: Vec<_> = conversations
            .iter()
            .filter(|c| c.joined() && c.tags != seen(&c.id))
            .map(|c| (c.id.clone(), c.tags.clone()))
            .collect();
        let joined: Vec<_> = conversations
            .iter()
            .filter(|c| c.joined() && arranged.is_some_and(|a| a.waiting.contains(&c.id)))
            .collect();
        if changed.is_empty() && joined.is_empty() {
            return;
        }
        let arranged = self.folders.accounts.entry(id.clone()).or_default();
        for (chat, groups) in changed {
            arranged.follow(chat, groups);
        }
        for conversation in joined {
            let chat = &conversation.id;
            arranged.waiting.remove(chat);
            let Some(to) = arranged.holding(chat).map(|f| f.name.clone()) else {
                continue;
            };
            // It has one already if the user was there before.
            let from = conversation.tags.first().map(String::as_str);
            if from != Some(&to) {
                account.send(ConversationCommand::MoveToGroup {
                    conversation: chat.clone(),
                    from: arranged.moved(chat.clone(), from, Some(&to)),
                    to: Some(to),
                });
            }
        }
        self.folders.save();
    }

    fn change_folder(
        &mut self,
        id: FolderId,
        change: impl FnOnce(&mut Folder),
        cx: &mut Context<Self>,
    ) {
        self.arrange(|arranged| arranged.folder_mut(id).map(change), cx);
    }

    pub fn rename_folder(
        &mut self,
        account: &AccountId,
        id: FolderId,
        name: String,
        cx: &mut Context<Self>,
    ) {
        let rename = |folder: &mut Folder| {
            let old = std::mem::replace(&mut folder.name, name.clone());
            (old, folder.chats.clone())
        };
        let renamed = self.arrange_in(account, |a| a.folder_mut(id).map(rename), cx);
        if let Some((old, chats)) = renamed.flatten() {
            self.regroup(account, &chats, Some(&old), Some(&name));
        }
    }

    /// Shows what is in a folder, or its name only.
    pub fn toggle_folder(&mut self, id: FolderId, cx: &mut Context<Self>) {
        self.change_folder(id, |folder| folder.collapsed = !folder.collapsed, cx);
    }

    /// Puts a conversation in a folder, or takes it out of the one it is in.
    /// It notifies as the folder does from then on, if that was chosen.
    pub fn move_to_folder(
        &mut self,
        chat: &ConversationId,
        folder: Option<FolderId>,
        cx: &mut Context<Self>,
    ) {
        let Some(account) = self.active_account.clone() else {
            return;
        };
        if self.folder_of(chat) == folder {
            return;
        }
        let from = self.folder_name_of(&account, chat);
        self.arrange(|arranged| arranged.put(chat, folder), cx);
        let to = self.folder_name_of(&account, chat);
        let chats = std::slice::from_ref(chat);
        self.regroup(&account, chats, from.as_deref(), to.as_deref());
        let level = folder
            .and_then(|id| self.folder(id)?.notify)
            // It asks for nothing that the conversation could be missing.
            .filter(|level| *level != NotifyLevel::Default);
        if let Some(level) = level {
            self.set_notify_of(std::slice::from_ref(chat), level);
        }
    }

    /// Chooses what of all conversations in a folder notifies the user.
    pub fn set_folder_notify(&mut self, id: FolderId, level: NotifyLevel, cx: &mut Context<Self>) {
        self.change_folder(id, |folder| folder.notify = Some(level), cx);
        if let Some(folder) = self.folder(id) {
            self.set_notify_of(&folder.chats, level);
        }
    }

    /// Has `chats` notify as `level` says. Those that seem to already are
    /// told too: an earlier change to them may still be on its way.
    fn set_notify_of(&self, chats: &[ConversationId], level: NotifyLevel) {
        let Some(account) = self.active() else {
            return;
        };
        let known = chats.iter().filter_map(|id| account.conversations.get(id));
        for conversation in known.filter(|c| c.joined()) {
            account.send(ConversationCommand::SetNotify {
                conversation: conversation.id.clone(),
                level,
            });
        }
    }

    /// Removes a folder. What is in it goes back to the rest of the list, or
    /// is closed with `close`.
    pub fn delete_folder(&mut self, id: FolderId, close: bool, cx: &mut Context<Self>) {
        let folder = self.folder(id).map(|f| (f.name.clone(), f.chats.clone()));
        let Some(((name, chats), account)) = folder.zip(self.active_account.clone()) else {
            return;
        };
        if close {
            self.close_chats(&chats, cx);
        }
        self.arrange(|arranged| arranged.folders.retain(|f| f.id != id), cx);
        self.regroup(&account, &chats, Some(&name), None);
    }

    /// Leaves conversations out of the list until something happens in them
    /// or the user opens them. Nothing of them is deleted.
    pub fn close_chats(&mut self, chats: &[ConversationId], cx: &mut Context<Self>) {
        let open = self.active_conversation.as_ref();
        if open.is_some_and(|open| chats.contains(open)) {
            self.close_conversation(cx);
        }
        let Some(account) = self.active() else {
            return;
        };
        let known = chats.iter().filter_map(|id| account.conversations.get(id));
        let closed: Vec<_> = known
            .map(|c| {
                let closed = Closed {
                    last_ms: c.last_activity_ms.unwrap_or_else(caelum_core::now_ms),
                    unread: c.unread,
                };
                (c.id.clone(), closed)
            })
            .collect();
        self.arrange(|arranged| arranged.closed.extend(closed), cx);
    }

    /// Whether the user closed a conversation. One that waits for their
    /// answer shows all the same.
    pub fn is_closed(&self, account: &AccountId, conversation: &Conversation) -> bool {
        let arranged = self.folders.accounts.get(account);
        arranged.is_some_and(|a| a.closed.contains_key(&conversation.id))
            && conversation.invite.is_none()
    }

    /// Whether the active account has closed conversations.
    pub fn any_closed(&self) -> bool {
        self.arranged().is_some_and(|a| !a.closed.is_empty())
    }

    /// Lists a conversation of the active account again, if it was closed.
    pub(super) fn reopen_chat(&mut self, chat: &ConversationId) {
        let account = self.active_account.as_ref();
        let arranged = account.and_then(|id| self.folders.accounts.get_mut(id));
        if arranged.is_some_and(|a| a.closed.remove(chat).is_some()) {
            self.folders.save();
        }
    }

    /// Lists a conversation again that the user just closed.
    pub fn undo_close(&mut self, closed: &super::JustClosed, cx: &mut Context<Self>) {
        let arranged = self.folders.accounts.get_mut(&closed.account);
        if arranged.is_some_and(|a| a.closed.remove(&closed.chat).is_some()) {
            self.folders.save();
        }
        self.dismiss_notice(cx);
    }

    /// Lists the closed conversations again in which something happened
    /// since, unless they are muted.
    pub(super) fn reopen_active_chats(&mut self, id: &AccountId) {
        let Some(account) = self.accounts.iter().find(|a| &a.id == id) else {
            return;
        };
        let Some(arranged) = self.folders.accounts.get_mut(id) else {
            return;
        };
        let mut changed = false;
        arranged.closed.retain(|chat, closed| {
            let Some(c) = account.conversations.get(chat) else {
                return true;
            };
            if c.notify != NotifyLevel::Off && closed.has_news(c) {
                changed = true;
                return false;
            }
            // Read elsewhere: the next message counts from there.
            if c.unread < closed.unread {
                changed = true;
                closed.unread = c.unread;
            }
            true
        });
        if changed {
            self.folders.save();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chat() -> ConversationId {
        ConversationId("!a:example.org".into())
    }

    /// Has the server say which groups the conversation is in, time after
    /// time, and returns the folder it is in after each.
    fn follow(arranged: &mut Arranged, said: &[&[&str]]) -> Vec<Option<String>> {
        let said = said.iter().map(|groups| {
            arranged.follow(chat(), groups.iter().map(|g| (*g).to_owned()).collect());
            arranged.holding(&chat()).map(|f| f.name.clone())
        });
        said.collect()
    }

    fn names(arranged: &Arranged) -> Vec<&str> {
        arranged.folders.iter().map(|f| f.name.as_str()).collect()
    }

    fn inside(name: &str) -> Option<String> {
        Some(name.to_owned())
    }

    #[test]
    fn a_conversation_follows_where_other_devices_put_it() {
        let mut arranged = Arranged::default();
        let went = follow(
            &mut arranged,
            &[&["Work"], &["Home", "Work"], &["Home"], &[]],
        );
        assert_eq!(went, [inside("Work"), inside("Work"), inside("Home"), None]);
        assert!(names(&arranged).is_empty(), "nothing is left in them");

        // A folder made here stays, empty or not.
        arranged.create("Work".into(), false);
        assert_eq!(
            follow(&mut arranged, &[&["Work"], &[]]),
            [inside("Work"), None]
        );
        assert_eq!(names(&arranged), ["Work"]);
    }

    #[test]
    fn a_folder_of_this_device_only_keeps_what_is_in_it() {
        let mut arranged = Arranged::default();
        let own = arranged.create("Mine".into(), false);
        arranged.put(&chat(), Some(own));
        assert_eq!(follow(&mut arranged, &[&["Work"]]), [inside("Mine")]);
        // Nor does one come back that the user took out of it.
        arranged.put(&chat(), None);
        assert_eq!(follow(&mut arranged, &[&["Work"]]), [None]);
        assert_eq!(names(&arranged), ["Mine"]);
    }

    #[test]
    fn what_the_server_repeats_late_ends_where_the_user_put_it() {
        let mut arranged = Arranged::default();
        follow(&mut arranged, &[&["A"]]);
        let a = arranged.holding(&chat()).unwrap().id;
        let [b, c] = ["B", "C"].map(|name| arranged.create(name.into(), false));
        let go = |from: &str, to: Option<(&str, FolderId)>, arranged: &mut Arranged| {
            arranged.put(&chat(), to.map(|to| to.1));
            arranged.moved(chat(), Some(from), to.map(|to| to.0));
        };
        go("A", Some(("B", b)), &mut arranged);
        go("B", Some(("C", c)), &mut arranged);
        // It stays there all the while.
        let late: [&[&str]; 4] = [&["A", "B"], &["B"], &["B", "C"], &["C"]];
        assert_eq!(follow(&mut arranged, &late), ["C"; 4].map(inside));
        // Then another device's moves count again.
        assert_eq!(follow(&mut arranged, &[&["B"]]), [inside("B")]);

        // There and back, and out of all.
        go("B", Some(("A", a)), &mut arranged);
        go("A", Some(("B", b)), &mut arranged);
        let late: [&[&str]; 4] = [&["A", "B"], &["A"], &["A", "B"], &["B"]];
        assert_eq!(follow(&mut arranged, &late), ["B"; 4].map(inside));
        go("B", Some(("A", a)), &mut arranged);
        go("A", None, &mut arranged);
        let late: [&[&str]; 3] = [&["A", "B"], &["A"], &[]];
        assert_eq!(follow(&mut arranged, &late), [None, None, None]);
    }

    #[test]
    fn another_devices_move_counts_while_ones_own_is_on_its_way() {
        let mut arranged = Arranged::default();
        follow(&mut arranged, &[&["A"]]);
        let b = arranged.create("B".into(), false);
        arranged.put(&chat(), Some(b));
        arranged.moved(chat(), Some("A"), Some("B"));
        assert_eq!(
            follow(&mut arranged, &[&["A", "B"], &["D"]]),
            [inside("B"), inside("D")]
        );
        // Nor does one that the server never took keep others out for good.
        arranged.put(&chat(), Some(b));
        arranged.moved(chat(), Some("D"), Some("B"));
        let moves = arranged.moves.get_mut(&chat()).unwrap();
        assert_eq!(moves.left_for(None), ["D", "B"]);
        moves.at = moves.at.checked_sub(Moves::LAST).unwrap();
        assert_eq!(
            follow(&mut arranged, &[&["B", "D"], &["D"]]),
            [inside("B"), inside("D")]
        );
    }

    #[test]
    fn what_the_server_refuses_goes_back() {
        let mut arranged = Arranged::default();
        follow(&mut arranged, &[&["A"]]);
        let [b, c] = ["B", "C"].map(|name| arranged.create(name.into(), false));
        let go = |from: &str, to: Option<(&str, FolderId)>, arranged: &mut Arranged| {
            arranged.put(&chat(), to.map(|to| to.1));
            arranged.moved(chat(), Some(from), to.map(|to| to.0))
        };
        let refuse = |to: Option<&str>, arranged: &mut Arranged| {
            arranged.refused(&chat(), to);
            arranged.holding(&chat()).map(|f| f.name.clone())
        };
        assert_eq!(go("A", Some(("B", b)), &mut arranged), ["A"]);
        assert_eq!(refuse(Some("B"), &mut arranged), inside("A"));
        // The user moved on meanwhile: the server may have it in either.
        go("A", Some(("B", b)), &mut arranged);
        assert_eq!(go("B", Some(("C", c)), &mut arranged), ["A", "B"]);
        assert_eq!(refuse(Some("B"), &mut arranged), inside("C"));
        assert_eq!(refuse(Some("C"), &mut arranged), inside("A"));
        // Only the last step failed.
        go("A", Some(("B", b)), &mut arranged);
        go("B", Some(("C", c)), &mut arranged);
        assert_eq!(refuse(Some("C"), &mut arranged), inside("B"));
        assert_eq!(
            follow(&mut arranged, &[&["A", "B"], &["B"]]),
            ["B"; 2].map(inside)
        );
        // Out of all folders, and after so long that nothing is known of it.
        go("B", None, &mut arranged);
        assert_eq!(refuse(None, &mut arranged), inside("B"));
        arranged.put(&chat(), Some(c));
        assert_eq!(refuse(Some("C"), &mut arranged), inside("B"));
        // Another device moved it since.
        assert_eq!(refuse(Some("C"), &mut arranged), inside("B"));
    }

    #[test]
    fn a_folder_has_its_name_again_that_the_server_refused() {
        let mut arranged = Arranged::default();
        let both = [chat(), ConversationId("!b:example.org".into())];
        let old = arranged.create("Old".into(), false);
        arranged.create("Other".into(), false);
        for chat in &both {
            arranged.put(chat, Some(old));
        }
        let folder = arranged.folder_mut(old).unwrap();
        (folder.name, folder.collapsed) = ("New".into(), true);
        for chat in &both {
            arranged.moved(chat.clone(), Some("Old"), Some("New"));
        }
        arranged.refused(&both[0], Some("New"));
        assert_eq!(names(&arranged), ["Old", "New", "Other"]);
        arranged.refused(&both[1], Some("New"));
        assert_eq!(names(&arranged), ["Old", "Other"]);
        let folder = &arranged.folders[0];
        assert_eq!((&folder.chats[..], folder.collapsed), (&both[..], true));
    }
}
