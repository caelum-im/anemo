// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Messages that go out at a later time: choosing when, in place of the
//! composer, and those that wait, over the timeline.

use caelum_core::ScheduledMessage;
use chrono::{DateTime, Datelike as _, Days, Local, NaiveDate, NaiveTime, TimeDelta, Weekday};
use gpui::{
    AnyElement, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Styled as _, Subscription, Window, div, prelude::FluentBuilder as _,
};
use gpui_base::input::InputState;
use gpui_base::{CalendarEvent, CalendarState, Date, Matcher};

use super::CaelumApp;
use super::past::day_picker;
use super::setup::{new_field, on_enter};
use crate::drafts::DraftKey;
use crate::i18n::{t, tr};
use crate::icons::Icon;
use crate::ime::Field;
use crate::theme::{Palette, Type as _};
use crate::times::{clock, format_at};
use crate::widgets::{ButtonKind, Tone, button, notice, text_field};
use crate::zoom::px;

/// When a day's messages go out unless the user says otherwise.
const MORNING: (u32, u32) = (9, 0);

/// When to send what is in the composer, being chosen.
pub(super) struct ScheduleDraft {
    calendar: Entity<CalendarState>,
    day: NaiveDate,
    pub time: Entity<InputState>,
    /// The server was asked, and has not answered yet.
    waiting: bool,
    problem: Option<String>,
    _subscriptions: [Subscription; 2],
}

impl ScheduleDraft {
    /// The time chosen, if it is one.
    fn at(&self, cx: &gpui::App) -> Option<DateTime<Local>> {
        on_day(self.day, read_time(self.time.read(cx).value().trim())?)
    }
}

/// The text the server was asked to send later, and where it was written.
pub(super) struct Scheduling {
    key: DraftKey,
    body: String,
    at_ms: i64,
}

/// A time of day as people write it: `9:05`, `21:05`, `9 PM`.
fn read_time(text: &str) -> Option<NaiveTime> {
    let text = text.to_ascii_lowercase().replace('.', "");
    let (digits, half) = match (text.strip_suffix("am"), text.strip_suffix("pm")) {
        (Some(digits), _) => (digits, Some(0)),
        (_, Some(digits)) => (digits, Some(12)),
        _ => (&text[..], None),
    };
    let digits = digits.trim();
    let (hour, minute) = match digits.split_once(':') {
        Some((hour, minute)) if minute.len() == 2 => (hour, minute.parse().ok()?),
        Some(_) => return None,
        // An hour alone could be anything.
        None => (digits, half.map(|_| 0)?),
    };
    let hour: u32 = hour.parse().ok()?;
    let hour = match half {
        Some(half) if (1..=12).contains(&hour) => hour % 12 + half,
        Some(_) => return None,
        None => hour,
    };
    NaiveTime::from_hms_opt(hour, minute, 0)
}

/// That time on that day, or an hour later where the clocks skip it.
fn on_day(day: NaiveDate, time: NaiveTime) -> Option<DateTime<Local>> {
    let at = day.and_time(time);
    let local = |at: chrono::NaiveDateTime| at.and_local_timezone(Local).earliest();
    local(at).or_else(|| local(at + TimeDelta::hours(1)))
}

/// Times that are offered at once, with what their buttons say.
fn offers(now: DateTime<Local>) -> Vec<(&'static str, String, DateTime<Local>)> {
    let morning = NaiveTime::from_hms_opt(MORNING.0, MORNING.1, 0).expect("a time of day");
    let at = clock(MORNING.0, MORNING.1);
    let today = now.date_naive();
    let tomorrow = today.checked_add_days(Days::new(1));
    let monday = today.checked_add_days(Days::new(
        7 - u64::from(today.weekday().num_days_from_monday()),
    ));
    let mut offers = vec![(
        "schedule-hour",
        t("schedule-in-an-hour").to_owned(),
        now + TimeDelta::hours(1),
    )];
    if let Some(at_ms) = tomorrow.and_then(|day| on_day(day, morning)) {
        offers.push((
            "schedule-tomorrow",
            tr!("schedule-tomorrow", at = at.as_str()),
            at_ms,
        ));
    }
    // On a Sunday that is tomorrow.
    if today.weekday() != Weekday::Sun
        && let Some(at_ms) = monday.and_then(|day| on_day(day, morning))
    {
        offers.push(("schedule-monday", tr!("schedule-monday", at = at), at_ms));
    }
    offers
}

