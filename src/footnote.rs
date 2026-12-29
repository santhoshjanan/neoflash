// The footnotes and flags in a chapter: where they stand and what they hold. NEO keeps
// both as marks in the text. reference/neo at d01b351, app/footnotes.js (MIT, Hugh Howey).
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mark {
    // The words of a footnote.
    Note(String),
    // The id of a sticky note.
    Flag(String),
}

// How a footnote stands in a chapter. The page shows its number in the place of this.
pub const DAGGER: &str = "†";
// And a sticky note.
pub const FLAG: &str = "⚑";

// Raised digits, for a footnote on the page.
pub fn raised(n: usize) -> String {
    let digits = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    let n = n.to_string();
    n.bytes().map(|c| digits[usize::from(c - b'0')]).collect()
}
// Every footnote in a file, also in lines that NeoFlash cannot change. NEO counts them all.
pub fn footnotes(html: &str) -> usize {
    let (mut all, mut rest) = (0, html);
    while !rest.is_empty() {
        let (tag, _, after) = token(rest);
        let tag = tag.unwrap_or_default();
        all += usize::from(name(tag) == (false, "span".into()) && has_class(tag, "fn"));
        rest = after;
    }
    all
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Number {
    n: usize,
    line: usize,
    // Where its mark starts in the chapter, and what it takes on the page.
    start: usize,
    page: Range<usize>,
}
// The numbers on a page. Only the page has them: a place in the chapter, in its file and
// in the history never depends on how wide a number is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Numbers(Vec<Number>);
impl Numbers {
    // The last number in this line that starts before a place.
    fn last(&self, line: usize, starts: impl Fn(&Number) -> bool) -> Option<&Number> {
        let end = self
            .0
            .partition_point(|n| n.line < line || n.line == line && starts(n));
        self.0[..end].last().filter(|n| n.line == line)
    }
    // A place of the chapter, on the page.
    pub fn shown(&self, (line, byte): Place) -> Place {
        let Some(number) = self.last(line, |n| n.start < byte) else {
            return (line, byte);
        };
        let past = byte.checked_sub(number.start + DAGGER.len());
        (
            line,
            past.map_or(number.page.start, |past| number.page.end + past),
        )
    }
    // A place on the page, in the chapter. Inside a number it is before the mark, or
    // after it.
    pub fn bare(&self, (line, byte): Place, after: bool) -> Place {
        let Some(number) = self.last(line, |n| n.page.start < byte) else {
            return (line, byte);
        };
        let end = number.start + DAGGER.len();
        let past = byte.checked_sub(number.page.end);
        let inside = if after { end } else { number.start };
        (line, past.map_or(inside, |past| end + past))
    }
    // The number that this place on the page is in the middle of.
    pub fn around(&self, (line, byte): Place) -> Option<Range<usize>> {
        let number = self.last(line, |n| n.page.start < byte)?;
        (byte < number.page.end).then(|| number.page.clone())
    }
    // The number of the footnote at this place of the chapter.
    pub fn at(&self, (line, byte): Place) -> Option<usize> {
        let number = self.last(line, |n| n.start <= byte)?;
        (number.start == byte).then_some(number.n)
    }
    // The same range of a line, on the page.
    pub fn stretch(&self, line: usize, range: Range<usize>) -> Range<usize> {
        self.shown((line, range.start)).1..self.shown((line, range.end)).1
    }
}

// Where the value of an attribute stands in its tag, with its quotes, and the value
// itself. Without a value that is the place after its name.
fn find<'a>(tag: &'a str, wanted: &str) -> Option<(Range<usize>, Option<&'a str>)> {
    let place = |part: &str| part.as_ptr() as usize - tag.as_ptr() as usize;
    let space = |c: char| c.is_ascii_whitespace() || c == '/';
    let mut rest = tag.split_once(space)?.1;
    loop {
        rest = rest.trim_start_matches(space);
        if rest.is_empty() {
            return None;
        }
        let end = rest.find(|c| space(c) || c == '=').unwrap_or(rest.len());
        let (name, after) = rest.split_at(end);
        let known = name.eq_ignore_ascii_case(wanted);
        let Some(value) = after.trim_start().strip_prefix('=') else {
            if known {
                return Some((place(after)..place(after), None));
            }
            rest = after;
            continue;
        };
        let value = value.trim_start();
        let start = place(value);
        let quoted = ['"', '\''].into_iter().find_map(|quote| {
            let value = value.strip_prefix(quote)?;
            value.split_once(quote)
        });
        let (value, after) = quoted.unwrap_or_else(|| {
            let end = value.find(|c: char| c.is_ascii_whitespace());
            value.split_at(end.unwrap_or(value.len()))
        });
        if known {
            return Some((start..place(after), Some(value)));
        }
        rest = after;
    }
}
// The value of an attribute, as a browser reads it.
pub fn attribute(tag: &str, wanted: &str) -> Option<String> {
    find(tag, wanted)?.1.map(neo::decode)
}
// As Chromium writes an attribute.
fn quoted(words: &str) -> String {
    let mut out = String::from("\"");
    for c in words.chars() {
        match c {
            '&' => out += "&amp;",
            '<' => out += "&lt;",
            '>' => out += "&gt;",
            '"' => out += "&quot;",
            '\u{a0}' => out += "&nbsp;",
            c => out.push(c),
        }
    }
    out + "\""
}
// A footnote's mark with other words. All else in it stays as it is.
fn reworded(source: &str, words: &str) -> String {
    let (tag, words) = (token(source).0.unwrap_or_default(), quoted(words));
    let (range, words) = match find(tag, "data-note") {
        Some((range, Some(_))) => (range, words),
        Some((range, None)) => (range, format!("={words}")),
        None => {
            let end = tag.trim_end_matches(|c: char| c.is_ascii_whitespace() || c == '/');
            (end.len()..end.len(), format!(" data-note={words}"))
        }
    };
    let start = tag.as_ptr() as usize - source.as_ptr() as usize;
    let mut out = source.to_owned();
    out.replace_range(start + range.start..start + range.end, &words);
    out
}

