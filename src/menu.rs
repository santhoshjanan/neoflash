// The menu bar, the commands in each menu and the keys that work them.
use super::*;
use iced::widget::text_editor::{Action, Edit};
use iced::widget::{button, column, container, mouse_area, opaque, row, space, stack, text};
use iced::{clipboard, keyboard::key::Named};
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
pub const MENUS: [(Menu, &str, char); 6] = [
    (Menu::File, "File", 'f'),
    (Menu::Edit, "Edit", 'e'),
    (Menu::Format, "Format", 'o'),
    (Menu::View, "View", 'v'),
    (Menu::Window, "Window", 'w'),
    (Menu::Help, "Help", 'h'),
];
// The widths that place a menu under its title.
pub const HEIGHT: f32 = 60.;
pub const EDGE: f32 = 22.;
pub const NAME: f32 = 110.;
pub const BACK: f32 = 116.;
pub const TITLE: f32 = 70.;
pub const GAP: f32 = 4.;
const LIST: f32 = 280.;

pub const KEYS: &[(&str, &str)] = &[
    ("F10, or Alt and F, E, O, V, W or H", "Open a menu"),
    (
        "F6",
        "Move between the page, the chapter list and the menus",
    ),
    ("Escape", "Go back to the page"),
    ("Ctrl+N, Ctrl+O", "New draft, open a file"),
    ("Ctrl+S, Ctrl+Shift+S", "Save, save as"),
    ("Ctrl+Z, Ctrl+Y", "Undo, redo"),
    (
        "Ctrl+X, Ctrl+C, Ctrl+V, Ctrl+A",
        "Cut, copy, paste, select all",
    ),
    ("Ctrl+B, Ctrl+I", "Bold, italic"),
    ("Alt+Up, Alt+Down", "Move a chapter in the list"),
];

#[derive(Clone, Debug)]
pub struct Item {
    pub label: &'static str,
    pub keys: &'static str,
    pub msg: Msg,
    pub checked: bool,
}
fn item(label: &'static str, keys: &'static str, msg: Msg) -> Item {
    Item {
        label,
        keys,
        msg,
        checked: false,
    }
}

// The menu that Alt and this letter opens. AltGr also holds Ctrl, and is left alone.
pub fn opened_by(key: &keyboard::Key, modifiers: keyboard::Modifiers) -> Option<Menu> {
    match key {
        keyboard::Key::Named(Named::F10) if modifiers.is_empty() => Some(Menu::File),
        keyboard::Key::Character(c) if modifiers == keyboard::Modifiers::ALT => {
            let letter = c.to_lowercase().chars().next()?;
            let found = MENUS.iter().find(|(_, _, key)| *key == letter);
            found.map(|(menu, ..)| *menu)
        }
        _ => None,
    }
}

impl App {
    // Only what can be done now is listed.
    pub fn items(&self, menu: Menu) -> Vec<Item> {
        let mut all = Vec::new();
        let writing = self.writing();
        let selected = self.editor.content.selection().is_some();
        match menu {
            Menu::File => {
                all.push(item("New", "Ctrl+N", Msg::New));
                all.push(item("Open…", "Ctrl+O", Msg::Open));
                if writing {
                    all.push(item("Save", "Ctrl+S", Msg::Save));
                }
                if writing && (self.book.is_none() || self.failed.is_some()) {
                    all.push(item("Save as…", "Ctrl+Shift+S", Msg::SaveAs));
                }
                all.push(item("← Bookshelf", "", Msg::Shelf));
                all.push(item("Exit", "", Msg::Close));
            }
            Menu::Edit => {
                if self.can_undo() {
                    all.push(item("Undo", "Ctrl+Z", Msg::Undo));
                }
                if self.can_redo() {
                    all.push(item("Redo", "Ctrl+Y", Msg::Redo));
                }
                if writing && selected {
                    all.push(item("Cut", "Ctrl+X", Msg::Cut));
                }
                if selected {
                    all.push(item("Copy", "Ctrl+C", Msg::Copy));
                }
                if writing {
                    all.push(item("Paste", "Ctrl+V", Msg::Paste));
                }
                if !self.editor.content.is_empty() {
                    all.push(item("Select all", "Ctrl+A", Msg::SelectAll));
                }
            }
            Menu::Format => {
                if writing && self.book.is_some() {
                    all.push(item("Bold", "Ctrl+B", Msg::Style(Style::Bold)));
                    all.push(item("Italic", "Ctrl+I", Msg::Style(Style::Italic)));
                }
                let fonts = if self.show_fonts {
                    "Hide fonts"
                } else {
                    "Fonts"
                };
                all.push(item(fonts, "", Msg::ToggleFonts));
            }
            Menu::View => {
                for (label, night) in [("Page: Paper", false), ("Page: Night", true)] {
                    let mut choice = item(label, "", Msg::Night(night));
                    choice.checked = self.prefs.night == night;
                    all.push(choice);
                }
            }
            Menu::Window => {
                all.push(item("Minimize", "", Msg::Minimize));
                all.push(item("Maximize or restore", "", Msg::Maximize));
            }
            Menu::Help => {
                all.push(item("Keyboard shortcuts", "", Msg::Shortcuts));
                all.push(item("About NeoFlash", "", Msg::About));
            }
        }
        all
    }

