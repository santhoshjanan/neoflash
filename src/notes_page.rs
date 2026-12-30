// Writing on the pages beside the story. They have an editor, an undo history and a file
// of their own, so nothing that is typed here can reach a chapter or its count.
use super::*;
use history::{Caret, Step};
use iced::widget::{
    column,
    text_editor::{Action, Cursor},
};
use keyboard::{Key, Modifiers, key::Named};
use markup::Chapter;
use notes::{Kept, Page};
use notes_view::Peek;
use std::collections::BTreeMap;

pub const UNREAD: &str = "These notes cannot be read.";

#[derive(Clone, Debug)]
pub enum Act {
    Open,
    // Another page of the notes.
    Turn(Page),
    // The keys go to the list.
    List,
    // What is on some of the other pages.
    Found(usize, Vec<(Page, Option<Peek>)>),
    // Back to the story.
    Leave,
    // Saves again, or reads again.
    Retry,
}
// The notes of one book, and the page of them that is shown.
pub struct Desk {
    copy: PathBuf,
    folder: String,
    page: Page,
    editor: Editor,
    history: History,
    // What the page's file holds, as far as this window knows.
    saved: String,
    dirty: bool,
    // Why it cannot be read, and why it could not be saved.
    why: Option<String>,
    failed: Option<String>,
    // Said until the page is left, when another program's version was kept.
    beside: Option<String>,
    // Other pages opened since the book was.
    visited: BTreeMap<Page, (Editor, History)>,
    // What the list says of the pages that have notes, those that are still to be read
    // for it, those that are being read, and the number of this reading.
    peeks: BTreeMap<Page, Peek>,
    pub waiting: Vec<Page>,
    pub reading: Vec<Page>,
    pub round: usize,
}
fn html(editor: &Editor) -> Option<String> {
    editor.chapter().map(Chapter::html)
}
impl Desk {
    fn new(copy: &Path, folder: &str) -> Self {
        Self {
            copy: copy.to_owned(),
            folder: folder.to_owned(),
            page: Page::Book,
            editor: Editor::default(),
            history: History::default(),
            saved: String::new(),
            dirty: false,
            why: None,
            failed: None,
            beside: None,
            visited: BTreeMap::new(),
            peeks: BTreeMap::new(),
            waiting: Vec::new(),
            reading: Vec::new(),
            round: 0,
        }
    }
    pub fn page(&self) -> &Page {
        &self.page
    }
    pub fn dir(&self) -> PathBuf {
        self.copy.join(&self.folder)
    }
    // What the list says of a page. The one that is shown goes by what is on it.
    pub fn peek(&self, page: &Page) -> Option<Peek> {
        match &self.why {
            _ if *page != self.page => self.peeks.get(page).cloned(),
            Some(_) => Some(Peek::unread()),
            None => Peek::of(&self.editor, &self.saved),
        }
    }
    // Whether it is listed also when chapters without notes are not.
    pub fn has(&self, page: &Page) -> bool {
        *page == self.page || self.peeks.contains_key(page)
    }
    pub fn note(&mut self, page: &Page, peek: Option<Peek>) {
        match peek {
            Some(peek) => self.peeks.insert(page.clone(), peek),
            None => self.peeks.remove(page),
        };
    }
    // The page is left, and nothing older may be said of it.
    fn leave(&mut self) {
        let page = self.page.clone();
        self.note(&page, self.peek(&page));
        self.waiting.retain(|other| *other != page);
        self.reading.retain(|other| *other != page);
    }
    // Whether the page still shows what its file holds. An empty page has no file.
    fn shows(editor: &Editor, file: &str) -> bool {
        html(editor).is_some_and(|html| html == file)
            || file.is_empty() && editor.chapter().is_some() && editor.text().is_empty()
    }
    // Everything needed to bring back what is on the page.
    fn draft(&self) -> Draft {
        let at = self.editor.cursor().position;
        Draft::Notes {
            copy: self.copy.clone(),
            folder: self.folder.clone(),
            page: self.page.clone(),
            before: self.saved.clone(),
            html: html(&self.editor).unwrap_or_default(),
            line: at.line,
            column: at.column,
        }
    }
}

