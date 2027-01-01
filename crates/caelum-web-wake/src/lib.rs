// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Waking for a push while no tab of the app is open in the browser.
//!
//! The service worker (`sw.js` of caelum-web) loads the module the app makes
//! of this, which holds its backend without the UI, and calls [`wake`] with the push. The
//! pushed account starts, notifies what the push was about, and stops
//! again. It starts for [`decline`] too, where the user turns down a call
//! from its notification. An account's stores take one user at a time: the
//! worker holds the web lock that the tabs share while it runs, and calls
//! [`stop`] as soon as a tab wants it.
//!
//! Where a passphrase seals the secrets, nothing can be read here, and the
//! worker says only that a message came.
//!
//! Where the user hides what notifications are about, one notification for
//! the account only counts its new messages.
#![cfg(target_family = "wasm")]

#[path = "../../caelum-web/src/logging.rs"]
mod logging;

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

use caelum_core::rt::time::{Instant, sleep, timeout};
use caelum_core::{
    AccountHandle, AccountId, BackendCommand, BackendEvent, CallCommand, CallEnd, CallEvent,
    CallId, Conversation, ConversationId, HiddenNotifications, IncomingCall, Notification,
    RingingCalls, RoomEvent, StartMode, Storage, account_channels, called, count_notification,
    hidden_tag_of, nothing_new, notification_tag, parse_notification_tag, read_between,
};
use wasm_bindgen::JsCast as _;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

/// How long the account goes on after it notified: more may have come with
/// the message that was pushed.
const QUIET: Duration = Duration::from_secs(3);
/// How long it goes on after it declined a call, for the caller to hear of it.
const DECLINING: Duration = Duration::from_secs(3);
/// How long it goes on for a push that comes after it notified, and for a call
/// to decline that does not ring here yet. The message may be the one it
/// notified, and another account may wait for its turn.
const MORE: Duration = Duration::from_secs(8);
/// How long to wait for the browser to show a notification. Firefox never
/// answers for one that replaces another that it has just shown.
const SHOWING: Duration = Duration::from_secs(1);
/// How long stopping waits for the account to finish.
const STOPPING: Duration = Duration::from_secs(5);

/// An account that runs.
struct Running {
    handle: AccountHandle,
    /// When to stop at the latest.
    until: Rc<Cell<Instant>>,
    /// Whether it notified anything yet.
    shown: Rc<Cell<bool>>,
    /// Whether it was pushed and did not notify a message since.
    reading: Rc<Cell<bool>>,
    decline: async_channel::Sender<CallId>,
    stop: async_channel::Sender<()>,
}

/// What came of a run, for all it was asked to do.
#[wasm_bindgen]
#[derive(Default)]
pub struct Done {
    shown: bool,
    declined: HashSet<CallId>,
    /// The account heard from the server that no call rings.
    quiet: bool,
}

#[wasm_bindgen]
impl Done {
    /// Whether it notified anything, a call that rings among them.
    #[wasm_bindgen(getter)]
    pub fn shown(&self) -> bool {
        self.shown
    }

    /// Whether the call with this notification `tag` may still ring for the
    /// caller: it was neither declined nor over.
    pub fn rings(&self, tag: &str) -> bool {
        let declined = call_of(tag).is_some_and(|(_, call)| self.declined.contains(&call));
        !declined && !self.quiet
    }
}

/// What an account starts for.
enum Why {
    Pushed(Vec<u8>),
    /// The user turned this call down.
    Declined(CallId),
}

thread_local! {
    static RUNNING: RefCell<Option<Running>> = const { RefCell::new(None) };
}

/// Starts `account` for a push with `content`, for `ms` milliseconds at
/// most. Hands each notification to `show`, as its tag, title, text and the
/// URL of its picture, if any, whether someone calls and how many messages it
/// counts if it says no more than that, else 0, and takes one back with the tag
/// alone; `show` answers with a promise.
#[wasm_bindgen]
pub async fn wake(
    account: String,
    content: Vec<u8>,
    ms: u32,
    show: js_sys::Function,
) -> Result<Done, JsValue> {
    start(AccountId(account), Why::Pushed(content), ms, &show).await
}

/// Starts the account of a call to decline it, by the `tag` of its
/// notification, for `ms` milliseconds at most. `show` is as for [`wake`].
/// The call rings on in this run, where the one before left it, and is
/// declined as soon as it does.
#[wasm_bindgen]
pub async fn decline(tag: String, ms: u32, show: js_sys::Function) -> Result<Done, JsValue> {
    let (account, call) = call_of(&tag).ok_or("no notification of a call")?;
    start(account, Why::Declined(call), ms, &show).await
}

