// NeoFlash's own library, in NEO's format, where new books go.
use crate::{chapters, clock, import, neo, recovery, shelves};
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub const FOLDER: &str = "My Library";

// The library in NeoFlash's folder, made if it is not there. What is there
// already is never changed.
pub fn ensure(home: &Path) -> Result<PathBuf, String> {
    let dir = home.join(FOLDER);
    if fs::symlink_metadata(&dir).is_ok() {
        return if import::is_marked(&dir) && neo::json(&dir, "library.json").is_some() {
            Ok(dir)
        } else {
            Err(format!(
                "{} is not a NeoFlash library. Nothing was changed.",
                dir.display()
            ))
        };
    }
    make(home, |_| Ok(()))
        .map(|()| dir)
        .map_err(|error| format!("NeoFlash could not make its library · {error}"))
}
// Built beside its place and renamed into it, so it is there whole or not at all.
fn make(home: &Path, last: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<()> {
    fs::create_dir_all(home)?;
    let staging = tempfile::Builder::new()
        .prefix(".neoflash-library-")
        .tempdir_in(home)?;
    // What NEO writes for a new library.
    let seed = serde_json::json!({
        "authorName": "",
        "penNames": [],
        "firstRunDone": false,
        "pageTheme": "night",
        "shelves": [{ "id": "shelf-1", "name": "Works in Progress", "bookIds": [] }]
    });
    let seed = serde_json::to_vec_pretty(&seed)?;
    recovery::replace(&staging.path().join("library.json"), |file| {
        file.write_all(&seed)
    })?;
    import::mark(staging.path())?;
    last(staging.path())?;
    fs::rename(staging.path(), home.join(FOLDER))
}
// A new book without chapters, as NEO makes it, listed on the first shelf. Returns its ID.
pub fn new_book(library: &Path) -> Result<String, String> {
    add(library).map_err(|error| format!("NeoFlash could not make the book · {error}"))
}
// The book is built aside, renamed into place, and only then listed.
fn add(library: &Path) -> io::Result<String> {
    let mut seed = read(library)?;
    // A pen name is what goes on title pages.
    let pen = neo::trimmed(&seed["penNames"][0]);
    let author = pen.or_else(|| neo::trimmed(&seed["authorName"]));
    let author = author.unwrap_or_else(|| "Anonymous".into());
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let id = chapters::id("book", now.as_millis(), 5);
    let when = moment(now.as_millis());
    let meta = json!({
        "id": id,
        "title": "Untitled",
        "subtitle": "",
        "series": "",
        "author": author,
        "wordGoal": 0,
        "created": when,
        "modified": when,
        "chapterOrder": [],
        "tabNames": { "notes": "Notes", "outline": "Outline" }
    });
    let staging = tempfile::Builder::new()
        .prefix(".neoflash-book-")
        .tempdir_in(library)?;
    fs::create_dir(staging.path().join("chapters"))?;
    for (name, data) in [
        ("notes.html", ""),
        ("outline.html", ""),
        ("darlings.json", "[]"),
        ("stickies.json", "[]"),
    ] {
        put(&staging.path().join(name), data.as_bytes())?;
    }
    put(
        &staging.path().join("book.json"),
        &serde_json::to_vec_pretty(&meta)?,
    )?;
    let dir = library.join(&id);
    fs::rename(staging.path(), &dir)?;
    shelves::shelve(&mut seed, &id);
    if let Err(error) = write(library, &seed) {
        // Nothing lists it, and nobody has written in it.
        let _ = fs::remove_dir_all(&dir);
        return Err(error);
    }
    Ok(id)
}
// The library's list, only when it can also be written back.
pub fn read(library: &Path) -> io::Result<Value> {
    let seed = neo::json(library, "library.json")
        .filter(Value::is_object)
        .ok_or_else(|| io::Error::other("The library’s list could not be read."))?;
    if fs::metadata(library.join("library.json"))?
        .permissions()
        .readonly()
    {
        return Err(io::Error::other("The library’s list is read-only."));
    }
    Ok(seed)
}
// Keeps the chosen cover in the book's own list, changing nothing else there.
pub fn set_cover(library: &Path, folder: &str, seed: &str) -> io::Result<()> {
    if !neo::inside(folder) {
        return Err(io::Error::other("The book was not found."));
    }
    let dir = library.join(folder);
    let file = dir.join("book.json");
    let old = fs::read(&file)?;
    let mut meta = serde_json::from_slice::<Value>(&old)
        .ok()
        .filter(Value::is_object)
        .ok_or_else(|| io::Error::other("The book’s list is damaged."))?;
    if fs::metadata(&file)?.permissions().readonly() {
        return Err(io::Error::other("The book’s list is read-only."));
    }
    meta["neoflashCover"] = seed.into();
    put(&dir.join("book.json.bak"), &old)?;
    put(&file, &serde_json::to_vec_pretty(&meta)?)
}
pub fn write(library: &Path, seed: &Value) -> io::Result<()> {
    put(
        &library.join("library.json"),
        &serde_json::to_vec_pretty(seed)?,
    )
}
fn put(path: &Path, data: &[u8]) -> io::Result<()> {
    import::held(|| recovery::replace(path, |file| file.write_all(data)))
}
// The time as NEO writes it: 2026-07-12T14:03:05.123Z.
fn moment(millis: u128) -> String {
    let seconds = (millis / 1000) as i64;
    let (year, month, day) = clock::date(seconds / 86_400);
    let (hour, minute, second) = (seconds / 3600 % 24, seconds / 60 % 60, seconds % 60);
    let millis = millis % 1000;
    format!("{year}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millis:03}Z")
}
#[cfg(test)]
#[path = "own_tests.rs"]
mod tests;
