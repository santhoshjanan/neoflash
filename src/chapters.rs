// A NEO book inside a marked working copy: its chapter list, and saving one chapter.
// Rules follow reference/neo at d01b351, main.js and app/saving.js (MIT, Hugh Howey).
use crate::{
    clock,
    document::canonical,
    import,
    markup::Chapter,
    neo,
    notes::{self, Kept, Page},
    progress::{Day, Unit, count},
    recovery::replace,
    snapshots::{self, Kind, Taken, Version},
};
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
    // Empty for an unnumbered chapter, whose name is its title.
    pub kind: &'static str,
    pub name: String,
    pub title: String,
    pub opening: String,
    pub story: bool,
    pub words: usize,
    pub footnotes: usize,
    // Whether a sticky note has its flag in it.
    pub flagged: bool,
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
// One change to the list. A missing "after" means the start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListEdit {
    Insert {
        id: String,
        after: Option<String>,
        // As NEO stores it, and "chapter" for none.
        kind: String,
        title: String,
    },
    Remove {
        id: String,
    },
    Move {
        id: String,
        after: Option<String>,
    },
    Title {
        id: String,
        title: String,
    },
    Kind {
        id: String,
        // The same words as for a new entry.
        kind: String,
    },
    // An outline's summary of a chapter, and of its sections as NEO stores them.
    Note {
        id: String,
        text: String,
    },
    Sections {
        id: String,
        list: Vec<Value>,
    },
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Change {
    // Chapters with their whole new files.
    pub files: Vec<(String, String)>,
    pub edits: Vec<ListEdit>,
}
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Arranged {
    // Another program's version of a chapter was kept beside it.
    pub both: bool,
    // The chapter that still holds words it should have lost, and why.
    pub left: Option<(String, String)>,
}
// Why an entry stays in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Obstacle {
    Title,
    // Outline lines.
    Notes,
    // A page of notes, which goes along when the chapter joins another one.
    Page,
    Words,
    Last,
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
    // The writing days as this program last read or wrote them.
    known_days: Value,
    // What is counted, and what a day without a note of it was counted in.
    unit: Unit,
    plain: Unit,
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
pub type Watch<'a> = &'a mut dyn FnMut(&Path) -> io::Result<()>;

