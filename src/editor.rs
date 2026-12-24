use crate::document::canonical;
use iced::widget::text_editor::{self, Action, Content, Cursor, Edit};
use unicode_segmentation::UnicodeSegmentation;

struct Snapshot {
    text: String,
    cursor: Cursor,
}

#[derive(Default)]
pub struct Editor {
    pub content: Content,
    pub words: usize,
    past: Vec<Snapshot>,
    future: Vec<Snapshot>,
}
impl Editor {
    pub fn new(s: &str) -> Self {
        Self {
            content: Content::with_text(s),
            words: s.unicode_words().count(),
            ..Default::default()
        }
    }
    pub fn text(&self) -> String {
        canonical(&self.content.text())
    }
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
    fn snapshot(&self) -> Snapshot {
        Snapshot {
            text: self.text(),
            cursor: self.content.cursor(),
        }
    }
    fn restore(&mut self, s: Snapshot) {
        self.content = Content::with_text(&s.text);
        self.content.move_to(s.cursor);
        self.words = s.text.unicode_words().count();
    }
    pub fn undo(&mut self) {
        if let Some(s) = self.past.pop() {
            self.future.push(self.snapshot());
            self.restore(s);
        }
    }
    pub fn redo(&mut self) {
        if let Some(s) = self.future.pop() {
            self.past.push(self.snapshot());
            self.restore(s);
        }
    }
    // Iced exposes byte offsets. Select a complete cluster before deleting it.
    fn select_cluster(&mut self, back: bool) {
        let mut cursor = self.content.cursor();
        if self.content.selection().is_some_and(|s| !s.is_empty()) {
            return;
        }
        let pos = cursor.position;
        let Some(line) = self.content.line(pos.line) else {
            return;
        };
        let col = pos.column;
        let range = line
            .text
            .grapheme_indices(true)
            .find(|(i, g)| {
                if back {
                    *i < col && col <= i + g.len()
                } else {
                    *i <= col && col < i + g.len()
                }
            })
            .map(|(i, g)| (i, i + g.len()));
        drop(line);
        if let Some((start, end)) = range {
            cursor.position.column = start;
            cursor.selection = Some(text_editor::Position {
                line: pos.line,
                column: end,
            });
            self.content.move_to(cursor);
        }
    }
    pub fn apply(&mut self, action: Action) {
        if !action.is_edit() {
            self.content.perform(action);
            return;
        }
        let before = self.snapshot();
        match action {
            Action::Edit(Edit::Backspace) => self.select_cluster(true),
            Action::Edit(Edit::Delete) => self.select_cluster(false),
            _ => {}
        }
        self.content.perform(action);
        let after = self.text();
        if before.text != after {
            self.words = after.unicode_words().count();
            self.future.clear();
            self.past.push(before);
            while self.past.len() > 1
                && (self.past.len() > 100
                    || self.past.iter().map(|s| s.text.len()).sum::<usize>() > 8_000_000)
            {
                self.past.remove(0);
            }
        }
    }
}
#[cfg(test)]
#[path = "editor_tests.rs"]
mod tests;
