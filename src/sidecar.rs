// The list files that NEO keeps beside a book, such as Darlings and sticky notes. They are
// read again before every change, and what NeoFlash does not know in them stays.
use crate::{
    chapters::{self, Watch},
    import,
};
use serde_json::Value;
use std::{fs, io, path::Path};

// NEO cuts its 60 units of text without looking, and can leave half an emoji at the edge.
// JSON readers refuse such a half, so it is left out.
fn mended(text: &str) -> String {
    let unit = |text: &str| {
        let digits = text.strip_prefix("\\u")?.get(..4)?;
        u16::from_str_radix(digits, 16).ok()
    };
    let (mut out, mut rest) = (String::new(), text);
    while let Some(at) = rest.find('\\') {
        out += &rest[..at];
        rest = &rest[at..];
        let next = rest.get(6..).and_then(unit);
        let pair = matches!(next, Some(0xdc00..=0xdfff));
        let (kept, size) = match unit(rest) {
            Some(0xd800..=0xdbff) if pair => (true, 12),
            Some(0xd800..=0xdfff) => (false, 6),
            // The mark and the character it is for.
            _ => (true, rest.chars().take(2).map(char::len_utf8).sum()),
        };
        if kept {
            out += &rest[..size];
        }
        rest = &rest[size..];
    }
    out + rest
}
pub fn parse(data: &[u8]) -> Option<Value> {
    let read = serde_json::from_slice(data).ok();
    read.or_else(|| serde_json::from_str(&mended(std::str::from_utf8(data).ok()?)).ok())
}
// Everything in the file. No file is an empty list.
pub fn read(book: &Path, name: &str, unread: &str) -> io::Result<Vec<Value>> {
    // Like NEO, what an interrupted write left is read when the file itself is gone.
    for spare in ["", ".tmp", ".bak"] {
        let file = book.join(format!("{name}{spare}"));
        match import::is_here(&file).and_then(|()| fs::read(&file)) {
            Ok(data) => {
                let Some(Value::Array(all)) = parse(&data) else {
                    return Err(io::Error::other(unread.to_owned()));
                };
                return Ok(all);
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(Vec::new())
}
pub fn write(book: &Path, name: &str, all: &[Value], at: Watch<'_>) -> io::Result<()> {
    let data = serde_json::to_vec_pretty(all)?;
    chapters::write(&book.join(name), &data, at)
}
#[cfg(test)]
#[path = "sidecar_tests.rs"]
mod tests;
