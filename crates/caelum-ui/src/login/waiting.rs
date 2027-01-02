// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! What shows in place of the form while the user signs in elsewhere: on
//! another device, in the browser or through an email.

use caelum_core::{SignInCode, SignInQr};
use gpui::{
    AnyElement, Context, FontWeight, IntoElement as _, ParentElement as _, SharedString,
    Styled as _, Window, div,
};

use super::{Form, LoginView, browser_sign_in, card, page, wide};
use crate::app_name;
use crate::i18n::{t, tr};
use crate::theme::{Palette, Type as _};
use crate::widgets::{ButtonKind, button, selectable, text_field};
use crate::zoom::px;

/// What the user is to do, on a card with a button to cancel.
struct Waiting {
    id: &'static str,
    title: &'static str,
    text: SharedString,
    /// What that takes, such as a code to enter.
    body: Vec<AnyElement>,
    /// The id of the button to cancel.
    cancel: &'static str,
    /// The button beside it.
    button: Option<AnyElement>,
}

impl Waiting {
    fn render(self, palette: &Palette, cx: &Context<LoginView>) -> AnyElement {
        let cancel = button(
            self.cancel,
            t("cancel"),
            ButtonKind::Outline,
            palette,
            cx.listener(|this, _, _, cx| this.cancel_pending(cx)),
        );
        let card = card(palette)
            .text_color(palette.foreground)
            .child(div().t_heading().child(self.title))
            .child(div().t_small().child(self.text))
            .children(self.body)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(wide(cancel))
                    .children(self.button),
            );
        page(self.id, palette, [card.into_any_element()])
    }
}

/// A remark below what the user is to do.
fn remark(text: &'static str, palette: &Palette) -> AnyElement {
    div()
        .t_small()
        .text_color(palette.muted_foreground)
        .child(text)
        .into_any_element()
}

impl LoginView {
    /// What to show instead of the form, if the user signs in elsewhere.
    pub(super) fn render_waiting(
        &self,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let waiting = if self.qr_login {
            self.wait_for_qr(palette, window, cx)
        } else if let Some(url) = &self.browser_url {
            let text = browser_sign_in::wait_text().into();
            self.wait_for_browser(url.clone(), text, palette, cx)
        } else if let Some(url) = &self.step_url {
            let text = browser_sign_in::step_text(app_name());
            self.wait_for_browser(url.clone(), text.into(), palette, cx)
        } else if let Some(code) = &self.code {
            self.wait_for_code(code.clone(), palette, cx)
        } else {
            self.wait_for_email(self.emailed.as_ref()?, palette)
        };
        Some(waiting.render(palette, cx))
    }

    /// While a QR code is scanned, here or by the other device.
    fn wait_for_qr(&self, palette: &Palette, window: &Window, cx: &Context<Self>) -> Waiting {
        let mut waiting = Waiting {
            id: "login-qr-wait",
            title: t("login-sign-qr-code"),
            text: SharedString::default(),
            body: Vec::new(),
            cancel: "qr-login-cancel",
            button: None,
        };
        match &self.qr_step {
            Some(SignInQr::Show { width, modules }) => {
                waiting.text = tr!("login-device-youre-signed-choose", app = app_name()).into();
                waiting.body = vec![crate::security::qr_code(*width, modules.clone())];
            }
            Some(SignInQr::EnterDigits) => {
                waiting.text = t("login-enter-two-digits-other").into();
                let label = t("two-digit-code");
                let digits = text_field("login-digits", label, &self.digits, palette, window, cx);
                waiting.body = vec![digits.into_any_element()];
                let send = button(
                    "qr-login-digits",
                    t("continue"),
                    ButtonKind::Primary,
                    palette,
                    cx.listener(|this, _, _, cx| this.send_digits(cx)),
                )
                .disabled(self.typed_digits(cx).is_none());
                waiting.button = Some(wide(send));
            }
            Some(SignInQr::Waiting) | None => {
                let mut accounts = self.chat.read(cx).accounts.iter();
                let status = accounts
                    .find(|a| a.is_signing_in())
                    .map(|a| a.status.clone())
                    .filter(|s| !s.is_empty());
                waiting.text = status
                    .unwrap_or_else(|| t("login-connecting-other-device").into())
                    .into();
            }
        }
        waiting
    }

    /// While the user looks for the email of the server, and opens the link
    /// in it.
    fn wait_for_email(&self, address: &str, palette: &Palette) -> Waiting {
        let app = app_name();
        let (text, no_email) = if self.form == Form::Register {
            (
                tr!("login-server-sent-email-open", address = address, app = app),
                t("login-no-email-look-among"),
            )
        } else {
            (
                tr!(
                    "login-account-address-server-sent",
                    address = address,
                    app = app
                ),
                t("login-no-email-look-among-spam"),
            )
        };
        Waiting {
            id: "login-email-wait",
            title: t("login-check-email"),
            text: text.into(),
            body: vec![remark(no_email, palette)],
            cancel: "login-email-cancel",
            button: None,
        }
    }

    /// While the user does what `text` says on the homeserver's page in the
    /// browser.
    fn wait_for_browser(
        &self,
        url: String,
        text: SharedString,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> Waiting {
        let shown = selectable("login-url", url.clone())
            .t_meta()
            .text_color(palette.muted_foreground)
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap();
        let again = button(
            "login-browser-open",
            t("login-open-page-again"),
            ButtonKind::Primary,
            palette,
            cx.listener(move |this, _, _, cx| this.hooks.open_url(&url, cx)),
        );
        Waiting {
            id: "login-browser-wait",
            title: browser_sign_in::wait_title(),
            text,
            body: vec![shown.into_any_element()],
            cancel: "login-browser-cancel",
            button: Some(wide(again)),
        }
    }

    /// While the user approves this device on another one: the page to
    /// open there, the code to enter, and a QR code that leads to both.
    fn wait_for_code(&self, code: SignInCode, palette: &Palette, cx: &Context<Self>) -> Waiting {
        let mono = gpui_base::Theme::global(cx).tokens.typography.mono.clone();
        let url = code.url.clone();
        let here = button(
            "login-code-open",
            t("login-open-it-here"),
            ButtonKind::Outline,
            palette,
            cx.listener(move |this, _, _, cx| this.hooks.open_url(&url, cx)),
        );
        let mut body = vec![
            selectable("login-code-url", code.url)
                .t_small()
                .font_weight(FontWeight::MEDIUM)
                .text_color(palette.brand)
                .into_any_element(),
            selectable("login-code", code.code)
                .py_3()
                .rounded(px(8.))
                .bg(palette.muted)
                .flex()
                .justify_center()
                .font_family(mono)
                .t_code()
                .font_weight(FontWeight::SEMIBOLD)
                .into_any_element(),
        ];
        if let Some((width, modules)) = code.qr {
            let scan = t("login-scan-other-devices-camera");
            body.push(remark(scan, palette));
            body.push(crate::security::qr_code(width, modules));
        }
        Waiting {
            id: "login-code-wait",
            title: t("login-sign-another-device"),
            text: tr!("login-phone-computer-open-page", app = app_name()).into(),
            body,
            cancel: "login-code-cancel",
            button: Some(wide(here)),
        }
    }
}