impl CaelumApp {
    /// Chooses when to send what is in the composer.
    pub(super) fn start_schedule(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let problem = if self.open.editing.is_some() {
            Some(t("schedule-edit-cant-wait-sent"))
        } else if !self.writing.along.attached.is_empty() {
            Some(t("schedule-files-cant-sent-later"))
        } else if self.composer.read(cx).value().trim().is_empty() {
            Some(t("schedule-write-message-first-choose"))
        } else {
            None
        };
        if let Some(problem) = problem {
            self.chat
                .update(cx, |chat, cx| chat.set_notice(problem.to_owned(), cx));
            return;
        }
        self.open.poll = None;
        self.open.location = None;
        let now = Local::now();
        let day = now.date_naive();
        let day = day.checked_add_days(Days::new(1)).unwrap_or(day);
        let calendar = cx.new(|cx| {
            let calendar = CalendarState::new(window, cx);
            let today = calendar.today();
            let mut calendar = calendar.disabled_matcher(Matcher::interval(Some(today), None));
            if let Ok(tomorrow) = today.tomorrow() {
                calendar.set_date(tomorrow, window, cx);
            }
            calendar
        });
        let time = new_field("09:00", Field::Address, &self.hooks, window, cx);
        let morning = clock(MORNING.0, MORNING.1);
        time.update(cx, |field, cx| field.set_value(morning, window, cx));
        let picked = cx.subscribe(&calendar, |this, _, event: &CalendarEvent, cx| {
            let CalendarEvent::Selected(Date::Single(Some(day))) = event else {
                return;
            };
            let (year, month) = (i32::from(day.year()), day.month() as u32);
            let day = NaiveDate::from_ymd_opt(year, month, day.day() as u32);
            if let (Some(day), Some(draft)) = (day, &mut this.open.schedule) {
                draft.day = day;
                draft.problem = None;
                cx.notify();
            }
        });
        let entered = on_enter(&time, |this, _, cx| this.submit_schedule(cx), window, cx);
        self.open.schedule = Some(ScheduleDraft {
            calendar,
            day,
            time,
            waiting: false,
            problem: None,
            _subscriptions: [picked, entered],
        });
        cx.notify();
    }

    /// Schedules the message for the day and time chosen.
    pub(super) fn submit_schedule(&mut self, cx: &mut Context<Self>) {
        let Some(draft) = &mut self.open.schedule else {
            return;
        };
        match draft.at(cx) {
            Some(at) if at > Local::now() => self.schedule_for(at.timestamp_millis(), cx),
            Some(_) => {
                draft.problem = Some(t("schedule-time-past-choose-later").into());
                cx.notify();
            }
            None => {
                draft.problem = Some(t("schedule-write-time-such").into());
                cx.notify();
            }
        }
    }

    fn schedule_for(&mut self, at_ms: i64, cx: &mut Context<Self>) {
        let body = self.composer.read(cx).value().trim().to_owned();
        let (Some(draft), Some(key)) = (&mut self.open.schedule, self.writing.target.clone())
        else {
            return;
        };
        if draft.waiting || body.is_empty() {
            return;
        }
        draft.waiting = true;
        draft.problem = None;
        let mentions = crate::mention::still_mentioned(&body, &self.writing.along.mentions);
        let reply_to = self.writing.along.replying_to.as_ref();
        let reply_to = reply_to.map(|(id, _)| id.clone());
        self.writing.scheduling = Some(Scheduling {
            key,
            body: body.clone(),
            at_ms,
        });
        self.chat.update(cx, |chat, _| {
            chat.schedule_text(body, reply_to, mentions, at_ms);
            chat.set_typing(false);
        });
        cx.notify();
    }

