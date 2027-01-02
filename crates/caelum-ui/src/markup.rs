// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Puts marks around part of a message being written, and takes them away:
//! those of Markdown, and the app's own for spoilers and colours.

use std::ops::Range;

/// How part of a text can be marked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Bold,
    Italic,
    Strike,
    /// Within a line, or around whole lines.
    Code,
    Spoiler,
    /// In a colour, as the marks name it.
    Color(&'static str),
    Link,
    /// The lines it is on, as someone else's.
    Quote,
}

/// A change to a text: what goes in place of a part of it, and what is
/// selected then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub range: Range<usize>,
    pub text: String,
    pub selected: Range<usize>,
}

/// The start of lines of code, and their end.
const FENCE: &str = "```";
/// What stands for an address to write.
const ADDRESS: &str = "https://";

/// A mark around a part of a line, as it is written there.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Pair {
    open: String,
    close: String,
}

impl Pair {
    fn same(mark: &str) -> Self {
        Pair {
            open: mark.to_owned(),
            close: mark.to_owned(),
        }
    }

    fn of(mark: Mark, inside: &str) -> Self {
        match mark {
            Mark::Bold => Self::same("**"),
            Mark::Italic => Self::same("*"),
            Mark::Strike => Self::same("~~"),
            Mark::Spoiler => Self::same("||"),
            Mark::Code if inside.contains('`') => Pair {
                open: "`` ".to_owned(),
                close: " ``".to_owned(),
            },
            Mark::Code => Self::same("`"),
            Mark::Color(name) => Pair {
                open: format!("{{{name}|"),
                close: "}".to_owned(),
            },
            Mark::Link | Mark::Quote => Self::same(""),
        }
    }

    fn is(&self, mark: Mark) -> bool {
        match mark {
            Mark::Code => self.open.starts_with('`'),
            _ => *self == Self::of(mark, ""),
        }
    }

    fn colors(&self) -> bool {
        self.open.starts_with('{')
    }
}

/// The colour that ends `before`, as in `{red|`.
fn color_before(before: &str) -> Option<&str> {
    let named = before.strip_suffix('|')?;
    let start = named.rfind('{')?;
    let name = &named[start + 1..];
    let fits = |c: char| c.is_ascii_alphanumeric() || c == '#' || c == ' ';
    (!name.is_empty() && name.chars().all(fits)).then(|| &before[start..])
}

/// The marks right around what is between `before` and `after`, the closest
/// first.
fn closest(before: &str, after: &str) -> Vec<Pair> {
    let stars = |text: &str, back: bool| match back {
        true => text.len() - text.trim_end_matches('*').len(),
        false => text.len() - text.trim_start_matches('*').len(),
    };
    match stars(before, true).min(stars(after, false)) {
        0 => {}
        1 => return vec![Pair::same("*")],
        2 => return vec![Pair::same("**")],
        _ => return vec![Pair::same("*"), Pair::same("**")],
    }
    let fixed = ["~~", "||", "`"].map(Pair::same);
    let long = Pair::of(Mark::Code, "`");
    let fixed = [long].into_iter().chain(fixed);
    for pair in fixed {
        if before.ends_with(&pair.open) && after.starts_with(&pair.close) {
            return vec![pair];
        }
    }
    match color_before(before) {
        Some(open) if after.starts_with('}') => vec![Pair {
            open: open.to_owned(),
            close: "}".to_owned(),
        }],
        _ => Vec::new(),
    }
}

