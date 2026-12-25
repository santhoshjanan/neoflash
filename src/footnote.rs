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