impl App {
    // The screens with a page to type on.
    pub fn on_paper(&self) -> bool {
        matches!(self.screen, Screen::Page | Screen::Notes)
    }
    // What the writer types into: the notes while they are shown, and else the story.
    pub fn pen(&mut self) -> &mut Editor {
        match &mut self.notes {
            Some(desk) if self.screen == Screen::Notes => &mut desk.editor,
            _ => &mut self.editor,
        }
    }
    pub fn sheet(&self) -> &Editor {
        match &self.notes {
            Some(desk) if self.screen == Screen::Notes => &desk.editor,
            _ => self.jotter.as_ref().map_or(&self.editor, |jot| &jot.page),
        }
    }
    // Whether typing changes the page that is shown.
    pub fn may_write(&self) -> bool {
        if self.screen != Screen::Notes {
            return self.writing();
        }
        let read = self.notes.as_ref().is_some_and(|desk| desk.why.is_none());
        read && self.book.as_ref().is_some_and(|o| o.book.may_change())
    }
    pub fn notes_unsaved(&self) -> bool {
        self.notes.as_ref().is_some_and(|desk| desk.dirty)
    }
    pub fn may_travel_notes(&self, back: bool) -> bool {
        self.notes.as_ref().is_some_and(|d| d.history.can(back))
    }

    pub fn notes_act(&mut self, act: Act) -> Task<Msg> {
        match act {
            Act::Open => self.open_notes(),
            _ if self.screen != Screen::Notes => {}
            Act::Turn(page) => {
                let open = |desk: &Desk| desk.page == page && desk.why.is_none();
                if self.notes.as_ref().is_some_and(open) {
                    self.focus = None;
                } else if self.put_down() {
                    self.show_notes(page);
                }
            }
            Act::List => self.focus = Some(self.notes_at()),
            // The keys stay where they are, also in the middle of a word.
            Act::Found(round, found) => {
                return if self.found(round, found) {
                    iced::advanced::widget::operate(shelf::Reveal::default())
                } else {
                    Task::none()
                };
            }
            Act::Leave => {
                if self.put_down() {
                    self.enter_page();
                    self.refused = None;
                    self.reveal = 2;
                }
            }
            Act::Retry => {
                if self.notes_unsaved() {
                    self.save_notes();
                } else if let Some(desk) = &self.notes {
                    self.show_notes(desk.page.clone());
                }
            }
        }
        self.settle()
    }
    // The story is saved first, so that only one thing is ever unsaved.
    fn open_notes(&mut self) {
        if self.screen != Screen::Page || self.ask.is_some() || self.book.is_none() {
            return;
        }
        if self.dirty && !self.save_book() {
            return;
        }
        self.clear_checkpoint();
        // What Ctrl+Z would do in the story is not so here.
        (self.said, self.said_until) = (None, None);
        self.close_peek();
        self.adding = None;
        self.composing = false;
        self.load_features();
        self.show_notes(self.notes_here());
        self.look();
    }
    // The notes of the book that is open, if they were opened before.
    fn desk(&self) -> Option<&Desk> {
        let (open, desk) = self.book.as_ref().zip(self.notes.as_ref())?;
        (desk.copy == open.dir && desk.folder == open.folder).then_some(desk)
    }
    // Reads a page. Its undo ends when another program changed it.
    fn show_notes(&mut self, page: Page) {
        if self.desk().is_none() {
            self.notes = None;
        }
        let Some(open) = &self.book else {
            return;
        };
        let new = || Desk::new(&open.dir, &open.folder);
        let desk = self.notes.get_or_insert_with(new);
        desk.leave();
        let last = (
            std::mem::take(&mut desk.editor),
            std::mem::take(&mut desk.history),
        );
        desk.visited.insert(desk.page.clone(), last);
        let known = desk.visited.remove(&page);
        let read = open.book.notes(&page).map_err(|error| error.to_string());
        let read = read.and_then(|file| {
            let chapter = Chapter::of_notes(&file).ok_or_else(String::new)?;
            Ok((file, chapter))
        });
        match read {
            Ok((file, chapter)) => {
                let same = known.filter(|(editor, _)| Desk::shows(editor, &file));
                let new = || (Editor::styled(chapter), History::default());
                (desk.editor, desk.history) = same.unwrap_or_else(new);
                (desk.saved, desk.why) = (file, None);
            }
            Err(error) => {
                desk.saved.clear();
                desk.why = Some(format!("{UNREAD} {error}").trim().into());
            }
        }
        desk.editor.set_unit(self.unit);
        desk.page = page;
        desk.dirty = false;
        (desk.failed, desk.beside) = (None, None);
        // Without a page to type on, the keys go to the buttons.
        let unread = desk.why.is_some();
        self.screen = Screen::Notes;
        self.focus = unread.then(|| self.notes_rows().len());
        self.refused = None;
        self.pages += 1;
        self.reveal = 2;
    }
    // Another program may have written the page while this window had no keyboard.
    fn refresh_notes(&mut self) -> bool {
        let Some((open, desk)) = self.book.as_ref().zip(self.notes.as_ref()) else {
            return false;
        };
        let same = match open.book.notes(&desk.page) {
            Ok(file) => desk.why.is_none() && Desk::shows(&desk.editor, &file),
            Err(_) => desk.why.is_some(),
        };
        if desk.dirty || same {
            return false;
        }
        let list = self.focus.filter(|at| *at < self.notes_rows().len());
        self.show_notes(desk.page.clone());
        self.focus = list.or(self.focus);
        true
    }

