// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Formatted message text: paragraphs, quotes, code blocks and tables, with
//! bold, italic, struck-through, code and link ranges inside them.
//!
//! Matrix sends formatting as HTML, which the backend turns into [`Rich`].

use std::ops::Range;
use std::sync::Arc;

/// A message's text as blocks to show one under another.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Rich {
    pub blocks: Vec<Block>,
}

/// A paragraph, quote, code block or heading.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Block {
    pub kind: BlockKind,
    pub text: String,
    /// Styled ranges of `text`, by byte offset. They may nest and overlap.
    pub spans: Vec<Span>,
    /// How many foldable parts it is inside of (see [`BlockKind::Summary`]).
    #[serde(default)]
    pub depth: usize,
    /// Where it is in a table, if it is in one. The blocks of a table follow
    /// each other, row by row, and there can be several in a cell. An empty
    /// cell has none.
    #[serde(default)]
    pub cell: Option<Cell>,
}

/// A cell of a table, counted from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Cell {
    /// Which of the message's tables.
    pub table: usize,
    pub row: usize,
    pub column: usize,
    /// It names its column or row.
    pub header: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BlockKind {
    Paragraph,
    Quote,
    Code,
    Heading,
    /// What the part after it is about, which shows once the reader unfolds
    /// it, or from the start if it is `open`. That part is the blocks up to
    /// the next one that is no deeper than this.
    Summary {
        open: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Span {
    pub range: Range<usize>,
    pub style: Style,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Style {
    Bold,
    Italic,
    Underline,
    Strike,
    /// Small and raised, as the 2 in x².
    Superscript,
    /// Small and lowered, as the 2 in H₂O.
    Subscript,
    Code,
    /// A link to this address.
    Link(String),
    /// A custom emoji: the picture by this key, which the text (its
    /// `:shortcode:`) stands for.
    Emoticon(String),
    /// Hidden until the reader asks to see it.
    Spoiler,
    /// In a color its sender chose, as `0xRRGGBB`.
    Color(u32),
    /// On such a color.
    Background(u32),
    /// A formula, which the text is the TeX of.
    Math(Arc<Formula>),
    /// A picture among the text, which stands for it.
    Picture(Arc<TextPicture>),
}

/// A formula and its drawing.
#[derive(Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Formula {
    pub tex: String,
    /// It takes a line of its own, rather than being among words.
    pub own_line: bool,
    /// The drawing, in black: an SVG as wide and as tall as the formula.
    pub svg: String,
    /// In thousandths of the text's size, as are the others.
    pub width: u32,
    /// How far it reaches above the line that text stands on.
    pub height: i32,
    /// How far it reaches below that line.
    pub depth: i32,
}

impl Formula {
    /// How wide a formula among words can be, in thousandths of the text's
    /// size. Wider ones take a line of their own.
    pub const WIDEST_AMONG_WORDS: u32 = 10_000;
}

/// A picture among formatted text.
#[derive(Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TextPicture {
    pub key: String,
    /// It takes a line of its own, rather than being among words.
    pub own_line: bool,
    /// How large its sender would have it, in pixels.
    pub width: Option<u32>,
    pub height: Option<u32>,
}

/// What stands for hidden text where it cannot be revealed: room lists,
/// quotes and notifications.
pub const HIDDEN: &str = "[spoiler]";

/// The mark around hidden text in what people write: `||like this||`.
pub const SPOILER_MARK: &str = "||";

impl Block {
    pub fn new(kind: BlockKind, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
            spans: Vec::new(),
            depth: 0,
            cell: None,
        }
    }

    /// The formula or picture that is all of this block, on a line of its
    /// own.
    pub fn figure(&self) -> Option<&Style> {
        let whole = 0..self.text.len();
        let mut all = self.spans.iter().filter(|span| span.range == whole);
        all.find_map(|span| match &span.style {
            Style::Math(formula) if formula.own_line => Some(&span.style),
            Style::Picture(picture) if picture.own_line => Some(&span.style),
            _ => None,
        })
    }

    /// Whether this is text that others can stand beside: not in a table, and
    /// not all formula or picture.
    pub fn is_paragraph(&self) -> bool {
        self.kind == BlockKind::Paragraph && self.cell.is_none() && self.figure().is_none()
    }

    /// Marks the links written in the text that no span links yet.
    pub fn find_links(&mut self) {
        if self.kind == BlockKind::Code {
            return;
        }
        for range in crate::links::all_links(&self.text) {
            let linked = self.spans.iter().any(|s| {
                matches!(s.style, Style::Link(_) | Style::Code | Style::Math(_))
                    && s.range.start < range.end
                    && range.start < s.range.end
            });
            if !linked {
                let url = self.text[range.clone()].to_owned();
                self.spans.push(Span {
                    range,
                    style: Style::Link(url),
                });
            }
        }
        self.spans.sort_by_key(|s| (s.range.start, s.range.end));
    }
}

