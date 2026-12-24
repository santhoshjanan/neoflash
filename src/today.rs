// What was written today in the book on the page.
// Rules follow reference/neo at d01b351, app/saving.js (MIT, Hugh Howey). Unlike
// there, each undo step knows what it earned, so words that return are never new.
use super::*;
use progress::{Change, Day, Unit};
use std::collections::BTreeMap;
use text_editor::{Action, Edit};

#[derive(Default)]
pub struct Tally {
    // The story's count when it was last looked at.
    total: usize,
    days: BTreeMap<i64, Day>,
    cut: Option<Cut>,
    // How the edit being made counts, when it is not typing.
    edit: Option<Change>,
}
// The last words cut, and what that took from its day.
struct Cut {
    key: String,
    day: i64,
    lost: i64,
}
impl Tally {
    pub fn from(total: usize) -> Self {
        Self {
            total,
            ..Self::default()
        }
    }
}
// Words are the same whatever stands between them.
fn key(text: &str) -> String {
    let words = text.split(|c: char| !c.is_alphanumeric());
    let words: Vec<_> = words.filter(|word| !word.is_empty()).collect();
    words.join(" ").to_lowercase()
}

impl App {
    fn writing_day(&self) -> i64 {
        clock::writing_day((self.clock)(), self.day_ends)
    }
    pub fn today(&self) -> usize {
        let day = self.writing_day();
        let day = self
            .book
            .as_ref()
            .and_then(|open| open.tally.days.get(&day));
        day.map_or(0, |day| day.credit() as usize)
    }
    // Brings the day up to the story's count now, and tells what that earned.
    // Every place where the count can change calls this, so there is only ever
    // one kind of change to tell.
    pub fn count(&mut self, change: Change) -> Option<(i64, i64)> {
        let (after, day) = (self.words(), self.writing_day());
        let tally = &mut self.book.as_mut()?.tally;
        let before = std::mem::replace(&mut tally.total, after);
        let known = tally.days.get(&day).copied();
        if before == after || change == Change::Elsewhere && known.is_none() {
            return None;
        }
        let (now, gained) = progress::turn(known, before, after, change, Unit::Words);
        tally.days.insert(day, now);
        (gained != 0).then_some((day, gained))
    }
    // How an edit will count, once it is made.
    pub fn expect_edit(&mut self, action: &Action) {
        let day = self.writing_day();
        let Some(open) = &mut self.book else {
            return;
        };
        open.tally.edit = match action {
            Action::Edit(Edit::Paste(text)) => {
                let cut = open.tally.cut.as_ref().filter(|cut| cut.key == key(text));
                Some(match cut {
                    // After the day ends it earns nothing.
                    Some(cut) if cut.day == day => Change::Returned(cut.lost),
                    Some(_) => Change::Returned(0),
                    None => Change::Pasted(progress::count(text, Unit::Words)),
                })
            }
            _ => None,
        };
    }
    // The edit was made.
    pub fn count_edit(&mut self) -> Option<(i64, i64)> {
        let tally = &mut self.book.as_mut()?.tally;
        let change = tally.edit.take().unwrap_or(Change::Typed);
        if matches!(change, Change::Returned(_)) {
            tally.cut = None;
        }
        self.count(change)
    }
    // Words were cut when today stood at `had`.
    pub fn note_cut(&mut self, text: &str, had: usize) {
        let (day, now) = (self.writing_day(), self.today());
        if let Some(open) = &mut self.book {
            let (key, lost) = (key(text), had.saturating_sub(now) as i64);
            open.tally.cut = (!key.is_empty()).then_some(Cut { key, day, lost });
        }
    }
    // An undone or redone step gives its credit back, on the day that it was earned.
    pub fn count_step(&mut self, step: &history::Step, back: bool) {
        let day = self.writing_day();
        let earned = step.credit.iter().find(|(earned, _)| *earned == day);
        self.count(Change::Returned(earned.map_or(0, |(_, credit)| *credit)));
        if let Some(open) = self.book.as_mut().filter(|_| back) {
            // What was cut may be on the page again.
            open.tally.cut = None;
        }
    }
}
#[cfg(test)]
#[path = "today_tests.rs"]
mod tests;
