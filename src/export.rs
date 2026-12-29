// Export from the File menu. The page is saved, the system asks for a name, and the
// book's files are read. The rest is done away from the window, which stays free.
use super::*;
use crate::{manuscript::Source, typography::is_indic, word::Paper};
use std::{fs, io::Write};

// The folder of the last export, kept on this computer.
const LAST: &str = "export.cfg";
// A longer name is more than some folders can hold.
const LONGEST: usize = 80;
const INSIDE: &str = "That folder is inside a library. Choose another folder.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Epub,
    Word,
}
impl Kind {
    fn ending(self) -> &'static str {
        match self {
            Self::Epub => "epub",
            Self::Word => "docx",
        }
    }
    // What the system window is called, and what it calls the file.
    fn window(self) -> (&'static str, &'static str) {
        match self {
            Self::Epub => ("Export as EPUB", "EPUB book"),
            Self::Word => ("Export as Word", "Word document"),
        }
    }
}
// One export, with everything it needs.
pub struct Job {
    pub kind: Kind,
    source: Source,
    target: PathBuf,
    uuid: String,
    modified: String,
    font: &'static str,
    indic: &'static str,
    paper: Paper,
}
fn not(why: impl std::fmt::Display) -> String {
    format!("Not exported \u{b7} {why}")
}
fn file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}
impl Job {
    pub fn run(self) -> Result<PathBuf, String> {
        self.run_with(&mut |_| Ok(()))
    }
    // Tests stop it before each step.
    fn run_with(self, step: &mut dyn FnMut(&str) -> io::Result<()>) -> Result<PathBuf, String> {
        let book = self.source.manuscript(self.uuid);
        let data = match self.kind {
            Kind::Epub => epub::pack(&book, &self.modified),
            Kind::Word => word::pack(&book, self.font, self.indic, self.paper),
        };
        let data = data.map_err(not)?;
        let target = self.target;
        let mut written = false;
        let done = step("make").and_then(|()| {
            recovery::replace(&target, |file| {
                let (first, rest) = data.split_at(data.len() / 2);
                file.write_all(first)?;
                step("write")?;
                file.write_all(rest)?;
                step("replace")?;
                written = true;
                Ok(())
            })
        });
        let Err(error) = done else {
            return Ok(target);
        };
        // Word holds its file, and Windows then refuses to put another in its place.
        let held = error.kind() == io::ErrorKind::PermissionDenied
            || cfg!(windows) && error.raw_os_error() == Some(32);
        Err(not(if written && held && target.is_file() {
            let name = file_name(&target);
            format!("Close {name} in the other program and try again.")
        } else if held {
            "NeoFlash cannot write in this folder. Choose another folder.".into()
        } else {
            error.to_string()
        }))
    }
}
// A file name from the title: letters of every script and digits, with - for spaces.
pub fn name(title: &str) -> String {
    let kept: String = title
        .chars()
        .filter(|c| {
            // Marks and joiners are part of how a word is written.
            c.is_alphanumeric()
                || is_indic(*c)
                || matches!(
                    *c,
                    '\u{200c}' | '\u{200d}' | '\u{300}'..='\u{36f}' | '_' | '-'
                )
                || c.is_whitespace()
        })
        .collect();
    let words = kept.split(|c: char| c.is_whitespace() || c == '-');
    let words: Vec<_> = words
        .filter(|word| word.chars().any(|c| c.is_alphanumeric()))
        .collect();
    let name: String = words.join("-").chars().take(LONGEST).collect();
    match name.trim_end_matches('-') {
        "" => "Untitled".into(),
        name => name.into(),
    }
}
// The rest of the work, in a thread of its own.
async fn away(job: Job) -> Result<PathBuf, String> {
    let (send, recv) = iced::futures::channel::oneshot::channel();
    std::thread::spawn(move || {
        let _ = send.send(job.run());
    });
    recv.await
        .unwrap_or_else(|_| Err(not("The export stopped unexpectedly.")))
}
// Whether a file there would be among the books of a library.
fn in_library(target: &Path, known: &[PathBuf]) -> bool {
    let parent = target.parent().unwrap_or(Path::new("."));
    let real = |dir: &Path| fs::canonicalize(dir).unwrap_or_else(|_| dir.to_owned());
    let parent = real(parent);
    let marked = |dir: &Path| dir.join("library.json").exists() || dir.join("book.json").exists();
    parent.ancestors().any(marked) || known.iter().any(|dir| parent.starts_with(real(dir)))
}
impl App {
    pub fn may_export(&self) -> bool {
        self.screen == Screen::Page && self.book.is_some() && !self.exporting
    }
    // Where the window opens: where the last export went, or NeoFlash's own folder.
    fn export_folder(&self) -> PathBuf {
        let kept = self.settings_dir.as_ref();
        let kept = kept.and_then(|dir| fs::read_to_string(dir.join(LAST)).ok());
        if let Some(last) = kept.map(PathBuf::from).filter(|dir| dir.is_dir()) {
            return last;
        }
        match &self.own_home {
            // Windows may refuse a folder that cannot be made; the window still opens.
            Some(home) if fs::create_dir_all(home).is_ok() => home.clone(),
            _ => PathBuf::new(),
        }
    }
    fn libraries(&self) -> Vec<PathBuf> {
        let open = self.book.as_ref();
        let current = open.map(|open| open.dir.clone());
        let copies = self.library.copies().map(|(_, dir)| dir.to_owned());
        let own = self.own_home.as_ref().map(|home| home.join(own::FOLDER));
        copies.chain(current).chain(own).collect()
    }
    // Saves the page, asks for a name and reads the book. Nothing is written to the
    // file yet.
    pub fn begin_export(
        &mut self,
        kind: Kind,
        choose: impl FnOnce(&Path, &str) -> Option<PathBuf>,
    ) -> Option<Job> {
        if !self.may_export() || self.dirty && !self.save_book() {
            return None;
        }
        self.refused = None;
        let ending = kind.ending();
        let title = &self.book.as_ref()?.book.title;
        let asked = format!("{}.{ending}", name(title));
        let mut target = choose(&self.export_folder(), &asked)?;
        let right = target.extension();
        if !right.is_some_and(|known| known.eq_ignore_ascii_case(ending)) {
            let name = format!("{}.{ending}", file_name(&target));
            target.set_file_name(&name);
            // The window asked about another name, so this one is not replaced.
            if target.exists() {
                self.refused = Some(not(format!(
                    "{name} is already there. Choose it in the window to replace it."
                )));
                return None;
            }
        }
        if in_library(&target, &self.libraries()) {
            self.refused = Some(not(INSIDE));
            return None;
        }
        let open = self.book.as_mut()?;
        // Only an EPUB names the book by a number, which is kept in the book's list.
        let uuid = match kind {
            Kind::Epub => open.book.keep_uuid(),
            Kind::Word => String::new(),
        };
        let source = match open.book.source() {
            Ok(source) => source,
            Err(why) => {
                self.refused = Some(not(why));
                return None;
            }
        };
        let time = snapshots::iso((self.moment)());
        self.exporting = true;
        Some(Job {
            kind,
            source,
            target,
            uuid,
            modified: format!("{}Z", &time[..19]),
            font: self.font,
            indic: self.indic,
            paper: Paper::here(),
        })
    }
    pub fn export(&mut self, kind: Kind) -> Task<Msg> {
        let (words, ending) = (kind.window(), kind.ending());
        self.export_to(kind, |dir, name| dialog::save_as(words, ending, dir, name))
    }
    // Makes the file in another thread, so that the page can be written on.
    fn export_to(
        &mut self,
        kind: Kind,
        choose: impl FnOnce(&Path, &str) -> Option<PathBuf>,
    ) -> Task<Msg> {
        let job = self.begin_export(kind, choose);
        let Some(job) = job else {
            return self.settle();
        };
        let made = Task::perform(away(job), Msg::Exported);
        Task::batch([made, self.settle()])
    }
    pub fn finish_export(&mut self, result: &Result<PathBuf, String>) {
        self.exporting = false;
        match result {
            Ok(file) => {
                if let (Some(dir), Some(folder)) = (&self.settings_dir, file.parent()) {
                    let folder = folder.to_string_lossy().into_owned();
                    // A folder that is not remembered is only asked for again.
                    let _ =
                        recovery::replace(&dir.join(LAST), |to| to.write_all(folder.as_bytes()));
                }
                self.say(format!("Exported \u{b7} {}", file_name(file)));
            }
            // The reason stays on the page until the next change.
            Err(why) if self.screen == Screen::Page => self.refused = Some(why.clone()),
            Err(why) => self.say(why.clone()),
        }
    }
}
#[cfg(test)]
#[path = "export_tests.rs"]
mod tests;