impl Block {
    /// The hidden ranges of the text, in order and apart from each other.
    pub fn spoilers(&self) -> Vec<Range<usize>> {
        let mut ranges: Vec<Range<usize>> = self
            .spans
            .iter()
            .filter(|s| s.style == Style::Spoiler && !s.range.is_empty())
            .filter(|s| self.text.get(s.range.clone()).is_some())
            .map(|s| s.range.clone())
            .collect();
        ranges.sort_by_key(|r| r.start);
        ranges.dedup_by(|later, kept| {
            let joins = later.start <= kept.end;
            if joins {
                kept.end = kept.end.max(later.end);
            }
            joins
        });
        ranges
    }

    fn with_hidden_spoilers(&self) -> Self {
        let spoilers = self.spoilers();
        if spoilers.is_empty() {
            return self.clone();
        }
        let mut text = String::new();
        let mut spans = Vec::new();
        // Where each byte offset outside the hidden ranges ends up.
        let mut shifts: Vec<(usize, isize)> = vec![(0, 0)];
        let mut at = 0;
        for range in &spoilers {
            text.push_str(&self.text[at..range.start]);
            let start = text.len();
            text.extend(
                self.text[range.clone()]
                    .chars()
                    .map(|c| if c.is_whitespace() { c } else { '•' }),
            );
            spans.push(Span {
                range: start..text.len(),
                style: Style::Spoiler,
            });
            shifts.push((range.end, text.len() as isize - range.end as isize));
            at = range.end;
        }
        text.push_str(&self.text[at..]);
        let moved = |offset: usize| {
            let (_, shift) = shifts
                .iter()
                .rev()
                .find(|(from, _)| *from <= offset)
                .expect("starts at 0");
            offset.saturating_add_signed(*shift)
        };
        for span in self.spans.iter().filter(|s| s.style != Style::Spoiler) {
            // The parts of the span outside every hidden range.
            let mut start = span.range.start;
            for hidden in &spoilers {
                if hidden.end <= start || hidden.start >= span.range.end {
                    continue;
                }
                if start < hidden.start {
                    spans.push(Span {
                        range: moved(start)..moved(start) + (hidden.start - start),
                        style: span.style.clone(),
                    });
                }
                start = hidden.end;
            }
            if start < span.range.end {
                spans.push(Span {
                    range: moved(start)..moved(start) + (span.range.end - start),
                    style: span.style.clone(),
                });
            }
        }
        spans.sort_by_key(|s| (s.range.start, s.range.end));
        Self {
            kind: self.kind,
            text,
            spans,
            depth: self.depth,
            cell: self.cell,
        }
    }
}

/// The ranges of `text` marked as hidden, marks included. There is no
/// space just inside the marks, so that `a || b || c` stays as it is.
pub fn marked_spoilers(text: &str) -> Vec<Range<usize>> {
    let mark = SPOILER_MARK.len();
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(start) = text[at..].find(SPOILER_MARK).map(|i| at + i) {
        let inside = start + mark;
        let opens = text[inside..]
            .chars()
            .next()
            .is_some_and(|c| !c.is_whitespace() && c != '|');
        let close = opens.then(|| {
            text[inside..]
                .match_indices(SPOILER_MARK)
                .map(|(i, _)| inside + i)
                .find(|&end| {
                    text[inside..end]
                        .chars()
                        .next_back()
                        .is_some_and(|c| !c.is_whitespace())
                })
        });
        match close.flatten() {
            Some(end) => {
                found.push(start..end + mark);
                at = end + mark;
            }
            None => at = inside,
        }
    }
    found
}

