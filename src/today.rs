// What was written today in the book on the page.
// Rules follow reference/neo at d01b351, app/saving.js (MIT, Hugh Howey). Unlike
// there, each undo step knows what it earned, so words that return are never new.
use super::*;
use progress::{Change, Day, Unit};
use sprint::Sprint;
use std::collections::{BTreeMap, BTreeSet};
use text_editor::{Action, Edit};

#[derive(Default)]
pub struct Tally {
    // The story's count when it was last looked at.
    total: usize,
    days: BTreeMap<i64, Day>,
    // Those that the book does not have yet.
    unsaved: BTreeSet<i64>,
    cut: Option<Cut>,
    // How the edit being made counts, when it is not typing.
    edit: Option<Change>,
    // The sprint that is running in this book.
    pub sprint: Option<Sprint>,
}
// What a change earned, on its writing day and in its sprint.
#[derive(Default)]
pub struct Gain {
    pub day: Option<(i64, i64)>,
    pub sprint: Option<(u32, i64)>,
}
// Where today and the sprint stand before a cut.
#[derive(Clone, Copy)]
pub struct Standing {
    today: usize,
    sprint: Option<(u32, i64)>,
}
// The last words cut, and what that took from its day.
struct Cut {
    key: String,
    day: i64,
    lost: i64,
    // The sprint it was cut in, and what that took from it.
    sprint: Option<(u32, i64)>,
}
impl Tally {
    pub fn of(book: &chapters::Book) -> Self {
        Self {
            total: book.words(),
            days: book.days(),
            ..Self::default()
        }
    }
    // What a sprint credit is worth now. A sprint that is over has none.
    fn in_sprint(&self, credit: Option<(u32, i64)>) -> i64 {
        let now = self.sprint.as_ref().map(|sprint| sprint.id);
        let credit = credit.filter(|(id, _)| Some(*id) == now);
        credit.map_or(0, |(_, credit)| credit)
    }
    #[cfg(test)]
    pub fn remembers_a_cut(&self) -> bool {
        self.cut.is_some()
    }
    pub fn days(&self) -> &BTreeMap<i64, Day> {
        &self.days
    }
    // The same book, opened again. Days that were not saved stay.
    pub fn reopened(mut self, book: &chapters::Book) -> Self {
        let mut days = book.days();
        let unsaved = |(day, _): &(i64, Day)| self.unsaved.contains(day);
        days.extend(self.days.into_iter().filter(unsaved));
        self.days = days;
        self
    }
}
// Words are the same whatever stands between them.
fn key(text: &str) -> String {
    let words = text.split(|c: char| !c.is_alphanumeric());
    let words: Vec<_> = words.filter(|word| !word.is_empty()).collect();
    words.join(" ").to_lowercase()
}

