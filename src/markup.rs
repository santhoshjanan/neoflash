// One NEO chapter as lines of text with their styles, and back to NEO's file format.
// A paragraph that was not edited keeps its exact source. NEO's rules are at d01b351.
use crate::{document::canonical, neo};
use std::{ops::Range, rc::Rc};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Bold,
    Italic,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    pub range: Range<usize>,
    pub bold: bool,
    pub italic: bool,
}
// The edit would lose something that NeoFlash cannot write back.
#[derive(Debug, PartialEq, Eq)]
pub struct Protected;
// A line and a byte in it.
pub type Place = (usize, usize);

#[derive(Clone, Debug, PartialEq)]
pub struct Chapter {
    paras: Vec<Rc<Para>>,
    // What is hidden after the last line.
    tail: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Prose,
    Break,
    // Formatting that NeoFlash does not know.
    Locked,
    // Words outside any paragraph.
    Stray,
}
#[derive(Clone, Debug, PartialEq)]
struct Para {
    // Hidden notes, comments and spaces above it.
    before: String,
    open: String,
    kind: Kind,
    pieces: Vec<Piece>,
    text: String,
    // None once the writer has changed it.
    source: Option<String>,
}
#[derive(Clone, Debug, PartialEq)]
struct Piece {
    text: String,
    // A footnote or flag, which is never taken apart.
    mark: Option<String>,
    // Outermost first.
    tags: Vec<&'static str>,
}

const TAGS: [&str; 9] = ["b", "strong", "i", "em", "u", "s", "strike", "sub", "sup"];
const BOLD: [&str; 2] = ["b", "strong"];
const ITALIC: [&str; 2] = ["i", "em"];
const BREAK: usize = "***".len();