impl Rich {
    /// The custom emoji of a message that holds nothing else, as their
    /// picture's key and their text, in order; `None` for any other
    /// message, and for hidden ones.
    pub fn only_emoticons(&self) -> Option<Vec<(&str, &str)>> {
        if self.has_spoilers() {
            return None;
        }
        let [block] = self.blocks.as_slice() else {
            return None;
        };
        if !block.is_paragraph() {
            return None;
        }
        let mut emoticons: Vec<_> = block
            .spans
            .iter()
            .filter_map(|span| match &span.style {
                Style::Emoticon(key) => Some((span.range.clone(), key.as_str())),
                _ => None,
            })
            .collect();
        emoticons.sort_by_key(|(range, _)| range.start);
        let mut at = 0;
        let mut found = Vec::new();
        for (range, key) in emoticons {
            let text = block.text.get(range.clone())?;
            if range.start < at || !block.text[at..range.start].trim().is_empty() {
                return None;
            }
            found.push((key, text));
            at = range.end;
        }
        (!found.is_empty() && block.text[at..].trim().is_empty()).then_some(found)
    }

    /// The keys of the custom emoji pictures in the text.
    pub fn emoticon_keys(&self) -> impl Iterator<Item = &String> {
        self.blocks
            .iter()
            .flat_map(|block| &block.spans)
            .filter_map(|span| match &span.style {
                Style::Emoticon(key) => Some(key),
                _ => None,
            })
    }

    /// The keys of the other pictures in the text.
    pub fn picture_keys(&self) -> impl Iterator<Item = &String> {
        self.blocks
            .iter()
            .flat_map(|block| &block.spans)
            .filter_map(|span| match &span.style {
                Style::Picture(picture) => Some(&picture.key),
                _ => None,
            })
    }

    /// Text without formatting, with its links marked.
    pub fn plain(text: &str) -> Self {
        let mut block = Block::new(BlockKind::Paragraph, text);
        block.find_links();
        Self {
            blocks: vec![block],
        }
    }

    /// Whether any of the text is hidden until asked for.
    pub fn has_spoilers(&self) -> bool {
        self.blocks.iter().any(|block| !block.spoilers().is_empty())
    }

    /// The text with each hidden part written as `replace` says.
    fn replace_spoilers(&self, replace: impl Fn(&str) -> String) -> String {
        let mut out = String::new();
        let mut before: Option<&Block> = None;
        for block in &self.blocks {
            if let Some(before) = before {
                // The cells of a row stay on one line.
                let row = |block: &Block| block.cell.map(|cell| (cell.table, cell.row));
                let beside = row(block).is_some() && row(block) == row(before);
                out.push_str(if beside { " | " } else { "\n" });
            }
            before = Some(block);
            let mut at = 0;
            for range in block.spoilers() {
                out.push_str(&block.text[at..range.start]);
                out.push_str(&replace(&block.text[range.clone()]));
                at = range.end;
            }
            out.push_str(&block.text[at..]);
        }
        out
    }

    /// The text for places that cannot reveal its hidden parts.
    pub fn masked_text(&self) -> String {
        self.replace_spoilers(|_| HIDDEN.to_owned())
    }

    /// The text with its hidden parts marked as people write them.
    pub fn marked_text(&self) -> String {
        self.replace_spoilers(|secret| format!("{SPOILER_MARK}{secret}{SPOILER_MARK}"))
    }

    /// The text to show while its hidden parts stay hidden: dots stand for
    /// their characters, so neither selecting nor reading it out gives them
    /// away, and what is styled inside them is dropped.
    pub fn with_hidden_spoilers(&self) -> Self {
        Self {
            blocks: self
                .blocks
                .iter()
                .map(Block::with_hidden_spoilers)
                .collect(),
        }
    }

    /// Its words on one line.
    pub fn words(&self) -> String {
        let words = self.blocks.iter().flat_map(|b| b.text.split_whitespace());
        words.collect::<Vec<_>>().join(" ")
    }

    /// The blocks to show, with their places among all, where the summaries
    /// at the places in `turned` are folded if they start out open, and the
    /// other way round. Each summary comes with whether it is open.
    pub fn unfolded(
        &self,
        turned: impl Fn(usize) -> bool,
    ) -> impl Iterator<Item = (usize, &Block, bool)> {
        // The depth of the folded summary whose part is being passed.
        let mut folded = None;
        self.blocks
            .iter()
            .enumerate()
            .filter_map(move |(ix, block)| {
                if folded.is_some_and(|depth| block.depth > depth) {
                    return None;
                }
                let open = match block.kind {
                    BlockKind::Summary { open } => open != turned(ix),
                    _ => true,
                };
                folded = (!open).then_some(block.depth);
                Some((ix, block, open))
            })
    }

