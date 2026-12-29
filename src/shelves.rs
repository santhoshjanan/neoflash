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
    // The covers chosen for linked text files, by their seed.
    pub covers: Vec<(PathBuf, String)>,
    // A rename that has not reached every library, which may be done again.
    pub renaming: Option<(String, String)>,
}

impl Kept {
    // Remembers the shelves in the order they are shown.
    pub fn ordered(&mut self, all: &[Combined]) {
        let mut order: Vec<String> = Vec::new();
        let shown = all.iter().map(|shelf| &shelf.name);
        // A library that is away may still have a shelf remembered here.
        for name in shown.chain(&self.order) {
            if !order.contains(name) {
                order.push(name.clone());
            }
        }
        self.order = order;
    }
    pub fn cover(&mut self, file: &Path, seed: &str) {
        self.covers.retain(|(known, _)| known != file);
        self.covers.push((file.to_owned(), seed.to_owned()));
    }
    // A file that was found again keeps its shelf and its picture.
    pub fn relink(&mut self, old: &Path, new: &Path) {
        let seed = self.covers.iter().find(|(known, _)| known == old);
        // Without a chosen one, the picture came from the path.
        let seed = seed.map_or_else(|| old.to_string_lossy().into_owned(), |(_, s)| s.clone());
        self.covers.retain(|(known, _)| known != old);
        self.cover(new, &seed);
        let shelf = self.files.iter().find(|(known, _)| known == old);
        let shelf = shelf.map(|(_, name)| name.clone());
        self.files.retain(|(known, _)| known != old && known != new);
        if let Some(name) = shelf {
            self.files.push((new.to_owned(), name));
        }
    }
    pub fn make(&mut self, all: &[Combined], name: &str) {
        self.ordered(all);
        self.order.retain(|known| known != name);
        self.order.push(name.to_owned());
        self.own.push(name.to_owned());
    }
    // Changes places with the shelf before or after. False at either end.
    pub fn shift(&mut self, all: &[Combined], name: &str, up: bool) -> bool {
        self.ordered(all);
        let shown = |known: &String| all.iter().any(|shelf| shelf.name == *known);
        let Some(at) = self.order.iter().position(|known| known == name) else {
            return false;
        };
        let mut others = (0..self.order.len()).filter(|&i| shown(&self.order[i]));
        let other = if up {
            others.rfind(|&i| i < at)
        } else {
            others.find(|&i| i > at)
        };
        other.map(|other| self.order.swap(at, other)).is_some()
    }
    // The shelf goes where the other is, and those between move up.
    pub fn take_place(&mut self, all: &[Combined], name: &str, at: &str) {
        self.ordered(all);
        let place = |name: &str| self.order.iter().position(|known| known == name);
        if let (Some(from), Some(to)) = (place(name), place(at)) {
            let moved = self.order.remove(from);
            self.order.insert(to, moved);
        }
    }
    pub fn rename(&mut self, from: &str, to: &str) {
        self.order.retain(|known| known != to);
        let names = self.order.iter_mut().chain(&mut self.own);
        for name in names.chain(self.files.iter_mut().map(|(_, name)| name)) {
            if name == from {
                *name = to.to_owned();
            }
        }
        self.renaming = None;
    }
    // Its text files go back to Works in Progress.
    pub fn forget(&mut self, name: &str) {
        self.order.retain(|known| known != name);
        self.own.retain(|known| known != name);
        self.files.retain(|(_, known)| known != name);
    }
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
// A bound shelf is one book in NEO, and is never changed here.
fn is_shelf(shelf: &Value, name: &str) -> bool {
    shelf["binding"]["bound"] != true && neo::shelf_name(shelf) == name
}
pub fn rename_in(library: &mut Value, from: &str, to: &str) -> bool {
    let all = library.get_mut("shelves").and_then(Value::as_array_mut);
    let mut changed = false;
    for shelf in all.into_iter().flatten() {
        if is_shelf(shelf, from) {
            shelf["name"] = to.into();
            changed = true;
        }
    }
    changed
}
// The books go to the Works in Progress of the same pen name.
pub fn delete_in(library: &mut Value, name: &str) -> bool {
    let first = first_author(library);
    let Some(all) = library.get_mut("shelves").and_then(Value::as_array_mut) else {
        return false;
    };
    if name == PROGRESS || !all.iter().any(|shelf| is_shelf(shelf, name)) {
        return false;
    }
    let (gone, kept): (Vec<_>, Vec<_>) = std::mem::take(all)
        .into_iter()
        .partition(|shelf| is_shelf(shelf, name));
    *all = kept;
    for shelf in gone {
        let books = shelf["bookIds"].as_array().into_iter().flatten();
        for folder in books.filter_map(Value::as_str) {
            let of = author(&shelf, &first);
            let named = shelf["authorId"].clone();
            let at = shelf_for(all, PROGRESS, of, named, &first);
            let listed = all[at]["bookIds"].as_array();
            if !listed.is_some_and(|books| books.iter().any(|id| id == folder)) {
                put_on(&mut all[at], folder);
            }
        }
    }
    true
}
// The name as it will be kept, or why it cannot be.
pub fn check_name(all: &[Combined], name: &str) -> Result<String, &'static str> {
    let name = name.trim();
    if name.is_empty() {
        Err("A shelf needs a name")
    } else if all.iter().any(|shelf| shelf.name == name) {
        Err("There is already a shelf with that name")
    } else {
        Ok(name.to_owned())
    }
}
// The unbound shelf of that name and pen name, made if there is none.
fn shelf_for(all: &mut Vec<Value>, name: &str, of: &str, named: Value, first: &str) -> usize {
    let found = all
        .iter()
        .position(|shelf| is_shelf(shelf, name) && author(shelf, first) == of);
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
    let covers: serde_json::Map<String, Value> = kept
        .covers
        .iter()
        .map(|(path, seed)| (path.to_string_lossy().into_owned(), seed.as_str().into()))
        .collect();
    let mut data =
        json!({ "order": kept.order, "own": kept.own, "files": files, "covers": covers });
    if let Some((from, to)) = &kept.renaming {
        data["renaming"] = json!([from, to]);
    }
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
    let mut covers = Vec::new();
    if let Some(found) = data.get("covers") {
        for (path, seed) in found.as_object()? {
            covers.push((PathBuf::from(path), seed.as_str()?.to_owned()));
        }
    }
    let renaming = match names("renaming")?.as_slice() {
        [] => None,
        [from, to] => Some((from.clone(), to.clone())),
        _ => return None,
    };
    Some(Kept {
        renaming,
        order: names("order")?,
        own: names("own")?,
        files,
        covers,
    })
}

#[cfg(test)]
#[path = "shelves_tests.rs"]
mod tests;
