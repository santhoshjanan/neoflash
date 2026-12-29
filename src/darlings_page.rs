// What was set aside in Darlings: looking at it, putting it back, and deleting it.
use super::*;
use darlings::{Act, Darling, Edit, Home, home};
use history::{Caret, Step};
use iced::widget::{
    scrollable::AbsoluteOffset,
    text_editor::{Cursor, Position},
};
use keyboard::{Key, Modifiers, key::Named};
use markup::{Chapter, Numbers, Passage, Place};
use progress::count;
use versions::Line;

const ODD: &str = "This Darling holds something that NeoFlash cannot write without losing it.";
const UNSAVED: &str = "Darlings could not be saved. Nothing was changed.";
const DELETED: &str = "Deleted. Ctrl+Z brings it back.";

// Where the keys go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    // The Darlings, or the chapters one of them can go to.
    List,
    // The passage in its new place.
    Page,
    Button(usize),
}
pub struct Page {
    // Newest first.
    pub all: Vec<Darling>,
    // How long each of them is.
    pub sizes: Vec<usize>,
    pub at: usize,
    pub zone: Zone,
    // When it was opened, for the dates.
    pub since: i64,
    // Why the list cannot be read.
    pub why: Option<String>,
    pub lines: Vec<Line>,
    pub placing: Option<Placing>,
}
// A place in a chapter, and whether the passage is a paragraph of its own there.
type Spot = (Place, bool);
// The question where a passage should go.
pub struct Placing {
    pub why: &'static str,
    // The ID and the name of each chapter that can take it.
    pub chapters: Vec<(String, String)>,
    pub open: usize,
    chapter: Option<Chapter>,
    // The footnotes of the book before it.
    before: usize,
    spots: Vec<Spot>,
    at: usize,
    // The chapter with the passage in it.
    pub lines: Vec<Line>,
    // The line where the passage begins.
    pub first: usize,
}
fn lines_of(chapter: &Chapter, before: usize) -> (Vec<Line>, Numbers) {
    let (page, numbers) = chapter.numbered(before + 1);
    let (text, styles) = (page.text(), page.all_styles());
    let lines = text.split('\n').zip(styles).map(|(text, styles)| Line {
        text: text.to_owned(),
        styles,
        gone: Vec::new(),
    });
    (lines.collect(), numbers)
}
impl Page {
    pub fn chosen(&self) -> Option<&Darling> {
        self.all.get(self.at)
    }
    fn show(&mut self, at: usize) {
        self.at = at.min(self.all.len().saturating_sub(1));
        self.placing = None;
        let Some(darling) = self.chosen() else {
            self.lines = Vec::new();
            return;
        };
        self.lines = match darling.passage().paper() {
            Some(chapter) => lines_of(&chapter, 0).0,
            None => {
                let lines = darling.text().split('\n').map(|text| Line {
                    text: text.to_owned(),
                    styles: Vec::new(),
                    gone: Vec::new(),
                });
                lines.collect()
            }
        };
    }
}
impl Placing {
    // Shows the passage at this place, or at the next one that can take it.
    fn move_to(&mut self, passage: &Passage, at: usize, on: bool) -> bool {
        let mut next = Some(at);
        while let Some(at) = next.filter(|at| *at < self.spots.len()) {
            let made = self
                .chapter
                .as_ref()
                .and_then(|c| put(c, passage, self.spots[at]));
            if let Some((chapter, from, to)) = made {
                self.at = at;
                self.first = from.0;
                let numbers;
                (self.lines, numbers) = lines_of(&chapter, self.before);
                let (from, to) = (numbers.shown(from), numbers.shown(to));
                for (i, line) in self.lines.iter_mut().enumerate() {
                    if (from.0..=to.0).contains(&i) {
                        let start = if i == from.0 { from.1 } else { 0 };
                        let end = if i == to.0 { to.1 } else { line.text.len() };
                        line.gone.push(start..end);
                    }
                }
                return true;
            }
            next = if on { Some(at + 1) } else { at.checked_sub(1) };
        }
        false
    }
}
fn put(chapter: &Chapter, passage: &Passage, spot: Spot) -> Option<(Chapter, Place, Place)> {
    let (at, own) = spot;
    if !own {
        return chapter.put(at, passage).ok();
    }
    let mut own = passage.own();
    // The empty line of a chapter without words is used up.
    own.line = chapter.is_blank();
    chapter.put(at, &own).ok()
}
// Every place for a passage in a chapter, and the one to begin with: the first wording
// that matches, or else the end.
fn spots(chapter: &Chapter, darling: &Darling, passage: &Passage) -> (Vec<Spot>, usize) {
    let mut all: Vec<Spot> = chapter.gaps().into_iter().map(|at| (at, true)).collect();
    let likely = match home(Some(chapter), darling) {
        Home::Sure(at) => vec![at],
        Home::Unsure { at, .. } => at,
    };
    let whole = passage.joins == [false; 2];
    let likely = likely.into_iter().map(|at| {
        if whole {
            (chapter.gap_after(at), true)
        } else {
            (at, false)
        }
    });
    let likely: Vec<Spot> = likely.collect();
    all.extend(&likely);
    // At the start of a line it is above the line first, and at the end below it last.
    all.sort_by_key(|(at, own)| (*at, *own == (at.1 > 0)));
    all.dedup();
    let first = likely.first();
    let first = first.and_then(|spot| all.iter().position(|known| known == spot));
    let first = first.unwrap_or(all.len() - 1);
    (all, first)
}

