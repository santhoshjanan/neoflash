// The screen that lists a book's open sticky notes, in the order of the book. From it the
// writer goes to a flag, or takes flag and note away.
use super::*;
use darlings_view::cut_line;
use history::{Caret, Step};
use iced::widget::{column, scrollable, scrollable::AbsoluteOffset};
use keyboard::{Key, Modifiers, key::Named};
use markup::{Chapter, Mark, Place};
use studio::label_font;

// The height of a row, which is also used to bring it into view.
const ROW: f32 = 72.;
const EMPTY: &str = "No sticky notes. Press Ctrl+Shift+X on the page to leave one.";
const LOOSE: &str = "Not on a page";
const FIXED: &str = "In a paragraph that NeoFlash cannot change.";
// How much of the line is shown on each side of a flag.
const AROUND: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Open,
    Leave,
    Pick(usize),
    GoTo,
    Resolve,
    Travel(bool),
    // Tab, between the list and the buttons, and Enter on what has the keys.
    Turn(bool),
    Press,
}
pub struct Row {
    pub id: String,
    // The chapter and the place of the flag. None for a note without one.
    pub at: Option<(String, Place)>,
    pub name: String,
    pub words: String,
    // The words around the flag.
    pub around: String,
    // Its flag is in a paragraph that is written back as it was found.
    fixed: bool,
}
pub struct Page {
    pub rows: Vec<Row>,
    pub at: usize,
    // None is the list, or else the button with the keys.
    button: Option<usize>,
    // Why the list cannot be read.
    why: Option<String>,
    // What was open under the screen.
    from: String,
    front: Option<Front>,
}
// The part of a line around this byte.
fn around(line: &str, at: usize) -> String {
    let (before, after) = line.split_at_checked(at).unwrap_or((line, ""));
    let start = before.char_indices().rev().nth(AROUND);
    let start = start.and_then(|(i, _)| before[i..].find(' ').map(|space| i + space + 1));
    let end = after.char_indices().nth(AROUND);
    let end = end.and_then(|(i, _)| after[..i].rfind(' '));
    let dots = |cut: bool| if cut { "…" } else { "" };
    format!(
        "{}{}{}{}",
        dots(start.is_some()),
        &before[start.unwrap_or(0)..],
        &after[..end.unwrap_or(after.len())],
        dots(end.is_some()),
    )
}

