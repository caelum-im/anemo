// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! A room's permissions as a form: what each thing in it takes.

use caelum_core::{RoomCommand, SettingsField, SettingsForm, SettingsInput};
use gpui::{
    AnyElement, AppContext as _, Context, Entity, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _,
};
use gpui_base::input::{InputState, TextareaState};

use super::CaelumApp;
use super::choice_chip;
use super::setup::new_field;
use crate::dialog::dialog;
use crate::i18n::{t, tr};
use crate::icons::{Icon, icon};
use crate::ime::Field;
use crate::layout::{chip_row, form_row};
use crate::theme::{Palette, Type as _};
use crate::widgets::{ButtonKind, bare_text_field, button, text_area};
use crate::zoom::px;

/// What the user set each field of the form to.
pub(super) struct RoomFormUi {
    /// The form it is for, as the server sent it.
    form: SettingsForm,
    entries: Vec<Entry>,
}

enum Entry {
    /// Nothing to set.
    Note,
    Switch(bool),
    Level(Entity<InputState>),
    Lines(Entity<TextareaState>),
}

impl Entry {
    fn new(
        input: &SettingsInput,
        app: &CaelumApp,
        window: &mut Window,
        cx: &mut Context<CaelumApp>,
    ) -> Self {
        match input {
            SettingsInput::Note | SettingsInput::Fixed(_) => Entry::Note,
            SettingsInput::Switch(on) => Entry::Switch(*on),
            SettingsInput::Level(level) => {
                let input = new_field("", Field::Address, &app.hooks, window, cx);
                input.update(cx, |s, cx| s.set_value(level.to_string(), window, cx));
                Entry::Level(input)
            }
            SettingsInput::Lines(lines) => {
                let input = cx.new(|cx| TextareaState::new(window, cx).auto_grow(2, 6));
                app.hooks.bind_input(&input, Field::Prose, window, cx);
                input.update(cx, |s, cx| s.set_value(lines.join("\n"), window, cx));
                Entry::Lines(input)
            }
        }
    }

    /// The values to set, if they are not what the field had.
    fn change(&self, was: &SettingsInput, cx: &gpui::App) -> Option<Vec<String>> {
        match (self, was) {
            (Entry::Switch(on), SettingsInput::Switch(was)) => {
                (on != was).then(|| vec![if *on { "1" } else { "0" }.to_owned()])
            }
            (Entry::Level(input), SettingsInput::Level(was)) => {
                let now = input.read(cx).value().trim().to_owned();
                (now != was.to_string()).then(|| vec![now])
            }
            (Entry::Lines(input), SettingsInput::Lines(was)) => {
                let now: Vec<String> = input
                    .read(cx)
                    .value()
                    .lines()
                    .map(|line| line.trim().to_owned())
                    .filter(|line| !line.is_empty())
                    .collect();
                let was = was.iter().map(|line| line.trim()).filter(|l| !l.is_empty());
                (!was.eq(now.iter())).then_some(now)
            }
            _ => None,
        }
    }
}

impl RoomFormUi {
    /// Whether the user may set anything in it.
    fn editable(&self) -> bool {
        self.entries.iter().any(|e| !matches!(e, Entry::Note))
    }

    fn changes(&self, cx: &gpui::App) -> Vec<(String, Vec<String>)> {
        self.form
            .fields
            .iter()
            .zip(&self.entries)
            .filter_map(|(field, entry)| {
                Some((field.name.clone(), entry.change(&field.input, cx)?))
            })
            .collect()
    }
}

