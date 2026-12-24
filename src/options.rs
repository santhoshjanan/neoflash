// What can be set for the writer's own library. Only what works is shown.
use super::*;

impl App {
    pub fn ask_options(&mut self) {
        let Some(home) = &self.own_home else {
            return;
        };
        match own::ensure(home) {
            Ok(dir) => {
                let seed = neo::json(&dir, "library.json").unwrap_or_default();
                let architect = seed["writingStyle"] == "plotter";
                self.ask = Some(Ask::Options {
                    architect,
                    failed: None,
                    back: self.focus,
                });
                self.focus = Some(usize::from(architect));
            }
            Err(why) => {
                self.ask = Some(Ask::NotMade(why));
                self.focus = Some(0);
            }
        }
    }
    pub fn options_choices(&self, chosen: bool, failed: bool) -> Vec<(String, Msg)> {
        let way = |label: &str, architect: bool| {
            let mark = if chosen == architect { "• " } else { "" };
            (format!("{mark}{label}"), Msg::WritingStyle(architect))
        };
        let mut all = vec![
            way("Explorer: blank page", false),
            way("Architect: outline first", true),
        ];
        if failed {
            all.push(("Retry".into(), Msg::WritingStyle(chosen)));
        }
        all.push(("Done".into(), Msg::Stay));
        all
    }
    // Saved at once. Only this setting changes, and no book is touched.
    pub fn set_writing_style(&mut self, wanted: bool) {
        let Some(Ask::Options {
            architect, failed, ..
        }) = &mut self.ask
        else {
            return;
        };
        let Some(home) = &self.own_home else {
            return;
        };
        *architect = wanted;
        let saved = own::ensure(home).and_then(|dir| {
            let write = |dir: &Path| {
                let mut seed = own::read(dir)?;
                seed["writingStyle"] = if wanted { "plotter" } else { "pantser" }.into();
                own::write(dir, &seed)
            };
            write(&dir).map_err(|error| error.to_string())
        });
        *failed = saved.err();
    }
}
#[cfg(test)]
#[path = "options_tests.rs"]
mod tests;
