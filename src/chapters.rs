// A NEO book inside a marked working copy: its chapter list, and saving one chapter.
// Rules follow reference/neo at d01b351, main.js and app/saving.js (MIT, Hugh Howey).
use crate::{document::canonical, import, markup::Chapter, neo, recovery::replace};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fmt, fs,
    hash::{BuildHasher, Hasher},
    io::{self, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub title: String,
    pub opening: String,
    pub story: bool,
    pub words: usize,
}
// Why a chapter can only be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Unmarked,
    Script,
    DamagedList,
    Unreadable,
    Unsupported,
    Contents,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Saved {
    Done,
    // The chapter now after this one holds what another program wrote.
    KeptBoth { other: String },
}
pub struct Book {
    pub title: String,
    pub entries: Vec<Entry>,
    copy: PathBuf,
    dir: PathBuf,
    meta: Value,
    // Why no chapter of this book may be written.
    closed: Option<Reason>,
    // Each chapter's file as last read or written here.
    files: BTreeMap<String, String>,
    // Versions from elsewhere whose saving was interrupted, with their new IDs.
    waiting: Vec<(String, String)>,
}
impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Unmarked => "Import this library again to write in it.",
            Self::Script => "Scripts cannot be changed yet.",
            Self::DamagedList => "The list of chapters is damaged.",
            Self::Unreadable => "This chapter could not be read.",
            Self::Unsupported => "This chapter cannot be changed yet.",
            Self::Contents => "Built from your chapters.",
        })
    }
}
type Watch<'a> = &'a mut dyn FnMut(&Path) -> io::Result<()>;

fn shown(html: &str) -> String {
    Chapter::parse(html).map_or_else(
        || canonical(&neo::plain_text(html)),
        |chapter| chapter.text(),
    )
}
fn has_words(html: &str) -> bool {
    shown(html).chars().any(char::is_alphanumeric)
}
// The file is replaced whole or not at all. The watcher sees every step.
fn write(path: &Path, data: &[u8], at: Watch<'_>) -> io::Result<()> {
    if fs::metadata(path).is_ok_and(|data| data.permissions().readonly()) {
        // Short enough to be read in full beside "Not saved".
        let list = path.extension().is_none_or(|end| end != "html");
        return Err(io::Error::other(if list {
            "The book’s chapter list is read-only."
        } else {
            "This chapter’s file is read-only."
        }));
    }
    at(path)?;
    let at = std::cell::RefCell::new(at);
    import::held(|| {
        replace(path, |file| {
            let half = data.len() / 2;
            file.write_all(&data[..half])?;
            at.borrow_mut()(path)?;
            file.write_all(&data[half..])?;
            at.borrow_mut()(path)
        })
    })?;
    at.into_inner()(path)
}
fn base36(mut n: u128) -> String {
    let mut out = Vec::new();
    while n > 0 || out.is_empty() {
        out.push(b"0123456789abcdefghijklmnopqrstuvwxyz"[(n % 36) as usize]);
        n /= 36;
    }
    out.iter().rev().map(|c| char::from(*c)).collect()
}
// The time and four more letters, as NEO names a new chapter.
fn new_id() -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let random = std::hash::RandomState::new().build_hasher().finish();
    let time = base36(now.unwrap_or_default().as_millis());
    format!(
        "ch-{time}-{:0>4}",
        base36(u128::from(random % 36_u64.pow(4)))
    )
}

