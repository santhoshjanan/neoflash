// The outline of a book: a line for each chapter, and lettered lines for its sections.
// NEO's rules are reference/neo at d01b351, app/tabs.js (MIT, Hugh Howey).
use super::*;
use chapters::{ListEdit, Obstacle};
use history::{Caret, Step};
use markup::Chapter;
use serde_json::{Value, json};

// A line: a chapter, and the section for a section's line.
pub type At = (String, Option<String>);
pub struct Line {
    pub chapter: String,
    pub section: Option<String>,
    // A part stands over its chapters and cannot be changed here.
    pub part: bool,
    pub label: String,
    pub text: String,
}
type Pages = Vec<(String, Option<Chapter>, Option<Chapter>)>;

fn words(section: &Value, key: &str) -> String {
    section[key].as_str().unwrap_or_default().into()
}
fn notes(sections: &[Value]) -> Vec<(String, String)> {
    let note = |s| (words(s, "id"), words(s, "text"));
    sections.iter().map(note).collect()
}
fn found(sections: &[Value], id: &str) -> Option<usize> {
    sections.iter().position(|s| s["id"] == id)
}
// NEO's letters for sections.
fn letter(i: usize) -> String {
    char::from(b'A' + (i % 26) as u8).into()
}

impl App {
    pub fn outline_lines(&self) -> Vec<Line> {
        let Some(open) = &self.book else {
            return Vec::new();
        };
        let mut lines = Vec::new();
        let mut number = 0;
        for entry in &open.book.entries {
            let id = &entry.id;
            let part = entry.kind == "Part";
            if !part && !entry.story {
                continue;
            }
            let line = |section, label, text| Line {
                chapter: id.clone(),
                section,
                part,
                label,
                text,
            };
            if part {
                lines.push(line(None, String::new(), entry.label()));
                continue;
            }
            let label = if entry.kind == "Chapter" {
                number += 1;
                number.to_string()
            } else {
                entry.label()
            };
            lines.push(line(None, label, open.book.summary(id).into()));
            for (i, section) in open.book.sections(id).iter().enumerate() {
                let own = Some(words(section, "id"));
                lines.push(line(own, letter(i), words(section, "text")));
            }
        }
        lines
    }
    // The entry of the story before this one.
    fn story_before(&self, id: &str) -> Option<String> {
        let entries = &self.book.as_ref()?.book.entries;
        let above = entries.iter().take_while(|e| e.id != id);
        above.filter(|e| e.story).last().map(|e| e.id.clone())
    }
    // The page of a chapter with these sections' gray lines, when that changes it.
    fn gray(
        &mut self,
        id: &str,
        sections: &[Value],
    ) -> Option<(String, Option<Chapter>, Option<Chapter>)> {
        let before = self.fetch(id).ok()?;
        let after = before.with_notes(&notes(sections))?;
        (after != before).then(|| (id.to_owned(), Some(before), Some(after)))
    }
    // Makes one change to the outline, undone as one step.
    fn outline_step(&mut self, pages: Pages, edits: Vec<ListEdit>) -> bool {
        let Some(open) = &self.book else {
            return false;
        };
        let back = edits.iter().rev().filter_map(|e| open.book.inverse(e));
        let back: Vec<_> = back.collect();
        let here = Caret {
            id: open.current.clone(),
            cursor: None,
        };
        // When the page's chapter leaves the book, the one above takes its place.
        let leaves = |e: &ListEdit| matches!(e, ListEdit::Remove { id } if *id == here.id);
        let to = if edits.iter().any(leaves) {
            Caret {
                id: self.story_before(&here.id).unwrap_or_default(),
                cursor: None,
            }
        } else {
            here.clone()
        };
        let step = Step {
            chapters: pages,
            edits,
            back,
            from: here,
            to,
        };
        let done = self.apply_step(&step);
        if done {
            self.history.add(step);
        }
        done
    }
    // Saves a line's words. False when they could not be saved.
    pub fn write_line(&mut self, at: &At, text: &str) -> bool {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if !self.ready_to_arrange() {
            return false;
        }
        let (id, section) = at;
        let Some(open) = &self.book else {
            return false;
        };
        let Some(section) = section else {
            if open.book.summary(id) == text {
                return true;
            }
            let edit = ListEdit::Note {
                id: id.clone(),
                text,
            };
            return self.outline_step(Vec::new(), vec![edit]);
        };
        let mut list = open.book.sections(id);
        let Some(i) = found(&list, section) else {
            return false;
        };
        if words(&list[i], "text") == text {
            return true;
        }
        list[i]["text"] = text.into();
        let pages = self.gray(id, &list).into_iter().collect();
        let edit = ListEdit::Sections {
            id: id.clone(),
            list,
        };
        self.outline_step(pages, vec![edit])
    }
    // A new chapter with these notes, after another one or first.
    fn new_chapter(
        &mut self,
        after: Option<String>,
        summary: String,
        sections: Vec<Value>,
    ) -> Option<(String, Pages, Vec<ListEdit>)> {
        let open = self.book.as_ref()?;
        let new = open.book.fresh_id();
        let page = Chapter::blank(open.book.alignment(after.as_deref()));
        let page = page.with_notes(&notes(&sections))?;
        let mut edits = vec![ListEdit::Insert {
            id: new.clone(),
            after,
            kind: "chapter".into(),
            title: String::new(),
        }];
        if !summary.is_empty() {
            let id = new.clone();
            edits.push(ListEdit::Note { id, text: summary });
        }
        if !sections.is_empty() {
            let (id, list) = (new.clone(), sections);
            edits.push(ListEdit::Sections { id, list });
        }
        Some((new.clone(), vec![(new, None, Some(page))], edits))
    }
    // Enter: a new chapter below, or above from the start of a chapter's line with words.
    pub fn enter_line(&mut self, at: &At, above: bool) -> Option<At> {
        if !self.ready_to_arrange() {
            return None;
        }
        let (id, section) = at;
        let after = if above && section.is_none() {
            self.book.as_ref()?.book.above(id)
        } else {
            Some(id.clone())
        };
        let (new, pages, edits) = self.new_chapter(after, String::new(), Vec::new())?;
        self.outline_step(pages, edits).then_some((new, None))
    }
    // Tab: a section below this one, or an empty chapter folded into the one above.
    pub fn tab_line(&mut self, at: &At) -> Option<At> {
        if !self.ready_to_arrange() {
            return None;
        }
        let (id, section) = at;
        let open = self.book.as_ref()?;
        if let Some(section) = section {
            let mut list = open.book.sections(id);
            let i = found(&list, section)?;
            let new = open.book.fresh_section();
            list.insert(i + 1, json!({ "id": new, "text": "" }));
            let edit = ListEdit::Sections {
                id: id.clone(),
                list,
            };
            let done = self.outline_step(Vec::new(), vec![edit]);
            return done.then(|| (id.clone(), Some(new)));
        }
        let Some(above) = self.story_before(id) else {
            self.refused = Some("The first line has to be a chapter".into());
            return None;
        };
        let open = self.book.as_ref()?;
        if let Err(obstacle) = open.book.may_fold(id) {
            self.refused = Some(match obstacle {
                Obstacle::Words => "Only an empty chapter can become a section".into(),
                other => other.reason().unwrap_or_default(),
            });
            return None;
        }
        let new = open.book.fresh_section();
        let summary = open.book.summary(id).to_owned();
        let own = open.book.sections(id);
        let mut list = open.book.sections(&above);
        list.push(json!({ "id": new, "text": summary }));
        list.extend(own);
        let page = open.book.file_of(id).and_then(Chapter::parse);
        let mut pages: Pages = self.gray(&above, &list).into_iter().collect();
        pages.extend(page.map(|page| (id.clone(), Some(page), None)));
        let edits = vec![
            ListEdit::Note {
                id: id.clone(),
                text: String::new(),
            },
            ListEdit::Sections {
                id: id.clone(),
                list: Vec::new(),
            },
            ListEdit::Remove { id: id.clone() },
            ListEdit::Sections {
                id: above.clone(),
                list,
            },
        ];
        let done = self.outline_step(pages, edits);
        done.then_some((above, Some(new)))
    }
    // Shift+Tab: a section becomes a chapter. The sections after it go along,
    // unless one of them has been written and its prose stays here.
    pub fn untab_line(&mut self, at: &At) -> Option<At> {
        if !self.ready_to_arrange() {
            return None;
        }
        let (id, section) = at;
        let section = section.as_deref()?;
        let mut list = self.book.as_ref()?.book.sections(id);
        let mut after = list.split_off(found(&list, section)?);
        let own = after.remove(0);
        let page = self.fetch(id).ok();
        let written = |s: &Value| {
            page.as_ref()
                .is_some_and(|p| p.has_written(&words(s, "id")))
        };
        let carried = if after.iter().any(written) {
            list.append(&mut after);
            Vec::new()
        } else {
            after
        };
        let (new, mut pages, mut edits) =
            self.new_chapter(Some(id.clone()), words(&own, "text"), carried)?;
        pages.extend(self.gray(id, &list));
        edits.push(ListEdit::Sections {
            id: id.clone(),
            list,
        });
        self.outline_step(pages, edits).then_some((new, None))
    }
    // Backspace on an empty line. Gives the line above.
    pub fn remove_line(&mut self, at: &At) -> Option<At> {
        if !self.ready_to_arrange() {
            return None;
        }
        let (id, section) = at;
        let open = self.book.as_ref()?;
        if let Some(section) = section {
            let mut list = open.book.sections(id);
            let i = found(&list, section)?;
            if !words(&list[i], "text").is_empty() {
                return None;
            }
            list.remove(i);
            let above = i.checked_sub(1).map(|i| words(&list[i], "id"));
            let pages = self.gray(id, &list).into_iter().collect();
            let edit = ListEdit::Sections {
                id: id.clone(),
                list,
            };
            return self
                .outline_step(pages, vec![edit])
                .then(|| (id.clone(), above));
        }
        let story = open.book.entries.iter().filter(|e| e.story).count();
        if story < 2 || !open.book.summary(id).is_empty() {
            return None;
        }
        if let Err(obstacle) = open.book.may_remove(id) {
            self.refused = obstacle.reason();
            return None;
        }
        let next = open.book.entries.iter().find(|e| e.story && e.id != *id);
        let next = next.map(|e| e.id.clone());
        let page = open.book.file_of(id).and_then(Chapter::parse);
        let focus = self.story_before(id).or(next)?;
        let pages = page.map(|page| (id.clone(), Some(page), None));
        let edit = ListEdit::Remove { id: id.clone() };
        self.outline_step(pages.into_iter().collect(), vec![edit])
            .then_some((focus, None))
    }
}

#[cfg(test)]
#[path = "outline_tests.rs"]
mod tests;