    pub fn open_menu(&mut self, menu: Option<Menu>) {
        self.menu = menu;
        self.menu_at = 0;
    }

    // What a key does while a menu is open. Gives back the command chosen.
    pub fn menu_step(&mut self, key: &keyboard::Key) -> Option<Msg> {
        let menu = self.menu?;
        let keyboard::Key::Named(key) = key else {
            return None;
        };
        let items = self.items(menu);
        let count = items.len().max(1);
        let at = MENUS.iter().position(|(m, ..)| *m == menu).unwrap_or(0);
        match key {
            Named::ArrowDown | Named::Tab => self.menu_at = (self.menu_at + 1) % count,
            Named::ArrowUp => self.menu_at = (self.menu_at + count - 1) % count,
            Named::ArrowRight => self.open_menu(Some(MENUS[(at + 1) % MENUS.len()].0)),
            Named::ArrowLeft => {
                self.open_menu(Some(MENUS[(at + MENUS.len() - 1) % MENUS.len()].0));
            }
            Named::Escape | Named::F10 => {
                self.open_menu(None);
                self.focus = None;
            }
            Named::Enter | Named::Space => {
                let chosen = items.get(self.menu_at).map(|item| item.msg.clone());
                self.open_menu(None);
                self.focus = None;
                return chosen;
            }
            _ => {}
        }
        None
    }

    // Cut, copy, paste and select all, by the same rules as their keys.
    pub fn edit_command(&mut self, msg: Msg) -> Task<Msg> {
        match msg {
            Msg::SelectAll => self.update(Msg::Edit(Action::SelectAll)),
            Msg::Copy => match self.editor.content.selection() {
                Some(words) => Task::batch([clipboard::write(words), self.settle()]),
                None => self.settle(),
            },
            Msg::Cut => {
                let Some(words) = self.editor.content.selection() else {
                    return self.settle();
                };
                let task = self.update(Msg::Edit(Action::Edit(Edit::Delete)));
                // Words that could not be taken out are not copied.
                if self.refused.is_some() || !self.writing() {
                    return Task::batch([task, self.settle()]);
                }
                Task::batch([task, clipboard::write(words), self.settle()])
            }
            Msg::Paste => Task::batch([clipboard::read().map(Msg::Pasted), self.settle()]),
            Msg::Pasted(Some(words)) if !words.is_empty() => {
                let paste = Action::Edit(Edit::Paste(Arc::new(words)));
                let task = self.update(Msg::Edit(paste));
                Task::batch([task, self.settle()])
            }
            _ => self.settle(),
        }
    }

    // The open menu, drawn over the page so that the text stays where it is.
    pub fn menu_layer(&self) -> Element<'_, Msg> {
        let Some(open) = self.menu else {
            return space().into();
        };
        let colours = self.paint();
        let at = MENUS.iter().position(|(m, ..)| *m == open).unwrap_or(0);
        let rows = self.items(open).into_iter().enumerate().map(|(i, item)| {
            let focused = i == self.menu_at;
            let mark = if item.checked { "• " } else { "" };
            let line = row![
                text(format!("{mark}{}", item.label)).size(14),
                space().width(Fill),
                text(item.keys).size(12).color(colours.soft)
            ]
            .spacing(16)
            .align_y(iced::Center);
            button(line)
                .width(Fill)
                .padding([6, 12])
                .on_press(item.msg)
                .style(move |_, status| button::Style {
                    background: (focused || status == button::Status::Hovered)
                        .then(|| colours.now.into()),
                    text_color: colours.ink,
                    border: iced::border::rounded(4),
                    ..Default::default()
                })
                .into()
        });
        let list = container(column(rows))
            .width(LIST)
            .padding(6)
            .style(move |_| container::Style {
                background: Some(colours.page.into()),
                border: iced::border::color(colours.rule).width(1).rounded(6),
                ..Default::default()
            });
        // The last menus open leftwards, so that they stay in a small window.
        let title = EDGE + NAME + BACK + 2. * GAP + at as f32 * (TITLE + GAP);
        let left = if at >= 3 { title + TITLE - LIST } else { title };
        let outside = mouse_area(
            container(opaque(list))
                .padding(iced::padding::left(left.max(0.)))
                .width(Fill)
                .height(Fill),
        )
        .on_press(Msg::Menu(None));
        column![space().height(HEIGHT), opaque(outside)].into()
    }
}

// The page with its open menu in front. Both are always there, so that opening a
// menu does not rebuild the page below it.
pub fn over<'a>(page: Element<'a, Msg>, menu: Element<'a, Msg>) -> Element<'a, Msg> {
    stack![page, menu].into()
}

#[cfg(test)]
#[path = "menu_tests.rs"]
mod tests;
