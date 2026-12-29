// One NEO chapter as lines of text with their styles, and back to NEO's file format.
// A paragraph that was not edited keeps its exact source. NEO's rules are at d01b351.
use crate::progress::{self, Unit};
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
    // An outline note that is not yet the writer's prose.
    pub gray: bool,
    // A footnote's number or a flag.
    pub mark: bool,
}
// The edit would lose something that NeoFlash cannot write back.
#[derive(Debug, PartialEq, Eq)]
pub struct Protected;
// What Enter does at one place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enter {
    Nothing,
    Line,
    // An empty line of poetry becomes prose.
    Plain,
    Break,
    Split,
}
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
    // An outline note standing on the page.
    Ghost,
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
const PAUSE: &str = "<p class=\"scene-break\">***</p>";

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
// The tag of a gray line that has become prose. It keeps its section's mark.
fn written(open: &str) -> String {
    if !has_class(open, "ghost") {
        return open.to_owned();
    }
    let kept = neo::classes(open).split_whitespace();
    let kept: Vec<_> = kept.filter(|c| *c != "ghost").collect();
    let kept = kept.join(" ");
    let class = format!(" class=\"{}\"", neo::classes(open));
    let new = if kept.is_empty() {
        String::new()
    } else {
        format!(" class=\"{kept}\"")
    };
    open.replacen(&class, &new, 1)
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
            let shown = if has_class(tag, "fn") { DAGGER } else { "⚑" };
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
    // Words outside any paragraph, as a paragraph of their own. They get its tags once
    // they are changed. None when there is more to them than words and their styles.
    fn loose(source: &str) -> Option<Self> {
        let pieces = read_pieces(source)?;
        Some(Self {
            source: Some(source.into()),
            ..Self::new("<p>", pieces)
        })
    }
    // Whether its source has no tags of its own around it.
    fn is_bare(&self) -> bool {
        let source = self.source.as_deref().unwrap_or("<p>");
        let (tag, ..) = token(source);
        name(tag.unwrap_or_default()) != (false, "p".into())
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
                .all(|c| matches!(c, "poetry" | "flush" | "ghost"))
        };
        let inner = &source[open.len()..end];
        let pieces = plain.then(|| read_pieces(inner)).flatten();
        let known = pieces.is_some();
        let mut para = Self::new(open, pieces.unwrap_or_default());
        if has_class(tag, "scene-break") {
            (para.kind, para.text) = (Kind::Break, "***".into());
        } else if !known {
            (para.kind, para.text) = (Kind::Locked, neo::plain_text(source));
        } else if has_class(tag, "ghost") {
            para.kind = Kind::Ghost;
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
            let mark = piece.mark.is_some();
            // A mark looks the same everywhere.
            let (bold, italic) = (bold && !mark, italic && !mark);
            for (i, part) in piece.text.split('\n').enumerate() {
                if i > 0 {
                    (line, column) = (line + 1, 0);
                }
                let range = column..column + part.len();
                column = range.end;
                if range.is_empty() || !(bold || italic || mark) {
                    continue;
                }
                match lines[line].last_mut() {
                    Some(last)
                        if last.range.end == range.start
                            && (last.bold, last.italic, last.mark) == (bold, italic, mark) =>
                    {
                        last.range.end = range.end;
                    }
                    _ => lines[line].push(Shown {
                        range,
                        bold,
                        italic,
                        gray: false,
                        mark,
                    }),
                }
            }
        }
        if self.kind == Kind::Ghost {
            for (line, text) in lines.iter_mut().zip(self.text.split('\n')) {
                line.retain(|shown| shown.mark);
                let whole = Shown {
                    range: 0..text.len(),
                    bold: false,
                    italic: false,
                    gray: true,
                    mark: false,
                };
                line.insert(0, whole);
            }
        }
        lines
    }
    fn is_blank(&self) -> bool {
        self.kind == Kind::Prose && self.text.trim().is_empty()
    }
    fn is_verse(&self) -> bool {
        has_class(&self.open, "poetry") || has_class(&self.open, "flush")
    }
    // A footnote goes whole, and its words are kept in Darlings. A flag cannot go yet.
    fn may_lose(&self, range: Range<usize>) -> bool {
        let mut start = 0;
        self.kind == Kind::Break
            || matches!(self.kind, Kind::Prose | Kind::Ghost)
                && self.pieces.iter().all(|piece| {
                    let at = start;
                    start += piece.text.len();
                    piece.mark.is_none()
                        || piece.text == DAGGER
                        || start <= range.start
                        || at >= range.end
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
        Self::read(html, false)
    }
    // The same for a page of notes. There NEO can leave words outside any paragraph, and
    // they are the writer's like all others.
    pub fn of_notes(html: &str) -> Option<Self> {
        Self::read(html, true)
    }
    fn read(html: &str, notes: bool) -> Option<Self> {
        let mut paras = Vec::new();
        let (mut before, mut gap) = (String::new(), String::new());
        let mut rest = html;
        loop {
            let (tag, source, after) = token(rest);
            let (close, name) = name(tag.unwrap_or_default());
            let starts = name == "p" && !close;
            if starts || rest.is_empty() {
                // Words between paragraphs are shown, and everything else is only kept.
                let mut gap = std::mem::take(&mut gap);
                let words = neo::plain_text(&gap);
                let inner = gap.trim_matches(|c: char| c.is_ascii_whitespace());
                if let Some(mut loose) = Some(inner)
                    .filter(|inner| notes && !inner.is_empty())
                    .and_then(Para::loose)
                {
                    let start = inner.as_ptr() as usize - gap.as_ptr() as usize;
                    let end = start + inner.len();
                    before += &gap[..start];
                    loose.before = std::mem::take(&mut before);
                    paras.push(Rc::new(loose));
                    before = gap.split_off(end);
                } else if words.chars().any(|c| !c.is_whitespace() && c != '\u{feff}') {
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
                let mut para = Para::read(tag.unwrap_or_default(), whole);
                para.before = std::mem::take(&mut before);
                paras.push(Rc::new(para));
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
        // Writing on a gray line takes its place whole, as in NEO.
        if from.0 == to.0
            && self.paras[from.0].kind == Kind::Ghost
            && !text.trim_matches('\n').is_empty()
        {
            (from.1, to.1) = (0, self.paras[from.0].text.len());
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
        next.settle();
        let loose = |pair: &[Rc<Para>]| pair[0].kind == Kind::Stray && pair[1].kind == Kind::Stray;
        if next.paras.windows(2).any(loose) {
            return Err(Protected);
        }
        let range = (self.whereis(from.0, from.1), self.whereis(to.0, to.1));
        *self = next;
        Ok(range)
    }
    // An empty file has a line but no paragraph, until there is something to write.
    fn settle(&mut self) {
        if self.paras.len() > 1 {
            for para in &mut self.paras {
                if para.source.as_deref() == Some("") {
                    Rc::make_mut(para).source = None;
                }
            }
        }
        // Loose words that now stand beside others would run into them.
        for i in 1..self.paras.len() {
            if self.paras[i - 1].is_bare() && self.paras[i].is_bare() {
                for para in &mut self.paras[i - 1..=i] {
                    if para.kind == Kind::Prose {
                        Rc::make_mut(para).source = None;
                    }
                }
            }
        }
    }
    // Lines that come or go completely leave the line beside them as it is.
    fn whole_lines(&self, from: Place, to: Place, text: &str) -> Option<Result<Self, Protected>> {
        let (gone, below) = self.whole_line_range(from, to, text)?;
        if self.protect_lines(&gone).is_err() {
            return Some(Err(Protected));
        }
        let lines = if below {
            text.strip_prefix('\n')
        } else {
            text.strip_suffix('\n')
        };
        let beside = &self.paras[from.0];
        let tags = match beside.pieces.last() {
            Some(piece) if below => piece.tags.clone(),
            _ => Vec::new(),
        };
        let fresh = lines.into_iter().flat_map(|lines| lines.split('\n'));
        let fresh = fresh.map(|line| Para::new(&beside.next_open(), vec![words(line, &tags)]));
        Some(Ok(self.splice(gone, fresh.collect())))
    }
    fn whole_line_range(
        &self,
        (first, from): (usize, usize),
        (last, to): (usize, usize),
        text: &str,
    ) -> Option<(Range<usize>, bool)> {
        let end = |para: usize| self.paras[para].text.len();
        let below = from == end(first)
            && to == end(last)
            && (text.is_empty() || text.starts_with('\n'))
            && (first < last || !text.is_empty());
        let above = from == 0 && to == 0 && (text.is_empty() || text.ends_with('\n'));
        if below {
            Some((first + 1..last + 1, true))
        } else if above {
            Some((first..last, false))
        } else {
            None
        }
    }
    fn protect_lines(&self, range: &Range<usize>) -> Result<(), Protected> {
        if self.paras[range.clone()]
            .iter()
            .all(|p| p.may_lose(0..p.text.len().max(1)))
        {
            Ok(())
        } else {
            Err(Protected)
        }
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
        let (left, gone) = cut(&self.paras[first].pieces, from);
        // New words look like the first word they replace, or like the word before them.
        let like = if (first, from) == (last, to) {
            left.last().or(gone.first())
        } else {
            gone.first().or(left.last())
        };
        let tags = like.map_or(Vec::new(), |piece| piece.tags.clone());
        let lines = text
            .split('\n')
            .map(|line| vec![words(line, &tags)])
            .collect();
        self.join_lines((first, from), (last, to), lines)
    }
    fn join_lines(
        &self,
        (first, from): (usize, usize),
        (last, to): (usize, usize),
        lines: Vec<Vec<Piece>>,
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
        let (mut left, _) = cut(&upper.pieces, from);
        let (_, right) = cut(&lower.pieces, to);
        let mut fresh = Vec::new();
        let mut lines = lines.into_iter().peekable();
        while let Some(line) = lines.next() {
            left.extend(line);
            if lines.peek().is_none() {
                left.extend_from_slice(&right);
            }
            let open = if fresh.is_empty() {
                written(&lead.open)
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
            let passed = para.kind == Kind::Break || para.kind == Kind::Ghost && first < last;
            if start >= end || passed {
                continue;
            }
            if para.kind != Kind::Prose {
                // A gray line is made bold by writing on it first.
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
// Section breaks, and what one chapter becomes when it is split or joined.
impl Chapter {
    // What Enter does here. The run counts separate presses in a row, and is 0 for a held key.
    pub fn enter(&self, at: Place, run: usize) -> Enter {
        let (i, byte) = self.locate(at);
        let para = &self.paras[i];
        let above = i.checked_sub(1).map(|i| &self.paras[i]);
        let part = match above.map(|p| p.kind) {
            Some(Kind::Break) => Enter::Split,
            Some(_) => Enter::Break,
            None => Enter::Line,
        };
        if para.kind == Kind::Break {
            // Under a last break there would be no line to write in.
            if i + 1 == self.paras.len() && byte == BREAK {
                Enter::Line
            } else {
                Enter::Nothing
            }
        } else if para.is_verse() {
            if para.is_blank() {
                Enter::Plain
            } else {
                Enter::Line
            }
        } else if run == 0 || !para.is_blank() && (byte > 0 || run < 2) {
            Enter::Line
        } else {
            part
        }
    }
    // The caret stays with the words after the break.
    pub fn make_break(&self, at: Place) -> Option<(Self, Place)> {
        let (mut i, _) = self.locate(at);
        let mut next = self.clone();
        let mut pause = Para::read("p class=\"scene-break\"", PAUSE);
        if self.paras[i].is_blank() {
            let line = Para::new(&self.paras[i].next_open(), Vec::new());
            next.paras.insert(i + 1, Rc::new(line));
        } else if i > 0 && self.paras[i - 1].is_blank() {
            i -= 1;
        } else {
            // A new break goes under the notes that are hidden above the words.
            let words = Rc::make_mut(&mut next.paras[i]);
            pause.before = std::mem::take(&mut words.before);
            next.paras.insert(i, Rc::new(pause));
            let line = self.whereis(i, 0).0 + 1;
            return Some((next.checked()?, (line, 0)));
        }
        pause.before.clone_from(&self.paras[i].before);
        next.paras[i] = Rc::new(pause);
        let place = next.whereis(i + 1, 0);
        Some((next.checked()?, place))
    }
    pub fn make_plain(&self, at: Place) -> Option<Self> {
        let (i, _) = self.locate(at);
        let mut next = self.clone();
        let mut line = Para::new("<p>", Vec::new());
        line.before.clone_from(&self.paras[i].before);
        next.paras[i] = Rc::new(line);
        next.checked()
    }
    // Everything from this paragraph on becomes the lower chapter. A break above it goes,
    // and so do empty lines on both sides.
    pub fn split(&self, at: Place) -> Option<(Self, Self)> {
        let (i, _) = self.locate(at);
        let mut upper = Self {
            paras: self.paras[..i].to_vec(),
            tail: String::new(),
        };
        let mut lower = Self {
            paras: self.paras[i..].to_vec(),
            tail: self.tail.clone(),
        };
        if upper.paras.last().is_some_and(|p| p.kind == Kind::Break) {
            upper.drop_last();
        }
        while upper.paras.len() > 1 && upper.paras.last().is_some_and(|p| p.is_blank()) {
            upper.drop_last();
        }
        while lower.paras.len() > 1 && lower.paras[0].is_blank() {
            lower = lower.splice(0..1, Vec::new());
        }
        if upper.paras.is_empty() {
            upper.paras.push(Rc::new(Para::new("<p>", Vec::new())));
        }
        Some((upper.checked()?, lower.checked()?))
    }
    // Takes the last line away. Its hidden notes stay at the end.
    fn drop_last(&mut self) {
        if let Some(line) = self.paras.pop() {
            self.tail.insert_str(0, &line.before);
        }
    }
    // Both texts one after the other, and the line where the lower one starts.
    pub fn joined(&self, below: &Self) -> Option<(Self, usize)> {
        if self.html().is_empty() {
            return Some((below.clone(), 0));
        }
        let mut next = self.clone();
        let line = next.paras.iter().map(|p| p.lines()).sum();
        let mut lower = below.clone();
        let first = Rc::make_mut(&mut lower.paras[0]);
        first.before.insert_str(0, &next.tail);
        next.paras.append(&mut lower.paras);
        next.tail = lower.tail;
        Some((next.checked()?, line))
    }
    // None when the file would be read back as other lines.
    fn checked(mut self) -> Option<Self> {
        self.settle();
        let again = Self::parse(&self.html())?;
        (again.text() == self.text()).then_some(self)
    }
    // The memory this needs beside another version of the same chapter.
    pub fn weight(&self, beside: Option<&Self>) -> usize {
        let beside = beside.map_or(&[][..], |other| &other.paras);
        let shared: std::collections::HashSet<_> = beside.iter().map(Rc::as_ptr).collect();
        let own = self
            .paras
            .iter()
            .filter(|p| !shared.contains(&Rc::as_ptr(p)));
        let size = |p: &Rc<Para>| 2 * p.text.len() + p.source.as_ref().map_or(0, String::len);
        self.paras.len() * size_of::<Rc<Para>>() + own.map(size).sum::<usize>()
    }
    // How most of the prose is set, and None when there is none.
    pub fn alignment(&self) -> Option<&'static str> {
        let mut counts = [("", 0), ("center", 0), ("right", 0), ("justify", 0)];
        let mut best: Option<usize> = None;
        for para in &self.paras {
            let other = para.is_verse() || has_class(&para.open, "litrpg");
            if matches!(para.kind, Kind::Break | Kind::Stray)
                || other
                || para.text.trim().is_empty()
            {
                continue;
            }
            let set = para.open.split_once("text-align:").map_or("", |(_, s)| s);
            let set = set.trim_start();
            let at = (1..4).find(|i| set.starts_with(counts[*i].0)).unwrap_or(0);
            counts[at].1 += 1;
            if best.is_none_or(|best| counts[at].1 >= counts[best].1) {
                best = Some(at);
            }
        }
        best.map(|i| counts[i].0)
    }
    // A new chapter's first line.
    pub fn blank(alignment: &str) -> Self {
        let open = if alignment.is_empty() {
            "<p>".to_owned()
        } else {
            format!("<p style=\"text-align: {alignment};\">")
        };
        Self {
            paras: vec![Rc::new(Para::new(&open, Vec::new()))],
            tail: String::new(),
        }
    }
    // Footnotes and flags count as content. Gray lines do not.
    pub fn is_empty(&self) -> bool {
        let blank = |p: &Rc<Para>| p.kind == Kind::Ghost || p.is_blank();
        self.paras.iter().all(blank)
    }
    pub fn count(&self, unit: Unit) -> usize {
        progress::count(&self.counted(), unit)
    }
}
#[path = "footnote.rs"]
mod footnote;
pub use footnote::{DAGGER, Mark, Numbers, footnotes, raised};
#[path = "ghosts.rs"]
mod ghosts;
#[path = "passage.rs"]
mod passage;
pub use passage::Passage;
#[cfg(test)]
#[path = "markup_tests.rs"]
mod tests;
