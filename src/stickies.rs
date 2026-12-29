// Sticky notes, "come back to this", in NEO's own file, so that both programs read them.
// Rules follow reference/neo at d01b351, app/footnotes.js (MIT, Hugh Howey).
//
// stickies.json is a list with the oldest first. Each note belongs to the flag in the text
// that has its id.
use crate::{chapters::Watch, sidecar};
use serde_json::{Value, json};
use std::{collections::HashSet, io, path::Path};

const LIST: &str = "stickies.json";
const UNREAD: &str = "Sticky notes cannot be read.";

#[derive(Clone, Debug, PartialEq)]
pub struct Sticky(Value);

#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    // Takes the place of the note with its id, or goes in at this place.
    Put { at: usize, sticky: Sticky },
    Drop { id: String },
}
// What makes the notes agree with the flags on the pages.
#[derive(Debug, Default, PartialEq)]
pub struct Paired {
    pub edits: Vec<Edit>,
    // The flags that need another id: the chapter, which of its flags, and the id.
    pub flags: Vec<(String, usize, String)>,
}
impl Sticky {
    pub fn new(id: &str, chapter: &str) -> Self {
        Self(json!({ "id": id, "chapterId": chapter, "text": "", "resolved": false }))
    }
    fn words(&self, key: &str) -> Option<&str> {
        self.0[key].as_str()
    }
    pub fn id(&self) -> &str {
        self.words("id").unwrap_or_default()
    }
    pub fn chapter(&self) -> Option<&str> {
        self.words("chapterId")
    }
    pub fn text(&self) -> &str {
        self.words("text").unwrap_or_default()
    }
    pub fn with_text(mut self, text: &str) -> Self {
        self.0["text"] = text.into();
        self
    }
    pub fn with_chapter(mut self, chapter: &str) -> Self {
        self.0["chapterId"] = chapter.into();
        self
    }
    pub fn resolved(&self) -> bool {
        self.0["resolved"] == true
    }
}
fn all(book: &Path) -> io::Result<Vec<Value>> {
    sidecar::read(book, LIST, UNREAD)
}
pub fn list(book: &Path) -> io::Result<Vec<Sticky>> {
    let known = all(book)?.into_iter().filter(Value::is_object);
    Ok(known.map(Sticky).collect())
}
// Makes these changes in the file as it is now, and answers with those that undo them.
pub fn change(book: &Path, edits: &[Edit], at: Watch<'_>) -> io::Result<Vec<Edit>> {
    let mut all = all(book)?;
    let undo = make(&mut all, edits);
    if !undo.is_empty() {
        sidecar::write(book, LIST, &all, at)?;
    }
    Ok(undo)
}
// A step that is undone or made again moves notes, and leaves the words that they have
// now.
pub fn as_now(book: &Path, edits: &[Edit]) -> io::Result<Vec<Edit>> {
    let now = list(book)?;
    let keep = |edit: &Edit| match edit {
        Edit::Put { at, sticky } => {
            let known = now.iter().find(|known| known.id() == sticky.id());
            let moved = known.map(|known| match sticky.chapter() {
                Some(chapter) => known.clone().with_chapter(chapter),
                None => known.clone(),
            });
            let sticky = moved.unwrap_or_else(|| sticky.clone());
            Edit::Put { at: *at, sticky }
        }
        edit => edit.clone(),
    };
    Ok(edits.iter().map(keep).collect())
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
            Edit::Put { at, sticky } => match place(sticky.id()) {
                Some(at) => {
                    if all[at] != sticky.0 {
                        let old = std::mem::replace(&mut all[at], sticky.0.clone());
                        let sticky = Sticky(old);
                        undo.push(Edit::Put { at, sticky });
                    }
                }
                None => {
                    all.insert((*at).min(all.len()), sticky.0.clone());
                    let id = sticky.id().into();
                    undo.push(Edit::Drop { id });
                }
            },
            Edit::Drop { id } => {
                if let Some(at) = place(id) {
                    let sticky = Sticky(all.remove(at));
                    undo.push(Edit::Put { at, sticky });
                }
            }
        }
    }
    undo.reverse();
    undo
}
// NEO's reconcileMarks: a copied flag gets a note of its own with the same words, a flag
// that moved takes its note along, and a flag without a note gets an empty one. A note
// without a flag stays.
#[cfg_attr(not(test), allow(dead_code))]
pub fn pair(
    all: &[Sticky],
    pages: &[(String, Vec<String>)],
    fresh: &mut dyn FnMut() -> String,
) -> Paired {
    let mut paired = Paired::default();
    let mut seen = HashSet::new();
    let mut new = 0;
    for (chapter, flags) in pages {
        for (i, id) in flags.iter().enumerate().filter(|(_, id)| !id.is_empty()) {
            let known = all.iter().position(|sticky| sticky.id() == id);
            let (at, sticky) = if !seen.insert(id.clone()) {
                let copy = fresh();
                let mut sticky = Sticky::new(&copy, chapter);
                let words = known.map(|at| all[at].text());
                sticky.0["text"] = words.unwrap_or_default().into();
                paired.flags.push((chapter.clone(), i, copy.clone()));
                seen.insert(copy);
                new += 1;
                (all.len() + new - 1, sticky)
            } else if let Some(at) = known {
                if all[at].chapter() == Some(chapter) {
                    continue;
                }
                let mut sticky = all[at].clone();
                sticky.0["chapterId"] = chapter.as_str().into();
                (at, sticky)
            } else {
                new += 1;
                (all.len() + new - 1, Sticky::new(id, chapter))
            };
            paired.edits.push(Edit::Put { at, sticky });
        }
    }
    paired
}
#[cfg(test)]
#[path = "stickies_tests.rs"]
mod tests;
