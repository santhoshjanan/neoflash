// Taking a chapter that has writing out of the book. What was in it waits in Darlings.
// The rules are NEO's, reference/neo at d01b351, app/editor.js (MIT, Hugh Howey). Unlike
// there, Outline lines are kept too, and no file is deleted.
use super::*;
use carry::drops;
use chapters::{ListEdit, Obstacle, Reason};
use darlings::{Darling, Edit};
use history::Step;
use markup::{Chapter, Passage};
use progress::Change;

const FLAGS: &str = "This chapter has flags from NEO and cannot be removed yet.";
const NOTES: &str = "The notes of this chapter cannot be read, so it stays.";

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Words,
    Outline,
    Notes,
}
impl Part {
    fn name(self) -> &'static str {
        match self {
            Self::Words => "words",
            Self::Outline => "Outline lines",
            Self::Notes => "notes",
        }
    }
}
// What a chapter holds that must not be lost.
struct Holds {
    chapter: Option<Chapter>,
    // Each part with its HTML and its text.
    parts: Vec<(Part, String, String)>,
}
impl App {
    fn holds(&mut self, id: &str) -> Result<Holds, String> {
        let chapter = match self.fetch(id) {
            Ok(chapter) => Some(chapter),
            // A Contents page is built, so its words are nobody's.
            Err((Reason::Contents, _)) => None,
            Err((reason, _)) => return Err(reason.to_string()),
        };
        let Some(open) = &self.book else {
            return Err(Reason::Unreadable.to_string());
        };
        if open.book.has_flags(id) {
            return Err(FLAGS.into());
        }
        let mut parts = Vec::new();
        if let Some(chapter) = chapter.as_ref().filter(|chapter| !chapter.is_empty()) {
            parts.push((Part::Words, chapter.html(), chapter.said()));
        }
        let sections = open.book.sections(id);
        let sections = sections.iter().filter_map(|s| s["text"].as_str());
        let lines: Vec<_> = std::iter::once(open.book.summary(id))
            .chain(sections)
            .flat_map(str::lines)
            .filter(|line| !line.trim().is_empty())
            .collect();
        if !lines.is_empty() {
            let html = lines.iter().map(|line| darlings::paragraph(line));
            parts.push((Part::Outline, html.collect(), lines.join("\n")));
        }
        let notes = open.book.notes_page(id).map_err(|_| NOTES.to_owned())?;
        if let Some(html) = notes {
            let text = chapters::said(&html);
            parts.push((Part::Notes, html, text));
        }
        Ok(Holds { chapter, parts })
    }
    // Asks before a chapter with words, a title, Outline lines or notes goes.
    pub fn ask_remove(&mut self, id: &str) {
        let holds = match self.holds(id) {
            Ok(holds) => holds,
            Err(why) => {
                self.refused = Some(why);
                return;
            }
        };
        let Some(open) = &self.book else {
            return;
        };
        let Some(entry) = open.book.entries.iter().find(|entry| entry.id == id) else {
            return;
        };
        let words = holds.chapter.map_or(0, |c| c.count(self.unit)) as u64;
        let size = format!("{} {}", goals::figure(words), self.unit.name(words));
        let mut lines = vec![format!("{} · {size}", open.label(entry))];
        let goes = |(part, ..): &(Part, _, _)| format!("Its {} go to Darlings.", part.name());
        lines.extend(holds.parts.iter().map(goes));
        self.ask = Some(Ask::Remove {
            id: id.into(),
            story: entry.story,
            lines,
            page: false,
        });
        self.focus = Some(0);
    }
    // The answer was Remove. Everything is read again, so that what another program wrote
    // meanwhile goes along.
    pub fn remove_asked(&mut self) {
        let Some(Ask::Remove { id, page, .. }) = &self.ask else {
            return;
        };
        let (id, page) = (id.clone(), *page);
        self.ask = None;
        self.focus = None;
        if !self.ready_to_arrange() {
            let why = "The book changed in another program, or it cannot be saved.";
            self.refused = Some(why.into());
            return;
        }
        let beside = self.beside(&id);
        self.remove_chapter(&id);
        let there = self.book.as_ref().is_some_and(|open| open.book.lists(&id));
        let entry = if there { Some(id) } else { beside };
        if let Some(entry) = entry.filter(|_| !page) {
            self.focus_entry(&entry);
        }
    }
    fn remove_chapter(&mut self, id: &str) {
        let holds = match self.holds(id) {
            Ok(holds) => holds,
            Err(why) => {
                self.refused = Some(why);
                return;
            }
        };
        let (from, to) = self.way_out(id);
        let Some(open) = &self.book else {
            return;
        };
        if open.book.may_remove(id) == Err(Obstacle::Last) {
            return;
        }
        let Some(entry) = open.book.entries.iter().find(|entry| entry.id == id) else {
            return;
        };
        let numbered = entry.kind == "Chapter";
        let name = &entry.name[..];
        let label = |part: Part| match part {
            Part::Words if numbered => format!("deleted {name}"),
            Part::Words => name.into(),
            Part::Outline => format!("outline for {name}"),
            Part::Notes => format!("notes for {name}"),
        };
        let says = if numbered { "Chapter" } else { name };
        let says = match holds.parts.first() {
            Some((part, ..)) => format!("{says} removed. Its {} are in Darlings.", part.name()),
            None => format!("{says} removed."),
        };
        let now = (self.moment)();
        // A moment apart, so that each has an id of its own.
        let made = (0..).zip(holds.parts).map(|(apart, (part, html, text))| {
            let passage = Passage {
                html,
                text: darlings::shortened(text.trim()).into(),
                ..Passage::default()
            };
            Darling::new(&passage, None, &label(part), None, now - apart)
        });
        let darlings: Vec<_> = made
            .enumerate()
            .map(|(at, darling)| Edit::Add { at, darling })
            .collect();
        let mut edits = Vec::new();
        let mut back = Vec::new();
        let mut change = |edit: ListEdit| {
            back.extend(open.book.inverse(&edit));
            edits.push(edit);
        };
        if !open.book.summary(id).is_empty() {
            let text = String::new();
            change(ListEdit::Note {
                id: id.into(),
                text,
            });
        }
        if !open.book.sections(id).is_empty() {
            let list = Vec::new();
            change(ListEdit::Sections {
                id: id.into(),
                list,
            });
        }
        change(ListEdit::Remove { id: id.into() });
        back.reverse();
        let mut step = Step {
            notes: Vec::new(),
            chapters: holds
                .chapter
                .map(|chapter| (id.to_owned(), Some(chapter), None))
                .into_iter()
                .collect(),
            edits,
            back,
            darlings_back: drops(&darlings),
            stickies: Vec::new(),
            stickies_back: Vec::new(),
            darlings,
            from,
            to,
            credit: Vec::new(),
            sprint: None,
            unit: self.unit,
        };
        if self.move_chapter(&mut step, true) {
            self.history.add(step);
            self.say(format!("{says} Ctrl+Z brings it back."));
        }
    }
    // Makes a step that moves a chapter between the book and Darlings. What gains the words
    // is written first. False when nothing changed.
    pub fn move_chapter(&mut self, step: &mut Step, new: bool) -> bool {
        let Some(open) = &self.book else {
            return false;
        };
        // Before anything goes to Darlings.
        if let Err(error) = open.book.whole() {
            self.refused = Some(format!("Not changed · {error}"));
            return false;
        }
        // The page may show the chapter that goes, so the count after it is worked out.
        let total = self.words();
        let story = step.edits.iter().any(|edit| match edit {
            ListEdit::Insert { kind, .. } => {
                ["chapter", "unnumbered", "prologue", "epilogue"].contains(&&kind[..])
            }
            ListEdit::Remove { id } => open.book.entries.iter().any(|e| e.id == *id && e.story),
            _ => false,
        });
        let mut after = total;
        for (_, a, b) in step.chapters.iter().filter(|_| story) {
            let size = |c: &Option<Chapter>| c.as_ref().map_or(0, |c| c.count(self.unit));
            after = (after + size(b)).saturating_sub(size(a));
        }
        (self.said, self.said_until) = (None, None);
        if new {
            let gain = self.count_to(after, Change::Typed);
            step.credit = gain.day.into_iter().collect();
            step.sprint = gain.sprint;
            if let (Some((day, gained)), Some(Edit::Add { darling, .. })) =
                (gain.day, step.darlings.first_mut())
            {
                darling.took(day, -gained, self.unit);
            }
        } else {
            self.count_step_to(step, false, after);
        }
        if self.carry_out(step) {
            self.keep_days();
            return true;
        }
        self.count_step_to(&step.clone().turned(), false, total);
        false
    }
}
#[cfg(test)]
#[path = "removal_tests.rs"]
mod tests;
