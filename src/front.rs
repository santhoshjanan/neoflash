// The title page: a sheet of its own before the first chapter.
// NEO's rules are reference/neo at d01b351, app/typing-rules.js (MIT, Hugh Howey).
use super::*;
use iced::{
    Center,
    font::{Style as Slant, Weight},
    widget::{column, text_input},
};
use keyboard::{Key, Modifiers, key::Named};

const FIELDS: [(&str, &str); 3] = [
    ("front-title", "Untitled"),
    ("front-subtitle", "Subtitle (optional)"),
    ("front-author", "Author"),
];

// The title, subtitle and author as typed, and the field with the keyboard.
pub struct Front {
    pub words: [String; 3],
    at: usize,
    pub failed: Option<String>,
}

impl App {
    // Only a book that can be written has a title page to write on.
    pub fn may_front(&self) -> bool {
        self.screen == Screen::Page && self.ask.is_none() && self.may_arrange()
    }
    // The chapter on the page is saved first, and stays below the title page.
    pub fn open_front(&mut self) {
        if !self.may_front() || self.dirty && !self.save_book() {
            return;
        }
        self.focus = None;
        self.adding = None;
        self.composing = false;
        self.close_peek();
        if self.front.is_none() {
            self.show_front();
        }
    }
    pub fn enter_title_from_below(&mut self) {
        self.open_front();
        if let Some(front) = &mut self.front {
            front.at = FIELDS.len() - 1;
        }
    }
    // Navigation follows the list, including front matter. Only Enter creates a chapter.
    pub fn leave_title_downward(&mut self) -> Task<Msg> {
        if self.on_front()
            && !self.composing
            && let Some(first) = self
                .book
                .as_ref()
                .and_then(|open| open.book.entries.first())
        {
            return self.update(Msg::OpenChapter(first.id.clone()));
        }
        Task::none()
    }
    // The title page as the book has it.
    pub fn show_front(&mut self) {
        self.front = self.book.as_ref().map(|open| Front {
            words: open.book.details(),
            at: 0,
            failed: None,
        });
    }
    fn on_front(&self) -> bool {
        self.front.is_some()
            && self.screen == Screen::Page
            && self.ask.is_none()
            && self.focus.is_none()
    }
    pub fn front_changed(&self) -> bool {
        let front = self.front.as_ref().zip(self.book.as_ref());
        front.is_some_and(|(front, open)| open.book.renames(&front.words))
    }
    // What cannot be saved stays typed, with the reason.
    pub fn save_front(&mut self) -> bool {
        if self.front_changed() {
            self.keep_morning();
        }
        let (Some(front), Some(open)) = (&mut self.front, &mut self.book) else {
            return true;
        };
        let done = open.book.name(&front.words);
        front.failed = done.err().map(|error| error.to_string());
        front.failed.is_none()
    }
    // Enter goes to the first chapter of the story, and makes one if there is none.
    pub fn begin_story(&mut self) {
        if self.front.is_none() || !self.ready_to_arrange() || !self.ensure_story() {
            return;
        }
        let entries = self.book.as_ref().map(|open| &open.book.entries);
        let first = entries.and_then(|all| all.iter().find(|e| e.story));
        if let Some(id) = first.map(|e| e.id.clone()) {
            self.open_chapter(&id);
            self.move_caret(0, 0);
            self.name_new();
        }
    }
    // Every key on the title page. A field keeps the ones not named here.
    pub fn front_key(
        &mut self,
        key: &Key,
        modifiers: Modifiers,
        repeat: bool,
    ) -> Option<Task<Msg>> {
        if !self.on_front() {
            return None;
        }
        let front = self.front.as_mut()?;
        let chapter = self.book.as_ref().is_some_and(|o| !o.current.is_empty());
        let last = FIELDS.len() - 1;
        let msg = match key {
            Key::Character(c) if modifiers == Modifiers::COMMAND && !repeat => match c.as_str() {
                "s" => Msg::Save,
                "n" => Msg::New,
                "o" => Msg::Open,
                _ => return Some(Task::none()),
            },
            Key::Named(Named::F6) => return None,
            Key::Named(Named::Enter | Named::Escape) if self.composing => {
                return Some(Task::none());
            }
            Key::Named(Named::Enter) if !repeat => {
                // From field to field, and then to the story.
                if front.at < last {
                    if self.save_front()
                        && let Some(front) = &mut self.front
                    {
                        front.at += 1;
                    }
                    return Some(self.settle());
                }
                self.held = true;
                Msg::Story
            }
            Key::Named(Named::Escape) if chapter => {
                if self.save_front() {
                    self.front = None;
                }
                return Some(self.settle());
            }
            Key::Named(Named::ArrowUp | Named::ArrowDown | Named::PageDown | Named::End)
                if self.composing =>
            {
                return Some(Task::none());
            }
            Key::Named(Named::End) if modifiers == Modifiers::COMMAND => Msg::BookEdge(true),
            Key::Named(Named::PageDown) => return Some(self.leave_title_downward()),
            Key::Named(Named::ArrowDown) if front.at == last => {
                let task = self.leave_title_downward();
                if self.front.is_some() {
                    return Some(task);
                }
                // The name of the chapter is the next line.
                self.begin_title(None);
                return Some(Task::batch([task, self.settle()]));
            }
            Key::Named(Named::Tab) if modifiers.shift() => {
                front.at = front.at.checked_sub(1).unwrap_or(last);
                return Some(self.settle());
            }
            Key::Named(Named::Tab) => {
                front.at = (front.at + 1) % FIELDS.len();
                return Some(self.settle());
            }
            Key::Named(Named::ArrowDown) => {
                front.at += 1;
                return Some(self.settle());
            }
            Key::Named(Named::ArrowUp) if front.at > 0 => {
                front.at -= 1;
                return Some(self.settle());
            }
            _ => return Some(Task::none()),
        };
        Some(self.update(msg))
    }

