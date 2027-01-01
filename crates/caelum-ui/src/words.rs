// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Words that several parts of an app share.

use caelum_core::Presence;

use crate::i18n::t;

/// Whether someone is there.
pub fn presence(presence: Presence) -> &'static str {
    match presence {
        Presence::Online => t("presence-online"),
        Presence::Away => t("presence-away"),
        Presence::Busy => t("presence-busy"),
        Presence::Offline => t("presence-offline"),
    }
}
