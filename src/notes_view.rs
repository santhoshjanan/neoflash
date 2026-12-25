// The pages of the notes: which there are, what is on each, and how they are listed.
use super::*;
use iced::widget::{column, scrollable, text::Wrapping};
use markup::Chapter;
use notes::Page;
use notes_page::{Act, Desk};
use progress::Unit;
use studio::{LIST, label_font};

const EMPTY: &str = "No notes yet";
const HERE: &str = "The chapter you\u{2019}re writing";
// For a page with a picture and no words.
const WORDLESS: &str = "…";
const ROW: f32 = 50.;
// So many files are read before the list is drawn again.
const FEW: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub page: Page,
    pub label: String,
    // Its first line, or that there is none.
    pub first: String,
    pub words: usize,
    // Whether its chapter is the one being written.
    pub here: bool,
}
// What the list shows of a page that has notes. The rest of it is not kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Peek {
    first: String,
    words: usize,
}
impl Peek {
    pub fn unread() -> Self {
        Self {
            first: notes_page::UNREAD.into(),
            words: 0,
        }
    }
    // None when there is nothing on the page. A picture is seen in what its file holds.
    pub fn of(editor: &Editor, file: &str) -> Option<Self> {
        let page = editor.chapter();
        let first = page.and_then(|page| page.said().lines().find_map(start));
        let more = file.contains("<img") || page.is_some_and(|page| !page.is_empty());
        let first = first.or_else(|| more.then(|| WORDLESS.into()));
        let words = editor.words;
        first.map(|first| Self { first, words })
    }
}
fn start(line: &str) -> Option<String> {
    let line = line.trim();
    (!line.is_empty()).then(|| line.chars().take(80).collect())
}
// None when the page has no notes. One that cannot be read may have some.
pub fn peek(book: &Path, page: &Page, unit: Unit) -> Option<Peek> {
    let Ok(file) = notes::read(book, page) else {
        return Some(Peek::unread());
    };
    if !notes::holds(&file) {
        return None;
    }
    let Some(chapter) = Chapter::of_notes(&file) else {
        return Some(Peek::unread());
    };
    Some(Peek {
        first: chapter
            .said()
            .lines()
            .find_map(start)
            .unwrap_or_else(|| WORDLESS.into()),
        words: chapter.count(unit),
    })
}

impl App {
    // The page that belongs to the chapter being written, if it has one.
    pub fn notes_here(&self) -> Page {
        let open = self.book.as_ref().filter(|_| self.front.is_none());
        let entry = open.and_then(|open| {
            let mut entries = open.book.entries.iter();
            entries.find(|entry| entry.id == open.current)
        });
        let Some((open, entry)) = open.zip(entry) else {
            return Page::Book;
        };
        let page = Page::Chapter(entry.id.clone());
        let own = self.chapter_notes && entry.story;
        if own || peek(&open.dir.join(&open.folder), &page, self.unit).is_some() {
            page
        } else {
            Page::Book
        }
    }
    // The Book first, and then the chapters in their order. Those without notes are only
    // there when every chapter has a page, or while they are open.
    pub fn notes_rows(&self) -> Vec<Row> {
        let Some((open, desk)) = self.book.as_ref().zip(self.notes.as_ref()) else {
            return Vec::new();
        };
        let row = |page: Page, label: String, here: bool| {
            let peek = desk.peek(&page);
            let (first, words) = peek.map_or((EMPTY.into(), 0), |p| (p.first, p.words));
            Row {
                page,
                label,
                first,
                words,
                here,
            }
        };
        let mut all = vec![row(Page::Book, "The Book".into(), false)];
        for entry in &open.book.entries {
            let page = Page::Chapter(entry.id.clone());
            let own = self.chapter_notes && entry.story;
            if own || desk.has(&page) {
                let here = entry.id == open.current && self.front.is_none();
                all.push(row(page, open.label(entry), here));
            }
        }
        all
    }
    // Where the page that is shown is in the list.
    pub fn notes_at(&self) -> usize {
        let page = self.notes.as_ref().map(Desk::page);
        let rows = self.notes_rows();
        let at = rows.iter().position(|row| Some(&row.page) == page);
        at.unwrap_or(0)
    }
    // Every page is to be read again for the list.
    pub fn look(&mut self) {
        let Some((open, desk)) = self.book.as_ref().zip(self.notes.as_mut()) else {
            return;
        };
        let entries = open.book.entries.iter();
        let mut all: Vec<_> = entries.map(|e| Page::Chapter(e.id.clone())).collect();
        all.push(Page::Book);
        all.reverse();
        (desk.waiting, desk.reading) = (all, Vec::new());
        desk.round = self.pages;
    }
    // Reads the next few in a thread, so that nobody waits for them.
    pub fn read_on(&mut self) -> Task<Msg> {
        let Some(desk) = &mut self.notes else {
            return Task::none();
        };
        if self.screen != Screen::Notes || desk.waiting.is_empty() || !desk.reading.is_empty() {
            return Task::none();
        }
        let left = desk.waiting.len().saturating_sub(FEW);
        desk.reading = desk.waiting.split_off(left);
        let (pages, round, unit) = (desk.reading.clone(), desk.round, self.unit);
        let book = desk.dir();
        let read = async move {
            let (send, recv) = iced::futures::channel::oneshot::channel();
            std::thread::spawn(move || {
                let found = pages.into_iter().map(|page| {
                    let peek = peek(&book, &page, unit);
                    (page, peek)
                });
                let _ = send.send(found.collect());
            });
            recv.await.unwrap_or_default()
        };
        Task::perform(read, move |found| Msg::Notes(Act::Found(round, found)))
    }
    // Rows may come or go above the one that has the keys, which keeps them.
    pub fn found(&mut self, round: usize, found: Vec<(Page, Option<Peek>)>) -> bool {
        let old = self.notes_rows();
        let Some(desk) = self.notes.as_mut().filter(|desk| desk.round == round) else {
            return false;
        };
        for (page, peek) in found {
            // What was written meanwhile is newer.
            if desk.reading.contains(&page) {
                desk.note(&page, peek);
            }
        }
        desk.reading.clear();
        let rows = self.notes_rows();
        self.focus = self.focus.map(|at| match old.get(at) {
            Some(had) => {
                let same = rows.iter().position(|row| row.page == had.page);
                same.unwrap_or_else(|| self.notes_at())
            }
            None => at - old.len() + rows.len(),
        });
        true
    }

