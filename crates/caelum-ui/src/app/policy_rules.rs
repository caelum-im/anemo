// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! What a moderation policy list bans, in the settings of its room, where
//! those who may add rules and take them back.

use caelum_core::PolicyRule;
use gpui::{Context, ParentElement as _, Styled as _, Window, div, prelude::FluentBuilder as _};

use super::CaelumApp;
use super::rooms::field_row;
use crate::icons::Icon;
use crate::pages::section;
use crate::theme::{Palette, Type as _};
use crate::widgets::{icon_button_in, selectable, text_field};

/// How many rules show at once: a list can have thousands.
const SHOWN: usize = 50;

impl CaelumApp {
    /// Adds the rule typed to the list.
    pub(super) fn add_policy_rule(&mut self, cx: &mut Context<Self>) {
        let text = |field: &gpui::Entity<gpui_base::input::InputState>| {
            field.read(cx).value().trim().to_owned()
        };
        let rule = PolicyRule {
            entity: text(&self.rooms.rule_entity),
            reason: text(&self.rooms.rule_reason),
        };
        if !rule.entity.is_empty() {
            self.chat
                .update(cx, |chat, cx| chat.add_policy_rule(rule, cx));
        }
    }

    /// Empties the fields once the rule typed is in the list.
    pub(super) fn follow_policy_rules(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let added = self.chat.update(cx, |chat, _| {
            let page = chat.pages.policy_rules.as_mut();
            page.is_some_and(|page| !page.changing && std::mem::take(&mut page.added))
        });
        if added {
            for field in [&self.rooms.rule_entity, &self.rooms.rule_reason] {
                field.update(cx, |field, cx| field.set_value("", window, cx));
            }
        }
    }

    pub(super) fn render_policy_rules(
        &self,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> Vec<gpui::Div> {
        let Some(page) = &self.chat.read(cx).pages.policy_rules else {
            return Vec::new();
        };
        let note = |text: String| {
            div()
                .t_small()
                .text_color(palette.muted_foreground)
                .child(text)
        };
        let error = page
            .error
            .clone()
            .map(|error| div().t_small().text_color(palette.destructive).child(error));
        let banned = section("Who and what it bans", palette);
        let Some(rules) = &page.rules else {
            let waiting = error.is_none().then(|| note("Loading…".into()));
            return vec![banned.children(error).children(waiting)];
        };
        let mut sections = Vec::new();
        let mut error = error;
        if rules.can_change {
            let about = "People, by an address such as @spammer:example.org, servers and rooms. * \
                         stands for any text, so *.example.org is every server under example.org.";
            sections.push(
                section("New rule", palette)
                    .child(note(about.into()))
                    .child(text_field(
                        "rule-entity",
                        "Person, server or room",
                        &self.rooms.rule_entity,
                        palette,
                        window,
                        cx,
                    ))
                    .child(field_row(
                        "rule-reason",
                        "Reason",
                        &self.rooms.rule_reason,
                        if page.changing { "Saving…" } else { "Ban" },
                        palette,
                        window,
                        cx,
                        |this, _, cx| this.add_policy_rule(cx),
                    ))
                    .children(error.take()),
            );
        }
        // What is typed above also finds what is there about it.
        let typed = self
            .rooms
            .rule_entity
            .read(cx)
            .value()
            .trim()
            .to_lowercase();
        let fits = |rule: &&PolicyRule| rule.entity.to_lowercase().contains(&typed);
        let mut fitting: Vec<&PolicyRule> = rules.rules.iter().filter(fits).collect();
        if fitting.is_empty() {
            fitting = rules.rules.iter().collect();
        }
        let more = fitting.len().saturating_sub(SHOWN);
        let rows = fitting.into_iter().take(SHOWN).map(|rule| {
            let entity = rule.entity.clone();
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(
                            selectable(
                                gpui::ElementId::Name(format!("rule-{entity}").into()),
                                entity.clone(),
                            )
                            .t_small()
                            .text_color(palette.foreground),
                        )
                        .when(!rule.reason.is_empty(), |d| {
                            d.child(
                                div()
                                    .t_meta()
                                    .text_color(palette.muted_foreground)
                                    .child(rule.reason.clone()),
                            )
                        }),
                )
                .when(rules.can_change, |d| {
                    d.child(icon_button_in(
                        gpui::ElementId::Name(format!("rule-remove-{entity}").into()),
                        Icon::X,
                        14.,
                        palette.muted_foreground,
                        "Take the rule back",
                        palette,
                        cx.listener(move |this, _, _, cx| {
                            let entity = entity.clone();
                            this.chat
                                .update(cx, |chat, cx| chat.remove_policy_rule(entity, cx));
                        }),
                    ))
                })
        });
        sections.push(
            banned
                .children(error)
                .when(rules.rules.is_empty(), |d| {
                    d.child(note("Nobody and nothing so far.".into()))
                })
                .children(rows)
                .when(more > 0, |d| {
                    let find = match rules.can_change {
                        true => " Type an address above to find it.",
                        false => "",
                    };
                    d.child(note(format!("And {more} more.{find}")))
                }),
        );
        sections
    }
}
