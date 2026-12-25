// Where the writer was in each book, kept in NeoFlash's own folder.
use super::*;
use crate::{
    library::{escape, unescape},
    recovery::replace,
};
use iced::advanced::text::editor::{Cursor, Position};
use std::{fs, io::Write};
use unicode_segmentation::UnicodeSegmentation;

const FILE: &str = "places.nf";
const HEADER: &str = "NFP1";
const MOST: usize = 100;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Spot {
    Text {
        path: PathBuf,
        line: usize,
        column: usize,
    },
    Chapter {
        copy: PathBuf,
        folder: String,
        id: String,
        line: usize,
        column: usize,
    },
}
impl Spot {
    // One place for each text file and each book.
    fn same_book(&self, other: &Spot) -> bool {
        match (self, other) {
            (Spot::Text { path: a, .. }, Spot::Text { path: b, .. }) => a == b,
            (
                Spot::Chapter { copy, folder, .. },
                Spot::Chapter {
                    copy: c, folder: f, ..
                },
            ) => copy == c && folder == f,
            _ => false,
        }
    }
    fn encode(&self) -> String {
        let part = |text: &str| escape(Path::new(text));
        match self {
            Spot::Text { path, line, column } => format!("T\t{line}\t{column}\t{}", escape(path)),
            Spot::Chapter {
                copy,
                folder,
                id,
                line,
                column,
            } => format!(
                "C\t{line}\t{column}\t{}\t{}\t{}",
                escape(copy),
                part(folder),
                part(id)
            ),
        }
    }
    fn decode(line: &str) -> Option<Self> {
        let part = |text: &str| unescape(text)?.into_os_string().into_string().ok();
        let fields: Vec<&str> = line.split('\t').collect();
        let number = |i: usize| fields.get(i)?.parse().ok();
        let (line, column) = (number(1)?, number(2)?);
        match (fields[0], &fields[3..]) {
            ("T", [path]) => Some(Spot::Text {
                path: unescape(path)?,
                line,
                column,
            }),
            ("C", [copy, folder, id]) => Some(Spot::Chapter {
                copy: unescape(copy)?,
                folder: part(folder)?,
                id: part(id)?,
                line,
                column,
            }),
            _ => None,
        }
    }
}
// Newest first. A file that is damaged in any way is treated as empty.
pub fn read_places(dir: &Path) -> Vec<Spot> {
    let data = fs::read_to_string(dir.join(FILE)).unwrap_or_default();
    let mut lines = data.lines();
    if lines.next() != Some(HEADER) {
        return Vec::new();
    }
    let all: Option<Vec<_>> = lines.map(Spot::decode).collect();
    all.unwrap_or_default()
}
pub fn keep(dir: &Path, spot: Spot) -> io::Result<()> {
    let mut all = read_places(dir);
    all.retain(|known| !known.same_book(&spot));
    all.insert(0, spot);
    all.truncate(MOST);
    replace(&dir.join(FILE), |file| {
        writeln!(file, "{HEADER}")?;
        all.iter()
            .try_for_each(|spot| writeln!(file, "{}", spot.encode()))
    })
}
// The nearest place to a kept one that the text still has, between whole letters.
pub fn nearest(text: &str, line: usize, column: usize) -> (usize, usize) {
    let lines: Vec<&str> = text.split('\n').collect();
    let last = lines.len() - 1;
    if line > last {
        return (last, lines[last].len());
    }
    let words = lines[line];
    let column = if column >= words.len() {
        words.len()
    } else {
        let starts = words.grapheme_indices(true).map(|(at, _)| at);
        starts.take_while(|at| *at <= column).last().unwrap_or(0)
    };
    (line, column)
}

// Makes the page scroll to the caret again. The editor only scrolls when the
// caret changes, so it is moved away and straight back.
pub fn nudge(cursor: Cursor, mut move_to: impl FnMut(Cursor)) {
    let top = Position { line: 0, column: 0 };
    // The top is always on screen when the page is new.
    if cursor.position != top {
        move_to(Cursor {
            position: top,
            selection: None,
        });
        move_to(cursor);
    }
}

impl App {
    fn spot(&self) -> Option<Spot> {
        // In the chapter, so that a wider number does not move it.
        let at = self.editor.cursor().position;
        let (line, column) = (at.line, at.column);
        match &self.book {
            _ if self.lost.is_some() => None,
            Some(open) => Some(open.spot(line, column)),
            None => self
                .doc
                .path
                .clone()
                .map(|path| Spot::Text { path, line, column }),
        }
    }
    // Only the window that holds recovery writes places.
    pub fn remember(&mut self) {
        let (Some(dir), Some(_)) = (&self.settings_dir, &self.store) else {
            return;
        };
        let Some(spot) = self.spot() else {
            return;
        };
        // A place that cannot be kept is no reason to interrupt the writer.
        if self.kept.as_ref() != Some(&spot) && keep(dir, spot.clone()).is_ok() {
            self.kept = Some(spot);
        }
    }
    // Fonts are given while a page is drawn, and can push its lines down after
    // the editor has scrolled. A second frame is waited for to be sure of it.
    pub fn reveal_caret(&mut self) {
        self.reveal = self.reveal.saturating_sub(1);
        if self.reveal == 0 {
            let page = &mut self.pen().content;
            nudge(page.cursor(), |cursor| page.move_to(cursor));
        }
    }
    pub fn stored(&self, wanted: impl Fn(&Spot) -> bool) -> Option<Spot> {
        let dir = self.settings_dir.as_ref()?;
        read_places(dir).into_iter().find(|spot| wanted(spot))
    }
    pub fn move_caret(&mut self, line: usize, column: usize) {
        let text = self.editor.chapter().map(|chapter| chapter.text());
        let text = text.unwrap_or_else(|| self.editor.text());
        let (line, column) = nearest(&text, line, column);
        let mut cursor = self.editor.cursor();
        cursor.position = text_editor::Position { line, column };
        cursor.selection = None;
        self.editor.move_to(cursor);
    }
    // Opens the newest place whose book is still on the Bookshelf.
    pub fn return_to_last(&mut self) {
        let Some(dir) = &self.settings_dir else {
            return;
        };
        for spot in read_places(dir) {
            match spot {
                Spot::Text { path, .. } => {
                    let mut books = self.library.books();
                    let known = books.find(|(_, known)| *known == path).map(|(id, _)| id);
                    drop(books);
                    if let Some(id) = known {
                        return self.open_book(id);
                    }
                }
                Spot::Chapter { copy, folder, .. } => {
                    let mut copies = self.library.copies();
                    let known = copies.find(|(_, known)| *known == copy).map(|(id, _)| id);
                    drop(copies);
                    if let Some(id) = known {
                        return self.open_copied(id, &folder);
                    }
                }
            }
        }
    }
}
#[cfg(test)]
#[path = "session_tests.rs"]
mod tests;