/// The marks that `held` starts and ends with, the closest to what they are
/// around first. None where one ends and another starts, as in
/// `**a** and **b**`.
fn at_ends(held: &str) -> Vec<Pair> {
    let starting = held.len() - held.trim_start_matches('*').len();
    let ending = held.len() - held.trim_end_matches('*').len();
    let stars = starting.min(ending).min(3);
    if stars > 0 && held.len() > 2 * stars {
        let inside = &held[stars..held.len() - stars];
        let mut runs = inside.split(|c| c != '*').map(str::len);
        return match runs.any(|run| run == stars) {
            true => Vec::new(),
            false => closest(&held[..stars], &held[held.len() - stars..]),
        };
    }
    let color = held.find('|').and_then(|at| color_before(&held[..=at]));
    let color = color
        .filter(|open| held.starts_with(open))
        .map(|open| Pair {
            open: open.to_owned(),
            close: "}".to_owned(),
        });
    let fixed = [Mark::Code, Mark::Strike, Mark::Spoiler, Mark::Code];
    let fixed = fixed.iter().enumerate();
    let fixed = fixed.map(|(ix, &mark)| Pair::of(mark, if ix == 0 { "`" } else { "" }));
    let found = color.into_iter().chain(fixed).find(|pair| {
        let inside = held.strip_prefix(&*pair.open);
        let inside = inside.and_then(|inside| inside.strip_suffix(&*pair.close));
        inside.is_some_and(|i| !i.is_empty() && !i.contains(pair.close.trim()))
    });
    found.into_iter().collect()
}

/// A part of a line, with the marks around it.
struct Part {
    inside: Range<usize>,
    /// The closest to it first.
    marks: Vec<Pair>,
    outside: Range<usize>,
}

impl Part {
    /// What is at `range` of `text`, marks at its ends counted as such.
    fn at(text: &str, range: Range<usize>) -> Self {
        let (mut inside, mut marks) = (range.clone(), Vec::new());
        // Marks within the range, from outside in.
        loop {
            let found = at_ends(&text[inside.clone()]);
            if found.is_empty() {
                break;
            }
            let (opens, closes) = lengths(&found);
            inside = inside.start + opens..inside.end - closes;
            marks.splice(0..0, found);
        }
        let mut outside = range;
        loop {
            let found = closest(&text[..outside.start], &text[outside.end..]);
            if found.is_empty() {
                break;
            }
            let (opens, closes) = lengths(&found);
            outside = outside.start - opens..outside.end + closes;
            marks.extend(found);
        }
        Part {
            inside,
            marks,
            outside,
        }
    }

    fn has(&self, mark: Mark) -> bool {
        self.marks.iter().any(|pair| pair.is(mark))
    }

    fn set(&mut self, mark: Mark, on: bool, text: &str) {
        self.marks.retain(|pair| !pair.is(mark));
        if !on {
            return;
        }
        let pair = Pair::of(mark, &text[self.inside.clone()]);
        if matches!(mark, Mark::Color(_)) {
            self.marks.retain(|pair| !pair.colors());
        }
        match mark {
            // Within it, other marks are only characters.
            Mark::Code => self.marks.insert(0, pair),
            _ => self.marks.push(pair),
        }
    }
}

/// How long the marks are, before and after what they are around.
fn lengths(marks: &[Pair]) -> (usize, usize) {
    let sum = |side: fn(&Pair) -> &String| marks.iter().map(|pair| side(pair).len()).sum();
    (sum(|pair| &pair.open), sum(|pair| &pair.close))
}

/// The marks as they are written before something, or after it.
fn written(marks: &[Pair], before: bool) -> String {
    match before {
        true => marks.iter().rev().map(|pair| &*pair.open).collect(),
        false => marks.iter().map(|pair| &*pair.close).collect(),
    }
}

/// The parts of `range` to mark: each line of it without the spaces at its
/// ends, and without what starts an item, a heading or a quote.
fn parts(text: &str, range: Range<usize>) -> Vec<Part> {
    let mut at = range.start;
    let mut parts = Vec::new();
    for line in text[range].split_inclusive('\n') {
        let mut start = at;
        at += line.len();
        if text[..start].is_empty() || text[..start].ends_with('\n') {
            start += item_start(line);
        }
        let held = &text[start..at];
        let start = start + held.len() - held.trim_start().len();
        let end = start + held.trim().len();
        if start < end {
            parts.push(Part::at(text, start..end));
        }
    }
    parts
}

