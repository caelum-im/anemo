// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Those whom the user's lists ban, in the rooms the user looks after: whom
//! to ban there, and whom to leave alone.

use caelum_core::{AccountCommand, ListedPeople, ListedPerson};
use gpui::prelude::*;
use gpui::{AnyElement, Context, div};

use super::{SettingsPanel, answers};
use crate::theme::{Palette, Type as _};
use crate::widgets::{ButtonKind, button, radio_list, switch_row};

/// How many show at a time. The next follow once these are decided on.
const SHOWN: usize = 20;

/// How many rooms are named before the others are counted.
const NAMED: usize = 3;

fn name(person: &ListedPerson) -> &str {
    person.name.as_deref().unwrap_or(&person.user)
}

/// The rooms someone is in, as "Square, Garden and 2 more rooms".
fn rooms(person: &ListedPerson) -> String {
    let names = |rooms: &[(caelum_core::ConversationId, String)]| {
        let names: Vec<_> = rooms.iter().map(|(_, name)| name.as_str()).collect();
        names.join(", ")
    };
    match person.rooms.as_slice() {
        [all @ .., (_, last)] if (1..NAMED).contains(&all.len()) => {
            format!("{} and {last}", names(all))
        }
        all if all.len() <= NAMED => names(all),
        all => {
            let more = all.len() - NAMED;
            let word = if more == 1 { "room" } else { "rooms" };
            format!("{} and {more} more {word}", names(&all[..NAMED]))
        }
    }
}

/// What the user is asked before these people are banned.
fn question(people: &[ListedPerson]) -> String {
    let whom = match people {
        [person] => format!("Ban {} from {}?", name(person), rooms(person)),
        people => format!(
            "Ban {} people from the rooms of yours they are in?",
            people.len()
        ),
    };
    let reasons = match people.iter().any(|person| !person.reason.is_empty()) {
        true => " Everyone there can see the reason, which is the one in the list.",
        false => "",
    };
    format!("{whom} They cannot come back until someone lifts the ban.{reasons}")
}

impl SettingsPanel {
    /// Asks whether to ban these people, exactly as they show now.
    fn ask_to_ban(&mut self, people: Vec<ListedPerson>, cx: &mut Context<Self>) {
        self.banning = people;
        cx.notify();
    }

    #[cfg(test)]
    pub fn try_ban(&mut self, people: Vec<ListedPerson>, cx: &mut Context<Self>) {
        self.ask_to_ban(people, cx);
    }

    fn ban_listed(&mut self, cx: &mut Context<Self>) {
        let people = std::mem::take(&mut self.banning);
        self.send(AccountCommand::BanListedPeople(people), cx);
        cx.notify();
    }