// The tag that starts here or None for text, its source, and what follows.
fn token(rest: &str) -> (Option<&str>, &str, &str) {
    let (tag, after) = match neo::next_tag(rest) {
        Some((tag, after)) => (Some(tag), after),
        None => {
            let next = rest.char_indices().skip(1).find(|(_, c)| *c == '<');
            (None, &rest[next.map_or(rest.len(), |(i, _)| i)..])
        }
    };
    (tag, &rest[..rest.len() - after.len()], after)
}
fn name(tag: &str) -> (bool, String) {
    let inner = tag.strip_prefix('/');
    let name = inner.unwrap_or(tag);
    let end = name.find(|c: char| !c.is_ascii_alphanumeric());
    let name = &name[..end.unwrap_or(name.len())];
    (inner.is_some(), name.to_ascii_lowercase())
}
// The length of the element that starts here, or None when it has no clear end.
fn element(html: &str, wanted: &str) -> Option<usize> {
    let mut rest = token(html).2;
    let mut depth = 1;
    while !rest.is_empty() {
        let (tag, _, after) = token(rest);
        rest = after;
        match name(tag.unwrap_or_default()) {
            (true, found) if found == wanted => depth -= 1,
            (false, found) if found == wanted && wanted == "p" => return None,
            (false, found) if found == wanted => depth += 1,
            _ => {}
        }
        if depth == 0 {
            return Some(html.len() - rest.len());
        }
    }
    None
}
fn has_class(tag: &str, wanted: &str) -> bool {
    neo::classes(tag).split_whitespace().any(|c| c == wanted)
}
fn ghosts(hidden: &str) -> usize {
    let (mut rest, mut count) = (hidden, 0);
    while !rest.is_empty() {
        let (tag, _, after) = token(rest);
        count += usize::from(name(tag.unwrap_or_default()) == (false, "p".into()));
        rest = after;
    }
    count
}
// None when the browser would read more here than NeoFlash does.
fn decoded(raw: &str) -> Option<String> {
    for (i, _) in raw.match_indices('&') {
        let after = &raw[i + 1..];
        if !after.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '#') {
            continue;
        }
        let entity = after.split_once(';')?.0;
        let known = match neo::decode(&format!("&{entity};")).chars().next()? {
            '&' => entity == "amp",
            '\t' | '\n' => true,
            c => !c.is_control(),
        };
        if !known {
            return None;
        }
    }
    Some(neo::decode(&canonical(raw)))
}
fn read_pieces(inner: &str) -> Option<Vec<Piece>> {
    let mut pieces: Vec<Piece> = Vec::new();
    let mut open = Vec::new();
    let mut rest = inner;
    while !rest.is_empty() {
        let (tag, source, after) = token(rest);
        rest = after;
        let mut text = |text| {
            pieces.push(Piece {
                text,
                mark: None,
                tags: open.clone(),
            });
        };
        let Some(tag) = tag else {
            text(decoded(source)?);
            continue;
        };
        let (close, name) = name(tag);
        let bare = tag.trim_start_matches('/').eq_ignore_ascii_case(&name);
        if let Some(known) = TAGS.into_iter().find(|t| *t == name && bare) {
            if !close {
                open.push(known);
            } else if open.pop() != Some(known) {
                return None;
            }
        } else if name == "br" && !close && tag[2..].trim_matches([' ', '/']).is_empty() {
            text("\n".into());
        } else if name == "span" && (has_class(tag, "fn") || has_class(tag, "ph-mark")) {
            let from = source.len() + after.len();
            let whole = &inner[inner.len() - from..];
            let whole = &whole[..element(whole, "span")?];
            let shown = if has_class(tag, "fn") { "†" } else { "⚑" };
            pieces.push(Piece {
                text: shown.into(),
                mark: Some(whole.to_owned()),
                tags: open.clone(),
            });
            rest = &inner[inner.len() - from + whole.len()..];
        } else {
            return None;
        }
    }
    // The last line break only holds the line open.
    if let Some(last) = pieces.last_mut()
        && last.text.ends_with('\n')
    {
        last.text.pop();
    }
    open.is_empty().then(|| tidy(pieces))
}
fn tidy(pieces: Vec<Piece>) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    for piece in pieces {
        match out.last_mut() {
            _ if piece.text.is_empty() => {}
            Some(last)
                if last.mark.is_none() && piece.mark.is_none() && last.tags == piece.tags =>
            {
                last.text += &piece.text;
            }
            _ => out.push(piece),
        }
    }
    out
}
// The pieces before and after a byte. A mark is never cut.
fn cut(pieces: &[Piece], at: usize) -> (Vec<Piece>, Vec<Piece>) {
    let (mut left, mut right, mut start) = (Vec::new(), Vec::new(), 0);
    for piece in pieces {
        let end = start + piece.text.len();
        if end <= at {
            left.push(piece.clone());
        } else if start >= at {
            right.push(piece.clone());
        } else {
            let part = |text: &str| Piece {
                text: text.into(),
                ..piece.clone()
            };
            left.push(part(&piece.text[..at - start]));
            right.push(part(&piece.text[at - start..]));
        }
        start = end;
    }
    (left, right)
}
fn has(tags: &[&str], style: Style) -> bool {
    let count = |of: [&str; 2]| tags.iter().filter(|t| of.contains(t)).count();
    match style {
        Style::Bold => count(BOLD) > 0,
        // NEO shows an i inside an i upright.
        Style::Italic => count(ITALIC) % 2 == 1,
    }
}

