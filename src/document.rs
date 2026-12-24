use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

#[derive(Default)]
pub struct Document {
    pub path: Option<PathBuf>,
    pub text: String,
    original: String,
}

pub fn canonical(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn require_plain_text(path: &Path) -> io::Result<()> {
    if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("txt"))
    {
        Ok(())
    } else {
        Err(io::Error::other(
            "This prototype only opens and saves .txt drafts.",
        ))
    }
}

impl Document {
    pub fn open(path: &Path) -> io::Result<Self> {
        require_plain_text(path)?;
        let original = fs::read_to_string(path)?;
        if original.contains('\0') {
            return Err(io::Error::other("Expected a UTF-8 text file"));
        }
        let text = canonical(original.strip_prefix('\u{feff}').unwrap_or(&original));
        Ok(Self {
            path: Some(path.into()),
            text,
            original,
        })
    }

    pub fn save(&mut self, path: &Path, text: &str) -> io::Result<()> {
        require_plain_text(path)?;
        let same = self.path.as_deref() == Some(path);
        let mut encoded = if self.original.contains("\r\n") {
            text.replace('\n', "\r\n")
        } else {
            text.to_owned()
        };
        if self.original.starts_with('\u{feff}') {
            encoded.insert(0, '\u{feff}')
        }
        let mut temp = NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
        temp.write_all(encoded.as_bytes())?;
        temp.as_file().sync_all()?;
        if same {
            if path.is_symlink() || fs::read_to_string(path)? != self.original {
                return Err(io::Error::other(
                    "File changed on disk. Use Save As to keep both versions.",
                ));
            }
            temp.persist(path)?;
        } else {
            temp.persist_noclobber(path)?;
        }
        self.original = encoded;
        self.path = Some(path.into());
        self.text = text.into();
        Ok(())
    }
}
#[cfg(test)]
#[path = "document_tests.rs"]
mod tests;
