// Changing which chapters a book has, from the page and the chapter list.
// Enter and Backspace follow reference/neo at d01b351, app/typing.js (MIT, Hugh Howey).
use super::*;
use crate::stickies;
use chapters::{Arranged, ListEdit, Obstacle};
use history::{Caret, Step};
use iced::widget::scrollable;
use keyboard::{Key, Modifiers, key::Named};
use markup::{Chapter, Enter, Place};
use notes::Page;
use progress::Change as Counted;
use text_editor::{Action, Cursor, Edit, Position};

pub fn caret((line, column): Place) -> Cursor {
    Cursor {
        position: Position { line, column },
        selection: None,
    }
}
// Where the notes of a chapter that joins another one go. They are read before the step.
pub fn join_into(above: Option<&str>) -> Vec<(Page, String, String)> {
    let page = above.map(|id| (Page::Chapter(id.into()), String::new(), String::new()));
    page.into_iter().collect()
}
impl Obstacle {
    pub fn reason(self) -> Option<String> {
        let reason = match self {
            Self::Title => "Clear the title first",
            Self::Notes => "This chapter has Outline lines and cannot be joined yet.",
            Self::Page => "This chapter has notes. Remove it in the chapter list.",
            Self::Words => "This entry is not empty",
            Self::Last => return None,
        };
        Some(reason.into())
    }
}