impl CaelumApp {
    /// Makes the inputs for a form that arrived, and drops those of one
    /// that closed.
    pub(super) fn follow_room_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let form = self
            .chat
            .read(cx)
            .pages
            .room_form
            .as_ref()
            .and_then(|f| f.form.as_ref()?.as_ref().ok());
        if form == self.rooms.form.as_ref().map(|ui| &ui.form) {
            return;
        }
        let form = form.cloned();
        self.rooms.form = form.map(|form| RoomFormUi {
            entries: form
                .fields
                .iter()
                .map(|field| Entry::new(&field.input, self, window, cx))
                .collect(),
            form,
        });
        cx.notify();
    }

    #[cfg(test)]
    pub(super) fn set_room_test_text(
        &mut self,
        ix: usize,
        text: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(Entry::Level(input)) = self.rooms.form.as_ref().map(|f| &f.entries[ix]) {
            input.update(cx, |s, cx| s.set_value(text, window, cx));
        }
    }

    pub(super) fn save_room_form(&mut self, cx: &mut Context<Self>) {
        let Some(ui) = &self.rooms.form else {
            return;
        };
        let changes = ui.changes(cx);
        self.chat.update(cx, |chat, cx| {
            let Some(form) = chat.pages.room_form.as_mut().filter(|f| !f.saving) else {
                return;
            };
            if changes.is_empty() {
                chat.close_room_form(cx);
                return;
            }
            form.saving = true;
            form.error = None;
            let conversation = form.conversation.clone();
            chat.send_active(RoomCommand::SaveSettingsForm {
                conversation,
                changes,
            });
            cx.notify();
        });
    }

    /// Sets a field of the form from its control.
    fn set_room_field(&mut self, ix: usize, entry: Entry, cx: &mut Context<Self>) {
        if let Some(now) = self.rooms.form.as_mut().and_then(|f| f.entries.get_mut(ix)) {
            *now = entry;
        }
        cx.notify();
    }

    /// The dialog with the open room's settings.
    pub(super) fn render_room_form(
        &self,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let chat = self.chat.read(cx);
        let state = chat.pages.room_form.as_ref()?;
        let name = chat
            .active()
            .and_then(|a| a.conversations.get(&state.conversation))
            .map_or_else(|| state.conversation.0.clone(), |c| c.name.clone());
        let line = |text: String, color| div().t_small().text_color(color).child(text);
        let body = match (&state.form, &self.rooms.form) {
            (Some(Err(error)), _) => div().child(line(
                tr!("room-form-couldnt-load-settings", error = error),
                palette.destructive,
            )),
            (Some(Ok(_)), Some(ui)) => div()
                .flex()
                .flex_col()
                .gap_4()
                .children(
                    ui.form
                        .instructions
                        .clone()
                        .map(|text| line(text, palette.muted_foreground)),
                )
                .children(ui.form.fields.iter().zip(&ui.entries).enumerate().map(
                    |(ix, (field, entry))| {
                        self.render_room_field(ix, field, entry, palette, window, cx)
                    },
                )),
            _ => div().child(line(
                t("room-form-loading-settings").into(),
                palette.muted_foreground,
            )),
        };
        let title = tr!("room-form-permissions", name = name);
        let ready = self.rooms.form.as_ref().is_some_and(|f| f.editable());
        let saving = state.saving;
        let overlay = div()
            .id("room-form-overlay")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center();
        let name = title.clone();
        let layer = self
            .hooks
            .pad_dialog(overlay, 16.)
            .bg(gpui::black().opacity(0.5))
            .occlude()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .w_full()
                    .max_w(px(520.))
                    .max_h_full()
                    .p_5()
                    .rounded(px(12.))
                    .bg(palette.surface)
                    .border_1()
                    .border_color(palette.border)
                    .shadow_lg()
                    .child(
                        div()
                            .flex_none()
                            .t_title()
                            .text_color(palette.foreground)
                            .child(title),
                    )
                    .child(
                        div()
                            .id("room-form")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .child(body),
                    )
                    .children(state.error.clone().map(|error| {
                        line(
                            tr!("room-form-changes-not-saved", error = error),
                            palette.destructive,
                        )
                        .flex_none()
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .justify_end()
                            .gap_2()
                            .child(button(
                                "room-form-cancel",
                                if ready { t("cancel") } else { t("close") },
                                ButtonKind::Ghost,
                                palette,
                                cx.listener(|this, _, _, cx| {
                                    this.chat.update(cx, |chat, cx| chat.close_room_form(cx));
                                }),
                            ))
                            .when(ready, |d| {
                                d.child(
                                    button(
                                        "room-form-save",
                                        if saving { t("saving") } else { t("save") },
                                        ButtonKind::Primary,
                                        palette,
                                        cx.listener(|this, _, _, cx| this.save_room_form(cx)),
                                    )
                                    .disabled(saving),
                                )
                            }),
                    ),
            );
        Some(dialog("room-form-overlay", name, layer).into_any_element())
    }

    fn render_room_field(
        &self,
        ix: usize,
        field: &SettingsField,
        entry: &Entry,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let label = field.label.clone();
        let muted = palette.muted_foreground;
        let caption = |text: String| {
            div()
                .t_meta()
                .font_weight(FontWeight::MEDIUM)
                .text_color(muted)
                .child(text)
        };
        let beside = |label: String, control: AnyElement| {
            form_row()
                .debug_selector(|| format!("room-row-{ix}"))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .t_small()
                        .text_color(palette.foreground)
                        .child(label),
                )
                .child(div().flex_none().child(control))
        };
        let control = match (entry, &field.input) {
            (Entry::Switch(on), _) => {
                let on = *on;
                // As a choice of its two sides, like everywhere in Caelum.
                let side = |side: bool, name: &'static str| {
                    let mark =
                        (on == side).then(|| icon(Icon::Check, 14., palette.primary_foreground));
                    let id = format!("room-field-{ix}-{name}");
                    choice_chip(id, name, mark, on == side, palette).on_click(cx.listener(
                        move |this, _, _, cx| this.set_room_field(ix, Entry::Switch(side), cx),
                    ))
                };
                beside(
                    label,
                    chip_row()
                        .flex_nowrap()
                        .child(side(true, t("room-form-on")))
                        .child(side(false, t("room-form-off")))
                        .into_any_element(),
                )
            }
            (Entry::Level(input), _) => beside(
                label.clone(),
                div()
                    .w(px(72.))
                    .child(bare_text_field(
                        ("room-field", ix),
                        label,
                        input,
                        None,
                        false,
                        palette,
                        window,
                        cx,
                    ))
                    .into_any_element(),
            ),
            (_, SettingsInput::Fixed(value)) => {
                let value = div().t_small().text_color(muted).child(value.clone());
                // A long one, such as a list of servers, goes under it.
                if matches!(&field.input, SettingsInput::Fixed(v) if v.len() > 16) {
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(caption(label))
                        .child(value)
                } else {
                    beside(label, value.whitespace_nowrap().into_any_element())
                }
            }
            (Entry::Lines(input), _) => div()
                .flex()
                .flex_col()
                .gap_1()
                .child(text_area(
                    ("room-field", ix),
                    label,
                    input,
                    palette,
                    window,
                    cx,
                ))
                .child(
                    div()
                        .t_meta()
                        .text_color(muted)
                        .child(t("room-form-one-on-each-line")),
                ),
            // A text of the server's, such as a heading.
            _ => div()
                // Nearer to what it is over than to what is before it.
                .when(ix > 0, |d| d.pt_3())
                .t_small()
                .font_weight(FontWeight::MEDIUM)
                .text_color(palette.foreground)
                .child(label),
        };
        div().flex().flex_col().gap_1().child(control).children(
            field
                .help
                .clone()
                .map(|help| div().t_meta().text_color(muted).child(help)),
        )
    }
}
