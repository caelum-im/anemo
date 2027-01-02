// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! What the apps on Linux, macOS, Windows and iOS have in common towards the
//! UI: sound and videos through Caelum's own players, and the notifications
//! of Apple's systems. Android and the browser have players of their own.
#![cfg(not(target_os = "android"))]

pub mod audio;
#[cfg(target_vendor = "apple")]
pub mod notification_center;
pub mod pictures;
pub mod video;
