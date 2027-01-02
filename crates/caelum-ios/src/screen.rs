// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! What the system shows around and over the app: the status bar, the home
//! indicator and the keyboard.

use std::cell::Cell;
use std::ptr::NonNull;

use block2::RcBlock;
use caelum_ui::Insets;
use gpui_platform_ios::StatusBarContentStyle;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_foundation::{NSNotification, NSNotificationCenter, NSValue};
use objc2_ui_kit::{
    NSValueUIGeometryExtensions as _, UIAccessibilityIsReduceMotionEnabled, UIApplication,
    UIKeyboardFrameEndUserInfoKey, UIKeyboardWillChangeFrameNotification,
    UIKeyboardWillHideNotification, UIScreen, UITraitEnvironment as _, UIUserInterfaceStyle,
    UIWindow,
};

use crate::plain::taken;

thread_local! {
    /// How much of the screen the keyboard takes, in points from its bottom.
    static KEYBOARD: Cell<f32> = const { Cell::new(0.) };
}

/// The app's window, once there is one.
pub fn window() -> Option<Retained<UIWindow>> {
    let app = UIApplication::sharedApplication(MainThreadMarker::new()?);
    app.keyWindow().or_else(|| app.windows().firstObject())
}

/// Where the status bar, the camera and the home indicator are.
pub fn safe_area() -> Insets {
    window().map_or_else(Insets::default, |window| {
        let insets = window.safeAreaInsets();
        Insets {
            top: insets.top as f32,
            bottom: insets.bottom as f32,
            left: insets.left as f32,
            right: insets.right as f32,
        }
    })
}

/// How much the keyboard takes of what is above [`safe_area`]'s bottom.
pub fn keyboard_height() -> f32 {
    (KEYBOARD.get() - safe_area().bottom).max(0.)
}

/// Keeps [`keyboard_height`] right from now on. GPUI draws again when it
/// hears of the same.
pub fn follow_keyboard() {
    let moved = RcBlock::new(|notification: NonNull<NSNotification>| {
        // SAFETY: a notification is valid while it is delivered, and UIKit
        // delivers these on the main thread with a rectangle in them.
        let frame = unsafe {
            let info = notification.as_ref().userInfo();
            info.and_then(|info| info.objectForKey(UIKeyboardFrameEndUserInfoKey))
                .and_then(|frame| frame.downcast::<NSValue>().ok())
                .map(|frame| frame.CGRectValue())
        };
        let (Some(frame), Some(main_thread)) = (frame, MainThreadMarker::new()) else {
            return;
        };
        let screen = UIScreen::mainScreen(main_thread).bounds();
        let (top, tall) = (frame.origin.y, frame.size.height);
        KEYBOARD.set(taken(screen.size.height, top, tall));
    });
    let hidden = RcBlock::new(|_: NonNull<NSNotification>| KEYBOARD.set(0.));
    let center = NSNotificationCenter::defaultCenter();
    // SAFETY: the blocks take what the center gives them. It keeps them for as
    // long as the app runs.
    unsafe {
        center.addObserverForName_object_queue_usingBlock(
            Some(UIKeyboardWillChangeFrameNotification),
            None,
            None,
            &moved,
        );
        center.addObserverForName_object_queue_usingBlock(
            Some(UIKeyboardWillHideNotification),
            None,
            None,
            &hidden,
        );
    }
}

/// Whether the system is light or dark.
pub fn appearance() -> gpui::WindowAppearance {
    let style = MainThreadMarker::new().map(|main_thread| {
        let screen = UIScreen::mainScreen(main_thread);
        // SAFETY: it only reads what iOS 12 has too.
        unsafe { screen.traitCollection().userInterfaceStyle() }
    });
    match style {
        Some(UIUserInterfaceStyle::Dark) => gpui::WindowAppearance::Dark,
        _ => gpui::WindowAppearance::Light,
    }
}

/// Whether the system turned animations off, under Accessibility.
pub fn reduces_motion() -> bool {
    UIAccessibilityIsReduceMotionEnabled()
}

/// Has the status bar's text contrast with the theme behind it.
pub fn color_status_bar(dark: bool) {
    gpui_platform_ios::ios::set_status_bar_style(if dark {
        StatusBarContentStyle::Light
    } else {
        StatusBarContentStyle::Dark
    });
}
