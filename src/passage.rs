// A passage that leaves a chapter and comes back, and the words around its place as
// NEO remembers them. reference/neo at d01b351, app/tabs.js (MIT, Hugh Howey).
use super::*;

const AROUND: usize = 60;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Passage {
    // Whole paragraphs, or as in NEO only the words when they are part of one.
    pub html: String,
    pub text: String,
    // Whether the first and the last line were part of a paragraph.
    pub joins: [bool; 2],
    // How many lines below the words before it the passage began. 0 is the same line.
    pub gap: usize,
    // It was at the end of the chapter, and an empty line was left in its place.
    pub line: bool,
}
impl Passage {
    // To be read alone. None when it cannot be written as it is.
    pub fn paper(&self) -> Option<Chapter> {
        Chapter::parse(&self.own().html)?.checked()
    }
    // As paragraphs of its own, which part no other one.
    pub fn own(&self) -> Self {
        let html = if has_paragraph(&self.html) {
            self.html.clone()
        } else {
            format!("<p>{}</p>", self.html)
        };
        Self {
            html,
            text: self.text.clone(),
            ..Self::default()
        }
    }
}
// One line of the page, and where its words are in the plain text.
struct Line {
    para: usize,
    start: usize,
    end: usize,
    plain: Range<usize>,
}

// Every character between the tags, as a browser gives them.
fn raw(html: &str) -> String {
    let (mut out, mut rest) = (String::new(), html);
    while !rest.is_empty() {
        let (tag, source, after) = token(rest);
        if tag.is_none() {
            out += &neo::decode(source);
        }
        rest = after;
    }
    out
}
fn has_paragraph(html: &str) -> bool {
    let mut rest = html;
    while !rest.is_empty() {
        let (tag, _, after) = token(rest);
        if tag.is_some_and(|tag| name(tag).1 == "p") {
            return true;
        }
        rest = after;
    }
    false
}
fn under(before: String, para: Para) -> Rc<Para> {
    Rc::new(Para { before, ..para })
}
fn with(mut left: Vec<Piece>, right: &[Piece]) -> Vec<Piece> {
    left.extend_from_slice(right);
    left
}

impl Para {
    // The plain text before a byte. A line break has none, and a footnote its own.
    fn plain(&self, to: usize) -> String {
        if self.pieces.is_empty() {
            let whole = || raw(self.source.as_deref().unwrap_or_default());
            return if to < self.text.len() {
                self.text[..to].replace('\n', "")
            } else {
                whole()
            };
        }
        let mut out = String::new();
        for piece in cut(&self.pieces, to).0 {
            match &piece.mark {
                Some(mark) => out += &raw(mark),
                None => out.extend(piece.text.chars().filter(|c| *c != '\n')),
            }
        }
        out
    }
    fn may_part(&self, range: Range<usize>) -> bool {
        self.kind == Kind::Prose && self.may_lose(range)
    }
}

impl Chapter {
    // Capture exactly the selection, including line endings and inline styles.
    // Hidden paragraph metadata and sticky flags stay with the source.
    pub fn copied(&self, a: Place, b: Place) -> Option<Passage> {
        let (first, start) = self.locate(a.min(b));
        let (last, end) = self.locate(a.max(b));
        if (first, start) == (last, end) {
            return None;
        }
        let paras = (first..=last)
            .map(|i| {
                let para = &self.paras[i];
                let from = if i == first { start } else { 0 };
                let to = if i == last { end } else { para.text.len() };
                let mut pieces = cut(&cut(&para.pieces, to).0, from).1;
                pieces.retain(|p| p.mark.is_none() || p.text == DAGGER);
                if para.pieces.is_empty() {
                    pieces.push(words(&para.text[from..to], &[]));
                }
                Rc::new(Para::new("<p>", pieces))
            })
            .collect();
        let selected = Self {
            paras,
            tail: String::new(),
        };
        Some(Passage {
            html: selected.html(),
            text: selected.said(),
            ..Passage::default()
        })
    }