impl Para {
    fn new(open: &str, pieces: Vec<Piece>) -> Self {
        let pieces = tidy(pieces);
        Self {
            before: String::new(),
            open: open.into(),
            kind: Kind::Prose,
            text: pieces.iter().map(|p| p.text.as_str()).collect(),
            pieces,
            source: None,
        }
    }
    fn stray(source: String) -> Self {
        Self {
            kind: Kind::Stray,
            text: neo::plain_text(&source).trim().to_owned(),
            source: Some(source),
            ..Self::new("<p>", Vec::new())
        }
    }
    fn read(tag: &str, source: &str) -> Self {
        let open = token(source).1;
        let end = source.rfind('<').unwrap_or(source.len());
        let class = neo::classes(tag);
        let others = tag.to_ascii_lowercase().replace("class=\"\"", "");
        let plain = if class.is_empty() {
            !others.contains("class")
        } else {
            class
                .split_whitespace()
                .all(|c| matches!(c, "poetry" | "flush"))
        };
        let inner = &source[open.len()..end];
        let pieces = plain.then(|| read_pieces(inner)).flatten();
        let known = pieces.is_some();
        let mut para = Self::new(open, pieces.unwrap_or_default());
        if has_class(tag, "scene-break") {
            (para.kind, para.text) = (Kind::Break, "***".into());
        } else if !known {
            (para.kind, para.text) = (Kind::Locked, neo::plain_text(source));
        }
        para.source = Some(source.into());
        para
    }
    fn lines(&self) -> usize {
        self.text.matches('\n').count() + 1
    }
    fn html(&self) -> String {
        if let Some(source) = &self.source {
            return source.clone();
        }
        let mut out = self.open.clone();
        let mut open: Vec<&str> = Vec::new();
        let close = |out: &mut String, tags: &[&str]| {
            for tag in tags.iter().rev() {
                *out += &format!("</{tag}>");
            }
        };
        for piece in &self.pieces {
            let same = open.iter().zip(&piece.tags).take_while(|(a, b)| a == b);
            let same = same.count();
            close(&mut out, &open[same..]);
            open.truncate(same);
            for tag in &piece.tags[same..] {
                out += &format!("<{tag}>");
                open.push(tag);
            }
            if let Some(mark) = &piece.mark {
                out += mark;
                continue;
            }
            for c in piece.text.chars() {
                match c {
                    '&' => out += "&amp;",
                    '<' => out += "&lt;",
                    '>' => out += "&gt;",
                    '\u{a0}' => out += "&nbsp;",
                    '\n' => out += "<br>",
                    c => out.push(c),
                }
            }
        }
        close(&mut out, &open);
        if self.text.is_empty() || self.text.ends_with('\n') {
            out += "<br>";
        }
        out + "</p>"
    }
    // The tag of a paragraph that starts below this one.
    fn next_open(&self) -> String {
        let known = |c: &str| has_class(&self.open, c);
        let style = self.open.split_once(" style=\"");
        match style.and_then(|(_, after)| after.split_once('"')) {
            Some((style, _)) if !known("poetry") && !known("flush") => {
                format!("<p style=\"{style}\">")
            }
            _ => "<p>".into(),
        }
    }
    fn styles(&self) -> Vec<Vec<Shown>> {
        let mut lines: Vec<Vec<Shown>> = vec![Vec::new(); self.lines()];
        let (mut line, mut column) = (0, 0);
        for piece in &self.pieces {
            let bold = has(&piece.tags, Style::Bold);
            let italic = has(&piece.tags, Style::Italic);
            for (i, part) in piece.text.split('\n').enumerate() {
                if i > 0 {
                    (line, column) = (line + 1, 0);
                }
                let range = column..column + part.len();
                column = range.end;
                if range.is_empty() || !(bold || italic) {
                    continue;
                }
                match lines[line].last_mut() {
                    Some(last)
                        if last.range.end == range.start
                            && (last.bold, last.italic) == (bold, italic) =>
                    {
                        last.range.end = range.end;
                    }
                    _ => lines[line].push(Shown {
                        range,
                        bold,
                        italic,
                    }),
                }
            }
        }
        lines
    }
    fn may_lose(&self, range: Range<usize>) -> bool {
        let mut start = 0;
        self.kind == Kind::Break
            || self.kind == Kind::Prose
                && self.pieces.iter().all(|piece| {
                    let at = start;
                    start += piece.text.len();
                    piece.mark.is_none() || start <= range.start || at >= range.end
                })
    }
    // NEO counts UTF-16 units, and nothing for a line break.
    fn byte(&self, mut units: usize) -> usize {
        let whole = [Piece {
            text: self.text.clone(),
            mark: None,
            tags: Vec::new(),
        }];
        let pieces = if self.pieces.is_empty() {
            &whole
        } else {
            &self.pieces[..]
        };
        let mut at = 0;
        'pieces: for piece in pieces {
            if let Some(mark) = &piece.mark {
                let inside = token(mark).2;
                let inside = &inside[..inside.find('<').unwrap_or(inside.len())];
                let size = neo::decode(inside).encode_utf16().count();
                if units == 0 || units < size {
                    break;
                }
                units -= size;
                at += piece.text.len();
                continue;
            }
            for c in piece.text.chars() {
                let size = if c == '\n' { 0 } else { c.len_utf16() };
                if units == 0 || units < size {
                    break 'pieces;
                }
                units -= size;
                at += c.len_utf8();
            }
        }
        let starts = self.text.grapheme_indices(true).map(|(i, _)| i);
        let known = starts.chain([self.text.len()]);
        known.take_while(|i| *i <= at).fold(0, |_, i| i)
    }
}