pub fn shown(html: &str) -> String {
    Chapter::parse(html).map_or_else(
        || canonical(&neo::plain_text(html)),
        |chapter| chapter.text(),
    )
}
// The same without footnotes and flags, for other programs.
pub fn said(html: &str) -> String {
    Chapter::parse(html).map_or_else(|| shown(html), |chapter| chapter.said())
}
// The same without the gray lines of an outline.
pub fn counted(html: &str) -> String {
    Chapter::parse(html).map_or_else(|| shown(html), |chapter| chapter.counted())
}
fn writable(path: &Path) -> io::Result<()> {
    if fs::metadata(path).is_ok_and(|data| data.permissions().readonly()) {
        // Short enough to be read in full beside "Not saved".
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let chapter = path.parent().is_some_and(|dir| dir.ends_with("chapters"));
        return Err(io::Error::other(if chapter && name.ends_with(".html") {
            "This chapter’s file is read-only.".into()
        } else if name == "book.json" {
            "The book’s chapter list is read-only.".into()
        } else {
            format!("{name} is read-only.")
        }));
    }
    Ok(())
}
// The file is replaced whole or not at all. The watcher sees every step.
pub fn write(path: &Path, data: &[u8], at: Watch<'_>) -> io::Result<()> {
    writable(path)?;
    // Tests stop here too, in what the whole program does.
    #[cfg(test)]
    let at = &mut |path: &Path| fault::step().and_then(|()| at(path));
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
// Stops writing at one step, as an error, or as if the computer went off there.
#[cfg(test)]
pub mod fault {
    use std::{cell::Cell, io};
    thread_local! {
        static LEFT: Cell<Option<(usize, usize)>> = const { Cell::new(None) };
        static STOPPED: Cell<bool> = const { Cell::new(false) };
    }
    pub fn stop_at(step: usize, off: bool) {
        stop_for(step, if off { usize::MAX } else { 1 });
    }
    // As an error that comes this many times in a row.
    pub fn stop_for(step: usize, times: usize) {
        STOPPED.set(false);
        LEFT.set(Some((step, times)));
    }
    // Whether it stopped.
    pub fn clear() -> bool {
        LEFT.set(None);
        STOPPED.get()
    }
    pub fn step() -> io::Result<()> {
        let Some((left, times)) = LEFT.get() else {
            return Ok(());
        };
        if left > 0 {
            LEFT.set(Some((left - 1, times)));
            return Ok(());
        }
        STOPPED.set(true);
        LEFT.set((times > 1).then_some((0, times - 1)));
        Err(io::Error::other("stopped"))
    }
}
pub fn base36(mut n: u128) -> String {
    let mut out = Vec::new();
    while n > 0 || out.is_empty() {
        out.push(b"0123456789abcdefghijklmnopqrstuvwxyz"[(n % 36) as usize]);
        n /= 36;
    }
    out.iter().rev().map(|c| char::from(*c)).collect()
}
// The kind, the time and a few more letters, as NEO names its chapters and books.
pub fn id(kind: &str, millis: u128, letters: u32) -> String {
    format!("{kind}-{}-{}", base36(millis), random(letters))
}
pub fn random(letters: u32) -> String {
    let random = std::hash::RandomState::new().build_hasher().finish();
    let tail = base36(u128::from(random % 36_u64.pow(letters)));
    format!("{tail:0>width$}", width = letters as usize)
}
fn new_id() -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    id("ch", now.unwrap_or_default().as_millis(), 4)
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
            known_days: Value::Null,
            unit: Unit::Words,
            plain: neo::json(copy, "library.json")
                .map_or(Unit::Words, |library| Unit::read(&library["countUnit"])),
        };
        book.known_days = book.meta["dailyCounts"].clone();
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
        let before = std::mem::take(&mut self.entries);
        for heading in neo::chapters(&self.meta) {
            if !self.files.contains_key(&heading.id)
                && let Ok(html) = self.read(&heading.id)
            {
                self.files.insert(heading.id.clone(), html);
            }
            let story = ["Chapter", "", "Prologue", "Epilogue"].contains(&heading.kind);
            let known = before.iter().find(|e| e.id == heading.id);
            self.entries.push(Entry {
                story,
                kind: heading.kind,
                name: heading.name,
                title: heading.title,
                id: heading.id.clone(),
                opening: known.map(|e| e.opening.clone()).unwrap_or_default(),
                words: known.map_or(0, |e| e.words),
                footnotes: known.map_or(0, |e| e.footnotes),
                flagged: known.is_some_and(|e| e.flagged),
            });
            if known.is_none() {
                self.describe(&heading.id);
            }
        }
    }
    // The opening words and the count of one chapter in the list.
    fn describe(&mut self, id: &str) {
        let html = self.files.get(id).map_or("", |html| &html[..]);
        // A file that cannot be written is shown as plain text.
        let (text, first) = match Chapter::parse(html) {
            Some(chapter) => (chapter.counted(), chapter.opening()),
            None => {
                let text = shown(html);
                let first = text.lines().find(|line| !line.trim().is_empty());
                let first = first.unwrap_or_default().trim().to_owned();
                (text, first)
            }
        };
        let footnotes = crate::markup::footnotes(html);
        let flagged = Chapter::parse(html).is_some_and(|chapter| !chapter.flags().is_empty());
        for entry in self.entries.iter_mut().filter(|e| e.id == id) {
            entry.footnotes = footnotes;
            entry.flagged = flagged;
            entry.words = count(&text, self.unit);
            entry.opening = first.graphemes(true).take(80).collect();
        }
    }
    // How many footnotes the book has before this chapter.
    pub fn footnotes_before(&self, id: &str) -> usize {
        let above = self.entries.iter().take_while(|e| e.id != id);
        above.map(|e| e.footnotes).sum()
    }
    // The title, subtitle and author for the title page, as NEO shows them there.
    pub fn details(&self) -> [String; 3] {
        let words = |key: &str| neo::trimmed(&self.meta[key]).unwrap_or_default();
        let title = Some(words("title")).filter(|title| title != "Untitled");
        let author = Some(words("author")).filter(|author| !author.is_empty());
        [
            title.unwrap_or_default(),
            words("subtitle"),
            author.unwrap_or_else(|| "Anonymous".into()),
        ]
    }
    // Whether these words would change the title page.
    pub fn renames(&self, words: &[String; 3]) -> bool {
        self.details() != details(words)
    }
    // The only chapter of a book. NEO shows it without a heading, as just the story.
    pub fn lone(&self) -> Option<&str> {
        let mut story = self.entries.iter().filter(|e| e.story || e.kind == "Part");
        let first = story.next().filter(|e| e.kind == "Chapter")?;
        story.next().is_none().then_some(&first.id[..])
    }
    // The entry that a first chapter goes after.
    pub fn story_end(&self) -> Option<String> {
        let at = story_end(&self.meta).checked_sub(1)?;
        self.entries.get(at).map(|e| e.id.clone())
    }
    // Writes what changed on the title page into the book's list.
    pub fn name(&mut self, words: &[String; 3]) -> io::Result<()> {
        if !self.renames(words) {
            return Ok(());
        }
        self.ready()?;
        let (old, mut meta) = list(&self.dir)?;
        let keys = ["title", "subtitle", "author"].into_iter();
        for ((key, now), new) in keys.zip(self.details()).zip(details(words)) {
            if now != new {
                meta[key] = match (key, &new[..]) {
                    ("title", "") => "Untitled".into(),
                    _ => new.into(),
                };
            }
        }
        self.write_list(&old, &meta, &mut |_| Ok(()))?;
        self.meta = meta;
        self.refresh();
        Ok(())
    }
    pub fn set_unit(&mut self, unit: Unit) {
        if unit != self.unit {
            self.unit = unit;
            for entry in &mut self.entries {
                let html = self.files.get(&entry.id);
                entry.words = html.map_or(0, |html| count(&counted(html), unit));
            }
        }
    }
    // The story's count in any unit, without one chapter.
    pub fn count_without(&self, id: &str, unit: Unit) -> usize {
        let story = self.entries.iter().filter(|e| e.story && e.id != id);
        let files = story.filter_map(|e| self.file_of(&e.id));
        files.map(|html| count(&counted(html), unit)).sum()
    }
    // NeoFlash notes each day's unit in its own library, whatever is counted there.
    pub fn own(mut self) -> Self {
        self.plain = Unit::Words;
        self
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
        match self.files.get(id) {
            _ if self.closed.is_some() => self.closed,
            _ if self.is_contents(id) => Some(Reason::Contents),
            None => Some(Reason::Unreadable),
            Some(html) if Chapter::parse(html).is_none() => Some(Reason::Unsupported),
            Some(_) => None,
        }
    }
    pub fn may_write(&self, id: &str) -> bool {
        self.refused(id).is_none()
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
            Some(_) => {
                let html = html.as_deref().unwrap_or_default();
                let first = self.footnotes_before(id) + 1;
                let page = Chapter::parse(html).map(|chapter| chapter.numbered(first).0.text());
                page.unwrap_or_else(|| shown(html))
            }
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
    // What a chapter's file holds now, whoever wrote it.
    pub fn on_disk(&self, id: &str) -> Option<String> {
        self.read(id).ok()
    }
    // What the file held when a recovered draft was begun.
    pub fn expect(&mut self, id: &str, html: &str) {
        self.learn(id, html);
    }
    pub fn save(&mut self, id: &str, html: &str) -> io::Result<Saved> {
        self.save_with(id, html, &mut |_| Ok(()))
    }
    fn save_with(&mut self, id: &str, html: &str, at: Watch<'_>) -> io::Result<Saved> {
        if let Some(reason) = self.refused(id) {
            return Err(io::Error::other(reason.to_string()));
        }
        if self.files.get(id).is_some_and(|known| known == html) {
            return Ok(Saved::Done);
        }
        self.ready()?;
        self.put(id, html, at)
    }
    // Writing is only allowed inside a marked copy.
    pub fn ready(&self) -> io::Result<()> {
        if !import::is_marked(&self.copy) {
            return Err(io::Error::other(Reason::Unmarked.to_string()));
        }
        let folder = fs::canonicalize(self.dir.join("chapters"))?;
        if !folder.starts_with(fs::canonicalize(&self.copy)?) {
            return Err(io::Error::other(
                "The chapters of this book are kept in another place.",
            ));
        }
        Ok(())
    }
    // A version that another program wrote meanwhile becomes the next chapter.
    fn put(&mut self, id: &str, html: &str, at: Watch<'_>) -> io::Result<Saved> {
        let mut saved = Saved::Done;
        let mut gone = false;
        let mut tries = 0;
        loop {
            let now = match self.read(id) {
                Ok(now) => now,
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    gone = true;
                    break;
                }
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
            // Even markup with no counted words can be the only copy of a note.
            if !now.is_empty()
                && let Some(other) = self.keep_other(id, &now, at)?
            {
                saved = Saved::KeptBoth { other };
            }
            self.files.insert(id.into(), now);
        }
        if gone || self.files.get(id).is_none_or(|known| known != html) {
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
        self.write_list(&old, &meta, at)?;
        self.waiting.retain(|(text, _)| text != now);
        self.meta = meta;
        self.refresh();
        Ok(Some(other))
    }
    pub fn fresh_id(&self) -> String {
        new_id()
    }
    pub fn lists(&self, id: &str) -> bool {
        self.entries.iter().any(|e| e.id == id)
    }
    // Why the list on disk cannot be changed, if it is damaged.
    pub fn whole(&self) -> io::Result<()> {
        list(&self.dir).map(|_| ())
    }
    // Whether the list surely has it, whatever was last read of it here.
    pub fn lists_on_disk(&self, id: &str) -> bool {
        let order = list(&self.dir).map(|(_, list)| neo::strings(&list["chapterOrder"]));
        order.is_ok_and(|all| all.iter().any(|known| known == id))
    }
    // Why the whole book can only be read.
    pub fn closed(&self) -> Option<Reason> {
        self.closed
    }
    pub fn may_change(&self) -> bool {
        self.closed.is_none()
    }
    // How the nearest story is set: the chapters above first, then those below.
    pub fn alignment(&self, after: Option<&str>) -> &'static str {
        let at = self.entries.iter().position(|e| Some(&e.id[..]) == after);
        let (above, below) = self.entries.split_at(at.map_or(0, |i| i + 1));
        let story = above.iter().rev().chain(below).filter(|e| e.story);
        let mut set = story.filter_map(|e| Chapter::parse(self.file_of(&e.id)?)?.alignment());
        set.next().unwrap_or_default()
    }
    // Reads the list again. True when another program changed which chapters there
    // are, or their order.
    pub fn catch_up(&mut self) -> bool {
        let Ok((_, now)) = list(&self.dir) else {
            return false;
        };
        let changed = now["chapterOrder"] != self.meta["chapterOrder"];
        if now != self.meta {
            self.meta = now;
            self.refresh();
        }
        changed
    }
    // Whether the book is as this older reading of it, for these chapters.
    pub fn is_still<'a>(&self, old: &Self, mut ids: impl Iterator<Item = &'a str>) -> bool {
        let same = |id: &str| !self.lists(id) || self.files.get(id) == old.files.get(id);
        self.meta["chapterOrder"] == old.meta["chapterOrder"] && ids.all(same)
    }
    // The chapter's file as last read or written here.
    pub fn file_of(&self, id: &str) -> Option<&str> {
        self.files.get(id).map(|html| &html[..])
    }
    pub fn text(&self, id: &str) -> String {
        self.file_of(id).map(shown).unwrap_or_default()
    }
    pub fn is_contents(&self, id: &str) -> bool {
        let all = neo::chapters(&self.meta);
        all.iter().any(|h| h.id == id && h.kind == "Contents")
    }
    // Changes chapters and the list as one step. An error means that nothing changed.
    // Files that gain words come first and files that lose words last, so a crash
    // can leave the same words twice but never nowhere.
    pub fn arrange(&mut self, change: &Change) -> io::Result<Arranged> {
        self.arrange_with(change, &mut |_| Ok(()))
    }
    fn arrange_with(&mut self, change: &Change, at: Watch<'_>) -> io::Result<Arranged> {
        if let Some(reason) = self.closed {
            return Err(io::Error::other(reason.to_string()));
        }
        self.ready()?;
        list(&self.dir)?;
        writable(&self.dir.join("book.json"))?;
        // A Contents page that becomes a chapter again may get its words back.
        let becomes = |id: &str| {
            let to = |edit: &ListEdit| matches!(edit, ListEdit::Kind { id: i, kind } if i == id && kind != "contents");
            self.is_contents(id) && change.edits.iter().any(to)
        };
        for (id, _) in &change.files {
            let refused = self.refused(id).filter(|_| self.lists(id) && !becomes(id));
            if let Some(reason) = refused {
                return Err(io::Error::other(reason.to_string()));
            }
            writable(&self.file(id))?;
        }
        for edit in &change.edits {
            if let ListEdit::Remove { id } = edit
                && let Ok(now) = self.read(id)
                && !self.holds(id, &now)
            {
                return Err(io::Error::other("Another program changed this chapter."));
            }
        }
        let letters = |html: &str| -> String {
            let text = shown(html);
            text.chars().filter(|c| !c.is_whitespace()).collect()
        };
        let gains = |(id, html): &&(String, String)| {
            let known = self.files.get(id).filter(|_| self.lists(id));
            known.is_none_or(|known| letters(html).contains(&letters(known)))
        };
        let (mut first, mut last): (Vec<_>, Vec<_>) = change.files.iter().partition(gains);
        // One chapter that could not lose its words is shown on the page. Of
        // several none may be left behind, so they can all go back instead.
        if last.len() > 1 {
            first.append(&mut last);
        }
        let (mut done, mut written) = (Arranged::default(), Vec::new());
        let step = || -> io::Result<()> {
            for (id, html) in first {
                let before = match self.read(id) {
                    Ok(before) => Some(before),
                    Err(error) if error.kind() == io::ErrorKind::NotFound => None,
                    Err(error) => return Err(error),
                };
                written.push((id, before, html));
                done.both |= self.put(id, html, at)? != Saved::Done;
            }
            self.change_list(&change.edits, at)
        };
        if let Err(error) = step() {
            // The list still shows the old order, so the files go back too, if they can.
            for (id, before, html) in written {
                if self.read(id).is_ok_and(|now| now == *html) {
                    let _ = self.take_back(id, before, at);
                }
            }
            return Err(error);
        }
        for (id, html) in last {
            match self.put(id, html, at) {
                Ok(saved) => done.both |= saved != Saved::Done,
                Err(error) => done.left = Some((id.clone(), error.to_string())),
            }
        }
        Ok(done)
    }
    fn take_back(&mut self, id: &str, before: Option<String>, at: Watch<'_>) -> io::Result<()> {
        let file = self.file(id);
        if let Some(before) = before {
            write(&file, before.as_bytes(), at)?;
            self.learn(id, &before);
        } else {
            at(&file)?;
            fs::remove_file(&file)?;
            self.files.remove(id);
        }
        Ok(())
    }
    // A chapter that comes back may find an older file in its place. No list
    // names that file, so its words are set aside first.
    pub fn make_way(&mut self, id: &str, html: &str) -> io::Result<()> {
        self.ready()?;
        if self.lists(id) {
            return Ok(());
        }
        let now = match self.read(id) {
            Ok(now) => now,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                self.files.remove(id);
                return Ok(());
            }
            Err(error) => return Err(error),
        };
        if now != html && !now.is_empty() {
            let aside = format!("{id}.html.{}.bak", random(6));
            let aside = self.dir.join("chapters").join(aside);
            write(&aside, now.as_bytes(), &mut |_| Ok(()))?;
        }
        self.files.insert(id.into(), now);
        Ok(())
    }
    // Made to a fresh copy of the list, so what another program changed stays.
    fn change_list(&mut self, edits: &[ListEdit], at: Watch<'_>) -> io::Result<()> {
        let (old, mut meta) = list(&self.dir)?;
        let before = meta.clone();
        for edit in edits {
            apply(&mut meta, edit)?;
        }
        if meta != before {
            self.write_list(&old, &meta, at)?;
        }
        self.meta = meta;
        self.refresh();
        Ok(())
    }
    fn write_list(&self, old: &[u8], meta: &Value, at: Watch<'_>) -> io::Result<()> {
        let new = serde_json::to_string_pretty(meta)?;
        write(&self.dir.join("book.json.bak"), old, at)?;
        write(&self.dir.join("book.json"), new.as_bytes(), at)
    }
    // How many words the writer wants the book to have. None is 0.
    pub fn goal(&self) -> u64 {
        self.meta["wordGoal"].as_u64().unwrap_or(0)
    }
    // The count goes with it, so that the Bookshelf can show how far the book is.
    pub fn keep_goal(&mut self, goal: u64, total: usize) -> io::Result<()> {
        self.ready()?;
        let (old, mut meta) = list(&self.dir)?;
        meta["wordGoal"] = goal.into();
        meta["wordCount"] = total.into();
        self.write_list(&old, &meta, &mut |_| Ok(()))?;
        self.meta["wordGoal"] = goal.into();
        self.meta["wordCount"] = total.into();
        Ok(())
    }
    // How much was written on each day. A damaged entry counts as none.
    pub fn days(&self) -> BTreeMap<i64, Day> {
        let all = self.meta["dailyCounts"].as_object().into_iter().flatten();
        all.filter_map(|(name, day)| Some((clock::day(name)?, Day::read(day, self.plain)?)))
            .collect()
    }
    // Writes one day and the story's count, and nothing else, to a fresh copy of
    // the list. Where another program saw more written that day, its number stays.
    // Returns the day as it is kept.
    pub fn keep_day(&mut self, day: i64, ours: Day, total: usize) -> io::Result<Day> {
        self.ready()?;
        let (old, mut meta) = list(&self.dir)?;
        let before = meta.clone();
        let name = clock::name(day);
        let theirs = &meta["dailyCounts"][&name];
        let mut kept = ours;
        if *theirs != self.known_days[&name]
            && let Some(theirs) = Day::read(theirs, self.plain)
            && theirs.unit == ours.unit
            && theirs.credit() > ours.credit()
        {
            kept.start = ours.end - theirs.credit();
        }
        if !meta["dailyCounts"].is_object() {
            meta["dailyCounts"] = serde_json::json!({});
        }
        meta["dailyCounts"][&name] = kept.write(self.plain);
        meta["wordCount"] = total.into();
        if meta != before {
            self.write_list(&old, &meta, &mut |_| Ok(()))?;
        }
        // Only these two are taken over. `catch_up` still has to see the rest.
        self.known_days = meta["dailyCounts"].clone();
        for key in ["dailyCounts", "wordCount"] {
            self.meta[key] = meta[key].clone();
        }
        Ok(kept)
    }
    // The entry before this one.
    pub fn above(&self, id: &str) -> Option<String> {
        let at = self.entries.iter().position(|e| e.id == id)?;
        Some(self.entries[at.checked_sub(1)?].id.clone())
    }
    // The edit that takes this one back.
    pub fn inverse(&self, edit: &ListEdit) -> Option<ListEdit> {
        Some(match edit {
            ListEdit::Insert { id, .. } => ListEdit::Remove { id: id.clone() },
            ListEdit::Remove { id } => self.putting_back(id)?,
            ListEdit::Move { id, .. } => ListEdit::Move {
                id: id.clone(),
                after: self.above(id),
            },
            ListEdit::Note { id, .. } => ListEdit::Note {
                id: id.clone(),
                text: self.summary(id).into(),
            },
            ListEdit::Sections { id, .. } => ListEdit::Sections {
                id: id.clone(),
                list: self.sections(id),
            },
            ListEdit::Title { id, .. } => ListEdit::Title {
                id: id.clone(),
                title: self.title_of(id).into(),
            },
            ListEdit::Kind { id, .. } => ListEdit::Kind {
                id: id.clone(),
                kind: self.kind_of(id)?,
            },
        })
    }
    // The kind as it is stored, also where NEO 1 kept it as a place in the order.
    fn kind_of(&self, id: &str) -> Option<String> {
        let all = neo::chapters(&self.meta);
        let kind = all.iter().find(|h| h.id == id)?.kind;
        let shown = |(_, name): &&(&str, &str)| *name == kind;
        let known = neo::KINDS.iter().find(shown);
        let known = known.map_or("unnumbered", |(stored, _)| stored);
        let stored = self.meta["chapterKinds"][id].as_str().unwrap_or(known);
        Some(stored.into())
    }
    fn putting_back(&self, id: &str) -> Option<ListEdit> {
        Some(ListEdit::Insert {
            id: id.into(),
            after: self.above(id),
            kind: self.kind_of(id)?,
            title: self.title_of(id).into(),
        })
    }
    // The title as it is stored. An unnumbered chapter shows it as its name.
    pub fn title_of(&self, id: &str) -> &str {
        self.meta["chapterTitles"][id].as_str().unwrap_or_default()
    }
    // What an outline says about this chapter, and about its sections.
    pub fn summary(&self, id: &str) -> &str {
        self.meta["chapterNotes"][id].as_str().unwrap_or_default()
    }
    pub fn sections(&self, id: &str) -> Vec<Value> {
        let all = self.meta["sectionNotes"][id].as_array();
        all.cloned().unwrap_or_default()
    }
    pub fn fresh_section(&self) -> String {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        self::id("sec", now.unwrap_or_default().as_millis(), 3)
    }
    // Whether an empty chapter may become a section, which takes its summary along.
    pub fn may_fold(&self, id: &str) -> Result<(), Obstacle> {
        let empty = |html| Chapter::parse(html).is_some_and(|chapter| chapter.is_empty());
        if !self.title_of(id).trim().is_empty() {
            Err(Obstacle::Title)
        } else if !self.file_of(id).is_some_and(empty) {
            Err(Obstacle::Words)
        } else {
            Ok(())
        }
    }
    // Only an entry without words, title or notes may go.
    pub fn may_remove(&self, id: &str) -> Result<(), Obstacle> {
        let empty = |html| Chapter::parse(html).is_some_and(|chapter| chapter.is_empty());
        if self.entries.len() < 2 {
            Err(Obstacle::Last)
        } else if !self.is_contents(id) && !self.file_of(id).is_some_and(empty) {
            let title = self.may_join(id).err().filter(|o| *o == Obstacle::Title);
            Err(title.unwrap_or(Obstacle::Words))
        } else {
            self.may_join(id)?;
            match self.notes_page(id) {
                Ok(None) => Ok(()),
                _ => Err(Obstacle::Page),
            }
        }
    }
    // Whether this chapter's words may go to the one above without losing anything.
    pub fn may_join(&self, id: &str) -> Result<(), Obstacle> {
        if !self.title_of(id).trim().is_empty() {
            Err(Obstacle::Title)
        } else if self.has_notes(id) {
            Err(Obstacle::Notes)
        } else {
            Ok(())
        }
    }
    // What the Outline says. What cannot be read counts as something.
    fn has_notes(&self, id: &str) -> bool {
        let fresh = list(&self.dir).map(|(_, list)| list);
        let meta = fresh.as_ref().unwrap_or(&self.meta);
        let card = &meta["chapterNotes"][id];
        let sections = &meta["sectionNotes"][id];
        neo::trimmed(card).is_some() || sections.as_array().is_some_and(|all| !all.is_empty())
    }
    // A page of notes as it is now. One that was never written on is empty.
    pub fn notes(&self, page: &Page) -> io::Result<String> {
        notes::read(&self.dir, page)
    }
    // Saves a page that held `expected` when it was last read or written here.
    pub fn keep_notes(&self, page: &Page, html: &str, expected: &str) -> io::Result<Kept> {
        if let Some(reason) = self.closed {
            return Err(io::Error::other(reason.to_string()));
        }
        self.ready()?;
        notes::write(&self.dir, page, html, expected, &mut |_| Ok(()))
    }
    // The notes page of a chapter, when there is something on it.
    pub fn notes_page(&self, id: &str) -> io::Result<Option<String>> {
        let html = self.notes(&Page::Chapter(id.into()))?;
        let empty = |html: &str| Chapter::parse(html).is_some_and(|page| page.is_empty());
        Ok(Some(html).filter(|html| html.contains("<img") || !empty(html)))
    }
    // The whole book as its files are now. One that cannot be read is an error,
    // because an empty chapter in its place could be restored later.
    pub fn version(&self) -> io::Result<Version> {
        let (_, mut meta) = list(&self.dir)?;
        settle_roles(&mut meta);
        let all = |field: &str| meta[field].as_object().cloned().unwrap_or_default();
        let mut now = Version {
            titles: all("chapterTitles"),
            kinds: all("chapterKinds"),
            summaries: all("chapterNotes"),
            ..Version::default()
        };
        for heading in neo::chapters(&meta) {
            let contents = now.kinds.get(&heading.id).is_some_and(|k| k == "contents");
            let text = match self.read(&heading.id) {
                // Nothing of the writer's is kept in it.
                Err(error) if contents && error.kind() == io::ErrorKind::NotFound => String::new(),
                Err(error) => {
                    let name = heading.name;
                    return Err(io::Error::other(format!("{name} cannot be read. {error}")));
                }
                Ok(text) => text,
            };
            now.texts.insert(heading.id.clone(), text);
            now.order.push(heading.id);
        }
        Ok(now)
    }
    // What an export reads: the book as its files are now, its own list, the library's
    // list and the book's folder.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn export_source(&self) -> io::Result<(Version, Value, Value, &Path)> {
        let now = self.version()?;
        let (_, meta) = list(&self.dir)?;
        let library = neo::json(&self.copy, "library.json").unwrap_or_default();
        Ok((now, meta, library, &self.dir))
    }
    // The number an EPUB names the book by. NEO writes it once, and every later export
    // uses it. One that cannot be written is made from names that do not change.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn keep_uuid(&mut self) -> String {
        let listed = list(&self.dir).ok();
        let meta = listed.as_ref().map_or(&self.meta, |(_, meta)| meta);
        if let Some(known) = neo::trimmed(&meta["uuid"]) {
            return known;
        }
        if self.closed.is_none()
            && self.ready().is_ok()
            && let Some((old, mut meta)) = listed
        {
            let half = || std::hash::RandomState::new().build_hasher().finish();
            let new = uuid(u128::from(half()) << 64 | u128::from(half()));
            meta["uuid"] = new.clone().into();
            if self.write_list(&old, &meta, &mut |_| Ok(())).is_ok() {
                self.meta["uuid"] = new.clone().into();
                return new;
            }
        }
        let folder = self.dir.file_name().unwrap_or_default().to_string_lossy();
        let first = self.entries.first().map_or("", |e| &e.id[..]);
        // FNV-1a, which gives the same number in every build.
        let start = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d_u128;
        let hash = format!("{folder}/{first}")
            .bytes()
            .fold(start, |hash, byte| {
                (hash ^ u128::from(byte)).wrapping_mul(0x0100_0000_0000_0000_0000_013b)
            });
        uuid(hash)
    }
    // The same as far as this window knows it, for looking only.
    pub fn known(&self) -> Version {
        let all = |field: &str| self.meta[field].as_object().cloned().unwrap_or_default();
        Version {
            order: self.entries.iter().map(|e| e.id.clone()).collect(),
            titles: all("chapterTitles"),
            kinds: all("chapterKinds"),
            summaries: all("chapterNotes"),
            texts: self.files.clone(),
        }
    }
    // The chapters of a version, named and numbered as they were.
    pub fn headings(&self, version: &Version) -> Vec<neo::Heading> {
        neo::chapters(&serde_json::json!({
            "chapterOrder": version.order,
            "chapterTitles": version.titles,
            "chapterKinds": version.kinds,
            "restartNumbering": self.meta["restartNumbering"],
        }))
    }
    pub fn snapshot_on(&self, day: i64) -> io::Result<bool> {
        snapshots::taken_on(&self.dir, day)
    }
    pub fn snapshots(&self) -> io::Result<Vec<snapshots::Snapshot>> {
        snapshots::list(&self.dir)
    }
    pub fn earlier(&self, all: &[snapshots::Snapshot], at: usize) -> io::Result<Version> {
        snapshots::read(&self.dir, all, at)
    }
    // Keeps the book as its files are now.
    pub fn snapshot(&self, kind: Kind, wall: i64) -> io::Result<Taken> {
        self.snapshot_with(kind, wall, &mut |_| Ok(()))
    }
    fn snapshot_with(&self, kind: Kind, wall: i64, at: Watch<'_>) -> io::Result<Taken> {
        if let Some(reason) = self.closed {
            return Err(io::Error::other(reason.to_string()));
        }
        self.ready()?;
        snapshots::take(&self.dir, &self.version()?, &self.title, kind, wall, at)
    }
    // The first words of a new copyright page, as in NEO.
    pub fn copyright(&self) -> String {
        let library = neo::json(&self.copy, "library.json").unwrap_or_default();
        let author = neo::trimmed(&self.meta["author"]);
        let author = author.or_else(|| neo::trimmed(&library["authorName"]));
        let author = author.unwrap_or_else(|| "Anonymous".into());
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let year = year_of(now.unwrap_or_default().as_secs() / 86_400);
        let line = format!("Copyright © {year} {author}");
        let line = line.replace('&', "&amp;").replace('<', "&lt;");
        format!("<p>{line}</p><p>All rights reserved.</p>")
    }
}
// A version 4 UUID of these bits.
fn uuid(bits: u128) -> String {
    let bits = bits & !(0xf << 76) | (0x4 << 76);
    let bits = bits & !(0x3 << 62) | (0x2 << 62);
    let mut out = format!("{bits:032x}");
    for at in [20, 16, 12, 8] {
        out.insert(at, '-');
    }
    out
}
fn year_of(mut day: u64) -> u64 {
    let mut year = 1970;
    loop {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let days = if leap { 366 } else { 365 };
        if day < days {
            return year;
        }
        day -= days;
        year += 1;
    }
}
fn set(meta: &mut Value, field: &str, id: &str, value: Option<&str>) {
    match value {
        Some(value) => {
            if !meta[field].is_object() {
                meta[field] = serde_json::json!({});
            }
            meta[field][id] = value.into();
        }
        None => {
            if let Some(all) = meta.get_mut(field).and_then(Value::as_object_mut) {
                all.shift_remove(id);
            }
        }
    }
}
// What is typed on a title page, as `Book::details` gives it back.
fn details(words: &[String; 3]) -> [String; 3] {
    let [title, subtitle, author] = words.each_ref().map(|words| words.trim().to_owned());
    let title = Some(title).filter(|title| title != "Untitled");
    let author = Some(author).filter(|author| !author.is_empty());
    [
        title.unwrap_or_default(),
        subtitle,
        author.unwrap_or_else(|| "Anonymous".into()),
    ]
}
// Where a new chapter goes when its place is gone: after the last chapter,
// or before the pages at the back.
fn story_end(meta: &Value) -> usize {
    let all = neo::chapters(meta);
    let back = ["Epilogue", "Acknowledgments", "About the Author"];
    let last = all.iter().rposition(|h| h.kind == "Chapter");
    let last = last.or_else(|| all.iter().rposition(|h| !back.contains(&h.kind)));
    last.map_or(0, |i| i + 1)
}
// NEO 1 kept two kinds as places in the order. Later they would be wrong.
fn settle_roles(meta: &mut Value) {
    for (role, kind) in [("prologue", "Prologue"), ("epilogue", "Epilogue")] {
        if let Some(first) = meta[role].as_str().map(str::to_owned)
            && neo::chapters(meta)
                .iter()
                .any(|h| h.id == first && h.kind == kind)
        {
            set(meta, "chapterKinds", &first, Some(role));
        }
    }
}
fn apply(meta: &mut Value, edit: &ListEdit) -> io::Result<()> {
    let (id, after) = match edit {
        ListEdit::Title { id, title } => {
            let title = Some(&title[..]).filter(|title| !title.trim().is_empty());
            set(meta, "chapterTitles", id, title);
            return Ok(());
        }
        ListEdit::Kind { id, kind } => {
            settle_roles(meta);
            if let Some(fields) = meta.as_object_mut() {
                fields.shift_remove("prologue");
                fields.shift_remove("epilogue");
            }
            let kind = Some(&kind[..]).filter(|kind| *kind != "chapter");
            set(meta, "chapterKinds", id, kind);
            return Ok(());
        }
        ListEdit::Note { id, text } => {
            let text = Some(&text[..]).filter(|text| !text.is_empty());
            set(meta, "chapterNotes", id, text);
            return Ok(());
        }
        ListEdit::Sections { id, list } => {
            if list.is_empty() {
                set(meta, "sectionNotes", id, None);
            } else {
                set(meta, "sectionNotes", id, Some(""));
                meta["sectionNotes"][id] = list.clone().into();
            }
            return Ok(());
        }
        ListEdit::Insert { id, after, .. } | ListEdit::Move { id, after } => (id, Some(after)),
        ListEdit::Remove { id } => (id, None),
    };
    settle_roles(meta);
    let mut order = neo::strings(&meta["chapterOrder"]);
    let known = order.iter().any(|c| c == id);
    if matches!(edit, ListEdit::Move { .. }) && !known {
        return Ok(());
    }
    order.retain(|c| c != id);
    if after.is_none() && order.is_empty() {
        return Err(io::Error::other("A book keeps at least one entry."));
    }
    meta["chapterOrder"] = order.clone().into();
    if let Some(after) = after {
        let at = match after {
            None => 0,
            Some(after) => match order.iter().position(|c| c == after) {
                Some(at) => at + 1,
                None => story_end(meta),
            },
        };
        order.insert(at, id.clone());
        meta["chapterOrder"] = order.into();
    }
    let mut gone = neo::strings(&meta["removedChapters"]);
    gone.retain(|c| c != id);
    match edit {
        ListEdit::Insert { kind, title, .. } => {
            let kind = Some(&kind[..]).filter(|kind| *kind != "chapter");
            set(meta, "chapterKinds", id, kind);
            let title = Some(&title[..]).filter(|title| !title.is_empty());
            set(meta, "chapterTitles", id, title);
        }
        ListEdit::Remove { .. } => {
            set(meta, "chapterKinds", id, None);
            set(meta, "chapterTitles", id, None);
            gone.push(id.clone());
        }
        _ => {}
    }
    if let Some(fields) = meta.as_object_mut() {
        fields.shift_remove("prologue");
        fields.shift_remove("epilogue");
        if gone.is_empty() {
            fields.shift_remove("removedChapters");
        } else {
            let first = gone.len().saturating_sub(400);
            fields.insert("removedChapters".into(), gone[first..].to_vec().into());
        }
    }
    Ok(())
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
