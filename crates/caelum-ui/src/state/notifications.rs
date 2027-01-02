// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! System notifications, and what the user does from them.

use caelum_core::{
    AccountId, BackendCommand, Conversation, ConversationCommand, ConversationId, Notification,
    NotifyLevel, PushEndpoint, notification_tag,
};
use gpui::Context;

use super::{ChatEvent, ChatState};

impl ChatState {
    /// Report real input for the selected account, at most every 20 seconds.
    /// Leaving a focused window idle must let mobile notifications resume.
    pub(crate) fn desktop_input(&mut self) {
        if !self.window_active || self.locked() {
            return;
        }
        let Some(account) = self.active_mut().filter(|a| a.pause_mobile == Some(true)) else {
            return;
        };
        let now = caelum_core::now_ms();
        if !(0..20_000).contains(&now.saturating_sub(account.last_desktop_ms)) {
            account.last_desktop_ms = now;
            account.send(caelum_core::AccountCommand::DesktopActivity(now));
        }
    }

    /// Has the account's server push to `endpoint`, or stop with `None`.
    pub fn set_push(&self, account: &AccountId, endpoint: Option<PushEndpoint>) {
        if let Some(account) = self.account(account) {
            account.handle.send(BackendCommand::SetPush(endpoint));
        }
    }

    /// The user activated a notification: open its conversation.
    pub fn notification_opened(
        &mut self,
        account: AccountId,
        conversation: ConversationId,
        thread: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if self.account(&account).is_none() {
            return;
        }
        if self.active_account.as_ref() != Some(&account) {
            self.select_account(account.clone(), cx);
        }
        // That of a call names no thread.
        let thread = thread.filter(|t| caelum_core::called(t).is_none());
        self.opening.when_listed = Some((account, conversation, thread));
        self.opening.message = None;
        self.open_ready_conversation(cx);
    }

    /// The user pressed Mark as read on a notification: mark what it was
    /// about read, leaving the open conversation as it is.
    pub fn notification_mark_read(
        &mut self,
        account: AccountId,
        conversation: ConversationId,
        thread: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let Some(handle) = self.account(&account) else {
            return;
        };
        handle.send(ConversationCommand::MarkNotificationRead {
            conversation: conversation.clone(),
            thread: thread.clone(),
        });
        self.dismiss_notification(&account, &conversation, thread, cx);
    }

    /// The user answered a notification from the notification itself.
    pub fn notification_reply(
        &mut self,
        account: AccountId,
        conversation: ConversationId,
        thread: Option<String>,
        body: String,
        cx: &mut Context<Self>,
    ) {
        let body = body.trim();
        if body.is_empty() {
            return;
        }
        let Some(handle) = self.account(&account) else {
            return;
        };
        handle.send(ConversationCommand::ReplyToNotification {
            conversation: conversation.clone(),
            thread: thread.clone(),
            body: body.to_owned(),
        });
        self.dismiss_notification(&account, &conversation, thread, cx);
    }

    /// Chooses what in the open conversation notifies the user.
    pub fn set_notify(&mut self, level: NotifyLevel) {
        self.send_to_open(|conversation| ConversationCommand::SetNotify {
            conversation,
            level,
        });
    }

    /// Shows a notification, unless its conversation is in front.
    pub(super) fn notify(
        &mut self,
        account: AccountId,
        notification: Notification,
        cx: &mut Context<Self>,
    ) {
        let in_front = self.window_active
            && self.active_account.as_ref() == Some(&account)
            && self.active_conversation.as_ref() == Some(&notification.conversation)
            && self.thread_list.is_none()
            && !self.shows_past()
            && self.thread_root() == notification.thread;
        if !in_front {
            self.show_notification(account, notification, cx);
        }
    }