    // Clipboard paragraphs join the surrounding text like an ordinary paste.
    pub fn paste(
        &self,
        a: Place,
        b: Place,
        passage: &Passage,
        notes_page: bool,
    ) -> Result<(Self, Place, Vec<String>), Protected> {
        let source = passage.paper().ok_or(Protected)?;
        let mut from = self.locate(a.min(b));
        let mut to = self.locate(a.max(b));
        if from.0 == to.0
            && self.paras[from.0].kind == Kind::Ghost
            && !passage.text.trim_matches('\n').is_empty()
        {
            (from.1, to.1) = (0, self.paras[from.0].text.len());
        }
        if from == to && self.paras[from.0].kind == Kind::Break {
            return Err(Protected);
        }
        let mut lines = Vec::new();
        for para in &source.paras {
            let mut pieces = para.pieces.clone();
            if notes_page {
                pieces.retain(|piece| piece.mark.is_none());
            }
            let text: String = pieces.iter().map(|p| p.text.as_str()).collect();
            for line in text.split('\n') {
                let (part, rest) = cut(&pieces, line.len());
                lines.push(part);
                pieces = cut(&rest, 1).1;
            }
        }
        let last = lines.len() - 1;
        let end: usize = lines[last].iter().map(|p| p.text.len()).sum();
        let removed = |from, to| {
            self.notes()
                .into_iter()
                .filter_map(|(at, words)| (from <= at && at < to).then_some(words))
                .collect()
        };
        if let Some((gone, below)) = self.whole_line_range(from, to, &passage.text) {
            self.protect_lines(&gone)?;
            let start = self.whereis(from.0, from.1);
            let shed = removed(start, self.whereis(to.0, to.1));
            let open = self.paras[from.0].next_open();
            let kept = if below { 1..lines.len() } else { 0..last };
            let fresh = lines
                .drain(kept)
                .map(|line| Para::new(&open, line))
                .collect();
            let next = self.splice(gone, fresh).whole()?;
            return Ok((next, (start.0 + last, end), shed));
        }
        let (from, to) = self.widen(from, to, &passage.text)?;
        let shed = removed(self.whereis(from.0, from.1), self.whereis(to.0, to.1));
        let next = self.join_lines(from, to, lines)?.whole()?;
        let at = next.whereis(from.0 + last, end + if last == 0 { from.1 } else { 0 });
        Ok((next, at, shed))
    }

