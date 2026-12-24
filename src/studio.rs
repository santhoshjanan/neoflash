// Writing in an imported book: one chapter on the page, and the list beside it.
use super::*;
use chapters::{Book, Entry, Reason, Saved};
use iced::widget::{column, scrollable, text::Wrapping};
use markup::Chapter;
use std::collections::BTreeMap;

const LIST: Color = color!(0xf5f2e9);
const NOW: Color = color!(0xe6e0d1);

pub struct OpenBook {
    pub owner: BookId,
    dir: PathBuf,
    pub folder: String,
    pub book: Book,
    // The chapter on the page. Empty in a book without chapters.
    pub current: String,
    // What the chapter's file holds, as far as this window knows.
    saved: String,
    // Why the page cannot be written, as the status shows it.
    pub why: Option<String>,
    // Other chapters opened since the book was, with their undo history.
    pub visited: BTreeMap<String, Editor>,
}
impl OpenBook {
    // A chapter whose last change is not in its file yet.
    pub fn show_unsaved(&mut self, id: &str, saved: String) {
        self.current = id.into();
        self.saved = saved;
        self.why = None;
    }
    pub fn why(&self) -> Option<&str> {
        self.why.as_deref()
    }
}
// Where a recovered chapter belongs while its book cannot be found.
pub struct Lost {
    dir: PathBuf,
    folder: String,
    id: String,
    before: String,
}
impl Lost {
    pub fn id(&self) -> &str {
        &self.id
    }
}

