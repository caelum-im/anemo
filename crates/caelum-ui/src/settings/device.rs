// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! The app on this device, whichever the account.

use caelum_core::AccountCommand;
use gpui::prelude::FluentBuilder as _;
use gpui::{Context, ParentElement as _, Styled as _, Window, div};

use super::{Page, SettingsPanel};
use crate::app_name;
use crate::i18n::{Language, t, tr};
use crate::icons::{Icon, icon};
use crate::layout::{Edge as _, chip_row, target_size};
use crate::motion::{HoverFade, HoverFadeExt as _};
use crate::state::Account;
use crate::theme::{Accent, Look, Palette, ThemeChoice, Type as _, space};
use crate::widgets::{Button, ButtonKind, button, icon_button, text_field};
use crate::zoom::px;

/// The colors to tell accounts apart by, but for the first, which shows the
/// account's picture.
fn account_colors() -> [(&'static str, Option<u32>); 6] {
    [
        (t("avatar-picture"), None),
        (t("color-teal"), Some(0x117480)),
        (t("color-blue"), Some(0x3963bb)),
        (t("color-violet"), Some(0x8250b8)),
        (t("color-rose"), Some(0xb33b66)),
        (t("color-orange"), Some(0xac501a)),
    ]
}

/// How large one of those is to see.
const SWATCH: f32 = 28.;

/// The flag that stands for a language. In Twemoji whichever emojis the user
/// prefers, as Windows has no flags.
fn flag(language: Language, cx: &Context<SettingsPanel>) -> gpui::Div {
    div()
        .flex()
        .flex_none()
        .justify_center()
        .w(px(28.))
        .t_heading()
        .font(gpui::Font {
            fallbacks: Some(crate::emoji_fonts::twemoji()),
            ..crate::theme::ui_font(cx)
        })
        .child(language.flag())
}

/// A language to choose: its flag, its name in itself and in English, and a
/// dot, with a line above that starts where the names do.
fn language_row(
    id: String,
    language: Language,
    on: bool,
    line: bool,
    palette: &Palette,
    cx: &Context<SettingsPanel>,
) -> HoverFade<gpui_base::Button> {
    let (native, english) = (language.native_name(), language.name());
    Button::new(gpui::ElementId::Name(id.into()))
        .accessibility_label(format!("{native}: {english}"))
        .role(gpui::Role::RadioButton)
        .selected(on)
        .flex()
        .items_center()
        .justify_start()
        .gap_3()
        .w_full()
        .px_2()
        .rounded(px(8.))
        .cursor_pointer()
        .child(flag(language, cx))
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap_3()
                .py_2()
                .when(line, |d| d.border_t_1().border_color(palette.border))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(div().t_body().text_color(palette.foreground).child(native))
                        .child(
                            div()
                                .t_meta()
                                .text_color(palette.muted_foreground)
                                .child(english),
                        ),
                )
                .child(crate::widgets::radio_dot(on, palette)),
        )
        .hover_fade(gpui::transparent_black(), palette.accent)
}

/// A color to choose: a dot of it, checked while it is the one, or else with
/// `glyph` in it, if any.
fn swatch(
    id: String,
    label: impl Into<gpui::SharedString>,
    fill: gpui::Hsla,
    glyph: Option<Icon>,
    selected: bool,
) -> gpui_base::Button {
    let glyph = if selected { Some(Icon::Check) } else { glyph };
    Button::new(gpui::ElementId::Name(id.into()))
        .accessibility_label(label)
        .role(gpui::Role::RadioButton)
        .selected(selected)
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .size(px(space::TOUCH))
        .cursor_pointer()
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(SWATCH))
                .bg(fill)
                .rounded_full()
                .children(glyph.map(|glyph| {
                    let ink = crate::theme::contrasting_ink(fill);
                    icon(glyph, 16., ink)
                })),
        )
}

/// Swatches beside each other, each smaller than what a finger reaches.
fn swatches() -> gpui::Div {
    div()
        .flex()
        .flex_wrap()
        .icon_flush(px(space::TOUCH), SWATCH)
}