    pub(super) fn show_notification(
        &mut self,
        account: AccountId,
        notification: Notification,
        cx: &mut Context<Self>,
    ) {
        let notification = match (self.hidden.on(), notification.call) {
            (false, _) => notification,
            // It has to ring still.
            (true, true) => notification.anonymous(),
            (true, false) => {
                self.counted_here |= self.window_active;
                self.hidden.add(&notification_tag(
                    &account,
                    &notification.conversation,
                    notification.thread.as_deref(),
                ));
                let room = self
                    .account(&account)
                    .and_then(|a| a.conversations.get(&notification.conversation))
                    .cloned();
                if let Some(room) = room {
                    self.hidden.follow(&account, Some(&room), &room);
                }
                cx.emit(ChatEvent::NotifyHidden(self.hidden.count()));
                return;
            }
        };
        self.notified.insert((
            account.clone(),
            notification.conversation.clone(),
            notification.thread.clone(),
        ));
        cx.emit(ChatEvent::Notify(account, notification));
    }

    pub(super) fn dismiss_notification(
        &mut self,
        account: &AccountId,
        conversation: &ConversationId,
        thread: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let tag = notification_tag(account, conversation, thread.as_deref());
        if self.hidden.read(&tag) {
            if self.window_active {
                // The user is here, and sees what else is new.
                self.hidden.clear();
            }
            cx.emit(ChatEvent::NotifyHidden(self.hidden.count()));
        }
        if self
            .notified
            .remove(&(account.clone(), conversation.clone(), thread.clone()))
            // A phone may still show an alert posted before this UI session
            // started, as by Android's background service.
            || caelum_core::MOBILE
        {
            cx.emit(ChatEvent::DismissNotification(
                account.clone(),
                conversation.clone(),
                thread,
            ));
        }
    }

    /// Conversations of an account changed, from the first to the second of
    /// each pair: some of what is counted may have been read elsewhere.
    pub(super) fn follow_hidden(
        &mut self,
        account: &AccountId,
        changes: Vec<(Option<Conversation>, Conversation)>,
        cx: &mut Context<Self>,
    ) {
        let mut changed = false;
        for (before, room) in changes {
            changed |= self.hidden.follow(account, before.as_ref(), &room);
        }
        if changed {
            if self.window_active {
                // The user is here, and sees what else is new.
                self.hidden.clear();
            }
            cx.emit(ChatEvent::NotifyHidden(self.hidden.count()));
        }
    }

    pub fn take_notified(&mut self) -> Vec<(AccountId, ConversationId, Option<String>)> {
        self.notified.drain().collect()
    }

    /// Whether notifications say no more than how many messages are new.
    pub(crate) fn hides_notifications(&self) -> bool {
        self.hidden.on()
    }

    /// Chooses that. What shows says too much or too little then, and goes:
    /// the user is here, or in another tab of the browser.
    pub(crate) fn set_hide_notifications(&mut self, on: bool, cx: &mut Context<Self>) {
        self.saw_hidden_notifications(cx);
        self.hidden.set(on);
        if on {
            let calls = self.calls.ringing.iter().filter(|ringing| ringing.notified);
            let calls: Vec<_> = calls
                .map(|ringing| (ringing.account.clone(), ringing.call.notification(None)))
                .collect();
            for (account, conversation, thread) in self.take_notified() {
                let rings = calls.iter().any(|(of, call)| {
                    (of, &call.conversation, &call.thread) == (&account, &conversation, &thread)
                });
                if !rings {
                    cx.emit(ChatEvent::DismissNotification(
                        account,
                        conversation,
                        thread,
                    ));
                }
            }
            cx.emit(ChatEvent::DismissMessages);
            // Those who call ring on, by no name.
            for (account, call) in calls {
                self.show_notification(account, call, cx);
            }
        }
        cx.notify();
    }

    /// The user looks at the app, which shows what is new, or just did.
    pub(super) fn saw_hidden_notifications(&mut self, cx: &mut Context<Self>) {
        if self.forget_hidden_notifications() {
            cx.emit(ChatEvent::NotifyHidden(self.hidden.count()));
        }
    }

    /// Starts counting anew. Returns whether a notification may show that
    /// has to go: the browser's service worker can show one that is not
    /// counted here.
    pub(crate) fn forget_hidden_notifications(&mut self) -> bool {
        self.hidden.clear() || self.hidden.on()
    }
}