impl App {
    pub fn stickies_act(&mut self, act: Act) -> Task<Msg> {
        self.refused = None;
        match act {
            Act::Open => self.open_stickies(),
            Act::Leave => self.leave_stickies(),
            Act::Pick(at) => {
                if let Some(page) = &mut self.noted_page {
                    page.at = at.min(page.rows.len().saturating_sub(1));
                    page.button = None;
                }
            }
            Act::Turn(on) => {
                let buttons = self.sticky_choices().len();
                if let Some(page) = &mut self.noted_page {
                    let list = usize::from(!page.rows.is_empty());
                    let at = page.button.map_or(0, |at| at + list);
                    let step = if on { 1 } else { buttons + list - 1 };
                    let next = (at + step) % (buttons + list);
                    page.button = next.checked_sub(list);
                }
            }
            Act::Press => {
                let button = self.noted_page.as_ref().and_then(|page| page.button);
                let msg = match button {
                    Some(at) => self.sticky_choices().into_iter().nth(at).map(|c| c.1),
                    None => Some(Msg::Stickies(Act::GoTo)),
                };
                if let Some(msg) = msg {
                    self.held = true;
                    return self.update(msg);
                }
            }
            Act::GoTo => self.go_to_sticky(),
            Act::Resolve => self.resolve_sticky(),
            Act::Travel(back) => {
                if self.may_travel_stickies(back) {
                    let says = self.history.next(back).map(|step| {
                        let drops = matches!(step.stickies[..], [stickies::Edit::Drop { .. }]);
                        match drops {
                            true => "Sticky note removed. Ctrl+Z brings it back.",
                            false => "It is back.",
                        }
                    });
                    self.travel(back);
                    if let Some(says) = says.filter(|_| self.refused.is_none()) {
                        self.say(says.into());
                    }
                    self.read_notes();
                }
            }
        }
        let y = self
            .noted_page
            .as_ref()
            .map_or(0., |page| page.at as f32 * ROW);
        let y = (y - 90.).max(0.);
        Task::batch([
            self.settle(),
            operation::scroll_to("noted", AbsoluteOffset { x: 0., y }),
        ])
    }
    // The page is saved first, so that the flags are looked for as they are now.
    fn open_stickies(&mut self) {
        if self.book.is_none() || self.dirty && !self.save_book() {
            return;
        }
        let from = self.on_page().unwrap_or_default().to_owned();
        self.noted_page = Some(Page {
            rows: Vec::new(),
            at: 0,
            button: None,
            why: None,
            from,
            front: self.front.take(),
        });
        self.read_notes();
        (self.said, self.said_until) = (None, None);
        self.close_peek();
        self.adding = None;
        self.ask = None;
        self.focus = None;
        self.screen = Screen::Stickies;
    }
    fn leave_stickies(&mut self) {
        let Some(page) = self.noted_page.take() else {
            return;
        };
        self.enter_page();
        if self.on_page() != Some(&page.from) {
            self.open_chapter(&page.from);
        }
        self.front = page.front;
        self.reveal = 2;
    }
    // Reads the list and the flags as they are now.
    fn read_notes(&mut self) {
        let Some(dir) = self.book_dir() else {
            return;
        };
        let Some((open, page)) = self.book.as_ref().zip(self.noted_page.as_mut()) else {
            return;
        };
        let all = match stickies::list(&dir) {
            Ok(all) => all,
            Err(error) => {
                (page.rows, page.why) = (Vec::new(), Some(error.to_string()));
                return;
            }
        };
        let mut rows = Vec::new();
        let mut seen = Vec::new();
        for entry in &open.book.entries {
            let html = open.book.file_of(&entry.id);
            let Some(chapter) = html.and_then(Chapter::parse) else {
                continue;
            };
            let text = chapter.text();
            for (place, mark) in chapter.marks() {
                let Mark::Flag(id) = mark else {
                    continue;
                };
                if seen.contains(&id) {
                    continue;
                }
                seen.push(id.clone());
                let note = all.iter().find(|note| note.id() == id);
                if note.is_some_and(stickies::Sticky::resolved) {
                    continue;
                }
                let line = text.split('\n').nth(place.0).unwrap_or_default();
                rows.push(Row {
                    at: Some((entry.id.clone(), place)),
                    name: open.label(entry),
                    words: note.map_or("", |note| note.text()).into(),
                    around: around(line, place.1),
                    id,
                    fixed: false,
                });
            }
            // A flag that is not read is still on this page.
            let html = html.unwrap_or_default();
            for note in all.iter().filter(|note| !note.resolved()) {
                let id = note.id();
                let there = html.contains(&format!("data-sid=\"{id}\""));
                if !there || seen.iter().any(|known| known == id) {
                    continue;
                }
                seen.push(id.into());
                rows.push(Row {
                    at: Some((entry.id.clone(), (0, 0))),
                    name: open.label(entry),
                    words: note.text().into(),
                    around: FIXED.into(),
                    id: id.into(),
                    fixed: true,
                });
            }
        }
        let loose = all
            .iter()
            .filter(|note| !note.resolved() && !seen.iter().any(|id| id == note.id()));
        rows.extend(loose.map(|note| Row {
            id: note.id().into(),
            at: None,
            name: LOOSE.into(),
            words: note.text().into(),
            around: String::new(),
            fixed: false,
        }));
        page.at = page.at.min(rows.len().saturating_sub(1));
        (page.rows, page.why) = (rows, None);
        if page.rows.is_empty() {
            page.button = Some(0);
        }
    }
    fn chosen_row(&self) -> Option<&Row> {
        let page = self.noted_page.as_ref()?;
        page.rows.get(page.at)
    }
    pub fn sticky_choices(&self) -> Vec<(String, Msg)> {
        let own = |label: &str, act| (label.to_owned(), Msg::Stickies(act));
        let mut all = Vec::new();
        if let Some(row) = self.chosen_row() {
            if row.at.is_some() {
                all.push(own("Go to", Act::GoTo));
            }
            if self.may_arrange() && !row.fixed {
                all.push(own("Resolve", Act::Resolve));
            }
        }
        all.push(own("Close", Act::Leave));
        all
    }
    fn go_to_sticky(&mut self) {
        let Some(row) = self.chosen_row() else {
            return;
        };
        let (Some((chapter, _)), id) = (row.at.clone(), row.id.clone()) else {
            return;
        };
        self.noted_page = None;
        self.enter_page();
        self.open_chapter(&chapter);
        if self.on_page() == Some(&chapter) {
            self.go_to_flag(&id);
        }
        self.reveal = 2;
    }
    // Flag and note go in one step, also in a chapter that is not open.
    fn resolve_sticky(&mut self) {
        let row = self.chosen_row().filter(|row| !row.fixed);
        let Some(row) = row.filter(|_| self.may_arrange()) else {
            return;
        };
        let (id, at) = (row.id.clone(), row.at.clone());
        // The page was saved when the list opened.
        if !self.ready_to_arrange() {
            return;
        }
        let Some(dir) = self.book_dir() else {
            return;
        };
        let drops = vec![stickies::Edit::Drop { id: id.clone() }];
        let back = match stickies::undo(&dir, &drops) {
            Ok(back) => back,
            Err(error) => {
                self.refused = Some(format!("Not changed · {error}"));
                return;
            }
        };
        let mut chapters = Vec::new();
        let here = self.here();
        let (mut from, mut to) = (here.clone(), here);
        if let Some((chapter, place)) = at {
            let before = self.fetch(&chapter).ok();
            let after = before.clone().and_then(|mut next| {
                // Every flag with this id in the chapter.
                while let Some((at, _)) = next
                    .marks()
                    .into_iter()
                    .find(|(_, mark)| *mark == Mark::Flag(id.clone()))
                {
                    next = next.without_flag(at)?;
                }
                Some(next)
            });
            let Some((before, after)) = before.zip(after) else {
                self.refused = Some("This chapter cannot be changed yet.".into());
                return;
            };
            let caret = |id: &str| Caret {
                id: id.into(),
                cursor: Some(arrange::caret(place)),
            };
            (from, to) = (caret(&chapter), caret(&chapter));
            chapters.push((chapter, Some(before), Some(after)));
        }
        let step = Step {
            notes: Vec::new(),
            chapters,
            edits: Vec::new(),
            back: Vec::new(),
            darlings: Vec::new(),
            darlings_back: Vec::new(),
            stickies: drops,
            stickies_back: back,
            from,
            to,
            credit: Vec::new(),
            sprint: None,
            unit: self.unit,
        };
        if self.carry_out(&step) {
            self.history.add(step);
            if self.refused.is_none() {
                self.say("Sticky note removed. Ctrl+Z brings it back.".into());
            }
        }
        self.read_notes();
    }
    // Only what changes flags and notes is undone while the page is out of sight.
    pub fn may_travel_stickies(&self, back: bool) -> bool {
        self.history.next(back).is_some_and(|step| {
            !step.stickies.is_empty()
                && step.darlings.is_empty()
                && step.edits.is_empty()
                && step.notes.is_empty()
        })
    }
    // Every key while the notes are listed. None of them reaches the page.
    pub fn stickies_key(
        &mut self,
        key: &Key,
        modifiers: Modifiers,
        repeat: bool,
    ) -> Option<Task<Msg>> {
        if self.screen != Screen::Stickies || self.ask.is_some() {
            return None;
        }
        let at = self.noted_page.as_ref().map_or(0, |page| page.at);
        let act = match key {
            Key::Character(c) if modifiers.command() && !repeat => {
                match (&c.to_lowercase()[..], modifiers.shift()) {
                    ("z", shift) => Act::Travel(!shift),
                    ("y", false) => Act::Travel(false),
                    _ => return Some(Task::none()),
                }
            }
            Key::Named(named) => match named {
                Named::Escape if !repeat => Act::Leave,
                Named::Tab | Named::F6 => Act::Turn(!modifiers.shift()),
                Named::ArrowUp | Named::ArrowLeft => Act::Pick(at.saturating_sub(1)),
                Named::ArrowDown | Named::ArrowRight => Act::Pick(at + 1),
                Named::Enter if !repeat => Act::Press,
                Named::Delete if !repeat => Act::Resolve,
                _ => return Some(Task::none()),
            },
            _ => return Some(Task::none()),
        };
        Some(self.update(Msg::Stickies(act)))
    }
    pub fn stickies_view(&self) -> Element<'_, Msg> {
        let Some(page) = &self.noted_page else {
            return space().into();
        };
        let colours = self.paint();
        let soft = |words: &str| {
            let words = words.to_owned();
            let font = label_font(&words);
            text(words).font(font).size(14).color(colours.soft)
        };
        let why = page.why.as_ref().or(self.refused.as_ref());
        let lines: Element<'_, Msg> = match why {
            Some(why) => text(why).size(14).color(colours.accent).into(),
            None if page.rows.is_empty() => space().into(),
            None => soft("Enter goes to the flag. Delete resolves the note.").into(),
        };
        let head = self.old_head(
            "Sticky notes".into(),
            lines,
            self.sticky_choices(),
            page.button,
        );
        let inside: Element<'_, Msg> = if page.rows.is_empty() && page.why.is_none() {
            // As the keyboard of this computer names the keys.
            let keys = if cfg!(target_os = "macos") {
                EMPTY.replace("Ctrl", "Cmd")
            } else {
                EMPTY.into()
            };
            container(text(keys).size(17).color(colours.soft))
                .padding(24)
                .into()
        } else {
            let rows = page.rows.iter().enumerate().map(|(at, row)| {
                let now = at == page.at;
                let ink = if now { colours.accent } else { colours.ink };
                // One line each. The box shows all of a note.
                let words = row.words.replace('\n', " ");
                let inside = column![
                    cut_line(row.name.clone(), 13., colours.soft),
                    cut_line(words, 16., ink),
                    cut_line(row.around.clone(), 13., colours.soft)
                ]
                .spacing(1);
                let msg = Msg::Stickies(Act::Pick(at));
                let keys = now && page.button.is_none();
                self.old_row(inside.into(), ROW, now, keys, msg)
            });
            scrollable(column(rows).padding([8, 24]))
                .id("noted")
                .height(Fill)
                .into()
        };
        let inside = container(inside)
            .width(Fill)
            .height(Fill)
            .style(move |_| container::background(colours.list));
        column![head, inside].into()
    }
}
#[cfg(test)]
#[path = "stickies_page_tests.rs"]
mod tests;