impl SettingsPanel {
    /// Locks the accounts with the passphrase typed, or with `on` false
    /// stops locking them.
    pub(super) fn set_passphrase(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        let storage = self.chat.read(cx).storage().clone();
        let locked = storage.has_passphrase();
        let [current, new, repeat] = [0, 1, 2].map(|n| self.lock[n].read(cx).value().to_string());
        let problem = if on && new.chars().count() < 8 {
            Some("Choose a passphrase of at least 8 characters.")
        } else if on && new != repeat {
            Some("The new passphrases do not match.")
        } else {
            None
        };
        self.lock_result = Some(match problem {
            Some(problem) => (problem.to_owned(), true),
            None => {
                let current = locked.then_some(current.as_str());
                match storage.set_passphrase(current, on.then_some(new.as_str())) {
                    Ok(true) => {
                        for input in &self.lock {
                            input.update(cx, |input, cx| input.set_value("", window, cx));
                        }
                        if let Some(changed) = &self.hooks.passphrase_changed {
                            changed();
                        }
                        let text = if on {
                            format!(
                                "{} asks for the passphrase the next time it opens.",
                                app_name()
                            )
                        } else {
                            format!("{} opens without a passphrase.", app_name())
                        };
                        (text, false)
                    }
                    Ok(false) => ("That is not the current passphrase.".to_owned(), true),
                    Err(e) => (format!("The passphrase is not changed: {e:#}"), true),
                }
            }
        });
        cx.notify();
    }

    /// Types into the passphrase fields and submits them.
    #[cfg(test)]
    pub fn try_passphrase(
        &mut self,
        on: bool,
        fields: [&str; 3],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<String, String> {
        for (input, text) in self.lock.iter().zip(fields) {
            input.update(cx, |input, cx| input.set_value(text.to_owned(), window, cx));
        }
        self.set_passphrase(on, window, cx);
        let (text, wrong) = self.lock_result.clone().unwrap();
        if wrong { Err(text) } else { Ok(text) }
    }

    /// The passphrase that locks the accounts in the browser.
    pub(super) fn render_lock(
        &self,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let locked = self.chat.read(cx).storage().has_passphrase();
        let mut column = div().flex().flex_col().gap_3().child(
            div()
                .t_small()
                .text_color(palette.muted_foreground)
                .child(if locked {
                    format!(
                        "{} asks for your passphrase each time it opens here. If you forget it, \
                         you have to sign in to all your accounts again.",
                        app_name()
                    )
                } else {
                    format!(
                        "This browser keeps your passwords, sign-ins and encryption keys where \
                         others who use its profile can read them. With a passphrase they are \
                         encrypted, and {} asks for it each time it opens. It goes for all your \
                         accounts here.",
                        app_name()
                    )
                }),
        );
        let fields = [
            ("lock-current", "Current passphrase"),
            ("lock-new", "New passphrase"),
            ("lock-repeat", "New passphrase again"),
        ];
        for ((id, label), input) in fields.into_iter().zip(&self.lock).skip(!locked as usize) {
            column = column.child(text_field(id, label, input, palette, window, cx));
        }
        if let Some((text, wrong)) = &self.lock_result {
            let color = if *wrong {
                palette.destructive
            } else {
                palette.brand
            };
            column = column.child(div().t_small().text_color(color).child(text.clone()));
        }
        column.child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(button(
                    "lock-set",
                    if locked {
                        "Change passphrase"
                    } else {
                        "Set passphrase"
                    },
                    ButtonKind::Secondary,
                    palette,
                    cx.listener(|this, _, window, cx| this.set_passphrase(true, window, cx)),
                ))
                .when(locked, |d| {
                    d.child(button(
                        "lock-off",
                        "Turn off",
                        ButtonKind::Outline,
                        palette,
                        cx.listener(|this, _, window, cx| this.set_passphrase(false, window, cx)),
                    ))
                }),
        )
    }