impl App {
    pub fn writing(&self) -> bool {
        self.book.as_ref().is_none_or(|open| open.why.is_none())
    }
    // The story's words, counted live for the chapter on the page.
    pub fn words(&self) -> usize {
        let Some(open) = &self.book else {
            return self.editor.words;
        };
        let current = open.book.entries.iter().find(|e| e.id == open.current);
        match current.filter(|e| e.story) {
            Some(entry) => open.book.words() - entry.words + self.editor.words,
            None => open.book.words(),
        }
    }
    pub fn modified(&self) -> bool {
        let html = self.editor.chapter().map(Chapter::html);
        match (&self.book, html) {
            _ if self.lost.is_some() => true,
            (Some(open), Some(html)) => html != open.saved,
            (Some(_), None) => false,
            (None, _) => self.editor.text() != self.doc.text,
        }
    }
    // Everything needed to bring back what is on the page.
    pub fn draft(&self) -> Draft {
        let place = self.editor.content.cursor().position;
        let (line, column) = (place.line, place.column);
        let chapter = self.editor.chapter().map(Chapter::html);
        let origin = match (&self.book, &self.lost) {
            (Some(open), _) => Some((&open.dir, &open.folder, &open.current, &open.saved)),
            (None, Some(lost)) => Some((&lost.dir, &lost.folder, &lost.id, &lost.before)),
            _ => None,
        };
        let (Some((copy, folder, id, before)), Some(html)) = (origin, chapter) else {
            return Draft::Text {
                text: self.editor.text(),
                line,
                column,
            };
        };
        Draft::Chapter {
            copy: copy.clone(),
            folder: folder.clone(),
            id: id.clone(),
            before: before.clone(),
            html,
            line,
            column,
        }
    }
    // Puts other text on the page, drawn from its first line.
    pub fn turn(&mut self, editor: Editor) -> Editor {
        self.pages += 1;
        self.refused = None;
        self.run = 0;
        self.failed = None;
        std::mem::replace(&mut self.editor, editor)
    }
    // Recovery first, then the chapter itself.
    pub fn save_book(&mut self) -> bool {
        if let Some(store) = &self.store {
            // A failed recovery copy must not stop the chapter from being saved.
            let _ = store.write(&self.draft());
        }
        self.save_chapter()
    }
    pub fn save_chapter(&mut self) -> bool {
        let html = self.editor.chapter().map(Chapter::html);
        let (Some(open), Some(html)) = (&mut self.book, html) else {
            return false;
        };
        match open.book.save(&open.current, &html) {
            Ok(saved) => {
                open.saved = html;
                self.dirty = false;
                self.failed = None;
                self.clear_checkpoint();
                if matches!(saved, Saved::KeptBoth { .. }) {
                    self.notice = Some("Saved · Both versions kept");
                }
                true
            }
            Err(error) => {
                self.failed = Some(error.to_string());
                false
            }
        }
    }
    pub fn read_copied(&mut self, owner: BookId, dir: &Path, folder: &str) -> io::Result<()> {
        let book = Book::open(dir, folder)?;
        // Coming back to the same book keeps its place and its undo history.
        let same = |open: &OpenBook| open.owner == owner && open.folder == folder;
        let before = self.book.take().filter(same);
        let history = std::mem::take(&mut self.history);
        let fits = |o: &OpenBook| book.is_still(&o.book, history.chapters());
        let history = before.as_ref().is_some_and(fits).then_some(history);
        let (mut visited, mut place) = (BTreeMap::new(), None);
        if let Some(mut open) = before {
            visited = std::mem::take(&mut open.visited);
            if open.why.is_none() {
                visited.insert(open.current.clone(), std::mem::take(&mut self.editor));
            }
            let known = book.entries.iter().any(|e| e.id == open.current);
            place = known.then_some((open.current, 0, 0));
        }
        let place = place.or_else(|| book.start());
        self.show(Document::default());
        self.history = history.unwrap_or_default();
        self.book = Some(OpenBook {
            owner,
            dir: dir.to_owned(),
            folder: folder.to_owned(),
            book,
            current: String::new(),
            saved: String::new(),
            why: Some("Reading only · This book has no chapters yet.".into()),
            visited,
        });
        if let Some((id, paragraph, offset)) = place {
            self.load(&id, (paragraph, offset));
        }
        Ok(())
    }
    // The chapter on the page is saved before another one takes its place.
    pub fn open_chapter(&mut self, id: &str) {
        if self.dirty && !self.save_book() {
            return;
        }
        if let Some(open) = &mut self.book
            && open.current != id
        {
            if open.why.is_none() {
                let editor = std::mem::take(&mut self.editor);
                open.visited.insert(open.current.clone(), editor);
            }
            self.load(id, (0, 0));
        }
    }
    // Reads a chapter. Undo ends when another program changed it.
    pub fn fetch(&mut self, id: &str) -> Result<Chapter, (Reason, String)> {
        let Some(open) = &mut self.book else {
            return Err((Reason::Unreadable, String::new()));
        };
        let known = open.book.file_of(id).map(str::to_owned);
        let chapter = open.book.chapter(id);
        if known.is_some_and(|known| !open.book.holds(id, &known)) {
            self.history.clear();
        }
        chapter
    }
    pub fn load(&mut self, id: &str, place: (usize, usize)) {
        let chapter = self.fetch(id);
        let Some(open) = &mut self.book else {
            return;
        };
        open.current = id.into();
        let known = open.visited.remove(id);
        let editor = match chapter {
            Ok(chapter) => {
                open.why = None;
                open.saved = chapter.html();
                let html = |e: &Editor| e.chapter().map(Chapter::html);
                let same = known.filter(|e| html(e).as_ref() == Some(&open.saved));
                same.unwrap_or_else(|| {
                    let (line, column) = chapter.place(place.0, place.1);
                    at(Editor::styled(chapter), line, column)
                })
            }
            Err((reason, text)) => {
                open.saved.clear();
                open.why = Some(match reason {
                    Reason::Contents => "Built from your chapters".into(),
                    _ => format!("Reading only · {reason}"),
                });
                Editor::new(&text)
            }
        };
        self.turn(editor);
        self.dirty = false;
    }
    // Puts an unsaved chapter back on the page. False when its book already has it.
    pub fn recover(&mut self, draft: Draft) -> bool {
        let Draft::Chapter {
            copy: dir,
            folder,
            id,
            before,
            html,
            line,
            column,
        } = draft
        else {
            if let Draft::Text { text, line, column } = draft {
                self.turn(at(Editor::new(&text), line, column));
            }
            return true;
        };
        let owner = self.library.copies().find(|(_, known)| *known == dir);
        let owner = owner.map(|(owner, _)| owner);
        let book = Book::open(&dir, &folder).ok();
        let found = owner
            .zip(book)
            .filter(|(_, book)| book.entries.iter().any(|e| e.id == id))
            .map(|(owner, mut book)| (owner, book.chapter(&id), book));
        let mut unsaved = true;
        match found {
            // A file that cannot be read now may come back, and saving says why it did not.
            Some((owner, Ok(_) | Err((Reason::Unreadable, _)), mut book)) => {
                unsaved = !book.holds(&id, &html);
                let saved = if unsaved { before } else { html.clone() };
                book.expect(&id, &saved);
                self.lost = None;
                self.book = Some(OpenBook {
                    owner,
                    dir,
                    folder,
                    book,
                    current: id,
                    saved,
                    why: None,
                    visited: BTreeMap::new(),
                });
            }
            _ => {
                self.lost = Some(Lost {
                    dir,
                    folder,
                    id,
                    before,
                });
            }
        }
        let shown = self.editor.chapter().map(Chapter::html);
        if shown.as_ref() != Some(&html)
            && let Some(chapter) = Chapter::parse(&html)
        {
            self.turn(at(Editor::styled(chapter), line, column));
        }
        unsaved
    }
    // Looks again for the book of a recovered chapter.
    pub fn find_lost(&mut self) {
        let draft = self.draft();
        self.dirty = self.recover(draft);
        if !self.dirty {
            self.clear_checkpoint();
        }
    }

