// The one set of shelves that the Bookshelf shows, made from every library's
// shelves and NeoFlash's own note of them.
use crate::{library::BookId, neo};
use serde_json::Value;
use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
};

pub const PROGRESS: &str = "Works in Progress";
pub const DONE: &str = "Completed";
const FILE: &str = "shelves";

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Item {
    // A linked text file.
    File(BookId),
    // A book in a library, by its folder.
    Book(BookId, String),
    // A library that is not where it was.
    Gone(BookId),
}
#[derive(Debug)]
pub struct Combined {
    pub name: String,
    // NEO made one book of it.
    pub bound: bool,
    pub items: Vec<Item>,
}
// What NeoFlash keeps itself: no library has a place for it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kept {
    pub order: Vec<String>,
    // Shelves made here, shown also while they are empty.
    pub own: Vec<String>,
    // Where the linked text files that left Works in Progress are.
    pub files: Vec<(PathBuf, String)>,
}

pub fn combine(
    kept: &Kept,
    files: &[(BookId, PathBuf)],
    copies: &[(BookId, Option<neo::Overview>)],
) -> Vec<Combined> {
    let mut all = Vec::new();
    for name in [PROGRESS, DONE] {
        named(&mut all, name);
    }
    for name in &kept.own {
        named(&mut all, name);
    }
    for (id, path) in files {
        let placed = kept.files.iter().find(|(known, _)| known == path);
        let name = placed.map_or(PROGRESS, |(_, name)| name);
        let at = named(&mut all, name);
        all[at].items.push(Item::File(*id));
    }
    let mut met = HashSet::new();
    for (id, found) in copies {
        let Some(found) = found else {
            all[0].items.push(Item::Gone(*id));
            continue;
        };
        for shelf in &found.shelves {
            let at = if shelf.bound {
                all.push(Combined {
                    name: shelf.name.clone(),
                    bound: true,
                    items: Vec::new(),
                });
                all.len() - 1
            } else {
                named(&mut all, &shelf.name)
            };
            for book in &shelf.books {
                let item = Item::Book(*id, book.folder.clone());
                // A sync tool can leave a book on two shelves.
                if met.insert(item.clone()) {
                    all[at].items.push(item);
                }
            }
        }
    }
    let place = |name: &String| kept.order.iter().position(|known| known == name);
    all.sort_by_key(|shelf| place(&shelf.name).unwrap_or(usize::MAX));
    all
}
// The shelf of that name, made if there is none. A bound one is never shared.
fn named(all: &mut Vec<Combined>, name: &str) -> usize {
    let found = all.iter().position(|s| !s.bound && s.name == name);
    found.unwrap_or_else(|| {
        all.push(Combined {
            name: name.to_owned(),
            bound: false,
            items: Vec::new(),
        });
        all.len() - 1
    })
}

// A missing file is the same as an empty one. A damaged one is left alone.
pub fn load(dir: &Path) -> io::Result<Kept> {
    let data = match fs::read(dir.join(FILE)) {
        Ok(data) => data,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Kept::default()),
        Err(error) => return Err(error),
    };
    parse(&data).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "The list of shelves is damaged.",
        )
    })
}
fn parse(data: &[u8]) -> Option<Kept> {
    let data: Value = serde_json::from_slice(data).ok()?;
    let data = data.as_object()?;
    let names = |key: &str| -> Option<Vec<String>> {
        let Some(found) = data.get(key) else {
            return Some(Vec::new());
        };
        let all = found.as_array()?.iter();
        all.map(|name| name.as_str().map(str::to_owned)).collect()
    };
    let mut files = Vec::new();
    if let Some(found) = data.get("files") {
        for (path, name) in found.as_object()? {
            files.push((PathBuf::from(path), name.as_str()?.to_owned()));
        }
    }
    Some(Kept {
        order: names("order")?,
        own: names("own")?,
        files,
    })
}

#[cfg(test)]
#[path = "shelves_tests.rs"]
mod tests;
