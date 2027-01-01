// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Unlocking the app with Windows Hello: a face, a fingerprint or the PIN.

use std::rc::Rc;

use async_channel::Receiver;
use caelum_ui::{DeviceAnswer, DeviceLock};
use windows::Security::Credentials::UI::{UserConsentVerificationResult, UserConsentVerifier};
use windows::Win32::System::WinRT::IUserConsentVerifierInterop;
use windows::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
use windows::core::{HSTRING, factory};

pub fn device_lock() -> DeviceLock {
    DeviceLock {
        asks_for: "Windows Hello",
        ask: Rc::new(ask),
    }
}

fn ask(why: &str) -> Receiver<DeviceAnswer> {
    let (tell, answer) = async_channel::bounded(1);
    let told = tell.clone();
    let why = HSTRING::from(why);
    // SAFETY: called on the thread of the app's windows, and without one
    // there is no handle to misuse.
    let window = unsafe { GetActiveWindow() };
    // The dialog goes over the window, which has the focus as this is asked.
    let asked = if window.is_invalid() {
        UserConsentVerifier::RequestVerificationAsync(&why)
    } else {
        factory::<UserConsentVerifier, IUserConsentVerifierInterop>().and_then(|verifier| {
            // SAFETY: the window is one of this thread's, and the type asked
            // for is the one this gives.
            unsafe { verifier.RequestVerificationForWindowAsync(window, &why) }
        })
    };
    let asked = asked.and_then(|asked| {
        asked.when(move |result| {
            let answer = result.map_or_else(|e| failed(&e), told_by);
            told.try_send(answer).ok();
        })
    });
    if let Err(e) = asked {
        tell.try_send(failed(&e)).ok();
    }
    answer
}

fn failed(e: &windows::core::Error) -> DeviceAnswer {
    log::warn!("asking Windows Hello: {e}");
    DeviceAnswer::Refused(Some("Windows Hello did not work. Try again.".to_owned()))
}

/// Only an account without Windows Hello has nothing set up: a reader that is
/// gone or busy must not open the app.
fn told_by(result: UserConsentVerificationResult) -> DeviceAnswer {
    let why = match result {
        UserConsentVerificationResult::Verified => return DeviceAnswer::Unlocked,
        UserConsentVerificationResult::NotConfiguredForUser => return DeviceAnswer::NotSetUp,
        UserConsentVerificationResult::Canceled => return DeviceAnswer::Refused(None),
        UserConsentVerificationResult::DeviceNotPresent => {
            return DeviceAnswer::Unavailable(
                "Windows Hello is not available on this computer right now.".to_owned(),
            );
        }
        UserConsentVerificationResult::DisabledByPolicy => {
            return DeviceAnswer::Unavailable(
                "This computer's policy turned Windows Hello off.".to_owned(),
            );
        }
        UserConsentVerificationResult::DeviceBusy => "Windows Hello is busy. Try again.",
        UserConsentVerificationResult::RetriesExhausted => {
            "Windows Hello did not recognize you. Try again."
        }
        _ => "Windows Hello did not work. Try again.",
    };
    DeviceAnswer::Refused(Some(why.to_owned()))
}