impl Mark {
    fn read(source: &str) -> Self {
        let tag = token(source).0.unwrap_or_default();
        let value = |name| attribute(tag, name).unwrap_or_default();
        if has_class(tag, "fn") {
            Self::Note(value("data-note"))
        } else {
            Self::Flag(value("data-sid"))
        }
    }
    // As NEO writes it, with what stands for it on the page.
    fn write(&self) -> (String, &'static str) {
        match self {
            Self::Note(words) => {
                let words = quoted(words);
                let mark = format!(
                    "<span class=\"fn\" data-note={words} contenteditable=\"false\">\u{200b}</span>"
                );
                (mark, DAGGER)
            }
            Self::Flag(id) => {
                let id = quoted(id);
                let mark = format!(
                    "<span class=\"ph-mark\" data-sid={id} contenteditable=\"false\">⚑</span>"
                );
                (mark, "⚑")
            }
        }
    }
}
impl Para {
    // Adds its words without any mark.
    fn say(&self, out: &mut String) {
        if self.pieces.is_empty() {
            *out += &self.text;
        }
        let words = self.pieces.iter().filter(|piece| piece.mark.is_none());
        out.extend(words.map(|piece| piece.text.as_str()));
    }
    pub fn said(&self) -> String {
        let mut out = String::new();
        self.say(&mut out);
        out
    }
}
fn lines<'a>(paras: impl Iterator<Item = &'a Rc<Para>>) -> String {
    let mut out = String::new();
    for (i, para) in paras.enumerate() {
        if i > 0 {
            out.push('\n');
        }
        para.say(&mut out);
    }
    out
}