impl App {
    pub fn writing_day(&self) -> i64 {
        clock::writing_day((self.clock)(), self.day_ends)
    }
    pub fn today(&self) -> usize {
        let day = self.writing_day();
        let day = self
            .book
            .as_ref()
            .and_then(|open| open.tally.days.get(&day));
        day.map_or(0, |day| {
            let credit = if day.unit == self.unit {
                day.credit()
            } else {
                progress::convert(day.credit(), self.words_in(day.unit), self.words())
            };
            credit as usize
        })
    }
    // Today keeps its share of the story when it was noted in the other unit. That
    // is written with the next change of the day.
    pub fn fit_today(&mut self) {
        let (day, unit) = (self.writing_day(), self.unit);
        let other = |open: &OpenBook| {
            let known = open.tally.days.get(&day);
            known.is_some_and(|known| known.unit != unit)
        };
        if !self.book.as_ref().is_some_and(other) {
            return;
        }
        let (credit, end) = (self.today() as i64, self.words() as i64);
        let start = end - credit;
        if let Some(open) = &mut self.book {
            open.tally.days.insert(day, Day { start, end, unit });
        }
    }
    // Counts everything again in another unit. Nothing is written here.
    pub fn recount(&mut self, unit: Unit) {
        if unit == self.unit {
            return;
        }
        self.unit = unit;
        self.sprint_target = self.usual_goals()[0];
        self.editor.set_unit(unit);
        if let Some(open) = &mut self.book {
            open.book.set_unit(unit);
            for editor in open.visited.values_mut() {
                editor.set_unit(unit);
            }
            // These hold numbers in the old unit.
            (open.tally.cut, open.tally.edit, open.tally.sprint) = (None, None, None);
        }
        let total = self.words();
        if let Some(open) = &mut self.book {
            open.tally.total = total;
        }
        self.fit_today();
    }
    // The writer asked for the other unit, so today is saved in it.
    pub fn keep_recount(&mut self) {
        let day = self.writing_day();
        let Some(open) = &mut self.book else {
            return;
        };
        if open.tally.days.contains_key(&day) {
            open.tally.unsaved.insert(day);
        }
        // The day never says more than the chapters do.
        if self.dirty {
            self.save_book();
        } else {
            self.keep_days();
        }
    }
    // Whether the book has words on days that are over, in today's unit.
    pub fn has_past(&self) -> bool {
        let (today, unit) = (self.writing_day(), self.unit);
        let open = self.book.as_ref();
        let mut past = open
            .into_iter()
            .flat_map(|open| open.tally.days.range(..today));
        past.any(|(_, day)| day.unit == unit && day.credit() > 0)
    }
    // Brings the day up to the story's count now, and tells what that earned.
    // Every place where the count can change calls this, so there is only ever
    // one kind of change to tell.
    pub fn count(&mut self, change: Change) -> Gain {
        self.count_to(self.words(), change)
    }
    // The same when the story is about to have this count.
    pub fn count_to(&mut self, after: usize, change: Change) -> Gain {
        self.fit_today();
        let day = self.writing_day();
        let Some(open) = &mut self.book else {
            return Gain::default();
        };
        let tally = &mut open.tally;
        let before = std::mem::replace(&mut tally.total, after);
        let known = tally.days.get(&day).copied();
        if before == after || change == Change::Elsewhere && known.is_none() {
            return Gain::default();
        }
        let (now, gained) = progress::turn(known, before, after, change, self.unit);
        tally.days.insert(day, now);
        if change != Change::Elsewhere {
            tally.unsaved.insert(day);
        }
        let sprint = tally.sprint.as_mut();
        let sprint = sprint.and_then(|sprint| sprint.count(before, after, change));
        self.finish_sprint();
        Gain {
            day: (gained != 0).then_some((day, gained)),
            sprint,
        }
    }
    // Writes the days into the book. Those that cannot be written wait for the
    // next time, and never stop a chapter from being saved.
    pub fn keep_days(&mut self) {
        let total = self.words();
        let Some(open) = &mut self.book else {
            return;
        };
        while let Some(day) = open.tally.unsaved.first().copied() {
            if let Some(known) = open.tally.days.get_mut(&day) {
                match open.book.keep_day(day, *known, total) {
                    Ok(kept) => *known = kept,
                    Err(_) => return,
                }
            }
            open.tally.unsaved.remove(&day);
        }
    }
    // How an edit will count, once it is made.
    pub fn expect_edit(&mut self, action: &Action, moved: bool) {
        let day = self.writing_day();
        let Some(open) = &mut self.book else {
            return;
        };
        open.tally.edit = match action {
            Action::Edit(Edit::Paste(text)) => {
                let cut = open.tally.cut.as_ref().filter(|cut| cut.key == key(text));
                Some(match cut {
                    // After the day ends it earns nothing for a day.
                    Some(cut) => Change::Returned {
                        day: if cut.day == day { cut.lost } else { 0 },
                        sprint: open.tally.in_sprint(cut.sprint),
                    },
                    None if moved => Change::Returned { day: 0, sprint: 0 },
                    None => Change::Pasted(progress::count(text, self.unit)),
                })
            }
            _ => None,
        };
    }
    // The edit was made.
    pub fn count_edit(&mut self) -> Gain {
        let Some(open) = &mut self.book else {
            return Gain::default();
        };
        let tally = &mut open.tally;
        let change = tally.edit.take().unwrap_or(Change::Typed);
        if matches!(change, Change::Returned { .. }) {
            tally.cut = None;
        }
        self.count(change)
    }
    pub fn standing(&self) -> Standing {
        let open = self.book.as_ref();
        let sprint = open.and_then(|open| open.tally.sprint.as_ref());
        Standing {
            today: self.today(),
            sprint: sprint.map(|sprint| (sprint.id, sprint.written)),
        }
    }
    // Words were cut when today and the sprint stood at `had`.
    pub fn note_cut(&mut self, text: &str, had: Standing) {
        let (day, now) = (self.writing_day(), self.standing());
        if let Some(open) = &mut self.book {
            let (key, lost) = (key(text), had.today.saturating_sub(now.today) as i64);
            let sprint = had.sprint.zip(now.sprint);
            let sprint = sprint.map(|((id, had), (_, now))| (id, had - now));
            open.tally.cut = (!key.is_empty()).then_some(Cut {
                key,
                day,
                lost,
                sprint,
            });
        }
    }
    // An undone or redone step gives its credit back, on the day that it was earned.
    pub fn count_step(&mut self, step: &history::Step, back: bool) {
        self.count_step_to(step, back, self.words());
    }
    pub fn count_step_to(&mut self, step: &history::Step, back: bool, after: usize) {
        let day = self.writing_day();
        let earned = step.credit.iter().find(|(earned, _)| *earned == day);
        let earned = earned.map_or(0, |(_, credit)| *credit);
        let open = self.book.as_ref();
        // Its number says nothing in another unit, so its length now is taken.
        let changed = open.map_or(0, |open| after as i64 - open.tally.total as i64);
        let change = Change::Returned {
            day: if step.unit == self.unit || earned == 0 {
                earned
            } else {
                changed
            },
            sprint: open.map_or(0, |open| open.tally.in_sprint(step.sprint)),
        };
        self.count_to(after, change);
        if let Some(open) = self.book.as_mut().filter(|_| back) {
            // What was cut may be on the page again.
            if open.tally.cut.is_some()
                && let Some(copy) = &mut self.carried
            {
                copy.cut_from_story = false;
            }
            open.tally.cut = None;
        }
    }
}
#[cfg(test)]
#[path = "today_tests.rs"]
mod tests;
