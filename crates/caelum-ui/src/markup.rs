// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Puts marks around part of a message being written, and takes them away:
//! those of Markdown, and the app's own for spoilers and colours.

use std::ops::Range;

use caelum_core::markup::{SPOILER_MARK, marked_spoilers};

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
/// What other marks around words are made of.
const EMPHASIS: [char; 3] = ['*', '~', '_'];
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
            Mark::Spoiler => Self::same(SPOILER_MARK),
            Mark::Code => Self::code(inside),
            Mark::Color(name) => Pair {
                open: format!("{{{name}|"),
                close: "}".to_owned(),
            },
            Mark::Link | Mark::Quote => Self::same(""),
        }
    }

    /// Around code: more backticks than `inside` has in a row, which would
    /// end it otherwise.
    fn code(inside: &str) -> Self {
        Self::ticks(longest_ticks(inside) + 1)
    }

    /// The same for code that comes after `before` in its line, where as many
    /// backticks may be that end nothing yet.
    fn code_after(before: &str, inside: &str) -> Self {
        let fewest = longest_ticks(inside) + 1;
        let most = fewest.max(longest_ticks(before) + 1);
        let pairs = (fewest..most).map(Self::ticks);
        let mut fitting = pairs.filter(|Pair { open, close }| {
            let line = format!("{before}{open}{inside}{close}");
            let start = before.len() + open.len();
            code_in(&line).iter().any(|code| code.inside.start == start)
        });
        fitting.next().unwrap_or_else(|| Self::ticks(most))
    }

    fn ticks(count: usize) -> Self {
        let marks = "`".repeat(count);
        match count {
            1 => Self::same(&marks),
            _ => Pair {
                open: format!("{marks} "),
                close: format!(" {marks}"),
            },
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

/// How many backticks `text` has in a row at most.
fn longest_ticks(text: &str) -> usize {
    text.split(|c| c != '`').map(str::len).max().unwrap_or(0)
}

/// Code within a line, in which nothing else is a mark.
#[derive(Debug, PartialEq, Eq)]
struct Code {
    inside: Range<usize>,
    pair: Pair,
}

impl Code {
    fn outside(&self) -> Range<usize> {
        self.inside.start - self.pair.open.len()..self.inside.end + self.pair.close.len()
    }
}

/// The code in a line: from some backticks to the next that are as many.
fn code_in(line: &str) -> Vec<Code> {
    // Where there are backticks, and how many.
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for (at, _) in line.match_indices('`') {
        match runs.last_mut() {
            Some((start, count)) if *start + *count == at => *count += 1,
            _ => runs.push((at, 1)),
        }
    }
    let (mut found, mut ix, mut read) = (Vec::new(), 0, 0);
    while let Some(&(mut start, mut count)) = runs.get(ix) {
        ix += 1;
        // Outside of code, a backslash makes the first of them text.
        let before = &line[read..start];
        let slashes = before.len() - before.trim_end_matches('\\').len();
        if slashes % 2 == 1 {
            (start, count) = (start + 1, count - 1);
        }
        let ends = runs[ix..].iter().position(|run| run.1 == count);
        let Some(end) = ends.map(|n| ix + n) else {
            continue;
        };
        ix = end + 1;
        read = runs[end].0 + count;
        let held = &line[start + count..runs[end].0];
        // One space at each end is no part of it.
        let spaced = held.len() > 2 && held.starts_with(' ') && held.ends_with(' ');
        let space = if spaced { " " } else { "" };
        let marks = "`".repeat(count);
        found.push(Code {
            inside: start + count + space.len()..runs[end].0 - space.len(),
            pair: Pair {
                open: format!("{marks}{space}"),
                close: format!("{space}{marks}"),
            },
        });
    }
    found
}

/// A line without the code in it.
fn without_code(line: &str) -> String {
    let (mut rest, mut at) = (String::new(), 0);
    for code in code_in(line) {
        rest.push_str(&line[at..code.outside().start]);
        at = code.outside().end;
    }
    rest.push_str(&line[at..]);
    rest
}

/// The colour that ends `before`, as in `{red|`.
fn color_before(before: &str) -> Option<&str> {
    let named = before.strip_suffix('|')?;
    let start = named.rfind('{')?;
    let name = &named[start + 1..];
    let fits = |c: char| c.is_ascii_alphanumeric() || c == '#' || c == ' ';
    (!name.is_empty() && name.chars().all(fits)).then(|| &before[start..])
}

/// What of `text` is hidden once it is sent, with the marks. They go in pairs
/// from its start on.
fn spoilers(text: &str) -> Vec<Range<usize>> {
    marked_spoilers(&with_blank_code(text))
}

/// All ways in which `text` may be read once it is sent, each as its spoilers.
/// Their marks go by what is right beside them in the HTML. Other marks are
/// gone there, if they are any, and so are new lines in a message that has
/// none of those.
fn readings(text: &str) -> [Vec<Range<usize>>; 4] {
    let plain = with_blank_code(text);
    let without = |gone: &[char]| -> Vec<_> {
        // What is left, and where each byte of it is.
        let (mut left, mut places) = (String::new(), Vec::new());
        for (at, c) in plain.char_indices() {
            let text = EMPHASIS.contains(&c) && escapes(&plain[..at]);
            if text || !gone.contains(&c) {
                left.push(c);
                places.extend(at..at + c.len_utf8());
            }
        }
        let found = marked_spoilers(&left).into_iter();
        found
            .map(|s| places[s.start]..places[s.end - 1] + 1)
            .collect()
    };
    [&[][..], &['\n'], &EMPHASIS, &['\n', '*', '~', '_']].map(without)
}

/// `text` with other characters for those in code, where none is a mark. Each
/// that is left stays where it is.
fn with_blank_code(text: &str) -> String {
    let mut code: Vec<_> = blocks(text).into_iter().map(|b| b.outside).collect();
    // Code goes on over the lines of a paragraph.
    let (mut starts, mut at, mut in_block) = (vec![0], 0, false);
    for line in text.split_inclusive('\n') {
        let was_in_block = in_block;
        in_block = code.iter().any(|block| block.contains(&at));
        if in_block || was_in_block || line.trim().is_empty() || item_start(line) > 0 {
            starts.push(at);
        }
        at += line.len();
    }
    starts.push(at);
    for paragraph in starts.windows(2) {
        let found = code_in(&text[paragraph[0]..paragraph[1]]).into_iter();
        code.extend(found.map(|code| {
            let code = code.outside();
            paragraph[0] + code.start..paragraph[0] + code.end
        }));
    }
    let mut plain = text.as_bytes().to_vec();
    for range in code {
        plain[range].fill(b'x');
    }
    String::from_utf8(plain).expect("whole characters were replaced")
}

/// Whether what follows `before` is text, as the backslash before it says.
fn escapes(before: &str) -> bool {
    (before.len() - before.trim_end_matches('\\').len()) % 2 == 1
}

/// `count` asterisks as marks, the closest to what they are around first.
fn stars(count: usize) -> Vec<Pair> {
    match count {
        0 => Vec::new(),
        1 => vec![Pair::same("*")],
        2 => vec![Pair::same("**")],
        _ => vec![Pair::same("*"), Pair::same("**")],
    }
}

/// The marks right around `range` of `text`, the closest first, but for those
/// of code. `hidden` are its [`spoilers`].
fn closest(text: &str, range: &Range<usize>, hidden: &[Range<usize>]) -> Vec<Pair> {
    let (before, after) = (&text[..range.start], &text[range.end..]);
    let bare = before.trim_end_matches('*');
    let opening = before.len() - bare.len();
    let opening = opening - opening.min(escapes(bare).into());
    let closing = match escapes(&text[..range.end]) {
        true => 0,
        false => after.len() - after.trim_start_matches('*').len(),
    };
    let found = stars(opening.min(closing));
    if !found.is_empty() {
        return found;
    }
    if let Some(bare) = before.strip_suffix("~~")
        && after.starts_with("~~")
        && !escapes(bare)
        && !escapes(&text[..range.end])
    {
        return vec![Pair::same("~~")];
    }
    let mark = SPOILER_MARK.len();
    if range.start >= mark && hidden.contains(&(range.start - mark..range.end + mark)) {
        return vec![Pair::same(SPOILER_MARK)];
    }
    match color_before(before) {
        Some(open) if after.starts_with('}') => vec![Pair {
            open: open.to_owned(),
            close: "}".to_owned(),
        }],
        _ => Vec::new(),
    }
}

/// The marks that `range` of `text` starts and ends with, the closest to what
/// they are around first, but for those of code. None where one ends and
/// another starts, as in `**a** and **b**`. `hidden` are its [`spoilers`].
fn at_ends(text: &str, range: &Range<usize>, hidden: &[Range<usize>]) -> Vec<Pair> {
    let held = &text[range.clone()];
    if hidden.contains(range) {
        return vec![Pair::same(SPOILER_MARK)];
    }
    let starts = !escapes(&text[..range.start]);
    let starting = held.len() - held.trim_start_matches('*').len();
    let bare = held.trim_end_matches('*');
    let ending = held.len() - bare.len();
    let ending = ending - ending.min(escapes(bare).into());
    let count = starting.min(ending).min(3);
    if starts && count > 0 && held.len() > 2 * count {
        let inside = &held[count..held.len() - count];
        if inside != inside.trim() {
            // Beside a space they are text.
            return Vec::new();
        }
        let inside = without_code(inside);
        // An escaped one is no part of a mark.
        let inside = inside.replace("\\\\", "").replace("\\*", "");
        let mut runs = inside.split(|c| c != '*').map(str::len);
        return match runs.any(|run| run == count) {
            true => Vec::new(),
            false => stars(count),
        };
    }
    let color = held.find('|').and_then(|at| color_before(&held[..=at]));
    let color = color
        .filter(|open| held.starts_with(open))
        .map(|open| Pair {
            open: open.to_owned(),
            close: "}".to_owned(),
        });
    let strike = starts.then(|| Pair::same("~~"));
    let found = color.into_iter().chain(strike).find(|pair| {
        let inside = held.strip_prefix(&*pair.open);
        let inside = inside.and_then(|inside| inside.strip_suffix(&*pair.close));
        inside.is_some_and(|i| {
            let beside_spaces = !pair.colors() && i != i.trim();
            !i.is_empty() && !beside_spaces && !without_code(i).contains(&pair.close)
        })
    });
    found.into_iter().collect()
}

/// A part of a line, with the marks around it.
struct Part {
    inside: Range<usize>,
    /// The closest to it first.
    marks: Vec<Pair>,
    outside: Range<usize>,
    /// A space goes before the marks, which would belong to what is there
    /// otherwise.
    apart: bool,
    /// What goes in place of what is inside, if it is not to stay as it is.
    written: Option<String>,
}

impl Part {
    /// What is at `range` of a line of `text`, marks at its ends counted as
    /// such. Part of some code stands for all of it, as only all of it can be
    /// marked. `hidden` are the [`spoilers`] of `text`.
    fn at(text: &str, range: Range<usize>, hidden: &[Range<usize>]) -> Self {
        let range = with_whole_code(text, range);
        let (mut inside, mut marks) = (range.clone(), Vec::<Pair>::new());
        // Marks within the range, from outside in.
        while !marks.iter().any(|pair| pair.is(Mark::Code)) {
            let held = &text[inside.clone()];
            let code = code_in(held).into_iter().next();
            if let Some(code) = code.filter(|code| code.outside() == (0..held.len())) {
                inside = inside.start + code.inside.start..inside.start + code.inside.end;
                marks.insert(0, code.pair);
                break;
            }
            let found = at_ends(text, &inside, hidden);
            if found.is_empty() {
                break;
            }
            let (opens, closes) = lengths(&found);
            inside = inside.start + opens..inside.end - closes;
            marks.splice(0..0, found);
        }
        let mut outside = range;
        loop {
            let found = closest(text, &outside, hidden);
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
            apart: false,
            written: None,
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
            Mark::Code => {
                if self.marks.is_empty() {
                    self.inside = clear_of_ticks(text, self.inside.clone());
                    self.outside = self.inside.clone();
                }
                let line = lines(text, &self.inside);
                let before = &text[line.start..self.inside.start];
                let pair = Pair::code_after(before, &text[self.inside.clone()]);
                self.marks.insert(0, pair);
            }
            _ => self.marks.push(pair),
        }
    }
}

/// `range` of a line of `text`, with all of the code that it has a part of.
fn with_whole_code(text: &str, range: Range<usize>) -> Range<usize> {
    let line = lines(text, &range);
    let mut whole = range.clone();
    for code in code_in(&text[line.clone()]) {
        let code = code.outside();
        let (start, end) = (line.start + code.start, line.start + code.end);
        if start < range.end && range.start < end {
            whole = whole.start.min(start)..whole.end.max(end);
        }
    }
    whole
}

/// `range` of a line of `text`, with what is beside it that backticks around
/// it would belong to: a backslash before them, or other backticks.
fn clear_of_ticks(text: &str, range: Range<usize>) -> Range<usize> {
    let line = lines(text, &range);
    let mut range = range;
    loop {
        let before = &text[line.start..range.start];
        let after = &text[range.end..line.end];
        let slashes = |text: &str| text.len() - text.trim_end_matches('\\').len();
        let bare = before.trim_end_matches('`');
        let mut ticks = before.len() - bare.len();
        // The first of them is text after a backslash.
        ticks -= ticks.min(slashes(bare) % 2);
        let start = range.start - ticks - slashes(before) % 2;
        let end = range.end + after.len() - after.trim_start_matches('`').len();
        let wider = with_whole_code(text, start..end);
        if wider == range {
            return range;
        }
        range = wider;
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
    parts_within(text, range, &spoilers(text))
}

/// The same where `hidden` is taken for the [`spoilers`] of `text`.
fn parts_within(text: &str, range: Range<usize>, hidden: &[Range<usize>]) -> Vec<Part> {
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
            parts.push(Part::at(text, start..end, hidden));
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
        Mark::Code if in_lines(text, &range) => fence_around(text, &range).is_some(),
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
        Mark::Code if in_lines(text, &range) => return toggle_fence(text, range),
        Mark::Spoiler if on => return hide(text, &range),
        _ => {}
    }
    let mut parts = parts(text, range.clone());
    for part in &mut parts {
        part.set(mark, on, text);
    }
    change_of(text, &parts).map_or_else(
        || {
            // Nothing there yet: what is written next goes inside.
            let Pair { open, close } = Pair::of(mark, "");
            let at = range.start + open.len();
            Change {
                range,
                text: format!("{open}{close}"),
                selected: at..at,
            }
        },
        |(change, _)| change,
    )
}

/// Writes the parts of `text` with the marks they have now. Also returns where
/// what is inside each of them starts then. `None` without any.
fn change_of(text: &str, parts: &[Part]) -> Option<(Change, Vec<usize>)> {
    let (first, last) = (parts.first()?, parts.last()?);
    let whole = first.outside.start..last.outside.end;
    let several = parts.len() > 1;
    let (mut new, mut at, mut selected) = (String::new(), whole.start, 0..0);
    let mut starts = Vec::new();
    for part in parts {
        new.push_str(&text[at..part.outside.start]);
        at = part.outside.end;
        if part.apart {
            new.push(' ');
        }
        new.push_str(&written(&part.marks, true));
        let start = whole.start + new.len();
        starts.push(start);
        new.push_str(match &part.written {
            Some(written) => written,
            None => &text[part.inside.clone()],
        });
        let end = whole.start + new.len();
        new.push_str(&written(&part.marks, false));
        selected = start..end;
    }
    if several {
        // With the marks, for those of every line to be seen as such.
        selected = whole.start..whole.start + new.len();
    }
    let change = Change {
        range: whole,
        text: new,
        selected,
    };
    Some((change, starts))
}

/// Hides what is at `range` of `text`, together with any spoiler that it has a
/// part of: marks within those, or in between, would show what was hidden.
/// Without anything there yet, what is written next will be.
fn hide(text: &str, range: &Range<usize>) -> Change {
    if text[range.clone()].trim().is_empty() {
        return hide_next(text, range.end);
    }
    let hidden = readings(text);
    if text.matches(SPOILER_MARK).count() > 1 && has_open_code(text) {
        return unchanged(text, range.clone());
    }
    let all = hidden.iter().flatten().fold(range.clone(), |all, s| {
        all.start.min(s.start)..all.end.max(s.end)
    });
    // Rather all that is hidden in one than some of it no more.
    let mut ways = Vec::new();
    for whole in [range, &all] {
        for (ix, spoilers) in hidden.iter().enumerate() {
            if !hidden[..ix].contains(spoilers) {
                let change = hide_with(text, whole, spoilers);
                if hides(text, Some(range), &change, true) {
                    return change;
                }
                ways.push(change);
            }
        }
    }
    // The readings of some texts do not agree from the start. Nor can all be
    // hidden where some is in a block of code. Nothing is done if any of it
    // would show what was hidden.
    for (range, always) in [(Some(range), false), (None, true), (None, false)] {
        let mut ways = ways.iter();
        if let Some(change) = ways.find(|change| hides(text, range, change, always)) {
            return change.clone();
        }
    }
    unchanged(text, range.clone())
}

/// Whether long code starts within a line of `text` and does not end there, as
/// in `- ` and a fence: which marks are part of it is not known here. A line
/// may start with the mark of a spoiler, which goes when another is made.
fn has_open_code(text: &str) -> bool {
    text.lines().any(|line| {
        let line = without_code(line);
        let code = line.trim_start_matches(is_loose);
        code.trim_start_matches('`').contains(FENCE)
    })
}

/// Where the sign is that makes an item, a heading, a quote or a block of code
/// of the line that `text` starts with.
fn line_sign(text: &str) -> Option<usize> {
    let line = text.lines().next().unwrap_or_default();
    let bare = line.trim_start_matches([' ', '\t']);
    let block = bare.starts_with(FENCE) || bare.starts_with("~~~");
    let digits = bare.trim_start_matches(|c: char| c.is_ascii_digit());
    let digits = if block { bare } else { digits };
    (block || item_start(line) > 0).then(|| line.len() - digits.len())
}

/// Whether all that was hidden in `text` still is after `change`, and what is
/// at `range` too: in the same reading, or `always`, in all of them.
fn hides(text: &str, range: Option<&Range<usize>>, change: &Change, always: bool) -> bool {
    let mut new = text.to_owned();
    new.replace_range(change.range.clone(), &change.text);
    // For each character that is neither part of a mark nor a space, whether
    // it is in one of `hidden`. Hiding changes only others.
    let all = |text: &str, hidden: &[Range<usize>]| -> Vec<bool> {
        let kept = |c: char| !is_loose(c) && !['`', '\\'].contains(&c) && !EMPHASIS.contains(&c);
        let places = text.char_indices().filter(|(_, c)| kept(*c));
        let is_hidden = |at: usize| hidden.iter().any(|s| s.contains(&at));
        places.map(|(at, _)| is_hidden(at)).collect()
    };
    let mut wanted = readings(text);
    if always {
        // A new mark can turn a message without others into one with some,
        // which is read in another way.
        let any = wanted.concat();
        wanted.fill(any);
    }
    wanted.iter_mut().zip(readings(&new)).all(|(wanted, is)| {
        wanted.extend(range.cloned());
        let (wanted, is) = (all(text, wanted), all(&new, &is));
        wanted.iter().zip(&is).all(|(wanted, is)| *is || !wanted)
    })
}

/// Hides what is at `range` of `text`, where `hidden` are its spoilers.
fn hide_with(text: &str, range: &Range<usize>, hidden: &[Range<usize>]) -> Change {
    let mark = SPOILER_MARK.len();
    // Marks between backticks or lines would make others of them.
    let (mut start, mut end) = (range.start, range.end);
    // Nor does one go between a backslash and what it is for.
    if escapes(&text[..start]) {
        start -= 1;
    }
    if escapes(&text[..end]) {
        end += text[end..].chars().next().map_or(0, char::len_utf8);
    }
    for c in ['`', '|', '*'] {
        if text[start..].starts_with(c) {
            start = text[..start].trim_end_matches(c).len();
        }
        if text[..end].ends_with(c) {
            end = text.len() - text[end..].trim_start_matches(c).len();
        }
    }
    let touches = |s: &Range<usize>| s.start < end && start < s.end;
    let mut whole = start..end;
    for spoiler in hidden {
        if touches(spoiler) {
            whole = whole.start.min(spoiler.start)..whole.end.max(spoiler.end);
        }
    }
    // All of it without the marks of its spoilers.
    let (mut held, mut at) = (String::new(), whole.start);
    for spoiler in hidden {
        if spoiler.start < whole.start || spoiler.end > whole.end {
            continue;
        }
        for mark in [spoiler.start, spoiler.end - mark] {
            held.push_str(&text[at..mark]);
            at = mark + SPOILER_MARK.len();
            // Backticks on both sides of it are not one mark.
            if text[..mark].ends_with('`') && text[at..].starts_with('`') {
                held.push(' ');
            }
            // Nor does an item or a block of code start where it was.
            let line = match held.rsplit_once('\n') {
                Some((_, line)) => line.trim().is_empty(),
                None => {
                    let before = text[..whole.start].rsplit('\n').next();
                    held.trim().is_empty() && before.is_none_or(|b| b.trim().is_empty())
                }
            };
            if line && let Some(sign) = line_sign(&text[at..whole.end]) {
                held.push_str(&text[at..at + sign]);
                held.push('\\');
                at += sign;
            }
        }
    }
    held.push_str(&text[at..whole.end]);
    let (before, after) = (&text[..whole.start], &text[whole.end..]);
    let plain = with_blank_code(&format!("{before}{held}{after}"));
    let plain = &plain[whole.start..whole.start + held.len()];
    // Those at its end stay outside.
    let found = plain.trim_end_matches('|').match_indices(SPOILER_MARK);
    for (at, _) in found.collect::<Vec<_>>().into_iter().rev() {
        let last = plain[..at].chars().next_back();
        if last.is_some_and(|c| !c.is_whitespace()) {
            held.insert(at, ' ');
        }
    }
    let bare = format!("{before}{held}{after}");
    let held = whole.start..whole.start + held.len();
    let blocks = blocks(&bare);
    // None of the marks there are around it, even if they look like it.
    let mut parts = parts_within(&bare, held.clone(), &[]);
    // Marks are only characters in a block of code.
    parts.retain(|part| {
        let mut blocks = blocks.iter();
        !blocks.any(|b| b.outside.start < part.inside.end && part.inside.start < b.outside.end)
    });
    parts.retain_mut(|part| {
        if !part.has(Mark::Code) {
            let inside = without_loose_ends(&bare, part.inside.clone());
            if inside != part.inside {
                part.marks.clear();
                part.inside = inside.clone();
                part.outside = inside;
            }
            part.written = with_escaped_ends(&bare[part.inside.clone()]);
        }
        part.set(Mark::Spoiler, true, &bare);
        !part.inside.is_empty()
    });
    // The first of them from `ix` on that is not hidden.
    let shown = |parts: &[Part], ix: usize| -> Option<usize> {
        let (change, starts) = change_of(&bare, parts)?;
        let mut new = bare.clone();
        new.replace_range(change.range, &change.text);
        let readings = readings(&new);
        let is_hidden = |at: &usize| {
            let mut all = readings.iter();
            all.all(|hidden| hidden.iter().any(|s| s.contains(at)))
        };
        (ix..starts.len()).find(|ix| !is_hidden(&starts[*ix]))
    };
    let mut next = shown(&parts, 0);
    while let Some(ix) = next {
        parts[ix].apart = true;
        next = shown(&parts, ix);
        if next == Some(ix) {
            parts[ix].apart = false;
            next = shown(&parts, ix + 1);
        }
    }
    let Some((change, _)) = change_of(&bare, &parts) else {
        return unchanged(text, range.clone());
    };
    // The same change to the text as it was.
    let start = change.range.start.min(held.start);
    let end = change.range.end.max(held.end);
    let (left, right) = (start..change.range.start, change.range.end..end);
    let mut change = Change {
        range: start..whole.end + (end - held.end),
        text: format!("{}{}{}", &bare[left], change.text, &bare[right]),
        selected: change.selected,
    };
    // Lines left at the end of this may start something, but not before a
    // space.
    if change.text.ends_with('|') && !hides(text, Some(range), &change, true) {
        change.text.push(' ');
    }
    change
}

/// `range` of `text` without what does not go right within a mark at its ends:
/// spaces; lines, which would be taken for a part of it; and marks that start
/// something after it, or end something before.
fn without_loose_ends(text: &str, range: Range<usize>) -> Range<usize> {
    let mut range = range;
    loop {
        let held = &text[range.clone()];
        let end = range.start + held.trim_end_matches(is_loose).len();
        let start = range.end - held.trim_start_matches(is_loose).len();
        range = start.min(end)..end;
        let held = &text[range.clone()];
        let ending = held.len() - held.trim_end_matches(EMPHASIS).len();
        let starting = held.len() - held.trim_start_matches(EMPHASIS).len();
        let last = range.end - ending..range.end;
        let first = range.start..range.start + starting;
        let before = &text[range.start..last.start];
        let after = &text[first.end..range.end];
        if ending > 0 && (before.is_empty() || before.ends_with(is_loose)) && !is_text(text, &last)
        {
            range.end = last.start;
        } else if starting > 0
            && (after.is_empty() || after.starts_with(is_loose))
            && !is_text(text, &first)
        {
            range.start = first.end;
        } else {
            return range;
        }
    }
}

/// Whether the asterisks or the like at `run` of `text` are only that: between
/// spaces they mark nothing, unless they make an item or a rule.
fn is_text(text: &str, run: &Range<usize>) -> bool {
    let (before, after) = (&text[..run.start], &text[run.end..]);
    let line = &text[lines(text, run)];
    let first = before.rsplit('\n').next().unwrap_or_default();
    let item = &text[run.clone()] == "*" && first.trim().is_empty();
    let signs = line.chars().filter(|c| !c.is_whitespace());
    let rule = signs.clone().count() >= 3 && signs.clone().all(|c| EMPHASIS.contains(&c));
    let space = |c: Option<char>| c.is_none_or(char::is_whitespace);
    space(before.chars().next_back()) && space(after.chars().next()) && !item && !rule
}

/// `held` with a backslash before each asterisk or the like that is text at
/// its ends, where it could be a mark once there is no space beside it.
fn with_escaped_ends(held: &str) -> Option<String> {
    let escaped = |run: &str| -> String { run.chars().flat_map(|c| ['\\', c]).collect() };
    let after = held.trim_start_matches(EMPHASIS);
    let starts = after.is_empty() || after.starts_with(char::is_whitespace);
    let (first, rest) = held.split_at(if starts { held.len() - after.len() } else { 0 });
    let before = rest.trim_end_matches(EMPHASIS);
    let ends = before.ends_with(char::is_whitespace);
    let (rest, last) = rest.split_at(if ends { before.len() } else { rest.len() });
    let some = !first.is_empty() || !last.is_empty();
    some.then(|| format!("{}{rest}{}", escaped(first), escaped(last)))
}

fn is_loose(c: char) -> bool {
    c == '|' || c.is_whitespace()
}

/// Hides what is written next at `at` of `text`.
fn hide_next(text: &str, at: usize) -> Change {
    /// Stands for that.
    const NEXT: &str = "\u{fffc}";
    let mark = SPOILER_MARK.len();
    let (before, after) = text.split_at(at);
    let written = spoilers(&format!("{before}{NEXT}{after}"));
    let hidden = at >= mark && written.contains(&(at - mark..at + NEXT.len() + mark));
    let cursor = at;
    // Within some lines, new ones would be marks with others than now.
    let at = match before.ends_with('|') {
        true => text.len() - after.trim_start_matches('|').len(),
        false => at,
    };
    if let Some(s) = (spoilers(text).iter()).find(|s| s.start < at && at < s.end) {
        let at = at.clamp(s.start + mark, s.end - mark);
        return unchanged(text, at..at);
    }
    if hidden {
        return unchanged(text, cursor..cursor);
    }
    let (before, after) = text.split_at(at);
    let space = if before.ends_with('|') { " " } else { "" };
    let written = format!("{before}{space}{NEXT}{after}");
    let here = at + space.len()..at + space.len() + NEXT.len();
    let change = hide(&written, &here);
    let start = change.range.start.min(at);
    let mut new = format!("{}{}", &written[start..change.range.start], change.text);
    let next = new.find(NEXT).expect("it is still there");
    new.replace_range(next..next + NEXT.len(), "");
    Change {
        // As much follows it as in the text without that.
        range: start..change.range.end + text.len() - written.len(),
        text: new,
        selected: start + next..start + next,
    }
}

fn unchanged(text: &str, range: Range<usize>) -> Change {
    Change {
        text: text[range.clone()].to_owned(),
        selected: range.clone(),
        range,
    }
}

/// The link that `range` is the text of.
fn link_around(text: &str, range: &Range<usize>) -> Option<Range<usize>> {
    let address = text[range.end..].strip_prefix("](")?;
    let end = address_end(address)?;
    let starts = text[..range.start].ends_with('[');
    starts.then(|| range.start - 1..range.end + 2 + end + 1)
}

/// Where the parenthesis is that ends the address `rest` starts with. The
/// address may have pairs of them itself, or any after a backslash.
fn address_end(rest: &str) -> Option<usize> {
    let (mut open, mut escaped) = (0, false);
    for (at, c) in rest.char_indices() {
        match c {
            '\n' => return None,
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '(' => open += 1,
            ')' if open == 0 => return Some(at),
            ')' => open -= 1,
            _ => {}
        }
    }
    None
}

/// Part of a link, for it not to end there: with a backslash before each
/// `opening` or `closing` that is not one of a pair. In what is at `code`, a
/// backslash would show, and none is needed.
fn in_link(words: &str, opening: char, closing: char, code: &[Range<usize>]) -> String {
    let (mut open, mut alone, mut escaped) = (Vec::new(), Vec::new(), false);
    for (at, c) in words.char_indices() {
        match c {
            _ if code.iter().any(|code| code.contains(&at)) => {}
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            c if c == opening => open.push(at),
            c if c == closing && open.pop().is_none() => alone.push(at),
            _ => {}
        }
    }
    alone.append(&mut open);
    // One at the end would take the link's own.
    alone.extend(escaped.then(|| words.len() - 1));
    let mut written = String::new();
    for (at, c) in words.char_indices() {
        if alone.contains(&at) {
            written.push('\\');
        }
        written.push(c);
    }
    written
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
        true => (format!("[]({})", in_link(words, '(', ')', &[])), 1..1),
        false => {
            let code: Vec<_> = code_in(words).iter().map(Code::outside).collect();
            let words = in_link(words, '[', ']', &code);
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

/// Whether what is at `range` would be marked as lines of code, not as code
/// within one: it is several, or among such lines already.
fn in_lines(text: &str, range: &Range<usize>) -> bool {
    let held = text[range.clone()].trim();
    held.contains('\n') || !held.is_empty() && fence_around(text, range).is_some()
}

/// Lines of code, within what marks them.
struct Fenced {
    inside: Range<usize>,
    outside: Range<usize>,
    /// Without marks that end it, all that follows is code.
    ends: bool,
}

/// The lines of code that `range` is in.
fn fence_around(text: &str, range: &Range<usize>) -> Option<Fenced> {
    let held = lines(text, range);
    blocks(text)
        .into_iter()
        .find(|b| b.ends && b.inside.start <= held.start && held.end <= b.inside.end)
}

/// All the lines of code in `text`.
fn blocks(text: &str) -> Vec<Fenced> {
    let mut found = Vec::new();
    // What follows the line that opened some, where that line is, and what
    // that is made of: backticks or tildes, and how many.
    let mut open: Option<(usize, usize, (char, usize))> = None;
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let start = at;
        at += line.len();
        let line = line.strip_suffix('\n').unwrap_or(line);
        let bare = line.trim_start_matches(' ');
        let sign = if bare.starts_with('~') { '~' } else { '`' };
        let after = bare.trim_start_matches(sign);
        let count = bare.len() - after.len();
        // Further in, it is text.
        let fence = count >= FENCE.len() && line.len() - bare.len() < 4;
        match open {
            None if fence && (sign == '~' || !after.contains('`')) => {
                open = Some((at, start, (sign, count)));
            }
            Some((inside, outside, (opened, fewest)))
                if fence && sign == opened && count >= fewest && after.trim().is_empty() =>
            {
                // Nothing is in it if its end follows its start.
                found.push(Fenced {
                    inside: inside..inside.max(start - 1),
                    outside: outside..start + line.len(),
                    ends: inside < start,
                });
                open = None;
            }
            _ => {}
        }
    }
    found.extend(open.map(|(inside, outside, _)| Fenced {
        inside: inside..text.len(),
        outside: outside..text.len(),
        ends: false,
    }));
    found
}

fn toggle_fence(text: &str, range: Range<usize>) -> Change {
    let lines = lines(text, &range);
    if let Some(Fenced {
        inside, outside, ..
    }) = fence_around(text, &range)
    {
        let start = outside.start + lines.start - inside.start;
        return Change {
            selected: start..start + lines.len(),
            range: outside,
            text: text[inside].to_owned(),
        };
    }
    let held = &text[lines.clone()];
    // Longer than any in there, which would end it.
    let fence = "`".repeat(FENCE.len().max(longest_ticks(held) + 1));
    let start = lines.start + fence.len() + 1;
    Change {
        selected: start..start + held.len(),
        text: format!("{fence}\n{held}\n{fence}"),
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
    fn what_is_hidden_stays_so_with_more_around_it() {
        let hide = |text| toggled(text, Mark::Spoiler);
        assert_eq!(hide("«It was (||him||).»"), "||«It was (him).»||");
        assert_eq!(hide("«||a|| and ||b||»"), "||«a and b»||");
        // A spoiler it has a part of becomes a part of it.
        assert_eq!(hide("x «y ||se»cret|| z"), "x ||«y secret»|| z");
        assert_eq!(hide("||se«cret|| y» z"), "||«secret y»|| z");
        assert_eq!(hide("**||se«cr»et||**"), "||**«secret»**||");
        assert_eq!(hide("a ||b\n«c|| d» e"), "a «||b||\n||c d||» e");
        assert_eq!(hide("||se«»cret||"), "||se«»cret||");
        // Between two is not within one.
        assert_eq!(hide("||a||«b»||c||"), "||a||||«b»||||c||");
        // Others like the marks do not end it, nor do they start it.
        assert_eq!(hide("if «a||b»"), "if ||«a ||b»||");
        assert_eq!(hide("a||b («c»)"), "a||b ( ||«c»||)");
        assert_eq!(hide("|«a»|"), "| ||«a»|||");
        assert_eq!(hide("a||b\n«c»"), "a||b\n ||«c»||");
        assert_eq!(hide("a ||\n«b»\n||c||"), "a ||\n||«b»||\n||c||");
        assert_eq!(hide("||\na«b»\n||"), "\n||«ab»||\n");
        // Nor do they go right inside other marks, which are gone once sent.
        assert_eq!(hide("«||a|| **»b**"), "||«a»|| **b**");
        assert_eq!(hide("**a«** b»"), "**a** ||«b»||");
        // Those between spaces are hidden too.
        assert_eq!(hide("a «hello ~» b"), "a ||«hello \\~»|| b");
        assert_eq!(hide("a «** b» c"), "a ||«\\*\\* b»|| c");
        assert_eq!(hide("a «*» b"), "a ||«\\*»|| b");
        assert_eq!(hide("a «* b *» c"), "a ||«\\* b \\*»|| c");
        assert_eq!(hide("«a\n***\n* b»"), "«||a||\n***\n* ||b||»");
        // Without the marks, a block of code or an item would start.
        assert_eq!(
            hide("«note\n||```\nsecret»||"),
            "«||note||\n||\\```||\n||secret||»"
        );
        assert_eq!(hide("||- «a|| b»"), "||«\\- a b»||");
        assert_eq!(hide("||1. «a|| b»"), "||«1\\. a b»||");
        // Only what is selected is looked at for that.
        assert_eq!(hide("||«a\n»||1. "), "||||«a»||\n||1. ");
        // A backslash stays with what it is for.
        assert_eq!(hide("a \\«*b»"), "a ||«\\*b»||");
        // In code they are only characters.
        both_ways(Mark::Spoiler, "«a `||` b»", "||«a `||` b»||");
        assert_eq!(hide("```\n«a»\n```"), "```\n«a»\n```");
    }

    /// Nothing is done where that could show something.
    #[test]
    fn open_code_is_left_alone() {
        for text in [
            "- ```\n||a||\n«b» ```",
            "||a|| ```\n«b»\n```",
            "«a» ||b||```\nc||",
        ] {
            assert_eq!(toggled(text, Mark::Spoiler), text);
        }
        // Without anything hidden, or where it ends, there is no harm.
        assert_eq!(toggled("«a»\n- ```\nb", Mark::Spoiler), "||«a»||\n- ```\nb");
        assert_eq!(
            toggled("||a|| ```b``` «c»", Mark::Spoiler),
            "||a|| ```b``` ||«c»||"
        );
    }

    /// Whatever is hidden, what was so before and what was selected is.
    #[test]
    fn hiding_shows_nothing() {
        let pieces = [
            "||", "||", "|", " ", "\n", "`", "**", "a", "b", "(", "- ", "é", " ~ ", "\\",
        ];
        let mut seed = 1u32;
        let mut next = |below: usize| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as usize % below
        };
        let letters = |text: &str| -> String {
            let letter = |c: &char| ('α'..='ώ').contains(c);
            text.chars().filter(letter).collect()
        };
        let hidden = |text: &str| -> String {
            let all = spoilers(text).into_iter();
            all.map(|s| letters(&text[s])).collect()
        };
        let mut left = 0;
        for _ in 0..5_000 {
            // Every letter is another one, for them to be told apart.
            let (mut text, mut letter) = (String::new(), 'α');
            for _ in 0..2 + next(12) {
                match pieces[next(pieces.len())] {
                    "a" | "b" => {
                        text.push(letter);
                        letter = char::from_u32(letter as u32 + 1).unwrap();
                    }
                    piece => text.push_str(piece),
                }
            }
            let places: Vec<_> = text.char_indices().map(|(at, _)| at).collect();
            let (a, b) = (places[next(places.len())], places[next(places.len())]);
            let range = a.min(b)..a.max(b);
            // The other marks go anywhere too.
            for mark in [
                Mark::Bold,
                Mark::Strike,
                Mark::Code,
                Mark::Link,
                Mark::Quote,
            ] {
                let Change {
                    range,
                    text: with,
                    selected,
                } = toggle(&text, range.clone(), mark);
                let mut new = text.clone();
                new.replace_range(range, &with);
                assert!(new.get(selected).is_some(), "{text:?} {mark:?}");
            }
            if has(&text, range.clone(), Mark::Spoiler) {
                continue;
            }
            let mut was = hidden(&text);
            // Marks do nothing in code of several lines.
            let lines = |text: &str| text.matches('\n').count();
            let plain = with_blank_code(&text);
            let marks = blocks(&text).is_empty() && lines(&plain) == lines(&text);
            // A lone backtick may start some with what is added.
            let marks = marks && !plain.contains('`');
            let mut wanted = match marks {
                true => letters(&text[range.clone()]),
                false => String::new(),
            };
            let change = toggle(&text, range.clone(), Mark::Spoiler);
            let mut new = text.clone();
            new.replace_range(change.range, &change.text);
            if change.text.is_empty() {
                assert_eq!(new, text);
            } else if change.selected.is_empty() {
                // What is written next. Some marks go by that alone.
                new.insert(change.selected.start, 'ώ');
                let mut typed = text.clone();
                typed.insert(range.end, 'ώ');
                let still = hidden(&typed);
                was.retain(|c| still.contains(c));
                wanted.extend(marks.then_some('ώ'));
            }
            let (all, kept) = (letters(&text), letters(&new));
            assert_eq!(all, kept.replace('ώ', ""), "{text:?} {range:?}");
            let is = hidden(&new);
            if new == text && !wanted.chars().all(|c| is.contains(c)) {
                // Rather nothing than something that shows more.
                left += 1;
                continue;
            }
            assert!(
                was.chars().chain(wanted.chars()).all(|c| is.contains(c)),
                "{text:?} {range:?} -> {new:?}"
            );
            assert!(
                new.is_char_boundary(change.selected.start)
                    && new.is_char_boundary(change.selected.end)
            );
        }
        assert!(left < 3, "{left} were left as they are");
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
    fn nothing_in_code_is_a_mark() {
        // The stars are part of the code, whether its marks are selected.
        both_ways(Mark::Bold, "`«**a**»`", "**`«**a**»`**");
        assert_eq!(toggled("«`**a**`»", Mark::Bold), "**`«**a**»`**");
        assert_eq!(toggled("«**`*a*`**»", Mark::Bold), "`«*a*»`");
        // Part of it stands for all of it.
        assert_eq!(toggled("`a «b» c`", Mark::Bold), "**`«a b c»`**");
        assert_eq!(toggled("`a «b» c`", Mark::Code), "«a b c»");
        for part in ["«`a»b`", "`a«b`»", "«`»ab`"] {
            assert_eq!(toggled(part, Mark::Bold), "**`«ab»`**");
            assert_eq!(toggled(part, Mark::Code), "«ab»");
        }
        assert_eq!(toggled("«x `a»b` c", Mark::Bold), "**«x `ab`»** c");
        assert_eq!(toggled("`a«b` `c»d`", Mark::Bold), "**«`ab` `cd`»**");
        // What is between two is in neither.
        both_ways(Mark::Bold, "`a` «b» `c`", "`a` **«b»** `c`");
        both_ways(Mark::Strike, "«`a` b `c`»", "~~«`a` b `c`»~~");
        // A backslash makes the first backtick text, but not in code.
        both_ways(Mark::Bold, "\\`a «b»`", "\\`a **«b»**`");
        assert_eq!(toggled("\\``a «b»`", Mark::Bold), "\\`**`«a b»`**");
        both_ways(Mark::Bold, "`a\\` «b»`", "`a\\` **«b»**`");
        // Marks in it do not end the ones around it.
        assert_eq!(toggled("«**`**a**`**»", Mark::Bold), "`«**a**»`");
        assert_eq!(toggled("«~~`~~`~~»", Mark::Strike), "`«~~»`");
    }

    #[test]
    fn code_ends_after_the_backticks_in_it() {
        both_ways(Mark::Code, "«a``b»", "``` «a``b» ```");
        assert_eq!(toggled("«`` ` ``»", Mark::Code), "«`»");
        assert_eq!(toggled("``«a»``", Mark::Code), "«a»");
        both_ways(Mark::Code, "«a\n```\nb»\nc", "````\n«a\n```\nb»\n````\nc");
    }

    /// Marks it as code, and checks that it is code then.
    #[track_caller]
    fn coded(text: &str, marked: &str) {
        assert_eq!(toggled(text, Mark::Code), marked);
        let (text, range) = selected(marked);
        assert!(has(&text, range, Mark::Code), "{text}");
    }

    #[test]
    fn what_is_beside_code_does_not_break_its_marks() {
        coded("\\«abc»", "`«\\abc»`");
        coded("a`«b»", "a`` «`b» ``");
        coded("«b»` c", "`` «b`» `` c");
        coded("`a`«b» c", "`` «`a`b» `` c");
        coded("`\\«a»", "`` «`\\a» ``");
        // These stay text by themselves.
        coded("\\\\«abc»", "\\\\`«abc»`");
        coded("\\`«abc»", "\\``«abc»`");
        coded("«abc»\\", "`«abc»`\\");
        // One further away would end at the first of the marks.
        coded("a` «b»", "a` `` «b» ``");
        coded("a`` «b»", "a`` `«b»`");
        coded("`a` «b»", "`a` `«b»`");
    }

    #[test]
    fn a_link_ends_after_the_parentheses_in_it() {
        let gone = |text| toggled(text, Mark::Link);
        assert_eq!(gone("[«a»](https://b.org/c_(d)) e"), "«a» e");
        assert_eq!(gone("[«a»](https://b.org/c\\)d) (e)"), "«a» (e)");
        let (text, range) = selected("[«a»](https://b.org/c_(d\ne)");
        assert!(!has(&text, range, Mark::Link), "it does not end");
        // Those of an address that are not in pairs do not end it.
        for (address, written) in [
            ("https://b.org/c_(d)", "https://b.org/c_(d)"),
            ("https://b.org/c)d", "https://b.org/c\\)d"),
            ("https://b.org/(c_(d)", "https://b.org/\\(c_(d)"),
            ("https://b.org/c\\)d", "https://b.org/c\\)d"),
            ("https://b.org/c\\", "https://b.org/c\\\\"),
        ] {
            let link = toggled(&format!("«{address}» e"), Mark::Link);
            assert_eq!(link, format!("[«»]({written}) e"));
            assert_eq!(toggled(&link, Mark::Link), "«» e");
        }
    }

    #[test]
    fn a_link_ends_after_the_brackets_in_it() {
        for (words, written) in [
            ("a[b]c", "a[b]c"),
            ("a]b", "a\\]b"),
            ("a[b", "a\\[b"),
            ("a\\]b", "a\\]b"),
            ("a\\", "a\\\\"),
            ("é `a]\\` [b", "é `a]\\` \\[b"),
        ] {
            let link = toggled(&format!("«{words}» e"), Mark::Link);
            assert_eq!(link, format!("[{written}](«https://») e"));
        }
    }

    #[test]
    fn escaped_marks_are_text() {
        both_ways(Mark::Italic, "\\*«abc»*", "\\**«abc»**");
        both_ways(Mark::Bold, "\\*«abc»*", "\\***«abc»***");
        both_ways(Mark::Italic, "\\\\«a»", "\\\\*«a»*");
        assert_eq!(toggled("\\\\*«a»*", Mark::Italic), "\\\\«a»");
        assert_eq!(toggled("\\«*a*»", Mark::Italic), "\\*«*a*»*");
        both_ways(Mark::Italic, "«*a\\*»", "*«*a\\*»*");
        assert_eq!(toggled("«*a \\* b*»", Mark::Italic), "«a \\* b»");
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
        assert_eq!(toggled("« »", Mark::Strike), "~~«»~~");
        assert_eq!(toggled("« »", Mark::Spoiler), " ||«»||");
        assert_eq!(toggled("||«»||", Mark::Spoiler), "||«»||");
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
    fn a_block_of_code_goes_whatever_part_of_it_is_selected() {
        assert_eq!(toggled("```\n«abc»\n```", Mark::Code), "«abc»");
        assert_eq!(
            toggled("a\n```rs\nb «c»\nd\n```", Mark::Code),
            "a\n«b c»\nd"
        );
        assert_eq!(
            toggled("```\na\n«b\nc»\n```\nd", Mark::Code),
            "a\n«b\nc»\nd"
        );
        // It ends at as many backticks, or more.
        assert_eq!(toggled("```\n«a\nb»\n`````  ", Mark::Code), "«a\nb»");
        both_ways(Mark::Code, "«a\n````\nb»", "`````\n«a\n````\nb»\n`````");
        // Or at tildes, if it starts with them: backticks are text in it.
        assert_eq!(toggled("~~~ `a`\n«b»\n~~~~", Mark::Code), "«b»");
        let ticks = "~~~\n```\n«a»\n```\n~~~";
        assert_eq!(toggled(ticks, Mark::Code), "```\n«a»\n```");
        assert_eq!(toggled("```\n~~~\n«a»\n```", Mark::Code), "~~~\n«a»");
        // What is between two blocks is in neither.
        let between = "```\na\n```\n«b»\n```\nc\n```";
        assert_eq!(
            toggled(between, Mark::Code),
            "```\na\n```\n`«b»`\n```\nc\n```"
        );
        // No block, as nothing ends it, or code within a line.
        assert_eq!(toggled("```\n«a»", Mark::Code), "```\n`«a»`");
        assert_eq!(
            toggled("```a```\n«b»\n```", Mark::Code),
            "```a```\n`«b»`\n```"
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
