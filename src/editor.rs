use crate::markup::FLAG;
use crate::{
    carried::Transfer,
    document::canonical,
    markup::{Chapter, Numbers, Place, Shown, Style},
    progress::{Unit, count},
};
use iced::widget::text_editor::{self, Action, Content, Cursor, Edit};
use std::{ops::Range, rc::Rc};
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
    // None for a text file. Otherwise the page always shows this chapter's words, with
    // numbers for its footnotes. Everything outside the page goes by the chapter.
    chapter: Option<Chapter>,
    numbers: Numbers,
    // The footnotes of the book before this chapter.
    before: usize,
    // Whether footnotes may leave this page, because someone keeps their words.
    pub sheds: bool,
    // The words of those that the last edit took away.
    pub shed: Vec<String>,
    // The ids of the flags that it took away, other than by a cut.
    pub unflagged: Vec<String>,
    // Bold and italic as switched for the next words.
    next: Option<(bool, bool)>,
    past: Vec<Snapshot>,
    future: Vec<Snapshot>,
}
// The flags of one version of a chapter that the next one does not have.
fn gone(old: &Chapter, new: &Chapter) -> Vec<String> {
    let now = new.flags();
    let mut lost = old.flags();
    lost.retain(|id| !now.contains(id));
    lost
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
        let (page, numbers) = chapter.numbered(1);
        Self {
            styles: Rc::new(page.all_styles()),
            numbers,
            ..Self::new(&page.text())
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
    pub fn text_copy(&self) -> String {
        let mut text = self.text();
        if let Some(chapter) = self.chapter() {
            for (at, words) in chapter.notes() {
                text.push_str("\n\n");
                text.push_str(&crate::markup::raised(self.number_at(at)));
                text.push(' ');
                text.push_str(&words);
            }
        }
        text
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
            cursor: self.cursor(),
        }
    }
    // The caret and the selection in the chapter. The content has them on the page, where
    // a number can be wider than its mark.
    pub fn cursor(&self) -> Cursor {
        let bare = |place| self.numbers.bare(place, false);
        moved(self.content.cursor(), bare)
    }
    pub fn move_to(&mut self, cursor: Cursor) {
        let cursor = moved(cursor, |place| self.numbers.shown(place));
        self.content.move_to(cursor);
    }
    // The number of its first footnote follows from the chapters before it.
    pub fn number(&mut self, before: usize) {
        let cursor = self.cursor();
        if std::mem::replace(&mut self.before, before) == before {
            return;
        }
        if let Some(chapter) = self.chapter.take() {
            let next = self.next;
            self.become_chapter(chapter, cursor);
            self.next = next;
        }
    }
    // What the page shows for the footnote at this place.
    pub fn number_at(&self, at: Place) -> usize {
        self.numbers.at(at).unwrap_or(1)
    }
    // The caret never stands inside a number. It goes on as it was going, or after a
    // click to the nearer side.
    fn steady(&mut self, was: Place, click: bool) {
        let (from, to) = self.range();
        let start = self.numbers.around(from).map_or(from.1, |n| n.start);
        let end = self.numbers.around(to).map_or(to.1, |n| n.end);
        let cursor = self.content.cursor();
        let at = (cursor.position.line, cursor.position.column);
        if from != to && at != from && at != to {
            // A word taken with the mouse, where the caret only says what was clicked.
            if (start, end) != (from.1, to.1) {
                self.select((from.0, start), (to.0, end));
            }
            return;
        }
        let Some(number) = self.numbers.around(at) else {
            return;
        };
        let line = self.content.line(at.0);
        let line = line.map(|line| line.text.into_owned()).unwrap_or_default();
        let digits = |range: Range<usize>| line[range].chars().count();
        let on = if click {
            digits(number.start..at.1) >= digits(at.1..number.end)
        } else {
            at > was
        };
        let column = if on { number.end } else { number.start };
        self.content.move_to(Cursor {
            position: text_editor::Position { line: at.0, column },
            selection: cursor.selection,
        });
    }
    fn restore(&mut self, s: Snapshot) {
        if let Some(chapter) = s.chapter {
            return self.become_chapter(chapter, s.cursor);
        }
        self.content = Content::with_text(&s.text);
        self.content.move_to(s.cursor);
        self.words = count(&s.text, self.unit);
        self.next = None;
    }
    fn show(&mut self, chapter: Chapter) {
        let (page, numbers) = chapter.numbered(self.before + 1);
        self.styles = Rc::new(page.all_styles());
        self.numbers = numbers;
        self.words = chapter.count(self.unit);
        self.chapter = Some(chapter);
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
        let new = chapter.numbered(self.before + 1).0.text();
        let old = self.text();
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
        }
        self.next = None;
        self.show(chapter);
        self.move_to(cursor);
    }
    // The selected range of the chapter, or the caret twice.
    pub fn selected(&self) -> (Place, Place) {
        self.bare(self.range())
    }
    fn bare(&self, (from, to): (Place, Place)) -> (Place, Place) {
        (
            self.numbers.bare(from, false),
            self.numbers.bare(to, from != to),
        )
    }
    // The same on the page. For a word or line selected with the mouse, Iced only tells
    // the place of the click.
    fn range(&self) -> (Place, Place) {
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
        self.apply_transfer(action, None, false)
    }
    pub fn apply_transfer(
        &mut self,
        action: Action,
        transfer: Option<&Transfer>,
        notes_page: bool,
    ) -> bool {
        if !action.is_edit() {
            let moves = !matches!(action, Action::Scroll { .. });
            let click = matches!(
                action,
                Action::Click(_) | Action::Drag(_) | Action::SelectWord
            );
            let was = self.content.cursor().position;
            self.content.perform(action);
            if moves {
                self.next = None;
                self.steady((was.line, was.column), click);
            }
            return true;
        }
        self.unflagged.clear();
        if let (Some(chapter), Action::Edit(edit)) = (&self.chapter, &action) {
            let chapter = chapter.clone();
            let mut lost = Vec::new();
            if let Some(Transfer::Paste { passage, .. }) = transfer {
                let (a, b) = self.selected();
                if let Ok((next, at, shed)) = chapter.paste(a, b, passage, notes_page) {
                    if !shed.is_empty() && !self.sheds {
                        return false;
                    }
                    let before = self.snapshot();
                    self.unflagged = gone(&chapter, &next);
                    self.become_chapter(
                        next,
                        moved(
                            Cursor {
                                selection: None,
                                ..self.cursor()
                            },
                            |_| at,
                        ),
                    );
                    self.shed = shed;
                    self.remember(before);
                    return true;
                }
                if self.sheds
                    && let Some(source) = passage.paper()
                {
                    lost = source.notes_lost(&Chapter::parse("").expect("empty chapter"));
                }
            }
            let cut = matches!(transfer, Some(Transfer::Cut));
            let done = self.edit_chapter(chapter, edit, cut);
            if done {
                self.shed.extend(lost);
            }
            return done;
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
    fn edit_chapter(&mut self, mut chapter: Chapter, edit: &Edit, cut: bool) -> bool {
        let (mut from, mut to) = self.range();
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
        let (from, to) = self.bare((from, to));
        // A flag alone takes one of the spaces around it along.
        let alone = text.is_empty() && from.0 == to.0 && to.1 == from.1 + FLAG.len();
        let (from, to) = match alone.then(|| chapter.without_flag(from)).flatten() {
            Some(next) => {
                chapter = next;
                (from, from)
            }
            None => {
                let Ok(places) = chapter.replace(from, to, &text) else {
                    return false;
                };
                places
            }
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
        let old = self.chapter.as_ref();
        let shed = old.map_or(Vec::new(), |old| old.notes_lost(&chapter));
        if !shed.is_empty() && !self.sheds {
            return false;
        }
        let before = self.snapshot();
        if !cut && let Some(old) = &self.chapter {
            self.unflagged = gone(old, &chapter);
        }
        if cut && !shed.is_empty() {
            self.become_chapter(
                chapter,
                moved(
                    Cursor {
                        selection: None,
                        ..before.cursor
                    },
                    |_| from,
                ),
            );
            self.shed.clear();
            self.remember(before);
            return true;
        }
        self.shed = shed;
        if from != to {
            self.select(self.numbers.shown(from), self.numbers.shown(to));
        }
        self.content.perform(Action::Edit(if text.is_empty() {
            Edit::Backspace
        } else {
            Edit::Paste(text.into())
        }));
        self.show(chapter);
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
        self.show(chapter);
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
// The same caret and selection by other places.
fn moved(cursor: Cursor, to: impl Fn(Place) -> Place) -> Cursor {
    let place = |at: text_editor::Position| {
        let (line, column) = to((at.line, at.column));
        text_editor::Position { line, column }
    };
    Cursor {
        position: place(cursor.position),
        selection: cursor.selection.map(place),
    }
}
#[cfg(test)]
#[path = "editor_tests.rs"]
mod tests;