    // Whether the page may be left: nothing on it is unsaved now.
    fn put_down(&mut self) -> bool {
        !self.notes_unsaved() || self.save_notes()
    }
    // Recovery first, then the page itself.
    pub fn save_notes(&mut self) -> bool {
        self.protect_notes();
        self.write_notes()
    }
    fn protect_notes(&self) -> bool {
        let store = self.store.as_ref().zip(self.notes.as_ref());
        store.is_some_and(|(store, desk)| store.write(&desk.draft()).is_ok())
    }
    // Whether the words are safe: on their page, or at least in the recovery copy.
    pub fn flush_notes(&mut self) -> bool {
        let protected = self.protect_notes();
        self.write_notes() || protected
    }
    fn write_notes(&mut self) -> bool {
        let Some((open, desk)) = self.book.as_ref().zip(self.notes.as_mut()) else {
            return false;
        };
        let Some(html) = html(&desk.editor) else {
            return false;
        };
        match open.book.keep_notes(&desk.page, &html, &desk.saved) {
            Ok(kept) => {
                desk.saved = html;
                desk.dirty = false;
                desk.failed = None;
                if let Kept::Beside(name) = kept {
                    desk.beside = Some(format!(
                        "This page also changed in another program. \
                         That version is kept beside it as {name}."
                    ));
                }
                self.clear_checkpoint();
                true
            }
            Err(error) => {
                desk.failed = Some(error.to_string());
                false
            }
        }
    }
    fn notes_changed(&mut self) -> Task<Msg> {
        let Some(desk) = &mut self.notes else {
            return Task::none();
        };
        desk.dirty = html(&desk.editor).is_some_and(|html| html != desk.saved);
        if desk.dirty {
            return self.save_soon();
        }
        desk.failed = None;
        self.clear_checkpoint();
        Task::none()
    }

