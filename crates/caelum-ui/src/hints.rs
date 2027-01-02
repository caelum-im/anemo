// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! What empty fields say, in the user's language: a field keeps its text, so
//! it is told again once they choose another language.

use gpui::{App, Entity, Global, Window};
use gpui_base::input::{InputBaseState, InputModeKind, InputState};

use crate::i18n::{Language, language};

/// A field of one line, and what it says while it is empty.
pub(crate) type Hint<'a> = (&'a Entity<InputState>, fn() -> &'static str);

/// Says the hint of a field again, unless the field is gone.
type Again = Box<dyn Fn(&mut Window, &mut App) -> bool>;

#[derive(Default)]
struct Hints {
    fields: Vec<Again>,
    /// The language they are in.
    language: Option<Language>,
}

impl Global for Hints {}

/// Has `field` say `text` while it is empty.
pub(crate) fn hint<M: InputModeKind>(
    field: &Entity<InputBaseState<M>>,
    text: fn() -> &'static str,
    window: &mut Window,
    cx: &mut App,
) {
    field.update(cx, |field, cx| field.set_placeholder(text(), window, cx));
    let field = field.downgrade();
    let hints = cx.default_global::<Hints>();
    hints.language.get_or_insert_with(language);
    hints.fields.push(Box::new(move |window, cx| {
        let say = |field: &mut InputBaseState<M>, cx: &mut gpui::Context<_>| {
            field.set_placeholder(text(), window, cx)
        };
        field.update(cx, say).is_ok()
    }));
}

/// Says them all in the language the user chose, if that is another now.
pub(crate) fn follow_language(window: &mut Window, cx: &mut App) {
    let hints = cx.default_global::<Hints>();
    if hints.language == Some(language()) {
        return;
    }
    hints.language = Some(language());
    let mut fields = std::mem::take(&mut hints.fields);
    fields.retain(|again| again(window, cx));
    cx.default_global::<Hints>().fields.extend(fields);
}