    // The field that has the keyboard, by its widget ID.
    pub fn field(&self) -> Option<&'static str> {
        // An open menu has it instead.
        if self.opened().is_some() {
            return None;
        }
        if self.on_front() {
            return self.front.as_ref().map(|front| FIELDS[front.at].0);
        }
        match self.ask {
            Some(Ask::ShelfName { .. }) => (self.focus == Some(0)).then_some("shelf-name"),
            Some(Ask::Outline { .. }) => Some("outline-line"),
            Some(Ask::Goals { .. }) => self.goal_field(),
            Some(Ask::Setup { looks: false, .. }) => {
                ["setup-author", "setup-pen"].get(self.focus?).copied()
            }
            _ => None,
        }
    }
    pub fn type_field(&mut self, at: usize, text: String) {
        if matches!(self.ask, Some(Ask::Goals { .. })) {
            return self.type_goal(at, text);
        }
        match &mut self.ask {
            Some(Ask::ShelfName { typed, .. }) => {
                *typed = text;
                self.focus = Some(0);
            }
            Some(Ask::Outline { words, emptied, .. }) => {
                *emptied = text.is_empty() && !words.is_empty();
                *words = text;
            }
            Some(Ask::Setup { looks: false, .. }) => {
                let answers = [&mut self.setup.author, &mut self.setup.pen];
                if let Some(field) = answers.into_iter().nth(at) {
                    *field = text;
                    // The pointer may have gone to the field without the keyboard.
                    self.focus = Some(at);
                }
            }
            None => {
                if let Some(front) = &mut self.front
                    && let Some(field) = front.words.get_mut(at)
                {
                    *field = text;
                    front.at = at;
                    self.focus = None;
                    self.hush();
                }
            }
            _ => {}
        }
    }
    pub fn front_view<'a>(&self, front: &Front) -> Element<'a, Msg> {
        let colours = self.paint();
        let mut all = column![].align_x(Center).width(Fill);
        for (at, words) in front.words.iter().enumerate() {
            let (id, empty) = FIELDS[at];
            let indic = words.chars().any(typography::is_indic);
            let mut font = Font::with_name(if indic { self.indic } else { self.font });
            // The Indic fonts have no other faces.
            if !indic && at == 0 {
                font.weight = Weight::Bold;
            }
            if !indic && at == 1 && self.font != "Nirmala UI" {
                font.style = Slant::Italic;
            }
            let field = text_input(empty, words)
                .id(id)
                .on_input(move |words| Msg::Typed(at, words))
                .font(font)
                .size([34, 18, 15][at])
                .align_x(Center)
                .padding([4, 6])
                .style(move |_, _| text_input::Style {
                    background: Color::TRANSPARENT.into(),
                    border: Default::default(),
                    icon: colours.soft,
                    placeholder: colours.faint,
                    value: if at == 0 { colours.ink } else { colours.soft },
                    selection: colours.selection,
                });
            let above = [0., 10., 40.][at];
            all = all.push(container(field).padding(iced::padding::top(above)));
        }
        iced::widget::mouse_area(container(all).center_y(Fill))
            .on_scroll(|delta| {
                use iced::mouse::ScrollDelta::{Lines, Pixels};
                let (Lines { y, .. } | Pixels { y, .. }) = delta;
                Msg::Edit(text_editor::Action::Scroll {
                    lines: if y < 0. { 1 } else { 0 },
                })
            })
            .into()
    }
}
#[cfg(test)]
#[path = "front_tests.rs"]
mod tests;