/// Has the account that runs decline a call, by the `tag` of its
/// notification. Returns `false` if none does.
#[wasm_bindgen]
pub fn declined(tag: &str) -> bool {
    RUNNING.with_borrow(|running| match (running, call_of(tag)) {
        (Some(running), Some((_, call))) => running.decline.try_send(call).is_ok(),
        _ => false,
    })
}

fn call_of(tag: &str) -> Option<(AccountId, CallId)> {
    let (account, _, thread) = parse_notification_tag(tag)?;
    Some((account, called(thread.as_deref()?)?))
}

async fn start(
    account: AccountId,
    why: Why,
    ms: u32,
    show: &js_sys::Function,
) -> Result<Done, JsValue> {
    logging::init();
    caelum_core::fs::load().await?;
    let done = run(account, why, ms, show).await;
    caelum_core::fs::close();
    done.map_err(|e| JsValue::from_str(&e))
}

/// Hands another push to the account that runs. Returns `false` if none
/// does.
#[wasm_bindgen]
pub fn pushed(content: Vec<u8>, ms: u32) -> bool {
    RUNNING.with_borrow(|running| {
        let Some(running) = running else {
            return false;
        };
        let end = after(ms);
        running.until.set(if running.shown.get() {
            end.min(Instant::now() + MORE)
        } else {
            end
        });
        running.reading.set(true);
        running.handle.send(BackendCommand::Pushed(content));
        true
    })
}

/// Stops the account, as a tab wants to start it.
#[wasm_bindgen]
pub fn stop() {
    RUNNING.with_borrow(|running| {
        if let Some(running) = running {
            let _ = running.stop.try_send(());
        }
    });
}

fn after(ms: u32) -> Instant {
    Instant::now() + Duration::from_millis(ms.into())
}

