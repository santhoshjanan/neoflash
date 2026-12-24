// Changing which chapters a book has, from the page and the chapter list.
// Enter and Backspace follow reference/neo at d01b351, app/typing.js (MIT, Hugh Howey).
use super::*;
use chapters::{Arranged, Change, ListEdit, Obstacle};
use history::{Caret, Step};
use markup::{Chapter, Enter, Place};
use text_editor::{Action, Cursor, Edit, Position};

fn caret((line, column): Place) -> Cursor {
    Cursor {
        position: Position { line, column },
        selection: None,
    }
}
impl Obstacle {
    fn reason(self) -> Option<String> {
        let reason = match self {
            Self::Title => "Clear the title first",
            Self::Notes => "This chapter has notes and cannot be joined yet",
            Self::Words => "This entry is not empty",
            Self::Last => return None,
        };
        Some(reason.into())
    }
}

impl App {
    fn on_page(&self) -> Option<&str> {
        let lost = self.lost.as_ref().map(|lost| lost.id());
        self.book.as_ref().map(|open| &open.current[..]).or(lost)
    }
    pub fn can_undo(&self) -> bool {
        self.can_travel(true)
    }
    pub fn can_redo(&self) -> bool {
        self.can_travel(false)
    }
    fn can_travel(&self, back: bool) -> bool {
        match self.on_page() {
            Some(_) => self.history.can(back),
            None if back => self.editor.can_undo(),
            None => self.editor.can_redo(),
        }
    }
    // Undo or redo. In a book this also opens the chapter that changes.
    pub fn travel(&mut self, back: bool) {
        self.run = 0;
        self.refused = None;
        if self.on_page().is_none() {
            if back {
                self.editor.undo();
            } else {
                self.editor.redo();
            }
            return;
        }
        let Some(step) = self.history.next(back) else {
            return;
        };
        if !step.edits.is_empty() {
            if self.ready_to_arrange() && self.history.can(back) && self.apply_step(&step) {
                self.history.moved(back);
            }
            return;
        }
        let Some((id, before, Some(after))) = step.chapters.first() else {
            return;
        };
        if self.on_page() != Some(id) {
            self.open_chapter(id);
        }
        // Opening it may have shown that another program changed it.
        if self.on_page() != Some(id) || !self.history.can(back) {
            return;
        }
        let now = self.editor.chapter().map(Chapter::html);
        if now != before.as_ref().map(Chapter::html) {
            return self.history.clear();
        }
        let place = step.to.cursor.unwrap_or(caret((0, 0)));
        self.editor.become_chapter(after.clone(), place);
        self.history.moved(back);
    }
    // Puts the last edit on the page into the history of the book.
    pub fn note_step(&mut self) {
        if let Some((before, from)) = self.editor.take_step() {
            self.note(before, from, false);
        }
    }
    fn note(&mut self, before: Chapter, from: Cursor, merge: bool) {
        let Some(id) = self.on_page().map(str::to_owned) else {
            return;
        };
        let at = |cursor| Caret {
            id: id.clone(),
            cursor: Some(cursor),
        };
        let step = Step {
            from: at(from),
            to: at(self.editor.content.cursor()),
            chapters: vec![(id, Some(before), self.editor.chapter().cloned())],
            edits: Vec::new(),
            back: Vec::new(),
        };
        if merge {
            self.history.merge(step);
        } else {
            self.history.add(step);
        }
    }
    fn rewrite(&mut self, next: Chapter, at: Place, merge: bool) -> Task<Msg> {
        let from = self.editor.content.cursor();
        if let Some(before) = self.editor.chapter().cloned() {
            self.editor.become_chapter(next, caret(at));
            self.note(before, from, merge);
        }
        self.refused = None;
        self.changed()
    }

