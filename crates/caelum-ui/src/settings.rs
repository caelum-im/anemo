// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! The settings: an account's, in pages by what they are about, and those of
//! the app on this device.

mod account;
mod backup;
mod device;
mod find;
mod keys;
mod listed;
mod lock;
mod notifications;
mod privacy;
mod profile;
mod sessions;
mod sharing;

use std::rc::Rc;
use std::time::Duration;

use crate::app::choice_chip;
use crate::hints::hint;
use crate::i18n::t;
use crate::layout::chip_row;
use crate::zoom::px;
use caelum_core::{
    AccountCommand, AccountId, BackendCommand, DeviceTrust, InviteFilter, LinkedAddress,
    ListedPerson, Presence, ResetAuth, Standing,
};
use gpui::{
    AnyElement, AppContext as _, Context, Entity, EventEmitter, IntoElement, ParentElement as _,
    Render, Styled as _, Window, div,
};
use gpui_base::input::{InputEvent, InputState, TextareaState};

use crate::PlatformHooks;
use crate::icons::{Icon, icon};
use crate::pages::{Entry, Group, Inner, Pages, section};
use crate::state::{Account, ChatState};
use crate::theme::{Palette, Type as _};
use crate::widgets::{ButtonKind, KeepInView, button, radio_list, switch_row, text_field};

pub(crate) use backup::pick_backup;
use keys::KeyTransfer;
pub(crate) use notifications::person_levels;
pub use profile::{presence_chip, presence_choices};
pub(crate) use sessions::last_seen;

/// What the settings are about, each on a page of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Profile,
    Notifications,
    Privacy,
    Sessions,
    Account,
    /// How the app looks on this device, whichever the account.
    Appearance,
    /// Its language, which that page leads to.
    Language,
    /// What it keeps on this device.
    Data,
    /// Locking it.
    Lock,
    /// What it is, which has a dialog of its own.
    About,
}

/// What the settings lead to outside them.
pub enum SettingsEvent {
    /// The dialog about an account's encryption.
    Security(AccountId),
    /// What the app is.
    About,
    /// Someone, by their address.
    Person(String),
    /// Making a policy list called this.
    NewList(String),
}

pub struct SettingsPanel {
    chat: Entity<ChatState>,
    hooks: PlatformHooks,
    /// The account whose settings show.
    open: Option<AccountId>,
    /// The page the user went to.
    page: Option<Page>,
    /// Keeps the field being typed in above the on-screen keyboard.
    keep: KeepInView,
    name: Entity<InputState>,
    status: Entity<InputState>,
    pronouns: Entity<InputState>,
    biography: Entity<TextareaState>,
    /// What those two were last filled with.
    about: Option<caelum_core::About>,
    /// The new name of the session being renamed.
    device_name: Entity<InputState>,
    password: Entity<InputState>,
    /// The session being renamed.
    renaming: Option<String>,
    /// The session the user asked to sign out, to confirm.
    signing_out: Option<String>,
    /// The availability the user picked, before saving it.
    presence: Option<Presence>,
    /// The account page last opened to sign a session out, so it opens once.
    approval_opened: Option<String>,
    current_password: Entity<InputState>,
    new_password: Entity<InputState>,
    repeat_password: Entity<InputState>,
    /// The password that confirms closing the account.
    delete_password: Entity<InputState>,
    /// The user asked to close the account: confirm with the password.
    deleting: bool,
    /// Asked whether to sign out everywhere.
    ending_all: bool,
    /// What is wrong with the new password as typed.
    password_problem: Option<&'static str>,
    /// The passphrase that locks the accounts in the browser: the one
    /// there is, a new one, and that again.
    lock: [Entity<InputState>; 3],
    /// What came of changing it, and whether that went wrong.
    lock_result: Option<(String, bool)>,
    /// Locking the app.
    app_lock: lock::LockForm,
    /// The file of message keys being saved or read, whose passphrase it
    /// asks for, and what is wrong with that.
    keys: Option<KeyTransfer>,
    key_passphrase: Entity<InputState>,
    key_repeat: Entity<InputState>,
    key_problem: Option<&'static str>,
    /// Asked to keep messages readable that come while the user is signed
    /// out, which takes the recovery key.
    keeping_messages: bool,
    recovery_key: Entity<InputState>,
    /// A word to be notified of.
    keyword: Entity<InputState>,
    /// Someone whose messages are to notify otherwise than the rest.
    person: Entity<InputState>,
    /// A person or a server to take no invitations from.
    refused: Entity<InputState>,
    /// One whose invitations always show.
    allowed: Entity<InputState>,
    /// Someone to show the user's availability to, and someone, or a server,
    /// to hide it from.
    shown_to: Entity<InputState>,
    hidden_from: Entity<InputState>,
    /// The address of a list to follow.
    policy_list: Entity<InputState>,
    /// The name of a list to make.
    new_list: Entity<InputState>,
    /// Those on a list whom the user asked to ban, to confirm.
    banning: Vec<ListedPerson>,
    /// The part of the page that the user came for, by its title: it comes
    /// first.
    first: Option<&'static str>,
    /// What the user looks for among the settings.
    find: Entity<InputState>,
    /// An email address or phone number to link to the account, the code
    /// sent to it, and the password that confirms it.
    address: Entity<InputState>,
    address_code: Entity<InputState>,
    address_password: Entity<InputState>,
    /// The linked address the user asked to remove, to confirm.
    removing_address: Option<LinkedAddress>,
    /// The passphrase a backup is sealed or opened with, as typed.
    backup_passphrase: Entity<InputState>,
    /// What came of exporting or importing a backup.
    backup_result: Option<(String, bool)>,
    _subscriptions: Vec<gpui::Subscription>,
}