async fn run(
    account: AccountId,
    why: Why,
    ms: u32,
    show: &js_sys::Function,
) -> Result<Done, String> {
    let root = Storage::default_root().ok_or("no data directory")?;
    // Storage does that too, but not for locked accounts, and what is counted
    // is kept all the same.
    caelum_core::fs::set_persistent_root(&root);
    let mut teller = Teller {
        show,
        hidden: HiddenNotifications::load(&root),
        account: account.clone(),
        read: false,
    };
    if Storage::locked(&root) {
        log::info!("the accounts are locked");
        let shown = matches!(why, Why::Pushed(_)) && teller.message_waits(false).await;
        return Ok(Done {
            shown,
            ..Done::default()
        });
    }
    let storage = Storage::new(root, false).map_err(|e| format!("{e:#}"))?;
    let accounts = storage.load_accounts();
    if !accounts.iter().any(|a| a.id == account) {
        return Err("woken for an unknown account".into());
    }
    let (events, received) = async_channel::unbounded();
    let kept = storage.clone();
    let (handle, ctx) = account_channels(account.clone(), StartMode::Restore, events, storage);
    let mut task = caelum_core::rt::spawn(caelum_core::run_account(ctx));
    // The calls the user turned down that do not ring here yet.
    let mut turned_down: HashSet<CallId> = HashSet::new();
    let mut declined: HashSet<CallId> = HashSet::new();
    let reading = Rc::new(Cell::new(false));
    match why {
        Why::Pushed(content) => {
            handle.send(BackendCommand::Pushed(content));
            reading.set(true);
        }
        Why::Declined(call) => {
            turned_down.insert(call);
        }
    }
    let mut connected = false;
    let until = Rc::new(Cell::new(after(ms)));
    let shown = Rc::new(Cell::new(false));
    let (decline, declining) = async_channel::unbounded();
    let (stop, stopped) = async_channel::bounded(1);
    RUNNING.set(Some(Running {
        handle: handle.clone(),
        until: until.clone(),
        shown: shown.clone(),
        reading: reading.clone(),
        decline,
        stop,
    }));

    let mut rooms: HashMap<ConversationId, Conversation> = HashMap::new();
    let mut ringing: HashMap<CallId, IncomingCall> = HashMap::new();
    // Unless a tab takes over, which notifies itself.
    let mut wanted = false;
    // Where the user declined a call here, which the server takes for reading
    // what came before it. They saw none of it.
    let mut unseen: HashSet<ConversationId> = HashSet::new();
    let mut turn_down = |call: CallId, others_ring: bool| {
        handle.send(CallCommand::Decline(call.clone()));
        declined.insert(call);
        let enough = match (reading.get(), shown.get()) {
            (false, _) => DECLINING,
            (true, true) => MORE,
            // The message is still to be notified.
            (true, false) => return,
        };
        if !others_ring {
            until.set(until.get().min(Instant::now() + enough));
        }
    };
    loop {
        let left = until.get().saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        let event = tokio::select! {
            _ = stopped.recv() => {
                wanted = true;
                break;
            }
            _ = sleep(left) => continue,
            Ok(call) = declining.recv() => {
                if let Some(rang) = ringing.remove(&call) {
                    teller.close_call(&rang).await;
                    unseen.insert(rang.conversation);
                    turn_down(call, !ringing.is_empty());
                } else {
                    turned_down.insert(call);
                    until.set(until.get().max(Instant::now() + MORE));
                }
                continue;
            }
            event = received.recv() => event,
        };
        match event {
            Ok((_, BackendEvent::Notify(notification))) => {
                let room = rooms.get(&notification.conversation);
                if teller.notify(&notification, room).await {
                    shown.set(true);
                }
                reading.set(false);
                if ringing.is_empty() && turned_down.is_empty() {
                    until.set(until.get().min(Instant::now() + QUIET));
                }
            }
            // Read elsewhere since.
            Ok((_, BackendEvent::Room(RoomEvent::ConversationsReset(list)))) => {
                for room in list {
                    if !unseen.contains(&room.id) {
                        teller.dismiss_read(&mut rooms, room).await;
                    }
                }
            }
            Ok((_, BackendEvent::Call(CallEvent::Incoming(call))))
                if turned_down.remove(&call.call) =>
            {
                // One that rang before it was turned down may still show.
                teller.close_call(&call).await;
                unseen.insert(call.conversation);
                turn_down(call.call, !ringing.is_empty());
            }
            Ok((_, BackendEvent::Call(CallEvent::Incoming(call)))) => {
                if teller.notify(&call.notification(None), None).await {
                    shown.set(true);
                }
                // It rings for as long as there is time.
                ringing.insert(call.call.clone(), call);
            }
            Ok((_, BackendEvent::Call(CallEvent::Ended { call, reason }))) => {
                if let Some(call) = ringing.remove(&call) {
                    teller.close_call(&call).await;
                    if reason == CallEnd::Missed {
                        let room = rooms.get(&call.conversation);
                        let name = room.map(|room| room.name.clone());
                        teller.notify(&call.missed(name), room).await;
                    }
                }
            }
            Ok((_, BackendEvent::Room(RoomEvent::ConversationUpserted(room))))
                if !unseen.contains(&room.id) =>
            {
                teller.dismiss_read(&mut rooms, room).await;
            }
            Ok((_, BackendEvent::Status(status))) => connected = status.is_empty(),
            Ok((_, BackendEvent::Disconnected(why))) => {
                log::info!("in the service worker: {why}");
                connected = false;
            }
            Ok((_, BackendEvent::LoginFailed(e))) => {
                log::warn!("in the service worker: {e}");
                break;
            }
            // Until the user signs in again, in the app.
            Ok((_, BackendEvent::SessionEnded(_))) => {
                log::warn!("in the service worker: the server ended the session");
                break;
            }
            Ok((_, BackendEvent::Error(e))) => log::warn!("in the service worker: {e}"),
            Ok(_) => {}
            Err(_) => break,
        }
    }
    // What comes from here on needs a run of its own, so nothing may take time
    // before this.
    RUNNING.take();
    if !wanted && reading.get() && !shown.get() {
        shown.set(teller.message_waits(connected).await);
    }
    while let Ok(call) = declining.try_recv() {
        if ringing.remove(&call).is_some() {
            turn_down(call, true);
        }
    }
    handle.send(BackendCommand::Shutdown);
    if timeout(STOPPING, &mut task).await.is_err() {
        log::warn!("the account did not stop in time");
        task.abort();
    }
    let quiet = connected && !RingingCalls::are_any(&kept, &account);
    if !turned_down.is_empty() {
        let why = if quiet {
            "is over"
        } else {
            "did not ring here"
        };
        log::info!("a call to decline {why}");
    }
    Ok(Done {
        shown: shown.get(),
        declined,
        quiet,
    })
}

/// Tells the user of an account's messages, or only how many are new.
struct Teller<'a> {
    show: &'a js_sys::Function,
    hidden: HiddenNotifications,
    account: AccountId,
    /// Some of what was new has been read elsewhere.
    read: bool,
}