    // The page is saved, and the list is as it is on disk now. A changed order
    // ends the undo history, because its steps would no longer fit.
    fn ready_to_arrange(&mut self) -> bool {
        if self.dirty && !self.save_book() {
            return false;
        }
        let Some(open) = &mut self.book else {
            return false;
        };
        if open.book.catch_up() {
            self.history.clear();
            let gone = !open.book.lists(&open.current);
            if let Some((id, ..)) = open.book.start().filter(|_| gone) {
                self.open_chapter(&id);
                return false;
            }
        }
        true
    }
    // Makes one change to the book and remembers it. False when nothing changed.
    fn make_step(
        &mut self,
        chapters: Vec<(String, Option<Chapter>, Option<Chapter>)>,
        edit: ListEdit,
        from: Caret,
        to: Caret,
        merge: bool,
    ) -> bool {
        let back = self.book.as_ref().and_then(|o| o.book.inverse(&edit));
        let step = Step {
            chapters,
            edits: vec![edit],
            back: back.into_iter().collect(),
            from,
            to,
        };
        let done = self.apply_step(&step);
        if done && merge {
            self.history.merge(step);
        } else if done {
            self.history.add(step);
        }
        done
    }
    fn apply_step(&mut self, step: &Step) -> bool {
        let Some(open) = &mut self.book else {
            return false;
        };
        let files = step.chapters.iter();
        let files = files.filter_map(|(id, _, after)| Some((id.clone(), after.as_ref()?.html())));
        let change = Change {
            files: files.collect(),
            edits: step.edits.clone(),
        };
        match open.book.arrange(&change) {
            Ok(done) => {
                self.arranged(step, done);
                true
            }
            Err(error) => {
                self.refused = Some(format!("Not changed · {error}"));
                false
            }
        }
    }
    // Shows the book after a change.
    pub fn arranged(&mut self, step: &Step, done: Arranged) {
        let Some(open) = &mut self.book else {
            return;
        };
        let changes = |id: &str| step.chapters.iter().any(|(changed, ..)| changed == id);
        open.visited.retain(|id, _| !changes(id));
        self.refused = None;
        // A page that is not touched stays exactly as it is.
        let stays = open.current == step.to.id && open.why.is_none() && !changes(&open.current);
        if let Some((id, why)) = done.left {
            let own = step.chapters.iter().find(|(changed, ..)| *changed == id);
            if let Some((_, Some(before), Some(after))) = own {
                open.show_unsaved(&id, before.html());
                self.turn(Editor::styled(after.clone()));
                self.dirty = true;
                self.failed = Some(why);
            }
        } else if !stays {
            if open.why.is_none() && !changes(&open.current) && open.book.lists(&open.current) {
                let editor = std::mem::take(&mut self.editor);
                open.visited.insert(open.current.clone(), editor);
            }
            self.load(&step.to.id, (0, 0));
            if let Some(cursor) = step.to.cursor.filter(|_| self.writing()) {
                self.editor.content.move_to(cursor);
            }
        }
        if done.both {
            self.notice = Some("Saved · Both versions kept");
        }
    }
    pub fn after_arranging(&mut self) -> Task<Msg> {
        let armed = if self.dirty {
            self.changed()
        } else {
            Task::none()
        };
        Task::batch([armed, self.settle()])
    }