impl App {
    fn darlings_dir(&self) -> Option<PathBuf> {
        let open = self.book.as_ref()?;
        Some(open.dir.join(&open.folder))
    }
    pub fn darlings_act(&mut self, act: Act) -> Task<Msg> {
        self.refused = None;
        match act {
            Act::Open => self.open_darlings(),
            Act::Move => {}
            Act::Close => {
                if self.aside.take().is_some() {
                    self.enter_page();
                    self.reveal = 2;
                }
            }
            Act::Show(at) => {
                if let Some(page) = &mut self.aside {
                    page.zone = Zone::List;
                    page.show(at);
                }
            }
            Act::Chapter(at) => {
                if let Some(page) = &mut self.aside {
                    page.zone = Zone::List;
                }
                self.place_in(at);
            }
            Act::Turn(on) => self.turn_darlings(on),
            Act::Step(on) => self.step_darlings(on),
            Act::Scroll(down) => {
                let y = if down { 360. } else { -360. };
                return operation::scroll_by("old", AbsoluteOffset { x: 0., y });
            }
            Act::Copy => {
                let chosen = self.aside.as_ref().and_then(Page::chosen);
                if let Some(darling) = chosen {
                    let words = darling.whole();
                    return Task::batch([self.copy_plain(words), self.settle()]);
                }
            }
            Act::Press => {
                let Some(page) = &self.aside else {
                    return self.settle();
                };
                let at = match page.zone {
                    Zone::Button(at) => at,
                    // Enter is Place here, wherever the keys go.
                    _ if page.placing.is_some() => 0,
                    _ => return self.darlings_act(Act::Turn(true)),
                };
                let msg = self.darling_choices().into_iter().nth(at);
                if let Some((_, msg)) = msg {
                    self.held = true;
                    return self.update(msg);
                }
            }
            Act::Restore => self.restore_darling(),
            Act::Place => self.place_darling(),
            Act::Cancel => {
                if let Some(page) = &mut self.aside {
                    (page.placing, page.zone) = (None, Zone::List);
                }
            }
            Act::Forever => {
                let may = self.may_change_darlings();
                let chosen = self.aside.as_ref().filter(|page| page.placing.is_none());
                let chosen = chosen.and_then(Page::chosen).filter(|_| may);
                if let Some(darling) = chosen {
                    self.ask = Some(Ask::Forever {
                        id: darling.id().into(),
                    });
                    self.focus = Some(0);
                }
            }
            Act::Sure => self.delete_darling(),
            Act::Travel(back) => {
                if self.may_travel_darlings(back) {
                    self.travel_darlings(back);
                }
            }
        }
        self.show_darlings()
    }
    // The page is saved first, so that a place is looked for in it as it is now.
    fn open_darlings(&mut self) {
        if self.dirty && !self.save_book() {
            return;
        }
        if self.book.is_none() {
            return;
        }
        self.aside = Some(Page {
            all: Vec::new(),
            sizes: Vec::new(),
            at: 0,
            zone: Zone::List,
            since: (self.moment)(),
            why: None,
            lines: Vec::new(),
            placing: None,
        });
        self.read_darlings(0);
        // What Ctrl+Z would do on the page is not so here.
        (self.said, self.said_until) = (None, None);
        self.close_peek();
        self.adding = None;
        self.ask = None;
        self.focus = None;
        self.screen = Screen::Darlings;
    }
    // Reads the list as it is now, and chooses this row.
    fn read_darlings(&mut self, at: usize) {
        let unit = self.unit;
        let Some((dir, page)) = self.darlings_dir().zip(self.aside.as_mut()) else {
            return;
        };
        (page.all, page.why) = match darlings::list(&dir) {
            Ok(all) => (all, None),
            Err(error) => {
                let (says, error) = ("Darlings cannot be read.", error.to_string());
                let more = if error == says { "" } else { &error };
                (Vec::new(), Some(format!("{says} {more}").trim().into()))
            }
        };
        page.sizes = page.all.iter().map(|d| count(&d.whole(), unit)).collect();
        page.show(at);
        if page.all.is_empty() {
            page.zone = Zone::Button(0);
        }
    }
    // What is chosen comes into view.
    fn show_darlings(&self) -> Task<Msg> {
        let Some(page) = &self.aside else {
            return self.settle();
        };
        let to = |id: &'static str, y: f32| operation::scroll_to(id, AbsoluteOffset { x: 0., y });
        let above = |y: f32| (y - 90.).max(0.);
        match &page.placing {
            Some(placing) => {
                let row = placing.open as f32 * darlings_view::CHAPTER;
                Task::batch([
                    self.settle(),
                    to("old-chapters", above(row)),
                    iced::advanced::widget::operate(darlings_view::Placed::default()),
                ])
            }
            None => {
                let row = page.at as f32 * darlings_view::DARLING;
                Task::batch([self.settle(), to("old-darlings", above(row)), to("old", 0.)])
            }
        }
    }
    fn turn_darlings(&mut self, on: bool) {
        let buttons = (0..self.darling_choices().len()).map(Zone::Button);
        let Some(page) = &mut self.aside else {
            return;
        };
        let mut all = Vec::new();
        // The question begins on the page, and then come the chapters.
        if page.placing.is_some() {
            all.push(Zone::Page);
        }
        if !page.all.is_empty() {
            all.push(Zone::List);
        }
        all.extend(buttons);
        let at = all.iter().position(|zone| *zone == page.zone).unwrap_or(0);
        let step = if on { 1 } else { all.len() - 1 };
        page.zone = all[(at + step) % all.len()];
    }
    fn step_darlings(&mut self, on: bool) {
        let buttons = self.darling_choices().len();
        let Some(page) = &mut self.aside else {
            return;
        };
        let next = |at: usize, count: usize| {
            let next = if on { at + 1 } else { at.wrapping_sub(1) };
            (next < count).then_some(next)
        };
        match (page.zone, &mut page.placing) {
            (Zone::Button(at), _) => {
                page.zone = Zone::Button(next(at, buttons).unwrap_or(at));
            }
            (Zone::Page, Some(placing)) => {
                let passage = page.all.get(page.at).map(Darling::passage);
                let at = next(placing.at, placing.spots.len());
                if let Some((passage, at)) = passage.zip(at) {
                    placing.move_to(&passage, at, on);
                }
            }
            (_, Some(placing)) => {
                if let Some(at) = next(placing.open, placing.chapters.len()) {
                    self.place_in(at);
                }
            }
            (_, None) => {
                if let Some(at) = next(page.at, page.all.len()) {
                    page.show(at);
                }
            }
        }
    }
    fn may_change_darlings(&self) -> bool {
        self.book.as_ref().is_some_and(|o| o.book.may_change())
    }
    pub fn darling_choices(&self) -> Vec<(String, Msg)> {
        let own = |label: &str, act| (label.to_owned(), Msg::Darling(act));
        let page = self.aside.as_ref();
        if page.is_some_and(|page| page.placing.is_some()) {
            return vec![own("Place here", Act::Place), own("Cancel", Act::Cancel)];
        }
        let mut all = Vec::new();
        if self.may_change_darlings() && page.is_some_and(|page| page.chosen().is_some()) {
            all.push(own("Restore", Act::Restore));
            all.push(own("Delete forever", Act::Forever));
        }
        all.push(own("Close", Act::Close));
        all
    }
    // From 2 · The Storm · Dec 24 · 14 words
    pub fn about_darling(&self, page: &Page, at: usize) -> (String, String) {
        let darling = &page.all[at];
        let from = match (darling.label(), darling.chapter()) {
            ("", _) => String::new(),
            // What is left of a removed chapter: "Outline for Chapter 2".
            (label, None) => {
                let mut rest = label.chars();
                let first = rest.next().map(char::to_uppercase);
                first.into_iter().flatten().chain(rest).collect()
            }
            (label, _) => format!("From {label}"),
        };
        let date = darling.date().map(|date| {
            let day = |at| clock::local(at).0;
            clock::short(day(date), day(page.since))
        });
        let size = page.sizes[at] as u64;
        let size = format!("{} {}", goals::figure(size), self.unit.name(size));
        let size = date.map_or(size.clone(), |date| format!("{date} · {size}"));
        (from, size)
    }