impl EventEmitter<SettingsEvent> for SettingsPanel {}

/// A row with a name and what is chosen about it at its end, or under it
/// where that is not wide enough.
fn row_of_choices(
    name: impl Into<gpui::SharedString>,
    choices: gpui::Div,
    palette: &Palette,
) -> gpui::Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .child(
            div()
                .flex_1()
                .min_w(px(130.))
                .truncate()
                .t_body()
                .text_color(palette.foreground)
                .child(name.into()),
        )
        .child(choices.flex_none())
}

impl SettingsPanel {
    pub fn new(
        chat: Entity<ChatState>,
        hooks: PlatformHooks,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx));
        hint(&name, || t("settings-name"), window, cx);
        let status = cx.new(|cx| InputState::new(window, cx));
        hint(&status, || t("settings-meeting-holiday"), window, cx);
        let device_name = cx.new(|cx| InputState::new(window, cx));
        let password = cx.new(|cx| InputState::new(window, cx).masked(true));
        let current_password = cx.new(|cx| InputState::new(window, cx).masked(true));
        let new_password = cx.new(|cx| InputState::new(window, cx).masked(true));
        let repeat_password = cx.new(|cx| InputState::new(window, cx).masked(true));
        let delete_password = cx.new(|cx| InputState::new(window, cx).masked(true));
        let key_passphrase = cx.new(|cx| InputState::new(window, cx).masked(true));
        let backup_passphrase = cx.new(|cx| InputState::new(window, cx).masked(true));
        let key_repeat = cx.new(|cx| InputState::new(window, cx).masked(true));
        let recovery_key = cx.new(|cx| InputState::new(window, cx));
        hint(&recovery_key, || t("recovery-key-example"), window, cx);
        let keyword = cx.new(|cx| InputState::new(window, cx));
        hint(&keyword, || t("settings-word-name"), window, cx);
        let person = cx.new(|cx| InputState::new(window, cx).placeholder("@friend:example.org"));
        let refused = cx.new(|cx| InputState::new(window, cx).placeholder("@someone:example.org"));
        let allowed = cx.new(|cx| InputState::new(window, cx).placeholder("@friend:example.org"));
        let shown_to = cx.new(|cx| InputState::new(window, cx).placeholder("@friend:example.org"));
        let hidden_from =
            cx.new(|cx| InputState::new(window, cx).placeholder("@someone:example.org"));
        let policy_list = cx.new(|cx| InputState::new(window, cx).placeholder("#list:example.org"));
        let pronouns = cx.new(|cx| InputState::new(window, cx).placeholder("they/them"));
        let biography = cx.new(|cx| TextareaState::new(window, cx).auto_grow(2, 8));
        hint(
            &biography,
            || t("settings-anything-like-others-know"),
            window,
            cx,
        );
        hooks.bind_input(&biography, crate::ime::Field::Prose, window, cx);
        let new_list = cx.new(|cx| InputState::new(window, cx));
        hint(&new_list, || t("settings-spammers"), window, cx);
        let address = cx.new(|cx| InputState::new(window, cx));
        hint(&address, || t("settings-example-org"), window, cx);
        let address_code = cx.new(|cx| InputState::new(window, cx));
        let address_password = cx.new(|cx| InputState::new(window, cx).masked(true));
        for input in [
            &address,
            &address_code,
            &person,
            &refused,
            &allowed,
            &shown_to,
            &hidden_from,
            &policy_list,
        ] {
            hooks.bind_input(input, crate::ime::Field::Address, window, cx);
        }
        for input in [&name, &status, &device_name, &keyword, &new_list, &pronouns] {
            hooks.bind_input(input, crate::ime::Field::Prose, window, cx);
        }
        for input in [
            &password,
            &current_password,
            &new_password,
            &repeat_password,
            &delete_password,
            &key_passphrase,
            &key_repeat,
            &recovery_key,
            &address_password,
        ] {
            hooks.bind_input(input, crate::ime::Field::Secret, window, cx);
        }
        let lock = std::array::from_fn(|_| {
            let input = cx.new(|cx| InputState::new(window, cx).masked(true));
            hooks.bind_input(&input, crate::ime::Field::Secret, window, cx);
            input
        });
        let app_lock = lock::LockForm::new(&hooks, window, cx);
        let find = cx.new(|cx| InputState::new(window, cx));
        hint(&find, || t("settings-find"), window, cx);
        hooks.bind_input(&find, crate::ime::Field::Prose, window, cx);
        let transfer = |this: &mut Self, event: &InputEvent, cx: &mut Context<Self>| {
            if let InputEvent::PressEnter { .. } = event {
                this.transfer_keys(cx);
            }
        };
        let mut subscriptions = vec![
            cx.observe(&find, |_, _, cx| cx.notify()),
            cx.subscribe_in(&find, window, |this, _, event: &InputEvent, window, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.show_first_found(window, cx);
                }
            }),
            cx.subscribe(&key_passphrase, move |this, _, event, cx| {
                if matches!(this.keys, Some(KeyTransfer::Import(_))) {
                    transfer(this, event, cx);
                }
            }),
            cx.subscribe(&key_repeat, move |this, _, event, cx| {
                transfer(this, event, cx)
            }),
            cx.subscribe(&recovery_key, |this, _, event: &InputEvent, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.keep_messages(cx);
                }
            }),
            cx.subscribe_in(
                &lock[2],
                window,
                |this, _, event: &InputEvent, window, cx| {
                    if let InputEvent::PressEnter { .. } = event {
                        this.set_passphrase(true, window, cx);
                    }
                },
            ),
            cx.subscribe(&name, |this, _, event: &InputEvent, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.save_name(cx);
                }
            }),
            cx.subscribe(&status, |this, _, event: &InputEvent, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.save_presence(cx);
                }
            }),
            cx.subscribe(&device_name, |this, _, event: &InputEvent, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.save_device_name(cx);
                }
            }),
            cx.subscribe_in(
                &keyword,
                window,
                |this, _, event: &InputEvent, window, cx| {
                    if let InputEvent::PressEnter { .. } = event {
                        this.add_keyword(window, cx);
                    }
                },
            ),
            cx.subscribe_in(
                &person,
                window,
                |this, _, event: &InputEvent, window, cx| {
                    if let InputEvent::PressEnter { .. } = event {
                        this.add_person(window, cx);
                    }
                },
            ),
            cx.subscribe_in(
                &refused,
                window,
                |this, _, event: &InputEvent, window, cx| {
                    if let InputEvent::PressEnter { .. } = event {
                        this.filter_invites(InviteFilter::Block, window, cx);
                    }
                },
            ),
            cx.subscribe_in(
                &allowed,
                window,
                |this, _, event: &InputEvent, window, cx| {
                    if let InputEvent::PressEnter { .. } = event {
                        this.filter_invites(InviteFilter::Allow, window, cx);
                    }
                },
            ),
            cx.subscribe_in(
                &shown_to,
                window,
                |this, _, event: &InputEvent, window, cx| {
                    if let InputEvent::PressEnter { .. } = event {
                        this.share_presence(true, window, cx);
                    }
                },
            ),
            cx.subscribe_in(
                &hidden_from,
                window,
                |this, _, event: &InputEvent, window, cx| {
                    if let InputEvent::PressEnter { .. } = event {
                        this.share_presence(false, window, cx);
                    }
                },
            ),
            cx.subscribe_in(
                &policy_list,
                window,
                |this, _, event: &InputEvent, window, cx| {
                    if let InputEvent::PressEnter { .. } = event {
                        this.follow_list(window, cx);
                    }
                },
            ),
            cx.subscribe(&pronouns, |this, _, event: &InputEvent, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.save_about(cx);
                }
            }),
            cx.observe_in(&chat, window, |this, _, window, cx| {
                this.fill_about(window, cx)
            }),
            cx.subscribe(&new_list, |this, _, event: &InputEvent, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.make_list(cx);
                }
            }),
            cx.subscribe(&address, |this, _, event: &InputEvent, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.add_address(cx);
                }
            }),
            cx.subscribe(&address_password, |this, _, event: &InputEvent, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.confirm_address(cx);
                }
            }),
            cx.subscribe(&password, |this, _, event: &InputEvent, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.sign_out_with_password(cx);
                }
            }),
            cx.subscribe(&repeat_password, |this, _, event: &InputEvent, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.change_password(cx);
                }
            }),
            cx.subscribe(&delete_password, |this, _, event: &InputEvent, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.delete_account(cx);
                }
            }),
            cx.observe(&chat, |this, chat, cx| {
                this.publish_keys(cx);
                // Signing out on the server's page opens it once.
                let url = this
                    .open
                    .as_ref()
                    .and_then(|id| chat.read(cx).account(id))
                    .and_then(|a| match &a.login.sign_out_needs {
                        Some(ResetAuth::Approve(url)) => Some(url.clone()),
                        _ => None,
                    });
                if let Some(url) = url
                    && this.approval_opened.as_ref() != Some(&url)
                {
                    this.hooks.open_url(&url, cx);
                    this.approval_opened = Some(url);
                }
                // Pages the backend asks to open, such as where the server
                // closes the account.
                if let Some(id) = this.open.clone()
                    && let Some(url) = chat.update(cx, |chat, _| chat.take_open_page(&id))
                {
                    this.hooks.open_url(&url, cx);
                }
                cx.notify();
            }),
        ];
        for input in app_lock.fields() {
            subscriptions.push(cx.subscribe_in(
                input,
                window,
                |this, _, event: &InputEvent, window, cx| {
                    if let InputEvent::PressEnter { .. } = event {
                        this.submit_lock(window, cx);
                    }
                },
            ));
        }
        Self {
            chat,
            hooks,
            open: None,
            page: None,
            keep: Default::default(),
            name,
            status,
            pronouns,
            biography,
            about: None,
            device_name,
            password,
            renaming: None,
            signing_out: None,
            presence: None,
            approval_opened: None,
            current_password,
            new_password,
            repeat_password,
            delete_password,
            deleting: false,
            ending_all: false,
            password_problem: None,
            lock,
            lock_result: None,
            app_lock,
            keys: None,
            key_passphrase,
            key_repeat,
            key_problem: None,
            keeping_messages: false,
            recovery_key,
            keyword,
            person,
            refused,
            allowed,
            shown_to,
            hidden_from,
            policy_list,
            new_list,
            banning: Vec::new(),
            first: None,
            find,
            address,
            address_code,
            address_password,
            removing_address: None,
            backup_passphrase,
            backup_result: None,
            _subscriptions: subscriptions,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Shows the settings of `account`, filled in with what it has now.
    pub fn open(&mut self, account: &AccountId, window: &mut Window, cx: &mut Context<Self>) {
        let (name, status) = {
            let chat = self.chat.read(cx);
            let Some(account) = chat.account(account) else {
                return;
            };
            (
                account.profile.name.clone().unwrap_or_default(),
                account
                    .profile
                    .presence
                    .as_ref()
                    .and_then(|p| p.status.clone())
                    .unwrap_or_default(),
            )
        };
        self.open = Some(account.clone());
        self.show(None, cx);
        self.renaming = None;
        self.signing_out = None;
        self.presence = None;
        self.approval_opened = None;
        self.deleting = false;
        self.ending_all = false;
        self.password_problem = None;
        self.lock_result = None;
        self.close_lock_form(window, cx);
        self.keys = None;
        self.removing_address = None;
        let fields = [
            &self.current_password,
            &self.new_password,
            &self.repeat_password,
            &self.delete_password,
            &self.keyword,
            &self.person,
            &self.refused,
            &self.allowed,
            &self.shown_to,
            &self.hidden_from,
            &self.policy_list,
            &self.new_list,
            &self.address,
            &self.address_code,
            &self.address_password,
            &self.recovery_key,
            &self.find,
        ];
        for input in fields.into_iter().chain(&self.lock) {
            input.update(cx, |input, cx| input.set_value("", window, cx));
        }
        let id = account.clone();
        self.chat
            .update(cx, |chat, _| chat.clear_account_results(&id));
        self.name
            .update(cx, |input, cx| input.set_value(name, window, cx));
        self.status
            .update(cx, |input, cx| input.set_value(status, window, cx));
        self.about = None;
        self.fill_about(window, cx);
        self.password
            .update(cx, |input, cx| input.set_value("", window, cx));
        let id = account.clone();
        self.chat.update(cx, |chat, cx| {
            chat.list_addresses(&id);
            chat.find_support(&id);
            chat.list_devices(&id, cx)
        });
        cx.notify();
    }

    /// Opens where it says whom to turn to about the account's server.
    pub fn open_support(
        &mut self,
        account: &AccountId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open(account, window, cx);
        self.show(Some(Page::Account), cx);
    }

    /// Opens where the lists of people to keep away from are.
    pub fn open_lists(&mut self, account: &AccountId, window: &mut Window, cx: &mut Context<Self>) {
        self.open(account, window, cx);
        self.show(Some(Page::Privacy), cx);
        self.first = Some(t("part-lists"));
    }

    /// Shows the page called `label` at once.
    #[cfg(any(test, feature = "demo"))]
    pub fn demo_page(&mut self, label: &str, cx: &mut Context<Self>) {
        let chat = self.chat.read(cx);
        let account = self.open.as_ref().and_then(|id| chat.account(id));
        let groups = account.map(|account| self.pages(account, chat));
        let mut entries = groups.into_iter().flatten().flat_map(|g| g.entries);
        let page = match entries.find(|entry| entry.label == label) {
            Some(entry) => entry.page,
            None if label == t("part-language") => Page::Language,
            None => panic!("no page {label}"),
        };
        self.show(Some(page), cx);
    }

    /// Out of a rename, or what was asked before something is done for good.
    /// False if there was nothing of that.
    fn cancel(&mut self, cx: &mut Context<Self>) -> bool {
        let asked = std::mem::take(&mut self.deleting)
            || std::mem::take(&mut self.ending_all)
            || self.keys.take().is_some()
            || std::mem::take(&mut self.keeping_messages)
            || self.removing_address.take().is_some()
            || !std::mem::take(&mut self.banning).is_empty();
        let session =
            !asked && (self.renaming.take().is_some() || self.signing_out.take().is_some());
        if let Some(id) = self.open.clone().filter(|_| session) {
            self.chat
                .update(cx, |chat, cx| chat.cancel_sign_out(&id, cx));
        }
        cx.notify();
        asked || session
    }

    /// One step back: out of what the user was asked, from the languages to
    /// the page that leads to them, on a phone from a page to the list of
    /// them, out of a search, else closed.
    pub fn back(&mut self, narrow: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.cancel(cx) {
        } else if self.page == Some(Page::Language) {
            self.show(Some(Page::Appearance), cx);
        } else if narrow && self.page.is_some() {
            self.show(None, cx);
        } else if !self.end_find(narrow, window, cx) {
            self.open = None;
        }
        cx.notify();
    }

    /// Goes away, whatever it shows.
    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.open = None;
        cx.notify();
    }

    fn send(&self, command: impl Into<BackendCommand>, cx: &mut Context<Self>) {
        if let Some(account) = self
            .open
            .as_ref()
            .and_then(|id| self.chat.read(cx).account(id))
        {
            account.send(command);
        }
    }

    /// Goes to a page, or on a phone back to the list of them.
    fn show(&mut self, page: Option<Page>, cx: &mut Context<Self>) {
        self.page = page;
        self.ending_all = false;
        self.keeping_messages = false;
        self.banning.clear();
        self.first = None;
        self.keep = Default::default();
        cx.notify();
    }

    /// The pages there is something on: the account's, then those that are
    /// about the app on this device.
    fn pages(&self, account: &Account, chat: &ChatState) -> Vec<Group<Page>> {
        let entry = |page, label, glyph| Entry { page, label, glyph };
        let notifies = account.pause_mobile.is_some()
            || account.notify_defaults.is_some()
            || chat.background.is_some()
            || self.hooks.running.is_some();
        let mut entries = vec![entry(Page::Profile, t("page-profile"), Icon::UserRound)];
        if notifies {
            entries.push(entry(Page::Notifications, t("notifications"), Icon::Bell));
        }
        entries.push(entry(Page::Privacy, t("page-privacy"), Icon::ShieldCheck));
        entries.push(entry(
            Page::Sessions,
            t("page-sessions"),
            Icon::MonitorSmartphone,
        ));
        entries.push(entry(Page::Account, t("page-account"), Icon::KeyRound));
        vec![
            Group {
                label: Some(account.user_id.clone().into()),
                entries,
            },
            Group {
                label: Some(t("page-device").into()),
                entries: vec![
                    entry(Page::Appearance, t("page-appearance"), Icon::Palette),
                    entry(Page::Data, t("page-data"), Icon::Database),
                    entry(Page::Lock, t("page-lock"), Icon::LockKeyhole),
                    entry(Page::About, t("part-about"), Icon::Info),
                ],
            },
        ]
    }

    /// What is on a page, part by part.
    fn sections(
        &self,
        page: Page,
        account: &Account,
        narrow: bool,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> Vec<(&'static str, gpui::Div)> {
        let chat = self.chat.read(cx);
        let mut sections = Vec::new();
        match page {
            Page::Profile => sections.push((
                t("part-profile"),
                self.render_profile(account, palette, window, cx),
            )),
            Page::Notifications => {
                if let Some(defaults) = &account.notify_defaults {
                    let content = self.render_notifications(defaults, palette, window, cx);
                    sections.push((t("part-notifies"), content));
                }
                if let Some(on) = account.pause_mobile {
                    let content = self.render_switch(
                        "pause-mobile",
                        t("pause-mobile"),
                        t("pause-mobile-about"),
                        on,
                        palette,
                        cx,
                        |this, on, cx| this.send(AccountCommand::SetPauseMobile(on), cx),
                    );
                    sections.push((t("part-mobile"), content));
                }
                let closed = t("part-closed");
                if let Some(running) = &self.hooks.running {
                    let state = (running.state)();
                    sections.push((closed, self.render_running(state, palette, cx)));
                }
                if let Some(state) = chat.background.clone() {
                    sections.push((closed, self.render_background(state, palette, cx)));
                }
            }
            Page::Privacy => {
                if account.crypto.status.is_some() {
                    sections.push((
                        t("part-encryption"),
                        self.render_encryption(account, palette, cx),
                    ));
                    // A device that is not verified could send nothing.
                    let verified = account
                        .crypto
                        .status
                        .is_some_and(|e| e.device == DeviceTrust::Verified);
                    if account.protocol.capabilities().device_exclusion
                        && (verified || account.crypto.verified_only)
                    {
                        let recipients = self.render_key_recipients(account, palette, cx);
                        sections.push((t("part-key-recipients"), recipients));
                    }
                    if account.protocol.capabilities().key_files {
                        let keys = self.render_keys(account, palette, window, cx);
                        sections.push((t("part-keys"), keys));
                    }
                }
                sections.push((
                    t("notifications"),
                    self.render_hide_notifications(palette, cx),
                ));
                sections.push((
                    t("part-read-receipts"),
                    self.render_privacy(account, palette, cx),
                ));
                if let Some(sharing) = &account.privacy.presence_sharing {
                    let content = self.render_sharing(sharing, account, palette, window, cx);
                    sections.push((t("part-who-sees"), content));
                }
                if let Some(rules) = &account.privacy.invite_rules {
                    let content = self.render_invitations(rules, palette, window, cx);
                    sections.push((t("part-invitations"), content));
                }
                if let Some(chosen) = account.privacy.media_previews {
                    let content = self.render_pictures(chosen, palette, cx);
                    sections.push((t("part-pictures"), content));
                }
                sections.push((t("part-gif-links"), self.render_gif_links(palette, cx)));
                sections.push((t("part-ignored"), self.render_ignored(account, palette, cx)));
                if let Some(lists) = &account.privacy.policy_lists {
                    let listed = account.privacy.listed_people.as_ref();
                    let mut content = self.render_policy_lists(lists, palette, window, cx);
                    if !lists.is_empty() {
                        content = content.child(self.render_listed(listed, palette, cx));
                    }
                    sections.push((t("part-lists"), content));
                }
            }
            Page::Sessions => {
                sections.push((
                    t("part-sessions"),
                    self.render_sessions(account, palette, window, cx),
                ));
                if let Some(state) = &account.crypto.while_away {
                    let content = self.render_while_away(state, palette, window, cx);
                    sections.push((t("part-signed-out"), content));
                }
                // The server's own page ends the sessions made on it.
                if account.login.page.clone().flatten().is_none() {
                    let content = self.render_sign_out_everywhere(account, palette, cx);
                    sections.push((t("part-sign-out-everywhere"), content));
                }
            }
            Page::Account => {
                let content = self.render_addresses(account, palette, window, cx);
                sections.push((t("part-addresses"), content));
                sections.push((
                    t("part-password"),
                    self.render_password(account, palette, window, cx),
                ));
                if let Some(support) = &account.support {
                    let content = self.render_support(support, palette, cx);
                    // What someone comes for whose account does not work.
                    let place = match account.standing {
                        Standing::Good => sections.len(),
                        Standing::Suspended | Standing::Locked => 0,
                    };
                    sections.insert(place, (t("part-support"), content));
                }
                sections.push((
                    t("part-delete"),
                    self.render_close_account(account, palette, window, cx),
                ));
            }
            Page::Appearance => {
                // First, for those who cannot read the rest.
                sections.push((t("part-language"), self.render_language(palette, cx)));
                sections.push((t("part-theme"), self.render_theme(palette, cx)));
                sections.push((t("part-accent"), self.render_accent(cx)));
                sections.push((t("part-size"), self.render_size(palette, cx)));
                // Phones have no room for the roomy ones.
                if !narrow {
                    sections.push((t("part-messages"), self.render_density(palette, cx)));
                }
                sections.push((t("part-list"), self.render_list_style(palette, cx)));
                sections.push((t("part-clock"), self.render_clock(palette, cx)));
                sections.push((t("part-emojis"), self.render_emojis(palette, cx)));
                sections.push((t("part-avatar"), self.render_color(account, palette, cx)));
            }
            Page::Data => {
                let content = self.render_search_depth(account, palette, cx);
                sections.push((t("part-search"), content));
                sections.push((t("part-backup"), self.render_backup(palette, window, cx)));
            }
            Page::Language => {
                sections.push(("", self.render_languages(palette, cx)));
            }
            Page::Lock => {
                let content = self.render_app_lock(palette, window, cx);
                sections.push((t("page-lock"), content));
                if self.hooks.passphrase_changed.is_some() {
                    sections.push((t("part-passphrase"), self.render_lock(palette, window, cx)));
                }
                if let Some(hooks) = &self.hooks.screenshots {
                    let content = self.render_screenshots(hooks, palette, cx);
                    sections.push((t("part-screenshots"), content));
                }
            }
            Page::About => {}
        }
        let first = sections
            .iter()
            .position(|(title, _)| Some(*title) == self.first);
        if let Some(ix) = first {
            sections[..=ix].rotate_right(1);
        }
        sections
    }

    /// Something to turn on or off, and what that does.
    #[allow(clippy::too_many_arguments)]
    fn render_switch(
        &self,
        id: &'static str,
        label: impl Into<gpui::SharedString>,
        meaning: impl Into<gpui::SharedString>,
        on: bool,
        palette: &Palette,
        cx: &Context<Self>,
        set: impl Fn(&mut Self, bool, &mut Context<Self>) + 'static,
    ) -> gpui::Div {
        let set =
            move |this: &mut Self, on, _: &mut Window, cx: &mut Context<Self>| set(this, on, cx);
        self.render_switch_in(id, label, meaning, on, palette, cx, set)
    }

    /// The same for what takes the window to turn on.
    #[allow(clippy::too_many_arguments)]
    fn render_switch_in(
        &self,
        id: &'static str,
        label: impl Into<gpui::SharedString>,
        meaning: impl Into<gpui::SharedString>,
        on: bool,
        palette: &Palette,
        cx: &Context<Self>,
        set: impl Fn(&mut Self, bool, &mut Window, &mut Context<Self>) + 'static,
    ) -> gpui::Div {
        let row = switch_row(id, label, meaning, on, palette);
        radio_list().child(row.on_click(cx.listener(move |this, _, window, cx| {
            set(this, !on, window, cx);
            cx.notify();
        })))
    }

    /// A choice of one among a few that need no explanation.
    fn render_choice<T: Copy + PartialEq + 'static>(
        &self,
        id: &'static str,
        choices: &[(T, &'static str)],
        chosen: T,
        palette: &Palette,
        cx: &Context<Self>,
        choose: impl Fn(&mut Self, T, &mut Context<Self>) + Copy + 'static,
    ) -> gpui::Div {
        chip_row().children(choices.iter().map(|&(value, label)| {
            let on = value == chosen;
            let mark = on.then(|| icon(Icon::Check, 14., palette.primary_foreground));
            choice_chip(format!("{id}-{label}"), label, mark, on, palette).on_click(cx.listener(
                move |this, _, _, cx| {
                    choose(this, value, cx);
                    cx.notify();
                },
            ))
        }))
    }
}

impl Render for SettingsPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::get(cx);
        let open = self.open.clone();
        let exists = open
            .as_ref()
            .is_some_and(|id| self.chat.read(cx).account(id).is_some());
        let Some(shown) = crate::motion::presence(
            "settings-dialog",
            exists,
            Duration::from_millis(200),
            window,
            cx,
        ) else {
            return div().into_any_element();
        };
        let chat = self.chat.read(cx);
        let Some(account) = open.as_ref().and_then(|id| chat.account(id)) else {
            // The account went away, or the panel closed: nothing to show
            // while it fades.
            if open.is_some() {
                self.open = None;
            }
            return div().into_any_element();
        };
        let narrow = crate::zoom::viewport_width(window) < crate::app::WIDE_LAYOUT;
        let this = cx.entity();
        let pick = this.clone();
        let pages = Pages {
            id: "settings",
            title: t("settings").into(),
            groups: self.pages(account, chat),
            inner: vec![Inner {
                page: Page::Language,
                label: t("part-language"),
                of: Page::Appearance,
            }],
            chosen: self.page,
            find: Some(self.render_find(account, chat, narrow, &palette, window, cx)),
            narrow,
            pick: Rc::new(move |page, _, cx| {
                pick.update(cx, |this, cx| match page {
                    Some(Page::About) => cx.emit(SettingsEvent::About),
                    page => this.show(page, cx),
                });
            }),
            close: Rc::new(move |_, cx| {
                this.update(cx, |this, cx| {
                    this.open = None;
                    cx.notify();
                })
            }),
        };
        pages.render(&self.hooks, &self.keep, shown, &palette, |page| {
            self.sections(page, account, narrow, &palette, window, cx)
                .into_iter()
                .map(|(title, content)| section(title, &palette).child(content))
                .collect()
        })
    }
}

