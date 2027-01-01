// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Message notifications through the browser's Notifications API.
//!
//! Browsers let a page ask to notify only while the user does something on
//! it, so permission is asked at the first click or key press. Clicking a
//! notification brings the tab forward and opens its conversation. An
//! account's service worker shows them where it has one (push.rs), as on
//! phones the page itself may not.

use std::cell::RefCell;
use std::collections::HashMap;

use caelum_core::{HIDDEN_TAG, NewMessages, Notification, count_notification, hidden_tag_of};
use caelum_ui::{
    ANSWER_ACTION, DECLINE_ACTION, NotificationAction, NotificationResponse, Notifier,
};
use wasm_bindgen::JsCast as _;
use wasm_bindgen::prelude::*;
use web_sys::ServiceWorkerRegistration;

use crate::push::{self, Closes, WebPush};

pub struct WebNotifier {
    push: Option<WebPush>,
    shown: RefCell<HashMap<String, Shown>>,
    /// How many messages the service workers' notifications count, by account.
    counted: RefCell<HashMap<String, u64>>,
    actions: async_channel::Sender<NotificationResponse>,
}

/// A notification on screen, with the handler that answers its click.
struct Shown {
    notification: web_sys::Notification,
    _on_click: Closure<dyn FnMut()>,
}

impl WebNotifier {
    /// The notifier, which tells `actions` what the user does with its
    /// notifications.
    pub fn start(
        push: Option<WebPush>,
        actions: async_channel::Sender<NotificationResponse>,
    ) -> Self {
        ask_permission_on_first_gesture(push.clone());
        Self {
            push,
            shown: RefCell::default(),
            counted: RefCell::default(),
            actions,
        }
    }

    /// The service worker that shows the notification under `tag`: its
    /// account's.
    fn worker(&self, tag: &str) -> Option<ServiceWorkerRegistration> {
        let (account, _) = tag.split_once('\n')?;
        self.push.as_ref()?.registration(account)
    }

    /// Shows a notification of the page itself, where no service worker can.
    fn show_on_page(&self, tag: &str, title: &str, options: &web_sys::NotificationOptions) {
        let shown = match web_sys::Notification::new_with_options(title, options) {
            Ok(shown) => shown,
            Err(e) => {
                log::warn!("cannot notify: {e:?}");
                return;
            }
        };
        let actions = self.actions.clone();
        let clicked_tag = tag.to_owned();
        let clicked = shown.clone();
        let on_click = Closure::<dyn FnMut()>::new(move || {
            if let Some(window) = web_sys::window() {
                let _ = window.focus();
            }
            clicked.close();
            let _ = actions.try_send((clicked_tag.clone(), NotificationAction::Open));
        });
        shown.set_onclick(Some(on_click.as_ref().unchecked_ref()));
        let previous = self.shown.borrow_mut().insert(
            tag.to_owned(),
            Shown {
                notification: shown,
                _on_click: on_click,
            },
        );
        if let Some(previous) = previous {
            previous.notification.set_onclick(None);
        }
    }

    fn close_on_page(&self, tag: &str) {
        if let Some(shown) = self.shown.borrow_mut().remove(tag) {
            shown.notification.set_onclick(None);
            shown.notification.close();
        }
    }
}

/// What the browser needs to know of a notification under `tag`.
fn options(tag: &str, notification: &Notification) -> web_sys::NotificationOptions {
    let options = web_sys::NotificationOptions::new();
    options.set_body(&notification.body());
    options.set_tag(tag);
    if !notification.sound {
        options.set_silent(Some(true));
    }
    if let Some(picture) = notification.picture_url() {
        options.set_icon(&picture);
    }
    if notification.call {
        // It stays until it is answered.
        options.set_require_interaction(true);
    }
    options
}

/// Has an account's service worker show a notification.
fn show_through(
    worker: ServiceWorkerRegistration,
    title: &str,
    options: &web_sys::NotificationOptions,
) {
    match worker.show_notification_with_options(title, options) {
        Ok(shown) => wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = wasm_bindgen_futures::JsFuture::from(shown).await {
                log::warn!("cannot notify: {e:?}");
            }
            // This says more than that a message waits.
            push::close(worker, Closes::Waiting).await;
        }),
        Err(e) => log::warn!("cannot notify: {e:?}"),
    }
}

fn granted() -> bool {
    web_sys::Notification::permission() == web_sys::NotificationPermission::Granted
}

