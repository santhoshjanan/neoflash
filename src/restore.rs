// Bringing back a chapter, or the whole book, as a snapshot has it.
use super::*;
use crate::stickies;
use chapters::ListEdit;
use history::{Caret, Step};
use markup::Chapter;
use notes::Page;
use serde_json::{Map, Value};
use snapshots::{Kind, Version};
use versions::{Act, when};

// What a restore changes. Everything is named by its chapter's ID.
#[derive(Debug, Default, PartialEq)]
pub struct Plan {
    // The book as it will be.
    pub to: Version,
    pub changing: Vec<String>,
    pub returning: Vec<String>,
    pub leaving: Vec<String>,
    // The chapters whose files get other words.
    pub files: Vec<String>,
    pub edits: Vec<ListEdit>,
    pub back: Vec<ListEdit>,
}
impl Plan {
    pub fn is_empty(&self) -> bool {
        self.files.is_empty() && self.edits.is_empty()
    }
}
fn stored<'a>(all: &'a Map<String, Value>, id: &str) -> &'a str {
    all.get(id).and_then(Value::as_str).unwrap_or_default()
}
fn kind<'a>(version: &'a Version, id: &str) -> &'a str {
    Some(stored(&version.kinds, id))
        .filter(|kind| !kind.is_empty())
        .unwrap_or("chapter")
}
fn give(from: &Map<String, Value>, to: &mut Map<String, Value>, id: &str) {
    match from.get(id) {
        Some(value) => drop(to.insert(id.into(), value.clone())),
        None => drop(to.remove(id)),
    }
}
// One chapter as it was, or all of them. Summaries stay as they are. Only a
// chapter that returns gets its own back, if it has no other.
pub fn plan(now: &Version, old: &Version, chapter: Option<&str>) -> Plan {
    let mut to = now.clone();
    let wanted = old.order.iter().filter(|id| match chapter {
        Some(only) => **id == only,
        None => true,
    });
    let mut plan = Plan::default();
    for id in wanted {
        let returns = !now.order.contains(id);
        give(&old.titles, &mut to.titles, id);
        // A chapter that is still there keeps its kind, as in NEO.
        if returns || chapter.is_none() {
            give(&old.kinds, &mut to.kinds, id);
        }
        if stored(&now.summaries, id).is_empty() {
            let had = stored(&old.summaries, id);
            if returns && !had.is_empty() {
                to.summaries.insert(id.clone(), had.into());
            }
        }
        // A Contents page is built, so its words are nobody's.
        let words = kind(&to, id) != "contents" && old.texts.get(id) != now.texts.get(id);
        if let Some(text) = old.texts.get(id).filter(|_| words) {
            to.texts.insert(id.clone(), text.clone());
            plan.files.push(id.clone());
        }
        let list = |v: &Version| (stored(&v.titles, id).to_owned(), kind(v, id).to_owned());
        if returns {
            plan.returning.push(id.clone());
        } else if words || list(now) != list(&to) {
            plan.changing.push(id.clone());
        }
    }
    if let Some(id) = chapter {
        if !plan.returning.is_empty() {
            // After the nearest chapter before it that is still there.
            let place = old.order.iter().position(|c| c == id).unwrap_or(0);
            let before = old.order[..place].iter().rev();
            let at = before.filter_map(|c| to.order.iter().position(|known| known == c));
            let at = at.map(|at| at + 1).next().unwrap_or(0);
            to.order.insert(at, id.into());
        }
    } else {
        let stays = |id: &&String| !old.order.contains(id);
        plan.leaving = now.order.iter().filter(stays).cloned().collect();
        to.order = old.order.clone();
    }
    plan.edits = edits(now, &to);
    plan.back = edits(&to, now);
    plan.to = to;
    plan
}
// The changes to the list that make one version into the other. New places are
// made before anything leaves, so the list is never empty on the way.
fn edits(from: &Version, to: &Version) -> Vec<ListEdit> {
    let mut all = Vec::new();
    let mut order = from.order.clone();
    let mut after: Option<&String> = None;
    for id in &to.order {
        let title = stored(&to.titles, id);
        let kind = kind(to, id);
        let place = |order: &[String], after: Option<&String>| {
            after.map_or(0, |after| {
                let at = order.iter().position(|c| c == after);
                at.map_or(order.len(), |at| at + 1)
            })
        };
        if from.order.contains(id) {
            // What is about to leave does not stand in between.
            let next = order[place(&order, after)..].iter();
            let next = next.clone().find(|c| to.order.contains(c));
            if next != Some(id) {
                order.retain(|c| c != id);
                order.insert(place(&order, after), id.clone());
                all.push(ListEdit::Move {
                    id: id.clone(),
                    after: after.cloned(),
                });
            }
            if stored(&from.titles, id) != title {
                all.push(ListEdit::Title {
                    id: id.clone(),
                    title: title.into(),
                });
            }
            if self::kind(from, id) != kind {
                all.push(ListEdit::Kind {
                    id: id.clone(),
                    kind: kind.into(),
                });
            }
        } else {
            order.insert(place(&order, after), id.clone());
            all.push(ListEdit::Insert {
                id: id.clone(),
                after: after.cloned(),
                kind: kind.into(),
                title: title.into(),
            });
        }
        let summary = stored(&to.summaries, id);
        if stored(&from.summaries, id) != summary {
            all.push(ListEdit::Note {
                id: id.clone(),
                text: summary.into(),
            });
        }
        after = Some(id);
    }
    let gone = from.order.iter().filter(|id| !to.order.contains(id));
    for id in gone {
        if !stored(&from.summaries, id).is_empty() && stored(&to.summaries, id).is_empty() {
            all.push(ListEdit::Note {
                id: id.clone(),
                text: String::new(),
            });
        }
        all.push(ListEdit::Remove { id: id.clone() });
    }
    all
}
// Some names, and how many more there are.
fn names(mut all: Vec<String>) -> String {
    const MOST: usize = 8;
    let more = all.len().saturating_sub(MOST);
    all.truncate(MOST);
    let all = all.join(", ");
    if more > 0 {
        format!("{all} and {more} more")
    } else {
        all
    }
}
impl App {
    // Asks before anything is restored: the open chapter, or the whole book.
    pub fn ask_restore(&mut self, whole: bool) {
        let may = |msg: &Msg| matches!(msg, Msg::Versions(Act::Restore(w)) if *w == whole);
        if !self.version_choices().iter().any(|(_, msg)| may(msg)) {
            return;
        }
        let Some((past, shown)) = self.past.as_ref().and_then(|p| Some((p, p.shown()?))) else {
            return;
        };
        let chapter = past.chapters.get(past.open).map(|old| old.id.clone());
        let chapter = chapter.filter(|_| !whole);
        self.ask = Some(Ask::Restore {
            name: when(shown.at, past.since),
            noted: self.noted(chapter.as_deref()),
            chapter,
            failed: None,
        });
        self.focus = Some(0);
    }
    // The chapters that would leave and have notes, or some that cannot be read.
    fn noted(&self, chapter: Option<&str>) -> Vec<String> {
        let plan = self.past.as_ref().and_then(|past| past.plan(chapter));
        let mut leaving = plan.map(|plan| plan.leaving).unwrap_or_default();
        leaving.retain(|id| {
            let page = self.book.as_ref().map(|open| open.book.notes_page(id));
            !matches!(page, None | Some(Ok(None)))
        });
        leaving
    }
    pub fn restore_lines(
        &self,
        name: &str,
        chapter: Option<&str>,
        noted: &[String],
    ) -> Vec<String> {
        let (Some(past), Some(open)) = (&self.past, &self.book) else {
            return Vec::new();
        };
        let Some(plan) = past.plan(chapter) else {
            return Vec::new();
        };
        let label = |version: &Version, ids: &[String]| {
            let all = open.book.headings(version).into_iter();
            let all = all.filter(|h| ids.contains(&h.id));
            names(all.map(|h| studio::label(&h.name, &h.title)).collect())
        };
        let mut lines = vec![format!("The book, {name}.")];
        let mut add = |says: &str, version: &Version, ids: &[String]| {
            if !ids.is_empty() {
                lines.push(format!("{says}: {}", label(version, ids)));
            }
        };
        add("Goes back", &plan.to, &plan.changing);
        add("Returns to the book", &plan.to, &plan.returning);
        add(
            "Leaves the book, because it was added later",
            past.now(),
            &plan.leaving,
        );
        add("Its notes go to Darlings", past.now(), noted);
        if plan.changing.len() + plan.returning.len() + plan.leaving.len() == 0 {
            lines.push("The chapters go back to their old order.".into());
        }
        let notes = if noted.is_empty() {
            "Notes"
        } else {
            "Other notes"
        };
        lines.push(format!(
            "{notes}, Outline summaries and Darlings stay as they are."
        ));
        lines.push("A snapshot of the book as it is now is taken first.".into());
        lines
    }
    pub fn restore(&mut self) {
        let Some(Ask::Restore { name, chapter, .. }) = self.ask.clone() else {
            return;
        };
        match self.try_restore(chapter.as_deref()) {
            Ok(()) => {
                self.past = None;
                self.enter_page();
                self.reveal = 2;
                self.say(format!("Restored from {name}. Ctrl+Z undoes it."));
            }
            Err(why) => {
                self.refused = None;
                self.ask = Some(Ask::Restore {
                    name,
                    noted: self.noted(chapter.as_deref()),
                    chapter,
                    failed: Some(why),
                });
                self.focus = Some(0);
            }
        }
    }
    fn try_restore(&mut self, chapter: Option<&str>) -> Result<(), String> {
        let nothing = |why: String| format!("Nothing was changed. {why}");
        if !self.ready_to_arrange() {
            let why = "The book changed in another program, or it cannot be saved.";
            return Err(nothing(why.into()));
        }
        let missing = || nothing("This version is not open.".into());
        let from = self.here();
        let open = self.book.as_mut().ok_or_else(missing)?;
        let old = self.past.as_ref().and_then(|past| past.then());
        let old = old.ok_or_else(missing)?;
        // The files are read again, so another program's words are seen.
        let now = open.book.version();
        let now = now.map_err(|error| nothing(error.to_string()))?;
        let plan = plan(&now, old, chapter);
        let names = open.book.headings(&plan.to);
        let mut chapters = Vec::new();
        for id in &plan.files {
            let parse = |version: &Version| version.texts.get(id).map(|html| Chapter::parse(html));
            let after = parse(&plan.to).flatten();
            let before = parse(&now).filter(|_| now.order.contains(id));
            if after.is_none() || before.as_ref().is_some_and(Option::is_none) {
                let name = names.iter().find(|h| h.id == *id);
                let name = name.map(|h| studio::label(&h.name, &h.title));
                let name = name.unwrap_or_default();
                let why = "holds something that NeoFlash cannot write without losing it.";
                return Err(nothing(format!("{name} {why}")));
            }
            chapters.push((id.clone(), before.flatten(), after));
        }
        for id in &plan.leaving {
            let before = now.texts.get(id).and_then(|html| Chapter::parse(html));
            chapters.push((id.clone(), before, None));
        }
        if let Err(error) = open.book.snapshot(Kind::Restore, (self.moment)()) {
            let why = "The safety snapshot could not be taken. Nothing was changed.";
            return Err(format!("{why} {error}"));
        }
        for id in &plan.returning {
            let html = plan.to.texts.get(id).map_or("", |html| html);
            let made = open.book.make_way(id, html);
            made.map_err(|error| nothing(error.to_string()))?;
        }
        // The restored chapter, or the page that was open if the book still has it.
        let page = Some(&from.id).filter(|id| plan.to.order.contains(id));
        let first = plan.files.iter().chain(&plan.to.order).next();
        let page = chapter.or(page.or(first).map(|id| &id[..]));
        let to = Caret {
            id: page.unwrap_or_default().into(),
            cursor: None,
        };
        let empty = now.order.is_empty();
        // A chapter that returns has its notes, which are nothing new to undo.
        let known = |id: &String| {
            let page = Page::Chapter(id.clone());
            let html = open.book.notes(&page).ok()?;
            Some((page, html.clone(), html))
        };
        // A flag may come back whose note is gone. It gets an empty one with the restore.
        // One that has moved to another chapter since gets a note of its own.
        let dir = open.dir.join(&open.folder);
        let mut stickies = Vec::new();
        if let Ok(all) = stickies::list(&dir) {
            let mut known: Vec<_> = all.iter().map(|note| note.id().to_owned()).collect();
            let staying = plan.to.order.iter().filter(|id| !plan.files.contains(id));
            let staying: Vec<_> = staying.filter_map(|id| now.texts.get(id)).collect();
            let at_time = u128::try_from((self.moment)()).unwrap_or_default();
            for (id, _, after) in &mut chapters {
                for flag in after.iter().flat_map(Chapter::flags).collect::<Vec<_>>() {
                    let mark = format!("data-sid=\"{flag}\"");
                    let mut own = flag.clone();
                    let mut words = "";
                    if staying.iter().any(|html| html.contains(&mark)) {
                        let renamed = after.as_ref().and_then(|chapter| {
                            own = crate::chapters::id("s", at_time, 3);
                            let marked = format!("data-sid=\"{own}\"");
                            Chapter::parse(&chapter.html().replacen(&mark, &marked, 1))
                        });
                        *after = renamed;
                        let note = all.iter().find(|note| note.id() == flag);
                        words = note.map_or("", |note| note.text());
                    }
                    if !known.contains(&own) {
                        let sticky = stickies::Sticky::new(&own, id).with_text(words);
                        let at = usize::MAX;
                        stickies.push(stickies::Edit::Put { at, sticky });
                        known.push(own);
                    }
                }
            }
        }
        let stickies_back = stickies.iter().map(|edit| match edit {
            stickies::Edit::Put { sticky, .. } => stickies::Edit::Drop {
                id: sticky.id().into(),
            },
            edit => edit.clone(),
        });
        let stickies_back = stickies_back.collect();
        let mut step = Step {
            notes: plan.returning.iter().filter_map(known).collect(),
            chapters,
            edits: plan.edits,
            back: plan.back,
            from,
            to,
            darlings: Vec::new(),
            darlings_back: Vec::new(),
            stickies,
            stickies_back,
            credit: Vec::new(),
            sprint: None,
            unit: self.unit,
        };
        if !self.settle_notes(&mut step, false) || !self.carry_out(&step) {
            let why = self.refused.take().unwrap_or_default();
            return Err(why.replacen("Not changed ·", "Nothing was changed.", 1));
        }
        // Nothing goes back to a book without any chapter.
        if empty {
            self.history.clear();
        } else {
            self.history.add(step);
        }
        Ok(())
    }
}
#[cfg(test)]
#[path = "restore_tests.rs"]
mod tests;