    /// The server has the message, which then leaves the composer, or gave a
    /// reason why not.
    pub(super) fn schedule_answered(
        &mut self,
        (account, conversation): (&caelum_core::AccountId, &caelum_core::ConversationId),
        error: Option<&String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let asked = |s: &mut Scheduling| (&s.key.0, &s.key.1) == (account, conversation);
        let Some(asked) = self.writing.scheduling.take_if(asked) else {
            return;
        };
        let here = self.writing.target.as_ref() == Some(&asked.key);
        if let Some(error) = error {
            match self.open.schedule.as_mut().filter(|_| here) {
                Some(draft) => {
                    draft.waiting = false;
                    draft.problem = Some(error.clone());
                }
                None => {
                    let text = tr!("schedule-message-not-scheduled", error = error);
                    self.chat.update(cx, |chat, cx| chat.set_notice(text, cx));
                }
            }
            return cx.notify();
        }
        // Unless the user wrote on meanwhile, elsewhere or after closing the
        // editor.
        if here && self.written(cx).trim() == asked.body {
            self.open.schedule = None;
            self.writing.along.replying_to = None;
            self.writing.along.mentions.clear();
            if self.writing.before_edit.is_some() {
                self.writing.before_edit = Some(String::new());
            } else {
                self.set_composer(String::new(), window, cx);
            }
        }
        let key = asked.key;
        self.chat.update(cx, |chat, cx| {
            if chat.draft(&key).is_some_and(|d| d.trim() == asked.body) {
                chat.set_draft(key, "");
            }
            let text = tr!("schedule-done", time = format_at(asked.at_ms));
            chat.set_notice(text, cx);
        });
        cx.notify();
    }