impl App {
    pub fn on_page(&self) -> Option<&str> {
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
        if self.screen == Screen::Notes {
            return self.may_travel_notes(back);
        }
        if self.front.is_some() && self.ask.is_none() {
            return false;
        }
        // In the box, only what was typed there.
        if let Some(jotter) = &self.jotter {
            return if back {
                jotter.page.can_undo()
            } else {
                jotter.page.can_redo()
            };
        }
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
        let Some(mut step) = self.history.next(back) else {
            return;
        };
        if step.only_darlings() {
            return self.travel_darlings(back);
        }
        // What the list holds now is what the way back restores.
        if !step.stickies.is_empty() {
            let Some(dir) = self.book_dir() else {
                return;
            };
            let now = stickies::as_now(&dir, &step.stickies)
                .and_then(|edits| Ok((stickies::undo(&dir, &edits)?, edits)));
            match now {
                Ok((way_back, edits)) => (step.stickies, step.stickies_back) = (edits, way_back),
                Err(error) => {
                    self.refused = Some(format!("Not changed · {error}"));
                    return;
                }
            }
        }
        // A note without a flag changes nothing but the list.
        if step.chapters.is_empty() && step.edits.is_empty() && step.darlings.is_empty() {
            self.write_stickies(&step.stickies);
            if self.refused.is_none() {
                self.history.made(back, step);
            }
            return;
        }
        let one_page = step.edits.is_empty() && step.chapters.len() == 1;
        if !step.stickies.is_empty() && step.darlings.is_empty() && one_page {
            return self.travel_noted(back, step);
        }
        // Typing changes one chapter, on the page. All else is written at once.
        if !step.edits.is_empty() || step.chapters.len() > 1 {
            let mut step = step;
            let made = self.ready_to_arrange()
                && self.history.can(back)
                && self.settle_notes(&mut step, true)
                && if step.moves_words() {
                    self.move_chapter(&mut step, false)
                } else {
                    self.carry_out(&step)
                };
            if made {
                self.history.made(back, step);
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
        if !step.darlings.is_empty() {
            let mut step = step;
            if self.move_passage(&mut step, false) {
                self.write_stickies(&step.stickies);
                self.history.moved(back);
            }
            return;
        }
        let place = step.to.cursor.unwrap_or(caret((0, 0)));
        self.editor.become_chapter(after.clone(), place);
        self.count_step(&step, back);
        self.history.moved(back);
    }
    // The same for a step with sticky notes. It is written at once, and what the list
    fn travel_noted(&mut self, back: bool, step: Step) {
        let Some((id, before, _)) = step.chapters.first() else {
            return;
        };
        if self.on_page() != Some(id) {
            self.open_chapter(id);
        }
        if self.on_page() != Some(id) || !self.history.can(back) {
            return;
        }
        let now = self.editor.chapter().map(Chapter::html);
        if now != before.as_ref().map(Chapter::html) {
            return self.history.clear();
        }
        if self.ready_to_arrange() && self.history.can(back) && self.carry_out(&step) {
            self.history.made(back, step);
        }
    }
    // Puts the last edit on the page into the history of the book.
    pub fn note_step(&mut self) {
        if let Some((before, from)) = self.editor.take_step() {
            self.note(before, from, false);
        }
    }
    pub fn note(&mut self, before: Chapter, from: Cursor, merge: bool) {
        let Some(id) = self.on_page().map(str::to_owned) else {
            return;
        };
        let at = |cursor| Caret {
            id: id.clone(),
            cursor: Some(cursor),
        };
        let gain = self.count_edit();
        let step = Step {
            notes: Vec::new(),
            darlings: Vec::new(),
            darlings_back: Vec::new(),
            stickies: Vec::new(),
            stickies_back: Vec::new(),
            credit: gain.day.into_iter().collect(),
            sprint: gain.sprint,
            unit: self.unit,
            from: at(from),
            to: at(self.editor.cursor()),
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
        let from = self.editor.cursor();
        if let Some(before) = self.editor.chapter().cloned() {
            self.editor.become_chapter(next, caret(at));
            self.note(before, from, merge);
        }
        self.refused = None;
        self.changed()
    }

    // The page is saved, and the list is as it is on disk now. A changed order
    // ends the undo history, because its steps would no longer fit.
    pub fn ready_to_arrange(&mut self) -> bool {
        if self.dirty && !self.save_book() || self.notes_unsaved() && !self.save_notes() {
            return false;
        }
        let Some(open) = &mut self.book else {
            return false;
        };
        let changed = open.book.catch_up();
        self.count(Counted::Elsewhere);
        let Some(open) = self.book.as_ref().filter(|_| changed) else {
            return true;
        };
        self.history.clear();
        let gone = !open.book.lists(&open.current);
        if let Some((id, ..)) = open.book.start().filter(|_| gone) {
            self.open_chapter(&id);
            return false;
        }
        true
    }
    // Makes one change to the book and remembers it. False when nothing changed.
    pub fn make_step(
        &mut self,
        chapters: Vec<(String, Option<Chapter>, Option<Chapter>)>,
        edit: ListEdit,
        from: Caret,
        to: Caret,
        merge: bool,
    ) -> bool {
        self.make_joining(chapters, edit, None, (from, to), merge)
    }
    // The same for a chapter whose notes go to the page of another one.
    fn make_joining(
        &mut self,
        chapters: Vec<(String, Option<Chapter>, Option<Chapter>)>,
        edit: ListEdit,
        into: Option<&str>,
        (from, to): (Caret, Caret),
        merge: bool,
    ) -> bool {
        // Nothing goes back to a book without any chapter.
        let first = self
            .book
            .as_ref()
            .is_some_and(|o| o.book.entries.is_empty());
        let back = self.book.as_ref().and_then(|o| o.book.inverse(&edit));
        let (stickies, stickies_back) = self.notes_of_joined(&edit, into, &chapters);
        let mut step = Step {
            notes: join_into(into),
            chapters,
            edits: vec![edit],
            back: back.into_iter().collect(),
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
        let done = self.settle_notes(&mut step, false) && self.carry_out(&step);
        if done && first {
            self.history.clear();
        } else if done && merge {
            self.history.merge(step);
        } else if done {
            self.history.add(step);
        }
        done
    }
    // The sticky notes of a chapter that joins another one get the id of that one. A list
    // that cannot be read is left as it is.
    fn notes_of_joined(
        &self,
        edit: &ListEdit,
        into: Option<&str>,
        chapters: &[(String, Option<Chapter>, Option<Chapter>)],
    ) -> (Vec<stickies::Edit>, Vec<stickies::Edit>) {
        let (ListEdit::Remove { id }, Some(into), Some(dir)) = (edit, into, self.book_dir()) else {
            return Default::default();
        };
        let own = chapters.iter().find(|(known, ..)| known == id);
        let flags = own.and_then(|(_, before, _)| before.as_ref());
        let flags = flags.map(Chapter::flags).unwrap_or_default();
        let all = stickies::list(&dir).unwrap_or_default();
        let moves = all.into_iter().filter(|note| {
            note.chapter() == Some(id) || flags.iter().any(|flag| flag == note.id())
        });
        let puts = moves.map(|note| stickies::Edit::Put {
            at: usize::MAX,
            sticky: note.with_chapter(into),
        });
        let puts: Vec<_> = puts.collect();
        let back = if puts.is_empty() {
            Vec::new()
        } else {
            stickies::undo(&dir, &puts).unwrap_or_default()
        };
        (puts, back)
    }
    // Makes the first chapter of a story that has none.
    pub fn ensure_story(&mut self) -> bool {
        let Some(open) = &self.book else {
            return false;
        };
        if open.book.entries.iter().any(|e| e.story) {
            return true;
        }
        let after = open.book.story_end();
        let page = Chapter::blank(open.book.alignment(after.as_deref()));
        let new = open.book.fresh_id();
        let edit = ListEdit::Insert {
            id: new.clone(),
            after,
            kind: "chapter".into(),
            title: String::new(),
        };
        let to = Caret {
            id: new.clone(),
            cursor: Some(caret((0, 0))),
        };
        let from = self.here();
        self.make_step(vec![(new, None, Some(page))], edit, from, to, false)
    }
    // Shows the book after a change.
    pub fn arranged(&mut self, step: &Step, done: Arranged) {
        // The Outline may be open over the title page, which stays there.
        let outlining = matches!(self.ask, Some(Ask::Outline { .. }));
        let front = self.front.take();
        self.rearranged(step, done);
        self.front = front.filter(|_| outlining || self.front_stays(step));
        // Arranging writes no words. Any difference is another program's.
        self.count(Counted::Elsewhere);
    }
    // Moving or removing other entries leaves the title page where it is.
    fn front_stays(&self, step: &Step) -> bool {
        let mut pages = step.chapters.iter();
        pages.all(|(_, before, after)| before.is_some() && after.is_none())
    }
    fn rearranged(&mut self, step: &Step, done: Arranged) {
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
                self.editor.move_to(cursor);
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
        use text_editor::Motion::{Down, Left, PageDown, PageUp, Right, Up};
        match action {
            Action::Move(motion @ (Left | Right | Up | Down | PageUp | PageDown))
                if !self.composing && self.editor.content.cursor().selection.is_none() =>
            {
                self.run = 0;
                self.enter_down = false;
                let before = self.editor.content.cursor().position;
                self.editor.apply(action.clone());
                if self.editor.content.cursor().position == before {
                    // Line by line, the title is between two chapters.
                    if *motion == Up && self.may_title() {
                        self.begin_title(None);
                        return Some(self.settle());
                    }
                    let page = self.on_page().map(str::to_owned);
                    self.adjacent_chapter(matches!(motion, Right | Down | PageDown));
                    if *motion == Down && self.on_page() != page.as_deref() {
                        self.begin_title(None);
                        return Some(self.settle());
                    }
                    if self.front.is_some() {
                        return Some(self.settle());
                    }
                }
                Some(Task::none())
            }
            Action::Scroll { lines } if !self.composing && self.jotter.is_none() => {
                let edge = iced::advanced::graphics::text::editor::scroll_at_edge(|| {
                    self.editor.apply(action.clone());
                });
                if edge {
                    self.adjacent_chapter(*lines > 0);
                    if self.front.is_some() {
                        return Some(self.settle());
                    }
                }
                Some(Task::none())
            }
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
    pub fn here(&self) -> Caret {
        Caret {
            id: self.on_page().unwrap_or_default().into(),
            cursor: Some(self.editor.cursor()),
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
                // Its notes go up with it. Without a chapter above, that is asked first.
                let noted = book.may_remove(&id) == Err(Obstacle::Page);
                let into = above.filter(|above| self.story(&id) && self.story(above));
                match into {
                    Some(above) if noted => self.take_out(&id, Some(&above)),
                    None if noted => {
                        self.ask_remove(&id);
                        if let Some(Ask::Remove { page, .. }) = &mut self.ask {
                            *page = true;
                        }
                    }
                    _ => self.remove_entry(&id),
                }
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
        self.make_joining(chapters, edit, Some(above), (from, to), false);
    }
    // Takes an empty entry out of the list. The caret goes to the end of the
    // entry above, or to the start of the next one.
    pub fn remove_entry(&mut self, id: &str) {
        let Some(open) = &self.book else {
            return;
        };
        if let Err(obstacle) = open.book.may_remove(id) {
            self.refused = obstacle.reason();
            return;
        }
        self.take_out(id, None);
    }
    fn take_out(&mut self, id: &str, into: Option<&str>) {
        let way = self.way_out(id);
        let Some(open) = &self.book else {
            return;
        };
        let chapter = open.book.file_of(id).and_then(Chapter::parse);
        let chapters = chapter.map(|chapter| (id.to_owned(), Some(chapter), None));
        let edit = ListEdit::Remove { id: id.into() };
        self.make_joining(chapters.into_iter().collect(), edit, into, way, false);
    }
    // Where the caret is before an entry goes, and after it.
    pub fn way_out(&self, id: &str) -> (Caret, Caret) {
        let now = self.here();
        let Some(open) = &self.book else {
            return (now.clone(), now);
        };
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
        (from, to)
    }
    // The entry below it, or else the one above.
    pub fn beside(&self, id: &str) -> Option<String> {
        let book = &self.book.as_ref()?.book;
        let next = book.entries.iter().skip_while(|e| e.id != id).nth(1);
        next.map(|e| e.id.clone()).or(book.above(id))
    }

    // Whether this book's list may be changed at all.
    pub fn may_arrange(&self) -> bool {
        self.book
            .as_ref()
            .is_some_and(|open| open.book.may_change())
    }
    // Everything that arranges chapters, except the keys on the page.
    pub fn arrange(&mut self, msg: Msg) -> Task<Msg> {
        match msg {
            Msg::Over(row, after) => {
                if let Some(drag) = self.drag.as_mut().filter(|drag| drag.moving) {
                    drag.spot = Some((row.clone(), after));
                }
                self.over = Some(row);
                return Task::none();
            }
            Msg::Out(row) => {
                if let Some(drag) = &mut self.drag {
                    drag.spot = drag.spot.take().filter(|(known, _)| *known != row);
                }
                self.over = self.over.take().filter(|known| *known != row);
                return Task::none();
            }
            Msg::Pressed => {
                let known = |id: &String| self.book.as_ref().is_some_and(|o| o.book.lists(id));
                let over = self.over.clone().filter(known);
                if self.may_arrange() && self.adding.is_none() && self.ask.is_none() {
                    self.drag = over.map(Drag::new);
                }
                return Task::none();
            }
            Msg::Drag(at) => {
                if let Some(drag) = &mut self.drag {
                    let from = *drag.from.get_or_insert(at);
                    drag.moving |= from.distance(at) > 5.;
                }
                return Task::none();
            }
            Msg::Edge(edge) => {
                if let Some(drag) = &mut self.drag {
                    drag.edge = edge;
                }
                return Task::none();
            }
            Msg::Frame => {
                let edge = self.drag.as_ref().map_or(0, |drag| drag.edge);
                let y = f32::from(edge) * 7.;
                return operation::scroll_by("chapters", scrollable::AbsoluteOffset { x: 0., y });
            }
            Msg::Drop => {
                let drag = self.drag.take().filter(|drag| drag.moving);
                let Some(Drag { id, spot, .. }) = drag else {
                    return Task::none();
                };
                if let Some((_, after)) = spot {
                    self.move_entry(&id, after);
                }
                // The entry is under the pointer, so the list stays where it is.
                return self.focus_keyboard();
            }
            Msg::AddAt(after) => {
                if self.may_arrange() {
                    self.adding = Some(after);
                    self.focus_on(|msg| matches!(msg, Msg::Add(_)));
                }
            }
            Msg::AddCancel => {
                if let Some(after) = self.adding.take() {
                    self.focus_on(|msg| matches!(msg, Msg::AddAt(known) if *known == after));
                }
            }
            Msg::Add(kind) => self.add_entry(kind),
            Msg::RemoveEntry(id) => self.remove_from_list(&id),
            Msg::RemoveSure => self.remove_asked(),
            Msg::TitleEdit => self.begin_title(None),
            Msg::Title(text) => {
                self.begin_title(Some(text));
                if self.naming.is_some() && self.store.is_some() {
                    let now = Instant::now();
                    self.due = Some(now + Duration::from_secs(2));
                    return self.arm(now);
                }
                return Task::none();
            }
            // Its Enter must not reach the page.
            Msg::TitleDone => self.held = true,
            _ => {}
        }
        self.after_arranging()
    }
    fn add_entry(&mut self, kind: &'static str) {
        let taken = |open: &OpenBook| {
            let mut all = open.book.entries.iter();
            kind == "contents" && all.any(|e| open.book.is_contents(&e.id))
        };
        if self.book.as_ref().is_some_and(taken) {
            return;
        }
        let Some(after) = self.adding.take() else {
            return;
        };
        self.focus = None;
        let from = self.here();
        if !self.ready_to_arrange() {
            return;
        }
        let Some(open) = &self.book else {
            return;
        };
        let story = ["prologue", "chapter", "unnumbered", "epilogue"].contains(&kind);
        let page = if kind == "copyright" {
            Chapter::parse(&open.book.copyright())
        } else if story {
            Some(Chapter::blank(open.book.alignment(after.as_deref())))
        } else {
            Some(Chapter::blank(""))
        };
        let new = open.book.fresh_id();
        let edit = ListEdit::Insert {
            id: new.clone(),
            after,
            kind: kind.into(),
            title: String::new(),
        };
        let to = Caret {
            id: new.clone(),
            cursor: Some(caret((0, 0))),
        };
        if self.make_step(vec![(new, None, page)], edit, from, to, false) {
            self.name_new();
        }
    }
    // Puts an entry after another one, or first. The page stays as it is.
    pub fn move_entry(&mut self, id: &str, after: Option<String>) {
        if !self.ready_to_arrange() {
            return;
        }
        let Some(open) = &self.book else {
            return;
        };
        if after.as_deref() == Some(id) || after == open.book.above(id) {
            return;
        }
        let edit = ListEdit::Move {
            id: id.into(),
            after,
        };
        let here = Caret {
            cursor: None,
            ..self.here()
        };
        // Undo and redo show the entry that moves.
        let moved = Caret {
            id: id.into(),
            cursor: None,
        };
        let mut step = Step {
            notes: Vec::new(),
            chapters: Vec::new(),
            back: open.book.inverse(&edit).into_iter().collect(),
            edits: vec![edit],
            from: moved.clone(),
            to: here,
            darlings: Vec::new(),
            darlings_back: Vec::new(),
            stickies: Vec::new(),
            stickies_back: Vec::new(),
            credit: Vec::new(),
            sprint: None,
            unit: self.unit,
        };
        if self.apply_step(&step) {
            step.to = moved;
            self.history.add(step);
        }
    }
    // Alt and an arrow key in the chapter list.
    pub fn nudge(&mut self, id: &str, up: bool) -> Task<Msg> {
        let all = self.book.as_ref().map(|open| &open.book.entries[..]);
        let all = all.filter(|_| self.may_arrange()).unwrap_or_default();
        let at = all.iter().position(|e| e.id == id).unwrap_or(0);
        let after = if up {
            (at > 0).then(|| at.checked_sub(2))
        } else {
            (at + 1 < all.len()).then_some(Some(at + 1))
        };
        if let Some(after) = after {
            let after = after.map(|i| all[i].id.clone());
            self.move_entry(id, after);
            self.focus_entry(id);
        }
        self.after_arranging()
    }
    pub fn focus_entry(&mut self, id: &str) {
        self.focus_on(|msg| matches!(msg, Msg::OpenChapter(known) if known == id));
    }
    fn remove_from_list(&mut self, id: &str) {
        if !self.may_arrange() || !self.ready_to_arrange() {
            return;
        }
        let Some(open) = &self.book else {
            return;
        };
        self.refused = None;
        match open.book.may_remove(id) {
            _ if !open.book.lists(id) => return,
            Ok(()) | Err(Obstacle::Last) => {}
            Err(_) => return self.ask_remove(id),
        }
        let beside = self.beside(id);
        self.remove_entry(id);
        let gone = self.book.as_ref().is_some_and(|open| !open.book.lists(id));
        if let Some(beside) = beside.filter(|_| gone && self.focus.is_some()) {
            self.focus_entry(&beside);
        }
    }

    // The title above the page. Only chapters of the story have one, as in NEO.
    pub fn may_title(&self) -> bool {
        self.may_arrange()
            && self.front.is_none()
            && self.on_page().is_some_and(|id| self.story(id))
    }
    // A new chapter is named first. Enter goes on to its page.
    pub fn name_new(&mut self) {
        if self.title_now().is_empty() && self.editor.chapter().is_some_and(Chapter::is_empty) {
            self.begin_title(None);
        }
    }
    // The keys that leave the title, and the shortcuts that work in it. They come here
    // only while the field has the keyboard.
    pub fn title_key(&mut self, key: &Key, modifiers: Modifiers) -> Option<Task<Msg>> {
        if !self.typing() || self.screen != Screen::Page || !self.may_title() {
            return None;
        }
        if self.jotter.is_some() {
            return None;
        }
        let back = match key {
            Key::Named(Named::ArrowUp) => true,
            Key::Named(Named::ArrowDown) => false,
            Key::Named(Named::Tab) => modifiers.shift(),
            Key::Character(c) if modifiers == Modifiers::COMMAND => {
                let msg = match c.as_str() {
                    "s" => Msg::Save,
                    "z" => Msg::Undo,
                    "n" => Msg::New,
                    "o" => Msg::Open,
                    _ => return None,
                };
                let saves = matches!(msg, Msg::Save);
                let task = self.update(msg);
                if !saves {
                    return Some(task);
                }
                self.begin_title(None);
                return Some(Task::batch([task, self.settle()]));
            }
            _ => return None,
        };
        if self.composing {
            return Some(Task::none());
        }
        if self.end_title() {
            if back {
                self.adjacent_chapter(false);
            } else {
                self.move_caret(0, 0);
                self.reveal = 2;
            }
        }
        Some(self.settle())
    }
    pub fn begin_title(&mut self, text: Option<String>) {
        if !self.may_title() {
            return;
        }
        let known = self.title_now();
        let naming = self.naming.get_or_insert(Naming {
            text: known,
            active: true,
            saved: false,
            failed: None,
        });
        naming.active = true;
        if let Some(text) = text {
            naming.text = text;
        }
        self.focus = None;
    }
    // The title of the chapter on the page, as the book has it.
    pub fn title_now(&self) -> String {
        let title = self
            .book
            .as_ref()
            .map(|o| o.book.title_of(&o.current).trim());
        title.unwrap_or_default().into()
    }
    pub fn title_changed(&self) -> bool {
        let text = self.naming.as_ref().map(|naming| naming.text.trim());
        text.is_some_and(|text| text != self.title_now())
    }
    // Everything typed in one visit to the field is one step.
    pub fn save_title(&mut self) -> bool {
        let Some(naming) = &self.naming else {
            return true;
        };
        let (text, merge) = (naming.text.trim().to_owned(), naming.saved);
        let changed = self.title_changed();
        let here = Caret {
            cursor: None,
            ..self.here()
        };
        let mut why = None;
        if changed {
            let ready = self.ready_to_arrange();
            if self.on_page() != Some(&here.id) {
                // Another program took this chapter out of the book.
                self.naming = None;
                return true;
            }
            let edit = ListEdit::Title {
                id: here.id.clone(),
                title: text,
            };
            if !ready {
                why = self.failed.clone();
            } else if !self.make_step(Vec::new(), edit, here.clone(), here, merge) {
                let error = self.refused.take().unwrap_or_default();
                why = Some(error.trim_start_matches("Not changed · ").into());
            }
        }
        let done = why.is_none();
        if let Some(naming) = &mut self.naming {
            naming.saved |= changed && done;
            naming.failed = why;
        }
        done
    }
    // False when the title could not be saved. It then stays in its field.
    pub fn end_title(&mut self) -> bool {
        let done = self.save_title();
        if done {
            self.naming = None;
        }
        done
    }
}
// What is typed in the title field.
pub struct Naming {
    pub text: String,
    // Whether the keyboard is in the field.
    pub active: bool,
    saved: bool,
    pub failed: Option<String>,
}
// An entry of the list held with the mouse.
pub struct Drag {
    pub id: String,
    from: Option<iced::Point>,
    pub moving: bool,
    // The row under the pointer, and the entry after which this one would go.
    pub spot: Option<(String, Option<String>)>,
    // Up or down while the pointer is at an edge of the list.
    pub edge: i8,
}
impl Drag {
    fn new(id: String) -> Self {
        Self {
            id,
            from: None,
            moving: false,
            spot: None,
            edge: 0,
        }
    }
}
