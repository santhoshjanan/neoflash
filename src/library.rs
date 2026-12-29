use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

const LIST: &str = "bookshelf";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BookId(u64);
impl BookId {
    // A steady pick, so a book keeps its cover colour.
    pub fn shade(self, colours: usize) -> usize {
        self.0 as usize % colours
    }
}

// Links to the writer's text files and to working copies of NEO libraries.
// The files themselves are never touched here.
#[derive(Default)]
pub struct Library {
    books: Vec<(BookId, PathBuf)>,
    copies: Vec<(BookId, PathBuf)>,
    next: u64,
    seen: Option<String>,
}

fn same_file(a: &Path, b: &Path) -> bool {
    a == b || matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(a), Ok(b)) if a == b)
}

impl Library {
    fn all(&self) -> impl Iterator<Item = (BookId, &Path)> {
        self.books().chain(self.copies())
    }
    fn find(&self, path: &Path) -> Option<BookId> {
        self.all()
            .find(|(_, known)| same_file(known, path))
            .map(|(id, _)| id)
    }
    pub fn register(&mut self, path: &Path) -> io::Result<BookId> {
        let path = std::path::absolute(path)?;
        if let Some(id) = self.find(&path) {
            return Ok(id);
        }
        let id = self.new_id();
        self.books.push((id, path));
        Ok(id)
    }
    pub fn add_copy(&mut self, dir: &Path) -> io::Result<BookId> {
        let dir = std::path::absolute(dir)?;
        if let Some(id) = self.find(&dir) {
            return Ok(id);
        }
        let id = self.new_id();
        self.copies.push((id, dir));
        Ok(id)
    }
    fn new_id(&mut self) -> BookId {
        self.next += 1;
        BookId(self.next - 1)
    }
    pub fn path(&self, id: BookId) -> Option<&Path> {
        self.all()
            .find(|(known, _)| *known == id)
            .map(|(_, path)| path)
    }
    pub fn books(&self) -> impl Iterator<Item = (BookId, &Path)> {
        self.books.iter().map(|(id, path)| (*id, path.as_path()))
    }
    pub fn copies(&self) -> impl Iterator<Item = (BookId, &Path)> {
        self.copies.iter().map(|(id, path)| (*id, path.as_path()))
    }
    pub fn is_copy(&self, id: BookId) -> bool {
        self.copies.iter().any(|(known, _)| *known == id)
    }
    pub fn remove(&mut self, id: BookId) {
        self.books.retain(|(known, _)| *known != id);
        self.copies.retain(|(known, _)| *known != id);
    }
    pub fn rebind(&mut self, id: BookId, path: &Path) -> io::Result<()> {
        let path = std::path::absolute(path)?;
        if self.find(&path).is_some_and(|other| other != id) {
            return Err(io::Error::other(
                "That is already on your Bookshelf. Nothing was changed.",
            ));
        }
        if let Some(book) = self
            .books
            .iter_mut()
            .chain(&mut self.copies)
            .find(|(known, _)| *known == id)
        {
            book.1 = path;
        }
        Ok(())
    }
    pub fn title(&self, id: BookId) -> String {
        let name = if self.is_copy(id) {
            Path::file_name
        } else {
            Path::file_stem
        };
        self.path(id)
            .and_then(name)
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    }
    // The nearest folder, or as many as it takes to tell same-titled books apart.
    pub fn place(&self, id: BookId) -> String {
        let folder = |path: &Path, depth: usize| -> PathBuf {
            let parent = path.parent().unwrap_or(path);
            let parts: Vec<_> = parent.components().collect();
            parts[parts.len().saturating_sub(depth)..].iter().collect()
        };
        let Some(path) = self.path(id) else {
            return String::new();
        };
        let title = self.title(id);
        let twins: Vec<_> = self
            .books()
            .filter(|(other, _)| *other != id && self.title(*other) == title)
            .map(|(_, path)| path)
            .collect();
        let most = path.components().count();
        let depth = (1..most)
            .find(|&n| twins.iter().all(|twin| folder(twin, n) != folder(path, n)))
            .unwrap_or(most);
        folder(path, depth).to_string_lossy().into_owned()
    }
    pub fn load(dir: &Path) -> io::Result<Self> {
        match read(dir)? {
            Some(data) => Self::decode(data),
            None => Ok(Self::default()),
        }
    }
    // Writes only over the list this window last read or wrote.
    pub fn store(&mut self, dir: &Path) -> io::Result<()> {
        if read(dir)? != self.seen {
            return Err(io::Error::other("The Bookshelf list changed on disk."));
        }
        let data = self.encode();
        crate::recovery::replace(&dir.join(LIST), |file| file.write_all(data.as_bytes()))?;
        self.seen = Some(data);
        Ok(())
    }
    // Takes in a list that changed on disk before saving. A damaged one stays as it is.
    pub fn retry(&mut self, dir: &Path) -> io::Result<()> {
        if read(dir)? != self.seen {
            let mut merged = Self::load(dir)?;
            for (_, path) in self.books() {
                merged.register(path)?;
            }
            for (_, path) in self.copies() {
                merged.add_copy(path)?;
            }
            *self = merged;
        }
        self.store(dir)
    }
    fn encode(&self) -> String {
        // Without copies the list stays readable by NeoFlash 0.5.
        let mut data = if self.copies.is_empty() {
            format!("NFB1 {} {}\n", self.next, self.books.len())
        } else {
            let (books, copies) = (self.books.len(), self.copies.len());
            format!("NFB2 {} {books} {copies}\n", self.next)
        };
        for (BookId(id), path) in self.all() {
            data += &format!("{id} {}\n", escape(path));
        }
        data
    }
    fn decode(data: String) -> io::Result<Self> {
        let books = parse(&data).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "The Bookshelf list is damaged and was left unchanged.",
            )
        })?;
        Ok(Self {
            seen: Some(data),
            ..books
        })
    }
}

