// The passages a writer has set aside, in NEO's own file, so that both programs read them.
// Rules follow reference/neo at d01b351, app/tabs.js and app/cards.js (MIT, Hugh Howey).
//
// darlings.json is a list with the newest first. It is read again before every change, and
// what NeoFlash does not know in it stays as it is.
use crate::{
    chapters::{self, Watch},
    clock,
    markup::{Chapter, Passage, Place},
    progress::Unit,
    sidecar,
    snapshots::{from_iso, iso},
};
use serde_json::{Value, json};
use std::{io, path::Path};

// Its tests read NEO's odd endings and write the file by hand.
#[cfg(test)]
use crate::sidecar::parse;
#[cfg(test)]
use std::fs;

const LIST: &str = "darlings.json";
// How much of a removed chapter's text NEO keeps beside its HTML, in UTF-16 units.
const SHORT: usize = 2000;
// How NEO names the notes of a chapter that was removed.
const NOTES: &str = "notes for ";
// And a footnote.
const FOOTNOTE: &str = "Footnote";

#[derive(Clone, Debug, PartialEq)]
pub struct Darling(Value);

#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    // At this place in the file, where 0 is the newest.
    Add { at: usize, darling: Darling },
    Drop { id: String },
}
// What the writer asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    // The selected passage leaves the page.
    Move,
    Open,
    Close,
    Show(usize),
    // One of the chapters that a passage can go to.
    Chapter(usize),
    // To the next part of the window, or back.
    Turn(bool),
    // To the next row, place or button, or back.
    Step(bool),
    Scroll(bool),
    Copy,
    // The button with the ring.
    Press,
    Restore,
    // Here, where the passage is shown.
    Place,
    Cancel,
    // Asks before the chosen one is deleted, and the answer.
    Forever,
    Sure,
    // Undo or redo of a deletion.
    Travel(bool),
}
// Where a passage belongs in a chapter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Home {
    Sure(Place),
    // Why it is not certain, and the places that are likely.
    Unsure { why: &'static str, at: Vec<Place> },
}

impl Darling {
    // Around is None when a whole chapter was removed.
    pub fn new(
        passage: &Passage,
        chapter: Option<&str>,
        label: &str,
        around: Option<(String, String)>,
        at: i64,
    ) -> Self {
        let (before, after) = around.unzip();
        let millis = u128::try_from(at).unwrap_or_default();
        Self(json!({
            "id": chapters::id("d", millis, 3),
            "html": passage.html,
            "text": passage.text,
            "chapterId": chapter,
            "chapterLabel": label,
            "anchorPrefix": before,
            "anchorSuffix": after,
            "date": iso(at),
            // NEO keeps this and does not use it.
            "neoflash": {
                "joins": passage.joins,
                "gap": passage.gap,
                "line": passage.line,
            },
        }))
    }
    // The notes of a chapter that leaves.
    pub fn of_notes(chapter: &str, html: &str, at: i64) -> Self {
        let passage = Passage {
            html: html.into(),
            text: shortened(chapters::said(html).trim()).into(),
            ..Passage::default()
        };
        Self::new(&passage, None, &format!("{NOTES}{chapter}"), None, at)
    }
    // The words of a footnote that left the page, as NEO keeps them.
    pub fn of_footnote(words: &str, chapter: &str, at: i64) -> Self {
        let millis = u128::try_from(at).unwrap_or_default();
        Self(json!({
            "id": chapters::id("d", millis, 3),
            "html": paragraph(words),
            "text": shortened(words),
            "chapterId": chapter,
            "chapterLabel": FOOTNOTE,
            "date": iso(at),
        }))
    }
    // A passage always has a note of NeoFlash about it, or NEO's words around it.
    pub fn is_footnote(&self) -> bool {
        self.label() == FOOTNOTE && self.0["anchorPrefix"].is_null()
    }
    pub fn is_notes(&self) -> bool {
        self.chapter().is_none() && self.label().starts_with(NOTES)
    }
    // How much of a writing day went with it.
    pub fn took(&mut self, day: i64, words: i64, unit: Unit) {
        self.0["neoflash"]["taken"] = json!({ clock::name(day): words });
        self.0["neoflash"]["unit"] = unit.key().into();
    }
    // The same, for the day that it is given back to.
    pub fn taken(&self) -> (Vec<(i64, i64)>, Unit) {
        let known = &self.0["neoflash"];
        let days = known["taken"].as_object().into_iter().flatten();
        let days = days.filter_map(|(day, words)| Some((clock::day(day)?, words.as_i64()?)));
        (days.collect(), Unit::read(&known["unit"]))
    }
    fn words(&self, key: &str) -> Option<&str> {
        self.0[key].as_str()
    }
    pub fn id(&self) -> &str {
        self.words("id").unwrap_or_default()
    }
    pub fn html(&self) -> Option<&str> {
        self.words("html").filter(|html| !html.is_empty())
    }
    pub fn text(&self) -> &str {
        self.words("text").unwrap_or_default()
    }
    // The first line for a list. One with nothing but marks shows them.
    pub fn opening(&self) -> String {
        // What NEO writes for a footnote alone cannot be seen.
        let words = |c: char| !c.is_whitespace() && c != '\u{200b}';
        let first = self.text().lines().find(|line| line.contains(words));
        if let Some(first) = first {
            return first.trim().into();
        }
        let page = Chapter::parse(self.html().unwrap_or_default());
        page.map(|page| page.opening()).unwrap_or_default()
    }
    // All of its words. NEO shortens the text of a chapter that was removed.
    pub fn whole(&self) -> String {
        let text = self.text();
        let html = self
            .html()
            .filter(|_| text.encode_utf16().count() + 1 >= SHORT);
        html.map_or_else(|| text.to_owned(), chapters::said)
    }
    pub fn chapter(&self) -> Option<&str> {
        self.words("chapterId")
    }
    pub fn label(&self) -> &str {
        self.words("chapterLabel").unwrap_or_default()
    }
    pub fn date(&self) -> Option<i64> {
        from_iso(self.words("date")?)
    }
    // As it goes back into a chapter. What NEO wrote goes back by NEO's rules: paragraphs
    // stay whole, and anything else goes into the line it came from.
    pub fn passage(&self) -> Passage {
        let text = self.text();
        let html = self.html().map_or_else(|| paragraphs(text), str::to_owned);
        let known = &self.0["neoflash"];
        let whole = html.to_ascii_lowercase().contains("<p");
        let join = |i: usize| known["joins"][i].as_bool().unwrap_or(!whole);
        Passage {
            joins: [join(0), join(1)],
            gap: known["gap"].as_u64().unwrap_or(0) as usize,
            line: known["line"] == true,
            text: text.to_owned(),
            html,
        }
    }
}
// The start of a text, as long as NEO keeps it, without half a letter.
pub fn shortened(text: &str) -> &str {
    let mut units = 0;
    let end = text.char_indices().find(|(_, c)| {
        units += c.len_utf16();
        units > SHORT
    });
    &text[..end.map_or(text.len(), |(at, _)| at)]
}
fn escaped(text: &str) -> String {
    let text = text.replace('&', "&amp;").replace('<', "&lt;");
    text.replace('>', "&gt;")
}
pub fn paragraph(line: &str) -> String {
    format!("<p>{}</p>", escaped(line))
}
fn paragraphs(text: &str) -> String {
    let text = escaped(text);
    if !text.contains('\n') {
        return text;
    }
    let lines = text.split('\n').filter(|line| !line.is_empty());
    lines.map(|line| format!("<p>{line}</p>")).collect()
}

