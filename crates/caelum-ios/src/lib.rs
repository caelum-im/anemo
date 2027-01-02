// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! The apps on iOS and iPadOS, from iOS 12 on. Their programs, in `apps/`,
//! say which app they are and call [`main`].
//!
//! What came after iOS 12 is asked for with `available!`. A class or a method
//! that is missing ends the app only once it is used, but a missing function
//! or framework keeps it from starting: `scripts/build-ios.sh` looks for those.
#![cfg_attr(
    target_os = "ios",
    expect(deprecated, reason = "iOS 12 lacks what came instead")
)]

#[cfg(target_os = "ios")]
mod files;
#[cfg(target_os = "ios")]
mod ios;
#[cfg(any(target_os = "ios", test))]
mod plain;
#[cfg(target_os = "ios")]
mod screen;
#[cfg(target_os = "ios")]
mod sound;

#[cfg(target_os = "ios")]
pub use ios::main;
