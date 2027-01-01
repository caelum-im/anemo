// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! What Markdown has no way to write, in what the user writes: text in a
//! colour ([MSC2422]), `{red|like this}`, and parts that unfold ([MSC2184]):
//!
//! ```text
//! +++ What to click on
//! What shows then, in as many lines as it takes.
//! +++
//! ```
//!
//! The message's plain text keeps the marks, as it does those of Markdown.
//!
//! [MSC2184]: https://github.com/matrix-org/matrix-spec-proposals/pull/2184
//! [MSC2422]: https://github.com/matrix-org/matrix-spec-proposals/pull/2422

use matrix_sdk::ruma::events::room::message::{
    FormattedBody, MessageFormat, TextMessageEventContent,
};
use pulldown_cmark::{Event, Options, Parser, Tag};

use crate::html::{color, escape, tag_name};

/// Starts a part that unfolds, with its summary behind it, and ends it.
const FOLD: &str = "+++";

/// Text as the user wrote it, as Markdown and with the marks above.
pub fn text(written: &str) -> TextMessageEventContent {
    let mut content = match fold(written) {
        Some(source) => {
            let mut content = TextMessageEventContent::markdown(source);
            content.body = written.to_owned();
            content
        }
        None => TextMessageEventContent::markdown(written),
    };
    let html = match &content.formatted {
        Some(formatted) if formatted.format == MessageFormat::Html => formatted.body.clone(),
        _ => escape(written).replace('\n', "<br>"),
    };
    if let Some(colored) = color_marked(&html) {
        content.formatted = Some(FormattedBody::html(colored));
    }
    content
}

/// `text` with HTML around the parts to unfold, whose own text stays
/// Markdown, or `None` if it has none.
fn fold(text: &str) -> Option<String> {
    if !text.contains(FOLD) {
        return None;
    }
    // As ruma reads Markdown, to leave code alone.
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
    let code: Vec<_> = Parser::new_ext(text, options)
        .into_offset_iter()
        .filter(|(event, _)| matches!(event, Event::Start(Tag::CodeBlock(_))))
        .map(|(_, range)| range)
        .collect();
    let mut lines: Vec<(&str, Option<String>)> = Vec::new();
    // Those that wait for their end.
    let mut open: Vec<(usize, &str)> = Vec::new();
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let start = at;
        at += line.len();
        lines.push((line, None));
        let marked = line.strip_prefix(FOLD);
        let Some(rest) = marked.filter(|_| !code.iter().any(|range| range.contains(&start))) else {
            continue;
        };
        let last = lines.len() - 1;
        if rest.trim().is_empty() {
            if let Some((first, summary)) = open.pop() {
                let summary = escape(summary);
                // Markdown goes on after an empty line.
                lines[first].1 = Some(format!("\n<details><summary>{summary}</summary>\n\n"));
                lines[last].1 = Some("\n\n</details>\n\n".to_owned());
            }
        } else if rest.starts_with(char::is_whitespace) {
            open.push((last, rest.trim()));
        }
    }
    lines.iter().any(|(_, tags)| tags.is_some()).then(|| {
        let lines = lines.iter();
        lines
            .map(|(line, tags)| tags.as_deref().unwrap_or(line))
            .collect()
    })
}

/// A piece of HTML: a tag, or the text up to the next.
fn piece(html: &str) -> &str {
    let end = match html.starts_with('<') {
        true => html.find('>').map(|end| end + 1),
        false => html.find('<'),
    };
    &html[..end.unwrap_or(html.len())]
}

/// `html` with what it marks `{red|like this}` in that colour, or `None` when
/// nothing in it is marked. Code keeps its marks.
fn color_marked(html: &str) -> Option<String> {
    let mut out = String::new();
    let mut found = false;
    let mut code = 0usize;
    let mut rest = html;
    while !rest.is_empty() {
        let mut next = piece(rest);
        if next.starts_with('<') {
            match tag_name(next) {
                ("code" | "pre", false) => code += 1,
                ("code" | "pre", true) => code = code.saturating_sub(1),
                _ => {}
            }
        } else if let Some(at) = next.find('{').filter(|_| code == 0) {
            if at == 0
                && let Some((tag, inner, after)) = marked(rest)
            {
                found = true;
                out.push_str(&tag);
                match color_marked(inner) {
                    Some(inner) => out.push_str(&inner),
                    None => out.push_str(inner),
                }
                out.push_str("</font>");
                rest = after;
                continue;
            }
            // Up to the brace, or past one that marks nothing.
            next = &next[..at.max(1)];
        }
        out.push_str(next);
        rest = &rest[next.len()..];
    }
    found.then_some(out)
}