// Everything in the file. No file is an empty list.
fn all(book: &Path) -> io::Result<Vec<Value>> {
    sidecar::read(book, LIST, "Darlings cannot be read.")
}
pub fn list(book: &Path) -> io::Result<Vec<Darling>> {
    let known = all(book)?.into_iter().filter(Value::is_object);
    Ok(known.map(Darling).collect())
}
// Makes these changes in the file as it is now, and answers with those that undo them.
// What is there already is not added again.
pub fn change(book: &Path, edits: &[Edit], at: Watch<'_>) -> io::Result<Vec<Edit>> {
    let mut all = all(book)?;
    let undo = make(&mut all, edits);
    if !undo.is_empty() {
        sidecar::write(book, LIST, &all, at)?;
    }
    Ok(undo)
}
// What would undo these changes. Nothing is written.
pub fn undo(book: &Path, edits: &[Edit]) -> io::Result<Vec<Edit>> {
    Ok(make(&mut all(book)?, edits))
}
fn make(all: &mut Vec<Value>, edits: &[Edit]) -> Vec<Edit> {
    let mut undo = Vec::new();
    for edit in edits {
        let place = |id: &str| all.iter().position(|entry| entry["id"] == id);
        match edit {
            Edit::Add { at, darling } => {
                if place(darling.id()).is_none() {
                    all.insert((*at).min(all.len()), darling.0.clone());
                    undo.push(Edit::Drop {
                        id: darling.id().into(),
                    });
                }
            }
            Edit::Drop { id } => {
                if let Some(at) = place(id) {
                    let darling = Darling(all.remove(at));
                    undo.push(Edit::Add { at, darling });
                }
            }
        }
    }
    undo.reverse();
    undo
}

// Only one exact match of the words around it is a certain place. NEO takes the first.
pub fn home(chapter: Option<&Chapter>, darling: &Darling) -> Home {
    let unsure = |why, at| Home::Unsure { why, at };
    let Some(chapter) = chapter else {
        return unsure("Its chapter is no longer in the book.", Vec::new());
    };
    let before = darling.words("anchorPrefix").unwrap_or_default();
    let after = darling.words("anchorSuffix").unwrap_or_default();
    if before.is_empty() && after.is_empty() {
        return if chapter.is_empty() {
            Home::Sure((0, 0))
        } else {
            unsure("Its chapter has new writing.", Vec::new())
        };
    }
    let gap = darling.passage().gap;
    let places = |words: &str, middle: usize| -> Vec<_> {
        let found = chapter.finds(words).into_iter();
        found.map(|at| chapter.spot(at + middle, gap)).collect()
    };
    let exact = places(&format!("{before}{after}"), before.len());
    if let [at] = exact[..] {
        return Home::Sure(at);
    }
    if !exact.is_empty() {
        return unsure("The wording around it appears more than once.", exact);
    }
    let mut near = places(before, before.len());
    near.extend(places(after, 0));
    near.sort_unstable();
    near.dedup();
    unsure("The wording around it has changed.", near)
}
#[cfg(test)]
#[path = "darlings_tests.rs"]
mod tests;
