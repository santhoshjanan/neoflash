// The notes beside a story: one page for the book, and one for each chapter. They are
// NEO's own files. The rules are NEO's, reference/neo at d01b351, main.js (MIT, Hugh Howey).
use crate::{
    chapters::{self, Watch},
    import, neo,
};
use std::{fs, io, path::Path};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Page {
    #[cfg_attr(not(test), expect(dead_code, reason = "the page comes with Task 57"))]
    Book,
    // By the chapter's ID.
    Chapter(String),
}
#[cfg_attr(not(test), expect(dead_code, reason = "the page comes with Task 57"))]
#[derive(Debug, PartialEq, Eq)]
pub enum Kept {
    Done,
    // The file that now holds what another program wrote.
    Beside(String),
}
impl Page {
    pub fn file(&self) -> String {
        match self {
            Self::Book => "notes.html".into(),
            Self::Chapter(id) => format!("notes-{id}.html"),
        }
    }
}
// None when there is no such file. One that is there and cannot be read is an error.
fn bytes(book: &Path, name: &str) -> io::Result<Option<Vec<u8>>> {
    let file = book.join(name);
    match import::is_here(&file).and_then(|()| fs::read(&file)) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            // iCloud leaves a stand-in where a file was.
            if book.join(format!(".{name}.icloud")).exists() {
                return Err(io::Error::other("This page is not on this computer yet."));
            }
            // Without the book's folder nothing is known about the page.
            fs::metadata(book).map(|_| None)
        }
        data => data.map(Some),
    }
}
fn now(book: &Path, page: &Page) -> io::Result<Option<String>> {
    if let Page::Chapter(id) = page
        && !neo::inside(id)
    {
        return Err(io::Error::other("This page is not in the book."));
    }
    let data = bytes(book, &page.file())?;
    let text = data.map(|data| String::from_utf8(data).map_err(io::Error::other));
    text.transpose()
}
// A page without a file is empty.
pub fn read(book: &Path, page: &Page) -> io::Result<String> {
    now(book, page).map(Option::unwrap_or_default)
}
// Whether losing this would lose something, as NEO sees it. A picture counts too.
fn holds(html: &str) -> bool {
    let words = html
        .split('<')
        .enumerate()
        .map(|(i, part)| match part.split_once('>') {
            Some((_, words)) if i > 0 => words,
            _ => part,
        });
    let words: String = words.collect();
    html.contains("<img") || !words.replace("&nbsp;", " ").trim().is_empty()
}
// Another program's words go into a file of their own, which is never written over.
fn keep_beside(book: &Path, page: &Page, html: &str, at: Watch<'_>) -> io::Result<String> {
    for n in 1..1000 {
        let number = if n == 1 { String::new() } else { n.to_string() };
        let name = format!("{}.bak{number}", page.file());
        match bytes(book, &name) {
            Ok(Some(known)) if known == html.as_bytes() => return Ok(name),
            Ok(None) => {
                chapters::write(&book.join(&name), html.as_bytes(), at)?;
                return Ok(name);
            }
            _ => {}
        }
    }
    let why = format!("There are too many kept copies of {}.", page.file());
    Err(io::Error::other(why))
}
// `expected` is what the page held when it was last read or written here. If another
// program wrote it since, its version is safe beside the page before the page changes.
#[cfg_attr(not(test), expect(dead_code, reason = "the page comes with Task 57"))]
pub fn write(
    book: &Path,
    page: &Page,
    html: &str,
    expected: &str,
    at: Watch<'_>,
) -> io::Result<Kept> {
    let mut kept = Kept::Done;
    match now(book, page)? {
        None if !holds(html) => return Ok(kept),
        Some(now) if now == html => return Ok(kept),
        Some(now) if now != expected && holds(&now) => {
            kept = Kept::Beside(keep_beside(book, page, &now, at)?);
        }
        _ => {}
    }
    chapters::write(&book.join(page.file()), html.as_bytes(), at)?;
    Ok(kept)
}
#[cfg(test)]
#[path = "notes_tests.rs"]
mod tests;