/// How long what starts a line is that is an item, a heading or a quote.
fn item_start(line: &str) -> usize {
    let mut rest = line;
    loop {
        let trimmed = rest.trim_start_matches([' ', '\t']);
        let digits = trimmed.trim_start_matches(|c: char| c.is_ascii_digit());
        let after = if digits.len() < trimmed.len() {
            digits.strip_prefix(['.', ')'])
        } else if trimmed.starts_with('#') {
            Some(trimmed.trim_start_matches('#'))
        } else {
            trimmed.strip_prefix(['-', '+', '>', '*'])
        };
        match after {
            Some(after) if after.starts_with(' ') => rest = &after[1..],
            _ => return line.len() - rest.len(),
        }
    }
}

/// Whether what is at `range` of `text` is marked that way.
pub fn has(text: &str, range: Range<usize>, mark: Mark) -> bool {
    match mark {
        Mark::Link => link_around(text, &range).is_some(),
        Mark::Quote => quoted(&text[lines(text, &range)]),
        Mark::Code if text[range.clone()].trim().contains('\n') => {
            fence_around(text, &range).is_some()
        }
        _ => {
            let parts = parts(text, range);
            !parts.is_empty() && parts.iter().all(|part| part.has(mark))
        }
    }
}

/// Marks what is at `range` of `text`, or takes the mark away if it has it.
pub fn toggle(text: &str, range: Range<usize>, mark: Mark) -> Change {
    let on = !has(text, range.clone(), mark);
    match mark {
        Mark::Link => return toggle_link(text, range),
        Mark::Quote => return toggle_quote(text, range, on),
        Mark::Code if text[range.clone()].trim().contains('\n') => {
            return toggle_fence(text, range);
        }
        _ => {}
    }
    let parts = parts(text, range.clone());
    let (Some(first), Some(last)) = (parts.first(), parts.last()) else {
        // Nothing there yet: what is written next goes inside.
        let Pair { open, close } = Pair::of(mark, "");
        let at = range.start + open.len();
        return Change {
            range,
            text: format!("{open}{close}"),
            selected: at..at,
        };
    };
    let whole = first.outside.start..last.outside.end;
    let several = parts.len() > 1;
    let (mut new, mut at, mut selected) = (String::new(), whole.start, 0..0);
    for mut part in parts {
        new.push_str(&text[at..part.outside.start]);
        at = part.outside.end;
        part.set(mark, on, text);
        new.push_str(&written(&part.marks, true));
        let start = whole.start + new.len();
        new.push_str(&text[part.inside]);
        let end = whole.start + new.len();
        new.push_str(&written(&part.marks, false));
        selected = start..end;
    }
    if several {
        // With the marks, for those of every line to be seen as such.
        selected = whole.start..whole.start + new.len();
    }
    Change {
        range: whole,
        text: new,
        selected,
    }
}

/// The link that `range` is the text of.
fn link_around(text: &str, range: &Range<usize>) -> Option<Range<usize>> {
    let address = text[range.end..].strip_prefix("](")?;
    let end = address
        .find([')', '\n'])
        .filter(|&at| address[at..].starts_with(')'))?;
    let starts = text[..range.start].ends_with('[');
    starts.then(|| range.start - 1..range.end + 2 + end + 1)
}

fn toggle_link(text: &str, range: Range<usize>) -> Change {
    let held = &text[range.clone()];
    if let Some(link) = link_around(text, &range) {
        return Change {
            selected: link.start..link.start + held.len(),
            range: link,
            text: held.to_owned(),
        };
    }
    let words = held.trim();
    let start = range.start + held.len() - held.trim_start().len();
    let range = start..start + words.len();
    let is_address = ["http://", "https://"].iter().any(|s| words.starts_with(s));
    let (text, at) = match is_address && !words.contains(char::is_whitespace) {
        // The words come next, or else the address.
        true => (format!("[]({words})"), 1..1),
        false => {
            let at = words.len() + 3;
            (format!("[{words}]({ADDRESS})"), at..at + ADDRESS.len())
        }
    };
    Change {
        range,
        text,
        selected: start + at.start..start + at.end,
    }
}

