// The first start: who is writing, how they begin, and how the page looks.
use super::*;
use serde_json::{Value, json};

// What was typed and chosen. Kept until it is saved, also when setup is left.
#[derive(Clone, Debug, Default)]
pub struct Answers {
    pub author: String,
    pub pen: String,
    // Architect opens a new book in its outline.
    pub architect: bool,
}

// Writes everything in one go, as NEO does at the end of its first run.
pub fn finish(library: &Path, answers: &Answers) -> Result<(), String> {
    save(library, answers).map_err(|error| error.to_string())
}
fn save(library: &Path, answers: &Answers) -> io::Result<()> {
    let mut seed = own::read(library)?;
    let pen = answers.pen.trim();
    seed["authorName"] = answers.author.trim().into();
    seed["penNames"] = if pen.is_empty() {
        json!([])
    } else {
        json!([pen])
    };
    seed["writingStyle"] = if answers.architect {
        "plotter".into()
    } else {
        "pantser".into()
    };
    seed["firstRunDone"] = Value::Bool(true);
    own::write(library, &seed)
}

impl App {
    // Asks once, when NeoFlash opens for the first time. A recovered draft comes
    // first, and so does a folder that is not a NeoFlash library.
    pub fn welcome(&mut self) {
        let unsaved = self.dirty || self.notes_unsaved();
        let (Some(home), Some(_), false) = (&self.own_home, &self.store, unsaved) else {
            return;
        };
        let dir = home.join(own::FOLDER);
        if std::fs::symlink_metadata(&dir).is_ok() {
            let seed = neo::json(&dir, "library.json").filter(|_| import::is_marked(&dir));
            let Some(seed) = seed.filter(|seed| seed["firstRunDone"] != true) else {
                return;
            };
            self.setup.architect |= seed["writingStyle"] == "plotter";
        }
        self.ask_setup();
    }
    pub fn ask_setup(&mut self) {
        self.ask = Some(Ask::Setup {
            looks: false,
            skipped: false,
            failed: None,
        });
        self.focus = Some(0);
        self.composing = false;
    }
    pub fn setup_choices(&self, looks: bool, skipped: bool, failed: bool) -> Vec<(String, Msg)> {
        let own = |label: &str, msg| (label.to_owned(), msg);
        let chosen = |label: &str, architect: bool| {
            let mark = if self.setup.architect == architect {
                "• "
            } else {
                ""
            };
            (format!("{mark}{label}"), Msg::SetupStyle(architect))
        };
        if !looks {
            let skip = if failed && skipped {
                "Retry"
            } else {
                "Skip setup"
            };
            return vec![
                own("Author name", Msg::Stay),
                own("Pen name", Msg::Stay),
                chosen("Explorer", false),
                chosen("Architect", true),
                own(skip, Msg::SetupSkip),
                own("Continue", Msg::SetupNext),
            ];
        }
        let done = if failed { "Retry" } else { "Start writing" };
        let mut all = self.font_list();
        all.push(own("Back", Msg::SetupBack));
        all.push(own(done, Msg::SetupDone));
        all
    }
    // The second step, or back to the first. Nothing typed is lost.
    pub fn setup_step(&mut self, on: bool) {
        let Some(Ask::Setup { looks, failed, .. }) = &mut self.ask else {
            return;
        };
        (*looks, *failed) = (on, None);
        let last = self.choices().len() - 1;
        self.focus = Some(if on { last } else { 0 });
    }
    pub fn setup_style(&mut self, architect: bool) {
        if matches!(self.ask, Some(Ask::Setup { .. })) {
            self.setup.architect = architect;
        }
    }
    // Saves the answers, then shows the Bookshelf. No book is made yet, as in NEO.
    pub fn finish_setup(&mut self, skip: bool) {
        if !matches!(self.ask, Some(Ask::Setup { .. })) {
            return;
        }
        let Some(home) = &self.own_home else {
            return;
        };
        let answers = if skip {
            Answers::default()
        } else {
            self.setup.clone()
        };
        match own::ensure(home).and_then(|dir| finish(&dir, &answers)) {
            Ok(()) => {
                self.setup = Answers::default();
                self.enter_shelf();
                self.focus_on(|msg| matches!(msg, Msg::New));
            }
            Err(why) => {
                if let Some(Ask::Setup {
                    skipped, failed, ..
                }) = &mut self.ask
                {
                    (*skipped, *failed) = (skip, Some(why));
                }
            }
        }
    }
}
#[cfg(test)]
#[path = "setup_tests.rs"]
mod tests;
