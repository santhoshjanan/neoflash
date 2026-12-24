// NeoFlash's own library, in NEO's format, where new books go.
#![cfg_attr(
    not(test),
    expect(dead_code, reason = "New book calls this in Task 23")
)]
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

use crate::{import, neo, recovery};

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
#[cfg(test)]
#[path = "own_tests.rs"]
mod tests;
