// Setting a passage of the page aside in Darlings, and undo and redo of that.
use super::*;
use darlings::{Act, Darling, Edit};
use history::{Caret, Step};
use iced::widget::text_editor::{Cursor, Position};
use progress::Change;

impl App {
    pub fn darling(&mut self, act: Act) -> Task<Msg> {
        if act != Act::Move {
            return self.darlings_act(act);
        }
        self.set_aside();
        self.after_arranging()
    }
    fn set_aside(&mut self) {
        // A text file has no Darlings, and a book for reading only is not changed.
        if self.book.as_ref().is_none_or(|open| open.why.is_some()) {
            return;
        }
        self.refused = None;
        let (a, b) = self.editor.selected();
        let words = self.editor.chapter().filter(|_| self.front.is_none());
        if !words.is_some_and(|chapter| chapter.has_words(a, b)) {
            return self.say("Select a passage first, then press Ctrl+Shift+D.".into());
        }
        let from = self.here();
        if !self.ready_to_arrange() || self.here().id != from.id {
            return;
        }
        let Some((open, before)) = self.book.as_ref().zip(self.editor.chapter().cloned()) else {
            return;
        };
        let Ok((rest, passage, (line, column))) = before.cut(a, b) else {
            self.refused = Some(FIXED.into());
            return;
        };
        let entry = open.book.entries.iter().find(|entry| entry.id == from.id);
        let label = entry.map(chapters::Entry::label).unwrap_or_default();
        let around = Some(rest.around((line, column)));
        let darling = Darling::new(&passage, Some(&from.id), &label, around, (self.moment)());
        let to = Caret {
            id: from.id.clone(),
            cursor: Some(Cursor {
                position: Position { line, column },
                selection: None,
            }),
        };
        let mut step = Step {
            notes: Vec::new(),
            chapters: vec![(from.id.clone(), Some(before), Some(rest))],
            edits: Vec::new(),
            back: Vec::new(),
            darlings_back: vec![Edit::Drop {
                id: darling.id().into(),
            }],
            stickies: Vec::new(),
            stickies_back: Vec::new(),
            darlings: vec![Edit::Add { at: 0, darling }],
            from,
            to,
            credit: Vec::new(),
            sprint: None,
            unit: self.unit,
        };
        if self.move_passage(&mut step, true) {
            self.history.add(step);
            self.say("Moved to Darlings. Ctrl+Z brings it back.".into());
        }
    }
    fn on_disk(&self, id: &str) -> Option<String> {
        self.book.as_ref()?.book.on_disk(id)
    }
    // Makes a step that moves a passage between the page and Darlings. The page shows
    // its chapter as it was before. What gains the passage is written first, so that it
    // is never nowhere. False when nothing changed.
    pub fn move_passage(&mut self, step: &mut Step, new: bool) -> bool {
        let Some((id, Some(before), Some(after))) = step.chapters.first().cloned() else {
            return false;
        };
        let Some(open) = &self.book else {
            return false;
        };
        let (dir, may_write) = (open.dir.join(&open.folder), open.book.ready());
        let top = Cursor {
            position: Position { line: 0, column: 0 },
            selection: None,
        };
        let from = step.from.cursor.unwrap_or(top);
        let to = step.to.cursor.unwrap_or(top);
        let wanted = after.html();
        self.editor.become_chapter(after, to);
        self.run = 0;
        (self.said, self.said_until) = (None, None);
        let footnotes = |edits: &[Edit]| {
            let own = |e: &&Edit| matches!(e, Edit::Add { darling, .. } if darling.is_footnote());
            edits.iter().filter(own).count()
        };
        let footnotes = footnotes(&step.darlings) + footnotes(&step.darlings_back);
        if new {
            // Words may have been typed or pasted over footnotes.
            let gain = if footnotes > 0 {
                self.count_edit()
            } else {
                self.count(Change::Typed)
            };
            step.credit = gain.day.into_iter().collect();
            step.sprint = gain.sprint;
            if let (Some((day, gained)), [Edit::Add { darling, .. }]) =
                (gain.day, &mut step.darlings[..])
                && footnotes == 0
            {
                darling.took(day, -gained, self.unit);
            }
        } else {
            self.count_step(step, false);
        }
        let gains = |edit: &&Edit| matches!(edit, Edit::Add { .. });
        let (first, last): (Vec<_>, Vec<_>) =
            step.darlings.iter().cloned().partition(|e| gains(&e));
        let change = |edits: &[Edit]| darlings::change(&dir, edits, &mut |_| Ok(()));
        let (it, is) = match footnotes {
            0 => (
                "passage",
                "is back. Darlings could not be saved, so it is there too.",
            ),
            1 => (
                "footnote",
                "is back. Darlings could not be saved, so it is there too.",
            ),
            _ => (
                "footnotes",
                "are back. Darlings could not be saved, so they are there too.",
            ),
        };
        let failed = match may_write.and_then(|()| change(&first)) {
            Err(_) => format!("Darlings could not be saved, so the {it} stayed on your page."),
            // An error may also come when the file is in its place already.
            Ok(_) if self.save_book() || self.on_disk(&id) == Some(wanted) && self.save_book() => {
                // What is no longer in the list left it, whatever the computer said.
                let left = |edit: &Edit| match edit {
                    Edit::Drop { id } => {
                        darlings::list(&dir).is_ok_and(|all| all.iter().all(|d| d.id() != id))
                    }
                    Edit::Add { .. } => true,
                };
                if change(&last).is_err() && !last.iter().all(left) {
                    self.refused = Some(format!("The {it} {is}"));
                } else {
                    self.refused = None;
                }
                return true;
            }
            Ok(undo) => {
                // A copy that stays in Darlings does no harm.
                let _ = change(&undo);
                if first.is_empty() {
                    format!("The chapter could not be saved, so the {it} stayed in Darlings.")
                } else {
                    format!("The chapter could not be saved, so the {it} stayed on your page.")
                }
            }
        };
        self.editor.become_chapter(before, from);
        self.count_step(&step.clone().turned(), false);
        self.failed = None;
        self.dirty = self.modified();
        self.refused = Some(failed);
        false
    }
}
#[cfg(test)]
#[path = "aside_tests.rs"]
pub mod tests;