/// What a mark that `html` starts with is about: the tag for its colours,
/// what is in it and what comes after.
fn marked(html: &str) -> Option<(String, &str, &str)> {
    let (colors, _) = piece(html).strip_prefix('{')?.split_once('|')?;
    let tag = colors_tag(colors)?;
    let start = "{".len() + colors.len() + "|".len();
    // Braces and tags inside have to be in pairs, all in one paragraph.
    let (mut braces, mut tags, mut code) = (0usize, 0i32, 0i32);
    let mut at = start;
    while at < html.len() {
        let next = piece(&html[at..]);
        if next.starts_with('<') {
            let (name, closes) = tag_name(next);
            if !crate::html::is_inline(name) {
                return None;
            }
            if !matches!(name, "br" | "img") {
                let step = if closes { -1 } else { 1 };
                tags += step;
                code += if name == "code" { step } else { 0 };
            }
            if tags < 0 {
                return None;
            }
        } else if code == 0 {
            for (i, c) in next.char_indices() {
                match c {
                    '{' => braces += 1,
                    '}' if braces > 0 => braces -= 1,
                    '}' if tags > 0 => return None,
                    '}' => {
                        let end = at + i;
                        let inner = &html[start..end];
                        return (!inner.is_empty()).then(|| (tag, inner, &html[end + 1..]));
                    }
                    _ => {}
                }
            }
        }
        at += next.len();
    }
    None
}

/// The tag for `red`, `red on white` or `on white`.
fn colors_tag(colors: &str) -> Option<String> {
    let words: Vec<&str> = colors.split_whitespace().collect();
    let (text, on) = match words[..] {
        [text] => (Some(text), None),
        ["on", on] => (None, Some(on)),
        [text, "on", on] => (Some(text), Some(on)),
        _ => return None,
    };
    let mut tag = "<font".to_owned();
    if let Some(text) = text {
        let text = color(text)?;
        // Older clients know only the first.
        tag.push_str(&format!(
            " color=\"#{text:06x}\" data-mx-color=\"#{text:06x}\""
        ));
    }
    if let Some(on) = on {
        tag.push_str(&format!(" data-mx-bg-color=\"#{:06x}\"", color(on)?));
    }
    tag.push('>');
    Some(tag)
}

#[cfg(test)]
mod tests {
    use super::*;
    use caelum_core::markup::{BlockKind, Style};

    fn html(written: &str) -> Option<String> {
        let content = text(written);
        assert_eq!(content.body, written);
        content.formatted.map(|formatted| formatted.body)
    }

    #[test]
    fn marked_text_gets_its_color() {
        let red = "<font color=\"#ff0000\" data-mx-color=\"#ff0000\">";
        for (written, sent) in [
            ("{red|hot} & cold", format!("{red}hot</font> &amp; cold")),
            (
                "{#f00|*very* hot}",
                format!("{red}<em>very</em> hot</font>"),
            ),
            (
                "a {b} {red|c {d} e}",
                format!("a {{b}} {red}c {{d}} e</font>"),
            ),
            (
                "{red|a {on gold|b}}",
                format!("{red}a <font data-mx-bg-color=\"#ffd700\">b</font></font>"),
            ),
            (
                "{red on black|a}\nb",
                format!(
                    "{} data-mx-bg-color=\"#000000\">a</font><br>b",
                    red.trim_end_matches('>')
                ),
            ),
        ] {
            assert_eq!(html(written).as_deref(), Some(sent.as_str()), "{written}");
        }
        for plain in [
            "{red}",
            "{red|",
            "{red|}",
            "{reddish|a}",
            "{a|b}",
            "{ |b}",
            "{|b}",
            "}{red|a",
            "x{",
        ] {
            assert_eq!(html(plain), None, "{plain}");
        }
        // Neither code nor marks across paragraphs or halves of words that
        // are bold.
        for left in ["`{red|a}`", "{red|a\n\nb}", "**{red|a** b}"] {
            assert!(!html(left).unwrap().contains("<font"), "{left}");
        }
        assert_eq!(
            html("{red|`}`}").unwrap(),
            format!("{red}<code>}}</code></font>")
        );
    }

    #[test]
    fn marked_parts_fold() {
        let sent = html("Look:\n+++ The <log>\none\n\n- **two**\n+++\nBye").unwrap();
        let rich = crate::html::rich(&sent).unwrap();
        let blocks: Vec<_> = rich
            .blocks
            .iter()
            .map(|b| (b.text.as_str(), b.depth))
            .collect();
        assert_eq!(
            blocks,
            [
                ("Look:", 0),
                ("The <log>", 0),
                ("one\n\n• two", 1),
                ("Bye", 0)
            ]
        );
        assert_eq!(rich.blocks[1].kind, BlockKind::Summary { open: false });
        assert_eq!(rich.blocks[2].spans[0].style, Style::Bold);

        // One in another, and marks inside of them.
        let sent = html("+++ {red|a}\n+++ b\nc\n+++\n+++").unwrap();
        let rich = crate::html::rich(&sent).unwrap();
        let blocks: Vec<_> = rich
            .blocks
            .iter()
            .map(|b| (b.text.as_str(), b.depth))
            .collect();
        assert_eq!(blocks, [("a", 0), ("b", 1), ("c", 2)]);

        // One that does not end is none, nor is one in code.
        for plain in [
            "+++ a\nb",
            "+++\nb\n+++",
            "++++ a\nb\n++++",
            "c+++ a\nb\n+++",
        ] {
            assert_eq!(fold(plain), None, "{plain}");
        }
        assert_eq!(fold("```\n+++ a\nb\n+++\n```"), None);
        let after = fold("```\n+++ a\n```\n+++ b\nc\n+++").unwrap();
        assert_eq!(after.matches("<details>").count(), 1);
        assert!(after.starts_with("```\n+++ a\n```\n"));
    }
}
