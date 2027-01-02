// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! What a screen reader says for a message.

use caelum_core::{Message, MessageKind, MessageState};

use super::CaelumApp;
use crate::i18n::{t, tr};
use crate::times::format_time;

impl CaelumApp {
    /// Who sent a message and when, and what it says, in one go: so the
    /// messages can be heard one after another. What is hidden stays so.
    pub(super) fn aloud(&self, message: &Message) -> String {
        let time = format_time(message.timestamp_ms);
        let said = match &message.reply_to {
            Some(reply) if !reply.sender_name.is_empty() => tr!(
                "aloud-reply",
                sender = message.sender_name.as_str(),
                time = time,
                name = reply.sender_name.as_str()
            ),
            _ => format!("{}, {time}", message.sender_name),
        };
        let mut parts = Vec::new();
        let files = message.attachment.iter().chain(&message.more_files);
        parts.extend(files.map(|file| file.summary()));
        if let Some(poll) = &message.poll {
            parts.push(tr!("aloud-poll", question = poll.question.as_str()));
        } else if let Some(place) = message.place() {
            parts.push(match &place.description {
                Some(about) => tr!("aloud-location", about = about),
                None => t("location").into(),
            });
        } else if message.kind == MessageKind::Undecryptable {
            parts.push(t("aloud-couldnt-decrypt-message").into());
        } else {
            let rich = self.message_rich(message);
            parts.push(match self.open.revealed.contains(&message.id) {
                true => rich.words(),
                false => rich.with_hidden_spoilers().words(),
            });
        }
        match message.state {
            MessageState::Failed => parts.push(t("not-sent").into()),
            MessageState::Sending => parts.push(t("aloud-sending").into()),
            _ => {}
        }
        parts.retain(|part| !part.is_empty());
        format!("{said}: {}", parts.join(". "))
    }
}