/// The whole lines that `range` is on, without the end of the last.
fn lines(text: &str, range: &Range<usize>) -> Range<usize> {
    // A selection up to the start of a line leaves that out.
    let end = match text[range.clone()].ends_with('\n') {
        true => range.end - 1,
        false => range.end,
    };
    let start = text[..range.start].rfind('\n').map_or(0, |at| at + 1);
    let end = text[end..].find('\n').map_or(text.len(), |at| end + at);
    start..end
}

fn quoted(lines: &str) -> bool {
    let mut lines = lines.lines().filter(|line| !line.trim().is_empty());
    let mut any = false;
    lines.all(|line| {
        any = true;
        line.starts_with('>')
    }) && any
}

fn toggle_quote(text: &str, range: Range<usize>, on: bool) -> Change {
    let range = lines(text, &range);
    let changed = text[range.clone()].split('\n').map(|line| match on {
        true if line.is_empty() => ">".to_owned(),
        true => format!("> {line}"),
        false => {
            let bare = line.strip_prefix('>').unwrap_or(line);
            bare.strip_prefix(' ').unwrap_or(bare).to_owned()
        }
    });
    let mut new = changed.collect::<Vec<_>>().join("\n");
    let selected = range.start..range.start + new.len();
    // A line right after a quote would belong to it.
    let next = text[range.end..].strip_prefix('\n');
    if on && next.is_some_and(|next| !next.starts_with('\n') && !next.is_empty()) {
        new.push('\n');
    }
    Change {
        range,
        text: new,
        selected,
    }
}

/// The lines of code that `range` is all of, with what marks them.
fn fence_around(text: &str, range: &Range<usize>) -> Option<Range<usize>> {
    let lines = lines(text, range);
    let before = text[..lines.start].strip_suffix('\n')?;
    let opens = before.rfind('\n').map_or(0, |at| at + 1);
    let after = text[lines.end..].strip_prefix('\n')?;
    let closes = after.lines().next()?;
    let fenced = before[opens..].starts_with(FENCE) && closes.trim_end() == FENCE;
    fenced.then(|| opens..lines.end + 1 + closes.len())
}

