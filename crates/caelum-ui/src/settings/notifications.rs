// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! What notifies the user, and how messages arrive while the app is closed.

use caelum_core::{AccountCommand, Alert, NotifyAbout, NotifyDefaults, NotifyLevel, NotifyRule};
use gpui::prelude::FluentBuilder as _;
use gpui::{Context, ParentElement as _, Styled as _, Window, div};

use super::{SettingsPanel, row_of_choices};
use crate::app_name;
use crate::i18n::{t, tr};
use crate::icons::{Icon, icon};
use crate::layout::{chip_row, row_gap};
use crate::motion::HoverFadeExt as _;
use crate::theme::{Palette, Type as _, space};
use crate::widgets::{ButtonKind, button, icon_button, switch, text_field};
use crate::zoom::px;

/// What of someone's messages can notify, apart from the rest.
pub(crate) fn person_levels() -> [(NotifyLevel, &'static str); 2] {
    [
        (NotifyLevel::All, t("notify-all")),
        (NotifyLevel::Mentions, t("notify-mentions")),
    ]
}

/// How messages arrive while the app is closed, unless it stays connected.
fn closed_meaning(state: &crate::BackgroundState, app: &str) -> String {
    match &state.push_app {
        Some(name) if state.push => tr!("notify-wakes-new-messages", name = name, app = app),
        _ if state.push => tr!("notify-push-service-wakes-new", app = app),
        _ => tr!("notify-messages-arrive-while-open", app = app),
    }
}

impl SettingsPanel {
    pub(super) fn add_keyword(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let keyword = self.keyword.read(cx).value().trim().to_owned();
        if keyword.is_empty() {
            return;
        }
        self.send(AccountCommand::SetKeyword { keyword, on: true }, cx);
        self.keyword
            .update(cx, |input, cx| input.set_value("", window, cx));
    }

    /// Has every message of the person typed notify the user.
    pub(super) fn add_person(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let user = self.person.read(cx).value().trim().to_owned();
        if user.is_empty() {
            return;
        }
        let level = NotifyLevel::All;
        self.send(AccountCommand::SetPersonLevel { user, level }, cx);
        self.person
            .update(cx, |input, cx| input.set_value("", window, cx));
    }

    #[cfg(test)]
    pub fn try_person(&mut self, user: &str, window: &mut Window, cx: &mut Context<Self>) {
        let user = user.to_owned();
        self.person
            .update(cx, |input, cx| input.set_value(user, window, cx));
        self.add_person(window, cx);
    }

    #[cfg(test)]
    pub fn try_keyword(&mut self, keyword: &str, window: &mut Window, cx: &mut Context<Self>) {
        let keyword = keyword.to_owned();
        self.keyword
            .update(cx, |input, cx| input.set_value(keyword, window, cx));
        self.add_keyword(window, cx);
    }

    /// What notifies where a chat has no setting of its own, and the words
    /// that always do.
    pub(super) fn render_notifications(
        &self,
        defaults: &NotifyDefaults,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let label = |text: &'static str| {
            div()
                .t_small()
                .text_color(palette.muted_foreground)
                .child(text)
        };
        let mut section = div().flex().flex_col().gap_4();
        let all = self.render_switch(
            "notify-me",
            t("notify-notify"),
            match defaults.all_off {
                false => t("notify-set-below-chat"),
                true => t("notify-none-accounts-apps-notifies"),
            },
            !defaults.all_off,
            palette,
            cx,
            |this, on, cx| this.send(AccountCommand::SetAllNotificationsOff(!on), cx),
        );
        section = section.child(all);
        if defaults.all_off {
            return section;
        }
        for (direct, title, chosen) in [
            (true, t("notify-chats-person"), defaults.direct),
            (false, t("list-rooms"), defaults.groups),
        ] {
            let mut list = crate::widgets::radio_list();
            for (level, name, meaning) in [
                (NotifyLevel::All, t("notify-all"), t("every-new-message")),
                (
                    NotifyLevel::Mentions,
                    t("notify-mentions"),
                    t("messages-mention-keywords"),
                ),
            ] {
                let on = chosen == Some(level);
                list = list.child(
                    crate::widgets::radio_row(
                        gpui::ElementId::Name(format!("notify-{direct}-{name}").into()),
                        name,
                        meaning,
                        on,
                        palette,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !on {
                            this.send(AccountCommand::SetNotifyDefault { direct, level }, cx);
                        }
                    })),
                );
            }
            section = section.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(label(title))
                    .child(list),
            );
        }
        let alerts = defaults
            .alerts
            .iter()
            .map(|(about, alert)| self.render_alert(*about, *alert, palette, cx));
        if !defaults.alerts.is_empty() {
            section = section.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(row_gap(space::CHIP, 4.))
                    .child(label(t("notify-how-they-notify")))
                    .children(alerts),
            );
        }
        let keywords = defaults.keywords.iter().map(|keyword| {
            let word = keyword.clone();
            crate::widgets::Button::new(gpui::ElementId::Name(format!("keyword-{keyword}").into()))
                .accessibility_label(tr!("notify-remove-keyword", keyword = keyword))
                .flex()
                .items_center()
                .gap_1()
                .max_w_full()
                .pl_3()
                .pr_2()
                .rounded_full()
                .cursor_pointer()
                .hover_fade(palette.muted, palette.fill_hover)
                .tap_height(space::CHIP)
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .t_small()
                        .text_color(palette.foreground)
                        .child(keyword.clone()),
                )
                .child(icon(Icon::X, 14., palette.muted_foreground))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let keyword = word.clone();
                    this.send(AccountCommand::SetKeyword { keyword, on: false }, cx);
                }))
        });
        section
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap_2()
                    .child(div().flex_1().min_w_0().child(text_field(
                        "keyword",
                        t("notify-keywords-notify"),
                        &self.keyword,
                        palette,
                        window,
                        cx,
                    )))
                    .child(
                        button(
                            "keyword-submit",
                            t("add"),
                            ButtonKind::Secondary,
                            palette,
                            cx.listener(|this, _, window, cx| this.add_keyword(window, cx)),
                        )
                        .min_w(px(crate::widgets::FIELD_ACTION_WIDTH)),
                    ),
            )
            .when(!defaults.keywords.is_empty(), |d| {
                d.child(chip_row().children(keywords))
            })
            .child(self.render_people(&defaults.people, palette, window, cx))
            .when(!defaults.others.is_empty(), |d| {
                let rules = defaults.others.iter();
                let rules = rules.map(|rule| self.render_rule(rule, palette, cx));
                d.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(label(t("notify-rules-other-apps")))
                        .children(rules),
                )
            })
    }

    /// The people whose messages notify otherwise than the rest, and a field
    /// to add to them.
    fn render_people(
        &self,
        people: &[(String, NotifyLevel)],
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let rows = people.iter().map(|(user, level)| {
            let choices = person_levels().map(|(value, name)| {
                let (on, user) = (value == *level, user.clone());
                crate::app::choice_chip(format!("person-{user}-{value:?}"), name, None, on, palette)
                    .accessibility_label(format!("{user}: {name}"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let (user, level) = (user.clone(), value);
                        this.send(AccountCommand::SetPersonLevel { user, level }, cx);
                    }))
            });
            let gone = user.clone();
            let choices = div()
                .flex()
                .items_center()
                .gap_2()
                .children(choices)
                .child(icon_button(
                    gpui::ElementId::Name(format!("person-remove-{user}").into()),
                    Icon::X,
                    t("notify-others"),
                    palette,
                    cx.listener(move |this, _, _, cx| {
                        let (user, level) = (gone.clone(), NotifyLevel::Default);
                        this.send(AccountCommand::SetPersonLevel { user, level }, cx);
                    }),
                ));
            row_of_choices(user.clone(), choices, palette)
        });
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap_2()
                    .child(div().flex_1().min_w_0().child(text_field(
                        "person",
                        t("notify-people-setting-own"),
                        &self.person,
                        palette,
                        window,
                        cx,
                    )))
                    .child(
                        button(
                            "person-submit",
                            t("add"),
                            ButtonKind::Secondary,
                            palette,
                            cx.listener(|this, _, window, cx| this.add_person(window, cx)),
                        )
                        .min_w(px(crate::widgets::FIELD_ACTION_WIDTH)),
                    ),
            )
            .children(rows)
    }

    /// A rule that another app made: what it does, and whether it is on.
    fn render_rule(&self, rule: &NotifyRule, palette: &Palette, cx: &Context<Self>) -> gpui::Div {
        let (id, gone, on) = (rule.id.clone(), rule.id.clone(), rule.on);
        let name = &rule.name;
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .t_body()
                            .text_color(palette.foreground)
                            .child(name.clone()),
                    )
                    .child(
                        div()
                            .t_small()
                            .text_color(palette.muted_foreground)
                            .child(rule.meaning.clone()),
                    ),
            )
            .child(
                switch(format!("rule-{id}"), name.clone(), on, palette).on_click(cx.listener(
                    move |this, _, _, cx| {
                        let (id, on) = (id.clone(), Some(!on));
                        this.send(AccountCommand::ChangeRule { id, on }, cx);
                    },
                )),
            )
            .child(icon_button(
                gpui::ElementId::Name(format!("rule-remove-{gone}").into()),
                Icon::X,
                t("notify-remove-rule"),
                palette,
                cx.listener(move |this, _, _, cx| {
                    let (id, on) = (gone.clone(), None);
                    this.send(AccountCommand::ChangeRule { id, on }, cx);
                }),
            ))
    }

    /// Whether one kind of message notifies, makes a sound, and counts as a
    /// mention.
    fn render_alert(
        &self,
        about: NotifyAbout,
        alert: Alert,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let name = match about {
            NotifyAbout::Direct => t("notify-chats-person"),
            NotifyAbout::Groups => t("list-rooms"),
            NotifyAbout::Mention => t("notify-mentions-of-you"),
            NotifyAbout::RoomMention => t("notify-mentions-everyone"),
            NotifyAbout::Keyword => t("notify-keywords"),
            NotifyAbout::Invite => t("part-invitations"),
            NotifyAbout::Call => t("notify-calls"),
            NotifyAbout::Bot => t("notify-messages-bots"),
        };
        let choice = |label: &'static str, on: bool, changed: Alert| {
            crate::app::choice_chip(format!("alert-{about:?}-{label}"), label, None, on, palette)
                .accessibility_label(match on {
                    true => tr!("alert-on", name = name, label = label),
                    false => tr!("alert-off", name = name, label = label),
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    let alert = changed;
                    this.send(AccountCommand::SetAlert { about, alert }, cx);
                }))
        };
        let on = Alert {
            on: !alert.on,
            ..alert
        };
        let sound = Alert {
            sound: !alert.sound,
            ..alert
        };
        let highlight = Alert {
            highlight: !alert.highlight,
            ..alert
        };
        let choices = div()
            .flex()
            .gap_2()
            .when(about.can_turn_off(), |d| {
                d.child(choice(t("notify-alert"), alert.on, on))
            })
            .when(alert.on && about != NotifyAbout::Bot, |d| {
                d.child(choice(t("notify-sound"), alert.sound, sound))
                    .child(choice(t("notify-highlight"), alert.highlight, highlight))
            });
        row_of_choices(name, choices, palette)
    }

    /// What Caelum does without its window, on the desktop.
    pub(super) fn render_running(
        &self,
        state: crate::RunningState,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let app = app_name();
        let keeps = match state.icon {
            true => t("notify-messages-keep-arriving-icon").to_owned(),
            false => tr!("notify-messages-keep-arriving-starting", app = app),
        };
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.render_switch(
                "run-on",
                t("notify-keep-running-close-window"),
                keeps,
                state.after_close,
                palette,
                cx,
                |this, on, cx| this.set_running(|running| (running.set_after_close)(on), cx),
            ))
            .child(self.render_switch(
                "run-at-login",
                tr!("notify-start-sign-computer", app = app),
                match state.after_close {
                    true => t("notify-starts-without-window"),
                    false => t("notify-opens-window"),
                },
                state.at_login,
                palette,
                cx,
                |this, on, cx| this.set_running(|running| (running.set_at_login)(on), cx),
            ))
            .child(
                div()
                    .t_meta()
                    .text_color(palette.muted_foreground)
                    .child(t("notify-goes-accounts-computer")),
            )
    }

    fn set_running(
        &mut self,
        set: impl FnOnce(&crate::RunningHooks) -> Result<(), String>,
        cx: &mut Context<Self>,
    ) {
        let Some(running) = &self.hooks.running else {
            return;
        };
        let set = set(running);
        crate::set_runs_on((running.state)().after_close, cx);
        if let Err(e) = set {
            self.chat.update(cx, |chat, cx| {
                chat.error = Some(tr!("notify-could-not-change", error = e.to_string()));
                cx.notify();
            });
        }
        cx.notify();
    }

    pub(super) fn render_background(
        &self,
        state: crate::BackgroundState,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let app = app_name();
        let list = self.render_switch(
            "stay-connected",
            t("stay-connected"),
            tr!("notify-messages-arrive-while-closed", app = app),
            state.stay_connected,
            palette,
            cx,
            |this, on, cx| this.hooks.clone().stay_connected(on, &this.chat, cx),
        );
        let now = (!state.stay_connected).then(|| format!("{}.", closed_meaning(&state, app)));
        let goes_for = match state.push {
            true => t("notify-goes-accounts-device").to_owned(),
            false => tr!("notify-goes-accounts-device-save", app = app),
        };
        let note = now
            .into_iter()
            .chain([goes_for])
            .collect::<Vec<_>>()
            .join(" ");
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(list)
            .child(
                div()
                    .t_meta()
                    .text_color(palette.muted_foreground)
                    .child(note),
            )
            .when(state.stay_connected && !state.unrestricted, |d| {
                d.child(
                    div()
                        .t_small()
                        .text_color(palette.foreground)
                        .child(tr!("notify-android-limits-background-delay", app = app)),
                )
                .child(div().flex().child(button(
                    "background-unrestricted",
                    t("notify-lift-limits"),
                    ButtonKind::Secondary,
                    palette,
                    cx.listener(|this, _, _, _| {
                        if let Some(background) = &this.hooks.background {
                            (background.ask_unrestricted)();
                        }
                    }),
                )))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::closed_meaning;

    #[test]
    fn the_push_app_is_named() {
        let mut state = crate::BackgroundState::default();
        assert!(closed_meaning(&state, "Anemo").starts_with("Messages arrive only"));
        state.push = true;
        assert!(closed_meaning(&state, "Anemo").starts_with("Your push service wakes"));
        state.push_app = Some("Cheogram".into());
        assert_eq!(
            closed_meaning(&state, "Anemo"),
            "Cheogram wakes Anemo for new messages"
        );
    }
}
