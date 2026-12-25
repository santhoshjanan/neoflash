// Writing sprints: a target for now, in the book on the page. Never in a file.
use super::*;
use goals::{figure, target};
use progress::{Change, Unit};
use unicode_segmentation::UnicodeSegmentation;

pub const LEAST: u64 = 50;
// How long a message stays in place of the counter.
const SAID: Duration = Duration::from_secs(6);
// A longer title would push the rest of the line away.
const TITLE: usize = 28;

#[derive(Clone, Debug)]
pub struct Sprint {
    pub id: u32,
    pub target: u64,
    pub unit: Unit,
    pub written: i64,
    pub started: Instant,
}
impl Sprint {
    // The same rules as for a day, with a floor of its own.
    pub fn count(&mut self, before: usize, after: usize, change: Change) -> Option<(u32, i64)> {
        let had = self.written;
        let more = match change {
            Change::Returned { sprint, .. } => sprint,
            _ => progress::earned(before, after, change, self.unit),
        };
        self.written = (had + more).max(0);
        (self.written != had).then_some((self.id, self.written - had))
    }
    pub fn reached(&self) -> bool {
        self.written as u64 >= self.target
    }
    fn result(&self, now: Instant) -> String {
        let spent = now.saturating_duration_since(self.started);
        format!(
            "{} in {}.",
            chart::amount(self.written as u64, self.unit),
            time(spent)
        )
    }
    fn left(&self, title: &str, now: Instant) -> String {
        let mut letters = title.graphemes(true);
        let mut title: String = letters.by_ref().take(TITLE).collect();
        if letters.next().is_some() {
            title.truncate(title.trim_end().len());
            title.push('…');
        }
        format!("Your sprint in {title} ended: {}", self.result(now))
    }
}
fn time(spent: Duration) -> String {
    match (spent.as_secs() + 30) / 60 {
        0 => "less than a minute".into(),
        minutes => format!("{minutes} min"),
    }
}
impl App {
    pub fn sprint(&self) -> Option<&Sprint> {
        self.book.as_ref()?.tally.sprint.as_ref()
    }
    // How far the sprint is, for the Goals window.
    pub fn sprint_line(&self, sprint: &Sprint) -> String {
        let spent = (self.instant)().saturating_duration_since(sprint.started);
        let (written, target) = (figure(sprint.written as u64), figure(sprint.target));
        let unit = sprint.unit.name(2);
        format!("{written} / {target} {unit} · {}", time(spent))
    }
    // A target that is too small is said, and the window stays open.
    pub fn start_sprint(&mut self) {
        let Some(Ask::Goals { typed, small, .. }) = &mut self.ask else {
            return;
        };
        let Some(target) = target(&typed[2]).filter(|target| *target >= LEAST) else {
            *small = true;
            return;
        };
        if let Some(open) = &mut self.book {
            self.sprints += 1;
            self.sprint_target = target;
            open.tally.sprint = Some(Sprint {
                id: self.sprints,
                target,
                unit: self.unit,
                written: 0,
                started: (self.instant)(),
            });
        }
        self.stay();
    }
    fn take_sprint(&mut self) -> Option<Sprint> {
        self.book.as_mut()?.tally.sprint.take()
    }
    pub fn end_sprint(&mut self) {
        if let Some(sprint) = self.take_sprint() {
            let result = sprint.result((self.instant)());
            self.say(format!("Sprint ended: {result}"));
        }
        if matches!(self.ask, Some(Ask::Goals { .. })) {
            self.stay();
        }
    }
    // The sprint ends by itself, once, when the target is reached.
    pub fn finish_sprint(&mut self) {
        if self.sprint().is_some_and(Sprint::reached)
            && let Some(sprint) = self.take_sprint()
        {
            let result = sprint.result((self.instant)());
            self.say(format!("Sprint finished: {result}"));
        }
    }
    // Another book, a text file or the Bookshelf comes in place of this book.
    pub fn leave_sprint(&mut self) {
        if let Some(sprint) = self.take_sprint()
            && let Some(open) = &self.book
        {
            let said = sprint.left(&open.book.title, (self.instant)());
            self.say(said);
        }
    }

    pub fn say(&mut self, words: String) {
        self.said = Some(words);
        self.said_until = Some((self.instant)() + SAID);
    }
    pub fn unsay(&mut self) {
        self.saying = false;
        // An older timer does not end a newer message.
        if self.said_until.is_none_or(|end| (self.instant)() >= end) {
            (self.said, self.said_until) = (None, None);
        }
    }
    // One sleeping timer while there is a message, and none otherwise.
    pub fn quiet_soon(&mut self) -> Task<Msg> {
        match self.said_until.filter(|_| !self.saying) {
            Some(end) => {
                self.saying = true;
                let rest = end.saturating_duration_since((self.instant)());
                sleep(rest, Msg::Unsaid)
            }
            None => Task::none(),
        }
    }
}
#[cfg(test)]
#[path = "sprint_tests.rs"]
mod tests;