    /// How far back messages can be searched on this device.
    pub(super) fn render_search_depth(
        &self,
        account: &Account,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui::Div {
        self.render_switch(
            "loads-history",
            "Load all older messages",
            "In the background, for searches to find them. This can take days, and uses data and \
             space on this device. Otherwise, those from before the last three months are loaded \
             when you ask for them in a search.",
            account.loads_history,
            palette,
            cx,
            |this, on, cx| this.send(AccountCommand::SetLoadsHistory(on), cx),
        )
    }

    pub(super) fn render_theme(&self, palette: &Palette, cx: &Context<Self>) -> gpui::Div {
        let look = self.chat.read(cx).look();
        let themes = self.render_choice(
            "settings-theme",
            &[
                (ThemeChoice::System, t("theme-system")),
                (ThemeChoice::Light, t("theme-light")),
                (ThemeChoice::Dark, t("theme-dark")),
            ],
            look.theme,
            palette,
            cx,
            |this, theme, cx| this.change_look(|look| look.theme = theme, cx),
        );
        let contrast = self.render_switch(
            "high-contrast",
            t("theme-contrast"),
            t("theme-contrast-about"),
            look.high_contrast,
            palette,
            cx,
            |this, on, cx| this.change_look(|look| look.high_contrast = on, cx),
        );
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(themes)
            .child(contrast)
    }

    fn change_look(&mut self, change: impl FnOnce(&mut Look), cx: &mut Context<Self>) {
        self.chat.update(cx, |chat, cx| {
            let mut look = chat.look();
            change(&mut look);
            chat.set_look(look, cx);
        });
        cx.notify();
    }

    /// The color of buttons, links and what is active.
    pub(super) fn render_accent(&self, cx: &Context<Self>) -> gpui::Div {
        let chosen = self.chat.read(cx).look().accent;
        swatches().children(Accent::ALL.map(|accent| {
            let name = match accent {
                Accent::App => t("color-teal"),
                Accent::Blue => t("color-blue"),
                Accent::Violet => t("color-violet"),
                Accent::Rose => t("color-rose"),
                Accent::Orange => t("color-orange"),
                Accent::Green => t("color-green"),
            };
            let id = format!("accent-{accent:?}");
            let swatch = swatch(id, name, accent.shown(cx), None, accent == chosen).on_click(
                cx.listener(move |this, _, _, cx| {
                    this.change_look(|look| look.accent = accent, cx);
                }),
            );
            crate::widgets::with_tooltip(swatch, name)
        }))
    }

    pub(super) fn render_density(&self, palette: &Palette, cx: &Context<Self>) -> gpui::Div {
        self.render_choice(
            "settings-density",
            &[(false, t("messages-roomy")), (true, t("messages-compact"))],
            self.chat.read(cx).compact(),
            palette,
            cx,
            |this, compact, cx| {
                this.chat.update(cx, |chat, cx| {
                    if chat.compact() != compact {
                        chat.toggle_compact(cx);
                    }
                })
            },
        )
    }

    /// What the list says of each conversation.
    pub(super) fn render_list_style(&self, palette: &Palette, cx: &Context<Self>) -> gpui::Div {
        self.render_choice(
            "settings-list",
            &[(false, t("list-names")), (true, t("list-pictures"))],
            self.chat.read(cx).detailed_list(),
            palette,
            cx,
            |this, on, cx| {
                this.chat
                    .update(cx, |chat, cx| chat.set_detailed_list(on, cx))
            },
        )
    }

    /// The language the app speaks, which leads to the others.
    pub(super) fn render_language(&self, palette: &Palette, cx: &Context<Self>) -> gpui::Div {
        let chosen = self.chat.read(cx).language();
        let name = chosen.native_name();
        div().child(
            Button::new("settings-language")
                .accessibility_label(format!("{}: {name}", t("part-language")))
                .flex()
                .items_center()
                .justify_start()
                .gap_3()
                .w_full()
                .h(target_size(space::FIELD))
                .px_3()
                .rounded(px(8.))
                .border_1()
                .border_color(palette.border_control)
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.show(Some(Page::Language), cx)))
                .child(flag(chosen, cx))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .t_body()
                        .text_color(palette.foreground)
                        .child(name),
                )
                .child(icon(Icon::ChevronRight, 16., palette.faint))
                .hover_fade(gpui::transparent_black(), palette.fill_hover),
        )
    }

    /// The languages to choose from, for the app and for translations.
    pub(super) fn render_languages(&self, palette: &Palette, cx: &Context<Self>) -> gpui::Div {
        let chosen = self.chat.read(cx).language();
        let rows = Language::ALL.iter().enumerate().map(|(ix, &language)| {
            let on = language == chosen;
            let id = format!("language-{}", language.code());
            language_row(id, language, on, ix > 0, palette, cx).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.chat
                        .update(cx, |chat, cx| chat.set_language(language, cx));
                    cx.notify();
                },
            ))
        });
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .t_small()
                    .text_color(palette.muted_foreground)
                    .child(t("language-about")),
            )
            .child(crate::widgets::radio_list().children(rows))
    }

    pub(super) fn render_clock(&self, palette: &Palette, cx: &Context<Self>) -> gpui::Div {
        self.render_choice(
            "settings-clock",
            &[(false, t("clock-24")), (true, t("clock-12"))],
            self.chat.read(cx).twelve_hours(),
            palette,
            cx,
            |this, on, cx| {
                this.chat
                    .update(cx, |chat, cx| chat.set_twelve_hours(on, cx))
            },
        )
    }

    /// Whose pictures emojis are.
    pub(super) fn render_emojis(&self, palette: &Palette, cx: &Context<Self>) -> gpui::Div {
        self.render_choice(
            "settings-emojis",
            &[(false, t("emojis-twemoji")), (true, t("emojis-system"))],
            self.chat.read(cx).system_emojis(),
            palette,
            cx,
            |this, on, cx| {
                this.chat
                    .update(cx, |chat, cx| chat.set_system_emojis(on, cx))
            },
        )
    }

    /// How large everything is, with the steps the zoom shortcuts take.
    pub(super) fn render_size(&self, palette: &Palette, cx: &Context<Self>) -> gpui::Div {
        let step = |id: &'static str, glyph: Icon, label: &'static str, step: i32| {
            icon_button(
                id,
                glyph,
                label,
                palette,
                cx.listener(move |this, _, _, cx| crate::zoom::change(step, &this.chat, cx)),
            )
            .colors(palette.muted, palette.fill_selected)
        };
        let factor = crate::zoom::factor();
        chip_row()
            .items_center()
            .child(step("settings-smaller", Icon::Minus, t("size-smaller"), -1))
            .child(
                div()
                    .w(px(48.))
                    .text_center()
                    .t_small()
                    .text_color(palette.foreground)
                    .child(format!("{:.0}%", factor * 100.)),
            )
            .child(step("settings-larger", Icon::Plus, t("size-larger"), 1))
            .when(factor != 1., |d| {
                d.child(button(
                    "settings-size-reset",
                    t("size-reset"),
                    ButtonKind::Ghost,
                    palette,
                    cx.listener(|this, _, _, cx| crate::zoom::change(0, &this.chat, cx)),
                ))
            })
    }

    /// The color that tells the account from the user's others here, in
    /// place of its picture.
    pub(super) fn render_color(
        &self,
        account: &Account,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let chosen = self.chat.read(cx).account_color(&account.id);
        let colors = account_colors().into_iter().enumerate();
        let colors = colors.map(|(ix, (name, fill))| {
            let id = account.id.clone();
            let bg = fill.map_or(palette.muted, |rgb| gpui::rgb(rgb).into());
            let label = tr!("avatar-choose", color = name);
            let selected = chosen == fill;
            let glyph = fill.is_none().then_some(Icon::X);
            let id_of = format!("avatar-{ix}");
            let swatch = swatch(id_of, label.clone(), bg, glyph, selected).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.chat
                        .update(cx, |chat, cx| chat.set_account_color(id.clone(), fill, cx));
                },
            ));
            crate::widgets::with_tooltip(swatch, label)
        });
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .t_small()
                    .text_color(palette.muted_foreground)
                    .child(t("avatar-about")),
            )
            .child(swatches().children(colors))
    }
}
