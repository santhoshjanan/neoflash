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
    // The same range of a line, on the page.
    pub fn stretch(&self, line: usize, range: Range<usize>) -> Range<usize> {
        self.shown((line, range.start)).1..self.shown((line, range.end)).1
    }
}

// The value of an attribute, as a browser reads it.
fn attribute(tag: &str, wanted: &str) -> Option<String> {
    let space = |c: char| c.is_ascii_whitespace() || c == '/';
    let mut rest = tag.split_once(space)?.1;
    loop {
        rest = rest.trim_start_matches(space);
        if rest.is_empty() {
            return None;
        }
        let end = rest.find(|c| space(c) || c == '=').unwrap_or(rest.len());
        let (name, after) = rest.split_at(end);
        let after = after.trim_start();
        let Some(value) = after.strip_prefix('=').map(str::trim_start) else {
            if name.eq_ignore_ascii_case(wanted) {
                return None;
            }
            rest = after;
            continue;
        };
        let quoted = ['"', '\''].into_iter().find_map(|quote| {
            let value = value.strip_prefix(quote)?;
            value.split_once(quote)
        });
        let (value, after) = quoted.unwrap_or_else(|| {
            let end = value.find(|c: char| c.is_ascii_whitespace());
            value.split_at(end.unwrap_or(value.len()))
        });
        if name.eq_ignore_ascii_case(wanted) {
            return Some(neo::decode(value));
        }
        rest = after;
    }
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
    #[cfg_attr(not(test), expect(dead_code))]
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
    // The mark beside this place. The one before it wins.
    #[cfg_attr(not(test), expect(dead_code))]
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