    // The heading of the chapter on the page: its name, then its title.
    pub fn heading(&self) -> Option<Element<'_, Msg>> {
        let open = self.book.as_ref()?;
        let entry = open.book.entries.iter().find(|e| e.id == open.current)?;
        let title = (!entry.title.is_empty()).then(|| {
            let font = if is_indic(&entry.title) {
                self.indic
            } else {
                self.font
            };
            text(&entry.title)
                .font(Font::with_name(font))
                .size(27)
                .color(INK)
        });
        let name = text(&entry.name).font(label_font(&entry.name)).size(14);
        let heading = column![name.color(WINE), title].spacing(6);
        Some(container(heading).padding(iced::padding::bottom(22)).into())
    }
    pub fn chapter_list(&self) -> Option<Element<'_, Msg>> {
        let open = self.book.as_ref()?;
        let first = self.controls().len() - open.book.entries.len();
        let focus = self.focus.filter(|_| self.ask.is_none());
        let in_list = focus.is_some_and(|i| i >= first);
        let mut in_part = false;
        let rows = open.book.entries.iter().enumerate().map(|(i, entry)| {
            let now = entry.id == open.current;
            let focused = focus == Some(first + i);
            let part = !entry.story && entry.name.starts_with("Part ");
            let back = ["Epilogue", "Acknowledgments", "About the Author"];
            in_part = part || in_part && !back.contains(&&entry.name[..]);
            let line = |words: String, size: f32, color| {
                let font = label_font(&words);
                let words = text(words).font(font).size(size).color(color);
                container(words.wrapping(Wrapping::None))
                    .width(Fill)
                    .clip(true)
            };
            let label = column![
                line(entry.label(), 15., if now { WINE } else { INK }),
                line(entry.preview().into(), 13., MUTED)
            ]
            .spacing(2);
            let row = button(label)
                .width(Fill)
                .padding([7, 10])
                .on_press(Msg::OpenChapter(entry.id.clone()))
                .style(move |_, status| button::Style {
                    background: (now || status == button::Status::Hovered).then(|| NOW.into()),
                    border: iced::border::color(if focused { INK } else { Color::TRANSPARENT })
                        .width(2)
                        .rounded(4),
                    ..Default::default()
                });
            let indent = if in_part && !part { 14. } else { 0. };
            let row = container(row).padding(iced::padding::left(indent));
            // Keeps the focused entry in view, or else the chapter on the page.
            if focused || now && !in_list {
                row.id("focus")
            } else {
                row
            }
            .into()
        });
        let rows = column(rows).spacing(2).padding([10, 12]);
        let list = column![
            container(text("Chapters").size(13).color(MUTED)).padding([12, 22]),
            scrollable(rows).id("chapters").height(Fill)
        ];
        Some(
            container(list)
                .width(236)
                .height(Fill)
                .style(|_| container::background(LIST))
                .into(),
        )
    }
}
fn at(mut editor: Editor, line: usize, column: usize) -> Editor {
    let mut cursor = editor.content.cursor();
    cursor.position = text_editor::Position { line, column };
    editor.content.move_to(cursor);
    editor
}
fn is_indic(words: &str) -> bool {
    words.chars().any(typography::is_indic)
}
fn label_font(words: &str) -> Font {
    if is_indic(words) {
        Font::with_name("Nirmala UI")
    } else {
        Font::DEFAULT
    }
}
impl Entry {
    pub fn label(&self) -> String {
        match (self.name.strip_prefix("Chapter "), &self.title[..]) {
            (_, "") => self.name.clone(),
            (Some(number), title) => format!("{number} · {title}"),
            (None, title) => format!("{}: {title}", self.name),
        }
    }
    pub fn preview(&self) -> &str {
        match &self.opening[..] {
            _ if self.name == "Contents" && !self.story => "Built from your chapters",
            "" => "Empty",
            opening => opening,
        }
    }
}

#[cfg(test)]
#[path = "studio_tests.rs"]
mod tests;
