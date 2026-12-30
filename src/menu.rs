// The commands in each menu, and what Windows or macOS is asked to show for them.
use super::*;
use iced::widget::text_editor::{Action, Edit};
use iced::{clipboard, keyboard};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Menu {
    File,
    Edit,
    Format,
    View,
    Window,
    Help,
}
// The letter after & opens the menu with Alt, and picks a command in it.
pub const MENUS: [(Menu, &str, char); 6] = [
    (Menu::File, "&File", 'f'),
    (Menu::Edit, "&Edit", 'e'),
    (Menu::Format, "F&ormat", 'o'),
    (Menu::View, "&View", 'v'),
    (Menu::Window, "&Window", 'w'),
    (Menu::Help, "&Help", 'h'),
];

pub const KEYS: &[(&str, &str)] = &[
    ("F10, or Alt and F, E, O, V, W or H", "Open a menu"),
    (
        "F6",
        "Show the chapter list, and move on to the other buttons",
    ),
    ("Shift+F10", "Actions for a book or a shelf"),
    ("F6, in Notes", "Go between the list and the page"),
    ("Escape", "Go back to the page"),
    ("Ctrl+N, Ctrl+O", "New book, open a file"),
    (
        "Ctrl+S, Ctrl+Shift+S",
        "Save, and take a snapshot of a book; save as",
    ),
    ("Ctrl+Z, Ctrl+Y", "Undo, redo"),
    (
        "Ctrl+X, Ctrl+C, Ctrl+V, Ctrl+A",
        "Cut, copy, paste, select all",
    ),
    ("Ctrl+Shift+V", "Paste as plain text"),
    ("Ctrl+B, Ctrl+I", "Bold, italic"),
    ("Ctrl+Shift+D", "Move the selected passage to Darlings"),
    (
        "Ctrl+Shift+N",
        "Add a footnote, or open the one beside the caret",
    ),
    (
        "Ctrl+Shift+X",
        "Leave a sticky note, or open the one beside the caret",
    ),
    ("Ctrl+,", "Goals"),
    (
        "Alt+Up, Alt+Down, Delete",
        "Move a chapter in the list, or remove it",
    ),
];

// The same, as this computer's keyboard names them.
pub fn key_names(mac: bool) -> impl Iterator<Item = (String, &'static str)> {
    // macOS has its own keys for the menu bar.
    KEYS.iter().skip(mac.into()).map(move |(keys, what)| {
        let keys = if mac {
            keys.replace("Ctrl+Y", "Ctrl+Shift+Z")
                .replace("Ctrl", "Cmd")
                .replace("Alt", "Option")
        } else {
            (*keys).to_owned()
        };
        (keys, *what)
    })
}

// Words that name keys, as the keyboard of this computer names them.
pub fn keys_here(words: &str) -> String {
    keys_on(cfg!(target_os = "macos"), words)
}
fn keys_on(mac: bool, words: &str) -> String {
    if mac {
        words.replace("Ctrl+", "Cmd+")
    } else {
        words.to_owned()
    }
}

#[derive(Clone, Debug)]
pub struct Item {
    pub label: &'static str,
    pub keys: &'static str,
    pub msg: Msg,
    pub checked: Option<bool>,
}
fn item(label: &'static str, keys: &'static str, msg: Msg) -> Item {
    Item {
        label,
        keys,
        msg,
        checked: None,
    }
}

// The menu bar as the system is given it.
#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub night: bool,
    pub hidden: bool,
    // Whether macOS may take the shortcuts for the menu.
    pub takes_keys: bool,
    pub menus: Menus,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    // Sent back when the command is chosen.
    pub id: &'static str,
    pub text: String,
    pub checked: Option<bool>,
}

