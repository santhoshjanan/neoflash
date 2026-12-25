// Earlier versions of a book, in NEO's own folders, so that both programs read them.
// Rules follow reference/neo at d01b351, app/saving.js (MIT, Hugh Howey).
//
// snapshots/<name>/ holds the chapters that changed since the snapshot before it, and
// snapshot.json, which is written last. Nothing in it is ever changed afterwards.
use crate::{
    chapters::{Watch, base36, random, write},
    clock, import, neo,
    progress::{Unit, count},
};
use serde_json::{Map, Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Path, PathBuf},
};

const LIST: &str = "snapshot.json";
const DAY: i64 = 86_400_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    // Taken by the writer.
    Kept,
    // Before the first change of a day.
    Day,
    // Before an earlier version came back.
    Restore,
}
impl Kind {
    fn letter(self) -> char {
        match self {
            Self::Kept => 'k',
            Self::Day => 'd',
            Self::Restore => 'r',
        }
    }
    fn read(letter: &str) -> Option<Self> {
        let all = [Self::Kept, Self::Day, Self::Restore];
        all.into_iter()
            .find(|kind| letter == kind.letter().to_string())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub name: String,
    // Milliseconds since 1970, UTC.
    pub at: i64,
    // None for a kind that only a later NEO knows.
    pub kind: Option<Kind>,
    pub changed: usize,
    pub words: usize,
}
// A whole book at one time.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Version {
    pub order: Vec<String>,
    pub titles: Map<String, Value>,
    pub kinds: Map<String, Value>,
    // The Outline's summaries of its chapters.
    pub summaries: Map<String, Value>,
    pub texts: BTreeMap<String, String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Taken {
    New(Snapshot),
    // The same, and the book had none before.
    First(Snapshot),
    // The last one still holds the book as it is.
    Same(Snapshot),
    // There is nothing to keep yet.
    Empty,
}

// Equal text has an equal print. This is NEO's own, over UTF-16.
pub fn print(text: &str) -> String {
    let (mut a, mut b) = (0xdead_beef_u32, 0x41c6_ce57_u32);
    let mut length = 0;
    for unit in text.encode_utf16() {
        a = (a ^ u32::from(unit)).wrapping_mul(2_654_435_761);
        b = (b ^ u32::from(unit)).wrapping_mul(1_597_334_677);
        length += 1;
    }
    let mix = |a: u32, b: u32| {
        (a ^ (a >> 16)).wrapping_mul(2_246_822_507) ^ (b ^ (b >> 13)).wrapping_mul(3_266_489_909)
    };
    a = mix(a, b);
    b = mix(b, a);
    let whole = (u128::from(b & 0x1f_ffff) << 32) + u128::from(a);
    format!("{}:{length}", base36(whole))
}
// The time as NEO writes it, 2026-12-24T12:14:05.678Z.
fn iso(at: i64) -> String {
    let (day, rest) = (at.div_euclid(DAY), at.rem_euclid(DAY));
    let (hour, minute) = (rest / 3_600_000, rest / 60_000 % 60);
    let (second, milli) = (rest / 1000 % 60, rest % 1000);
    let day = clock::name(day);
    format!("{day}T{hour:02}:{minute:02}:{second:02}.{milli:03}Z")
}
fn from_iso(text: &str) -> Option<i64> {
    let (day, time) = text.strip_suffix('Z')?.split_once('T')?;
    let (time, milli) = time.split_once('.').unwrap_or((time, "0"));
    let parts: Option<Vec<i64>> = time.split(':').map(|part| part.parse().ok()).collect();
    let [hour, minute, second] = parts?[..] else {
        return None;
    };
    let fits = (0..24).contains(&hour) && (0..60).contains(&minute) && (0..60).contains(&second);
    let milli: i64 = milli
        .parse()
        .ok()
        .filter(|milli| (0..1000).contains(milli))?;
    let seconds = clock::day(day)? * 86_400 + hour * 3600 + minute * 60 + second;
    fits.then_some(seconds * 1000 + milli)
}
fn name(at: i64, kind: Kind, changed: usize, words: usize, tail: &str) -> String {
    let when: String = iso(at).chars().filter(|c| !"-:".contains(*c)).collect();
    format!(
        "{}Z-{}-{changed}-{words}-{tail}",
        &when[..15],
        kind.letter()
    )
}
fn parse(name: &str) -> Option<Snapshot> {
    let parts: Vec<_> = name.split('-').collect();
    let [when, kind, changed, words, tail] = parts[..] else {
        return None;
    };
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let plain = |b: u8| b.is_ascii_digit() || b.is_ascii_lowercase();
    if when.len() != 16 || !when.is_ascii() || &when[8..9] != "T" || !when.ends_with('Z') {
        return None;
    }
    if !digits(&when[..8]) || !digits(&when[9..15]) || !digits(changed) || !digits(words) {
        return None;
    }
    if kind.len() != 1 || !kind.as_bytes()[0].is_ascii_lowercase() || tail.is_empty() {
        return None;
    }
    if !tail.bytes().all(plain) {
        return None;
    }
    let (year, month, day) = (&when[..4], &when[4..6], &when[6..8]);
    let (hour, minute, second) = (&when[9..11], &when[11..13], &when[13..15]);
    let at = from_iso(&format!("{year}-{month}-{day}T{hour}:{minute}:{second}Z"))?;
    Some(Snapshot {
        name: name.into(),
        at,
        kind: Kind::read(kind),
        changed: changed.parse().ok()?,
        words: words.parse().ok()?,
    })
}
fn read_list(book: &Path, snapshot: &str) -> io::Result<Value> {
    let file = book.join("snapshots").join(snapshot).join(LIST);
    import::is_here(&file)?;
    let list: Value = serde_json::from_slice(&fs::read(file)?)?;
    if list["chapterOrder"].is_array() {
        Ok(list)
    } else {
        Err(io::Error::other("Its list of chapters is damaged."))
    }
}
fn finished(book: &Path, snapshot: &Snapshot) -> bool {
    let folder = book.join("snapshots").join(&snapshot.name);
    folder.join(LIST).is_file()
}
// By their names alone, oldest first, also those that are not finished. There can
// be thousands, so their folders are only opened when there is a need.
fn names(book: &Path) -> io::Result<Vec<Snapshot>> {
    let folders = match fs::read_dir(book.join("snapshots")) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        folders => folders?,
    };
    let mut all = Vec::new();
    for folder in folders {
        let folder = folder?;
        let snapshot = folder.file_name().to_str().and_then(parse);
        if let Some(snapshot) = snapshot
            && folder.file_type()?.is_dir()
        {
            all.push(snapshot);
        }
    }
    // A name has whole seconds only. The list inside knows which came first.
    let mut seconds = BTreeMap::new();
    for snapshot in &all {
        *seconds.entry(snapshot.at).or_insert(0) += 1;
    }
    for snapshot in all.iter_mut().filter(|s| seconds[&s.at] > 1) {
        let inside = read_list(book, &snapshot.name);
        let at = inside.ok().and_then(|list| from_iso(list["at"].as_str()?));
        if let Some(at) = at.filter(|at| at.div_euclid(1000) * 1000 == snapshot.at) {
            snapshot.at = at;
        }
    }
    all.sort_by(|a, b| (a.at, &a.name).cmp(&(b.at, &b.name)));
    Ok(all)
}
// Oldest first. One that is still being written is left out.
#[cfg_attr(not(test), allow(dead_code, reason = "used from Task 48"))]
pub fn list(book: &Path) -> io::Result<Vec<Snapshot>> {
    let mut all = names(book)?;
    all.retain(|snapshot| finished(book, snapshot));
    Ok(all)
}
// Whether one was taken on this day of the writer's clock.
pub fn taken_on(book: &Path, day: i64) -> io::Result<bool> {
    let all = names(book)?;
    let mut that_day = all.iter().rev().filter(|s| clock::local(s.at).0 == day);
    Ok(that_day.any(|snapshot| finished(book, snapshot)))
}
// Finds the folder that has a chapter's words: the newest one at or before a
// snapshot. A snapshot of NeoFlash says which that is. For NEO's own, the folders
// are looked through, each at most once.
struct Holders<'a> {
    root: PathBuf,
    all: &'a [Snapshot],
    known: Value,
    folders: BTreeMap<usize, BTreeSet<String>>,
}
impl<'a> Holders<'a> {
    fn new(book: &Path, all: &'a [Snapshot], list: &Value) -> Self {
        Self {
            root: book.join("snapshots"),
            all,
            known: list["holders"].clone(),
            folders: BTreeMap::new(),
        }
    }
    fn find(&mut self, id: &str) -> Option<String> {
        let file = format!("{id}.html");
        // NEO may have removed that folder since, after moving its chapters on.
        let known = self.known[id].as_str().filter(|name| parse(name).is_some());
        if let Some(name) = known.filter(|name| self.root.join(name).join(&file).is_file()) {
            return Some(name.to_owned());
        }
        let all = self.all;
        let found = (0..all.len()).rev().find(|at| {
            let inside = self.folders.entry(*at).or_insert_with(|| {
                let files = fs::read_dir(self.root.join(&all[*at].name));
                let files = files.into_iter().flatten().flatten();
                files
                    .filter_map(|f| f.file_name().into_string().ok())
                    .collect()
            });
            inside.contains(LIST) && inside.contains(&file)
        });
        found.map(|at| all[at].name.clone())
    }
}
#[cfg_attr(not(test), allow(dead_code, reason = "used from Task 48"))]
fn map(value: &Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}
// The book as it was. What is missing is an error, never an empty chapter.
#[cfg_attr(not(test), allow(dead_code, reason = "used from Task 48"))]
pub fn read(book: &Path, all: &[Snapshot], at: usize) -> io::Result<Version> {
    let snapshot = all
        .get(at)
        .ok_or_else(|| io::Error::other("It is no longer there."))?;
    let list = read_list(book, &snapshot.name)?;
    let mut holders = Holders::new(book, &all[..=at], &list);
    let mut texts = BTreeMap::new();
    let order = neo::strings(&list["chapterOrder"]);
    for id in &order {
        let missing = || io::Error::other(format!("The words of chapter {id} are missing."));
        if !neo::inside(id) {
            return Err(missing());
        }
        let from = holders.find(id).ok_or_else(missing)?;
        let folder = book.join("snapshots").join(from);
        let file = folder.join(format!("{id}.html"));
        import::is_here(&file)?;
        texts.insert(id.clone(), fs::read_to_string(file)?);
    }
    Ok(Version {
        order,
        titles: map(&list["chapterTitles"]),
        kinds: map(&list["chapterKinds"]),
        summaries: map(&list["chapterNotes"]),
        texts,
    })
}
// Keeps the book as it is now, writing only the chapters that changed.
pub fn take(
    book: &Path,
    now: &Version,
    title: &str,
    kind: Kind,
    wall: i64,
    at: Watch<'_>,
) -> io::Result<Taken> {
    let mut all = names(book)?;
    let done = all.iter().rposition(|snapshot| finished(book, snapshot));
    all.truncate(done.map_or(0, |at| at + 1));
    let last = all.last();
    let known = last.and_then(|last| read_list(book, &last.name).ok());
    // The order holds even when the computer's clock goes back.
    let after = last.map_or(i64::MIN, |last| {
        let inside = known
            .as_ref()
            .and_then(|list| from_iso(list["at"].as_str()?));
        // Without its list, only the second is known.
        inside.map_or(last.at + 1000, |at| at.max(last.at) + 1)
    });
    let time = wall.max(after);
    let known = known.unwrap_or(Value::Null);
    let mut holders = Holders::new(book, &all, &known);
    let mut kept = Map::new();
    let (mut hashes, mut words) = (Map::new(), Map::new());
    let (mut changed, mut total) = (Vec::new(), 0);
    for id in &now.order {
        let text = now
            .texts
            .get(id)
            .ok_or_else(|| io::Error::other(format!("The words of chapter {id} are missing.")))?;
        let print = print(text);
        let number = count(&crate::chapters::counted(text), Unit::Words);
        total += number;
        let same = known["hashes"][id] == print[..];
        match same.then(|| holders.find(id)).flatten() {
            Some(name) => {
                kept.insert(id.clone(), name.into());
            }
            None => changed.push(id.clone()),
        }
        hashes.insert(id.clone(), print.into());
        words.insert(id.clone(), number.into());
    }
    if let Some(last) = last.filter(|_| changed.is_empty()) {
        let field = |all: &Map<String, Value>, id: &str| all.get(id).cloned().unwrap_or_default();
        let shape = known["chapterOrder"] == json!(now.order)
            && now.order.iter().all(|id| {
                known["chapterTitles"][id] == field(&now.titles, id)
                    && known["chapterKinds"][id] == field(&now.kinds, id)
            });
        if shape && (kind != Kind::Kept || last.kind == Some(Kind::Kept)) {
            return Ok(Taken::Same(last.clone()));
        }
    }
    if last.is_none() && total == 0 && kind != Kind::Kept {
        return Ok(Taken::Empty);
    }
    let name = name(time, kind, changed.len(), total, &random(4));
    let root = book.join("snapshots");
    fs::create_dir_all(&root)?;
    if !fs::canonicalize(&root)?.starts_with(fs::canonicalize(book)?) {
        return Err(io::Error::other("The snapshots are kept in another place."));
    }
    let folder = root.join(&name);
    fs::create_dir(&folder)?;
    for id in &changed {
        kept.insert(id.clone(), name.clone().into());
    }
    let inside = json!({
        "v": 1, "at": iso(time), "kind": kind.letter().to_string(), "title": title,
        "chapterOrder": now.order, "chapterTitles": now.titles, "chapterKinds": now.kinds,
        "chapterNotes": now.summaries, "hashes": hashes, "words": words,
        "changed": changed, "total": total, "holders": kept,
    });
    let mut keep = || -> io::Result<()> {
        for id in &changed {
            let file = folder.join(format!("{id}.html"));
            write(&file, now.texts[id].as_bytes(), at)?;
        }
        write(&folder.join(LIST), &serde_json::to_vec_pretty(&inside)?, at)
    };
    if let Err(error) = keep() {
        // Without its list it is not a snapshot. This folder was made just now.
        let _ = fs::remove_dir_all(&folder);
        return Err(error);
    }
    let new = Snapshot {
        name,
        at: time,
        kind: Some(kind),
        changed: changed.len(),
        words: total,
    };
    Ok(if last.is_some() {
        Taken::New(new)
    } else {
        Taken::First(new)
    })
}
#[cfg(test)]
#[path = "snapshots_tests.rs"]
mod tests;