    pub fn may_copy_darling(&self) -> bool {
        self.aside
            .as_ref()
            .is_some_and(|page| page.chosen().is_some())
    }
    // The chapter as it is now, if it can be written.
    fn chapter_now(&mut self, id: &str) -> Option<Chapter> {
        let open = self.book.as_ref()?;
        if open.current == id {
            // NEO's own changes to it are seen when it is saved, and then both are kept.
            return self
                .editor
                .chapter()
                .filter(|_| open.why.is_none())
                .cloned();
        }
        self.fetch(id).ok()
    }
    fn restore_darling(&mut self) {
        let may = self.may_change_darlings();
        let page = self.aside.as_ref().filter(|p| may && p.placing.is_none());
        let Some(darling) = page.and_then(Page::chosen).cloned() else {
            return;
        };
        if !self.ready_to_arrange() {
            let why = "The book changed in another program, or it cannot be saved.";
            self.refused = Some(why.into());
            return;
        }
        let passage = darling.passage();
        if passage.paper().is_none() {
            self.refused = Some(ODD.into());
            return;
        }
        let lists = |id: &&str| self.book.as_ref().is_some_and(|o| o.book.lists(id));
        let id = darling.chapter().filter(lists);
        let chapter = id.and_then(|id| self.chapter_now(id));
        let why = match (id, chapter, &darling) {
            (Some(_), None, _) => "Its chapter can only be read here.",
            (Some(id), Some(chapter), _) => match home(Some(&chapter), &darling) {
                Home::Sure(at) => match chapter.put(at, &passage).ok() {
                    Some(made) => return self.put_back(&darling, id, chapter, at, made),
                    None => "Its place is in a part that cannot be changed yet.",
                },
                Home::Unsure { why, .. } => why,
            },
            (None, ..) => match home(None, &darling) {
                Home::Unsure { why, .. } => why,
                Home::Sure(_) => return,
            },
        };
        self.ask_place(&darling, why);
    }
    // Where should this go?
    fn ask_place(&mut self, darling: &Darling, why: &'static str) {
        let Some((open, page)) = self.book.as_ref().zip(self.aside.as_mut()) else {
            return;
        };
        let entries = open.book.entries.iter();
        let entries: Vec<_> = entries.filter(|e| open.book.may_write(&e.id)).collect();
        let known = |id| entries.iter().position(|e| e.id == id);
        let at = darling.chapter().and_then(known);
        let at = at.or_else(|| entries.iter().rposition(|e| e.story));
        let at = at.unwrap_or(entries.len().saturating_sub(1));
        page.placing = Some(Placing {
            why,
            chapters: entries
                .iter()
                .map(|e| (e.id.clone(), open.label(e)))
                .collect(),
            open: at,
            chapter: None,
            before: 0,
            spots: Vec::new(),
            at: 0,
            lines: Vec::new(),
            first: 0,
        });
        page.zone = Zone::Page;
        (self.said, self.said_until) = (None, None);
        if !self.place_in(at) {
            self.refused = Some("No chapter can take this passage.".into());
            if let Some(page) = &mut self.aside {
                (page.placing, page.zone) = (None, Zone::List);
            }
        }
    }
    // Shows the passage in this chapter. False when it cannot be there.
    fn place_in(&mut self, at: usize) -> bool {
        let page = self.aside.as_ref();
        let placing = page.and_then(|page| page.placing.as_ref());
        let Some(id) = placing
            .and_then(|p| p.chapters.get(at))
            .map(|c| c.0.clone())
        else {
            return false;
        };
        let chapter = self.chapter_now(&id);
        let open = self.book.as_ref();
        let before = open.map_or(0, |open| open.book.footnotes_before(&id));
        let Some(page) = &mut self.aside else {
            return false;
        };
        let Some((placing, darling)) = page.placing.as_mut().zip(page.all.get(page.at)) else {
            return false;
        };
        let passage = darling.passage();
        let found = chapter.as_ref().map(|c| spots(c, darling, &passage));
        let (all, first) = found.unwrap_or_default();
        (placing.open, placing.chapter, placing.spots) = (at, chapter, all);
        (placing.before, placing.lines) = (before, Vec::new());
        placing.move_to(&passage, first, true) || placing.move_to(&passage, first, false)
    }
    fn place_darling(&mut self) {
        let Some(page) = &self.aside else {
            return;
        };
        let Some((placing, darling)) = page.placing.as_ref().zip(page.chosen().cloned()) else {
            return;
        };
        let (open, id) = (placing.open, placing.chapters[placing.open].0.clone());
        let seen = placing.chapter.clone();
        let spot = placing.spots.get(placing.at).copied();
        let Some((seen, spot)) = seen.zip(spot).filter(|_| !placing.lines.is_empty()) else {
            return;
        };
        let ready = self.ready_to_arrange();
        let now = self.chapter_now(&id).map(|chapter| chapter.html());
        if !ready || now != Some(seen.html()) {
            // The place that was seen is not there any more.
            if let Some(placing) = self.aside.as_mut().and_then(|page| page.placing.as_mut()) {
                placing.why = "Its chapter has new writing.";
            }
            self.place_in(open);
            return;
        }
        if let Some(made) = put(&seen, &darling.passage(), spot) {
            self.put_back(&darling, &id, seen, spot.0, made);
        }
    }
    // The chapter is saved with the passage in it, and then Darlings lets it go. When that
    // fails, the writer stays here, and the page is the one that was left.
    fn put_back(
        &mut self,
        darling: &Darling,
        id: &str,
        before: Chapter,
        at: Place,
        (after, start, end): (Chapter, Place, Place),
    ) {
        let Some(dir) = self.darlings_dir() else {
            return;
        };
        let drop = vec![Edit::Drop {
            id: darling.id().into(),
        }];
        let back = match darlings::undo(&dir, &drop) {
            Ok(back) if back.is_empty() => {
                // Another program has put it back or deleted it.
                self.read_darlings(0);
                self.refused = Some("This Darling is no longer there.".into());
                return;
            }
            Ok(back) => back,
            Err(_) => return self.read_darlings(0),
        };
        let place = |(line, column)| Position { line, column };
        let caret = |position, selection| Caret {
            id: id.into(),
            cursor: Some(Cursor {
                position,
                selection,
            }),
        };
        let (credit, unit) = darling.taken();
        let mut step = Step {
            notes: Vec::new(),
            chapters: vec![(id.into(), Some(before), Some(after))],
            edits: Vec::new(),
            back: Vec::new(),
            darlings: drop,
            darlings_back: back,
            stickies: Vec::new(),
            stickies_back: Vec::new(),
            from: caret(place(at), None),
            to: caret(place(end), Some(place(start))),
            credit,
            sprint: self.history.sprint_of(darling.id()),
            unit,
        };
        let (left, front) = (self.here().id, self.front.take());
        self.open_chapter(id);
        let opened = self.book.as_ref();
        let opened = opened.is_some_and(|o| o.current == id && o.why.is_none());
        if opened && self.move_passage(&mut step, false) {
            self.history.add(step);
            self.aside = None;
            self.enter_page();
            self.reveal = 2;
            if self.refused.is_none() {
                let entries = self.book.iter().flat_map(|open| &open.book.entries);
                let name = entries.into_iter().find(|entry| entry.id == id);
                let name = name.map(chapters::Entry::label).unwrap_or_default();
                self.say(format!("Restored to {name}. Ctrl+Z undoes it."));
            }
            return;
        }
        let why = self.refused.take();
        self.open_chapter(&left);
        self.front = front;
        self.refused = why;
    }

