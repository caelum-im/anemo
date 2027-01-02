// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Notifications through the Notification Center of macOS and iOS, one per
//! conversation. GPUI's have no pictures, and none of them show on iOS.
//!
//! They come and go on a thread of their own, as calls to the notification
//! center can wait for its service.

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use async_channel::{Receiver, Sender};
use block2::RcBlock;
use caelum_core::Notification;
use caelum_ui::{
    ANSWER_ACTION, DECLINE_ACTION, MARK_READ_ACTION, NotificationAction, NotificationResponse,
    Notifier, REPLY_ACTION,
};
use gpui::App;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{Bool, ProtocolObject};
use objc2::{AnyThread, DefinedClass, available, define_class, msg_send};
use objc2_foundation::{
    NSArray, NSBundle, NSError, NSObject, NSObjectProtocol, NSSet, NSString, NSURL,
};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotification, UNNotificationAction,
    UNNotificationActionOptions, UNNotificationAttachment, UNNotificationCategory,
    UNNotificationCategoryOptions, UNNotificationPresentationOptions, UNNotificationRequest,
    UNNotificationResponse, UNUserNotificationCenter, UNUserNotificationCenterDelegate,
};

use crate::pictures::{self, Pictures};

/// The buttons of messages, and those of calls.
const MESSAGE: &str = "message";
const CALL: &str = "call";

enum Command {
    Show {
        tag: String,
        title: String,
        body: String,
        category: Option<&'static str>,
        /// The sender's picture, as PNG.
        picture: Option<Arc<Vec<u8>>>,
    },
    Dismiss(String),
    /// All, also those of earlier runs.
    DismissAll,
}

pub struct AppleNotifier {
    commands: Sender<Command>,
    /// The notification center does not keep it.
    _delegate: Retained<Delegate>,
}

impl AppleNotifier {
    /// Starts the notifier; what the user does with notifications arrives
    /// on the receiver. `None` outside an app bundle, where the
    /// notification center aborts the program.
    pub fn start() -> Option<(Rc<dyn Notifier>, Receiver<NotificationResponse>)> {
        NSBundle::mainBundle().bundleIdentifier()?;
        let (commands, commands_rx) = async_channel::unbounded();
        let (actions_tx, actions) = async_channel::unbounded();
        // Before the app has started, for the click that starts it.
        let delegate = Delegate::new(actions_tx);
        UNUserNotificationCenter::currentNotificationCenter()
            .setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        let spawned = std::thread::Builder::new()
            .name("notifications".into())
            .spawn(move || serve(&commands_rx));
        if let Err(e) = spawned {
            log::warn!("no notifications: {e}");
        }
        let notifier = Self {
            commands,
            _delegate: delegate,
        };
        Some((Rc::new(notifier), actions))
    }
}

impl Notifier for AppleNotifier {
    fn show(&self, tag: &str, notification: &Notification, _: &mut App) {
        self.commands
            .try_send(Command::Show {
                tag: tag.to_owned(),
                title: notification.title.clone(),
                body: notification.body(),
                category: if notification.call {
                    Some(CALL)
                } else {
                    notification.actionable.then_some(MESSAGE)
                },
                picture: notification.picture.clone(),
            })
            .ok();
    }

    fn dismiss(&self, tag: &str, _: &mut App) {
        self.commands
            .try_send(Command::Dismiss(tag.to_owned()))
            .ok();
    }

    fn dismiss_messages(&self, _: &mut App) {
        self.commands.try_send(Command::DismissAll).ok();
    }
}

fn serve(commands: &Receiver<Command>) {
    let center = autoreleasepool(|_| {
        let center = UNUserNotificationCenter::currentNotificationCenter();
        center.setNotificationCategories(&NSSet::from_retained_slice(&[
            category(
                MESSAGE,
                // They take no text: Reply opens the chat.
                [(MARK_READ_ACTION, "Mark as read"), (REPLY_ACTION, "Reply")],
            ),
            category(
                CALL,
                [(DECLINE_ACTION, "Decline"), (ANSWER_ACTION, "Answer")],
            ),
        ]));
        center
    });
    let mut pictures = Pictures::start();
    let mut asked = false;
    while let Ok(command) = commands.recv_blocking() {
        autoreleasepool(|_| match command {
            Command::Show {
                tag,
                title,
                body,
                category,
                picture,
            } => {
                // Not before there is something to show.
                if !std::mem::replace(&mut asked, true) {
                    ask(&center);
                }
                let content = UNMutableNotificationContent::new();
                content.setTitle(&NSString::from_str(&title));
                content.setBody(&NSString::from_str(&body));
                if let Some(category) = category {
                    content.setCategoryIdentifier(&NSString::from_str(category));
                }
                let picture = picture.and_then(|png| pictures.write(&png));
                if let Some(attachment) = picture.as_deref().and_then(attachment) {
                    content.setAttachments(&NSArray::from_retained_slice(&[attachment]));
                }
                show(&center, &tag, &content, picture);
            }
            Command::Dismiss(tag) => {
                let tags = NSArray::from_retained_slice(&[NSString::from_str(&tag)]);
                center.removePendingNotificationRequestsWithIdentifiers(&tags);
                center.removeDeliveredNotificationsWithIdentifiers(&tags);
            }
            Command::DismissAll => {
                center.removeAllPendingNotificationRequests();
                center.removeAllDeliveredNotifications();
            }
        });
    }
}