    /// Whether this is one paragraph with nothing styled in it.
    pub fn is_plain(&self) -> bool {
        matches!(self.blocks.as_slice(), [b] if b.is_paragraph() && b.spans.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `text` with the emoticons named in it, each by its text.
    fn with_emoticons(text: &str, emoticons: &[&str]) -> Rich {
        let mut block = Block::new(BlockKind::Paragraph, text);
        for name in emoticons {
            let start = text.find(name).unwrap();
            block.spans.push(Span {
                range: start..start + name.len(),
                style: Style::Emoticon(format!("mxc://example.org/{}", name.trim_matches(':'))),
            });
        }
        Rich {
            blocks: vec![block],
        }
    }

    #[test]
    fn messages_of_custom_emoji_alone_are_told_apart() {
        let rich = with_emoticons(" :blob: :cat:", &[":cat:", ":blob:"]);
        assert_eq!(
            rich.only_emoticons(),
            Some(vec![
                ("mxc://example.org/blob", ":blob:"),
                ("mxc://example.org/cat", ":cat:")
            ])
        );
        assert_eq!(rich.emoticon_keys().count(), 2);
        assert_eq!(
            with_emoticons("hi :blob:", &[":blob:"]).only_emoticons(),
            None
        );
        assert_eq!(
            with_emoticons(":blob: hi", &[":blob:"]).only_emoticons(),
            None
        );
        assert_eq!(Rich::plain("just text").only_emoticons(), None);
        let mut quoted = with_emoticons(":blob:", &[":blob:"]);
        quoted.blocks[0].kind = BlockKind::Quote;
        assert_eq!(quoted.only_emoticons(), None);
    }

    fn spans(rich: &Rich) -> Vec<(&str, Style)> {
        let block = &rich.blocks[0];
        block
            .spans
            .iter()
            .map(|s| (&block.text[s.range.clone()], s.style.clone()))
            .collect()
    }

    #[test]
    fn plain_text_marks_links() {
        let rich = Rich::plain("see https://example.org/a, then");
        assert_eq!(
            spans(&rich),
            vec![(
                "https://example.org/a",
                Style::Link("https://example.org/a".into())
            )]
        );
    }

    #[test]
    fn hidden_text_is_marked_in_pairs_without_inner_spaces() {
        let marked = |text: &str| -> Vec<String> {
            marked_spoilers(text)
                .into_iter()
                .map(|r| text[r].to_owned())
                .collect()
        };
        assert_eq!(marked("a ||b c|| d ||e||"), ["||b c||", "||e||"]);
        for text in ["a || b || c", "||", "||||", "||open", "|| no||"] {
            assert!(marked(text).is_empty(), "{text}");
        }
    }

    #[test]
    fn hidden_text_does_not_show_until_asked_for() {
        let mut block = Block::new(BlockKind::Paragraph, "it was https://e.org/é here ok");
        let secret = "https://e.org/é here";
        let start = block.text.find(secret).unwrap();
        block.spans.push(Span {
            range: start..start + secret.len(),
            style: Style::Spoiler,
        });
        block.spans.push(Span {
            range: 3..block.text.len(),
            style: Style::Bold,
        });
        block.find_links();
        let rich = Rich {
            blocks: vec![block],
        };
        assert!(rich.has_spoilers());
        assert_eq!(rich.masked_text(), "it was [spoiler] ok");
        assert_eq!(rich.marked_text(), format!("it was ||{secret}|| ok"));
        let hidden = rich.with_hidden_spoilers();
        assert_eq!(hidden.blocks[0].text, "it was ••••••••••••••• •••• ok");
        assert_eq!(
            spans(&hidden),
            vec![
                ("was ", Style::Bold),
                ("••••••••••••••• ••••", Style::Spoiler),
                (" ok", Style::Bold),
            ]
        );
    }

    #[test]
    fn the_cells_of_a_row_stay_on_one_line() {
        let cells = [(0, 0, "Who"), (0, 1, "Won"), (1, 0, "Ana"), (1, 1, "yes")];
        let mut rich = Rich::plain("Results");
        rich.blocks.extend(cells.map(|(row, column, text)| Block {
            cell: Some(Cell {
                table: 0,
                row,
                column,
                header: row == 0,
            }),
            ..Block::new(BlockKind::Paragraph, text)
        }));
        rich.blocks[4].spans.push(Span {
            range: 0..3,
            style: Style::Spoiler,
        });
        assert_eq!(rich.masked_text(), "Results\nWho | Won\nAna | [spoiler]");
        // What is hidden stays in its place.
        let hidden = rich.with_hidden_spoilers();
        assert_eq!(hidden.blocks[4].text, "•••");
        assert_eq!(hidden.blocks[4].cell, rich.blocks[4].cell);
    }
}
