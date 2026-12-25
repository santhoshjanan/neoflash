// What can be set for the writer's own library. Only what works is shown.
use super::*;
use iced::widget::text::Wrapping;
use progress::Unit;
use shelf::{Look, plain};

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
                self.ask = Some(Ask::Options {
                    architect,
                    failed: None,
                    count: None,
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
        if failed {
            let count = matches!(self.ask, Some(Ask::Options { count: Some(_), .. }));
            let again = if count {
                Msg::CountSure
            } else {
                Msg::WritingStyle(chosen)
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
        let saved = self.write_setting("countUnit", to.key());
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
    fn write_setting(&self, key: &str, value: &str) -> Result<(), String> {
        let home = self.own_home.as_ref();
        let dir = own::ensure(home.ok_or("NeoFlash has no folder on this computer.")?)?;
        let write = || {
            let mut seed = own::read(&dir)?;
            seed[key] = value.into();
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
        ];
        all.extend(failed.map(|why| line(format!("Options not saved · {why}")).into()));
        all
    }
    // Saved at once. Only this setting changes, and no book is touched.
    pub fn set_writing_style(&mut self, wanted: bool) {
        let way = if wanted { "plotter" } else { "pantser" };
        if !matches!(self.ask, Some(Ask::Options { .. })) {
            return;
        }
        let saved = self.write_setting("writingStyle", way);
        if let Some(Ask::Options {
            architect,
            failed,
            count,
            ..
        }) = &mut self.ask
        {
            (*architect, *failed, *count) = (wanted, saved.err(), None);
        }
    }
}
#[cfg(test)]
#[path = "options_tests.rs"]
mod tests;