impl Chapter {
    // None means that the file can only be read.
    pub fn parse(html: &str) -> Option<Self> {
        let mut paras = Vec::new();
        let (mut before, mut gap) = (String::new(), String::new());
        let mut rest = html;
        loop {
            let (tag, source, after) = token(rest);
            let (close, name) = name(tag.unwrap_or_default());
            let starts = name == "p" && !close;
            if starts || rest.is_empty() {
                // Words between paragraphs are shown, and everything else is only kept.
                let gap = std::mem::take(&mut gap);
                let words = neo::plain_text(&gap);
                if words.chars().any(|c| !c.is_whitespace() && c != '\u{feff}') {
                    let mut stray = Para::stray(gap);
                    stray.before = std::mem::take(&mut before);
                    paras.push(Rc::new(stray));
                } else {
                    before += &gap;
                }
            }
            if rest.is_empty() {
                break;
            }
            if starts {
                let (whole, after) = rest.split_at(element(rest, "p")?);
                rest = after;
                let tag = tag.unwrap_or_default();
                if has_class(tag, "ghost") {
                    before += whole;
                } else {
                    let mut para = Para::read(tag, whole);
                    para.before = std::mem::take(&mut before);
                    paras.push(Rc::new(para));
                }
                continue;
            }
            // The browser does not read tags inside these.
            if matches!(
                &name[..],
                "script" | "style" | "textarea" | "title" | "template"
            ) {
                return None;
            }
            gap += source;
            rest = after;
        }
        if paras.is_empty() {
            let mut empty = Para::new("<p>", Vec::new());
            empty.source = Some(String::new());
            empty.before = std::mem::take(&mut before);
            paras.push(Rc::new(empty));
        }
        let chapter = Self {
            paras,
            tail: before,
        };
        (chapter.html() == html).then_some(chapter)
    }
    pub fn html(&self) -> String {
        let mut out = String::new();
        for para in &self.paras {
            out += &para.before;
            out += &para.html();
        }
        out + &self.tail
    }
    pub fn text(&self) -> String {
        let all: Vec<_> = self.paras.iter().map(|p| p.text.as_str()).collect();
        all.join("\n")
    }
    // The paragraph with this line, and where the line starts in it.
    fn find(&self, line: usize) -> (usize, usize) {
        let mut first = 0;
        for (i, para) in self.paras.iter().enumerate() {
            let lines = para.lines();
            if line < first + lines {
                let before = para.text.split('\n').take(line - first);
                return (i, before.map(|l| l.len() + 1).sum());
            }
            first += lines;
        }
        let last = self.paras.len() - 1;
        (last, self.paras[last].text.len())
    }
    fn locate(&self, (line, byte): Place) -> (usize, usize) {
        let (para, start) = self.find(line);
        (para, start + byte)
    }
    fn whereis(&self, para: usize, byte: usize) -> Place {
        let above: usize = self.paras[..para].iter().map(|p| p.lines()).sum();
        let text = &self.paras[para].text[..byte];
        let start = text.rfind('\n').map_or(0, |i| i + 1);
        (above + text.matches('\n').count(), byte - start)
    }
    // Where the bold and italic words of a line are.
    #[cfg(test)]
    pub fn styles(&self, line: usize) -> Vec<Shown> {
        self.all_styles().swap_remove(line)
    }
    // The same for every line.
    pub fn all_styles(&self) -> Vec<Vec<Shown>> {
        self.paras.iter().flat_map(|para| para.styles()).collect()
    }
    // Whether new words here would be bold and italic.
    pub fn typing(&self, at: Place) -> (bool, bool) {
        let (para, byte) = self.locate(at);
        let (left, right) = cut(&self.paras[para].pieces, byte);
        let like = left.last().or(right.first());
        like.map_or((false, false), |piece| {
            (
                has(&piece.tags, Style::Bold),
                has(&piece.tags, Style::Italic),
            )
        })
    }
    // NEO's saved caret, moved to the nearest place that is on the page.
    pub fn place(&self, paragraph: usize, utf16: usize) -> Place {
        let mut count = 0;
        for (i, para) in self.paras.iter().enumerate() {
            count += ghosts(&para.before);
            if paragraph < count {
                return self.whereis(i, 0);
            }
            if para.kind == Kind::Stray || para.source.as_deref() == Some("") {
                continue;
            }
            if paragraph == count {
                return self.whereis(i, para.byte(utf16));
            }
            count += 1;
        }
        let last = self.paras.len() - 1;
        self.whereis(last, self.paras[last].text.len())
    }

