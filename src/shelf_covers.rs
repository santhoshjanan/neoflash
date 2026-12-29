// The pictures on the covers: which seed a book has, what still has to be
// painted, and the pictures that are ready.
use super::*;
use iced::widget::image::Handle;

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
    // What a cover is painted from. A file or library that is away has none.
    pub fn seed(&self, item: &Item) -> Option<String> {
        match item {
            Item::File(id) => {
                if self.missing.contains(id) {
                    return None;
                }
                Some(self.library.path(*id)?.to_string_lossy().into_owned())
            }
            Item::Book(id, folder) => {
                let (_, found) = self.copies.iter().find(|(known, _)| known == id)?;
                let mut books = found.as_ref()?.shelves.iter().flat_map(|s| &s.books);
                let book = books.find(|book| book.folder == *folder)?;
                Some(book.cover.clone().unwrap_or_else(|| folder.clone()))
            }
            Item::Gone(_) => None,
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
            .filter_map(|item| self.seed(item))
            .filter(|seed| !self.covers.contains_key(seed))
            .collect();
        let mut wanted = Vec::new();
        for seed in seeds {
            if self.covers.insert(seed.clone(), None).is_none() {
                wanted.push(seed);
            }
        }
        wanted
    }
    // Paints what is wanted, each on a thread of the pool.
    pub fn paint_covers(&mut self) -> Task<Msg> {
        let scale = self.art_scale();
        let (width, height) = self.art_size();
        Task::batch(self.wanted_covers().into_iter().map(|seed| {
            let painted = seed.clone();
            Task::perform(
                async move { crate::covers::paint(&painted, width, height) },
                move |pixels| Msg::Painted(seed.clone(), scale, pixels),
            )
        }))
    }
    pub fn keep_cover(&mut self, seed: String, scale: f32, pixels: Vec<u8>) {
        // Painted before the screen's scale changed.
        if scale != self.art_scale() {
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