    // What is different while notes are shown. None is handled as everywhere else.
    pub fn in_notes(&mut self, msg: &Msg, confirm: &mut dyn FnMut() -> bool) -> Option<Task<Msg>> {
        match msg {
            Msg::Edit(action) => return Some(self.edit_notes(action.clone(), None)),
            Msg::EditCarried(action, transfer) => {
                return Some(self.edit_notes(action.clone(), Some(transfer)));
            }
            Msg::Undo | Msg::Redo => {
                let armed = self.travel_notes(matches!(msg, Msg::Undo));
                return Some(Task::batch([armed, self.settle()]));
            }
            Msg::Style(style) => {
                if self.may_write() {
                    let done = self.pen().toggle(*style);
                    let armed = self.note_notes(done);
                    return Some(Task::batch([armed, self.settle()]));
                }
            }
            // As in NEO, this is a snapshot of the story.
            Msg::Save => {
                if self.may_write() && self.put_down() {
                    self.keep_snapshot();
                }
            }
            Msg::Close => {
                let safe = !self.notes_unsaved()
                    || self.flush()
                    || self.store.is_none() && (self.save_notes() || confirm());
                if safe {
                    return None;
                }
            }
            Msg::New | Msg::Open | Msg::Shelf => return Some(self.leave_for(msg, confirm)),
            Msg::Refocused => {
                self.look();
                if !self.refresh_notes() {
                    return Some(Task::none());
                }
            }
            // These belong to the story.
            Msg::SaveAs | Msg::Goals | Msg::Darling(_) | Msg::Footnote => {}
            _ => return None,
        }
        Some(self.settle())
    }
    // Another book or the Bookshelf. Notes that cannot be saved are only given up after a
    // clear answer.
    fn leave_for(&mut self, msg: &Msg, confirm: &mut dyn FnMut() -> bool) -> Task<Msg> {
        let kept = self.put_down();
        if !kept && (matches!(msg, Msg::Shelf) || !confirm()) {
            return self.settle();
        }
        self.screen = Screen::Page;
        let task = self.handle(msg.clone(), confirm);
        if self.screen == Screen::Page && self.desk().is_some() {
            // No file was chosen.
            self.screen = Screen::Notes;
        } else if !kept {
            self.notes = None;
            self.clear_checkpoint();
        }
        Task::batch([task, self.settle()])
    }
    fn edit_notes(&mut self, action: Action, transfer: Option<&carried::Transfer>) -> Task<Msg> {
        // There is nothing to type on, and the keys stay on the buttons.
        if self.notes.as_ref().is_none_or(|desk| desk.why.is_some()) {
            return Task::none();
        }
        let editing = action.is_edit();
        if !matches!(action, Action::Scroll { .. }) {
            self.focus = None;
            self.held = false;
        }
        if editing && !self.may_write() {
            return Task::none();
        }
        if editing {
            self.hush();
        }
        let done = self.pen().apply_transfer(action, transfer, true);
        if editing {
            self.note_notes(done)
        } else {
            Task::none()
        }
    }
    // Puts the last edit into the page's own history.
    fn note_notes(&mut self, done: bool) -> Task<Msg> {
        self.refused = (!done).then(|| FIXED.into());
        let Some(desk) = self.notes.as_mut().filter(|_| done) else {
            return Task::none();
        };
        if let Some((before, from)) = desk.editor.take_step() {
            let id = desk.page.file();
            let at = |cursor: Cursor| Caret {
                id: id.clone(),
                cursor: Some(cursor),
            };
            let (from, to) = (at(from), at(desk.editor.cursor()));
            let after = desk.editor.chapter().cloned();
            desk.history.add(Step {
                notes: Vec::new(),
                chapters: vec![(id, Some(before), after)],
                edits: Vec::new(),
                back: Vec::new(),
                darlings: Vec::new(),
                darlings_back: Vec::new(),
                stickies: Vec::new(),
                stickies_back: Vec::new(),
                from,
                to,
                credit: Vec::new(),
                sprint: None,
                unit: self.unit,
            });
        }
        self.notes_changed()
    }
    fn travel_notes(&mut self, back: bool) -> Task<Msg> {
        self.refused = None;
        let Some(desk) = &mut self.notes else {
            return Task::none();
        };
        let Some(mut step) = desk.history.next(back) else {
            return Task::none();
        };
        if let Some((_, _, Some(after))) = step.chapters.pop() {
            let cursor = step.to.cursor.unwrap_or(desk.editor.cursor());
            desk.editor.become_chapter(after, cursor);
            desk.history.moved(back);
        }
        self.notes_changed()
    }
    // F6 goes between the list and the page, and Escape goes to the story.
    pub fn notes_key(
        &mut self,
        key: &Key,
        modifiers: Modifiers,
        repeat: bool,
    ) -> Option<Task<Msg>> {
        if self.screen != Screen::Notes || self.ask.is_some() {
            return None;
        }
        let Key::Named(key) = key else {
            return Some(self.settle());
        };
        let choices = self.notes_choices();
        let page = self.notes.as_ref().is_some_and(|desk| desk.why.is_none());
        let (rows, shown) = (self.notes_rows().len(), self.notes_at());
        let buttons = choices.len() - rows;
        let back = matches!(key, Named::ArrowUp | Named::ArrowLeft) || modifiers.shift();
        // The buttons go round. The list ends at its ends.
        let next = |at: usize| match at.checked_sub(rows) {
            Some(at) if back => rows + (at + buttons - 1) % buttons,
            Some(at) => rows + (at + 1) % buttons,
            None if back => at.saturating_sub(1),
            None => (at + 1).min(rows - 1),
        };
        self.focus = match (key, self.focus) {
            (Named::Escape, _) if self.composing => return Some(Task::none()),
            (Named::Escape, _) => return Some(self.update(Msg::Notes(Act::Leave))),
            (Named::F6, None) => Some(shown),
            (Named::F6, Some(_)) if page => None,
            (Named::F6, Some(at)) => Some(if at < rows { rows } else { shown }),
            // Tab takes the list as one step.
            (Named::Tab, Some(at)) if at < rows => {
                Some(if back { choices.len() - 1 } else { rows })
            }
            (Named::Tab, Some(at)) if back && at == rows => Some(shown),
            (Named::Tab, Some(at)) if !back && at + 1 == choices.len() => Some(shown),
            (Named::Home, Some(at)) if at < rows => Some(0),
            (Named::End, Some(at)) if at < rows => Some(rows - 1),
            (
                Named::Tab
                | Named::ArrowUp
                | Named::ArrowLeft
                | Named::ArrowDown
                | Named::ArrowRight,
                Some(at),
            ) => Some(next(at)),
            (Named::Enter | Named::Space, Some(at)) if !repeat => {
                self.focus = None;
                self.held = true;
                let msg = choices.into_iter().nth(at).map(|(_, msg)| msg);
                return msg.map(|msg| self.update(msg));
            }
            (_, focus) => focus,
        };
        Some(self.settle())
    }
    // The rows of the list, and then the buttons.
    pub fn notes_choices(&self) -> Vec<(String, Msg)> {
        let rows = self.notes_rows().into_iter();
        let rows = rows.map(|row| (row.label, Msg::Notes(Act::Turn(row.page))));
        rows.chain(self.notes_buttons()).collect()
    }
    fn notes_buttons(&self) -> Vec<(String, Msg)> {
        let own = |label: &str, act| (label.to_owned(), Msg::Notes(act));
        let desk = self.notes.as_ref();
        let again = desk.is_some_and(|d| d.failed.is_some() || d.why.is_some());
        let again = again.then(|| own("Retry", Act::Retry));
        again
            .into_iter()
            .chain([own("Close", Act::Leave)])
            .collect()
    }