pub type Menus = Vec<(&'static str, Vec<Row>)>;
// macOS keeps About, Options and Quit in the menu named after the program, which
// comes back first.
#[cfg(any(test, target_os = "macos"))]
pub fn for_mac(mut menus: Menus) -> (Vec<Row>, Menus) {
    let mut own = Vec::new();
    for id in ["&About NeoFlash", "O&ptions…", "E&xit"] {
        for (_, rows) in &mut menus {
            if let Some(at) = rows.iter().position(|row| row.id == id) {
                own.push(rows.remove(at));
            }
        }
    }
    for row in own.iter_mut().filter(|row| row.id == "E&xit") {
        row.text = "Quit NeoFlash\tCtrl+Q".into();
    }
    for row in menus.iter_mut().flat_map(|(_, rows)| rows) {
        if row.id == "&Redo" {
            row.text = "&Redo\tCtrl+Shift+Z".into();
        }
    }
    menus.retain(|(_, rows)| !rows.is_empty());
    (own, menus)
}

// The letter of the menu that Alt and this key open. AltGr also holds Ctrl, and
// is left alone. Windows itself answers F10 and Alt alone.
pub fn opened_by(key: &keyboard::Key, modifiers: keyboard::Modifiers) -> Option<char> {
    let keyboard::Key::Character(c) = key else {
        return None;
    };
    if modifiers != keyboard::Modifiers::ALT {
        return None;
    }
    let letter = c.to_lowercase().chars().next()?;
    MENUS
        .iter()
        .any(|(_, _, key)| *key == letter)
        .then_some(letter)
}

impl App {
    // Only what can be done now is listed.
    pub fn items(&self, menu: Menu) -> Vec<Item> {
        let mut all = Vec::new();
        let page = self.on_paper();
        // What belongs to the story is left out there.
        let notes = self.screen == Screen::Notes;
        let writing = page && self.may_write();
        let front = page && !notes && self.front.is_some();
        let selected = page && !front && self.sheet().content.selection().is_some();
        let jotting = self.jotter.is_some();
        // An earlier version is only looked at, and so is a Darling.
        let listing = matches!(
            self.screen,
            Screen::Versions | Screen::Darlings | Screen::Stickies
        );
        if listing && self.ask.is_none() {
            match menu {
                Menu::File => all.push(item("E&xit", "Alt+F4", Msg::Close)),
                Menu::Edit if self.screen == Screen::Darlings => {
                    let own = |act| Msg::Darling(act);
                    if self.may_travel_darlings(true) {
                        let act = darlings::Act::Travel(true);
                        all.push(item("&Undo", "Ctrl+Z", own(act)));
                    }
                    if self.may_travel_darlings(false) {
                        let act = darlings::Act::Travel(false);
                        all.push(item("&Redo", "Ctrl+Y", own(act)));
                    }
                    if self.may_copy_darling() {
                        all.push(item("&Copy", "Ctrl+C", own(darlings::Act::Copy)));
                    }
                }
                Menu::Edit if self.screen == Screen::Stickies => {
                    let own = |back| Msg::Stickies(stickies_page::Act::Travel(back));
                    if self.may_travel_stickies(true) {
                        all.push(item("&Undo", "Ctrl+Z", own(true)));
                    }
                    if self.may_travel_stickies(false) {
                        all.push(item("&Redo", "Ctrl+Y", own(false)));
                    }
                }
                Menu::Edit if self.may_copy_version() => {
                    all.push(item("&Copy", "Ctrl+C", Msg::Versions(versions::Act::Copy)));
                }
                Menu::Window => {
                    all.push(item("Mi&nimize", "", Msg::Minimize));
                    all.push(item("Ma&ximize or restore", "", Msg::Maximize));
                }
                _ => {}
            }
            return all;
        }
        // A question waits for its answer before anything else is done.
        if self.ask.is_some() && !matches!(menu, Menu::File | Menu::Window) {
            return all;
        }
        match menu {
            Menu::File if self.ask.is_some() => all.push(item("E&xit", "", Msg::Close)),
            Menu::File => {
                all.push(item("&New", "Ctrl+N", Msg::New));
                all.push(item("&Open…", "Ctrl+O", Msg::Open));
                if writing || front {
                    let label = match self.book {
                        Some(_) => "&Save and take snapshot",
                        None => "&Save",
                    };
                    all.push(item(label, "Ctrl+S", Msg::Save));
                }
                if writing && !notes && (self.book.is_none() || self.failed.is_some()) {
                    all.push(item("Save &as…", "Ctrl+Shift+S", Msg::SaveAs));
                }
                if page {
                    all.push(item("← &Bookshelf", "", Msg::Shelf));
                } else if self.settings_dir.is_some() {
                    all.push(item("&Import…", "", Msg::Import));
                }
                if self.may_export() {
                    let export = |kind| Msg::Export(kind);
                    all.push(item("&Export as EPUB…", "", export(export::Kind::Epub)));
                    all.push(item("Export as &Word…", "", export(export::Kind::Word)));
                }
                if !notes && (self.own_home.is_some() || page && self.book.is_some()) {
                    all.push(item("&Goals…", "Ctrl+,", Msg::Goals));
                }
                if !notes && self.own_home.is_some() {
                    all.push(item("O&ptions…", "", Msg::Options));
                }
                all.push(item("E&xit", "Alt+F4", Msg::Close));
            }
            Menu::Edit if page => {
                if self.can_undo() {
                    all.push(item("&Undo", "Ctrl+Z", Msg::Undo));
                }
                if self.can_redo() {
                    all.push(item("&Redo", "Ctrl+Y", Msg::Redo));
                }
                if writing && selected {
                    all.push(item("Cu&t", "Ctrl+X", Msg::Cut));
                }
                if selected {
                    all.push(item("&Copy", "Ctrl+C", Msg::Copy));
                }
                if writing {
                    all.push(item("&Paste", "Ctrl+V", Msg::Paste));
                    if self
                        .carried
                        .as_ref()
                        .is_some_and(|copy| copy.passage.is_some())
                    {
                        all.push(item(
                            "Paste as plain te&xt",
                            "Ctrl+Shift+V",
                            Msg::PastePlain,
                        ));
                    }
                }
                if writing && !notes && !jotting && self.footnotes && self.book.is_some() {
                    all.push(item("&Footnote", "Ctrl+Shift+N", Msg::Footnote));
                }
                if writing && !notes && !jotting && self.book.is_some() {
                    all.push(item("Sticky &note", "Ctrl+Shift+X", Msg::Sticky));
                }
                if writing && selected && !notes && !jotting && self.book.is_some() {
                    let msg = Msg::Darling(darlings::Act::Move);
                    all.push(item("Move to &Darlings", "Ctrl+Shift+D", msg));
                }
                if !front && !self.sheet().content.is_empty() {
                    all.push(item("Select &all", "Ctrl+A", Msg::SelectAll));
                }
            }
            Menu::Format if page => {
                if writing && !jotting && self.book.is_some() {
                    all.push(item("&Bold", "Ctrl+B", Msg::Style(Style::Bold)));
                    all.push(item("&Italic", "Ctrl+I", Msg::Style(Style::Italic)));
                }
                all.push(item("&Typography…", "", Msg::Typography));
            }
            Menu::View if page => {
                if self.may_outline() {
                    all.push(item("O&utline", "", Msg::Outline(outline::Act::Open)));
                }
                if self.may_front() {
                    all.push(item("&Title page", "", Msg::TitlePage));
                }
                if !notes && self.book.is_some() {
                    all.push(item("&Snapshots…", "", Msg::Versions(versions::Act::Open)));
                    all.push(item("&Darlings", "", Msg::Darling(darlings::Act::Open)));
                    all.push(item("Not&es", "", Msg::Notes(notes_page::Act::Open)));
                    let open = Msg::Stickies(stickies_page::Act::Open);
                    all.push(item("Stick&y notes", "", open));
                    all.push(item("&Chapters", "F6", Msg::Chapters));
                    let mut keep = item("Keep chapters &open", "", Msg::KeepChapters);
                    keep.checked = Some(self.prefs.pinned);
                    all.push(keep);
                }
                if notes {
                    all.push(item("Notes &list", "F6", Msg::Notes(notes_page::Act::List)));
                }
                for (label, night) in [("Page: &Paper", false), ("Page: &Night", true)] {
                    let mut choice = item(label, "", Msg::Night(night));
                    choice.checked = Some(self.prefs.night == night);
                    all.push(choice);
                }
            }
            Menu::Window => {
                all.push(item("Mi&nimize", "", Msg::Minimize));
                all.push(item("Ma&ximize or restore", "", Msg::Maximize));
            }
            Menu::Help => {
                all.push(item("&Keyboard shortcuts", "", Msg::Shortcuts));
                all.push(item("&About NeoFlash", "", Msg::About));
            }
            _ => {}
        }
        all
    }

    // macOS gives a shortcut to the menu before the window sees it. The menu has them
    // only where they would mean the same: not in a field, and not in a button list.
    pub fn menu_takes_keys(&self) -> bool {
        !self.composing
            && self.field().is_none()
            && self.naming.is_none()
            && (!self.on_paper() || self.ask.is_some() || self.typing())
    }
    // A menu with nothing to offer is left out.
    pub fn menu_model(&self) -> Model {
        let rows = |menu| {
            let row = |item: Item| Row {
                id: item.label,
                text: match item.keys {
                    "" => item.label.to_owned(),
                    keys => format!("{}\t{keys}", item.label),
                },
                checked: item.checked,
            };
            self.items(menu).into_iter().map(row).collect::<Vec<_>>()
        };
        Model {
            night: self.prefs.night && self.screen != Screen::Shelf,
            hidden: self.quiet(),
            takes_keys: !cfg!(target_os = "macos") || self.menu_takes_keys(),
            menus: MENUS
                .iter()
                .map(|(menu, title, _)| (*title, rows(*menu)))
                .filter(|(_, rows)| !rows.is_empty())
                .collect(),
        }
    }
    // The menu to send to the system, if it differs from the one it has.
    pub fn menu_changed(&mut self) -> Option<Model> {
        let model = self.menu_model();
        if self.shown_menu.as_ref() == Some(&model) {
            return None;
        }
        self.shown_menu = Some(model.clone());
        Some(model)
    }
    // Sends it, once there is a window to hold it.
    pub fn sync_menu(&mut self) -> Task<Msg> {
        let Some(id) = self.window.filter(|_| !self.drawn) else {
            return Task::none();
        };
        match self.menu_changed() {
            Some(model) => {
                window::run(id, move |window| native_menu::show(window, &model)).then(|height| {
                    match height {
                        Some(height) => Task::done(Msg::MenuHeight(height)),
                        None => Task::none(),
                    }
                })
            }
            None => Task::none(),
        }
    }
    pub fn choose(&mut self, id: &str, confirm: impl FnMut() -> bool) -> Task<Msg> {
        // Windows may have ticked what was clicked.
        self.shown_menu = None;
        self.bar = None;
        let found = MENUS
            .iter()
            .flat_map(|(menu, ..)| self.items(*menu))
            .find(|item| item.label == id);
        match found {
            Some(item) => self.update_with_confirmation(item.msg, confirm),
            None => self.settle(),
        }
    }
    // Does this where the writer types: on the page, or in the box of a footnote.
    fn on_sheet(&mut self, action: Action) -> Task<Msg> {
        self.update(match self.jotter {
            Some(_) => Msg::Jot(action),
            None => Msg::Edit(action),
        })
    }
    // Cut, copy, paste and select all, by the same rules as their keys.
    pub fn edit_command(&mut self, msg: Msg) -> Task<Msg> {
        match msg {
            Msg::SelectAll => self.on_sheet(Action::SelectAll),
            Msg::Copy => {
                let Some(copy) = carried::Carried::selected(self.sheet()) else {
                    return self.settle();
                };
                Task::batch([self.copy_passage(copy), self.settle()])
            }
            Msg::Cut => {
                let Some(mut copy) = carried::Carried::selected(self.sheet()) else {
                    return self.settle();
                };
                if !self.may_write() || self.front.is_some() {
                    return self.settle();
                }
                let had = self.standing();
                let action = Action::Edit(Edit::Delete);
                // What is cut takes its flags along. A copy does not.
                if let Some(chapter) = self.editor.chapter()
                    && copy.passage.is_some()
                {
                    let (a, b) = self.editor.selected();
                    copy.passage = chapter.lifted(a, b, true);
                }
                let task = if copy.passage.is_some() && !copy.words.is_empty() {
                    self.update(Msg::EditCarried(action, carried::Transfer::Cut))
                } else {
                    self.on_sheet(action)
                };
                // Words that could not be taken out are not copied.
                if self.refused.is_some() || !self.may_write() {
                    return Task::batch([task, self.settle()]);
                }
                if self.screen != Screen::Notes && self.jotter.is_none() {
                    self.note_cut(&copy.words, had);
                    copy.cut_from_story = copy.passage.is_some();
                }
                Task::batch([task, self.copy_passage(copy), self.settle()])
            }
            Msg::Paste => Task::batch([clipboard::read().map(Msg::Pasted), self.settle()]),
            Msg::PastePlain => Task::batch([clipboard::read().map(Msg::PlainText), self.settle()]),
            Msg::PlainText(Some(words)) if !words.is_empty() => {
                let task = self.on_sheet(Action::Edit(Edit::Paste(Arc::new(words))));
                Task::batch([task, self.settle()])
            }
            Msg::Pasted(Some(words)) if !words.is_empty() => {
                let transfer = self.carried.as_ref().and_then(|copy| {
                    Some(carried::Transfer::Paste {
                        passage: copy.passage.clone()?,
                        moved: copy.cut_from_story,
                    })
                });
                let paste = Action::Edit(Edit::Paste(Arc::new(words)));
                let moved = matches!(transfer, Some(carried::Transfer::Paste { moved: true, .. }));
                let story = self.on_page().is_some()
                    && self.screen == Screen::Page
                    && self.jotter.is_none()
                    && self.may_write();
                let task = match transfer {
                    Some(transfer) if self.jotter.is_none() && self.on_paper() => {
                        self.update(Msg::EditCarried(paste, transfer))
                    }
                    _ => self.on_sheet(paste),
                };
                if moved
                    && story
                    && self.refused.is_none()
                    && let Some(copy) = &mut self.carried
                {
                    copy.cut_from_story = false;
                }
                Task::batch([task, self.settle()])
            }
            _ => self.settle(),
        }
    }
}

#[cfg(test)]
#[path = "menu_tests.rs"]
mod tests;
