// Earlier versions of the book on the page: taking them, and going back to them.
use super::*;
use iced::{clipboard, widget::scrollable::AbsoluteOffset};
use keyboard::{Key, Modifiers, key::Named};
use markup::{Chapter, Shown};
use snapshots::{Kind, Snapshot, Taken, Version};
use std::{collections::HashSet, ops::Range};

#[derive(Clone, Debug)]
pub enum Act {
    Open,
    Close,
    // One of the snapshots, and one of the chapters it holds.
    Show(usize),
    Chapter(usize),
    // To the next group of controls, or the one before.
    Turn(bool),
    // To the next entry of the group, or the one before.
    Step(bool),
    Scroll(bool),
    Take,
    Copy,
    // Asks whether to bring back the whole book, or else the open chapter.
    Restore(bool),
    Sure,
    Press,
}
// Where the keys go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Snapshots,
    Chapters,
    Button(usize),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    Same,
    Differs,
    Left,
}
impl Fate {
    pub fn name(self) -> &'static str {
        match self {
            Self::Same => "Same as now",
            Self::Differs => "Differs from now",
            Self::Left => "No longer in the book",
        }
    }
}
pub struct Old {
    pub id: String,
    pub label: String,
    pub fate: Fate,
    pub contents: bool,
}
// A line of an earlier chapter, and the words in it that are gone.
pub struct Line {
    pub text: String,
    pub styles: Vec<Shown>,
    pub gone: Vec<Range<usize>>,
}
impl Line {
    // Its words for other programs, without numbers and flags.
    fn said(&self) -> String {
        let mut out = self.text.clone();
        for mark in self.styles.iter().rev().filter(|style| style.mark) {
            out.replace_range(mark.range.clone(), "");
        }
        out
    }
}
pub struct Past {
    // Oldest first.
    pub all: Vec<Snapshot>,
    pub at: usize,
    pub zone: Zone,
    // When it was opened, for Today and Yesterday.
    pub since: i64,
    now: Version,
    // Every paragraph of the book now, by its words.
    paragraphs: HashSet<String>,
    then: Option<Version>,
    pub why: Option<String>,
    // Whether anything would change if the whole book went back.
    pub whole: bool,
    pub chapters: Vec<Old>,
    pub open: usize,
    pub lines: Vec<Line>,
}
impl Past {
    pub fn shown(&self) -> Option<&Snapshot> {
        self.all.get(self.at)
    }
    pub fn now(&self) -> &Version {
        &self.now
    }
    pub fn then(&self) -> Option<&Version> {
        self.then.as_ref()
    }
    pub fn plan(&self, chapter: Option<&str>) -> Option<restore::Plan> {
        Some(restore::plan(&self.now, self.then.as_ref()?, chapter))
    }
    // The same chapters stand in another order.
    pub fn moved(&self) -> bool {
        self.whole && self.differing() + self.added() == 0
    }
    pub fn differing(&self) -> usize {
        let differ = self.chapters.iter().filter(|c| c.fate != Fate::Same);
        differ.count()
    }
    // Chapters that came after it.
    pub fn added(&self) -> usize {
        let old = |id: &&String| !self.chapters.iter().any(|c| c.id == **id);
        self.now.order.iter().filter(old).count()
    }
    // What a row of the list says below its time.
    pub fn about(&self, at: usize) -> (&'static str, String) {
        let snapshot = &self.all[at];
        let why = match snapshot.kind {
            Some(Kind::Kept) => "Taken by you",
            Some(Kind::Day) => "Start of the day",
            Some(Kind::Restore) => "Before a restore",
            None => "",
        };
        let what = if at == 0 {
            "The whole book".into()
        } else {
            let mut what = changes(snapshot.changed);
            if snapshot.changed == 0 {
                what.replace_range(..1, "N");
            }
            what
        };
        (why, what)
    }
    fn read(&mut self, book: &chapters::Book) {
        (self.then, self.why, self.whole) = (None, None, false);
        (self.open, self.chapters, self.lines) = (0, Vec::new(), Vec::new());
        if self.all.is_empty() {
            return;
        }
        let then = match book.earlier(&self.all, self.at) {
            Ok(then) => then,
            Err(error) => {
                self.why = Some(format!("This version cannot be read. {error}"));
                return;
            }
        };
        self.whole = !restore::plan(&self.now, &then, None).is_empty();
        let olds = book.headings(&then).into_iter().map(|h| {
            let same = |a: &Version, b: &Version| {
                (h.kind == "Contents" || a.texts.get(&h.id) == b.texts.get(&h.id))
                    && a.titles.get(&h.id) == b.titles.get(&h.id)
                    && a.kinds.get(&h.id) == b.kinds.get(&h.id)
            };
            Old {
                fate: if !self.now.order.contains(&h.id) {
                    Fate::Left
                } else if same(&then, &self.now) {
                    Fate::Same
                } else {
                    Fate::Differs
                },
                label: studio::label(&h.name, &h.title),
                contents: h.kind == "Contents",
                id: h.id,
            }
        });
        self.chapters = olds.collect();
        let differs = self.chapters.iter().position(|c| c.fate != Fate::Same);
        self.then = Some(then);
        self.turn(differs.unwrap_or(0));
    }
    fn turn(&mut self, at: usize) {
        self.lines = Vec::new();
        let (Some(old), Some(then)) = (self.chapters.get(at), &self.then) else {
            return;
        };
        self.open = at;
        if old.contents {
            return;
        }
        let html = |version: &Version| version.texts.get(&old.id).cloned().unwrap_or_default();
        let (was, now) = (html(then), html(&self.now));
        // It is compared without numbers, which another footnote above it can change.
        let page = Chapter::parse(&was).map(|chapter| chapter.numbered(1));
        let (page, numbers) = page.unzip();
        let numbers = numbers.unwrap_or_default();
        let styles = page.as_ref().map(|page| page.all_styles());
        let mut styles = styles.unwrap_or_default().into_iter();
        let (was, now) = (chapters::shown(&was), chapters::shown(&now));
        let was: Vec<_> = was.split('\n').collect();
        let now: Vec<_> = now.split('\n').collect();
        let marks = gone(&was, &now).into_iter().zip(&was);
        let marks = marks.map(|(gone, line)| {
            // It may stand in another chapter now.
            if self.paragraphs.contains(&bare(line)) {
                Vec::new()
            } else {
                places(line, &gone)
            }
        });
        let shown = page.map_or_else(|| was.join("\n"), |page| page.text());
        let lines = marks.zip(shown.split('\n')).enumerate();
        let lines = lines.map(|(i, (gone, line))| {
            let gone = gone.into_iter().map(|range| numbers.stretch(i, range));
            Line {
                text: line.to_owned(),
                styles: styles.next().unwrap_or_default(),
                gone: gone.collect(),
            }
        });
        self.lines = lines.collect();
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gone {
    Nothing,
    All,
    // Counted from the first word of the paragraph.
    Words(Vec<usize>),
}
fn bare(line: &str) -> String {
    line.split_whitespace().collect::<Vec<_>>().join(" ")
}
// Which words of an older text the chapter no longer has, by NEO's rule. A
// paragraph that is still there is left alone. One without a near twin is gone
// whole. Any other is compared with the paragraph that shares most words with it.
pub fn gone(old: &[&str], now: &[&str]) -> Vec<Gone> {
    let now: Vec<Vec<&str>> = now.iter().map(|p| p.split_whitespace().collect()).collect();
    let sets: Vec<HashSet<&str>> = now.iter().map(|p| p.iter().copied().collect()).collect();
    let here: HashSet<&[&str]> = now.iter().map(|p| &p[..]).collect();
    let judge = |text: &&str| {
        let words: Vec<&str> = text.split_whitespace().collect();
        if words.is_empty() || here.contains(&words[..]) {
            return Gone::Nothing;
        }
        let mine: HashSet<&str> = words.iter().copied().collect();
        let mut best = None;
        let mut most = 0.;
        for (at, set) in sets.iter().enumerate() {
            let shared = mine.intersection(set).count();
            let share = shared as f64 / mine.len().max(set.len()) as f64;
            if share > most {
                (best, most) = (Some(at), share);
            }
        }
        let Some(twin) = best.filter(|_| most >= 0.4).map(|at| &now[at]) else {
            return Gone::All;
        };
        let (n, m) = (words.len(), twin.len());
        if n * m > 4_000_000 {
            return Gone::All;
        }
        // The longest run of words that both have, in order. The rest is gone.
        let mut run = vec![0_u16; (n + 1) * (m + 1)];
        let at = |i: usize, j: usize| i * (m + 1) + j;
        for i in (0..n).rev() {
            for j in (0..m).rev() {
                run[at(i, j)] = if words[i] == twin[j] {
                    run[at(i + 1, j + 1)] + 1
                } else {
                    run[at(i + 1, j)].max(run[at(i, j + 1)])
                };
            }
        }
        let (mut gone, mut i, mut j) = (Vec::new(), 0, 0);
        while i < n {
            if j < m && words[i] == twin[j] {
                (i, j) = (i + 1, j + 1);
            } else if j < m && run[at(i, j + 1)] >= run[at(i + 1, j)] {
                j += 1;
            } else {
                gone.push(i);
                i += 1;
            }
        }
        if gone.is_empty() {
            Gone::Nothing
        } else {
            Gone::Words(gone)
        }
    };
    old.iter().map(judge).collect()
}
// Where those words are in the line. Words side by side are one place.
fn places(line: &str, gone: &Gone) -> Vec<Range<usize>> {
    let mut all: Vec<Range<usize>> = Vec::new();
    let mut last = None;
    for (at, word) in line.split_whitespace().enumerate() {
        let is_gone = match gone {
            Gone::Nothing => return Vec::new(),
            Gone::All => true,
            Gone::Words(places) => places.binary_search(&at).is_ok(),
        };
        if !is_gone {
            continue;
        }
        let start = word.as_ptr() as usize - line.as_ptr() as usize;
        let end = start + word.len();
        match all
            .last_mut()
            .filter(|_| last.is_some_and(|last| last + 1 == at))
        {
            Some(place) => place.end = end,
            None => all.push(start..end),
        }
        last = Some(at);
    }
    all
}
// today at 10:14 PM, yesterday at 9:40 PM, or Dec 18 at 8:12 AM
pub fn when(at: i64, now: i64) -> String {
    let (at, today) = (clock::local(at), clock::local(now).0);
    let day = match today - at.0 {
        0 => "today".into(),
        1 => "yesterday".into(),
        _ => clock::short(at.0, today),
    };
    format!("{day} at {}", clock::time(at))
}
// The group of a row, and its time.
pub fn row_time(at: i64, now: i64) -> (&'static str, String) {
    let (at, today) = (clock::local(at), clock::local(now).0);
    match today - at.0 {
        0 => ("Today", clock::time(at)),
        1 => ("Yesterday", clock::time(at)),
        _ => (
            "Earlier",
            format!("{}, {}", clock::short(at.0, today), clock::time(at)),
        ),
    }
}

impl App {
    // Before the first change of a day, the book is kept as the day found it. This
    // never stops the change. What could not be kept is tried at the next one.
    pub fn keep_morning(&mut self) {
        let now = (self.moment)();
        let day = clock::local(now).0;
        let Some(open) = self.book.as_mut().filter(|o| o.morning != Some(day)) else {
            return;
        };
        if open.book.snapshot_on(day).is_ok_and(|taken| taken)
            || open.book.snapshot(Kind::Day, now).is_ok()
        {
            open.morning = Some(day);
        }
    }
    // Ctrl+S, once everything is saved.
    pub fn keep_snapshot(&mut self) {
        let Some(open) = self.book.as_ref() else {
            return;
        };
        if self.title_changed() || self.front_changed() {
            return;
        }
        let taken = |new: &Snapshot, what: String| {
            let time = clock::time(clock::local(new.at));
            format!("Snapshot taken, {time}: {what}.")
        };
        let said = match open.book.snapshot(Kind::Kept, (self.moment)()) {
            Ok(Taken::First(new)) => taken(&new, "the whole book".into()),
            Ok(Taken::New(new)) => taken(&new, changes(new.changed)),
            Ok(_) => "Saved. Nothing has changed since your last snapshot.".into(),
            Err(_) => "Saved. The snapshot could not be taken.".into(),
        };
        self.say(said);
    }
}
impl App {
    pub fn versions(&mut self, act: Act) -> Task<Msg> {
        match act {
            Act::Open => self.open_versions(),
            Act::Close => {
                self.past = None;
                self.enter_page();
                // The page is drawn anew, and goes back to its caret.
                self.reveal = 2;
            }
            Act::Take => {
                if self.book.as_ref().is_some_and(|o| o.book.may_change()) {
                    self.keep_snapshot();
                    self.open_versions();
                }
            }
            Act::Restore(whole) => {
                self.ask_restore(whole);
                return self.settle();
            }
            Act::Sure => self.restore(),
            Act::Copy => {
                let past = self.past.as_ref().filter(|_| self.may_copy_version());
                let lines = past.iter().flat_map(|past| &past.lines);
                let words: Vec<_> = lines.map(|line| line.said()).collect();
                if !words.is_empty() {
                    return Task::batch([clipboard::write(words.join("\n")), self.settle()]);
                }
            }
            Act::Scroll(down) => {
                let y = if down { 360. } else { -360. };
                return operation::scroll_by("old", AbsoluteOffset { x: 0., y });
            }
            Act::Press => {
                let at = match self.past.as_ref().map(|past| past.zone) {
                    Some(Zone::Button(at)) => at,
                    _ => return self.versions(Act::Turn(true)),
                };
                let msg = self.version_choices().into_iter().nth(at);
                if let Some((_, msg)) = msg {
                    self.held = true;
                    return self.update(msg);
                }
            }
            Act::Turn(on) => {
                let buttons = (0..self.version_choices().len()).map(Zone::Button);
                if let Some(past) = &mut self.past {
                    let lists = [Zone::Snapshots, Zone::Chapters];
                    let full = [!past.all.is_empty(), !past.chapters.is_empty()];
                    let lists = lists.into_iter().zip(full).filter(|(_, full)| *full);
                    let all: Vec<_> = lists.map(|(zone, _)| zone).chain(buttons).collect();
                    let at = all.iter().position(|zone| *zone == past.zone).unwrap_or(0);
                    let step = if on { 1 } else { all.len() - 1 };
                    past.zone = all[(at + step) % all.len()];
                }
            }
            Act::Step(on) => {
                let Some(past) = &self.past else {
                    return Task::none();
                };
                let next = |at: usize, count: usize| {
                    let next = if on { at + 1 } else { at.wrapping_sub(1) };
                    (next < count).then_some(next)
                };
                match past.zone {
                    // The newest is at the top.
                    Zone::Snapshots => {
                        let older = if on {
                            past.at.checked_sub(1)
                        } else {
                            Some(past.at + 1).filter(|at| *at < past.all.len())
                        };
                        if let Some(at) = older {
                            return self.versions(Act::Show(at));
                        }
                    }
                    Zone::Chapters => {
                        if let Some(at) = next(past.open, past.chapters.len()) {
                            return self.versions(Act::Chapter(at));
                        }
                    }
                    Zone::Button(at) => {
                        let next = next(at, self.version_choices().len());
                        if let (Some(past), Some(at)) = (&mut self.past, next) {
                            past.zone = Zone::Button(at);
                        }
                    }
                }
            }
            Act::Show(at) => {
                if let (Some(past), Some(open)) = (&mut self.past, &self.book)
                    && at < past.all.len()
                {
                    past.zone = Zone::Snapshots;
                    past.at = at;
                    past.read(&open.book);
                }
                return self.show_version();
            }
            Act::Chapter(at) => {
                if let Some(past) = &mut self.past {
                    past.zone = Zone::Chapters;
                    past.turn(at);
                }
                return self.show_version();
            }
        }
        if self.past.is_some() {
            return self.show_version();
        }
        self.settle()
    }
    // The page is saved first, so that it is compared as it is now.
    fn open_versions(&mut self) {
        if self.dirty && !self.save_book() {
            return;
        }
        let Some(open) = &self.book else {
            return;
        };
        let now = open.book.version().unwrap_or_else(|_| open.book.known());
        let (all, why) = match open.book.snapshots() {
            Ok(all) => (all, None),
            Err(error) => {
                let why = format!("The snapshots cannot be read. {error}");
                (Vec::new(), Some(why))
            }
        };
        let paragraphs = now.texts.values().map(|html| chapters::shown(html));
        let paragraphs = paragraphs.flat_map(|text| text.split('\n').map(bare).collect::<Vec<_>>());
        let mut past = Past {
            at: all.len().saturating_sub(1),
            zone: if all.is_empty() {
                Zone::Button(0)
            } else {
                Zone::Snapshots
            },
            all,
            since: (self.moment)(),
            paragraphs: paragraphs.collect(),
            now,
            then: None,
            why: None,
            whole: false,
            chapters: Vec::new(),
            open: 0,
            lines: Vec::new(),
        };
        past.read(&open.book);
        past.why = past.why.or(why);
        self.past = Some(past);
        self.close_peek();
        self.adding = None;
        self.ask = None;
        self.focus = None;
        self.screen = Screen::Versions;
    }
    // The chosen rows come into view, and a chapter begins at its top.
    fn show_version(&self) -> Task<Msg> {
        let Some(past) = &self.past else {
            return self.settle();
        };
        let to = |id: &'static str, y: f32| {
            operation::scroll_to(
                id,
                AbsoluteOffset {
                    x: 0.,
                    y: (y - 90.).max(0.),
                },
            )
        };
        Task::batch([
            self.settle(),
            to("old-snapshots", versions_view::row_top(past)),
            to("old-chapters", past.open as f32 * versions_view::CHAPTER),
            to("old", 0.),
        ])
    }
    pub fn may_copy_version(&self) -> bool {
        let past = self.past.as_ref();
        past.is_some_and(|past| past.lines.iter().any(|line| !line.text.is_empty()))
    }
    pub fn version_choices(&self) -> Vec<(String, Msg)> {
        let own = |label: &str, act| (label.to_owned(), Msg::Versions(act));
        let may = self.book.as_ref().is_some_and(|o| o.book.may_change());
        let past = self.past.as_ref().filter(|_| may);
        let open = past.and_then(|past| past.chapters.get(past.open));
        let mut all = Vec::new();
        if open.is_some_and(|old| old.fate != Fate::Same) {
            all.push(own("Restore This Chapter", Act::Restore(false)));
        }
        if past.is_some_and(|past| past.whole) {
            all.push(own("Restore Whole Book", Act::Restore(true)));
        }
        all.push(own("Close", Act::Close));
        all
    }
    // Every key while the versions are shown. None of them reaches the page.
    pub fn versions_key(
        &mut self,
        key: &Key,
        modifiers: Modifiers,
        repeat: bool,
    ) -> Option<Task<Msg>> {
        if self.screen != Screen::Versions || self.ask.is_some() {
            return None;
        }
        let act = match key {
            Key::Character(c) if modifiers == Modifiers::COMMAND => match &c[..] {
                "s" if !repeat => Act::Take,
                "c" if !repeat => Act::Copy,
                _ => return Some(Task::none()),
            },
            Key::Named(named) => match named {
                Named::Escape if !repeat => Act::Close,
                Named::Tab | Named::F6 => Act::Turn(!modifiers.shift()),
                Named::ArrowUp | Named::ArrowLeft => Act::Step(false),
                Named::ArrowDown | Named::ArrowRight => Act::Step(true),
                Named::PageUp => Act::Scroll(false),
                Named::PageDown | Named::Space => Act::Scroll(true),
                Named::Enter if !repeat => Act::Press,
                _ => return Some(Task::none()),
            },
            _ => return Some(Task::none()),
        };
        Some(self.update(Msg::Versions(act)))
    }
}
fn changes(chapters: usize) -> String {
    match chapters {
        0 => "no chapters changed".into(),
        1 => "1 chapter changed".into(),
        many => format!("{many} chapters changed"),
    }
}
#[cfg(test)]
#[path = "versions_tests.rs"]
pub mod tests;
