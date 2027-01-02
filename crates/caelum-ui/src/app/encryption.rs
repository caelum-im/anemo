// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! A conversation's encryption: its panel, the other person's identity, and
//! changes of it.

use caelum_core::{Conversation, IdentityChange, IdentityTrust, PeerIdentity};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, Styled as _, div,
};

use super::CaelumApp;
use crate::i18n::{t, tr};
use crate::icons::{Icon, icon};
use crate::layout::Edge as _;
use crate::theme::{Palette, Type as _};
use crate::widgets::{ButtonKind, Tone, button, icon_button_in, notice, target_size};
use crate::zoom::px;

impl CaelumApp {
    /// People in the open chat whose identity changed: acknowledge it for
    /// someone who was not verified, or verify again or withdraw the
    /// verification for someone who was. A direct chat's peer whose
    /// verification broke has the contact banner instead.
    pub(super) fn render_identity_changes(
        &self,
        conversation: &Conversation,
        own_verified: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let peer = conversation
            .peer
            .as_ref()
            .filter(|p| p.trust == IdentityTrust::Changed)
            .map(|p| p.user_id.clone());
        let changes: Vec<IdentityChange> = self
            .chat
            .read(cx)
            .open_identity_changes()
            .iter()
            .filter(|c| !(c.verified_before && peer.as_deref() == Some(c.user_id.as_str())))
            .cloned()
            .collect();
        if changes.is_empty() {
            return None;
        }
        let mut banner = div().flex().flex_col().flex_none();
        for (i, change) in changes.into_iter().enumerate() {
            let text = if change.verified_before {
                tr!(
                    "identity-changed-since-verified",
                    name = change.name.as_str()
                )
            } else {
                tr!("identity-reset-happens-set-up", name = change.name.as_str())
            };
            let mut actions = Vec::new();
            let user = change.user_id.clone();
            if change.verified_before {
                actions.push(button(
                    ("identity-change-withdraw", i),
                    t("identity-withdraw-verification"),
                    ButtonKind::Outline,
                    palette,
                    cx.listener(move |this, _, _, cx| {
                        let user = user.clone();
                        this.chat
                            .update(cx, |chat, _| chat.withdraw_verification(user))
                    }),
                ));
                if own_verified {
                    let (user, name) = (change.user_id.clone(), change.name.clone());
                    actions.push(button(
                        ("identity-change-verify", i),
                        t("identity-verify-again"),
                        ButtonKind::Primary,
                        palette,
                        cx.listener(move |this, _, _, cx| {
                            let (user, name) = (user.clone(), name.clone());
                            this.chat
                                .update(cx, |chat, cx| chat.verify_user(user, name, cx))
                        }),
                    ));
                }
            } else {
                actions.push(button(
                    ("identity-change-ok", i),
                    t("identity-ok"),
                    ButtonKind::Outline,
                    palette,
                    cx.listener(move |this, _, _, cx| {
                        let user = user.clone();
                        this.chat.update(cx, |chat, _| chat.accept_identity(user))
                    }),
                ));
            }
            banner = banner.child(notice(
                if change.verified_before {
                    Tone::Warning
                } else {
                    Tone::Info
                },
                Icon::ShieldAlert,
                text,
                actions.into_iter().map(|b| b.into_any_element()).collect(),
                palette,
            ));
        }
        Some(banner.into_any_element())
    }

    /// What can be done about a direct chat peer's identity: verify them,
    /// once this device is verified, or withdraw a verification their
    /// changed identity broke.
    pub(super) fn identity_actions(
        &self,
        peer: &PeerIdentity,
        name: &str,
        can_verify: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Vec<crate::motion::HoverFade<gpui_base::Button>> {
        let mut actions = Vec::new();
        if peer.trust == IdentityTrust::Changed {
            let user = peer.user_id.clone();
            actions.push(button(
                "identity-withdraw",
                t("identity-withdraw-verification"),
                ButtonKind::Outline,
                palette,
                cx.listener(move |this, _, _, cx| {
                    let user = user.clone();
                    this.chat
                        .update(cx, |chat, _| chat.withdraw_verification(user))
                }),
            ));
        }
        if can_verify && peer.trust != IdentityTrust::Verified {
            let (user, name) = (peer.user_id.clone(), name.to_owned());
            actions.push(button(
                "identity-verify",
                if peer.trust == IdentityTrust::Changed {
                    t("identity-verify-again").to_owned()
                } else {
                    tr!("identity-verify", name = name.as_str())
                },
                ButtonKind::Primary,
                palette,
                cx.listener(move |this, _, _, cx| {
                    let (user, name) = (user.clone(), name.clone());
                    this.chat
                        .update(cx, |chat, cx| chat.verify_user(user, name, cx))
                }),
            ));
        }
        actions
    }

    /// The identity panel under a Matrix direct chat's header.
    pub(super) fn render_identity(
        &self,
        peer: &PeerIdentity,
        name: &str,
        own_verified: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let status = match peer.trust {
            IdentityTrust::Verified => tr!(
                "identity-verified-warn-identity-changes",
                name = name,
                user = peer.user_id.as_str(),
                app = crate::app_name()
            ),
            IdentityTrust::Unverified => tr!(
                "identity-not-verified-compare-emojis",
                name = name,
                user = peer.user_id.as_str()
            ),
            IdentityTrust::Changed => tr!(
                "identity-changed-since-verified-happens",
                name = name,
                user = peer.user_id.as_str()
            ),
        };
        let (mark, color) = match peer.trust {
            IdentityTrust::Verified => (Icon::ShieldCheck, palette.brand),
            IdentityTrust::Unverified => (Icon::Shield, palette.muted_foreground),
            IdentityTrust::Changed => (Icon::ShieldAlert, palette.destructive),
        };
        // A changed identity's banner has the actions already.
        let actions = if peer.trust == IdentityTrust::Changed {
            Vec::new()
        } else {
            self.identity_actions(peer, name, own_verified, palette, cx)
        };
        div()
            .id("identity-panel")
            .flex()
            .flex_col()
            .flex_none()
            .gap_3()
            .px_4()
            .py_2()
            .border_b_1()
            .border_color(palette.border)
            .bg(palette.surface)
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap_3()
                    // The close button under the header's last one.
                    .icon_at_end()
                    .child(icon(mark, 18., color).flex_none())
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .t_small()
                            .text_color(palette.foreground)
                            .child(status),
                    )
                    .child(
                        icon_button_in(
                            "identity-close",
                            Icon::X,
                            16.,
                            palette.muted_foreground,
                            t("close"),
                            palette,
                            cx.listener(|this, _, _, cx| {
                                this.open.panel = None;
                                cx.notify();
                            }),
                        )
                        // Centred on the first line without making it taller.
                        .my((px(18.) - target_size(32.)) / 2.),
                    ),
            )
            .when(
                !own_verified && peer.trust != IdentityTrust::Verified,
                |d| {
                    d.child(
                        div()
                            // Past the icon and its gap.
                            .pl(px(30.))
                            .t_meta()
                            .text_color(palette.muted_foreground)
                            .child(t("identity-verify-device-first-verify")),
                    )
                },
            )
            .when(!actions.is_empty(), |d| {
                d.child(div().flex().justify_end().gap_2().children(actions))
            })
    }
}
