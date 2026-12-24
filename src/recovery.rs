use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

pub fn directory() -> io::Result<PathBuf> {
    location(
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from),
        std::env::var_os("HOME").map(PathBuf::from),
    )
}
fn location(local: Option<PathBuf>, home: Option<PathBuf>) -> io::Result<PathBuf> {
    let home = local
        .or_else(|| home.map(|p| p.join(".local/state")))
        .ok_or_else(|| io::Error::other("No local data directory"))?;
    Ok(home.join("NeoFlash"))
}

pub fn replace(path: &Path, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    let mut temp = NamedTempFile::new_in(path.parent().unwrap())?;
    write(temp.as_file_mut())?;
    temp.as_file().sync_all()?;
    temp.persist(path)?;
    Ok(())
}

pub struct Recovery {
    path: PathBuf,
    // The OS releases the lock even if the process is killed.
    _lock: File,
}

impl Recovery {
    pub fn acquire(dir: &Path) -> io::Result<Self> {
        fs::create_dir_all(dir)?;
        let lock = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(dir.join("session.lock"))?;
        lock.try_lock().map_err(|_| {
            io::Error::other("Recovery is busy. Check for another NeoFlash window.")
        })?;
        Ok(Self {
            path: dir.join("draft.nf"),
            _lock: lock,
        })
    }
    pub fn read(&self) -> io::Result<Option<(String, usize, usize)>> {
        let data = match fs::read_to_string(&self.path) {
            Ok(data) => data,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        let bad = || {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "Incomplete recovery file. Keep draft.nf for manual recovery.",
            )
        };
        let (header, text) = data.split_once('\n').ok_or_else(bad)?;
        let mut fields = header.strip_prefix("NF1 ").ok_or_else(bad)?.split(' ');
        let mut number = || {
            fields
                .next()
                .and_then(|v| v.parse::<usize>().ok())
                .ok_or_else(bad)
        };
        let (line, col, len) = (number()?, number()?, number()?);
        if len != text.len()
            || !text
                .split('\n')
                .nth(line)
                .is_some_and(|s| s.is_char_boundary(col))
        {
            return Err(bad());
        }
        Ok(Some((text.to_owned(), line, col)))
    }
    pub fn write(&self, text: &str, line: usize, col: usize) -> io::Result<()> {
        self.replace(|file| {
            writeln!(file, "NF1 {line} {col} {}", text.len())?;
            file.write_all(text.as_bytes())
        })
    }
    fn replace(&self, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
        replace(&self.path, write)
    }
    pub fn clear(&self) -> io::Result<()> {
        match fs::remove_file(&self.path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        }
    }
}
#[cfg(test)]
#[path = "recovery_tests.rs"]
mod tests;