    pub fn excerpt(&self, id: &str) -> String {
        const MOST: usize = 220;
        let all = self.aside.iter().flat_map(|page| &page.all);
        let text = all.into_iter().find(|d| d.id() == id).map(Darling::text);
        let text = text.unwrap_or_default();
        match text.char_indices().nth(MOST) {
            // Between two words, so that no letter is cut.
            Some((end, _)) => {
                let end = text[..end].rfind(char::is_whitespace).unwrap_or(0);
                format!("{}…", text[..end].trim_end())
            }
            None => text.into(),
        }
    }
    fn delete_darling(&mut self) {
        let Some(Ask::Forever { id }) = self.ask.take() else {
            return;
        };
        self.focus = None;
        let edits = vec![Edit::Drop { id }];
        let here = self.here();
        match self.change_darlings(&edits) {
            Some(back) if !back.is_empty() => {
                self.history.add(Step {
                    notes: Vec::new(),
                    chapters: Vec::new(),
                    edits: Vec::new(),
                    back: Vec::new(),
                    darlings: edits,
                    darlings_back: back,
                    stickies: Vec::new(),
                    stickies_back: Vec::new(),
                    from: here.clone(),
                    to: here,
                    credit: Vec::new(),
                    sprint: None,
                    unit: self.unit,
                });
                self.say(DELETED.into());
            }
            _ => {}
        }
    }
    // Only the list changes. None, with the reason, when it could not be written.
    fn change_darlings(&mut self, edits: &[Edit]) -> Option<Vec<Edit>> {
        let dir = self.darlings_dir()?;
        let ready = self.book.as_ref()?.book.ready();
        let made = ready.and_then(|()| darlings::change(&dir, edits, &mut |_| Ok(())));
        if made.is_err() {
            self.refused = Some(UNSAVED.into());
        }
        let at = self.aside.as_ref().map_or(0, |page| page.at);
        let back = edits.iter().find_map(|edit| match edit {
            Edit::Add { at, .. } => Some(*at),
            Edit::Drop { .. } => None,
        });
        self.read_darlings(back.unwrap_or(at));
        if let Some(page) = self.aside.as_mut().filter(|page| !page.all.is_empty()) {
            page.zone = Zone::List;
        }
        made.ok()
    }
    // Whether undo or redo would change nothing but the list. Nothing else is undone
    // while the page is out of sight.
    pub fn may_travel_darlings(&self, back: bool) -> bool {
        let placing = self.aside.as_ref().is_some_and(|p| p.placing.is_some());
        !placing
            && self
                .history
                .next(back)
                .is_some_and(|step| step.only_darlings())
    }
    pub fn travel_darlings(&mut self, back: bool) {
        let Some(step) = self.history.next(back) else {
            return;
        };
        if self.change_darlings(&step.darlings).is_some() {
            self.history.moved(back);
            let returns = matches!(step.darlings[..], [Edit::Add { .. }]);
            let says = if returns {
                "It is back in Darlings."
            } else {
                DELETED
            };
            self.say(says.into());
        }
    }
    // Every key while Darlings are shown. None of them reaches the page.
    pub fn darlings_key(
        &mut self,
        key: &Key,
        modifiers: Modifiers,
        repeat: bool,
    ) -> Option<Task<Msg>> {
        if self.screen != Screen::Darlings || self.ask.is_some() {
            return None;
        }
        let placing = self.aside.as_ref().is_some_and(|p| p.placing.is_some());
        let act = match key {
            Key::Character(c) if modifiers.command() && !repeat => {
                match (&c.to_lowercase()[..], modifiers.shift()) {
                    ("c", false) => Act::Copy,
                    ("z", shift) => Act::Travel(!shift),
                    ("y", false) => Act::Travel(false),
                    _ => return Some(Task::none()),
                }
            }
            Key::Named(named) => match named {
                Named::Escape if repeat => return Some(Task::none()),
                Named::Escape if placing => Act::Cancel,
                Named::Escape => Act::Close,
                Named::Tab | Named::F6 => Act::Turn(!modifiers.shift()),
                Named::ArrowUp | Named::ArrowLeft => Act::Step(false),
                Named::ArrowDown | Named::ArrowRight => Act::Step(true),
                Named::PageUp => Act::Scroll(false),
                Named::PageDown | Named::Space => Act::Scroll(true),
                Named::Enter if !repeat => Act::Press,
                Named::Delete if !repeat => Act::Forever,
                _ => return Some(Task::none()),
            },
            _ => return Some(Task::none()),
        };
        Some(self.update(Msg::Darling(act)))
    }
}
#[cfg(test)]
#[path = "darlings_page_tests.rs"]
mod tests;