    // Puts text in place of a range, and answers with the range that really went:
    // a section break always goes whole.
    pub fn replace(&mut self, a: Place, b: Place, text: &str) -> Result<(Place, Place), Protected> {
        let text = canonical(text);
        let (mut from, mut to) = (self.locate(a.min(b)), self.locate(a.max(b)));
        if from == to && text.is_empty() {
            return Ok((a, b));
        }
        let mut next = self.whole_lines(from, to, &text);
        if next.is_none() {
            (from, to) = self.widen(from, to, &text)?;
            next = self.whole_lines(from, to, &text);
        }
        let mut next = match next {
            Some(next) => next?,
            None => self.join(from, to, &text)?,
        };
        // An empty file has a line but no paragraph, until there is something to write.
        if next.paras.len() > 1 {
            for para in &mut next.paras {
                if para.source.as_deref() == Some("") {
                    Rc::make_mut(para).source = None;
                }
            }
        }
        let loose = |pair: &[Rc<Para>]| {
            pair[0].kind == Kind::Stray
                && pair[1].kind == Kind::Stray
                && ghosts(&pair[1].before) == 0
        };
        if next.paras.windows(2).any(loose) {
            return Err(Protected);
        }
        let range = (self.whereis(from.0, from.1), self.whereis(to.0, to.1));
        *self = next;
        Ok(range)
    }
    // Lines that come or go completely leave the line beside them as it is.
    fn whole_lines(
        &self,
        (first, from): (usize, usize),
        (last, to): (usize, usize),
        text: &str,
    ) -> Option<Result<Self, Protected>> {
        let end = |para: usize| self.paras[para].text.len();
        let below = from == end(first)
            && to == end(last)
            && (text.is_empty() || text.starts_with('\n'))
            && (first < last || !text.is_empty());
        let above = from == 0 && to == 0 && (text.is_empty() || text.ends_with('\n'));
        let gone = if below {
            first + 1..last + 1
        } else if above {
            first..last
        } else {
            return None;
        };
        let lost = &self.paras[gone.clone()];
        if !lost.iter().all(|p| p.may_lose(0..p.text.len().max(1))) {
            return Some(Err(Protected));
        }
        let lines = if below {
            text.strip_prefix('\n')
        } else {
            text.strip_suffix('\n')
        };
        let beside = &self.paras[first];
        let tags = match beside.pieces.last() {
            Some(piece) if below => piece.tags.clone(),
            _ => Vec::new(),
        };
        let fresh = lines.into_iter().flat_map(|lines| lines.split('\n'));
        let fresh = fresh.map(|line| Para::new(&beside.next_open(), vec![words(line, &tags)]));
        Some(Ok(self.splice(gone, fresh.collect())))
    }
    // A section break is only ever removed as a whole.
    #[allow(clippy::type_complexity)]
    fn widen(
        &self,
        from: (usize, usize),
        to: (usize, usize),
        text: &str,
    ) -> Result<((usize, usize), (usize, usize)), Protected> {
        let is_break = |para: usize| self.paras[para].kind == Kind::Break;
        let (mut start, mut end) = (from.1, to.1);
        let joins = from.0 < to.0;
        if is_break(from.0) {
            if from == to || (start > 0 && !text.is_empty() && !(joins && start == BREAK)) {
                return Err(Protected);
            }
            start = 0;
        }
        if is_break(to.0) {
            if end < BREAK && !text.is_empty() && !(joins && end == 0) {
                return Err(Protected);
            }
            end = BREAK;
        }
        Ok(((from.0, start), (to.0, end)))
    }
    fn join(
        &self,
        (first, from): (usize, usize),
        (last, to): (usize, usize),
        text: &str,
    ) -> Result<Self, Protected> {
        for (i, para) in self.paras.iter().enumerate().take(last + 1).skip(first) {
            let start = if i == first { from } else { 0 };
            let end = if i == last { to } else { para.text.len() };
            if !para.may_lose(start..end) {
                return Err(Protected);
            }
        }
        let (upper, lower) = (&self.paras[first], &self.paras[last]);
        let plain = Para::new("<p>", Vec::new());
        let lead = [upper, lower].into_iter().find(|p| p.kind != Kind::Break);
        let lead = lead.map_or(&plain, |p| p);
        let (mut left, gone) = cut(&upper.pieces, from);
        let (_, right) = cut(&lower.pieces, to);
        // New words look like the first word they replace, or like the word before them.
        let like = if (first, from) == (last, to) {
            left.last().or(gone.first())
        } else {
            gone.first().or(left.last())
        };
        let tags = like.map_or(Vec::new(), |piece| piece.tags.clone());
        let mut fresh = Vec::new();
        let mut lines = text.split('\n').peekable();
        while let Some(line) = lines.next() {
            left.push(words(line, &tags));
            if lines.peek().is_none() {
                left.extend_from_slice(&right);
            }
            let open = if fresh.is_empty() {
                lead.open.clone()
            } else {
                lead.next_open()
            };
            fresh.push(Para::new(&open, std::mem::take(&mut left)));
        }
        fresh[0].before = upper.before.clone();
        // Without its first line's notes, which stay where they are.
        let mut rest = self.clone();
        Rc::make_mut(&mut rest.paras[first]).before.clear();
        Ok(rest.splice(first..last + 1, fresh))
    }
    // Hidden notes of the lines that go move to the next line.
    fn splice(&self, gone: Range<usize>, fresh: Vec<Para>) -> Self {
        let mut next = self.clone();
        let kept: String = self.paras[gone.clone()]
            .iter()
            .map(|p| p.before.as_str())
            .collect();
        if !kept.is_empty() {
            match next.paras.get_mut(gone.end) {
                Some(para) => Rc::make_mut(para).before.insert_str(0, &kept),
                None => next.tail.insert_str(0, &kept),
            }
        }
        next.paras.splice(gone, fresh.into_iter().map(Rc::new));
        next
    }

