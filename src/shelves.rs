// The one set of shelves that the Bookshelf shows, made from every library's
// shelves and NeoFlash's own note of them.
use crate::{chapters, library::BookId, neo, recovery};
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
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

impl Kept {
    // Works in Progress is where a text file is without an entry.
    pub fn place(&mut self, file: &Path, shelf: &str) {
        self.files.retain(|(known, _)| known != file);
        if shelf != PROGRESS {
            self.files.push((file.to_owned(), shelf.to_owned()));
        }
    }
}

// The first pen name's shelves need not name it.
fn first_author(library: &Value) -> String {
    let first = library["authors"][0]["id"].as_str();
    first.unwrap_or("a1").to_owned()
}
fn author<'a>(shelf: &'a Value, first: &'a str) -> &'a str {
    shelf["authorId"].as_str().unwrap_or(first)
}
// The unbound shelf of that name and pen name, made if there is none.
fn shelf_for(all: &mut Vec<Value>, name: &str, of: &str, named: Value, first: &str) -> usize {
    let found = all.iter().position(|shelf| {
        neo::trimmed(&shelf["name"]).as_deref() == Some(name)
            && shelf["binding"]["bound"] != true
            && author(shelf, first) == of
    });
    found.unwrap_or_else(|| {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let id = if all.is_empty() {
            "shelf-1".into()
        } else {
            chapters::id("shelf", now.as_millis(), 4)
        };
        let mut shelf = json!({ "id": id, "name": name, "bookIds": [] });
        if !named.is_null() {
            shelf["authorId"] = named;
        }
        all.push(shelf);
        all.len() - 1
    })
}
fn put_on(shelf: &mut Value, folder: &str) {
    let books = &mut shelf["bookIds"];
    if !books.is_array() {
        *books = json!([]);
    }
    if let Some(books) = books.as_array_mut() {
        books.push(folder.into());
    }
}
// On Works in Progress, wherever it stands. NEO gives a new book to the first shelf.
pub fn shelve(library: &mut Value, folder: &str) {
    let first = first_author(library);
    if !library["shelves"].is_array() {
        library["shelves"] = json!([]);
    }
    if let Some(all) = library["shelves"].as_array_mut() {
        let at = shelf_for(all, PROGRESS, &first, Value::Null, &first);
        put_on(&mut all[at], folder);
    }
}
// False, with nothing changed, when the book is not there to be moved: another
// program took it off its shelf, or it is part of a bound one.
pub fn move_in(library: &mut Value, folder: &str, to: &str) -> bool {
    if !library.is_object() {
        return false;
    }
    let first = first_author(library);
    let listed = library["shelves"].is_array();
    if !listed {
        library["shelves"] = json!([]);
    }
    let Some(all) = library["shelves"].as_array_mut() else {
        return false;
    };
    let has = |shelf: &Value| {
        let books = shelf["bookIds"].as_array();
        books.is_some_and(|books| books.iter().any(|id| id == folder))
    };
    let from: Vec<_> = all.iter().filter(|shelf| has(shelf)).collect();
    if listed && from.is_empty() || from.iter().any(|s| s["binding"]["bound"] == true) {
        return false;
    }
    let of = from
        .first()
        .map_or(&first[..], |shelf| author(shelf, &first));
    let of = of.to_owned();
    let named = from.first().map_or(Value::Null, |s| s["authorId"].clone());
    for shelf in all.iter_mut() {
        if let Some(books) = shelf.get_mut("bookIds").and_then(Value::as_array_mut) {
            books.retain(|id| id != folder);
        }
    }
    let at = shelf_for(all, to, &of, named, &first);
    put_on(&mut all[at], folder);
    true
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

pub fn save(dir: &Path, kept: &Kept) -> io::Result<()> {
    let files: serde_json::Map<String, Value> = kept
        .files
        .iter()
        .map(|(path, name)| (path.to_string_lossy().into_owned(), name.as_str().into()))
        .collect();
    let data = json!({ "order": kept.order, "own": kept.own, "files": files });
    let data = serde_json::to_vec_pretty(&data)?;
    recovery::replace(&dir.join(FILE), |file| file.write_all(&data))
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