fn toggle_fence(text: &str, range: Range<usize>) -> Change {
    let lines = lines(text, &range);
    let held = &text[lines.clone()];
    if let Some(fenced) = fence_around(text, &range) {
        return Change {
            selected: fenced.start..fenced.start + held.len(),
            range: fenced,
            text: held.to_owned(),
        };
    }
    let start = lines.start + FENCE.len() + 1;
    Change {
        selected: start..start + held.len(),
        text: format!("{FENCE}\n{held}\n{FENCE}"),
        range: lines,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where the brackets «» are in `text`, and the text without them.
    fn selected(text: &str) -> (String, Range<usize>) {
        let (before, rest) = text.split_once('«').expect("a start");
        let (held, after) = rest.split_once('»').expect("an end");
        let range = before.len()..before.len() + held.len();
        (format!("{before}{held}{after}"), range)
    }

    /// Toggles a mark of what is selected in `text`, and returns the text
    /// with what is selected then.
    fn toggled(text: &str, mark: Mark) -> String {
        let (mut text, range) = selected(text);
        let change = toggle(&text, range, mark);
        text.replace_range(change.range, &change.text);
        text.insert(change.selected.end, '»');
        text.insert(change.selected.start, '«');
        text
    }

    #[track_caller]
    fn both_ways(mark: Mark, plain: &str, marked: &str) {
        assert_eq!(toggled(plain, mark), marked);
        assert_eq!(toggled(marked, mark), plain);
        for (text, has_it) in [(plain, false), (marked, true)] {
            let (text, range) = selected(text);
            assert_eq!(has(&text, range, mark), has_it, "{text}");
        }
    }

    #[test]
    fn a_mark_comes_and_goes() {
        both_ways(Mark::Bold, "so «very» good", "so **«very»** good");
        both_ways(Mark::Italic, "a«b»c", "a*«b»*c");
        both_ways(Mark::Strike, "«día»", "~~«día»~~");
        both_ways(Mark::Spoiler, "He «dies».", "He ||«dies»||.");
        both_ways(Mark::Code, "run «ls -l»", "run `«ls -l»`");
        both_ways(Mark::Code, "«a`b»", "`` «a`b» ``");
        both_ways(Mark::Color("red"), "a «b»", "a {red|«b»}");
    }

    #[test]
    fn marks_go_together() {
        both_ways(Mark::Italic, "**«a»**", "***«a»***");
        assert_eq!(toggled("***«a»***", Mark::Bold), "*«a»*");
        both_ways(Mark::Spoiler, "**~~«a»~~**", "||**~~«a»~~**||");
        assert_eq!(toggled("||**~~«a»~~**||", Mark::Strike), "||**«a»**||");
        // What is code stays so, whatever is around it.
        both_ways(Mark::Code, "**«a»**", "**`«a»`**");
        // One colour takes another's place.
        let blue = Mark::Color("blue");
        assert_eq!(toggled("{red|**«a»**}", blue), "{blue|**«a»**}");
        both_ways(Mark::Bold, "{red|«a»}", "**{red|«a»}**");
    }

    #[test]
    fn marks_can_be_selected_too() {
        assert_eq!(toggled("a «**b**»", Mark::Bold), "a «b»");
        assert_eq!(toggled("a «**b**»", Mark::Italic), "a ***«b»***");
        assert_eq!(toggled("«{on gold|é}»", Mark::Color("on gold")), "«é»");
        assert_eq!(toggled("«`` a`b ``»", Mark::Code), "«a`b»");
        let two = "«**a** and **b**»";
        assert_eq!(toggled(two, Mark::Strike), "~~«**a** and **b**»~~");
    }

    #[test]
    fn spaces_and_the_starts_of_lines_stay_outside() {
        assert_eq!(toggled("a« b »c", Mark::Bold), "a **«b»** c");
        assert_eq!(
            toggled("«- one\n\n2. two\n> # three»", Mark::Bold),
            "- «**one**\n\n2. **two**\n> # **three**»"
        );
        both_ways(Mark::Strike, "«one\ntwo»", "«~~one~~\n~~two~~»");
        // With one of them marked, the other gets it too.
        assert_eq!(toggled("«**a**\nb»", Mark::Bold), "«**a**\n**b**»");
    }

    #[test]
    fn with_nothing_selected_it_goes_around_what_comes_next() {
        assert_eq!(toggled("a «»", Mark::Bold), "a **«»**");
        assert_eq!(toggled("« »", Mark::Spoiler), "||«»||");
    }

    #[test]
    fn several_lines_of_code_are_a_block() {
        both_ways(
            Mark::Code,
            "see\n«fn a() {\n}»\nthere",
            "see\n```\n«fn a() {\n}»\n```\nthere",
        );
    }

    #[test]
    fn whole_lines_are_quoted() {
        assert_eq!(toggled("a\nb «c»\n\nd", Mark::Quote), "a\n«> b c»\n\nd");
        both_ways(Mark::Quote, "«a\n\nb»", "«> a\n>\n> b»");
        assert_eq!(toggled("«a»\nmine", Mark::Quote), "«> a»\n\nmine");
    }

    #[test]
    fn a_link_asks_for_what_it_lacks() {
        let page = "see [this](«https://»)";
        assert_eq!(toggled("see «this»", Mark::Link), page);
        let words = "[«»](https://a.example/b)";
        assert_eq!(toggled("«https://a.example/b»", Mark::Link), words);
        assert_eq!(toggled("[«a»](https://b.c) d", Mark::Link), "«a» d");
    }
}
