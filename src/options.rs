// What can be set for the writer's own library. Only what works is shown.
use super::*;
use iced::widget::text::Wrapping;
use progress::Unit;
use shelf::{Look, plain};

// What can be on or off, and where its line is among the choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Pages = 4,
    Footnotes = 5,
}
impl Part {
    fn key(self) -> &'static str {
        match self {
            Self::Pages => "notesPages",
            Self::Footnotes => "footnotes",
        }
    }
    fn msg(self, on: bool) -> Msg {
        match self {
            Self::Pages => Msg::NotesPages(on),
            Self::Footnotes => Msg::Footnotes(on),
        }
    }
}

impl App {
    pub fn ask_options(&mut self) {
        self.load_goals();
        self.show_options(self.focus, false);
    }
    // With the focus on what is counted, or on the way that books open.
    fn show_options(&mut self, back: Option<usize>, count: bool) {
        let Some(home) = &self.own_home else {
            return;
        };
        match own::ensure(home) {
            Ok(dir) => {
                let seed = neo::json(&dir, "library.json").unwrap_or_default();
                let architect = seed["writingStyle"] == "plotter";
                self.read_features(&seed);
                self.ask = Some(Ask::Options {
                    architect,
                    failed: None,
                    count: None,
                    part: None,
                    back,
                });
                self.focus = Some(if count {
                    self.count_at(self.unit)
                } else {
                    usize::from(architect)
                });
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
        all.extend([Unit::Words, Unit::Characters].map(|unit| {
            let mark = if unit == self.unit { "• " } else { "" };
            let name = match unit {
                Unit::Words => "Words",
                Unit::Characters => "Characters",
            };
            (format!("{mark}{name}"), Msg::Count(unit))
        }));
        for (part, name) in [
            (Part::Pages, "Chapter notes pages"),
            (Part::Footnotes, "Footnotes"),
        ] {
            let on = *self.part(part);
            let mark = if on { "• " } else { "" };
            all.push((format!("{mark}{name}"), part.msg(!on)));
        }
        if failed {
            let again = match self.ask {
                Some(Ask::Options { count: Some(_), .. }) => Msg::CountSure,
                Some(Ask::Options {
                    part: Some((part, on)),
                    ..
                }) => part.msg(on),
                _ => Msg::WritingStyle(chosen),
            };
            all.push(("Retry".into(), again));
        }
        all.push(("Done".into(), Msg::Stay));
        all
    }
    fn count_at(&self, unit: Unit) -> usize {
        2 + usize::from(unit == Unit::Characters)
    }
    // What a change of the count means here, and nothing that does not apply.
    pub fn count_lines(&self, to: Unit) -> Vec<String> {
        let mut all = Vec::new();
        let (old, new) = (self.unit.name(2), to.name(2));
        let mut goal = |name: &str, goal: u64| {
            if goal > 0 {
                let goal = goals::figure(goal);
                all.push(format!(
                    "Your {name} goal stays {goal}, now counted in {new}."
                ));
            }
        };
        goal("daily", self.daily_goal);
        let Some(open) = self.goal_book() else {
            return all;
        };
        goal("book", open.goal());
        if self.has_past() {
            all.push(format!(
                "Past days keep the numbers they have, counted in {old}."
            ));
        }
        if open.tally.sprint.is_some() {
            all.push("Your running sprint ends.".into());
        }
        let today = self.today();
        if today > 0 {
            let then = progress::convert(today as i64, self.words(), self.words_in(to));
            let then = chart::amount(then as u64, to);
            let verb = if today == 1 { "becomes" } else { "become" };
            let today = chart::amount(today as u64, self.unit);
            all.insert(0, format!("Today’s {today} {verb} {then}."));
        }
        if !all.is_empty() {
            let story = "Your story is recounted now. The writing does not change.";
            all.insert(0, story.into());
        }
        all
    }
    // Asks first when there is something to know.
    pub fn ask_count(&mut self, to: Unit) {
        let Some(Ask::Options {
            count,
            failed,
            back,
            ..
        }) = &mut self.ask
        else {
            return;
        };
        if to == self.unit {
            if count.take().is_some() {
                *failed = None;
            }
            return;
        }
        let back = *back;
        if self.count_lines(to).is_empty() {
            self.set_count(to, back);
        } else {
            self.ask = Some(Ask::Count { to, back });
            self.focus = Some(0);
        }
    }
    // Cancel goes back to Options, where it was.
    pub fn keep_count(&mut self, to: Unit, back: Option<usize>) {
        self.show_options(back, true);
        if matches!(self.ask, Some(Ask::Options { .. })) {
            self.focus = Some(self.count_at(to));
        }
    }
    pub fn change_count(&mut self) {
        if let Some(
            Ask::Count { to, back }
            | Ask::Options {
                count: Some(to),
                back,
                ..
            },
        ) = self.ask
        {
            self.set_count(to, back);
        }
    }
    // Saved first. When that fails, everything stays as it was.
    fn set_count(&mut self, to: Unit, back: Option<usize>) {
        let saved = self.write_setting(&["countUnit"], to.key().into());
        if saved.is_ok() {
            self.recount(to);
            self.keep_recount();
        }
        self.show_options(back, true);
        if let Some(Ask::Options { count, failed, .. }) = &mut self.ask {
            *count = saved.is_err().then_some(to);
            *failed = saved.err();
        }
    }
    fn part(&self, part: Part) -> &bool {
        match part {
            Part::Pages => &self.chapter_notes,
            Part::Footnotes => &self.footnotes,
        }
    }
    fn read_features(&mut self, seed: &serde_json::Value) {
        let on = |part: Part| seed["features"][part.key()] == true;
        (self.chapter_notes, self.footnotes) = (on(Part::Pages), on(Part::Footnotes));
    }
    // What NeoFlash's own library says about them, for every book.
    pub fn load_features(&mut self) {
        let home = self.own_home.as_ref();
        let seed = home.and_then(|home| neo::json(&home.join(own::FOLDER), "library.json"));
        if let Some(seed) = seed {
            self.read_features(&seed);
        }
    }
    // Saved first too. No book is touched, so no notes are hidden or lost.
    pub fn set_part(&mut self, which: Part, on: bool) {
        if !matches!(self.ask, Some(Ask::Options { .. })) {
            return;
        }
        let saved = self.write_setting(&["features", which.key()], on.into());
        if saved.is_ok() {
            match which {
                Part::Pages => self.chapter_notes = on,
                Part::Footnotes => self.footnotes = on,
            }
        }
        self.focus = Some(which as usize);
        if let Some(Ask::Options {
            count,
            part,
            failed,
            ..
        }) = &mut self.ask
        {
            (*count, *part) = (None, saved.is_err().then_some((which, on)));
            *failed = saved.err();
        }
    }
    // Everything beside this one setting stays as it is.
    fn write_setting(&self, path: &[&str], value: serde_json::Value) -> Result<(), String> {
        let home = self.own_home.as_ref();
        let dir = own::ensure(home.ok_or("NeoFlash has no folder on this computer.")?)?;
        let write = || {
            let mut seed = own::read(&dir)?;
            let mut at = &mut seed;
            for key in path {
                if !at.is_object() && !at.is_null() {
                    return Err(io::Error::other("The library’s list could not be read."));
                }
                at = &mut at[*key];
            }
            *at = value;
            own::write(&dir, &seed)
        };
        write().map_err(|error: io::Error| error.to_string())
    }
    pub fn options_view<'a>(&self, failed: Option<&str>, look: Look) -> Vec<Element<'a, Msg>> {
        let line = |words: String| text(words).size(15).wrapping(Wrapping::WordOrGlyph);
        let choices = self.choices();
        let pair = |from: usize| {
            let both = choices.iter().enumerate().skip(from).take(2);
            let both = both.map(|(at, (label, msg))| {
                plain(label.clone(), msg.clone(), self.focus == Some(at), look)
            });
            Element::from(row(both).spacing(10))
        };
        let mut all = vec![
            line("New books open to".into()).into(),
            pair(0),
            line("Count".into()).into(),
            pair(2),
            space().height(2).into(),
        ];
        for (part, about) in [
            (
                Part::Pages,
                "A notes page for each chapter, beside the book’s own.",
            ),
            (Part::Footnotes, "Numbered notes at the foot of the page."),
        ] {
            let (label, msg) = choices[part as usize].clone();
            let focused = self.focus == Some(part as usize);
            all.push(plain(label, msg, focused, look));
            all.push(line(about.into()).size(13).into());
        }
        all.extend(failed.map(|why| line(format!("Options not saved · {why}")).into()));
        all
    }
    // Saved at once. Only this setting changes, and no book is touched.
    pub fn set_writing_style(&mut self, wanted: bool) {
        let way = if wanted { "plotter" } else { "pantser" };
        if !matches!(self.ask, Some(Ask::Options { .. })) {
            return;
        }
        let saved = self.write_setting(&["writingStyle"], way.into());
        if let Some(Ask::Options {
            architect,
            failed,
            count,
            part,
            ..
        }) = &mut self.ask
        {
            (*architect, *failed) = (wanted, saved.err());
            (*count, *part) = (None, None);
        }
    }
}
#[cfg(test)]
#[path = "options_tests.rs"]
mod tests;