    /// The editor to choose when to send the message.
    pub(super) fn render_schedule_editor(
        &self,
        draft: &ScheduleDraft,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let quick = offers(Local::now()).into_iter().map(|(id, label, at)| {
            button(
                id,
                label,
                ButtonKind::Outline,
                palette,
                cx.listener(move |this, _, _, cx| this.schedule_for(at.timestamp_millis(), cx)),
            )
            .disabled(draft.waiting)
            .flex_none()
        });
        let text = self.composer.read(cx).value().trim().to_owned();
        let at = draft.at(cx).map(|at| format_at(at.timestamp_millis()));
        div()
            .id("schedule")
            .debug_selector(|| "schedule".into())
            .flex()
            .flex_col()
            .gap_3()
            .p_3()
            .rounded(px(10.))
            .border_1()
            .border_color(palette.border)
            .bg(palette.elevated)
            .child(
                div()
                    .t_name()
                    .text_color(palette.foreground)
                    .child(t("send-later")),
            )
            .child(
                div()
                    .t_small()
                    .line_clamp(2)
                    .text_color(palette.muted_foreground)
                    .child(text),
            )
            .child(div().flex().flex_wrap().gap_2().children(quick))
            .child(div().flex().justify_center().child(day_picker(
                "schedule-days",
                &draft.calendar,
                palette,
            )))
            .child(text_field(
                "schedule-time",
                t("schedule-time"),
                &draft.time,
                palette,
                window,
                cx,
            ))
            .children(draft.problem.clone().map(|problem| {
                div()
                    .t_small()
                    .text_color(palette.destructive)
                    .child(problem)
            }))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .justify_end()
                    .gap_2()
                    .child(button(
                        "schedule-cancel",
                        t("cancel"),
                        ButtonKind::Secondary,
                        palette,
                        cx.listener(|this, _, _, cx| {
                            this.open.schedule = None;
                            cx.notify();
                        }),
                    ))
                    .child(
                        button(
                            "schedule-send",
                            match at {
                                _ if draft.waiting => t("schedule-scheduling").to_owned(),
                                Some(at) => tr!("schedule-send", at = at),
                                None => t("send-later").to_owned(),
                            },
                            ButtonKind::Primary,
                            palette,
                            cx.listener(|this, _, _, cx| this.submit_schedule(cx)),
                        )
                        .disabled(draft.waiting),
                    ),
            )
    }

    /// Over the timeline: the messages that wait to go to this conversation
    /// or thread, and when.
    pub(super) fn render_scheduled(
        &self,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let waiting = self.chat.read(cx).open_scheduled();
        let many = waiting.len() > 1;
        let mut rows = Vec::new();
        if let Some(first) = waiting.first().filter(|_| many) {
            let shown = self.open.shows_scheduled;
            let toggle = button(
                "scheduled-toggle",
                if shown { t("hide") } else { t("show") },
                ButtonKind::Outline,
                palette,
                cx.listener(|this, _, _, cx| {
                    this.open.shows_scheduled = !this.open.shows_scheduled;
                    cx.notify();
                }),
            );
            let text = tr!(
                "schedule-waiting",
                count = waiting.len(),
                time = format_at(first.at_ms)
            );
            rows.push(
                notice(
                    Tone::Info,
                    Icon::Clock,
                    text,
                    vec![toggle.into_any_element()],
                    palette,
                )
                .into_any_element(),
            );
        }
        if !many || self.open.shows_scheduled {
            let messages = waiting.iter().enumerate();
            rows.extend(messages.map(|(ix, message)| self.scheduled_row(ix, message, palette, cx)));
        }
        rows
    }

    fn scheduled_row(
        &self,
        ix: usize,
        message: &ScheduledMessage,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> AnyElement {
        const LONGEST: usize = 120;
        let at = format_at(message.at_ms);
        let text = match &message.text {
            Some(text) => {
                let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
                let mut short: String = line.chars().take(LONGEST).collect();
                if short.len() < line.len() {
                    short.push('…');
                }
                tr!("schedule-goes-out", short = short, at = at)
            }
            None => {
                tr!("schedule-encrypted-message-written-another", at = at)
            }
        };
        let (now, not) = (message.id.clone(), message.clone());
        let actions = vec![
            button(
                gpui::ElementId::NamedInteger("scheduled-now".into(), ix as u64),
                t("schedule-send-now"),
                ButtonKind::Outline,
                palette,
                cx.listener(move |this, _, _, cx| {
                    let id = now.clone();
                    this.chat.update(cx, |chat, _| chat.send_scheduled(id));
                }),
            )
            .into_any_element(),
            button(
                gpui::ElementId::NamedInteger("scheduled-cancel".into(), ix as u64),
                t("schedule-not"),
                ButtonKind::Outline,
                palette,
                cx.listener(move |this, _, window, cx| this.unschedule(&not, window, cx)),
            )
            .into_any_element(),
        ];
        notice(Tone::Info, Icon::Clock, text, actions, palette)
            .when(ix > 0, |d| d.debug_selector(|| "scheduled-more".into()))
            .into_any_element()
    }

    /// Takes a message back. Its text goes to the composer if that has none,
    /// to be sent some other time.
    pub(super) fn unschedule(
        &mut self,
        message: &ScheduledMessage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = message.id.clone();
        self.chat.update(cx, |chat, _| chat.cancel_scheduled(id));
        let free = self.open.editing.is_none() && self.composer.read(cx).value().trim().is_empty();
        if let Some(text) = message.text.clone().filter(|_| free) {
            self.set_composer(text, window, cx);
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone as _, Timelike as _};

    #[test]
    fn times_read_as_people_write_them() {
        let time = |text| read_time(text).map(|t| (t.hour(), t.minute()));
        for (text, is) in [
            ("9:05", (9, 5)),
            ("09:05", (9, 5)),
            ("21:51", (21, 51)),
            ("9:05 PM", (21, 5)),
            ("9 pm", (21, 0)),
            ("12 am", (0, 0)),
            ("12:30 p.m.", (12, 30)),
        ] {
            assert_eq!(time(text), Some(is), "{text}");
        }
        for not in [
            "", "9", "24:00", "9:5", "13 pm", "0 am", "noon", "9:60", "é",
        ] {
            assert_eq!(time(not), None, "{not}");
        }
    }

    #[test]
    fn mornings_to_come_are_offered() {
        // A Wednesday, and the Sunday after.
        let day = |day| Local.with_ymd_and_hms(2027, 3, day, 22, 30, 0).unwrap();
        let offered = |now| -> Vec<_> {
            let offers = offers(now).into_iter();
            offers
                .map(|(id, _, at)| (id, at.day(), at.hour()))
                .collect()
        };
        assert_eq!(
            offered(day(10)),
            [
                ("schedule-hour", 10, 23),
                ("schedule-tomorrow", 11, 9),
                ("schedule-monday", 15, 9)
            ]
        );
        assert_eq!(
            offered(day(14)),
            [("schedule-hour", 14, 23), ("schedule-tomorrow", 15, 9)]
        );
    }
}