impl Chapter {
    // As the page shows it, with its first footnote as this number.
    pub fn numbered(&self, first: usize) -> (Self, Numbers) {
        let (mut page, mut numbers) = (self.clone(), Vec::new());
        let (mut n, mut line) = (first, 0);
        let is_note = |piece: &Piece| piece.mark.is_some() && piece.text == DAGGER;
        for para in &mut page.paras {
            let next = line + para.lines();
            n += footnotes(&para.before);
            if para.pieces.is_empty() {
                n += para.source.as_deref().map_or(0, footnotes);
            } else if para.pieces.iter().any(is_note) {
                let para = Rc::make_mut(para);
                let (mut start, mut column) = (0, 0);
                for piece in &mut para.pieces {
                    if is_note(piece) {
                        piece.text = raised(n);
                        let end = column + piece.text.len();
                        numbers.push(Number {
                            n,
                            line,
                            start,
                            page: column..end,
                        });
                        (n, start, column) = (n + 1, start + DAGGER.len(), end);
                    } else if let Some(at) = piece.text.rfind('\n') {
                        line += piece.text.matches('\n').count();
                        start = piece.text.len() - at - 1;
                        column = start;
                    } else {
                        start += piece.text.len();
                        column += piece.text.len();
                    }
                }
                para.text = para.pieces.iter().map(|p| p.text.as_str()).collect();
            }
            line = next;
        }
        (page, Numbers(numbers))
    }
    // Every mark in reading order, with the place just before it.
    pub fn marks(&self) -> Vec<(Place, Mark)> {
        let mut all = Vec::new();
        for (i, para) in self.paras.iter().enumerate() {
            let mut at = 0;
            for piece in &para.pieces {
                if let Some(source) = &piece.mark {
                    all.push((self.whereis(i, at), Mark::read(source)));
                }
                at += piece.text.len();
            }
        }
        all
    }
    // The words of every footnote that can be changed, and the place before it.
    pub fn notes(&self) -> Vec<(Place, String)> {
        let notes = self
            .marks()
            .into_iter()
            .filter_map(|(at, mark)| match mark {
                Mark::Note(words) => Some((at, words)),
                Mark::Flag(_) => None,
            });
        notes.collect()
    }
    // Those that an edit took away. It changes one place, so they stood together.
    pub fn notes_lost(&self, after: &Self) -> Vec<String> {
        let words = |chapter: &Self| {
            let notes = chapter.notes().into_iter().map(|(_, words)| words);
            notes.collect::<Vec<_>>()
        };
        let (mut was, now) = (words(self), words(after));
        let lost = was.len().saturating_sub(now.len());
        let same = was.iter().zip(&now).take_while(|(a, b)| a == b).count();
        let top = same.min(was.len() - lost);
        was.drain(top..top + lost).collect()
    }
    // A new mark in the story, and the place just past it. It is bold or italic as new
    // words here would be.
    pub fn add_mark(&self, at: Place, mark: &Mark) -> Result<(Self, Place), Protected> {
        let (i, byte) = self.locate(at);
        let para = &self.paras[i];
        if para.kind != Kind::Prose {
            return Err(Protected);
        }
        let (mut pieces, right) = cut(&para.pieces, byte);
        let tags = pieces.last().or(right.first()).map(|p| p.tags.clone());
        let (source, shown) = mark.write();
        pieces.push(Piece {
            text: shown.into(),
            mark: Some(source),
            tags: tags.unwrap_or_default(),
        });
        pieces.extend(right);
        let next = self.with_pieces(i, pieces).ok_or(Protected)?;
        Ok((next, (at.0, at.1 + shown.len())))
    }
    fn with_pieces(&self, i: usize, pieces: Vec<Piece>) -> Option<Self> {
        let (mut next, old) = (self.clone(), &self.paras[i]);
        next.paras[i] = Rc::new(Para {
            before: old.before.clone(),
            kind: old.kind,
            ..Para::new(&old.open, pieces)
        });
        next.checked()
    }
    // The paragraph with the footnote at this place, and which of its pieces that is.
    fn note_piece(&self, at: Place) -> Option<(usize, usize)> {
        let (i, byte) = self.locate(at);
        let mut start = 0;
        let found = self.paras[i].pieces.iter().position(|piece| {
            let here = start == byte && piece.mark.is_some() && piece.text == DAGGER;
            start += piece.text.len();
            here
        });
        Some((i, found?))
    }
    pub fn set_note(&self, at: Place, words: &str) -> Option<Self> {
        let (i, k) = self.note_piece(at)?;
        let mut pieces = self.paras[i].pieces.clone();
        let mark = pieces[k].mark.as_mut()?;
        *mark = reworded(mark, words);
        self.with_pieces(i, pieces)
    }
    pub fn without_note(&self, at: Place) -> Option<Self> {
        let (i, k) = self.note_piece(at)?;
        let mut pieces = self.paras[i].pieces.clone();
        pieces.remove(k);
        self.with_pieces(i, pieces)
    }
    // The ids of the flags, in reading order.
    pub fn flags(&self) -> Vec<String> {
        let marks = self.marks().into_iter();
        let flags = marks.filter_map(|(_, mark)| match mark {
            Mark::Flag(id) => Some(id),
            Mark::Note(_) => None,
        });
        flags.collect()
    }
    // Without the flag that starts here. One space is left where two would meet, and a
    // no-break space that NEO put beside it becomes a plain one.
    pub fn without_flag(&self, at: Place) -> Option<Self> {
        let flag = |(known, mark): &(Place, Mark)| *known == at && matches!(mark, Mark::Flag(_));
        self.marks().iter().find(|found| flag(found))?;
        let (i, byte) = self.locate(at);
        let mut start = 0;
        let found = self.paras[i].pieces.iter().position(|piece| {
            let here = start == byte && piece.mark.is_some() && piece.text == FLAG;
            start += piece.text.len();
            here
        });
        let mut pieces = self.paras[i].pieces.clone();
        pieces.remove(found?);
        let mut next = self.with_pieces(i, pieces)?;
        let beside = |chapter: &Self| {
            let text = chapter.text();
            let line = text.split('\n').nth(at.0).unwrap_or_default();
            let (before, after) = line.split_at_checked(at.1).unwrap_or_default();
            (before.chars().next_back(), after.chars().next())
        };
        const HARD: char = '\u{a0}';
        if beside(&next).1 == Some(HARD) {
            next.replace(at, (at.0, at.1 + HARD.len_utf8()), " ").ok()?;
        }
        if matches!(beside(&next), (Some(' ' | HARD), Some(' '))) {
            next.replace(at, (at.0, at.1 + 1), "").ok()?;
        }
        Some(next)
    }
    // The mark beside this place. The one before it wins.
    pub fn mark_at(&self, at: Place) -> Option<(Place, Mark)> {
        let (i, byte) = self.locate(at);
        let (mut start, mut after) = (0, None);
        for piece in &self.paras[i].pieces {
            let end = start + piece.text.len();
            if let Some(source) = &piece.mark {
                let found = || Some((self.whereis(i, start), Mark::read(source)));
                if end == byte {
                    return found();
                }
                if start == byte {
                    after = found();
                }
            }
            start = end;
        }
        after
    }
    // The first line for a list. A line of nothing but marks shows them.
    pub fn opening(&self) -> String {
        let first = |text: &str| {
            let mut lines = text.split('\n').map(str::trim);
            lines.find(|line| !line.is_empty()).map(str::to_owned)
        };
        let shown = self.paras.iter().filter(|p| p.kind != Kind::Ghost);
        let marks = || shown.map(|p| &p.text[..]).find_map(first);
        first(&self.counted()).or_else(marks).unwrap_or_default()
    }
    // The writer's words without any mark, for counting and for other programs.
    pub fn said(&self) -> String {
        lines(self.paras.iter())
    }
    // The words to count, which leave out gray lines and marks.
    pub fn counted(&self) -> String {
        lines(self.paras.iter().filter(|p| p.kind != Kind::Ghost))
    }
}
#[cfg(test)]
#[path = "footnote_tests.rs"]
mod tests;