impl Teller<'_> {
    /// Notifies `of` something in `room`, as far as that is known.
    async fn notify(&mut self, of: &Notification, room: Option<&Conversation>) -> bool {
        let tag = notification_tag(&self.account, &of.conversation, of.thread.as_deref());
        match (self.hidden.on(), of.call) {
            (false, _) => call(self.show, &tag, Some(of)).await,
            // It has to ring still.
            (true, true) => call(self.show, &tag, Some(&of.clone().anonymous())).await,
            (true, false) => {
                self.hidden.add(&tag);
                if let Some(room) = room {
                    self.hidden.follow(&self.account, Some(room), room);
                }
                self.count().await
            }
        }
    }

    /// The run ends, and nothing notified. Returns whether the user was told
    /// what the push was about, if anything; where nothing is hidden, that is
    /// for the worker to do.
    async fn message_waits(&mut self, connected: bool) -> bool {
        if !self.hidden.on() {
            return false;
        }
        if connected || self.read {
            // The push was about something read elsewhere, or nothing to
            // notify, as in a muted chat. Browsers want each to show something,
            // if only for a moment.
            if connected {
                self.hidden.caught_up(&self.account);
            }
            if self.hidden.count().of(&self.account) == 0 {
                let tag = hidden_tag_of(&self.account);
                call(self.show, &tag, Some(&nothing_new())).await;
                call(self.show, &tag, None).await;
            } else {
                self.count().await;
            }
            return true;
        }
        self.hidden.add_unknown(&self.account);
        self.count().await
    }

    async fn dismiss(&mut self, tag: &str) {
        call(self.show, tag, None).await;
        if self.hidden.read(tag) {
            self.read = true;
            self.count().await;
        }
    }

    /// Takes away the notification of a call.
    async fn close_call(&mut self, rang: &IncomingCall) {
        let rang = rang.notification(None);
        let tag = notification_tag(&self.account, &rang.conversation, rang.thread.as_deref());
        self.dismiss(&tag).await;
    }

    /// Shows how many messages are new. Each account has a worker of its
    /// own, which cannot change what another one shows.
    async fn count(&self) -> bool {
        let count = self.hidden.count().of(&self.account);
        let told = count_notification(count);
        call_counting(
            self.show,
            &hidden_tag_of(&self.account),
            told.as_ref(),
            count,
        )
        .await
    }

    /// Takes away the notifications of what was read in `room` since this run
    /// last heard of it. Only changes count: the first state of a room may be
    /// the one stored when Caelum last ran.
    async fn dismiss_read(
        &mut self,
        known: &mut HashMap<ConversationId, Conversation>,
        room: Conversation,
    ) {
        if let Some(old) = known.get(&room.id) {
            for thread in read_between(old, &room) {
                let tag = notification_tag(&self.account, &room.id, thread.as_deref());
                self.dismiss(&tag).await;
            }
        }
        let count = self.hidden.count().of(&self.account);
        let before = known.get(&room.id);
        if self.hidden.follow(&self.account, before, &room) {
            self.read |= self.hidden.count().of(&self.account) < count;
            self.count().await;
        }
        known.insert(room.id.clone(), room);
    }
}

/// Has the worker show a notification under `tag`, or take it away. Returns
/// whether that worked.
async fn call(show: &js_sys::Function, tag: &str, content: Option<&Notification>) -> bool {
    call_counting(show, tag, content, 0).await
}

/// [`call`], for a notification that says no more than that `count` messages
/// are new, unless that is 0.
async fn call_counting(
    show: &js_sys::Function,
    tag: &str,
    content: Option<&Notification>,
    count: u64,
) -> bool {
    let text = |text: Option<String>| text.map_or(JsValue::UNDEFINED, JsValue::from);
    let title = text(content.map(|n| n.title.clone()));
    let body = text(content.map(Notification::body));
    let picture = text(content.and_then(Notification::picture_url));
    let rings = content.is_some_and(|n| n.call);
    let told = js_sys::Array::of5(&tag.into(), &title, &body, &picture, &rings.into());
    told.push(&(count as f64).into());
    let answer = match show.apply(&JsValue::NULL, &told) {
        Ok(answer) => answer,
        Err(e) => {
            log::warn!("cannot notify: {e:?}");
            return false;
        }
    };
    let Ok(promise) = answer.dyn_into::<js_sys::Promise>() else {
        return true;
    };
    match timeout(SHOWING, JsFuture::from(promise)).await {
        Ok(Ok(_)) | Err(_) => true,
        Ok(Err(e)) => {
            log::warn!("cannot notify: {e:?}");
            false
        }
    }
}
