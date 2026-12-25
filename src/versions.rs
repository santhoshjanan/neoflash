// Earlier versions of the book on the page: taking them, and going back to them.
use super::*;
use snapshots::{Kind, Snapshot, Taken};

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
fn changes(chapters: usize) -> String {
    match chapters {
        0 => "no chapters changed".into(),
        1 => "1 chapter changed".into(),
        many => format!("{many} chapters changed"),
    }
}
#[cfg(test)]
#[path = "versions_tests.rs"]
mod tests;