/// Asks for permission to notify when the user first clicks or types on
/// the page, if the browser has not been told yet. `push` waits for it.
fn ask_permission_on_first_gesture(push: Option<WebPush>) {
    if !notifications_supported()
        || web_sys::Notification::permission() != web_sys::NotificationPermission::Default
    {
        return;
    }
    let Some(window) = web_sys::window() else {
        return;
    };
    let asked = std::cell::Cell::new(false);
    let ask = Closure::<dyn FnMut()>::new(move || {
        // A touch counts as a gesture only once the finger is up, and a
        // browser refuses, for good, to ask before one.
        if asked.get() || !in_gesture() {
            return;
        }
        asked.set(true);
        match web_sys::Notification::request_permission() {
            Ok(promise) => {
                let push = push.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let answered = wasm_bindgen_futures::JsFuture::from(promise).await;
                    if let (Ok(_), Some(push)) = (answered, push) {
                        push.permission_changed();
                    }
                });
            }
            Err(e) => log::warn!("cannot ask to notify: {e:?}"),
        }
    });
    for event in ["pointerdown", "pointerup", "touchend", "click", "keydown"] {
        let _ = window.add_event_listener_with_callback(event, ask.as_ref().unchecked_ref());
    }
    // It listens as long as the page lives.
    ask.forget();
}

/// Whether the browser lets the page ask for something now, or does not say.
fn in_gesture() -> bool {
    let get = |of: &JsValue, name: &str| js_sys::Reflect::get(of, &name.into()).ok();
    web_sys::window()
        .and_then(|w| get(&w.navigator(), "userActivation"))
        .and_then(|activation| get(&activation, "isActive")?.as_bool())
        .unwrap_or(true)
}

/// Some browsers, such as Safari on iPhone outside a home screen app,
/// have no notifications at all.
fn notifications_supported() -> bool {
    web_sys::window()
        .is_some_and(|w| js_sys::Reflect::has(&w, &"Notification".into()).unwrap_or(false))
}

impl Notifier for WebNotifier {
    fn show(&self, tag: &str, notification: &Notification, _cx: &mut gpui::App) {
        if !notifications_supported() || !granted() {
            return;
        }
        let options = options(tag, notification);
        let Some(worker) = self.worker(tag) else {
            self.show_on_page(tag, &notification.title, &options);
            return;
        };
        if notification.call {
            let buttons = [(ANSWER_ACTION, "Answer"), (DECLINE_ACTION, "Decline")];
            let buttons = buttons.map(|(id, title)| web_sys::NotificationAction::new(id, title));
            options.set_actions(&buttons.iter().collect::<js_sys::Array>());
        }
        show_through(worker, &notification.title, &options);
    }

    fn dismiss(&self, tag: &str, _cx: &mut gpui::App) {
        self.close_on_page(tag);
        if let Some(worker) = self.worker(tag) {
            wasm_bindgen_futures::spawn_local(push::close(worker, Closes::Tag(tag.to_owned())));
        }
        if tag != HIDDEN_TAG {
            return;
        }
        self.counted.borrow_mut().clear();
        if let Some(push) = &self.push {
            // Those of accounts that are not up yet close theirs later.
            push.set_none_new(true);
            for worker in push.registrations() {
                wasm_bindgen_futures::spawn_local(push::close(worker, Closes::Counts));
            }
        }
    }

    fn dismiss_messages(&self, _cx: &mut gpui::App) {
        for worker in self.push.iter().flat_map(WebPush::registrations) {
            wasm_bindgen_futures::spawn_local(push::close(worker, Closes::Messages));
        }
    }

    /// Each account's service worker counts its own messages, as it does with
    /// no tab open: a push has to show something through the worker that got
    /// it. The page counts those of accounts without one.
    fn count(&self, new: &NewMessages, cx: &mut gpui::App) {
        if new.notification().is_none() {
            self.dismiss(HIDDEN_TAG, cx);
            return;
        }
        if !notifications_supported() || !granted() {
            return;
        }
        if let Some(push) = &self.push {
            push.set_none_new(false);
        }
        let mut counted = self.counted.borrow_mut();
        let worker = |account: &str| self.push.as_ref()?.registration(account);
        let mut on_page = 0;
        let mut now = HashMap::new();
        for (account, count) in new.accounts() {
            let Some(worker) = worker(&account.0) else {
                on_page += count;
                continue;
            };
            now.insert(account.0.clone(), count);
            if counted.get(&account.0) != Some(&count)
                && let Some(told) = count_notification(count)
            {
                let options = options(&hidden_tag_of(account), &told);
                options.set_data(&counts(count));
                show_through(worker, &told.title, &options);
            }
        }
        for account in counted.keys().filter(|account| !now.contains_key(*account)) {
            if let Some(worker) = worker(account) {
                wasm_bindgen_futures::spawn_local(push::close(worker, Closes::Counts));
            }
        }
        *counted = now;
        match count_notification(on_page) {
            Some(told) => self.show_on_page(HIDDEN_TAG, &told.title, &options(HIDDEN_TAG, &told)),
            None => self.close_on_page(HIDDEN_TAG),
        }
    }
}

/// What a notification that counts `count` messages carries, as those of sw.js
/// do.
fn counts(count: u64) -> js_sys::Object {
    let data = js_sys::Object::new();
    for (key, value) in [
        ("waiting", JsValue::TRUE),
        ("counts", JsValue::from(count as f64)),
    ] {
        let _ = js_sys::Reflect::set(&data, &key.into(), &value);
    }
    data
}
