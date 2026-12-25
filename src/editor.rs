use crate::{
    document::canonical,
    markup::{Chapter, Place, Shown, Style},
    progress::{Unit, count},
};
use iced::widget::text_editor::{self, Action, Content, Cursor, Edit};
use std::rc::Rc;
use unicode_segmentation::UnicodeSegmentation;

struct Snapshot {
    text: String,
    chapter: Option<Chapter>,
    cursor: Cursor,
}

#[derive(Default)]
pub struct Editor {
    pub content: Content,
    pub words: usize,
    // What is counted.
    unit: Unit,
    // Where bold and italic words are, for each line on the page.
    pub styles: Rc<Vec<Vec<Shown>>>,
    // None for a text file. Otherwise the page always shows this chapter's words.
    chapter: Option<Chapter>,
    // Bold and italic as switched for the next words.
    next: Option<(bool, bool)>,
    past: Vec<Snapshot>,
    future: Vec<Snapshot>,
}
impl Editor {
    pub fn new(s: &str) -> Self {
        Self {
            content: Content::with_text(s),
            words: count(s, Unit::Words),
            ..Default::default()
        }
    }
    pub fn styled(chapter: Chapter) -> Self {
        Self {
            styles: Rc::new(chapter.all_styles()),
            ..Self::new(&chapter.text())
        }
        .with(chapter)
    }
    fn with(mut self, chapter: Chapter) -> Self {
        self.words = chapter.count(self.unit);
        self.chapter = Some(chapter);
        self
    }
    pub fn set_unit(&mut self, unit: Unit) {
        if unit != self.unit {
            self.unit = unit;
            self.words = self.count(unit);
        }
    }
    pub fn count(&self, unit: Unit) -> usize {
        match &self.chapter {
            Some(chapter) => chapter.count(unit),
            None => count(&self.text(), unit),
        }
    }
    pub fn chapter(&self) -> Option<&Chapter> {
        self.chapter.as_ref()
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
            chapter: self.chapter.clone(),
            cursor: self.content.cursor(),
        }
    }
    fn restore(&mut self, s: Snapshot) {
        self.content = Content::with_text(&s.text);
        self.content.move_to(s.cursor);
        self.words = count(&s.text, self.unit);
        self.next = None;
        self.show(s.chapter);
    }
    fn show(&mut self, chapter: Option<Chapter>) {
        let styles = chapter.as_ref().map(Chapter::all_styles);
        self.styles = Rc::new(styles.unwrap_or_default());
        if let Some(chapter) = &chapter {
            self.words = chapter.count(self.unit);
        }
        self.chapter = chapter;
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
    // The whole letter before or after the caret, in its line.
    fn cluster(&self, back: bool) -> Option<(usize, usize)> {
        let pos = self.content.cursor().position;
        let col = pos.column;
        let line = self.content.line(pos.line)?;
        line.text
            .grapheme_indices(true)
            .map(|(i, g)| (i, i + g.len()))
            .find(|(start, end)| {
                if back {
                    *start < col && col <= *end
                } else {
                    *start <= col && col < *end
                }
            })
    }
    // Iced exposes byte offsets. Select a complete cluster before deleting it.
    fn select_cluster(&mut self, back: bool) {
        if self.content.selection().is_some_and(|s| !s.is_empty()) {
            return;
        }
        if let Some((start, end)) = self.cluster(back) {
            let line = self.content.cursor().position.line;
            self.select((line, start), (line, end));
        }
    }
    fn select(&mut self, from: Place, to: Place) {
        let position = |(line, column)| text_editor::Position { line, column };
        self.content.move_to(Cursor {
            position: position(from),
            selection: Some(position(to)),
        });
    }
    // What an edit of a chapter changed, for the history of its book.
    pub fn take_step(&mut self) -> Option<(Chapter, Cursor)> {
        self.chapter.as_ref()?;
        self.future.clear();
        let last = self.past.pop()?;
        self.past.clear();
        Some((last.chapter?, last.cursor))
    }
    // Shows another version of the chapter. Lines that stay are not touched,
    // so the page does not jump.
    pub fn become_chapter(&mut self, chapter: Chapter, cursor: Cursor) {
        let (old, new) = (self.text(), chapter.text());
        if old != new {
            let (was, now): (Vec<_>, Vec<_>) =
                (old.split('\n').collect(), new.split('\n').collect());
            let most = was.len().min(now.len()) - 1;
            let same = |(a, b): &(&&str, &&str)| a == b;
            let top = was.iter().zip(&now).take_while(same).count().min(most);
            let ends = was.iter().rev().zip(now.iter().rev());
            let bottom = ends.take_while(same).count().min(most - top);
            let last = was.len() - bottom - 1;
            self.select((top, 0), (last, was[last].len()));
            let lines = now[top..now.len() - bottom].join("\n");
            self.content.perform(Action::Edit(if lines.is_empty() {
                Edit::Backspace
            } else {
                Edit::Paste(lines.into())
            }));
            if self.text() != new {
                self.content = Content::with_text(&new);
            }
            self.words = count(&new, self.unit);
        }
        self.content.move_to(cursor);
        self.next = None;
        self.show(Some(chapter));
    }
    // The selected range, or the caret twice. For a word or line selected with
    // the mouse, Iced only tells the place of the click.
    pub fn selected(&self) -> (Place, Place) {
        let cursor = self.content.cursor();
        let place = |p: text_editor::Position| (p.line, p.column);
        let caret = place(cursor.position);
        let Some(text) = self.content.selection().filter(|s| !s.is_empty()) else {
            return (caret, caret);
        };
        let text = canonical(&text);
        let anchor = cursor.selection.map_or(caret, place);
        let (from, to) = (caret.min(anchor), caret.max(anchor));
        let line = |i: usize| {
            let line = self.content.line(i);
            line.map(|line| line.text.into_owned()).unwrap_or_default()
        };
        let middle: Vec<String> = (from.0..=to.0).map(line).collect();
        let whole = middle.join("\n");
        let last = whole.len() - middle.last().map_or(0, String::len) + to.1;
        for start in (0..=from.1).rev() {
            let end = start + text.len();
            if end >= last && whole.get(start..end) == Some(&text) {
                return ((from.0, start), (to.0, to.1 + end - last));
            }
        }
        (from, to)
    }
    pub fn apply(&mut self, action: Action) -> bool {
        if !action.is_edit() {
            if !matches!(action, Action::Scroll { .. }) {
                self.next = None;
            }
            self.content.perform(action);
            return true;
        }
        if let (Some(chapter), Action::Edit(edit)) = (&self.chapter, &action) {
            let chapter = chapter.clone();
            return self.edit_chapter(chapter, edit);
        }
        let before = self.snapshot();
        match action {
            Action::Edit(Edit::Backspace) => self.select_cluster(true),
            Action::Edit(Edit::Delete) => self.select_cluster(false),
            _ => {}
        }
        self.content.perform(action);
        if before.text != self.text() {
            self.remember(before);
        }
        true
    }
    // The chapter changes first. When it refuses, the page stays as it is.
    fn edit_chapter(&mut self, mut chapter: Chapter, edit: &Edit) -> bool {
        let (mut from, mut to) = self.selected();
        let text = match edit {
            Edit::Insert(c) if c.is_control() && *c != '\t' => return true,
            Edit::Insert(c) => c.to_string(),
            Edit::Paste(text) => canonical(text),
            Edit::Enter => "\n".into(),
            Edit::Indent | Edit::Unindent => return true,
            Edit::Backspace | Edit::Delete => String::new(),
        };
        if from == to && text.is_empty() {
            let back = matches!(edit, Edit::Backspace);
            let (line, column) = from;
            if let Some((start, end)) = self.cluster(back) {
                (from, to) = ((line, start), (line, end));
            } else if back && line > 0 {
                let above = self.content.line(line - 1);
                from = (line - 1, above.map_or(0, |line| line.text.len()));
            } else if !back && line + 1 < self.content.line_count() {
                to = (line + 1, 0);
            } else {
                return true;
            }
            debug_assert!(from <= (line, column) && (line, column) <= to);
        }
        let Ok((from, to)) = chapter.replace(from, to, &text) else {
            return false;
        };
        if let Some((bold, italic)) = self.next.take()
            && !text.is_empty()
            && !text.contains('\n')
        {
            let end = (from.0, from.1 + text.len());
            let now = chapter.typing(end);
            for (style, change) in [
                (Style::Bold, now.0 != bold),
                (Style::Italic, now.1 != italic),
            ] {
                if change && chapter.toggle(from, end, style).is_err() {
                    return false;
                }
            }
        }
        let before = self.snapshot();
        if from != to {
            self.select(from, to);
        }
        self.content.perform(Action::Edit(if text.is_empty() {
            Edit::Backspace
        } else {
            Edit::Paste(text.into())
        }));
        self.show(Some(chapter));
        self.remember(before);
        true
    }
    // Bold or italic for the selection, or for the next words when there is none.
    pub fn toggle(&mut self, style: Style) -> bool {
        let Some(mut chapter) = self.chapter.clone() else {
            return true;
        };
        let (from, to) = self.selected();
        if from == to {
            let now = chapter.typing(from);
            let (bold, italic) = self.next.unwrap_or(now);
            let next = match style {
                Style::Bold => (!bold, italic),
                Style::Italic => (bold, !italic),
            };
            self.next = (next != now).then_some(next);
            return true;
        }
        if chapter.toggle(from, to, style).is_err() {
            return false;
        }
        let before = self.snapshot();
        self.show(Some(chapter));
        self.remember(before);
        true
    }
    fn remember(&mut self, before: Snapshot) {
        self.words = self.count(self.unit);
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
#[cfg(test)]
#[path = "editor_tests.rs"]
mod tests;