    // Turns a style on for the whole range, or off when all of it has the style.
    pub fn toggle(&mut self, a: Place, b: Place, style: Style) -> Result<(), Protected> {
        let (first, from) = self.locate(a.min(b));
        let (last, to) = self.locate(a.max(b));
        let mut parts = Vec::new();
        for (i, para) in self.paras.iter().enumerate().take(last + 1).skip(first) {
            let start = if i == first { from } else { 0 };
            let end = if i == last { to } else { para.text.len() };
            if start >= end || para.kind == Kind::Break {
                continue;
            }
            if para.kind != Kind::Prose {
                return Err(Protected);
            }
            let (left, rest) = cut(&para.pieces, start);
            let (inside, right) = cut(&rest, end - start);
            parts.push((i, left, inside, right));
        }
        let mut inside = parts.iter().flat_map(|(_, _, inside, _)| inside);
        let on = !inside.all(|piece| has(&piece.tags, style));
        for (i, mut pieces, inside, right) in parts {
            for mut piece in inside {
                if has(&piece.tags, style) != on {
                    match style {
                        Style::Bold => piece.tags.retain(|t| !BOLD.contains(t)),
                        Style::Italic => piece.tags.retain(|t| !ITALIC.contains(t)),
                    }
                    match style {
                        Style::Bold if on => piece.tags.insert(0, "b"),
                        Style::Italic if on => piece.tags.push("i"),
                        _ => {}
                    }
                }
                pieces.push(piece);
            }
            pieces.extend(right);
            let old = &self.paras[i];
            let mut para = Para::new(&old.open, pieces);
            para.before = old.before.clone();
            self.paras[i] = Rc::new(para);
        }
        Ok(())
    }
}
fn words(text: &str, tags: &[&'static str]) -> Piece {
    Piece {
        text: text.into(),
        mark: None,
        tags: tags.to_vec(),
    }
}
#[cfg(test)]
#[path = "markup_tests.rs"]
mod tests;
