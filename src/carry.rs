// Notes go along when their chapter joins another one or leaves the book. The rule is NEO's,
// reference/neo at d01b351, app/nav.js foldNotesPage (MIT, Hugh Howey): they go to the end of
// the other page, and their own file stays. Notes have an undo of their own, so they are read
// again before a step is made again.
use super::*;
use crate::stickies;
use chapters::{Book, ListEdit};
use darlings::{Darling, Edit};
use history::Step;
use markup::Chapter;
use notes::{Kept, Page};

pub const UNSAVED: &str = "Darlings could not be saved. Nothing was changed.";
const BOTH: &str = "The chapter is back. Its notes are still on the other page too, \
                    because that page could not be saved.";
const DOUBLE: &str =
    "The chapter is back. Darlings could not be saved, so its words are there too.";

// What takes these out of Darlings again.
pub fn drops(edits: &[Edit]) -> Vec<Edit> {
    let added = edits.iter().filter_map(|edit| match edit {
        Edit::Add { darling, .. } => Some(darling.id().into()),
        Edit::Drop { .. } => None,
    });
    added.map(|id| Edit::Drop { id }).collect()
}
// One page after the other. NEO can leave words outside any paragraph, and those would run
// into each other. None when the result could not be read.
fn joined(above: &str, own: &str) -> Option<String> {
    let text = |html: &str| Chapter::of_notes(html).map(|page| page.text());
    let apart = format!("{}\n{}", text(above)?, text(own)?);
    let plain = format!("{above}{own}");
    if above.is_empty() || text(&plain).as_ref() == Some(&apart) {
        return Some(plain);
    }
    let with_line = format!("{above}<p><br></p>{own}");
    text(&with_line).map(|_| with_line)
}
// What the page above holds, and what it will hold. An error names the chapter whose notes
// cannot be read.
fn fold(book: &Book, id: &str, above: &str, again: bool) -> Result<(String, String), String> {
    let own = book.notes_page(id).map_err(|_| id.to_owned())?;
    let Some(own) = own else {
        return Ok(Default::default());
    };
    if Chapter::of_notes(&own).is_none() {
        return Err(id.into());
    }
    let now = book.notes(&Page::Chapter(above.into()));
    let now = now.map_err(|_| above.to_owned())?;
    // Undo leaves them there when newer notes came after them.
    if again && now.contains(&own) {
        return Ok((now.clone(), now));
    }
    let both = joined(&now, &own).ok_or_else(|| above.to_owned())?;
    Ok((now, both))
}
// Writes what pages gain. An error means that they are as they were.
fn add_notes(book: &Book, step: &Step) -> io::Result<bool> {
    let mut beside = false;
    let gains = |(_, from, to): &&(Page, String, String)| to.len() > from.len();
    for (page, from, to) in step.notes.iter().filter(gains) {
        match book.keep_notes(page, to, from) {
            Ok(kept) => beside |= kept != Kept::Done,
            Err(error) => {
                give_back(book, step);
                return Err(error);
            }
        }
    }
    Ok(beside)
}
// Takes the same notes out again, where nobody changed the page since.
fn give_back(book: &Book, step: &Step) {
    for (page, from, to) in step.notes.iter().filter(|(_, a, b)| a != b) {
        if book.notes(page).is_ok_and(|now| now == *to) {
            let _ = book.keep_notes(page, from, to);
        }
    }
}
// Takes out what a page got when its chapter was joined, if the page still ends with it and
// the chapter that came back has it. False when that could not be saved.
fn take_notes(book: &Book, step: &Step) -> bool {
    let back = step.entering();
    let has = |added: &str| {
        let own = |id: &&str| book.notes(&Page::Chapter((*id).into()));
        let mut all = back.iter().filter_map(|id| own(id).ok());
        all.any(|own| !own.is_empty() && added.ends_with(&own))
    };
    let mut done = true;
    for (page, from, to) in &step.notes {
        let Some(added) = from.strip_prefix(&to[..]) else {
            continue;
        };
        if added.is_empty() || !has(added) {
            continue;
        }
        let now = book.notes(page).unwrap_or_default();
        if let Some(rest) = now.strip_suffix(added) {
            done &= book.keep_notes(page, rest, &now).is_ok();
        }
    }
    done
}