fn read(dir: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(dir.join(LIST)) {
        Ok(data) => Ok(Some(data)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}
fn parse(data: &str) -> Option<Library> {
    let mut lines = data.strip_suffix('\n')?.split('\n');
    let header: Vec<_> = lines.next()?.split(' ').collect();
    let (next, count, copies) = match header[..] {
        ["NFB1", next, books] => (next, books, "0"),
        ["NFB2", next, books, copies] => (next, books, copies),
        _ => return None,
    };
    let next: u64 = next.parse().ok()?;
    let (count, copies): (usize, usize) = (count.parse().ok()?, copies.parse().ok()?);
    let mut books: Vec<(BookId, PathBuf)> = Vec::new();
    for line in lines {
        let (id, path) = line.split_once(' ')?;
        let (id, path) = (id.parse().ok()?, unescape(path)?);
        if id >= next || !path.is_absolute() || books.iter().any(|(known, _)| known.0 == id) {
            return None;
        }
        books.push((BookId(id), path));
    }
    if count.checked_add(copies) != Some(books.len()) {
        return None;
    }
    let copies = books.split_off(count);
    Some(Library {
        books,
        copies,
        next,
        seen: None,
    })
}

// Readable text, with % and four hex digits for anything a line of UTF-8 cannot hold.
fn plain(c: char) -> bool {
    c != '%' && !c.is_control()
}
#[cfg(windows)]
pub fn escape(path: &Path) -> String {
    use std::os::windows::ffi::OsStrExt;
    let mut out = String::new();
    for unit in char::decode_utf16(path.as_os_str().encode_wide()) {
        match unit {
            Ok(c) if plain(c) => out.push(c),
            Ok(c) => out += &format!("%{:04X}", u32::from(c)),
            Err(lone) => out += &format!("%{:04X}", lone.unpaired_surrogate()),
        }
    }
    out
}
#[cfg(not(windows))]
pub fn escape(path: &Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    let mut out = String::new();
    for chunk in path.as_os_str().as_bytes().utf8_chunks() {
        for c in chunk.valid().chars() {
            if plain(c) {
                out.push(c);
            } else {
                for byte in c.to_string().bytes() {
                    out += &format!("%{byte:04X}");
                }
            }
        }
        for byte in chunk.invalid() {
            out += &format!("%{byte:04X}");
        }
    }
    out
}
pub fn unescape(text: &str) -> Option<PathBuf> {
    let mut parts = text.split('%');
    let mut units = Units::default();
    units.text(parts.next()?);
    for part in parts {
        let (code, rest) = part.split_at_checked(4)?;
        if !code.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        units.code(u16::from_str_radix(code, 16).ok()?)?;
        units.text(rest);
    }
    Some(units.path())
}
#[cfg(windows)]
#[derive(Default)]
struct Units(Vec<u16>);
#[cfg(windows)]
impl Units {
    fn text(&mut self, text: &str) {
        self.0.extend(text.encode_utf16());
    }
    fn code(&mut self, code: u16) -> Option<()> {
        self.0.push(code);
        Some(())
    }
    fn path(self) -> PathBuf {
        use std::os::windows::ffi::OsStringExt;
        std::ffi::OsString::from_wide(&self.0).into()
    }
}
#[cfg(not(windows))]
#[derive(Default)]
struct Units(Vec<u8>);
#[cfg(not(windows))]
impl Units {
    fn text(&mut self, text: &str) {
        self.0.extend(text.bytes());
    }
    fn code(&mut self, code: u16) -> Option<()> {
        self.0.push(code.try_into().ok()?);
        Some(())
    }
    fn path(self) -> PathBuf {
        use std::os::unix::ffi::OsStringExt;
        std::ffi::OsString::from_vec(self.0).into()
    }
}
#[cfg(test)]
#[path = "library_tests.rs"]
mod tests;