    // Enter and Backspace may do more in a book. None leaves the key to the editor.
    pub fn key_in_book(&mut self, action: &Action) -> Option<Task<Msg>> {
        match action {
            Action::Scroll { .. } => None,
            Action::Edit(Edit::Enter) => {
                let held = std::mem::replace(&mut self.enter_down, true);
                let counts = !held && !self.composing;
                self.run = if counts { self.run + 1 } else { 0 };
                self.enter()
            }
            _ => {
                self.run = 0;
                self.enter_down = false;
                if matches!(action, Action::Edit(Edit::Backspace)) {
                    return self.backspace_at_start();
                }
                None
            }
        }
    }
    fn story(&self, id: &str) -> bool {
        let entries = self.book.as_ref().map(|open| &open.book.entries);
        entries.is_some_and(|all| all.iter().any(|e| e.id == id && e.story))
    }
    fn enter(&mut self) -> Option<Task<Msg>> {
        let id = self.on_page().filter(|id| self.story(id))?.to_owned();
        let (at, end) = self.editor.selected();
        let chapter = self.editor.chapter().filter(|_| at == end)?.clone();
        match chapter.enter(at, self.run) {
            Enter::Nothing => Some(Task::none()),
            Enter::Line => None,
            Enter::Plain => {
                let next = chapter.make_plain(at)?;
                Some(self.rewrite(next, at, false))
            }
            Enter::Break => {
                let (next, at) = chapter.make_break(at)?;
                Some(self.rewrite(next, at, self.run > 1))
            }
            Enter::Split => {
                let (upper, lower) = chapter.split(at)?;
                // After a failure the next Enter tries again.
                self.split(id, chapter, upper, lower);
                Some(self.after_arranging())
            }
        }
    }
    fn split(&mut self, id: String, whole: Chapter, upper: Chapter, lower: Chapter) {
        let from = self.here();
        if !self.ready_to_arrange() {
            return;
        }
        let Some(open) = &self.book else {
            return;
        };
        let new = open.book.fresh_id();
        let edit = ListEdit::Insert {
            id: new.clone(),
            after: Some(id.clone()),
            kind: "chapter".into(),
            title: String::new(),
        };
        let to = Caret {
            id: new.clone(),
            cursor: Some(caret((0, 0))),
        };
        let chapters = vec![(id, Some(whole), Some(upper)), (new, None, Some(lower))];
        self.make_step(chapters, edit, from, to, false);
    }
    fn here(&self) -> Caret {
        Caret {
            id: self.on_page().unwrap_or_default().into(),
            cursor: Some(self.editor.content.cursor()),
        }
    }
    fn backspace_at_start(&mut self) -> Option<Task<Msg>> {
        let start = self.editor.selected() == ((0, 0), (0, 0));
        let id = self.on_page().filter(|_| start && !self.composing)?;
        let id = id.to_owned();
        let empty = self.editor.chapter()?.is_empty();
        if self.ready_to_arrange() && self.on_page() == Some(&id) {
            self.refused = None;
            let book = &self.book.as_ref()?.book;
            let above = book.above(&id);
            if empty {
                self.remove_entry(&id);
            } else if let Some(above) = above.filter(|above| !book.is_contents(above)) {
                if book.may_remove(&above).is_ok() {
                    self.remove_entry(&above);
                } else if self.story(&id) && self.story(&above) {
                    self.join(&above, &id);
                }
            }
        }
        Some(self.after_arranging())
    }
    fn join(&mut self, above: &str, id: &str) {
        let from = self.here();
        let Some(open) = &self.book else {
            return;
        };
        if let Err(obstacle) = open.book.may_join(id) {
            self.refused = obstacle.reason();
            return;
        }
        let upper = self.fetch(above).ok();
        let lower = self.editor.chapter().cloned();
        let joined = upper.as_ref().zip(lower.as_ref());
        let Some((joined, line)) = joined.and_then(|(upper, lower)| upper.joined(lower)) else {
            self.refused = Some(FIXED.into());
            return;
        };
        let to = Caret {
            id: above.into(),
            cursor: Some(caret((line, 0))),
        };
        let chapters = vec![
            (above.into(), upper, Some(joined)),
            (id.into(), lower, None),
        ];
        let edit = ListEdit::Remove { id: id.into() };
        self.make_step(chapters, edit, from, to, false);
    }
    // Takes an empty entry out of the list. The caret goes to the end of the
    // entry above, or to the start of the next one.
    pub fn remove_entry(&mut self, id: &str) {
        let now = self.here();
        let Some(open) = &self.book else {
            return;
        };
        if let Err(obstacle) = open.book.may_remove(id) {
            self.refused = obstacle.reason();
            return;
        }
        let (mut from, mut to) = (now.clone(), now);
        if from.id == id {
            let above = open.book.above(id);
            let entries = &open.book.entries;
            let next = entries.iter().skip_while(|e| e.id != id).nth(1);
            to = match (above, next) {
                (Some(above), _) => {
                    let text = open.book.text(&above);
                    let last = text.rsplit('\n').next().map_or(0, str::len);
                    Caret {
                        id: above,
                        cursor: Some(caret((text.matches('\n').count(), last))),
                    }
                }
                (None, next) => Caret {
                    id: next.map(|e| e.id.clone()).unwrap_or_default(),
                    cursor: Some(caret((0, 0))),
                },
            };
        } else {
            to.cursor = None;
            from = Caret {
                id: id.into(),
                cursor: None,
            };
        }
        let chapter = open.book.file_of(id).and_then(Chapter::parse);
        let chapters = chapter.map(|chapter| (id.to_owned(), Some(chapter), None));
        let edit = ListEdit::Remove { id: id.into() };
        self.make_step(chapters.into_iter().collect(), edit, from, to, false);
    }
}