    pub fn notes_list(&self) -> Element<'_, Msg> {
        let colours = self.paint();
        let shown = self.notes_at();
        let cut = |words: String, size: f32, colour: Color| {
            let font = label_font(&words);
            let words = text(words).font(font).size(size).color(colour);
            container(words.wrapping(Wrapping::None))
                .width(Fill)
                .clip(true)
        };
        let rows = self.notes_rows();
        let in_list = self.focus.is_some_and(|at| at < rows.len());
        let rows = rows.into_iter().enumerate().map(|(at, row)| {
            let keys = self.focus == Some(at);
            let ink = if at == shown {
                colours.accent
            } else {
                colours.ink
            };
            let mark = if row.here { "• " } else { "" };
            let words = goals::figure(row.words as u64);
            let words = (row.words > 0).then(|| text(words).size(13).color(colours.soft));
            let here = row.here.then(|| cut(HERE.into(), 13., colours.soft));
            let height = if row.here { ROW + 18. } else { ROW };
            let inside = column![
                row![cut(format!("{mark}{}", row.label), 15., ink), words].spacing(8),
                cut(row.first, 13., colours.soft),
                here
            ]
            .spacing(1);
            let msg = Msg::Notes(Act::Turn(row.page));
            let line = self.old_row(inside.into(), height, at == shown, keys, msg);
            // The row with the keys stays in view, or else the page that is shown.
            shelf::marked(line, if in_list { keys } else { at == shown })
        });
        // The name by which a list is scrolled to what is marked.
        let list = self.titled("Notes", "chapters", rows.collect());
        container(list)
            .width(LIST)
            .height(Fill)
            .style(move |_| container::background(colours.list))
            .into()
    }
    // What stands above the notes: whose they are, and what the Outline says about it.
    pub fn notes_heading(&self, page: &Page) -> Element<'_, Msg> {
        let colours = self.paint();
        let line = |words: String, colour: Color| {
            let font = label_font(&words);
            text(words).font(font).size(14).color(colour)
        };
        let open = self.book.as_ref();
        let entry = open.and_then(|open| match page {
            Page::Book => None,
            Page::Chapter(id) => {
                let entry = open.book.entries.iter().find(|entry| entry.id == *id);
                entry.map(|entry| (open.label(entry), open.book.summary(id).trim()))
            }
        });
        let Some((name, summary)) = entry else {
            return line("The Book".into(), colours.accent).into();
        };
        let up = button(text("‹ The Book").size(13).color(colours.soft))
            .padding(0)
            .style(button::text)
            .on_press(Msg::Notes(Act::Turn(Page::Book)));
        let summary = (!summary.is_empty()).then(|| {
            let words = line(summary.to_owned(), colours.soft).wrapping(Wrapping::WordOrGlyph);
            let words = container(scrollable(words.width(Fill))).max_height(66);
            row![text("Outline").size(14).color(colours.ink), words].spacing(10)
        });
        column![up, line(name, colours.accent), summary]
            .spacing(6)
            .into()
    }
}
#[cfg(test)]
#[path = "notes_view_tests.rs"]
mod tests;
