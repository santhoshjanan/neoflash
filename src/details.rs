// The book's title and author, asked for in a small window over the page.
use super::*;
use iced::widget::{column, text_input};

const FIELDS: [(&str, &str, &str); 2] = [
    ("book-title", "Title", "Untitled"),
    ("book-author", "Author", "Anonymous"),
];

impl App {
    // Only a book that can be written has a title to change.
    pub fn may_detail(&self) -> bool {
        let writable = self
            .book
            .as_ref()
            .is_some_and(|open| open.book.may_change());
        self.screen == Screen::Page && self.ask.is_none() && writable
    }
    pub fn ask_details(&mut self) {
        if !self.may_detail() {
            return;
        }
        let Some(open) = &self.book else {
            return;
        };
        let (title, author) = open.book.details();
        self.ask = Some(Ask::Details {
            title,
            author,
            failed: None,
        });
        self.focus = Some(0);
        self.composing = false;
    }
    // The field that has the keyboard, by its widget ID.
    pub fn field(&self) -> Option<&'static str> {
        let ids = match self.ask {
            Some(Ask::Outline { .. }) => return Some("outline-line"),
            Some(Ask::Details { .. }) => [FIELDS[0].0, FIELDS[1].0],
            Some(Ask::Setup { looks: false, .. }) => ["setup-author", "setup-pen"],
            _ => return None,
        };
        ids.get(self.focus?).copied()
    }
    // What Enter does in a field.
    pub fn enter_in_field(&self) -> Msg {
        match self.ask {
            Some(Ask::Setup { .. }) => Msg::SetupNext,
            _ => Msg::DetailsDone,
        }
    }
    pub fn type_field(&mut self, at: usize, text: String) {
        if let Some(Ask::Outline { words, emptied, .. }) = &mut self.ask {
            *emptied = text.is_empty() && !words.is_empty();
            *words = text;
            return;
        }
        let fields = match &mut self.ask {
            Some(Ask::Details { title, author, .. }) => [title, author],
            Some(Ask::Setup { looks: false, .. }) => [&mut self.setup.author, &mut self.setup.pen],
            _ => return,
        };
        if let Some(field) = fields.into_iter().nth(at) {
            *field = text;
        }
        // The pointer may have gone to the field without the keyboard.
        self.focus = Some(at);
    }
    // What cannot be saved stays typed, with the reason.
    pub fn save_details(&mut self) {
        let Some(Ask::Details {
            title,
            author,
            failed,
        }) = &mut self.ask
        else {
            return;
        };
        let Some(open) = &mut self.book else {
            return;
        };
        match open.book.name(title, author) {
            Ok(()) => self.stay(),
            Err(error) => *failed = Some(error.to_string()),
        }
    }
    pub fn detail_fields<'a>(
        &self,
        title: &str,
        author: &str,
        failed: Option<&str>,
    ) -> Vec<Element<'a, Msg>> {
        let mut all: Vec<Element<'a, Msg>> = Vec::new();
        for (at, words) in [title, author].into_iter().enumerate() {
            let (id, label, empty) = FIELDS[at];
            let font = if words.chars().any(typography::is_indic) {
                self.indic
            } else {
                self.font
            };
            let field = text_input(empty, words)
                .id(id)
                .on_input(move |words| Msg::Typed(at, words))
                .font(Font::with_name(font))
                .size(18)
                .padding([6, 8]);
            all.push(column![text(label).size(13), field].spacing(4).into());
        }
        if let Some(why) = failed {
            all.push(text(format!("Not saved · {why}")).size(14).into());
        }
        all
    }
}
#[cfg(test)]
#[path = "details_tests.rs"]
mod tests;