    // Whether there are words of the writer between two places. Gray lines and section
    // breaks are none.
    pub fn has_words(&self, a: Place, b: Place) -> bool {
        let (from, to) = (self.locate(a.min(b)), self.locate(a.max(b)));
        let written = |i: usize| {
            let para = &self.paras[i];
            let start = if i == from.0 { from.1 } else { 0 };
            let end = if i == to.0 { to.1 } else { para.text.len() };
            let words = para.text.get(start..end).unwrap_or_default();
            !matches!(para.kind, Kind::Ghost | Kind::Break) && !words.trim().is_empty()
        };
        (from.0..=to.0).any(written)
    }
    // The chapter without this passage, the passage, and the place where it was.
    pub fn cut(&self, a: Place, b: Place) -> Result<(Self, Passage, Place), Protected> {
        let (mut from, mut to) = (self.locate(a.min(b)), self.locate(a.max(b)));
        let size = |para: usize| self.paras[para].text.len();
        let is_break = |para: usize| self.paras[para].kind == Kind::Break;
        if from == to {
            return Err(Protected);
        }
        // A section break goes whole.
        if is_break(from.0) && from.1 < BREAK {
            from.1 = 0;
        }
        if is_break(to.0) && to.1 > 0 {
            to.1 = BREAK;
        }
        // The end of the line above and the start of the line below are not parts of it.
        if from.0 < to.0 && from.1 > 0 && from.1 == size(from.0) {
            from = (from.0 + 1, 0);
        }
        if from.0 < to.0 && to.1 == 0 {
            to = (to.0 - 1, size(to.0 - 1));
        }
        let ((first, start), (last, end)) = (from, to);
        if from == to && size(first) > 0 {
            return Err(Protected);
        }
        let (upper, lower) = (&self.paras[first], &self.paras[last]);
        let joins = [start > 0, end < size(last)];
        let one = first == last;
        let upper_end = if one { end } else { size(first) };
        let lower_start = if one { start } else { 0 };
        if joins[0] && !upper.may_part(start..upper_end)
            || joins[1] && !lower.may_part(lower_start..end)
        {
            return Err(Protected);
        }
        let (left, _) = cut(&upper.pieces, start);
        let (_, right) = cut(&lower.pieces, end);
        let mut next = self.clone();
        let mut passage = Passage {
            joins,
            ..Passage::default()
        };
        if one && joins != [false; 2] {
            let inside = cut(&cut(&upper.pieces, end).0, start).1;
            let words = Para::new("<p>", inside);
            let html = words.html();
            let html = html
                .strip_prefix("<p>")
                .and_then(|h| h.strip_suffix("</p>"));
            passage.html = html.unwrap_or_default().to_owned();
            passage.text = words.said();
            passage.joins = [true; 2];
            let stays = Para::new(&upper.open, with(left, &right));
            next.paras[first] = under(upper.before.clone(), stays);
        } else {
            let mut gone = self.paras[first..=last].to_vec();
            if joins[0] {
                let part = cut(&upper.pieces, start).1;
                gone[0] = Rc::new(Para::new(&upper.open, part));
            }
            if joins[1] {
                let part = Para::new(&lower.open, cut(&lower.pieces, end).0);
                let before = if joins[0] { &lower.before[..] } else { "" };
                gone[last - first] = under(before.to_owned(), part);
            }
            let stays = match joins {
                [true, true] => Some((upper, &upper.open[..], with(left, &right))),
                [true, false] => Some((upper, &upper.open[..], left)),
                [false, true] => Some((lower, &lower.open[..], right)),
                [false, false] => None,
            };
            let stays = stays
                .map(|(from, open, pieces)| under(from.before.clone(), Para::new(open, pieces)));
            passage.line = stays.is_none() && last + 1 == self.paras.len();
            let line = passage
                .line
                .then(|| Rc::new(Para::new(&lower.next_open(), Vec::new())));
            next.paras.splice(first..=last, stays.or(line));
            let gone = Self {
                paras: gone,
                tail: String::new(),
            };
            passage.html = gone.html();
            passage.text = gone.said();
            gone.checked().ok_or(Protected)?;
        }
        let next = next.whole()?;
        let at = next.whereis(first, start);
        passage.gap = next.gap(at);
        Ok((next, passage, at))
    }
    // The chapter with this passage in it, and where the passage starts and ends.
    // Whole paragraphs go between two others, and never into one.
    pub fn put(&self, at: Place, passage: &Passage) -> Result<(Self, Place, Place), Protected> {
        let (i, byte) = self.locate(at);
        let host = &self.paras[i];
        let no_line = host.source.as_deref() == Some("");
        let mut joins = passage.joins;
        let (mut parts, tail) = if has_paragraph(&passage.html) || joins != [true; 2] {
            let read = Self::parse(&passage.html).ok_or(Protected)?;
            (read.paras, read.tail)
        } else {
            let pieces = read_pieces(&passage.html).ok_or(Protected)?;
            (vec![Rc::new(Para::new("<p>", pieces))], String::new())
        };
        let count = parts.len();
        let open = host.kind == Kind::Prose && !no_line;
        joins[0] &= open && parts[0].kind == Kind::Prose;
        joins[1] &= open && parts[count - 1].kind == Kind::Prose;
        let (left, right) = cut(&host.pieces, byte);
        let mut end = parts[count - 1].text.len();
        let mut start = 0;
        let mut fresh = Vec::new();
        let mut below = None;
        if no_line || passage.line && host.is_blank() {
            Rc::make_mut(&mut parts[0])
                .before
                .insert_str(0, &host.before);
        } else if joins == [false; 2] {
            if byte > 0 {
                fresh.push(host.clone());
            } else {
                below = Some(host.clone());
            }
        } else {
            let above = joins[0] || byte > 0;
            if joins[0] {
                start = byte;
                if count == 1 {
                    end += byte;
                }
                let before = host.before.clone() + &parts[0].before;
                let pieces = with(left, &parts[0].pieces);
                parts[0] = under(before, Para::new(&host.open, pieces));
            } else if above {
                fresh.push(under(host.before.clone(), Para::new(&host.open, left)));
            }
            if joins[1] && !right.is_empty() {
                let last = &parts[count - 1];
                let pieces = with(last.pieces.clone(), &right);
                let (open, notes) = if above {
                    (&last.open, "")
                } else {
                    (&host.open, &host.before[..])
                };
                let before = last.before.clone() + notes;
                parts[count - 1] = under(before, Para::new(open, pieces));
            } else if !above {
                below = Some(host.clone());
            } else if !right.is_empty() {
                below = Some(Rc::new(Para::new(&host.open, right)));
            }
        }
        let first = i + fresh.len();
        fresh.append(&mut parts);
        fresh.extend(below);
        let mut next = self.clone();
        let after = i + fresh.len();
        next.paras.splice(i..=i, fresh);
        // What NEO has after the last paragraph is only kept.
        match next.paras.get_mut(after) {
            Some(para) if !tail.is_empty() => Rc::make_mut(para).before.insert_str(0, &tail),
            Some(_) => {}
            None => next.tail.insert_str(0, &tail),
        }
        let next = next.whole()?;
        let (start, end) = (
            next.whereis(first, start),
            next.whereis(first + count - 1, end),
        );
        Ok((next, start, end))
    }
    // One empty line and nothing else.
    pub fn is_blank(&self) -> bool {
        self.paras.len() == 1 && self.paras[0].is_blank()
    }
    // Every place above, between and below the paragraphs. An empty line at the end has
    // none below it.
    pub fn gaps(&self) -> Vec<Place> {
        let mut all = vec![(0, 0)];
        for (i, para) in self.paras.iter().enumerate() {
            if !para.text.is_empty() {
                all.push(self.whereis(i, para.text.len()));
            } else if i + 1 < self.paras.len() {
                all.push(self.whereis(i + 1, 0));
            }
        }
        all
    }
    // The one of them that whole paragraphs go to: below the paragraph of this place.
    pub fn gap_after(&self, at: Place) -> Place {
        let (i, byte) = self.locate(at);
        let end = if byte > 0 {
            self.paras[i].text.len()
        } else {
            0
        };
        self.whereis(i, end)
    }
    // Only when the file is read back as the same lines.
    fn whole(self) -> Result<Self, Protected> {
        let loose = |pair: &[Rc<Para>]| pair.iter().all(|p| p.kind == Kind::Stray);
        if self.paras.windows(2).any(loose) {
            return Err(Protected);
        }
        self.checked().ok_or(Protected)
    }