impl Book {
    pub fn open(copy: &Path, folder: &str) -> io::Result<Self> {
        let known = neo::book(copy, folder);
        let mut meta = known
            .ok_or_else(|| io::Error::other("This book could not be found in the working copy."))?;
        let dir = copy.join(folder);
        let list = list(&dir).ok().map(|(_, list)| list);
        let closed = if !import::is_marked(copy) {
            Some(Reason::Unmarked)
        } else if meta["format"] == "screenplay" {
            Some(Reason::Script)
        } else if list.is_none() {
            Some(Reason::DamagedList)
        } else {
            None
        };
        if let Some(list) = list {
            meta = list;
        }
        let mut book = Self {
            title: String::new(),
            entries: Vec::new(),
            copy: copy.to_owned(),
            dir,
            meta,
            closed,
            files: BTreeMap::new(),
            waiting: Vec::new(),
        };
        book.refresh();
        Ok(book)
    }
    fn file(&self, id: &str) -> PathBuf {
        self.dir.join("chapters").join(format!("{id}.html"))
    }
    fn read(&self, id: &str) -> io::Result<String> {
        if !neo::inside(id) {
            return Err(io::Error::other(Reason::Unreadable.to_string()));
        }
        import::is_here(&self.file(id))?;
        fs::read_to_string(self.file(id))
    }
    fn refresh(&mut self) {
        self.title = neo::title(&self.meta);
        self.entries.clear();
        for heading in neo::chapters(&self.meta) {
            if !self.files.contains_key(&heading.id)
                && let Ok(html) = self.read(&heading.id)
            {
                self.files.insert(heading.id.clone(), html);
            }
            let story = ["Chapter", "", "Prologue", "Epilogue"].contains(&heading.kind);
            self.entries.push(Entry {
                story,
                name: heading.name,
                title: heading.title,
                id: heading.id.clone(),
                opening: String::new(),
                words: 0,
            });
            self.describe(&heading.id);
        }
    }
    // The opening words and the count of one chapter in the list.
    fn describe(&mut self, id: &str) {
        let text = self.files.get(id).map(|html| shown(html));
        let text = text.unwrap_or_default();
        for entry in self.entries.iter_mut().filter(|e| e.id == id) {
            entry.words = text.unicode_words().count();
            let first = text.split('\n').find(|line| !line.trim().is_empty());
            let first = first.unwrap_or_default().trim().graphemes(true);
            entry.opening = first.take(80).collect();
        }
    }
    // The words of the story, without its other pages.
    pub fn words(&self) -> usize {
        let story = self.entries.iter().filter(|e| e.story);
        story.map(|e| e.words).sum()
    }
    // NEO's last place in this book, else its first story page.
    pub fn start(&self) -> Option<(String, usize, usize)> {
        let last = &self.meta["lastPosition"];
        let number = |key: &str| last[key].as_u64().unwrap_or(0) as usize;
        if let Some(entry) = self.entries.iter().find(|e| last["chapterId"] == e.id[..]) {
            return Some((entry.id.clone(), number("pIdx"), number("off")));
        }
        let story = self.entries.iter().find(|e| e.story);
        let first = story.or(self.entries.first())?;
        Some((first.id.clone(), 0, 0))
    }
    fn refused(&self, id: &str) -> Option<Reason> {
        let all = neo::chapters(&self.meta);
        let contents = all.iter().any(|h| h.id == id && h.kind == "Contents");
        match self.files.get(id) {
            _ if self.closed.is_some() => self.closed,
            _ if contents => Some(Reason::Contents),
            None => Some(Reason::Unreadable),
            Some(html) if Chapter::parse(html).is_none() => Some(Reason::Unsupported),
            Some(_) => None,
        }
    }
    // The chapter to write in, or why not and its text for reading.
    pub fn chapter(&mut self, id: &str) -> Result<Chapter, (Reason, String)> {
        match self.read(id) {
            Ok(html) => self.files.insert(id.into(), html),
            Err(_) => self.files.remove(id),
        };
        self.describe(id);
        let html = self.files.get(id).cloned();
        let text = match self.refused(id) {
            Some(Reason::Contents) => {
                let also = ["Acknowledgments", "About the Author"];
                let shown = |e: &&Entry| {
                    e.story || e.name.starts_with("Part ") || also.contains(&&e.name[..])
                };
                let names = self.entries.iter().filter(shown).map(Entry::label);
                names.collect::<Vec<_>>().join("\n")
            }
            Some(_) => html.as_deref().map(shown).unwrap_or_default(),
            None => {
                let chapter = html.as_deref().and_then(Chapter::parse);
                return chapter.ok_or((Reason::Unsupported, String::new()));
            }
        };
        Err((self.refused(id).unwrap_or(Reason::Unreadable), text))
    }
    // Whether the file held exactly this when it was last read.
    pub fn holds(&self, id: &str, html: &str) -> bool {
        self.files.get(id).is_some_and(|known| known == html)
    }
    // What the file held when a recovered draft was begun.
    pub fn expect(&mut self, id: &str, html: &str) {
        self.files.insert(id.into(), html.into());
    }
    pub fn save(&mut self, id: &str, html: &str) -> io::Result<Saved> {
        self.save_with(id, html, &mut |_| Ok(()))
    }
    fn save_with(&mut self, id: &str, html: &str, at: Watch<'_>) -> io::Result<Saved> {
        if let Some(reason) = self.refused(id) {
            return Err(io::Error::other(reason.to_string()));
        }
        let mut saved = Saved::Done;
        if self.files.get(id).is_some_and(|known| known == html) {
            return Ok(saved);
        }
        if !import::is_marked(&self.copy) {
            return Err(io::Error::other(Reason::Unmarked.to_string()));
        }
        let folder = fs::canonicalize(self.dir.join("chapters"))?;
        if !folder.starts_with(fs::canonicalize(&self.copy)?) {
            return Err(io::Error::other(
                "The chapters of this book are kept in another place.",
            ));
        }
        let mut tries = 0;
        loop {
            let now = match self.read(id) {
                Ok(now) => now,
                Err(error) if error.kind() == io::ErrorKind::NotFound => break,
                Err(error) => return Err(error),
            };
            if now == html {
                break self.learn(id, html);
            }
            if self.files.get(id) == Some(&now) {
                break;
            }
            if tries == 3 {
                return Err(io::Error::other("This chapter keeps changing on disk."));
            }
            tries += 1;
            if has_words(&now)
                && let Some(other) = self.keep_other(id, &now, at)?
            {
                saved = Saved::KeptBoth { other };
            }
            self.files.insert(id.into(), now);
        }
        if self.files.get(id).is_none_or(|known| known != html) {
            write(&self.file(id), html.as_bytes(), at)?;
            self.learn(id, html);
        }
        Ok(saved)
    }
    fn learn(&mut self, id: &str, html: &str) {
        self.files.insert(id.into(), html.into());
        self.describe(id);
    }
    // Makes what another program wrote the next chapter, unless the book has it already.
    fn keep_other(&mut self, id: &str, now: &str, at: Watch<'_>) -> io::Result<Option<String>> {
        let (old, mut meta) = list(&self.dir)?;
        let kept = |h: &neo::Heading| h.id != id && self.read(&h.id).is_ok_and(|t| t == now);
        if let Some(found) = neo::chapters(&meta).into_iter().find(kept) {
            if self.entries.iter().any(|e| e.id == found.id) {
                return Ok(None);
            }
            // Listed by a save that was interrupted, or by another program.
            self.meta = meta;
            self.refresh();
            return Ok(Some(found.id));
        }
        let known = self.waiting.iter().find(|(text, _)| text == now);
        let other = known.map_or_else(new_id, |(_, id)| id.clone());
        if known.is_none() {
            self.waiting.push((now.into(), other.clone()));
        }
        write(&self.file(&other), now.as_bytes(), at)?;
        let title = meta["chapterTitles"][id].as_str().unwrap_or_default();
        let title = format!("{} (other version)", title.trim());
        if let Some(order) = meta["chapterOrder"].as_array_mut() {
            let after = order.iter().position(|c| c == id);
            order.insert(after.map_or(order.len(), |i| i + 1), other.clone().into());
        }
        if !meta["chapterTitles"].is_object() {
            meta["chapterTitles"] = serde_json::json!({});
        }
        meta["chapterTitles"][&other] = title.trim().into();
        let file = self.dir.join("book.json");
        write(&self.dir.join("book.json.bak"), &old, at)?;
        write(&file, serde_json::to_string_pretty(&meta)?.as_bytes(), at)?;
        self.waiting.retain(|(text, _)| text != now);
        self.meta = meta;
        self.refresh();
        Ok(Some(other))
    }
}
// The list itself, never a spare, so that only a whole list is ever changed.
fn list(dir: &Path) -> io::Result<(Vec<u8>, Value)> {
    let file = dir.join("book.json");
    import::is_here(&file)?;
    let data = fs::read(file)?;
    let list = serde_json::from_slice::<Value>(&data).ok();
    let list = list.filter(|list| list["chapterOrder"].is_array());
    match list {
        Some(list) => Ok((data, list)),
        None => Err(io::Error::other(Reason::DamagedList.to_string())),
    }
}
#[cfg(test)]
#[path = "chapters_tests.rs"]
mod tests;
