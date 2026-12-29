// Makes a complete, separate copy of a NEO library. The original is only ever read.
use crate::neo;
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, SystemTime},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Listed,
    Copied,
    Compared,
    Verified,
}
#[derive(PartialEq, Eq)]
enum Item {
    Folder,
    File(u64, SystemTime),
}

// A folder with this file is a copy that NeoFlash made, so its books may be written.
pub const MARK: &str = "neoflash-copy.txt";
const FIRST: &str = "NeoFlash working copy 1";

pub fn is_marked(dir: &Path) -> bool {
    let mark = dir.join(MARK);
    is_here(&mark).is_ok()
        && fs::read_to_string(mark).is_ok_and(|text| text.lines().next() == Some(FIRST))
}
// An ordinary file whose words are on this computer.
pub fn is_here(path: &Path) -> io::Result<()> {
    let data = path.symlink_metadata()?;
    let (windows, mac) = marks(&data);
    let name = path.file_name().unwrap_or_default();
    if away(&name.to_string_lossy(), windows, mac) {
        return Err(io::Error::other(
            "This chapter is not on this computer yet. Make the folder available offline.",
        ));
    }
    if !data.is_file() {
        return Err(io::Error::other(format!(
            "{} is a link or a folder, not a file.",
            path.display()
        )));
    }
    Ok(())
}
pub fn mark(staging: &Path) -> io::Result<()> {
    if is_marked(staging) {
        return Ok(());
    }
    let mut file = File::create_new(staging.join(MARK))?;
    file.write_all(
        format!(
            "{FIRST}\nNeoFlash made this copy of a NEO library, and may write in its books. \
             If you delete this file, NeoFlash opens the copy for Reading only.\n"
        )
        .as_bytes(),
    )?;
    file.sync_all()
}
pub fn home() -> io::Result<PathBuf> {
    place(
        std::env::var_os("USERPROFILE").map(PathBuf::from),
        std::env::var_os("HOME").map(PathBuf::from),
    )
}
fn place(user: Option<PathBuf>, home: Option<PathBuf>) -> io::Result<PathBuf> {
    let home = user
        .or(home)
        .ok_or_else(|| io::Error::other("No home folder was found."))?;
    Ok(home.join("NeoFlash"))
}
// The library's own name, numbered when that is taken.
pub fn proposal(source: &Path, parent: &Path) -> PathBuf {
    let name = source.file_name().unwrap_or("NEO Library".as_ref());
    let mut to = parent.join(name);
    let mut n = 2;
    while to.symlink_metadata().is_ok() {
        let mut numbered = name.to_owned();
        numbered.push(format!(" {n}"));
        to = parent.join(numbered);
        n += 1;
    }
    to
}
// The real location, also of a folder that is still to be made.
fn real(path: &Path) -> io::Result<PathBuf> {
    let path = std::path::absolute(path)?;
    for known in path.ancestors() {
        if let Ok(found) = fs::canonicalize(known) {
            let rest = path.strip_prefix(known).unwrap_or(Path::new(""));
            return Ok(if rest.as_os_str().is_empty() {
                found
            } else {
                found.join(rest)
            });
        }
    }
    Ok(path)
}
pub fn check(source: &Path, destination: &Path) -> io::Result<()> {
    let (from, to) = (real(source)?, real(destination)?);
    if from.starts_with(&to) || to.starts_with(&from) {
        return Err(io::Error::other(
            "Choose a place outside the original library.",
        ));
    }
    if destination.symlink_metadata().is_ok() {
        return Err(io::Error::other(format!(
            "{} is already there. Choose another place.",
            destination.display()
        )));
    }
    Ok(())
}

// Whether the file is only in the cloud, so that reading it would fetch it.
pub fn in_cloud(path: &Path, data: &fs::Metadata) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let (windows, mac) = marks(data);
    away(&name, windows, mac)
}
// A stand-in for a file that a cloud service has not brought to this computer.
fn away(name: &str, windows: u32, mac: u32) -> bool {
    const OFFLINE: u32 = 0x1000;
    const RECALL_ON_OPEN: u32 = 0x4_0000;
    const RECALL_ON_DATA_ACCESS: u32 = 0x40_0000;
    const DATALESS: u32 = 0x4000_0000;
    windows & (OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS) != 0
        || mac & DATALESS != 0
        || (name.starts_with('.') && name.ends_with(".icloud"))
}
#[cfg(windows)]
fn marks(data: &fs::Metadata) -> (u32, u32) {
    use std::os::windows::fs::MetadataExt;
    (data.file_attributes(), 0)
}
#[cfg(target_os = "macos")]
fn marks(data: &fs::Metadata) -> (u32, u32) {
    use std::os::macos::fs::MetadataExt;
    (0, data.st_flags())
}
#[cfg(not(any(windows, target_os = "macos")))]
fn marks(_: &fs::Metadata) -> (u32, u32) {
    (0, 0)
}

