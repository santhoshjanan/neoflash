use crate::{
    library::{escape, unescape},
    markup::Chapter,
};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

pub fn directory() -> io::Result<PathBuf> {
    location(
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from),
        std::env::var_os("HOME").map(PathBuf::from),
    )
}
fn location(local: Option<PathBuf>, home: Option<PathBuf>) -> io::Result<PathBuf> {
    let home = local
        .or_else(|| home.map(|p| p.join(".local/state")))
        .ok_or_else(|| io::Error::other("No local data directory"))?;
    Ok(home.join("NeoFlash"))
}

pub fn replace(path: &Path, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    let mut temp = NamedTempFile::new_in(path.parent().unwrap())?;
    write(temp.as_file_mut())?;
    temp.as_file().sync_all()?;
    temp.persist(path)?;
    Ok(())
}

// Unsaved work, with everything needed to put it back in its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Draft {
    Text {
        text: String,
        line: usize,
        column: usize,
    },
    Chapter {
        copy: PathBuf,
        folder: String,
        id: String,
        // What the chapter's file held when it was last read.
        before: String,
        html: String,
        line: usize,
        column: usize,
    },
}
fn numbers(text: &str) -> Option<Vec<usize>> {
    text.split(' ').map(|n| n.parse().ok()).collect()
}
fn has_place(text: &str, line: usize, column: usize) -> bool {
    let line = text.split('\n').nth(line);
    line.is_some_and(|line| line.is_char_boundary(column))
}
fn words(header: &str, text: &str) -> Option<Draft> {
    let [line, column, length] = numbers(header)?[..] else {
        return None;
    };
    (length == text.len() && has_place(text, line, column)).then(|| Draft::Text {
        text: text.into(),
        line,
        column,
    })
}
// A place in the chapter, the length of each part, then the parts.
fn chapter(header: &str, mut rest: &str) -> Option<Draft> {
    let [line, column, ref lengths @ ..] = numbers(header)?[..] else {
        return None;
    };
    let mut parts = Vec::new();
    for length in lengths {
        let (part, after) = rest.split_at_checked(*length)?;
        parts.push(part);
        rest = after;
    }
    let [copy, folder, id, before, html] = parts[..] else {
        return None;
    };
    let shown = Chapter::parse(html)?.text();
    (rest.is_empty() && has_place(&shown, line, column)).then_some(Draft::Chapter {
        copy: unescape(copy)?,
        folder: folder.into(),
        id: id.into(),
        before: before.into(),
        html: html.into(),
        line,
        column,
    })
}
pub struct Recovery {
    path: PathBuf,
    // The OS releases the lock even if the process is killed.
    _lock: File,
}

impl Recovery {
    pub fn acquire(dir: &Path) -> io::Result<Self> {
        fs::create_dir_all(dir)?;
        let lock = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(dir.join("session.lock"))?;
        lock.try_lock().map_err(|_| {
            io::Error::other("Recovery is busy. Check for another NeoFlash window.")
        })?;
        Ok(Self {
            path: dir.join("draft.nf"),
            _lock: lock,
        })
    }
    pub fn read(&self) -> io::Result<Option<Draft>> {
        let data = match fs::read_to_string(&self.path) {
            Ok(data) => data,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        let bad = || {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "Incomplete recovery file. Keep draft.nf for manual recovery.",
            )
        };
        let (header, text) = data.split_once('\n').ok_or_else(bad)?;
        let draft = if let Some(numbers) = header.strip_prefix("NF2 ") {
            chapter(numbers, text)
        } else {
            header.strip_prefix("NF1 ").and_then(|n| words(n, text))
        };
        draft.map(Some).ok_or_else(bad)
    }
    pub fn write(&self, draft: &Draft) -> io::Result<()> {
        self.replace(|file| match draft {
            Draft::Text { text, line, column } => {
                writeln!(file, "NF1 {line} {column} {}", text.len())?;
                file.write_all(text.as_bytes())
            }
            Draft::Chapter {
                copy,
                folder,
                id,
                before,
                html,
                line,
                column,
            } => {
                let copy = escape(copy);
                let parts = [&copy, folder, id, before, html];
                write!(file, "NF2 {line} {column}")?;
                for part in parts {
                    write!(file, " {}", part.len())?;
                }
                writeln!(file)?;
                parts.iter().try_for_each(|p| file.write_all(p.as_bytes()))
            }
        })
    }
    fn replace(&self, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
        replace(&self.path, write)
    }
    pub fn clear(&self) -> io::Result<()> {
        match fs::remove_file(&self.path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        }
    }
}
#[cfg(test)]
#[path = "recovery_tests.rs"]
mod tests;