    /// Whether to tell of them, and those there are.
    pub(super) fn render_listed(
        &self,
        listed: Option<&ListedPeople>,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let on = listed.is_some();
        let switch =
            switch_row(
                "tell-of-listed",
                "Tell me when they are in rooms I moderate",
                "Looks through the members of the rooms you may ban people from. Nobody is banned \
             unless you say so.",
                on,
                palette,
            )
            .debug_selector(|| "tell-of-listed".into())
            .on_click(cx.listener(move |this, _, _, cx| {
                this.send(AccountCommand::TellOfListedPeople(!on), cx)
            }));
        let switch = radio_list().child(switch);
        let part = div().flex().flex_col().gap_3().child(switch);
        let Some(listed) = listed else {
            return part;
        };
        let note = |text: String| {
            let note = div().t_small().text_color(palette.muted_foreground);
            note.child(text)
        };
        let part = match listed.people.len() {
            0 if listed.looking => part.child(note("Looking through your rooms…".into())),
            0 => part.child(note("None of them are in your rooms.".into())),
            _ if !self.banning.is_empty() => part.child(self.render_ban_question(palette, cx)),
            count => {
                let rows = listed.people.iter().take(SHOWN);
                let rows = rows.map(|person| self.render_listed_person(person, palette, cx));
                let more = count.saturating_sub(SHOWN);
                let all = listed.people.clone();
                part.child(div().flex().flex_col().gap_2().children(rows))
                    .when(more > 0, |d| d.child(note(format!("And {more} more."))))
                    .when(count > 1, |d| {
                        let label = format!("Ban all {count}…");
                        let ask = cx.listener(move |this, _, _, cx| {
                            this.ask_to_ban(all.clone(), cx);
                        });
                        let ban = button("ban-listed", label, ButtonKind::Secondary, palette, ask);
                        d.child(div().flex().child(ban))
                    })
            }
        };
        let people = match listed.spared {
            0 => return part,
            1 => "1 person".to_owned(),
            spared => format!("{spared} people"),
        };
        let again = button(
            "forget-spared",
            "Ask me again",
            ButtonKind::Outline,
            palette,
            cx.listener(|this, _, _, cx| this.send(AccountCommand::ForgetSparedPeople, cx)),
        );
        part.child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_3()
                .child(note(format!("You decided to leave {people} alone.")).flex_1())
                .child(again),
        )
    }

    fn render_listed_person(
        &self,
        person: &ListedPerson,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> AnyElement {
        let line = |text: String| {
            let line = div().t_meta().text_color(palette.muted_foreground);
            line.child(text)
        };
        let why = match person.reason.as_str() {
            "" => format!("On “{}”", person.list),
            reason => format!("On “{}”: {reason}", person.list),
        };
        let user = person.user.clone();
        let (banned, spared) = (person.clone(), person.user.clone());
        let id = |what: &str| gpui::ElementId::Name(format!("{what}-listed-{user}").into());
        let actions = [
            button(
                id("ban"),
                "Ban…",
                ButtonKind::Secondary,
                palette,
                cx.listener(move |this, _, _, cx| this.ask_to_ban(vec![banned.clone()], cx)),
            ),
            button(
                id("spare"),
                "Leave alone",
                ButtonKind::Outline,
                palette,
                cx.listener(move |this, _, _, cx| {
                    this.send(AccountCommand::SpareListedPerson(spared.clone()), cx)
                }),
            ),
        ];
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .py_1()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(gpui::px(180.))
                    .child(
                        div()
                            .truncate()
                            .t_small()
                            .text_color(palette.foreground)
                            .child(name(person).to_owned()),
                    )
                    .when(person.name.is_some(), |d| d.child(line(user.clone())))
                    .child(line(why))
                    .child(line(format!("In {}", rooms(person)))),
            )
            .child(div().flex().gap_2().children(actions))
            .into_any_element()
    }

    fn render_ban_question(&self, palette: &Palette, cx: &Context<Self>) -> gpui::Div {
        let cancel = cx.listener(|this, _, _, cx| this.ask_to_ban(Vec::new(), cx));
        let ban = cx.listener(|this, _, _, cx| this.ban_listed(cx));
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .t_small()
                    .text_color(palette.foreground)
                    .child(question(&self.banning)),
            )
            .child(answers(vec![
                button(
                    "ban-listed-cancel",
                    "Cancel",
                    ButtonKind::Outline,
                    palette,
                    cancel,
                )
                .into_any_element(),
                button(
                    "ban-listed-confirm",
                    "Ban",
                    ButtonKind::Danger,
                    palette,
                    ban,
                )
                .debug_selector(|| "ban-listed-confirm".into())
                .into_any_element(),
            ]))
    }
}

#[cfg(test)]
mod tests {
    use caelum_core::ConversationId;

    use super::*;

    fn person(rooms: &[&str]) -> ListedPerson {
        let rooms = rooms.iter().map(|name| {
            let id = ConversationId(format!("!{name}:example.org"));
            (id, (*name).to_owned())
        });
        ListedPerson {
            user: "@pest:example.org".into(),
            list: "Pests".into(),
            rooms: rooms.collect(),
            ..Default::default()
        }
    }

    #[test]
    fn a_few_rooms_are_named() {
        assert_eq!(rooms(&person(&["A"])), "A");
        assert_eq!(rooms(&person(&["A", "B"])), "A and B");
        assert_eq!(rooms(&person(&["A", "B", "C"])), "A, B and C");
        let four = person(&["A", "B", "C", "D"]);
        assert_eq!(rooms(&four), "A, B, C and 1 more room");
        let five = person(&["A", "B", "C", "D", "E"]);
        assert_eq!(rooms(&five), "A, B, C and 2 more rooms");
    }

    #[test]
    fn the_question_says_whom_and_that_the_reason_shows() {
        let mut pest = person(&["A"]);
        let asked = question(std::slice::from_ref(&pest));
        assert!(asked.starts_with("Ban @pest:example.org from A?"));
        assert!(!asked.contains("reason"));
        pest.reason = "spam".into();
        let asked = question(&[pest, person(&["B"])]);
        assert!(asked.starts_with("Ban 2 people from the rooms"));
        assert!(asked.contains("Everyone there can see the reason"));
    }
}