    // The chapter's text as NEO searches it, with no mark between paragraphs.
    pub fn plain(&self) -> String {
        let mut out = String::new();
        for para in &self.paras {
            out += &raw(&para.before);
            out += &para.plain(para.text.len());
        }
        out + &raw(&self.tail)
    }
    fn plain_lines(&self) -> Vec<Line> {
        let (mut lines, mut from) = (Vec::new(), 0);
        for (i, para) in self.paras.iter().enumerate() {
            from += raw(&para.before).len();
            let mut start = 0;
            for line in para.text.split('\n') {
                let end = start + line.len();
                let plain = from + para.plain(start).len()..from + para.plain(end).len();
                lines.push(Line {
                    para: i,
                    start,
                    end,
                    plain,
                });
                start = end + 1;
            }
            from += para.plain(para.text.len()).len();
        }
        lines
    }
    // Where a byte of a line is in the plain text.
    fn plain_at(&self, line: &Line, byte: usize) -> usize {
        let para = &self.paras[line.para];
        let before = para.plain(line.start).len();
        line.plain.start + para.plain(line.start + byte).len() - before
    }
    fn gap(&self, at: Place) -> usize {
        let lines = self.plain_lines();
        if self.plain_at(&lines[at.0], at.1) > lines[at.0].plain.start {
            return 0;
        }
        let above = lines[..at.0].iter().rposition(|l| !l.plain.is_empty());
        above.map_or(at.0 + 1, |i| at.0 - i)
    }
    // The words before and after a place, at most 60 UTF-16 units of each.
    pub fn around(&self, at: Place) -> (String, String) {
        let plain = self.plain();
        let lines = self.plain_lines();
        let middle = self.plain_at(&lines[at.0], at.1);
        let (before, after) = plain.split_at(middle);
        let fits = |chars: &mut dyn Iterator<Item = char>| {
            let mut units = 0;
            let fitting = chars.take_while(|c| {
                units += c.len_utf16();
                units <= AROUND
            });
            fitting.map(char::len_utf8).sum::<usize>()
        };
        let kept = before.len() - fits(&mut before.chars().rev());
        (
            before[kept..].to_owned(),
            after[..fits(&mut after.chars())].to_owned(),
        )
    }
    // Where these words are in the plain text, also when they overlap.
    pub fn finds(&self, words: &str) -> Vec<usize> {
        let plain = self.plain();
        let starts = plain.char_indices().map(|(i, _)| i);
        starts
            .filter(|i| !words.is_empty() && plain[*i..].starts_with(words))
            .collect()
    }
    // The place at an offset of the plain text, and this many lines below it. Lines that
    // are not empty are never passed.
    pub fn spot(&self, offset: usize, gap: usize) -> Place {
        let lines = self.plain_lines();
        let words = |l: &Line| !l.plain.is_empty() && l.plain.start < offset;
        let above = lines.iter().rposition(words);
        if let Some(i) = above
            && (gap == 0 || offset < lines[i].plain.end)
        {
            let line = &lines[i];
            let text = &self.paras[line.para].text[line.start..line.end];
            let mut starts = text.grapheme_indices(true).map(|(at, _)| at);
            let found = starts.find(|at| self.plain_at(line, *at) >= offset);
            return (i, found.unwrap_or(text.len()));
        }
        let mut at = above.map_or(0, |i| i + 1);
        for _ in 1..gap {
            if at + 1 < lines.len() && lines[at].plain.is_empty() {
                at += 1;
            }
        }
        if at < lines.len() {
            (at, 0)
        } else {
            let last = lines.len() - 1;
            (last, lines[last].end - lines[last].start)
        }
    }
}
#[cfg(test)]
#[path = "passage_tests.rs"]
mod tests;
