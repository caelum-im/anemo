// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Words that several parts of an app share.

use caelum_core::{Member, OWNER_POWER, Presence};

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

/// What someone's power level makes them in a room, as people call it.
pub(crate) fn role(member: &Member) -> Option<&'static str> {
    Some(match member.power {
        OWNER_POWER => t("role-owner"),
        power if power >= 100 => t("role-admin"),
        power if power >= 50 => t("role-moderator"),
        power if power > 0 => t("role-custom"),
        _ => return None,
    })
}
