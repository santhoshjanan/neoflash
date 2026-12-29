// The pictures on the covers: which seed a book has, what still has to be
// painted, and the pictures that are ready.
use super::*;
use iced::futures::channel::mpsc::{UnboundedReceiver, unbounded};
use iced::widget::image::Handle;
use std::{
    sync::{Arc, Mutex},
    thread,
};

// The size of a picture inside its tile, before the screen's scale.
pub const ART: (f32, f32) = (142., 204.);
// How dark the plate behind words on a picture is.
pub const PLATE: f32 = 0.65;

impl App {
    fn art_scale(&self) -> f32 {
        if self.scale > 0. { self.scale } else { 1. }
    }
    // The picture's size in the screen's own pixels.
    pub fn art_size(&self) -> (u32, u32) {
        let scale = self.art_scale();
        (
            (ART.0 * scale).round() as u32,
            (ART.1 * scale).round() as u32,
        )
    }
    // What the cover shows: the writer's picture, or the seed to paint from.
    // A picture's key starts with NUL, which no seed can.
    pub fn art_key(&self, item: &Item) -> Option<String> {
        if let Item::Book(id, folder) = item
            && let Some(name) = self
                .entry(*id, folder)
                .and_then(|book| book.picture.as_ref())
        {
            let file = self.library.path(*id)?.join(folder).join(name);
            let key = format!("\0{}", file.display());
            if !self.broken.contains(&key) {
                return Some(key);
            }
        }
        self.seed(item)
    }
    fn entry(&self, id: BookId, folder: &str) -> Option<&crate::neo::Entry> {
        let (_, found) = self.copies.iter().find(|(known, _)| *known == id)?;
        let mut books = found.as_ref()?.shelves.iter().flat_map(|s| &s.books);
        books.find(|book| book.folder == folder)
    }
    // What a cover is painted from. A file or library that is away has none.
    pub fn seed(&self, item: &Item) -> Option<String> {
        match item {
            Item::File(id) => {
                if self.missing.contains(id) {
                    return None;
                }
                let path = self.library.path(*id)?;
                let chosen = self.shelved.covers.iter().find(|(known, _)| known == path);
                Some(chosen.map_or_else(
                    || path.to_string_lossy().into_owned(),
                    |(_, seed)| seed.clone(),
                ))
            }
            Item::Book(id, folder) => {
                let book = self.entry(*id, folder)?;
                Some(book.cover.clone().unwrap_or_else(|| folder.clone()))
            }
            Item::Gone(_) => None,
        }
    }
    // Gives the book in the question the next cover.
    pub fn new_cover(&mut self) {
        let Some(Ask::Actions { item, .. }) = &self.ask else {
            return;
        };
        let item = item.clone();
        if let Err(why) = self.write_cover(&item) {
            self.ask = Some(Ask::Actions {
                item,
                moving: false,
                failed: Some(format!("Cover not changed. {why}")),
            });
            self.focus = Some(0);
            return;
        }
        self.enter_shelf();
        self.focus_item(&item);
    }
    // One file is written: the book's list, or NeoFlash's note of text files.
    fn write_cover(&self, item: &Item) -> Result<(), String> {
        if let Some(why) = self.cannot_move(item) {
            return Err(why);
        }
        let gone = || "The book was not found.".to_string();
        let seed = crate::covers::next_seed(&self.seed(item).ok_or_else(gone)?);
        let said = |error: std::io::Error| error.to_string();
        match item {
            Item::File(id) => {
                let dir = self.settings_dir.as_deref().ok_or_else(gone)?;
                let file = self.library.path(*id).ok_or_else(gone)?;
                let mut kept = shelves::load(dir).map_err(said)?;
                kept.cover(file, &seed);
                shelves::save(dir, &kept).map_err(said)
            }
            Item::Book(id, folder) => {
                let dir = self.library.path(*id).ok_or_else(gone)?;
                crate::own::set_cover(dir, folder, &seed).map_err(said)
            }
            Item::Gone(_) => Err(gone()),
        }
    }
    // After Locate…, the shelf and the cover go to the file's new place.
    pub fn follow_file(&mut self, old: &Path, new: &Path) {
        let Some(dir) = self.settings_dir.as_deref() else {
            return;
        };
        // A damaged note is left alone, and the shelf says that it is.
        let Ok(mut kept) = shelves::load(dir) else {
            return;
        };
        kept.relink(old, new);
        if let Err(error) = shelves::save(dir, &kept) {
            self.said = Some(format!("The file’s shelf and cover were not kept. {error}"));
        }
    }
    // The name on a cover, where the book has one.
    pub fn author(&self, item: &Item) -> String {
        let Item::Book(id, folder) = item else {
            return String::new();
        };
        let found = self.copies.iter().filter(|(known, _)| known == id);
        let shelves = found.flat_map(|(_, found)| found).flat_map(|f| &f.shelves);
        let mut books = shelves.flat_map(|shelf| &shelf.books);
        let book = books.find(|book| book.folder == *folder);
        book.map(|book| book.author.clone()).unwrap_or_default()
    }
    // The pictures that the Bookshelf shows and does not have yet. Each is
    // asked for only once.
    pub fn wanted_covers(&mut self) -> Vec<String> {
        if self.screen != Screen::Shelf {
            return Vec::new();
        }
        let shelves = self.combined();
        let seeds: Vec<_> = shelves
            .iter()
            .flat_map(|shelf| &shelf.items)
            .filter_map(|item| self.art_key(item))
            .filter(|key| !self.covers.contains_key(key))
            .collect();
        let mut wanted = Vec::new();
        for seed in seeds {
            if self.covers.insert(seed.clone(), None).is_none() {
                wanted.push(seed);
            }
        }
        wanted
    }
    // Paints or reads what is wanted, away from the typing thread.
    pub fn paint_covers(&mut self) -> Task<Msg> {
        let wanted = self.wanted_covers();
        if wanted.is_empty() {
            return Task::none();
        }
        let scale = self.art_scale();
        let (width, height) = self.art_size();
        Task::run(make(wanted, width, height), move |(key, pixels)| {
            Msg::Painted(key, scale, pixels)
        })
    }
    pub fn keep_cover(&mut self, seed: String, scale: f32, pixels: Vec<u8>) {
        // Painted before the screen's scale changed.
        if scale != self.art_scale() {
            return;
        }
        // The painted cover is asked for in its place.
        if pixels.is_empty() {
            self.covers.remove(&seed);
            self.broken.insert(seed);
            return;
        }
        let (width, height) = self.art_size();
        self.covers
            .insert(seed, Some(Handle::from_rgba(width, height, pixels)));
    }
    pub fn rescale(&mut self, scale: f32) {
        if scale > 0. && scale != self.art_scale() {
            self.scale = scale;
            self.covers.clear();
        }
    }
}

// A few threads take the pictures in turn. The interface library would make
// them all on one. More threads would hold more large photos at once.
pub fn make(wanted: Vec<String>, width: u32, height: u32) -> UnboundedReceiver<(String, Vec<u8>)> {
    let (send, made) = unbounded();
    let workers = thread::available_parallelism().map_or(1, |n| n.get().min(4));
    let wanted = Arc::new(Mutex::new(wanted.into_iter()));
    for _ in 0..workers {
        let (wanted, send) = (Arc::clone(&wanted), send.clone());
        thread::spawn(move || {
            loop {
                let next = wanted.lock().ok().and_then(|mut all| all.next());
                let Some(key) = next else { break };
                let pixels = match key.strip_prefix('\0') {
                    // No pixels say that it could not be read.
                    Some(file) => {
                        crate::pictures::read(Path::new(file), width, height).unwrap_or_default()
                    }
                    None => crate::covers::paint(&key, width, height),
                };
                if send.unbounded_send((key, pixels)).is_err() {
                    break;
                }
            }
        });
    }
    made
}
