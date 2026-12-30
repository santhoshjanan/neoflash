use super::*;
use crate::menu;
use crate::neo::Overview;
use crate::shelves::{self, Item};
use crate::theme::Palette;
use crate::typography::{ENGLISH, INDIC, SIZES};
use iced::advanced::input_method;
use iced::advanced::widget::operation::{
    Operation, Outcome,
    scrollable::{Scrollable, scroll_to},
};
use iced::widget::image;
use iced::widget::{center, column, opaque, scrollable, stack};
use iced::{Border, event, widget::text::Wrapping};
use iced::{Rectangle, Vector, widget::Id};
use keyboard::{Key, key::Named};
use std::sync::atomic::Ordering;
use unicode_segmentation::UnicodeSegmentation;

const NIGHT: Color = color!(0x1c1d1b);
const CARD: Color = color!(0x252623);
const CREAM: Color = color!(0xf6f1e7);
const SOFT: Color = color!(0xc5c4ba);
const GOLD: Color = color!(0xe3b367);
const RAIL: Color = color!(0x70563b);
const ALERT: Color = color!(0xf0b49e);
const GREY: Color = color!(0x4a4a46);
// Text width inside a cover.
const COVER: f32 = 128.;
const CLOTH: [Color; 5] = [
    color!(0x23484a),
    color!(0x5a2f33),
    color!(0x2f3c5a),
    color!(0x4d4226),
    color!(0x36482f),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Page,
    Shelf,
    // Earlier versions of the book on the page.
    Versions,
    // What was set aside from it.
    Darlings,
    // Its open sticky notes.
    Stickies,
    Notes,
}
// A question that waits in front of the current screen.
// The list that a book's actions show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choices {
    Book,
    // The shelves to move to.
    Moves,
    Cover,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    Leave,
    Missing(BookId, Option<String>),
    Problem(String),
    Shortcuts,
    About,
    Typography,
    Import {
        source: PathBuf,
        destination: PathBuf,
        state: Import,
    },
    // The chosen folder is not a NEO library.
    Refused(String),
    NotMade(String),
    // What to do with a book, or why nothing can be done.
    Actions {
        item: Item,
        list: Choices,
        failed: Option<String>,
    },
    // Asked before the book's copy of a picture is deleted.
    RemoveArt {
        item: Item,
    },
    // The name of a new shelf, or a new name for one.
    ShelfName {
        from: Option<String>,
        typed: String,
        // The book that goes to the new shelf.
        then: Option<Item>,
        failed: Option<String>,
    },
    ShelfActions {
        name: String,
        failed: Option<String>,
    },
    DeleteShelf {
        name: String,
        failed: Option<String>,
    },
    Options {
        // As shown, saved or not.
        architect: bool,
        failed: Option<String>,
        // What could not be saved as the thing to count.
        count: Option<progress::Unit>,
        // The same for a part of NEO that can be on or off.
        part: Option<(options::Part, bool)>,
        // Where the focus was.
        back: Option<usize>,
    },
    // Whether to bring back a chapter, or the whole book, as it was then.
    Restore {
        name: String,
        chapter: Option<String>,
        // The chapters that leave and have notes.
        noted: Vec<String>,
        failed: Option<String>,
    },
    // Whether to take a chapter with writing out of the book.
    Remove {
        id: String,
        story: bool,
        // Its name and length, and what goes to Darlings.
        lines: Vec<String>,
        // Asked from the page, where the keys go back to.
        page: bool,
    },
    // Whether to delete this Darling.
    Forever {
        id: String,
    },
    // Whether to count something else, asked from Options.
    Count {
        to: progress::Unit,
        back: Option<usize>,
    },
    Goals {
        // The daily goal, the book's and the sprint's target, as typed.
        typed: [String; 3],
        // Whether a sprint was refused because its target is too small.
        small: bool,
        // The chosen day of the chart, and whether its table is open.
        day: usize,
        table: bool,
        back: Option<usize>,
    },
    Setup {
        looks: bool,
        // Whether it was Skip that could not be saved.
        skipped: bool,
        failed: Option<String>,
    },
    Outline {
        // The line the keyboard is on, and its words as typed.
        at: outline::At,
        words: String,
        // Whether the last change took the last letter.
        emptied: bool,
        // Whether this visit to the line has made a step already.
        saved: bool,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Import {
    Ready,
    Copying,
    Failed(String),
}

fn explain(error: &io::Error) -> String {
    if error.kind() == io::ErrorKind::InvalidData {
        "This file is not readable as UTF-8 text. Nothing was added or changed.".into()
    } else {
        error.to_string()
    }
}

// The chapter list, or what stands in its place.
pub fn in_list(msg: &Msg) -> bool {
    matches!(
        msg,
        Msg::OpenChapter(_)
            | Msg::TitlePage
            | Msg::AddAt(_)
            | Msg::Add(_)
            | Msg::AddCancel
            | Msg::KeepChapters
    )
}
impl App {
    // Another window holds the recovery slot, or local storage is unavailable.
    pub fn detached(dir: Option<&Path>) -> Self {
        let mut app = Self {
            notice: Some("Manual save only"),
            library: dir
                .and_then(|dir| Library::load(dir).ok())
                .unwrap_or_default(),
            ..Self::default()
        };
        app.save_list();
        app.shelved = dir
            .and_then(|dir| shelves::load(dir).ok())
            .unwrap_or_default();
        app.enter_shelf();
        app
    }
    pub fn load_list(&mut self, dir: &Path) {
        match Library::load(dir) {
            Ok(library) => self.library = library,
            Err(error) => self.report_list(dir, &error),
        }
    }
    fn report_list(&mut self, dir: &Path, error: &io::Error) {
        self.shelf_problem = Some(if error.kind() == io::ErrorKind::InvalidData {
            format!(
                "The Bookshelf list is damaged and was left unchanged. Move the file “bookshelf” out of {}, then Retry.",
                dir.display()
            )
        } else {
            format!("Bookshelf not saved. {error}")
        });
    }
    fn save_list(&mut self) {
        let Some(dir) = self.settings_dir.clone() else {
            self.shelf_problem = Some(
                "This window cannot save the Bookshelf. Another NeoFlash window may be open."
                    .into(),
            );
            return;
        };
        self.shelf_problem = None;
        if let Err(error) = self.library.store(&dir) {
            let error = Library::load(&dir).err().unwrap_or(error);
            self.report_list(&dir, &error);
        }
    }
    pub fn retry_list(&mut self) {
        if let Some(dir) = self.settings_dir.clone() {
            self.shelf_problem = None;
            if let Err(error) = self.library.retry(&dir) {
                self.report_list(&dir, &error);
            }
        }
        if self.screen == Screen::Shelf {
            self.enter_shelf();
        }
    }
    // Called only after the file itself was opened or saved.
    pub fn list(&mut self, path: &Path) {
        match self.library.register(path) {
            Ok(_) => self.save_list(),
            Err(error) => self.shelf_problem = Some(format!("Bookshelf not saved. {error}")),
        }
    }
    pub fn enter_page(&mut self) {
        self.screen = Screen::Page;
        self.ask = None;
        self.focus = None;
    }
    pub fn enter_shelf(&mut self) {
        self.leave_sprint();
        self.screen = Screen::Shelf;
        self.ask = None;
        self.front = None;
        // The covers are about to change under the pointer.
        self.shelf_point = None;
        self.shelf_held = None;
        self.rescan();
        let read = self.book.as_ref().map(|o| (o.owner, o.folder.clone()));
        if let Some(read) = read
            && self.focus_on(|msg| {
                matches!(msg, Msg::OpenCopied(id, folder) if *id == read.0 && *folder == read.1)
            })
        {
            return;
        }
        let path = self.doc.path.as_deref();
        let current = self.library.books().find(|(_, known)| Some(*known) == path);
        let current = current.map(|(id, _)| id);
        self.focus_book(current);
    }
    // Looks again at what the shelves hold.
    fn rescan(&mut self) {
        self.missing = self
            .library
            .books()
            .filter(|(_, path)| !path.is_file())
            .map(|(id, _)| id)
            .collect();
        self.copies = self
            .library
            .copies()
            .map(|(id, dir)| (id, neo::overview(dir).ok()))
            .collect();
        self.load_shelved();
    }
    // What NeoFlash itself keeps about the shelves.
    fn load_shelved(&mut self) {
        let Some(dir) = &self.settings_dir else {
            return;
        };
        let loaded = shelves::load(dir);
        self.shelves_failed = loaded.is_err().then(|| {
            format!(
                "Shelf places could not be read, so linked files are on Works in Progress. The file “shelves” in {} was left unchanged.",
                dir.display()
            )
        });
        self.shelved = loaded.unwrap_or_default();
    }
    // The one set of shelves, from every library and the linked files.
    fn combined(&self) -> Vec<shelves::Combined> {
        let files = self.library.books();
        let files: Vec<_> = files.map(|(id, path)| (id, path.to_owned())).collect();
        shelves::combine(&self.shelved, &files, &self.copies)
    }
    // A cover as the keyboard finds it.
    fn on_shelf(&self, item: &Item) -> (String, Msg) {
        match item {
            Item::File(id) | Item::Gone(id) => (self.library.title(*id), Msg::OpenBook(*id)),
            Item::Book(id, folder) => {
                let found = self.copies.iter().filter(|(known, _)| known == id);
                let shelves = found.flat_map(|(_, found)| found).flat_map(|f| &f.shelves);
                let mut books = shelves.flat_map(|shelf| &shelf.books);
                let book = books.find(|book| book.folder == *folder);
                let title = book.map(|book| book.title.clone()).unwrap_or_default();
                (title, Msg::OpenCopied(*id, folder.clone()))
            }
        }
    }
    // What a cover stands for, where this window can move it.
    fn item_of(&self, msg: &Msg) -> Option<Item> {
        self.settings_dir.as_ref()?;
        match msg {
            Msg::OpenBook(id) if !self.library.is_copy(*id) => Some(Item::File(*id)),
            Msg::OpenCopied(id, folder) => Some(Item::Book(*id, folder.clone())),
            _ => None,
        }
    }
    fn shelf_holding(&self, item: &Item) -> Option<shelves::Combined> {
        let mut all = self.combined().into_iter();
        all.find(|shelf| shelf.items.contains(item))
    }
    pub fn cannot_move(&self, item: &Item) -> Option<String> {
        if self.shelf_holding(item).is_some_and(|shelf| shelf.bound) {
            return Some(
                "NEO made one book of this shelf, so its books stay where they are.".into(),
            );
        }
        match item {
            Item::Book(id, _) => {
                let dir = self.library.path(*id)?;
                if !import::is_marked(dir) {
                    return Some(
                        "This library is for reading only, so its books stay where they are."
                            .into(),
                    );
                }
                own::read(dir).err().map(|error| error.to_string())
            }
            _ => {
                let dir = self.settings_dir.as_deref()?;
                shelves::load(dir).err().map(|error| error.to_string())
            }
        }
    }
    pub fn open_actions(&mut self, item: Item) {
        if self.screen != Screen::Shelf || self.ask.is_some() {
            return;
        }
        let failed = self.cannot_move(&item);
        self.ask = Some(Ask::Actions {
            item,
            list: Choices::Book,
            failed,
        });
        self.focus = Some(0);
    }
    pub fn list_covers(&mut self) {
        if let Some(Ask::Actions { list, .. }) = &mut self.ask {
            *list = Choices::Cover;
            self.focus = Some(0);
        }
    }
    pub fn list_moves(&mut self) {
        if let Some(Ask::Actions { list, .. }) = &mut self.ask {
            *list = Choices::Moves;
            self.focus = Some(0);
        }
    }
    // One file is written: the library's list, or NeoFlash's note of text files.
    pub fn move_to(&mut self, shelf: &str) {
        let Some(Ask::Actions { item, .. }) = &self.ask else {
            return;
        };
        let item = item.clone();
        if let Err(why) = self.write_move(&item, shelf) {
            self.ask = Some(Ask::Actions {
                item,
                list: Choices::Book,
                failed: Some(format!("Not moved. {why}")),
            });
            self.focus = Some(0);
            return;
        }
        self.enter_shelf();
        self.focus_item(&item);
    }
    fn write_move(&self, item: &Item, shelf: &str) -> Result<(), String> {
        if let Some(why) = self.cannot_move(item) {
            return Err(why);
        }
        let said = |error: io::Error| error.to_string();
        match item {
            Item::File(id) => {
                let (Some(dir), Some(file)) =
                    (self.settings_dir.as_deref(), self.library.path(*id))
                else {
                    return Err("The file is no longer on the Bookshelf.".into());
                };
                let mut kept = shelves::load(dir).map_err(said)?;
                kept.place(file, shelf);
                shelves::save(dir, &kept).map_err(said)
            }
            Item::Book(id, folder) => {
                let Some(dir) = self.library.path(*id) else {
                    return Err("The library is no longer on the Bookshelf.".into());
                };
                // Read again, so what another program wrote is kept.
                let mut list = own::read(dir).map_err(said)?;
                if !shelves::move_in(&mut list, folder, shelf) {
                    return Err("The book is no longer on that shelf.".into());
                }
                own::write(dir, &list).map_err(said)
            }
            Item::Gone(_) => Err("The library was not found.".into()),
        }
    }
    pub fn focus_item(&mut self, item: &Item) {
        let wanted = item.clone();
        let found = self.controls().iter().position(|(_, msg)| {
            matches!((msg, &wanted), (Msg::OpenBook(a), Item::File(b)) if a == b)
                || matches!((msg, &wanted), (Msg::OpenCopied(a, f), Item::Book(b, g)) if a == b && f == g)
        });
        self.focus = found.or(self.focus);
    }
    fn action_choices(&self, item: &Item, list: Choices, failed: bool) -> Vec<(String, Msg)> {
        let own = |label: &str, msg| (label.to_owned(), msg);
        if failed {
            return vec![own("Close", Msg::Stay)];
        }
        let now = self.shelf_holding(item).map(|shelf| shelf.name);
        let now = now.unwrap_or_default();
        let mut all = Vec::new();
        match list {
            Choices::Moves => {
                let shelves = self.combined().into_iter();
                for shelf in shelves.filter(|shelf| !shelf.bound && shelf.name != now) {
                    all.push((shelf.name.clone(), Msg::MoveTo(shelf.name)));
                }
                all.push(own("New shelf", Msg::NewShelf));
            }
            Choices::Cover => all = self.cover_choices(item),
            Choices::Book => {
                all.push(if now == shelves::DONE {
                    own(
                        "Return to Works in Progress",
                        Msg::MoveTo(shelves::PROGRESS.into()),
                    )
                } else {
                    own("Mark as completed", Msg::MoveTo(shelves::DONE.into()))
                });
                all.push(own("Move to…", Msg::MoveList));
                // Only where there is a picture to change. A text file has
                // one choice, so it needs no list of its own.
                if self.seed(item).is_some() {
                    all.push(match item {
                        Item::Book(..) => own("Cover…", Msg::CoverList),
                        _ => own("New cover", Msg::NewCover),
                    });
                }
            }
        }
        all.push(own("Cancel", Msg::Stay));
        all
    }
    // Whether the shelf is one of the writer's, whose name can change.
    fn editable(&self, name: &str) -> bool {
        let default = name == shelves::PROGRESS || name == shelves::DONE;
        !default && self.combined().iter().any(|s| !s.bound && s.name == name)
    }
    fn focus_shelf(&mut self, name: &str) {
        self.focus_on(|msg| matches!(msg, Msg::ShelfName(known) if known == name));
    }
    pub fn open_shelf_actions(&mut self, name: &str) {
        if self.screen != Screen::Shelf || self.ask.is_some() {
            return;
        }
        self.focus_shelf(name);
        // A second window changes nothing.
        if self.settings_dir.is_some() {
            self.ask = Some(Ask::ShelfActions {
                name: name.to_owned(),
                failed: None,
            });
            self.focus = Some(0);
        }
    }
    fn shelf_choices(&self, name: &str, failed: bool) -> Vec<(String, Msg)> {
        let own = |label: &str, msg| (label.to_owned(), msg);
        if failed {
            return vec![own("Close", Msg::Stay)];
        }
        let mut names: Vec<_> = self.combined().into_iter().map(|s| s.name).collect();
        names.dedup();
        let at = names.iter().position(|known| known == name);
        let editable = self.editable(name);
        let mut all = Vec::new();
        if editable {
            all.push(own("Rename shelf", Msg::RenameShelf(name.into())));
        }
        if at.is_some_and(|at| at > 0) {
            all.push(own("Move shelf up", Msg::MoveShelf(name.into(), true)));
        }
        if at.is_some_and(|at| at + 1 < names.len()) {
            all.push(own("Move shelf down", Msg::MoveShelf(name.into(), false)));
        }
        if editable {
            all.push(own("Delete shelf", Msg::DeleteShelf(name.into())));
        }
        all.push(own("Cancel", Msg::Stay));
        all
    }
    // The field, Cancel and the button that does it.
    fn name_choices(&self, from: Option<&str>) -> Vec<(String, Msg)> {
        let done = if from.is_some() {
            "Rename shelf"
        } else {
            "New shelf"
        };
        [
            ("Name", Msg::ShelfNameDone),
            ("Cancel", Msg::Stay),
            (done, Msg::ShelfNameDone),
        ]
        .map(|(label, msg)| (label.to_owned(), msg))
        .into()
    }
    pub fn ask_new_shelf(&mut self) {
        if self.screen != Screen::Shelf || self.settings_dir.is_none() {
            return;
        }
        let then = match self.ask.take() {
            Some(Ask::Actions { item, .. }) => Some(item),
            _ => None,
        };
        self.ask = Some(Ask::ShelfName {
            from: None,
            typed: String::new(),
            then,
            failed: None,
        });
        self.focus = Some(0);
    }
    pub fn ask_rename(&mut self, name: &str) {
        self.ask = Some(Ask::ShelfName {
            from: Some(name.to_owned()),
            typed: name.to_owned(),
            then: None,
            failed: None,
        });
        self.focus = Some(0);
    }
    pub fn ask_delete_shelf(&mut self, name: &str) {
        self.ask = Some(Ask::DeleteShelf {
            name: name.to_owned(),
            failed: None,
        });
        // Cancel.
        self.focus = Some(0);
    }
    fn kept_shelves(&self) -> Result<(PathBuf, shelves::Kept), String> {
        let dir = self.settings_dir.clone();
        let dir = dir.ok_or("This window cannot change the shelves.")?;
        let kept = shelves::load(&dir).map_err(|error| error.to_string())?;
        Ok((dir, kept))
    }
    // Writes every library that has the shelf, one by one.
    fn change_libraries(
        &self,
        name: &str,
        change: impl Fn(&mut serde_json::Value) -> bool,
    ) -> Result<(), String> {
        let mut missed = Vec::new();
        for (id, dir) in self.library.copies() {
            let Ok(found) = neo::overview(dir) else {
                continue;
            };
            if !found.shelves.iter().any(|s| !s.bound && s.name == name) {
                continue;
            }
            let written = import::is_marked(dir)
                && own::read(dir)
                    .and_then(|mut list| {
                        if change(&mut list) {
                            own::write(dir, &list)?;
                        }
                        Ok(())
                    })
                    .is_ok();
            if !written {
                missed.push(self.library.title(id));
            }
        }
        if missed.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "These libraries could not be written: {}.",
                missed.join(", ")
            ))
        }
    }
    pub fn name_shelf(&mut self) {
        let Some(Ask::ShelfName {
            from, typed, then, ..
        }) = self.ask.clone()
        else {
            return;
        };
        let done = match &from {
            Some(from) => self.rename_shelf(from, &typed),
            None => self.make_shelf(&typed),
        };
        let name = match done {
            Ok(name) => name,
            Err(why) => {
                self.ask = Some(Ask::ShelfName {
                    from,
                    typed,
                    then,
                    failed: Some(why),
                });
                self.focus = Some(0);
                // Some libraries may have changed.
                self.rescan();
                return;
            }
        };
        self.ask = None;
        self.enter_shelf();
        match then {
            Some(item) => {
                self.ask = Some(Ask::Actions {
                    item,
                    list: Choices::Moves,
                    failed: None,
                });
                self.move_to(&name);
            }
            None => self.focus_shelf(&name),
        }
    }
    fn make_shelf(&self, typed: &str) -> Result<String, String> {
        let all = self.combined();
        let name = shelves::check_name(&all, typed)?;
        let (dir, mut kept) = self.kept_shelves()?;
        kept.make(&all, &name);
        shelves::save(&dir, &kept).map_err(|error| error.to_string())?;
        Ok(name)
    }
    fn rename_shelf(&self, from: &str, typed: &str) -> Result<String, String> {
        let to = typed.trim().to_owned();
        if to == from {
            return Ok(to);
        }
        let all = self.combined();
        let (dir, mut kept) = self.kept_shelves()?;
        // The same rename again finishes one that did not reach every library.
        let again = Some((from.to_owned(), to.clone()));
        if kept.renaming != again {
            shelves::check_name(&all, &to)?;
        }
        let changed = self.change_libraries(from, |list| shelves::rename_in(list, from, &to));
        let save =
            |kept: &shelves::Kept| shelves::save(&dir, kept).map_err(|error| error.to_string());
        kept.ordered(&all);
        match changed {
            Ok(()) => {
                kept.rename(from, &to);
                save(&kept)?;
                Ok(to)
            }
            Err(why) => {
                // Both names show, side by side.
                kept.order.retain(|known| *known != to);
                let at = kept.order.iter().position(|known| known == from);
                let at = at.map_or(kept.order.len(), |at| at + 1);
                kept.order.insert(at, to);
                kept.renaming = again;
                save(&kept)?;
                Err(format!("{why} Rename the shelf again to finish."))
            }
        }
    }
    pub fn move_shelf(&mut self, name: &str, up: bool) {
        let all = self.combined();
        let moved = self.kept_shelves().and_then(|(dir, mut kept)| {
            if kept.shift(&all, name, up) {
                shelves::save(&dir, &kept).map_err(|error| error.to_string())?;
            }
            Ok(())
        });
        if let Err(why) = moved {
            self.ask = Some(Ask::ShelfActions {
                name: name.to_owned(),
                failed: Some(format!("Not moved. {why}")),
            });
            self.focus = Some(0);
            return;
        }
        self.enter_shelf();
        self.focus_shelf(name);
    }
    pub fn delete_shelf(&mut self) {
        let Some(Ask::DeleteShelf { name, .. }) = self.ask.clone() else {
            return;
        };
        let done = self.kept_shelves().and_then(|(dir, mut kept)| {
            self.change_libraries(&name, |list| shelves::delete_in(list, &name))
                .map_err(|why| format!("{why} Delete the shelf again to finish."))?;
            kept.forget(&name);
            shelves::save(&dir, &kept).map_err(|error| error.to_string())
        });
        if let Err(why) = done {
            self.rescan();
            self.ask = Some(Ask::DeleteShelf {
                name,
                failed: Some(why),
            });
            self.focus = Some(0);
            return;
        }
        self.enter_shelf();
        self.focus_shelf(shelves::PROGRESS);
    }
    // The given book or copy, else the first book, else New book.
    fn focus_book(&mut self, id: Option<BookId>) {
        let book = |msg: &Msg| match msg {
            Msg::OpenBook(id) | Msg::OpenCopied(id, _) => Some(*id),
            _ => None,
        };
        if !self.focus_on(|msg| id.is_some() && book(msg) == id)
            && !self.focus_on(|msg| book(msg).is_some())
        {
            self.focus_on(|msg| matches!(msg, Msg::New));
        }
    }
    pub fn focus_on(&mut self, wanted: impl Fn(&Msg) -> bool) -> bool {
        let found = self.controls().iter().position(|(_, msg)| wanted(msg));
        self.focus = found.or(self.focus);
        found.is_some()
    }
    fn can_retry(&self) -> bool {
        let title = self.naming.as_ref().is_some_and(|n| n.failed.is_some());
        let front = self.front.as_ref().is_some_and(|f| f.failed.is_some());
        let title = title || front;
        let list = self.shelf_problem.is_some() && self.settings_dir.is_some();
        list || self.goals_failed.is_some()
            || self.screen == Screen::Page
                && (self.failed.is_some() || self.lost.is_some() || title)
    }
    pub fn request_shelf(&mut self) {
        let kept = !self.dirty || self.book.is_some() && self.save_book();
        if kept {
            self.enter_shelf();
        } else if self.book.is_none() {
            self.ask = Some(Ask::Leave);
            self.focus = Some(1);
        }
    }
    pub fn stay(&mut self) {
        let asked = self.ask.take();
        if let Some(Ask::Count { to, back }) = asked {
            return self.keep_count(to, back);
        }
        if let Some(Ask::Goals { typed, .. }) = &asked {
            self.note_wrong_goals(typed);
        }
        if let Some(Ask::Options { back, .. } | Ask::Goals { back, .. }) = asked {
            self.focus = back;
        } else if let Some(Ask::Remove { id, page, .. }) = asked {
            self.focus = None;
            if !page {
                self.focus_entry(&id);
            }
        } else if let Some(Ask::Actions { item, .. } | Ask::RemoveArt { item }) = asked {
            self.enter_shelf();
            self.focus_item(&item);
        } else if let Some(
            Ask::ShelfActions { name, .. }
            | Ask::DeleteShelf { name, .. }
            | Ask::ShelfName {
                from: Some(name), ..
            },
        ) = asked
        {
            self.enter_shelf();
            self.focus_shelf(&name);
        } else if let Some(Ask::ShelfName { then, .. }) = asked {
            self.enter_shelf();
            match then {
                Some(item) => self.focus_item(&item),
                None => {
                    self.focus_on(|msg| matches!(msg, Msg::NewShelf));
                }
            }
        } else if self.screen != Screen::Shelf {
            self.focus = None;
        } else if let Some(Ask::Missing(id, _)) = asked {
            self.focus_book(Some(id));
        } else {
            self.enter_shelf();
            if matches!(asked, Some(Ask::Import { .. } | Ask::Refused(_))) {
                self.focus_on(|msg| matches!(msg, Msg::Import));
            }
        }
    }
    pub fn leave(&mut self, choose: impl FnOnce(bool) -> Option<PathBuf>) -> io::Result<()> {
        self.stay();
        if self.dirty {
            self.file(Msg::Save, choose)?;
        }
        if !self.dirty {
            self.enter_shelf();
            // A recovered draft came before it.
            self.welcome();
        }
        Ok(())
    }
    pub fn open_book(&mut self, id: BookId) {
        if self.dirty {
            return self.request_shelf();
        }
        let Some(path) = self.library.path(id).map(Path::to_owned) else {
            return;
        };
        if self.library.is_copy(id) {
            self.enter_shelf();
            self.focus_book(Some(id));
            if neo::recognise(&path).is_err() {
                self.ask_missing(id, None);
            }
            return;
        }
        match Document::open(&path) {
            Ok(doc) => self.show(doc),
            Err(_) if !path.is_file() => {
                if !self.missing.contains(&id) {
                    self.missing.push(id);
                }
                self.ask_missing(id, None);
            }
            Err(error) => {
                self.ask = Some(Ask::Problem(explain(&error)));
                self.focus = Some(0);
            }
        }
    }
    // An unchanged file keeps its undo history and caret.
    pub fn show(&mut self, doc: Document) {
        self.leave_sprint();
        // A blank chapter is not a blank file.
        let fresh = self.doc.path != doc.path
            || self.editor.text() != doc.text
            || self.editor.chapter().is_some();
        if fresh {
            self.turn(Editor::new(&doc.text));
        }
        self.doc = doc;
        let path = self.doc.path.as_ref().filter(|_| fresh);
        if let Some(Spot::Text { line, column, .. }) =
            self.stored(|spot| matches!(spot, Spot::Text { path: p, .. } if Some(p) == path))
        {
            self.move_caret(line, column);
        }
        self.history.clear();
        self.book = None;
        self.lost = None;
        self.dirty = false;
        self.clear_checkpoint();
        self.enter_page();
    }
    // Makes a book in NeoFlash's own library and opens it. A draft that was
    // given up is only cleared once the book is there.
    pub fn new_book(&mut self) {
        let Some(home) = self.own_home.clone() else {
            return;
        };
        let made = own::ensure(&home).and_then(|dir| {
            let folder = own::new_book(&dir)?;
            Ok((dir, folder))
        });
        let (dir, folder) = match made {
            Ok(made) => made,
            Err(why) => {
                self.ask = Some(Ask::NotMade(why));
                self.focus = Some(0);
                return;
            }
        };
        match self.library.add_copy(&dir) {
            Ok(id) => {
                self.save_list();
                self.clear_checkpoint();
                self.dirty = false;
                self.open_copied(id, &folder);
                // An Architect starts in the outline.
                if neo::json(&dir, "library.json").is_some_and(|s| s["writingStyle"] == "plotter") {
                    self.open_outline();
                }
            }
            Err(error) => {
                self.ask = Some(Ask::NotMade(error.to_string()));
                self.focus = Some(0);
            }
        }
    }
    // Whether this shelf is NeoFlash's own library.
    pub fn open_copied(&mut self, id: BookId, folder: &str) {
        if self.dirty {
            return self.request_shelf();
        }
        let Some(dir) = self.library.path(id).map(Path::to_owned) else {
            return;
        };
        match self.read_copied(id, &dir, folder) {
            Ok(()) => {}
            Err(_) if neo::recognise(&dir).is_err() => self.ask_missing(id, None),
            Err(error) => {
                self.ask = Some(Ask::Problem(error.to_string()));
                self.focus = Some(0);
            }
        }
    }
    fn ask_missing(&mut self, id: BookId, problem: Option<String>) {
        self.ask = Some(Ask::Missing(id, problem));
        self.focus = Some(0);
    }
    pub fn locate(&mut self, id: BookId, choose: impl FnOnce(bool) -> Option<PathBuf>) {
        let Some(path) = choose(true) else {
            return;
        };
        if self.library.is_copy(id) {
            match neo::recognise(&path).and_then(|()| self.library.rebind(id, &path)) {
                Ok(()) => {
                    self.save_list();
                    self.enter_shelf();
                    self.focus_book(Some(id));
                }
                Err(error) => self.ask_missing(id, Some(error.to_string())),
            }
            return;
        }
        let old = self.library.path(id).map(Path::to_owned);
        let found = Document::open(&path).and_then(|doc| {
            self.library.rebind(id, &path)?;
            Ok(doc)
        });
        match found {
            Ok(doc) => {
                self.save_list();
                if let (Some(old), Some(new)) = (old, self.library.path(id).map(Path::to_owned))
                    && old != new
                {
                    self.follow_file(&old, &new);
                }
                self.show(doc);
            }
            Err(error) => self.ask_missing(id, Some(explain(&error))),
        }
    }
    pub fn remove(&mut self, id: BookId) {
        self.library.remove(id);
        self.save_list();
        self.enter_shelf();
    }

    // Asks for a NEO library, then shows where its copy will go.
    pub fn begin_import(
        &mut self,
        home: io::Result<PathBuf>,
        choose: impl FnOnce() -> Option<PathBuf>,
    ) {
        if self.settings_dir.is_none() || self.copying.is_some() {
            return;
        }
        let Some(source) = choose() else {
            return;
        };
        match neo::recognise(&source).and(home) {
            Ok(home) => {
                self.ask = Some(Ask::Import {
                    destination: import::proposal(&source, &home),
                    source,
                    state: Import::Ready,
                });
                self.focus = Some(2);
            }
            Err(error) => {
                self.ask = Some(Ask::Refused(error.to_string()));
                self.focus = Some(0);
            }
        }
    }
    pub fn change_place(&mut self, choose: impl FnOnce() -> Option<PathBuf>) {
        if let Some(Ask::Import {
            source,
            destination,
            state,
        }) = &mut self.ask
            && *state != Import::Copying
            && let Some(parent) = choose()
        {
            *destination = import::proposal(source, &parent);
            *state = Import::Ready;
            self.focus = Some(2);
        }
    }
    pub fn start_import(&mut self) -> Task<Msg> {
        let Some(Ask::Import {
            source,
            destination,
            state,
        }) = &mut self.ask
        else {
            return Task::none();
        };
        if *state == Import::Copying {
            return Task::none();
        }
        *state = Import::Copying;
        self.focus = Some(0);
        let (source, destination) = (source.clone(), destination.clone());
        let cancel = Arc::new(AtomicBool::new(false));
        self.copying = Some(cancel.clone());
        Task::perform(
            async move {
                let (send, recv) = iced::futures::channel::oneshot::channel();
                std::thread::spawn(move || {
                    let result = import::copy(&source, &destination, &cancel);
                    let _ = send.send(result.map_err(|error| error.to_string()));
                });
                recv.await
                    .unwrap_or_else(|_| Err("The copy stopped unexpectedly.".into()))
            },
            Msg::Imported,
        )
    }
    // A running copy cleans up first, then reports back.
    pub fn cancel_import(&mut self) {
        match &self.copying {
            Some(cancel) => cancel.store(true, Ordering::Relaxed),
            None => self.stay(),
        }
    }
    pub fn finish_import(&mut self, result: &Result<(), String>) {
        let cancelled = self
            .copying
            .take()
            .is_some_and(|cancel| cancel.load(Ordering::Relaxed));
        let Some(Ask::Import {
            destination, state, ..
        }) = &mut self.ask
        else {
            return;
        };
        match result {
            Ok(()) => match self.library.add_copy(destination) {
                Ok(id) => {
                    self.save_list();
                    self.enter_shelf();
                    self.focus_book(Some(id));
                }
                Err(error) => {
                    self.shelf_problem = Some(format!("Bookshelf not saved. {error}"));
                    self.enter_shelf();
                }
            },
            Err(_) if cancelled => self.stay(),
            Err(error) => {
                *state = Import::Failed(error.clone());
                self.focus = Some(2);
            }
        }
    }

    // Everything the keyboard can reach right now, in order.
    pub fn choices(&self) -> Vec<(String, Msg)> {
        let own = |label: &str, msg| (label.to_owned(), msg);
        match &self.ask {
            None => self.controls(),
            Some(Ask::Leave) if !self.dirty => {
                vec![own("Keep writing", Msg::Stay), own("Bookshelf", Msg::Leave)]
            }
            Some(Ask::Leave) if self.doc.path.is_some() => {
                vec![own("Keep writing", Msg::Stay), own("Save", Msg::Leave)]
            }
            Some(Ask::Leave) if self.lost.is_some() => vec![
                own("Keep writing", Msg::Stay),
                own("Save text copy…", Msg::Leave),
                own("Discard draft…", Msg::DiscardRecovered),
            ],
            Some(Ask::Leave) => vec![own("Keep writing", Msg::Stay), own("Save as…", Msg::Leave)],
            Some(Ask::Missing(id, _)) => vec![
                own("Locate…", Msg::Locate(*id)),
                own("Remove from Bookshelf", Msg::Remove(*id)),
                own("Close", Msg::Stay),
            ],
            Some(
                Ask::Problem(_) | Ask::Refused(_) | Ask::NotMade(_) | Ask::Shortcuts | Ask::About,
            ) => {
                vec![own("Close", Msg::Stay)]
            }
            Some(Ask::Actions { item, list, failed }) => {
                self.action_choices(item, *list, failed.is_some())
            }
            Some(Ask::RemoveArt { .. }) => vec![
                own("Cancel", Msg::Stay),
                own("Remove cover art", Msg::RemoveArtSure),
            ],
            Some(Ask::ShelfName { from, .. }) => self.name_choices(from.as_deref()),
            Some(Ask::ShelfActions { name, failed }) => self.shelf_choices(name, failed.is_some()),
            Some(Ask::DeleteShelf { .. }) => vec![
                own("Cancel", Msg::Stay),
                own("Delete shelf", Msg::DeleteShelfSure),
            ],
            Some(Ask::Options {
                architect, failed, ..
            }) => self.options_choices(*architect, failed.is_some()),
            Some(Ask::Setup {
                looks,
                skipped,
                failed,
            }) => self.setup_choices(*looks, *skipped, failed.is_some()),
            Some(Ask::Restore { failed, .. }) => {
                let go = if failed.is_some() { "Retry" } else { "Restore" };
                let sure = Msg::Versions(versions::Act::Sure);
                vec![own("Cancel", Msg::Stay), own(go, sure)]
            }
            Some(Ask::Remove { .. }) => {
                vec![own("Cancel", Msg::Stay), own("Remove", Msg::RemoveSure)]
            }
            Some(Ask::Forever { .. }) => vec![
                own("Cancel", Msg::Stay),
                own("Delete forever", Msg::Darling(darlings::Act::Sure)),
            ],
            Some(Ask::Count { to, .. }) => vec![
                own("Cancel", Msg::Stay),
                (format!("Count {}", to.name(2)), Msg::CountSure),
            ],
            Some(Ask::Goals { .. }) => self.goal_choices(),
            Some(Ask::Outline { .. }) => vec![own("Close", Msg::Outline(outline::Act::Close))],
            Some(Ask::Typography) => {
                let mut all = self.font_list();
                all.push(own("Done", Msg::Stay));
                all
            }
            Some(Ask::Import { state, .. }) => {
                let start = match state {
                    Import::Ready => "Make a copy",
                    Import::Copying => return vec![own("Cancel", Msg::ImportCancel)],
                    Import::Failed(_) => "Retry",
                };
                vec![
                    own("Cancel", Msg::ImportCancel),
                    own("Change…", Msg::ImportPlace),
                    own(start, Msg::ImportStart),
                ]
            }
        }
    }
    pub fn font_list(&self) -> Vec<(String, Msg)> {
        let own = |label: &str, msg| (label.to_owned(), msg);
        let mut all = Vec::new();
        for name in ENGLISH {
            all.push(own(name, Msg::Font(name)));
        }
        all.push(own("Smaller", Msg::Size(step(self.size, false))));
        all.push(own("Larger", Msg::Size(step(self.size, true))));
        for name in INDIC {
            all.push(own(name, Msg::Indic(name)));
        }
        all.push(own("Smaller", Msg::IndicSize(step(self.indic_size, false))));
        all.push(own("Larger", Msg::IndicSize(step(self.indic_size, true))));
        all
    }
    // The controls of the current screen, also while a question waits in front of it.
    pub fn controls(&self) -> Vec<(String, Msg)> {
        let mut all = Vec::new();
        let mut add = |label: &str, msg| all.push((label.to_owned(), msg));
        if self.screen == Screen::Versions {
            return self.version_choices();
        }
        if self.screen == Screen::Darlings {
            return self.darling_choices();
        }
        if self.screen == Screen::Stickies {
            return self.sticky_choices();
        }
        if self.screen == Screen::Notes {
            return self.notes_choices();
        }
        if self.screen == Screen::Shelf {
            add("Open…", Msg::Open);
            if self.settings_dir.is_some() {
                add("Import…", Msg::Import);
                add("New shelf", Msg::NewShelf);
            }
            if self.can_retry() {
                add("Retry", Msg::Retry);
            }
            for shelf in self.combined() {
                add(&shelf.name, Msg::ShelfName(shelf.name.clone()));
                for item in &shelf.items {
                    let (label, msg) = self.on_shelf(item);
                    add(&label, msg);
                }
                if takes_new(&shelf) {
                    add("New book", Msg::New);
                }
            }
            return all;
        }
        if self.may_title() {
            add("Title", Msg::TitleEdit);
        }
        if self.can_retry() {
            add("Retry", Msg::Retry);
        }
        if let Some(open) = &self.book {
            if self.failed.is_some() {
                add("Save as…", Msg::SaveAs);
            }
            add(&self.counter(), Msg::Goals);
            if self.adding.is_some() {
                let mut entries = open.book.entries.iter();
                let contents = entries.any(|e| open.book.is_contents(&e.id));
                for (kind, name) in neo::KINDS {
                    if kind != "contents" || !contents {
                        add(name, Msg::Add(kind));
                    }
                }
                add("Cancel", Msg::AddCancel);
                return all;
            }
            let keep = if self.prefs.pinned {
                "• Keep open"
            } else {
                "Keep open"
            };
            add(keep, Msg::KeepChapters);
            let may_change = self.may_arrange();
            if may_change {
                add("Title page", Msg::TitlePage);
                add(&self.place_name(None), Msg::AddAt(None));
            }
            for entry in &open.book.entries {
                add(&entry.label(), Msg::OpenChapter(entry.id.clone()));
                if may_change {
                    let after = Some(entry.id.clone());
                    add(&self.place_name(after.as_deref()), Msg::AddAt(after));
                }
            }
        }
        all
    }
    pub fn key(&mut self, key: Key, modifiers: keyboard::Modifiers, repeat: bool) -> Task<Msg> {
        self.held &= repeat;
        let on_page = self.screen == Screen::Page && self.ask.is_none();
        // Keys that lead to the controls bring them back. Alt does it before its
        // letter arrives, so that Windows finds the menu bar there.
        if matches!(
            key,
            Key::Named(Named::Alt | Named::F10 | Named::F6 | Named::Escape)
        ) {
            self.stir();
        }
        // Escape puts back what the mouse holds.
        if self.shelf_held.is_some() && key == Key::Named(Named::Escape) {
            self.shelf_held = None;
            return Task::none();
        }
        if let Some(done) = self.bar_key(&key, modifiers, repeat) {
            return done;
        }
        // Windows opens the menu for Alt and its letter by itself.
        if menu::opened_by(&key, modifiers).is_some() {
            return Task::none();
        }
        if let Some(done) = self.versions_key(&key, modifiers, repeat) {
            return done;
        }
        if let Some(done) = self.darlings_key(&key, modifiers, repeat) {
            return done;
        }
        if let Some(done) = self.stickies_key(&key, modifiers, repeat) {
            return done;
        }
        if let Some(done) = self.notes_key(&key, modifiers, repeat) {
            return done;
        }
        if key == Key::Character(",".into())
            && modifiers == keyboard::Modifiers::COMMAND
            && self.ask.is_none()
        {
            return self.update(Msg::Goals);
        }
        if let Some(done) = self.front_key(&key, modifiers, repeat) {
            return done;
        }
        if let Some(done) = self.title_key(&key, modifiers) {
            return done;
        }
        if matches!(self.ask, Some(Ask::Outline { .. })) && matches!(key, Key::Character(_)) {
            return self.outline_key(&key, modifiers, repeat);
        }
        if let Key::Character(c) = &key {
            // Giving a field the keyboard again would move its caret to the end.
            if self.field().is_some() {
                return Task::none();
            }
            if on_page || self.ask.is_some() || repeat {
                return self.settle();
            }
            return match c.as_str() {
                "n" if modifiers == keyboard::Modifiers::COMMAND => self.update(Msg::New),
                "o" if modifiers == keyboard::Modifiers::COMMAND => self.update(Msg::Open),
                _ => Task::none(),
            };
        }
        let Key::Named(key) = key else {
            return Task::none();
        };
        if matches!(self.ask, Some(Ask::Outline { .. })) {
            return self.outline_key(&Key::Named(key), modifiers, repeat);
        }
        if modifiers.is_empty() && self.chart_key(key) {
            return self.settle();
        }
        // A field keeps its own keys, and the input method keeps its Enter.
        if self.field().is_some() {
            match key {
                Named::Tab | Named::ArrowUp | Named::ArrowDown => {}
                Named::F6 if on_page => {}
                Named::Escape | Named::Enter if self.composing => return Task::none(),
                Named::Escape => {}
                Named::Enter if !repeat => {
                    self.held = true;
                    return self.update(match self.ask {
                        Some(Ask::Goals { .. }) if self.on_sprint() => Msg::SprintStart,
                        Some(Ask::Goals { .. }) => Msg::Stay,
                        Some(Ask::ShelfName { .. }) => Msg::ShelfNameDone,
                        _ => Msg::SetupNext,
                    });
                }
                _ => return Task::none(),
            }
        }
        if on_page && self.drag.is_some() && key == Named::Escape {
            self.drag = None;
            return self.settle();
        }
        let leaves = on_page && matches!(key, Named::F6 | Named::Escape);
        if leaves && self.naming.is_some() && !self.end_title() {
            return self.settle();
        }
        if on_page && key == Named::F6 {
            self.focus = self.next_area(modifiers.shift());
            return self.settle();
        }
        if on_page && key == Named::Escape {
            self.close_peek();
        }
        let shelf = self.screen == Screen::Shelf && self.ask.is_none();
        let asks = key == Named::ContextMenu
            || key == Named::F10 && modifiers == keyboard::Modifiers::SHIFT;
        if shelf && asks {
            let focused = self.focus.and_then(|i| self.controls().into_iter().nth(i));
            let actions = focused.and_then(|(_, msg)| match msg {
                Msg::ShelfName(name) => Some(Msg::ShelfName(name)),
                msg => self.item_of(&msg).map(Msg::Actions),
            });
            return match actions {
                Some(actions) if !repeat => self.update(actions),
                _ => self.settle(),
            };
        }
        let Some(focus) = self.focus else {
            return self.settle();
        };
        let mut choices = self.choices();
        if choices.is_empty() {
            return self.settle();
        }
        let focus = focus.min(choices.len() - 1);
        // The chapter list and the controls each go round on their own.
        let first = choices.iter().position(|(_, msg)| in_list(msg));
        let list = first.unwrap_or(choices.len());
        let area = if focus < list {
            0..list
        } else {
            list..choices.len()
        };
        if let (true, Msg::OpenChapter(id)) = (on_page, &choices[focus].1) {
            let id = id.clone();
            match key {
                Named::ArrowUp | Named::ArrowDown if modifiers.alt() => {
                    return self.nudge(&id, key == Named::ArrowUp);
                }
                Named::Backspace | Named::Delete if !repeat => {
                    return self.update(Msg::RemoveEntry(id));
                }
                _ => {}
            }
        }
        // The arrow keys go from entry to entry. Tab also stops at Keep open
        // and at each +.
        let skips = !matches!(key, Named::Tab);
        let step = match key {
            Named::Tab if modifiers.shift() => area.len() - 1,
            Named::ArrowLeft | Named::ArrowUp => area.len() - 1,
            Named::Tab | Named::ArrowRight | Named::ArrowDown => 1,
            Named::Enter | Named::Space if !repeat => {
                if on_page {
                    self.focus = None;
                }
                let msg = choices.swap_remove(focus).1;
                // A system file window takes the key release with it.
                let writes = matches!(msg, Msg::Save) && self.book.is_some();
                self.held = writes
                    || !matches!(
                        msg,
                        Msg::Open
                            | Msg::Save
                            | Msg::SaveAs
                            | Msg::Leave
                            | Msg::DiscardRecovered
                            | Msg::Locate(_)
                            | Msg::Import
                            | Msg::ImportPlace
                    );
                return self.update(msg);
            }
            Named::Escape if on_page && self.adding.is_some() => {
                return self.update(Msg::AddCancel);
            }
            Named::Escape if on_page => {
                self.focus = None;
                return self.settle();
            }
            Named::Escape if matches!(self.ask, Some(Ask::Import { .. })) => {
                return self.update(Msg::ImportCancel);
            }
            Named::Escape if self.ask.is_some() => return self.update(Msg::Stay),
            _ => return Task::none(),
        };
        let next = |focus: usize| area.start + (focus - area.start + step) % area.len();
        let mut focus = next(focus);
        let entries = choices
            .iter()
            .any(|(_, msg)| matches!(msg, Msg::OpenChapter(_) | Msg::TitlePage));
        while skips && entries && matches!(choices[focus].1, Msg::AddAt(_) | Msg::KeepChapters) {
            focus = next(focus);
        }
        self.focus = Some(focus);
        self.settle()
    }
    // F6 goes from the page to the chapter list, the controls and back.
    fn next_area(&self, back: bool) -> Option<usize> {
        let mut areas = vec![None];
        let choices = self.controls();
        let first = choices.iter().position(|(_, msg)| in_list(msg));
        if let (Some(first), Some(open)) = (first, &self.book) {
            let now = choices.iter().position(|(_, msg)| match msg {
                Msg::TitlePage => self.front.is_some(),
                Msg::OpenChapter(id) => self.front.is_none() && *id == open.current,
                _ => false,
            });
            areas.push(now.or(Some(first)));
        }
        // The buttons that are not in the chapter list, if there are any.
        if first.unwrap_or(choices.len()) > 0 {
            areas.push(Some(0));
        }
        let at = match self.focus {
            None => 0,
            Some(i) if first.is_some_and(|first| i >= first) => 1,
            Some(_) => areas.len() - 1,
        };
        let step = if back { areas.len() - 1 } else { 1 };
        areas[(at + step) % areas.len()]
    }
    // Typing goes to the page only when nothing else is waiting for a key.
    pub fn settle(&self) -> Task<Msg> {
        if matches!(self.ask, Some(Ask::Goals { .. } | Ask::Actions { .. })) {
            return Task::batch([
                self.focus_keyboard(),
                iced::advanced::widget::operate(Reveal::default()),
            ]);
        }
        if self.screen == Screen::Shelf && self.ask.is_none() {
            return Task::batch([
                operation::focus("controls"),
                iced::advanced::widget::operate(Reveal::default()),
            ]);
        }
        let focus = self.focus_keyboard();
        if self.book.is_none() || self.ask.is_some() {
            return focus;
        }
        Task::batch([focus, iced::advanced::widget::operate(Reveal::default())])
    }
    pub fn focus_keyboard(&self) -> Task<Msg> {
        let naming = self.naming.as_ref().is_some_and(|naming| naming.active);
        if let Some(field) = self.field() {
            return operation::focus(field);
        }
        operation::focus(match self.typing() {
            true if naming => "title",
            true if self.jotter.is_some() => jotter::BOX,
            true => "draft",
            false => "controls",
        })
    }
    pub fn typing(&self) -> bool {
        self.on_paper()
            && self.focus.is_none()
            && self.ask.is_none()
            && self.opened().is_none()
            && !self.held
    }
    pub fn keys(&self) -> iced::Subscription<Msg> {
        use iced::Event::{InputMethod, Keyboard, Mouse};
        use iced::mouse::{Button, Event as Pointer};
        use keyboard::Event::{KeyPressed, KeyReleased};
        // Mouse movement is only followed while something is held.
        let pointer = if self.drag.is_some() || self.shelf_held.is_some() {
            event::listen_with(|event, _, _| match event {
                Mouse(Pointer::CursorMoved { position }) => Some(Msg::Drag(position)),
                Mouse(Pointer::ButtonReleased(Button::Left)) => Some(Msg::Drop),
                _ => None,
            })
        } else if self.over.is_some() || self.shelf_point.is_some() {
            event::listen_with(|event, _, _| match event {
                Mouse(Pointer::ButtonPressed(Button::Left)) => Some(Msg::Pressed),
                // A quick click may end before the movement is followed.
                Mouse(Pointer::ButtonReleased(Button::Left)) => Some(Msg::Drop),
                _ => None,
            })
        } else {
            iced::Subscription::none()
        };
        let edge = self.drag.as_ref().is_some_and(|d| d.moving && d.edge != 0);
        let drawn = if self.reveal > 0 && self.on_paper() {
            window::frames().map(|_| Msg::Reveal)
        } else {
            iced::Subscription::none()
        };
        let frames = if edge {
            window::frames().map(|_| Msg::Frame)
        } else {
            iced::Subscription::none()
        };
        let open = self.opened().is_some();
        let letters = if self.drawn && !open {
            event::listen_with(menu_bar::letters)
        } else {
            iced::Subscription::none()
        };
        let keys = if open {
            event::listen_with(menu_bar::every)
        } else if self.held {
            event::listen_with(|event, _, _| match event {
                Keyboard(KeyReleased { .. }) => Some(Msg::Released),
                Keyboard(KeyPressed {
                    key,
                    modifiers,
                    repeat: false,
                    ..
                }) => Some(Msg::Key(key, modifiers, false)),
                _ => None,
            })
        } else if self.on_paper()
            && self.ask.is_none()
            && self.focus.is_none()
            && (self.front.is_none() || self.screen == Screen::Notes)
        {
            event::listen_with(|event, status, _| match event {
                // The page takes these keys itself. The title above it does not.
                Keyboard(KeyPressed {
                    key,
                    physical_key,
                    modifiers,
                    ..
                }) if status == event::Status::Ignored
                    && (matches!(
                        key,
                        Key::Named(Named::ArrowUp | Named::ArrowDown | Named::Tab)
                    ) || matches!(key, Key::Character(_))
                        && modifiers == keyboard::Modifiers::COMMAND) =>
                {
                    Some(Msg::Unclaimed(
                        menu_bar::latin(key, physical_key),
                        modifiers,
                    ))
                }
                Keyboard(KeyPressed {
                    key: key @ Key::Named(Named::Alt | Named::F10),
                    modifiers,
                    repeat: false,
                    ..
                }) => Some(Msg::Key(key, modifiers, false)),
                Keyboard(KeyPressed {
                    key,
                    modifiers,
                    repeat: false,
                    ..
                }) if matches!(key, Key::Named(Named::F6 | Named::Escape)) => {
                    Some(Msg::Key(key, modifiers, false))
                }
                Keyboard(KeyReleased {
                    key: Key::Named(Named::Enter),
                    ..
                }) => Some(Msg::EnterReleased),
                InputMethod(event) => match event {
                    input_method::Event::Opened => None,
                    input_method::Event::Preedit(text, _) => Some(Msg::Composing(!text.is_empty())),
                    _ => Some(Msg::Composing(false)),
                },
                _ => None,
            })
        } else {
            event::listen_with(|event, _, _| match event {
                Keyboard(KeyPressed {
                    key,
                    modifiers,
                    repeat,
                    ..
                }) => Some(Msg::Key(key, modifiers, repeat)),
                InputMethod(event) => match event {
                    input_method::Event::Opened => None,
                    input_method::Event::Preedit(text, _) => Some(Msg::Composing(!text.is_empty())),
                    _ => Some(Msg::Composing(false)),
                },
                _ => None,
            })
        };
        // Where the pointer is only matters while the controls are hidden.
        let stirs = if self.quiet() {
            event::listen_with(|event, _, _| match event {
                Mouse(Pointer::CursorMoved { position }) => Some(Msg::Stir(position)),
                _ => None,
            })
        } else {
            iced::Subscription::none()
        };
        iced::Subscription::batch([pointer, stirs, frames, drawn, letters, keys])
    }

    pub fn shelf_view(&self) -> Element<'_, Msg> {
        let mut choices = self.controls().into_iter().enumerate();
        let focus = self.focus.filter(|_| self.ask.is_none());
        let (_, (open, msg)) = choices.next().expect("Open is always there");
        let import = self.settings_dir.is_some().then(|| {
            let (i, (label, msg)) = choices.next().expect("Import follows Open");
            plain(label, msg, focus == Some(i), Look::SHELF)
        });
        let new = self.settings_dir.is_some().then(|| {
            let (i, (label, msg)) = choices.next().expect("New shelf follows Import");
            plain(label, msg, focus == Some(i), Look::SHELF)
        });
        let header = row![
            text("Bookshelf").font(Font::with_name("Georgia")).size(36),
            space().width(Fill),
            plain(open, msg, focus == Some(0), Look::SHELF),
            import,
            new,
        ]
        .spacing(10)
        .align_y(iced::Center);
        let goals = self.goals_failed.as_ref();
        let goals = goals.map(|why| format!("Goals not saved · {why}"));
        let problem = self.shelf_problem.clone().or(goals);
        let problem = problem
            .or_else(|| self.shelves_failed.clone())
            .map(|problem| {
                let retry = self.can_retry().then(|| {
                    let (i, (label, msg)) = choices.next().expect("Retry comes next");
                    plain(label, msg, focus == Some(i), Look::SHELF)
                });
                row![text(problem).size(14).color(ALERT).width(Fill), retry]
                    .spacing(16)
                    .align_y(iced::Center)
            });
        // Where the book was that a sprint ended in.
        let said = self.said.as_ref();
        let said = said.map(|said| text(menu::keys_here(said)).size(14).color(SOFT));
        let mut body = column![column![header, said].spacing(8), problem]
            .spacing(24)
            .max_width(1010);
        for (place, shelf) in self.combined().into_iter().enumerate() {
            let marked = self.marks(place, &shelf);
            let Some((i, (name, msg))) = choices.next() else {
                break;
            };
            let books = shelf.items.len();
            let tiles = books + usize::from(takes_new(&shelf));
            let label = shelf_label(
                name,
                books,
                msg,
                focus == Some(i),
                self.settings_dir.is_some(),
            );
            let rack = self.rack(choices.by_ref().take(tiles), focus);
            let block = container(column![label, rack].spacing(24).width(Fill))
                .padding(6)
                .style(move |_| container::Style {
                    border: Border {
                        color: if marked { GOLD } else { Color::TRANSPARENT },
                        width: 2.,
                        radius: 6.into(),
                    },
                    ..Default::default()
                });
            body = body.push(
                mouse_area(block)
                    .on_enter(Msg::ShelfOver(place, true))
                    .on_exit(Msg::ShelfOver(place, false)),
            );
        }
        for (id, found) in &self.copies {
            let note = found.as_ref().and_then(notes);
            let note = note.map(|note| format!("{}: {note}", self.library.title(*id)));
            body = body.push(note.map(|note| text(note).size(13).color(SOFT)));
        }
        container(scrollable(container(body).center_x(Fill).padding([34, 40])).id("books"))
            .width(Fill)
            .height(Fill)
            .style(|_| container::Style {
                text_color: Some(CREAM),
                ..container::background(NIGHT)
            })
            .into()
    }
    // One shelf of covers. The full location of the focused book is under them.
    fn rack(
        &self,
        books: impl Iterator<Item = (usize, (String, Msg))>,
        focus: Option<usize>,
    ) -> Element<'_, Msg> {
        let mut caption = String::new();
        let tiles: Vec<_> = books
            .map(|(i, (title, msg))| {
                let focused = focus == Some(i);
                if focused {
                    caption = self.caption(&msg);
                }
                self.tile(title, msg, focused)
            })
            .collect();
        column![
            container(row(tiles).spacing(28).wrap().vertical_spacing(28)).padding([0, 16]),
            container(space().height(6))
                .width(Fill)
                .style(|_| container::background(RAIL)),
            text(caption)
                .size(13)
                .color(SOFT)
                .wrapping(Wrapping::WordOrGlyph),
        ]
        .spacing(10)
        .into()
    }
    // How much of its goal the book on a cover has, as its own file says.
    fn share(&self, msg: &Msg) -> Option<u64> {
        let Msg::OpenCopied(id, folder) = msg else {
            return None;
        };
        let (_, found) = self.copies.iter().find(|(known, _)| known == id)?;
        let mut books = found.iter().flat_map(|f| &f.shelves).flat_map(|s| &s.books);
        let book = books.find(|book| book.folder == *folder)?;
        goals::share(book.words, book.goal)
    }
    // Where the focused book is, and how to reach what can be done with it.
    fn caption(&self, msg: &Msg) -> String {
        let mut told = self.location(msg);
        if self.item_of(msg).is_some() {
            told += " · Shift+F10 for actions";
        }
        told
    }
    fn location(&self, msg: &Msg) -> String {
        let path = match msg {
            Msg::OpenBook(id) => self.library.path(*id).map(Path::to_owned),
            Msg::OpenCopied(id, folder) => self.library.path(*id).map(|dir| dir.join(folder)),
            _ => None,
        };
        let mut told = path
            .map(|path| path.display().to_string())
            .unwrap_or_default();
        if let Some(share) = self.share(msg) {
            told += &format!(" · {share}% of book goal");
        }
        told
    }
    fn tile(&self, title: String, msg: Msg, focused: bool) -> Element<'_, Msg> {
        // The place is written on the cover only where the shelf does not name it.
        let (id, shade, place, small) = match &msg {
            Msg::OpenBook(id) => (
                Some(*id),
                id.shade(CLOTH.len()),
                self.library.place(*id),
                12.,
            ),
            Msg::OpenCopied(id, folder) => {
                let sum: usize = folder.bytes().map(usize::from).sum();
                // Books of several libraries stand together.
                let of = if self.copies.len() > 1 {
                    self.library.title(*id)
                } else {
                    String::new()
                };
                (Some(*id), sum % CLOTH.len(), of, 11.)
            }
            _ => (None, 0, String::new(), 12.),
        };
        let missing =
            id.is_some_and(|id| self.missing.contains(&id) || self.copies.contains(&(id, None)));
        let item = match &msg {
            Msg::OpenBook(id) => Some(Item::File(*id)),
            Msg::OpenCopied(id, folder) => Some(Item::Book(*id, folder.clone())),
            _ => None,
        };
        let art = item
            .as_ref()
            .filter(|_| !missing)
            .and_then(|item| self.art_key(item))
            .and_then(|key| Some((key.starts_with('\0'), self.covers.get(&key)?.clone()?)));
        // A writer's own picture carries its own title, as in NEO.
        let own = art.as_ref().is_some_and(|(own, _)| *own);
        let art = art.map(|(_, handle)| handle);
        let pictured = art.is_some();
        // On a picture, words stand on a plate, so they can be read on any art.
        let plate = |words: Element<'static, Msg>| -> Element<'static, Msg> {
            if !pictured {
                return words;
            }
            container(words)
                .width(Fill)
                .padding([3, 7])
                .align_x(iced::Center)
                .style(|_| container::background(Color::BLACK.scale_alpha(art::PLATE)))
                .into()
        };
        let content: Element<_> = if id.is_some() {
            let author = item.as_ref().map(|item| self.author(item));
            let author = author.filter(|author| !author.is_empty());
            let indic = title.chars().any(typography::is_indic);
            let font = if indic { "Rachana" } else { "Georgia" };
            let (title, size) = cover(&title);
            let line = size * 1.4;
            // A byline takes room from a long title.
            let most = if author.is_some() { 98. } else { 126. };
            let title = container(
                text(title)
                    .font(Font::with_name(font))
                    .size(size)
                    .width(Fill)
                    .align_x(iced::Center)
                    .line_height(iced::Pixels(line))
                    .wrapping(Wrapping::Word),
            )
            .max_height((most / line).floor() * line)
            .clip(true);
            let author = author.map(|author| plate(small_print(break_words(&author, 12.), 12.)));
            let place =
                (!place.is_empty()).then(|| plate(small_print(break_words(&place, small), small)));
            let words = column![
                (!own).then(|| plate(title.into())),
                author.filter(|_| !own),
                space().height(Fill),
                missing.then(|| text("File not found").size(13).color(GOLD)),
                place,
                self.share(&msg).map(|share| plate(bar(share))),
            ]
            .spacing(if pictured { 0 } else { 4 })
            .align_x(iced::Center);
            match art {
                Some(handle) => stack![
                    image(handle).width(art::ART.0).height(art::ART.1),
                    container(words)
                        .width(art::ART.0)
                        .height(art::ART.1)
                        .padding([10, 0]),
                ]
                .into(),
                None => words.into(),
            }
        } else {
            center(
                column![text("+").size(30).color(GOLD), text(title).size(15)].align_x(iced::Center),
            )
            .into()
        };
        let cloth = match id {
            Some(_) if pictured => NIGHT,
            Some(_) if missing => GREY,
            Some(_) => CLOTH[shade],
            None => NIGHT,
        };
        let actions = self.item_of(&msg).map(Msg::Actions);
        let tile = marked(
            button(content)
                .width(148)
                .height(210)
                .padding(if pictured { [3, 3] } else { [16, 10] })
                .on_press(msg)
                .style(move |_, status| button::Style {
                    background: Some(cloth.into()),
                    text_color: CREAM,
                    border: Border {
                        color: if focused || status == button::Status::Hovered {
                            GOLD
                        } else if id.is_none() {
                            color!(0x777265)
                        } else {
                            cloth
                        },
                        width: if focused { 3. } else { 1. },
                        radius: 4.into(),
                    },
                    ..Default::default()
                }),
            focused,
        );
        match actions {
            Some(Msg::Actions(item)) => mouse_area(tile)
                .on_right_press(Msg::Actions(item.clone()))
                .on_enter(Msg::ShelfPoint(Dragged::Book(item.clone()), true))
                .on_exit(Msg::ShelfPoint(Dragged::Book(item), false))
                .into(),
            _ => tile,
        }
    }
    // The fonts and sizes, each a button, with the one in use marked.
    fn font_choices<'a>(&self, look: Look) -> Vec<Element<'a, Msg>> {
        let choices = self.choices();
        let button = |i: usize| {
            let (label, msg) = choices[i].clone();
            let used = matches!(msg, Msg::Font(name) if name == self.font)
                || matches!(msg, Msg::Indic(name) if name == self.indic);
            let label = if used { format!("• {label}") } else { label };
            plain(label, msg, self.focus == Some(i), look)
        };
        let heading = |s: String| text(s).size(13).into();
        let line = |range: std::ops::Range<usize>| row(range.map(button)).spacing(8).into();
        vec![
            heading("English".into()),
            line(0..4),
            heading(format!("Size {}", self.size)),
            line(4..6),
            heading("Indic".into()),
            line(6..8),
            heading(format!("Size {}", self.indic_size)),
            line(8..10),
        ]
    }
    pub fn ask_view<'a>(&self, base: Element<'a, Msg>) -> Element<'a, Msg> {
        let line = |s: String| worded(s).size(15).wrapping(Wrapping::WordOrGlyph);
        // A question over the page takes the page's colours.
        let look = match self.screen {
            Screen::Page
            | Screen::Versions
            | Screen::Darlings
            | Screen::Stickies
            | Screen::Notes => Look::of(self.paint()),
            Screen::Shelf => Look::SHELF,
        };
        let progress = self.goals_title();
        let title_of_item;
        let (title, lines): (&str, Vec<Element<_>>) = match &self.ask {
            // Always a stack, so the Bookshelf keeps its place under a question.
            None => return stack![base].into(),
            Some(Ask::Leave) if !self.dirty => (
                "Your changes are saved",
                vec![line("You can go to the Bookshelf now.".into()).into()],
            ),
            Some(Ask::Leave) if self.doc.path.is_some() => (
                "Save your changes first?",
                vec![line("The latest changes are not in the file yet.".into()).into()],
            ),
            Some(Ask::Leave) if self.lost.is_some() => (
                "The book is unavailable",
                vec![line("A text copy includes footnotes but loses formatting. Keep the draft and use Retry when the book returns, or discard it to leave.".into()).into()],
            ),
            Some(Ask::Leave) => (
                "Save this draft first?",
                vec![
                    line("The draft has no file yet. Save it before you leave the page.".into())
                        .into(),
                ],
            ),
            Some(Ask::Goals {
                typed,
                small,
                day,
                table,
                ..
            }) => (
                &progress[..],
                self.goals_view(typed, *small, (*day, *table), look),
            ),
            Some(Ask::Typography) => ("Typography", self.font_choices(look)),
            Some(Ask::Options { failed, .. }) => {
                ("Options", self.options_view(failed.as_deref(), look))
            }
            Some(Ask::Restore {
                name,
                chapter,
                noted,
                failed,
            }) => {
                let lines = self.restore_lines(name, chapter.as_deref(), noted).into_iter();
                let mut lines: Vec<_> = lines.map(|words| line(words).into()).collect();
                if let Some(failed) = failed {
                    lines.insert(0, line(failed.clone()).color(look.ring).into());
                }
                let title = match chapter {
                    Some(_) => "Restore this chapter?",
                    None => "Restore the whole book?",
                };
                (title, lines)
            }
            Some(Ask::Remove { story, lines, .. }) => (
                if *story {
                    "Remove this chapter?"
                } else {
                    "Remove this page?"
                },
                lines.iter().map(|words| line(words.clone()).into()).collect(),
            ),
            Some(Ask::Forever { id }) => (
                "Delete this Darling forever?",
                vec![line(self.excerpt(id)).into()],
            ),
            Some(Ask::Count { to, .. }) => (
                match to {
                    progress::Unit::Words => "Count words instead?",
                    progress::Unit::Characters => "Count characters instead?",
                },
                self.count_lines(*to)
                    .into_iter()
                    .map(|words| line(words).into())
                    .collect(),
            ),
            Some(Ask::Setup { looks, failed, .. }) => (
                if *looks {
                    "Make the page yours"
                } else {
                    "Welcome to NeoFlash"
                },
                self.setup_lines(
                    *looks,
                    failed.as_deref(),
                    look.text,
                    look.ring,
                    look.rule,
                    if *looks {
                        self.font_choices(look)
                    } else {
                        Vec::new()
                    },
                ),
            ),
            Some(Ask::Shortcuts) => (
                "Keyboard shortcuts",
                menu::key_names(cfg!(target_os = "macos"))
                    .map(|(keys, what)| line(format!("{keys} · {what}")).into())
                    .collect(),
            ),
            Some(Ask::About) => (
                "NeoFlash",
                vec![
                    line(concat!("Version ", env!("CARGO_PKG_VERSION")).into()).into(),
                    line("A native writing studio that follows NEO, the word processor for authors by Hugh Howey.".into()).into(),
                    line("github.com/hughhowey/neo".into()).size(13).into(),
                ],
            ),
            Some(Ask::Problem(problem)) => (
                "This book can’t be opened",
                vec![line(problem.clone()).into()],
            ),
            Some(Ask::NotMade(problem)) => (
                "The book was not made",
                vec![line(problem.clone()).into()],
            ),
            Some(Ask::Outline { .. }) => ("Outline", self.outline_view(look.text, look.ring)),
            Some(Ask::Actions {
                item,
                list,
                failed,
            }) => {
                let (name, _) = self.on_shelf(item);
                let now = self.shelf_holding(item).map(|shelf| shelf.name);
                let lines = match failed {
                    Some(why) => vec![line(why.clone()).color(ALERT).into()],
                    // The shelves stand in a column, which scrolls when it is long.
                    None if *list == Choices::Moves => {
                        let all = self.choices();
                        let shelves = all.len() - 1;
                        let all = all.into_iter().take(shelves).enumerate();
                        all.map(|(i, (label, msg))| {
                            plain(label, msg, self.focus == Some(i), look)
                        })
                        .collect()
                    }
                    None => vec![line(format!("On {}", now.unwrap_or_default())).into()],
                };
                title_of_item = name;
                (&title_of_item[..], lines)
            }
            Some(Ask::RemoveArt { .. }) => (
                "Remove cover art?",
                vec![
                    line(
                        "Deletes the image from the book folder. Your own file is not touched."
                            .into(),
                    )
                    .into(),
                ],
            ),
            Some(Ask::ShelfName {
                from,
                typed,
                failed,
                ..
            }) => {
                let title = match from {
                    Some(_) => "Rename shelf",
                    None => "New shelf",
                };
                let font = if typed.chars().any(typography::is_indic) {
                    self.indic
                } else {
                    self.font
                };
                let field = iced::widget::text_input("", typed)
                    .id("shelf-name")
                    .on_input(|words| Msg::Typed(0, words))
                    .font(Font::with_name(font))
                    .size(18)
                    .padding([5, 8])
                    .style(move |_, _| iced::widget::text_input::Style {
                        background: look.hover.into(),
                        border: iced::border::color(look.ring).width(1).rounded(5),
                        icon: look.text,
                        placeholder: look.rule,
                        value: look.text,
                        selection: look.rule,
                    });
                let mut lines = vec![line("Name".into()).size(13).into(), field.into()];
                if let Some(why) = failed {
                    lines.push(line(why.clone()).color(ALERT).into());
                }
                (title, lines)
            }
            Some(Ask::ShelfActions { name, failed }) => {
                let why = failed.iter();
                let lines = why.map(|why| line(why.clone()).color(ALERT).into());
                (&name[..], lines.collect())
            }
            Some(Ask::DeleteShelf { name, failed }) => {
                let told = "Its books go to Works in Progress. Nothing is removed from disk.";
                let mut lines = vec![line(told.into()).into()];
                if let Some(why) = failed {
                    lines.push(line(why.clone()).color(ALERT).into());
                }
                title_of_item = format!("Delete the shelf “{name}”?");
                (&title_of_item[..], lines)
            }
            Some(Ask::Refused(problem)) => (
                "Import a NEO library",
                vec![line(problem.clone()).color(ALERT).into()],
            ),
            Some(Ask::Import {
                source,
                destination,
                state,
            }) => {
                let name = |s: &'static str| text(s).size(13).color(SOFT);
                let path = |p: &Path| line(p.display().to_string()).color(GOLD);
                let mut lines = vec![
                    line("NeoFlash makes a separate working copy. Your original NEO library stays untouched.".into()).into(),
                    name("Original").into(),
                    path(source).into(),
                    name("Working copy").into(),
                    path(destination).into(),
                ];
                match state {
                    Import::Ready => {}
                    Import::Copying => lines.push(line("Making a copy…".into()).into()),
                    Import::Failed(why) => lines.extend([
                        line("The copy could not be finished. Nothing was added to your Bookshelf and your original library was not changed.".into()).color(ALERT).into(),
                        line(why.clone()).size(13).color(SOFT).into(),
                    ]),
                }
                ("Import a NEO library", lines)
            }
            Some(Ask::Missing(id, problem)) => {
                let path = self.library.path(*id).unwrap_or(Path::new(""));
                let mut lines = vec![
                    line(format!("{} was last opened from", self.library.title(*id))).into(),
                    line(path.display().to_string()).color(GOLD).into(),
                ];
                if let Some(problem) = problem {
                    lines.push(line(problem.clone()).color(ALERT).into());
                }
                let safe = if self.library.is_copy(*id) {
                    "Removing the working copy never deletes its folder."
                } else {
                    "Removing the book never deletes the file."
                };
                lines.push(line(safe.into()).size(13).color(SOFT).into());
                ("File not found", lines)
            }
        };
        let heading = if title.chars().any(typography::is_indic) {
            self.indic
        } else {
            "Georgia"
        };
        // The font buttons are in the lines above, and only Done is here.
        let fonts = matches!(self.ask, Some(Ask::Typography));
        let choices = self.choices();
        let first = match self.ask {
            _ if fonts => choices.len() - 1,
            // Only Retry and Done.
            Some(Ask::Options { .. }) => options::Part::Footnotes as usize + 1,
            // Only Cancel. The shelves are in the lines above.
            Some(Ask::Actions {
                list: Choices::Moves,
                failed: None,
                ..
            }) => choices.len() - 1,
            // Not the field.
            Some(Ask::ShelfName { .. }) => 1,
            // Skip and Continue, or Back and Start writing.
            Some(Ask::Setup { .. }) => choices.len() - 2,
            Some(Ask::Goals { .. }) => choices.len() - 1 - usize::from(self.goals_failed.is_some()),
            _ => 0,
        };
        let actions = choices
            .into_iter()
            .enumerate()
            .skip(first)
            .map(|(i, (label, msg))| plain(label, msg, self.focus == Some(i), look));
        // The outline shows a set number of lines, and needs more room for them.
        let tallest = match self.ask {
            Some(Ask::Outline { .. }) => 420,
            _ => 316,
        };
        // With a chart, the window takes the height that there is, and the rest scrolls.
        let chart = matches!(self.ask, Some(Ask::Goals { .. })) && self.has_chart();
        let room = if chart { 12 } else { 0 };
        // Without the table there is room for all of it and a note below a field.
        let short = matches!(self.ask, Some(Ask::Goals { table: false, .. }));
        let most = match chart {
            true if short && self.goals_failed.is_none() => 684.,
            true => 712.,
            false => f32::INFINITY,
        };
        let lines = column(lines)
            .spacing(8)
            .width(Fill)
            .padding(iced::Padding::ZERO.right(room));
        let lines = container(scrollable(lines).id("question"));
        let lines = if chart {
            lines.height(Fill)
        } else {
            lines.max_height(tallest)
        };
        let card = container(
            column![
                text(title.to_owned())
                    .font(Font::with_name(heading))
                    .size(26),
                // Long paths scroll, so the buttons stay in the smallest window.
                lines,
                row(actions).spacing(10).wrap()
            ]
            .spacing(20),
        )
        .width(560)
        .max_height(most)
        .padding(if chart { [20, 28] } else { [28, 28] })
        .style(move |_| container::Style {
            text_color: Some(look.text),
            background: Some(look.card.into()),
            border: iced::border::color(look.rule).width(1).rounded(8),
            ..Default::default()
        });
        let shade = |_: &Theme| container::background(Color::BLACK.scale_alpha(0.55));
        // Goals has nothing to answer, so a click beside it is Done.
        let over: Element<'a, Msg> = if matches!(self.ask, Some(Ask::Goals { .. })) {
            let beside = mouse_area(center(opaque(card)).style(shade));
            beside.on_press(Msg::Stay).into()
        } else {
            center(card).style(shade).into()
        };
        stack![base, opaque(over)].into()
    }
}
// The next size up or down. The first and last stay as they are.
fn step(size: u16, up: bool) -> u16 {
    let at = SIZES.iter().position(|known| *known == size).unwrap_or(0);
    let next = if up {
        (at + 1).min(SIZES.len() - 1)
    } else {
        at.saturating_sub(1)
    };
    SIZES[next]
}
// Where New book stands.
fn takes_new(shelf: &shelves::Combined) -> bool {
    shelf.name == shelves::PROGRESS && !shelf.bound
}
fn shelf_label<'a>(
    name: String,
    books: usize,
    msg: Msg,
    focused: bool,
    actions: bool,
) -> Element<'a, Msg> {
    let indic = name.chars().any(typography::is_indic);
    let count = match books {
        0 => "No books yet".into(),
        1 => "1 book".into(),
        n => format!("{n} books"),
    };
    let other = actions.then(|| (msg.clone(), Dragged::Shelf(name.clone())));
    let words = text(name)
        .font(Font::with_name(if indic { "Rachana" } else { "Georgia" }))
        .size(23)
        .wrapping(Wrapping::WordOrGlyph);
    let hint = (focused && actions).then(|| text("Shift+F10 for actions").size(13).color(SOFT));
    let name = button(words)
        .padding([2, 6])
        .on_press(msg)
        .style(move |_, status| button::Style {
            text_color: CREAM,
            border: Border {
                color: if focused || status == button::Status::Hovered {
                    GOLD
                } else {
                    Color::TRANSPARENT
                },
                width: if focused { 3. } else { 1. },
                radius: 4.into(),
            },
            ..Default::default()
        });
    let name = marked(name, focused);
    let name: Element<_> = match other {
        Some((msg, held)) => mouse_area(name)
            .on_right_press(msg)
            .on_enter(Msg::ShelfPoint(held.clone(), true))
            .on_exit(Msg::ShelfPoint(held, false))
            .into(),
        None => name,
    };
    row![
        container(name).max_width(620),
        text(count).size(13).color(SOFT),
        hint
    ]
    .spacing(13)
    .align_y(iced::Center)
    .into()
}
// What the original library held that its shelves do not show.
fn notes(found: &Overview) -> Option<String> {
    let mut all = Vec::new();
    match found.unshelved {
        0 => {}
        1 => all.push("1 book is not on a shelf in NEO. It was copied too.".into()),
        n => all.push(format!(
            "{n} books are not on a shelf in NEO. They were copied too."
        )),
    }
    match found.missing {
        0 => {}
        1 => all.push("1 book was already missing from the original.".into()),
        n => all.push(format!("{n} books were already missing from the original.")),
    }
    (!all.is_empty()).then(|| all.join(" "))
}
// Room for the shelf's name above a cover, and its location below.
const ABOVE: f32 = 80.;
const BELOW: f32 = 60.;
// Part of the next chapter shows that the list goes on.
const NEXT: f32 = 24.;
// Where to scroll so that the focus is in view, or None when it already is.
fn scrolled(height: f32, shown: f32, top: f32, bottom: f32) -> Option<f32> {
    let highest = top.max(0.);
    let lowest = bottom - height;
    if highest < shown || lowest >= highest {
        (highest != shown).then_some(highest)
    } else {
        (lowest > shown).then_some(lowest)
    }
}
// Finds the focused control on the Bookshelf or in the chapter list, then scrolls to it.
#[derive(Default)]
pub struct Reveal {
    view: Option<(&'static str, Rectangle, f32)>,
    focus: Option<Rectangle>,
}
impl Operation<Msg> for Reveal {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Msg>)) {
        operate(self);
    }
    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        if id == Some(&Id::new("focus")) {
            self.focus = Some(bounds);
        }
    }
    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        _: Rectangle,
        translation: Vector,
        _: &mut dyn Scrollable,
    ) {
        for name in ["books", "chapters", "question"] {
            if id == Some(&Id::new(name)) {
                self.view = Some((name, bounds, translation.y));
            }
        }
    }
    fn finish(&self) -> Outcome<Msg> {
        let (Some((name, view, shown)), Some(focus)) = (self.view, self.focus) else {
            return Outcome::None;
        };
        let (above, below) = if name == "books" {
            (ABOVE, BELOW)
        } else {
            (NEXT, NEXT)
        };
        let top = focus.y - view.y;
        let bottom = top + focus.height + below;
        match scrolled(view.height, shown, top - above, bottom) {
            Some(y) => Outcome::Chain(Box::new(scroll_to(
                Id::new(name),
                scrollable::AbsoluteOffset {
                    x: None,
                    y: Some(y),
                },
            ))),
            None => Outcome::None,
        }
    }
}
pub fn marked<'a>(control: impl Into<Element<'a, Msg>>, focused: bool) -> Element<'a, Msg> {
    let control = container(control);
    if focused {
        control.id("focus").into()
    } else {
        control.into()
    }
}
// How far a book is to its goal, at the foot of its cover.
fn bar<'a>(share: u64) -> Element<'a, Msg> {
    let part = |share: u64, colour: Color| {
        (share > 0).then(|| {
            container(space().height(4))
                .width(iced::FillPortion(share as u16))
                .style(move |_| container::background(colour))
        })
    };
    let rest = CREAM.scale_alpha(0.3);
    row![part(share, GOLD), part(100 - share, rest)].into()
}
// A name or place in small letters on a cover.
fn small_print(words: String, size: f32) -> Element<'static, Msg> {
    let words = text(words)
        .size(size)
        .align_x(iced::Center)
        .wrapping(Wrapping::Word);
    container(words).max_height(34).clip(true).into()
}
// Shrinks long words to the cover's width, then breaks what is still too long.
fn cover(title: &str) -> (String, f32) {
    let (largest, letter) = if title.chars().any(typography::is_indic) {
        (24., 1.2)
    } else {
        (21., 0.62)
    };
    let longest = title
        .split_whitespace()
        .map(|word| word.graphemes(true).count())
        .max()
        .unwrap_or(1);
    let size = (COVER / (longest as f32 * letter)).clamp(13., largest);
    (break_words(title, size), size)
}
// Breaks between whole letters, so a Malayalam cluster is never pulled apart.
fn break_words(line: &str, size: f32) -> String {
    let indic = line.chars().any(typography::is_indic);
    // The margin keeps a word that fits exactly from rounding down.
    let most = (COVER / (size * if indic { 1.2 } else { 0.62 }) + 0.01) as usize;
    let mut out = String::new();
    let mut run = 0;
    for cluster in line.graphemes(true) {
        run = if cluster.trim().is_empty() {
            0
        } else {
            run + 1
        };
        if run > most {
            out.push('\n');
            run = 1;
        }
        out += cluster;
    }
    out
}
// The colours of a question and its buttons.
#[derive(Clone, Copy)]
pub struct Look {
    card: Color,
    pub text: Color,
    pub hover: Color,
    pub rule: Color,
    pub ring: Color,
}
impl Look {
    const SHELF: Self = Self {
        card: CARD,
        text: CREAM,
        hover: color!(0x3a3b37),
        rule: color!(0x54544b),
        ring: GOLD,
    };
    pub fn of(colours: Palette) -> Self {
        Self {
            card: colours.page,
            text: colours.ink,
            hover: colours.now,
            rule: colours.rule,
            ring: colours.accent,
        }
    }
}
// The font for words that may be in Malayalam, whose letters the others part.
fn face(words: &str) -> Option<Font> {
    let indic = words.chars().any(typography::is_indic);
    indic.then(|| Font::with_name("Rachana"))
}
fn worded<'a>(words: String) -> iced::widget::Text<'a> {
    match face(&words) {
        Some(font) => text(words).font(font),
        None => text(words),
    }
}
pub fn plain<'a>(label: String, msg: Msg, focused: bool, look: Look) -> Element<'a, Msg> {
    marked(
        button(worded(label).size(15))
            .padding([8, 14])
            .on_press(msg)
            .style(move |_, status| button::Style {
                background: (status == button::Status::Hovered).then(|| look.hover.into()),
                text_color: look.text,
                border: Border {
                    color: if focused { look.ring } else { look.rule },
                    width: if focused { 2. } else { 1. },
                    radius: 5.into(),
                },
                ..Default::default()
            }),
        focused,
    )
}

#[path = "shelf_covers.rs"]
mod art;
#[path = "shelf_drag.rs"]
mod drag;
pub use drag::{Dragged, Held};
#[cfg(test)]
#[path = "shelf_tests.rs"]
pub mod tests;