    // Puts unsaved notes back on their page. True when their book cannot be found: then
    // the words wait on the page of the story, and Retry looks again.
    pub fn recover_notes(&mut self, draft: Draft) -> bool {
        let Draft::Notes {
            copy,
            folder,
            page,
            before,
            html,
            line,
            column,
        } = draft
        else {
            return false;
        };
        let Some(chapter) = Chapter::of_notes(&html) else {
            return false;
        };
        let editor = studio::at(Editor::styled(chapter), line, column);
        let owner = self.library.copies().find(|(_, known)| *known == copy);
        let owner = owner.map(|(owner, _)| owner);
        let ready = self.open_folder(&copy, &folder).is_ok();
        if let Some(owner) = owner.filter(|_| ready) {
            self.dirty = false;
            self.open_copied(owner, &folder);
        }
        let Some(open) = self.book.as_ref().filter(|_| ready && owner.is_some()) else {
            self.turn(editor);
            self.lost = Some(studio::Lost::notes(copy, folder, page, before));
            return true;
        };
        // The words may have reached the page before NeoFlash was stopped.
        if open.book.notes(&page).is_ok_and(|now| now == html) {
            self.notes = None;
            return false;
        }
        self.load_features();
        self.show_notes(page);
        self.look();
        if let Some(desk) = &mut self.notes {
            (desk.editor, desk.history) = (editor, History::default());
            (desk.saved, desk.why, desk.dirty) = (before, None, true);
            desk.editor.set_unit(self.unit);
            self.focus = None;
        }
        self.protect_notes();
        false
    }

    // What is said about the page, and whether it is more than its state.
    fn notes_status(&self, desk: &Desk) -> (String, bool) {
        let closed = self.book.as_ref().and_then(|open| open.book.closed());
        let failed = desk.failed.as_ref();
        let failed = failed.map(|why| format!("Notes not saved · {why}"));
        let own = failed
            .or_else(|| desk.why.clone())
            .or_else(|| self.refused.clone())
            .or_else(|| desk.beside.clone());
        match (own, closed) {
            (Some(own), _) => (own, true),
            (None, Some(why)) => (format!("Reading only · {why}"), false),
            (None, None) => {
                let state = if desk.dirty {
                    "Unsaved changes"
                } else {
                    "Saved"
                };
                let state = self.notice.unwrap_or(state);
                let said = self.said.as_deref().map(menu::keys_here);
                let strong = desk.dirty && said.is_none();
                (said.unwrap_or(state.into()), strong)
            }
        }
    }
    pub fn notes_view(&self) -> Element<'_, Msg> {
        let Some(desk) = &self.notes else {
            return space().into();
        };
        let colours = self.paint();
        let (says, strong) = self.notes_status(desk);
        let says = text(says).size(14);
        let says = says.color(if strong { colours.accent } else { colours.soft });
        let rows = self.notes_rows().len();
        let at = self.focus.and_then(|at| at.checked_sub(rows));
        let head = self.old_head("Notes".into(), says.into(), self.notes_buttons(), at);
        let hint = match &desk.page {
            _ if !self.may_write() => "",
            Page::Book => "Notes for the whole book",
            Page::Chapter(_) => "Notes for this chapter",
        };
        let name = container(self.notes_heading(&desk.page)).padding(iced::padding::bottom(22));
        let page: Element<'_, Msg> = match desk.why {
            Some(_) => text(UNREAD).size(17).color(colours.soft).into(),
            None => self.written(&desk.editor, hint),
        };
        let paper = self.paper(column![name, page].into(), true);
        column![self.strip(), head, row![self.notes_list(), paper]].into()
    }
}
#[cfg(test)]
#[path = "notes_page_tests.rs"]
mod tests;