impl App {
    // Decides where the notes of every chapter that leaves in this step go: to the page of
    // the chapter that it joins, or else to Darlings. False when some cannot be read.
    pub fn settle_notes(&mut self, step: &mut Step, again: bool) -> bool {
        let Err(id) = self.notes_along(step, again) else {
            return true;
        };
        let entries = self.book.as_ref().map(|open| (open, &open.book.entries));
        let name = entries.and_then(|(open, all)| {
            let entry = all.iter().find(|entry| entry.id == id)?;
            Some(open.label(entry))
        });
        let name = name.unwrap_or_default();
        self.refused = Some(format!("Not changed · {name}: {}", notes_page::UNREAD));
        false
    }
    fn notes_along(&self, step: &mut Step, again: bool) -> Result<(), String> {
        let Some(open) = &self.book else {
            return Ok(());
        };
        let leaving: Vec<_> = step.leaving().into_iter().map(str::to_owned).collect();
        // The page of a chapter that stays is the one that the others join.
        let into = step.notes.iter().position(|(page, ..)| {
            let moves = |id: &String| step.entering().contains(&&id[..]) || leaving.contains(id);
            matches!(page, Page::Chapter(id) if !moves(id))
        });
        if let Some(at) = into {
            let Page::Chapter(above) = step.notes[at].0.clone() else {
                return Ok(());
            };
            for id in &leaving {
                let (now, both) = fold(&open.book, id, &above, again)?;
                (step.notes[at].1, step.notes[at].2) = (now, both);
            }
            return Ok(());
        }
        let mut wanted = Vec::new();
        for id in &leaving {
            let html = open.book.notes_page(id).map_err(|_| id.clone())?;
            let Some(html) = html else {
                continue;
            };
            // It came back with these, so they have a place already.
            let known = |(page, was, _): &(Page, String, String)| {
                *page == Page::Chapter(id.clone()) && *was == html
            };
            if step.notes.iter().any(known) {
                continue;
            }
            let entry = open.book.entries.iter().find(|entry| entry.id == *id);
            wanted.push((entry.map_or("", |entry| &entry.name), html));
        }
        // What was chosen for this step before stays, unless the page changed since.
        let is = |edit: &Edit, html: &str| matches!(edit, Edit::Add { darling, .. } if darling.html() == Some(html));
        let old = step.darlings.iter().filter(|edit| {
            let notes = matches!(edit, Edit::Add { darling, .. } if darling.is_notes());
            notes && !wanted.iter().any(|(_, html)| is(edit, html))
        });
        let old = drops(&old.cloned().collect::<Vec<_>>());
        step.darlings_back.retain(|edit| !old.contains(edit));
        step.darlings.retain(|edit| {
            let gone = drops(std::slice::from_ref(edit));
            gone.is_empty() || !old.contains(&gone[0])
        });
        let now = (self.moment)();
        for (name, html) in wanted {
            if step.darlings.iter().any(|edit| is(edit, &html)) {
                continue;
            }
            // A moment apart, so that each has an id of its own.
            let at = step.darlings.len();
            let darling = Darling::of_notes(name, &html, now - at as i64);
            let edit = Edit::Add { at, darling };
            step.darlings_back
                .extend(drops(std::slice::from_ref(&edit)));
            step.darlings.push(edit);
        }
        Ok(())
    }
    // Makes a step in the book. What pages of notes gain is written first, and what they
    // lose last, so a crash can leave the same notes twice but never nowhere.
    pub fn apply_step(&mut self, step: &Step) -> bool {
        self.keep_morning();
        // What Ctrl+Z would do is not so after this.
        (self.said, self.said_until) = (None, None);
        let Some(open) = &mut self.book else {
            return false;
        };
        let files = step.chapters.iter();
        let files = files.filter_map(|(id, _, after)| Some((id.clone(), after.as_ref()?.html())));
        let change = chapters::Change {
            files: files.collect(),
            edits: step.edits.clone(),
        };
        let made = add_notes(&open.book, step).and_then(|beside| {
            let done = open.book.arrange(&change).inspect_err(|_| {
                // An error may also come when the list is in its place already.
                let mut left = step.leaving().into_iter();
                if left.all(|id| open.book.lists_on_disk(id)) {
                    give_back(&open.book, step);
                }
            })?;
            Ok((beside, done))
        });
        match made {
            Ok((beside, mut done)) => {
                done.both |= beside;
                let taken = take_notes(&open.book, step);
                self.arranged(step, done);
                let written = step.chapters.iter().map(|(id, ..)| id.clone());
                self.point_notes(&written.collect::<Vec<_>>());
                if !taken {
                    self.refused = Some(BOTH.into());
                }
                true
            }
            Err(error) => {
                self.refused = Some(format!("Not changed · {error}"));
                false
            }
        }
    }
    // The same for a step that also moves something between the book and Darlings. What
    // gains it is written first. False when nothing changed.
    pub fn carry_out(&mut self, step: &Step) -> bool {
        if step.darlings.is_empty() && step.stickies.is_empty() {
            return self.apply_step(step);
        }
        let Some(open) = &self.book else {
            return false;
        };
        let (dir, may_write) = (open.dir.join(&open.folder), open.book.ready());
        let gains = |edit: &Edit| matches!(edit, Edit::Add { .. });
        let (first, last): (Vec<_>, Vec<_>) = step.darlings.iter().cloned().partition(gains);
        let takes = drops(&first);
        let change = |edits: &[Edit]| darlings::change(&dir, edits, &mut |_| Ok(()));
        // Sticky notes too: what has words first, and what is removed last.
        let puts = |edit: &stickies::Edit| matches!(edit, stickies::Edit::Put { .. });
        let (put, gone): (Vec<_>, Vec<_>) = step.stickies.iter().cloned().partition(puts);
        let note = |edits: &[stickies::Edit]| stickies::change(&dir, edits, &mut |_| Ok(()));
        // How to take back what is written first. Reading it writes nothing.
        // A step without notes does not need the list to be readable.
        let unput = match may_write.and_then(|()| match put.is_empty() {
            true => Ok(Vec::new()),
            false => stickies::undo(&dir, &put),
        }) {
            Ok(unput) => unput,
            Err(error) => {
                self.refused = Some(format!("Not changed · {error}"));
                return false;
            }
        };
        if change(&first).is_err() {
            // An error may also come when they are in the file already.
            let _ = change(&takes);
            self.refused = Some(UNSAVED.into());
            return false;
        }
        if let Err(error) = note(&put) {
            let _ = note(&unput);
            let _ = change(&takes);
            self.refused = Some(format!("Not changed · {error}"));
            return false;
        }
        // An error may also come when the list is in its place already.
        if self.apply_step(step) || self.apply_step(step) {
            if change(&last).is_err() {
                self.refused = Some(DOUBLE.into());
            }
            if let Err(error) = note(&gone) {
                self.refused = Some(error.to_string());
            }
            return true;
        }
        // Only when the chapters are still in the list. A copy that stays does no harm.
        let mut left = step.leaving().into_iter();
        let there = |open: &OpenBook| left.all(|id| open.book.lists_on_disk(id));
        if self.book.as_ref().is_some_and(there) {
            let _ = note(&unput);
            let _ = change(&takes);
        }
        false
    }
}
impl Step {
    pub fn leaving(&self) -> Vec<&str> {
        let ids = self.edits.iter().filter_map(|edit| match edit {
            ListEdit::Remove { id } => Some(&id[..]),
            _ => None,
        });
        ids.collect()
    }
    fn entering(&self) -> Vec<&str> {
        let ids = self.edits.iter().filter_map(|edit| match edit {
            ListEdit::Insert { id, .. } => Some(&id[..]),
            _ => None,
        });
        ids.collect()
    }
    // Whether it moves words of the story, which are counted.
    pub fn moves_words(&self) -> bool {
        let mut all = self.darlings.iter().chain(&self.darlings_back);
        all.any(|edit| matches!(edit, Edit::Add { darling, .. } if !darling.is_notes()))
    }
}
#[cfg(test)]
#[path = "carry_tests.rs"]
mod tests;