fn named(path: &Path) -> impl FnOnce(io::Error) -> io::Error + '_ {
    move |error| io::Error::new(error.kind(), format!("{}: {error}", path.display()))
}
// Everything in the library by relative path. Folders come before what they hold.
fn list(root: &Path) -> io::Result<BTreeMap<PathBuf, Item>> {
    let mut all = BTreeMap::new();
    let mut folders = vec![PathBuf::new()];
    while let Some(folder) = folders.pop() {
        let full = root.join(&folder);
        for entry in fs::read_dir(&full).map_err(named(&full))? {
            let name = entry?.file_name();
            let relative = folder.join(&name);
            let path = root.join(&relative);
            let data = path.symlink_metadata().map_err(named(&path))?;
            let (windows, mac) = marks(&data);
            if away(&name.to_string_lossy(), windows, mac) {
                return Err(io::Error::other(
                    "Some files are not on this computer yet. Make the folder available offline, then Retry.",
                ));
            }
            let item = if data.is_dir() {
                folders.push(relative.clone());
                Item::Folder
            } else if data.is_file() {
                Item::File(data.len(), data.modified()?)
            } else {
                return Err(io::Error::other(format!(
                    "{} is a link to another place. NeoFlash copies only a library's own files.",
                    path.display()
                )));
            };
            all.insert(relative, item);
        }
    }
    Ok(all)
}
fn copy_file(from: &Path, to: &Path, modified: SystemTime) -> io::Result<()> {
    let mut source = File::open(from).map_err(named(from))?;
    let mut copy = File::create_new(to).map_err(named(to))?;
    io::copy(&mut source, &mut copy).map_err(named(from))?;
    copy.set_modified(modified)?;
    copy.sync_all()
}
fn changed() -> io::Error {
    io::Error::other("The library changed while it was being copied. Close NEO, then Retry.")
}
fn go_on(cancel: &AtomicBool) -> io::Result<()> {
    if cancel.load(Ordering::Relaxed) {
        Err(io::Error::new(io::ErrorKind::Interrupted, "Cancelled"))
    } else {
        Ok(())
    }
}
// Antivirus and sync programs can hold new files for a moment on Windows.
pub fn held(step: impl Fn() -> io::Result<()>) -> io::Result<()> {
    let mut wait = 5;
    loop {
        match step() {
            Err(error)
                if cfg!(windows)
                    && wait <= 640
                    && matches!(
                        error.kind(),
                        io::ErrorKind::PermissionDenied | io::ErrorKind::ResourceBusy
                    ) =>
            {
                std::thread::sleep(Duration::from_millis(wait));
                wait *= 2;
            }
            result => return result,
        }
    }
}

pub fn copy(source: &Path, destination: &Path, cancel: &AtomicBool) -> io::Result<()> {
    copy_with(source, destination, cancel, &mut |_| Ok(()))
}
// Builds the copy in a hidden folder and gives it its name only when it is complete.
fn copy_with(
    source: &Path,
    destination: &Path,
    cancel: &AtomicBool,
    at: &mut dyn FnMut(Stage) -> io::Result<()>,
) -> io::Result<()> {
    neo::recognise(source)?;
    check(source, destination)?;
    let before = list(source)?;
    let named_so = |name: &PathBuf| name.as_os_str().eq_ignore_ascii_case(MARK);
    if before.keys().any(named_so) && !is_marked(source) {
        return Err(io::Error::other(
            "This library already has a file named neoflash-copy.txt.",
        ));
    }
    at(Stage::Listed)?;
    let parent = destination.parent().unwrap_or(destination);
    fs::create_dir_all(parent).map_err(named(parent))?;
    let staging = tempfile::Builder::new()
        .prefix(".neoflash-import-")
        .tempdir_in(parent)?;
    let result = fill(source, staging.path(), &before, cancel, at).and_then(|()| {
        check(source, destination)?;
        held(|| fs::rename(staging.path(), destination))
    });
    let staging = staging.keep();
    if result.is_err() {
        let _ = held(|| fs::remove_dir_all(&staging));
    }
    result
}
fn fill(
    source: &Path,
    staging: &Path,
    before: &BTreeMap<PathBuf, Item>,
    cancel: &AtomicBool,
    at: &mut dyn FnMut(Stage) -> io::Result<()>,
) -> io::Result<()> {
    let same = || list(source).is_ok_and(|now| now == *before);
    for (name, item) in before {
        go_on(cancel)?;
        let (from, to) = (source.join(name), staging.join(name));
        match item {
            Item::Folder => fs::create_dir(&to).map_err(named(&to))?,
            Item::File(_, modified) => {
                if let Err(error) = copy_file(&from, &to, *modified) {
                    return Err(if same() { error } else { changed() });
                }
                at(Stage::Copied)?;
            }
        }
    }
    if !same() {
        return Err(changed());
    }
    at(Stage::Compared)?;
    for (name, item) in before {
        go_on(cancel)?;
        if *item != Item::Folder {
            let (from, to) = (source.join(name), staging.join(name));
            let original = fs::read(&from).map_err(named(&from))?;
            if original != fs::read(&to).map_err(named(&to))? {
                return Err(changed());
            }
        }
    }
    neo::recognise(staging)?;
    mark(staging)?;
    at(Stage::Verified)?;
    go_on(cancel)
}
#[cfg(test)]
#[path = "import_tests.rs"]
pub mod tests;
