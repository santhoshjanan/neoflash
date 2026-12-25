// How much was written.
// Rules follow reference/neo at d01b351, app/core.js and app/saving.js (MIT, Hugh Howey).
use crate::marks::BOUNDS;
use serde_json::{Value, json};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Unit {
    #[default]
    Words,
    Characters,
}
impl Unit {
    // As NEO stores it. Anything else is words.
    pub fn read(value: &Value) -> Self {
        if value == "chars" {
            Self::Characters
        } else {
            Self::Words
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Words => "words",
            Self::Characters => "chars",
        }
    }
    // The name for this many of them.
    pub fn name(self, number: u64) -> &'static str {
        match (self, number) {
            (Self::Words, 1) => "word",
            (Self::Words, _) => "words",
            (Self::Characters, 1) => "character",
            (Self::Characters, _) => "characters",
        }
    }
    // A paste of this size was written at another time or place.
    fn large(self) -> usize {
        match self {
            Self::Words => 100,
            Self::Characters => 400,
        }
    }
}
fn is_mark(c: char) -> bool {
    // Most letters come before the first mark, and need no search.
    c >= '\u{300}' && BOUNDS.partition_point(|bound| *bound <= u32::from(c)) % 2 == 1
}
// Space as JavaScript has it.
fn is_space(c: char) -> bool {
    c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}')
}
// Thai, Lao, Burmese and Khmer put no spaces between words.
fn is_unspaced(c: char) -> bool {
    matches!(c, '\u{e00}'..='\u{eff}' | '\u{1000}'..='\u{109f}' | '\u{1780}'..='\u{17ff}')
}
pub fn count(text: &str, unit: Unit) -> usize {
    match unit {
        // NEO parts these with a dictionary, so its number is another one.
        Unit::Words if text.chars().any(is_unspaced) => text.unicode_words().count(),
        // A word holds a letter or a digit, so a dash between spaces is none.
        Unit::Words => {
            let pieces = text.split(is_space);
            pieces.filter(|p| p.contains(char::is_alphanumeric)).count()
        }
        Unit::Characters => {
            let unseen = |c| matches!(c, '\u{200b}'..='\u{200d}' | '\u{2060}' | '\u{ad}');
            let seen = |c: &char| !is_space(*c) && !unseen(*c) && !is_mark(*c);
            text.chars().filter(seen).count()
        }
    }
}
// A writing day in a book, as NEO keeps it: the story's count when it was last
// seen, and that less the words written that day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Day {
    pub start: i64,
    pub end: i64,
    pub unit: Unit,
}
// What changed the story's count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Typed,
    // The paste's own count. A large one was written at another time or place.
    Pasted(usize),
    // Words that only come back, or go again, with the credit they had.
    Returned { day: i64, sprint: i64 },
    // Another program's words, or nobody's.
    Elsewhere,
}
impl Day {
    // None for anything that NEO would not have written.
    // A day without a note of its unit is in the plain one.
    pub fn read(value: &Value, plain: Unit) -> Option<Self> {
        // The largest whole number that JavaScript keeps.
        const MOST: i64 = 1 << 53;
        let number = |key: &str| value[key].as_i64().filter(|n| (-MOST..=MOST).contains(n));
        Some(Self {
            start: number("start")?,
            end: number("end")?,
            unit: match value["unit"].as_str() {
                Some("words" | "chars") => Unit::read(&value["unit"]),
                _ => plain,
            },
        })
    }
    pub fn write(self, plain: Unit) -> Value {
        let mut day = json!({ "start": self.start, "end": self.end });
        if self.unit != plain {
            day["unit"] = self.unit.key().into();
        }
        day
    }
    pub fn credit(self) -> i64 {
        (self.end - self.start).max(0)
    }
}
// What a change earned today, before any floor.
pub fn earned(before: usize, after: usize, change: Change, unit: Unit) -> i64 {
    match change {
        Change::Pasted(size) if size >= unit.large() => 0,
        Change::Typed | Change::Pasted(_) => after as i64 - before as i64,
        Change::Returned { day, .. } => day,
        Change::Elsewhere => 0,
    }
}
// The day after the story went from one count to another, and the credit that
// this gained or lost. A day never has less than none.
pub fn turn(
    day: Option<Day>,
    before: usize,
    after: usize,
    change: Change,
    unit: Unit,
) -> (Day, i64) {
    let had = day.map_or(0, Day::credit);
    let end = after as i64;
    let credit = (had + earned(before, after, change, unit)).max(0);
    let start = end - credit;
    (Day { start, end, unit }, credit - had)
}
// The same share of a story after it was counted again in another unit.
pub fn convert(credit: i64, from: usize, to: usize) -> i64 {
    if from == 0 {
        return 0;
    }
    let (from, to) = (from as i128, to as i128);
    let share = (2 * i128::from(credit) * to + from) / (2 * from);
    share.try_into().unwrap_or(i64::MAX)
}
#[cfg(test)]
#[path = "progress_tests.rs"]
mod tests;
