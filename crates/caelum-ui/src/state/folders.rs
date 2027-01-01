// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! How the user arranged their conversations: the folders they put them in,
//! and those they closed. Neither network has a place for it, so it is kept
//! on this device.

use std::collections::HashMap;
use std::path::PathBuf;

use caelum_core::{AccountId, Conversation, ConversationCommand, ConversationId, NotifyLevel};
use gpui::Context;
use serde::{Deserialize, Serialize};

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
        let mut folders = self.folders().iter();
        folders.find(|f| f.chats.contains(chat)).map(|f| f.id)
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
        self.arrange_in(
            account,
            |arranged| {
                let last = arranged.folders.iter().map(|f| f.id.0).max();
                let id = FolderId(last.map_or(0, |last| last + 1));
                arranged.folders.push(Folder {
                    id,
                    name,
                    chats: Vec::new(),
                    collapsed: false,
                    notify: None,
                });
                if let Some(chat) = chat {
                    arranged.put(chat, Some(id));
                }
            },
            cx,
        );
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
        let rename = |folder: &mut Folder| folder.name = name;
        self.arrange_in(account, |a| a.folder_mut(id).map(rename), cx);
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
        if self.folder_of(chat) == folder {
            return;
        }
        self.arrange(|arranged| arranged.put(chat, folder), cx);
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
        let Some(chats) = self.folder(id).map(|f| f.chats.clone()) else {
            return;
        };
        if close {
            self.close_chats(&chats, cx);
        }
        self.arrange(|arranged| arranged.folders.retain(|f| f.id != id), cx);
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
