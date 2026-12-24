use super::*;
use iced::widget::{center, column, opaque, scrollable, stack};
use iced::{Border, event, widget::text::Wrapping};
use keyboard::{Key, key::Named};
use std::path::PathBuf;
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
}
// A question that waits in front of the current screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    Leave,
    Missing(BookId, Option<String>),
    Problem(String),
}

fn explain(error: &io::Error) -> String {
    if error.kind() == io::ErrorKind::InvalidData {
        "This file is not readable as UTF-8 text. Nothing was added or changed.".into()
    } else {
        error.to_string()
    }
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
        self.screen = Screen::Shelf;
        self.ask = None;
        self.missing = self
            .library
            .books()
            .filter(|(_, path)| !path.is_file())
            .map(|(id, _)| id)
            .collect();
        let path = self.doc.path.as_deref();
        let current = self.library.books().find(|(_, known)| Some(*known) == path);
        let current = current.map(|(id, _)| id);
        self.focus_book(current);
    }
    // The given book, else the first one, else New book.
    fn focus_book(&mut self, id: Option<BookId>) {
        let index = self
            .library
            .books()
            .position(|(known, _)| Some(known) == id)
            .unwrap_or(0);
        self.focus = Some(self.first_book() + index);
    }
    fn first_book(&self) -> usize {
        1 + usize::from(self.can_retry())
    }
    fn can_retry(&self) -> bool {
        self.shelf_problem.is_some() && self.settings_dir.is_some()
    }
    pub fn request_shelf(&mut self) {
        if self.dirty {
            self.ask = Some(Ask::Leave);
            self.focus = Some(1);
        } else {
            self.enter_shelf();
        }
    }
    pub fn stay(&mut self) {
        let asked = self.ask.take();
        if self.screen == Screen::Page {
            self.focus = None;
        } else if let Some(Ask::Missing(id, _)) = asked {
            self.focus_book(Some(id));
        } else {
            self.enter_shelf();
        }
    }
    pub fn leave(&mut self, choose: impl FnOnce(bool) -> Option<PathBuf>) -> io::Result<()> {
        self.stay();
        if self.dirty {
            self.file(Msg::Save, choose)?;
        }
        if !self.dirty {
            self.enter_shelf();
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
        if self.doc.path != doc.path || self.editor.text() != doc.text {
            self.editor = Editor::new(&doc.text);
        }
        self.doc = doc;
        self.dirty = false;
        self.clear_checkpoint();
        self.enter_page();
    }
    fn ask_missing(&mut self, id: BookId, problem: Option<String>) {
        self.ask = Some(Ask::Missing(id, problem));
        self.focus = Some(0);
    }
    pub fn locate(&mut self, id: BookId, choose: impl FnOnce(bool) -> Option<PathBuf>) {
        let Some(path) = choose(true) else {
            return;
        };
        let found = Document::open(&path).and_then(|doc| {
            self.library.rebind(id, &path)?;
            Ok(doc)
        });
        match found {
            Ok(doc) => {
                self.save_list();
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
            Some(Ask::Leave) => vec![own("Keep writing", Msg::Stay), own("Save as…", Msg::Leave)],
            Some(Ask::Missing(id, _)) => vec![
                own("Locate…", Msg::Locate(*id)),
                own("Remove from Bookshelf", Msg::Remove(*id)),
                own("Close", Msg::Stay),
            ],
            Some(Ask::Problem(_)) => vec![own("Close", Msg::Stay)],
        }
    }
    // The controls of the current screen, also while a question waits in front of it.
    pub fn controls(&self) -> Vec<(String, Msg)> {
        let mut all = Vec::new();
        let mut add = |label: &str, msg| all.push((label.to_owned(), msg));
        if self.screen == Screen::Shelf {
            add("Open…", Msg::Open);
            if self.can_retry() {
                add("Retry", Msg::Retry);
            }
            for (id, _) in self.library.books() {
                add(&self.library.title(id), Msg::OpenBook(id));
            }
            add("New book", Msg::New);
            return all;
        }
        add("← Bookshelf", Msg::Shelf);
        add("New", Msg::New);
        add("Open", Msg::Open);
        add("Save as", Msg::SaveAs);
        add("Save", Msg::Save);
        if self.editor.can_undo() {
            add("Undo", Msg::Undo);
        }
        if self.editor.can_redo() {
            add("Redo", Msg::Redo);
        }
        let fonts = if self.show_fonts {
            "Hide fonts"
        } else {
            "Fonts"
        };
        add(fonts, Msg::ToggleFonts);
        if self.can_retry() {
            add("Retry", Msg::Retry);
        }
        all
    }
    pub fn key(&mut self, key: Key, modifiers: keyboard::Modifiers, repeat: bool) -> Task<Msg> {
        self.held &= repeat;
        let on_page = self.screen == Screen::Page && self.ask.is_none();
        if let Key::Character(c) = &key {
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
        if on_page && key == Named::F6 {
            self.focus = self.focus.is_none().then_some(0);
            return self.settle();
        }
        let Some(focus) = self.focus else {
            return self.settle();
        };
        let mut choices = self.choices();
        let focus = focus.min(choices.len() - 1);
        let step = match key {
            Named::Tab if modifiers.shift() => choices.len() - 1,
            Named::ArrowLeft | Named::ArrowUp => choices.len() - 1,
            Named::Tab | Named::ArrowRight | Named::ArrowDown => 1,
            Named::Enter | Named::Space if !repeat => {
                if on_page {
                    self.focus = None;
                }
                let msg = choices.swap_remove(focus).1;
                // A system file window takes the key release with it.
                self.held = !matches!(
                    msg,
                    Msg::Open | Msg::Save | Msg::SaveAs | Msg::Leave | Msg::Locate(_)
                );
                return self.update(msg);
            }
            Named::Escape if on_page => {
                self.focus = None;
                return self.settle();
            }
            Named::Escape if self.ask.is_some() => return self.update(Msg::Stay),
            _ => return Task::none(),
        };
        let focus = (focus + step) % choices.len();
        self.focus = Some(focus);
        if self.screen == Screen::Shelf && self.ask.is_none() {
            return operation::snap_to(
                "books",
                scrollable::RelativeOffset {
                    x: 0.,
                    y: focus as f32 / (choices.len() - 1) as f32,
                },
            );
        }
        Task::none()
    }
    // Typing goes to the page only when nothing else is waiting for a key.
    pub fn settle(&self) -> Task<Msg> {
        operation::focus(if self.typing() { "draft" } else { "controls" })
    }
    pub fn typing(&self) -> bool {
        self.screen == Screen::Page && self.focus.is_none() && self.ask.is_none() && !self.held
    }
    pub fn keys(&self) -> iced::Subscription<Msg> {
        use iced::Event::Keyboard;
        use keyboard::Event::{KeyPressed, KeyReleased};
        if self.held {
            return event::listen_with(|event, _, _| match event {
                Keyboard(KeyReleased { .. }) => Some(Msg::Released),
                Keyboard(KeyPressed {
                    key,
                    modifiers,
                    repeat: false,
                    ..
                }) => Some(Msg::Key(key, modifiers, false)),
                _ => None,
            });
        }
        if self.screen == Screen::Page && self.ask.is_none() && self.focus.is_none() {
            return event::listen_with(|event, _, _| match event {
                Keyboard(KeyPressed {
                    key: key @ Key::Named(Named::F6),
                    modifiers,
                    repeat: false,
                    ..
                }) => Some(Msg::Key(key, modifiers, false)),
                _ => None,
            });
        }
        event::listen_with(|event, _, _| match event {
            Keyboard(KeyPressed {
                key,
                modifiers,
                repeat,
                ..
            }) => Some(Msg::Key(key, modifiers, repeat)),
            _ => None,
        })
    }

    pub fn shelf_view(&self) -> Element<'_, Msg> {
        let mut choices = self.controls().into_iter().enumerate();
        let focus = self.focus.filter(|_| self.ask.is_none());
        let (_, (open, msg)) = choices.next().expect("Open is always there");
        let count = self.library.books().count();
        let header = row![
            text("Bookshelf").font(Font::with_name("Georgia")).size(36),
            space().width(Fill),
            plain(open, msg, focus == Some(0)),
        ]
        .align_y(iced::Center);
        let problem = self.shelf_problem.as_ref().map(|problem| {
            let retry = self.can_retry().then(|| {
                let (i, (label, msg)) = choices.next().expect("Retry follows Open");
                plain(label, msg, focus == Some(i))
            });
            row![text(problem).size(14).color(ALERT).width(Fill), retry]
                .spacing(16)
                .align_y(iced::Center)
        });
        let label = row![
            text("Works in Progress")
                .font(Font::with_name("Georgia"))
                .size(23),
            text(match count {
                0 => "No books yet".into(),
                1 => "1 book".into(),
                n => format!("{n} books"),
            })
            .size(13)
            .color(SOFT),
        ]
        .spacing(13)
        .align_y(iced::Center);
        let tiles = choices.map(|(i, (title, msg))| self.tile(title, msg, focus == Some(i)));
        let rack = column![
            container(row(tiles).spacing(28).wrap().vertical_spacing(28)).padding([0, 16]),
            container(space().height(6))
                .width(Fill)
                .style(|_| container::background(RAIL)),
            text(self.caption(focus))
                .size(13)
                .color(SOFT)
                .wrapping(Wrapping::WordOrGlyph),
        ]
        .spacing(10);
        let body = column![header, problem, label, rack]
            .spacing(24)
            .max_width(1010);
        container(scrollable(container(body).center_x(Fill).padding([34, 40])).id("books"))
            .width(Fill)
            .height(Fill)
            .style(|_| container::Style {
                text_color: Some(CREAM),
                ..container::background(NIGHT)
            })
            .into()
    }
    // The full location of the book the keyboard is on.
    fn caption(&self, focus: Option<usize>) -> String {
        focus
            .and_then(|i| i.checked_sub(self.first_book()))
            .and_then(|i| self.library.books().nth(i))
            .map(|(_, path)| path.display().to_string())
            .unwrap_or_default()
    }
    fn tile(&self, title: String, msg: Msg, focused: bool) -> Element<'_, Msg> {
        let id = match msg {
            Msg::OpenBook(id) => Some(id),
            _ => None,
        };
        let missing = id.is_some_and(|id| self.missing.contains(&id));
        let content: Element<_> = if let Some(id) = id {
            let indic = title.chars().any(typography::is_indic);
            let font = if indic { "Rachana" } else { "Georgia" };
            let (title, size) = cover(&title);
            let line = size * 1.4;
            column![
                container(
                    text(title)
                        .font(Font::with_name(font))
                        .size(size)
                        .width(Fill)
                        .align_x(iced::Center)
                        .line_height(iced::Pixels(line))
                        .wrapping(Wrapping::Word)
                )
                .height((126. / line).floor() * line)
                .clip(true),
                space().height(Fill),
                missing.then(|| text("File not found").size(13).color(GOLD)),
                container(
                    text(break_words(&self.library.place(id), 12.))
                        .size(12)
                        .align_x(iced::Center)
                        .wrapping(Wrapping::Word)
                )
                .max_height(34)
                .clip(true),
            ]
            .spacing(4)
            .align_x(iced::Center)
            .into()
        } else {
            center(
                column![text("+").size(30).color(GOLD), text(title).size(15)].align_x(iced::Center),
            )
            .into()
        };
        let cloth = match id {
            Some(_) if missing => GREY,
            Some(id) => CLOTH[id.shade(CLOTH.len())],
            None => NIGHT,
        };
        button(content)
            .width(148)
            .height(210)
            .padding([16, 10])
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
            })
            .into()
    }
    pub fn ask_view<'a>(&self, base: Element<'a, Msg>) -> Element<'a, Msg> {
        let line = |s: String| text(s).size(15).wrapping(Wrapping::WordOrGlyph);
        let (title, lines): (_, Vec<Element<_>>) = match &self.ask {
            None => return base,
            Some(Ask::Leave) if !self.dirty => (
                "Your changes are saved",
                vec![line("You can go to the Bookshelf now.".into()).into()],
            ),
            Some(Ask::Leave) if self.doc.path.is_some() => (
                "Save your changes first?",
                vec![line("The latest changes are not in the file yet.".into()).into()],
            ),
            Some(Ask::Leave) => (
                "Save this draft first?",
                vec![
                    line("The draft has no file yet. Save it before you leave the page.".into())
                        .into(),
                ],
            ),
            Some(Ask::Problem(problem)) => (
                "This book can’t be opened",
                vec![line(problem.clone()).into()],
            ),
            Some(Ask::Missing(id, problem)) => {
                let path = self.library.path(*id).unwrap_or(Path::new(""));
                let mut lines = vec![
                    line(format!("{} was last opened from", self.library.title(*id))).into(),
                    line(path.display().to_string()).color(GOLD).into(),
                ];
                if let Some(problem) = problem {
                    lines.push(line(problem.clone()).color(ALERT).into());
                }
                lines.push(
                    line("Removing the book never deletes the file.".into())
                        .size(13)
                        .color(SOFT)
                        .into(),
                );
                ("File not found", lines)
            }
        };
        let actions = self
            .choices()
            .into_iter()
            .enumerate()
            .map(|(i, (label, msg))| plain(label, msg, self.focus == Some(i)));
        let card = container(
            column![
                text(title).font(Font::with_name("Georgia")).size(26),
                column(lines).spacing(8),
                row(actions).spacing(10)
            ]
            .spacing(20),
        )
        .width(470)
        .padding(28)
        .style(|_| container::Style {
            text_color: Some(CREAM),
            background: Some(CARD.into()),
            border: iced::border::color(color!(0x54544b)).width(1).rounded(8),
            ..Default::default()
        });
        stack![
            base,
            opaque(center(card).style(|_| container::background(Color::BLACK.scale_alpha(0.55))))
        ]
        .into()
    }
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
fn plain<'a>(label: String, msg: Msg, focused: bool) -> Element<'a, Msg> {
    button(text(label).size(15))
        .padding([8, 14])
        .on_press(msg)
        .style(move |_, status| button::Style {
            background: (status == button::Status::Hovered).then(|| color!(0x3a3b37).into()),
            text_color: CREAM,
            border: Border {
                color: if focused { GOLD } else { color!(0x54544b) },
                width: if focused { 2. } else { 1. },
                radius: 5.into(),
            },
            ..Default::default()
        })
        .into()
}

#[cfg(test)]
#[path = "shelf_tests.rs"]
mod tests;