/// The answers under a question, sharing its width.
fn answers(buttons: Vec<AnyElement>) -> gpui::Div {
    div().flex().flex_wrap().gap_2().children(
        buttons
            .into_iter()
            // Wide enough for the longest; under each other where two such
            // do not fit.
            .map(|button| {
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(128.))
                    .child(button)
            }),
    )
}

#[allow(clippy::too_many_arguments)]
fn field_with_button(
    id: &'static str,
    label: &'static str,
    input: &Entity<InputState>,
    action: &'static str,
    palette: &Palette,
    window: &Window,
    cx: &Context<SettingsPanel>,
    submit: impl Fn(&mut SettingsPanel, &mut Context<SettingsPanel>) + 'static,
) -> gpui::Div {
    div()
        .flex()
        .items_end()
        .gap_2()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(text_field(id, label, input, palette, window, cx)),
        )
        .child(
            button(
                format!("{id}-submit"),
                action,
                ButtonKind::Secondary,
                palette,
                cx.listener(move |this, _, _, cx| {
                    submit(this, cx);
                    cx.notify();
                }),
            )
            .min_w(px(crate::widgets::FIELD_ACTION_WIDTH)),
        )
}

/// A field for something that is `saved` as it is: **Save** can be pressed
/// once it says something else.
#[allow(clippy::too_many_arguments)]
fn save_field(
    id: &'static str,
    label: &'static str,
    input: &Entity<InputState>,
    saved: &str,
    palette: &Palette,
    window: &Window,
    cx: &Context<SettingsPanel>,
    save: impl Fn(&mut SettingsPanel, &mut Context<SettingsPanel>) + 'static,
) -> gpui::Div {
    let submit = cx.listener(move |this, _, _, cx| {
        save(this, cx);
        cx.notify();
    });
    crate::widgets::save_field(id, label, input, saved, palette, window, cx, submit)
}