/// Asks the user to allow notifications, if they were not asked before.
fn ask(center: &UNUserNotificationCenter) {
    let answered = RcBlock::new(|granted: Bool, error: *mut NSError| {
        // SAFETY: an error that is there is valid during the call.
        if let Some(e) = unsafe { error.as_ref() } {
            log::warn!("asking to notify: {}", e.localizedDescription());
        } else if !granted.as_bool() {
            log::info!("the user allows no notifications");
        }
    });
    center.requestAuthorizationWithOptions_completionHandler(
        UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
        &answered,
    );
}

fn category(id: &str, buttons: [(&str, &str); 2]) -> Retained<UNNotificationCategory> {
    let buttons = buttons.map(|(id, label)| {
        UNNotificationAction::actionWithIdentifier_title_options(
            &NSString::from_str(id),
            &NSString::from_str(label),
            // On iOS, the others are done without showing the app.
            if [REPLY_ACTION, ANSWER_ACTION].contains(&id) {
                UNNotificationActionOptions::Foreground
            } else {
                UNNotificationActionOptions::empty()
            },
        )
    });
    UNNotificationCategory::categoryWithIdentifier_actions_intentIdentifiers_options(
        &NSString::from_str(id),
        &NSArray::from_retained_slice(&buttons),
        &NSArray::new(),
        UNNotificationCategoryOptions::empty(),
    )
}

fn attachment(picture: &Path) -> Option<Retained<UNNotificationAttachment>> {
    let url = NSURL::fileURLWithPath(&NSString::from_str(picture.to_str()?));
    // SAFETY: there are no options whose types could be wrong.
    unsafe {
        UNNotificationAttachment::attachmentWithIdentifier_URL_options_error(
            &NSString::from_str("picture"),
            &url,
            None,
        )
    }
    .inspect_err(|e| log::warn!("a notification's picture: {}", e.localizedDescription()))
    .ok()
}

/// Shows a notification now, replacing the one under the same tag.
fn show(
    center: &UNUserNotificationCenter,
    tag: &str,
    content: &UNMutableNotificationContent,
    picture: Option<PathBuf>,
) {
    let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
        &NSString::from_str(tag),
        content,
        None,
    );
    let shown = RcBlock::new(move |error: *mut NSError| {
        // SAFETY: an error that is there is valid during the call.
        if let Some(e) = unsafe { error.as_ref() } {
            log::warn!("showing a notification: {}", e.localizedDescription());
        }
        // The system has moved it to a place of its own, unless it failed.
        if let Some(picture) = &picture {
            pictures::remove(picture);
        }
    });
    center.addNotificationRequest_withCompletionHandler(&request, Some(&shown));
}

struct Ivars {
    actions: Sender<NotificationResponse>,
}

define_class!(
    // SAFETY: NSObject asks nothing of its subclasses, and this one does not
    // implement `Drop`.
    #[unsafe(super(NSObject))]
    #[ivars = Ivars]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl UNUserNotificationCenterDelegate for Delegate {
        // On any thread.
        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn responded(
            &self,
            _: &UNUserNotificationCenter,
            response: &UNNotificationResponse,
            done: &block2::DynBlock<dyn Fn()>,
        ) {
            let tag = response.notification().request().identifier().to_string();
            let action = match response.actionIdentifier().to_string().as_str() {
                MARK_READ_ACTION => NotificationAction::MarkRead,
                REPLY_ACTION => NotificationAction::Compose,
                ANSWER_ACTION => NotificationAction::Answer,
                DECLINE_ACTION => NotificationAction::Decline,
                _ => NotificationAction::Open,
            };
            #[cfg(target_os = "ios")]
            if matches!(
                action,
                NotificationAction::MarkRead | NotificationAction::Decline
            ) {
                stay_awake();
            }
            self.ivars().actions.try_send((tag, action)).ok();
            done.call(());
        }

        // Without this, none show while the app is in front. The app itself
        // leaves out those of the open conversation.
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn will_present(
            &self,
            _: &UNUserNotificationCenter,
            _: &UNNotification,
            done: &block2::DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
        ) {
            let how = if available!(ios = 14.0, macos = 11.0) {
                UNNotificationPresentationOptions::Banner | UNNotificationPresentationOptions::List
            } else {
                #[expect(deprecated, reason = "the others are newer")]
                UNNotificationPresentationOptions::Alert
            };
            done.call((how,));
        }
    }
);

/// Gives what a button asks for some time to reach the server. These buttons
/// do not open the app, which iOS halts again right after they are told.
#[cfg(target_os = "ios")]
fn stay_awake() {
    use std::cell::Cell;

    use objc2::MainThreadMarker;
    use objc2_foundation::NSTimer;
    use objc2_ui_kit::UIApplication;

    /// Less than iOS allows, which is half a minute.
    const SECONDS: f64 = 20.;

    let Some(main_thread) = MainThreadMarker::new() else {
        return;
    };
    let app = UIApplication::sharedApplication(main_thread);
    let task = Rc::new(Cell::new(None));
    let end = {
        let (app, task) = (app.clone(), task.clone());
        move || {
            if let Some(task) = task.take() {
                app.endBackgroundTask(task);
            }
        }
    };
    // iOS ends an app that does not end this when told.
    let told = RcBlock::new(end.clone());
    task.set(Some(
        app.beginBackgroundTaskWithExpirationHandler(Some(&told)),
    ));
    let over = RcBlock::new(move |_| end());
    // SAFETY: the timer runs on this thread, where the block stays.
    unsafe {
        NSTimer::scheduledTimerWithTimeInterval_repeats_block(SECONDS, false, &over);
    }
}

impl Delegate {
    fn new(actions: Sender<NotificationResponse>) -> Retained<Self> {
        let this = Self::alloc().set_ivars(Ivars { actions });
        // SAFETY: `init` is NSObject's designated initializer.
        unsafe { msg_send![super(this), init] }
    }
}
