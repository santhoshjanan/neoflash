// Goals: how much to write in a day and in a book, and when a day ends.
// Follows reference/neo at d01b351, app/spellcheck.js openStats (MIT, Hugh Howey).
use super::*;
use iced::widget::{column, text_input};
use progress::Unit;
use shelf::{Look, marked, plain};

const FIELDS: [&str; 2] = ["goal-daily", "goal-book"];
const SPRINT: &str = "goal-sprint";
pub const LABELS: [&str; 2] = ["Daily goal", "Book goal"];

// A whole number, or 0 for a blank, which is no goal. None for anything else.
pub fn target(typed: &str) -> Option<u64> {
    let digits: String = typed
        .chars()
        .filter(|c| *c != ',' && !c.is_whitespace())
        .collect();
    let plain = digits.len() <= 8 && digits.bytes().all(|b| b.is_ascii_digit());
    match &digits[..] {
        "" => Some(0),
        digits if plain => digits.parse().ok(),
        _ => None,
    }
}
// 80000 as 80,000.
pub fn figure(number: u64) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}
// How much of a goal is reached, up to 100. None without a goal.
pub fn share(total: u64, goal: u64) -> Option<u64> {
    let part = 200 * u128::from(total) + u128::from(goal);
    let whole = part.checked_div(2 * u128::from(goal))?;
    Some(whole.min(100) as u64)
}
fn percent(total: usize, goal: u64) -> String {
    share(total as u64, goal).map_or("—".into(), |whole| format!("{whole}%"))
}
fn hour_name(hour: u8) -> String {
    match hour {
        0 => "midnight".into(),
        12 => "noon".into(),
        1..12 => format!("{hour} am"),
        _ => format!("{} pm", hour - 12),
    }
}

impl App {
    // The daily goal and the end of a day, from NeoFlash's own library.
    pub fn load_goals(&mut self) {
        self.load_features();
        let home = self.own_home.as_ref().filter(|_| !self.goals_unsaved);
        let Some(seed) = home.and_then(|home| neo::json(&home.join(own::FOLDER), "library.json"))
        else {
            return;
        };
        let number = |key: &str, most| seed[key].as_u64().filter(|n| *n <= most).unwrap_or(0);
        self.daily_goal = number("dailyGoal", 99_999_999);
        self.day_ends = number("dayEndsAt", 23) as u8;
        self.recount(Unit::read(&seed["countUnit"]));
    }
    // The book that Goals is about. On the Bookshelf there is none.
    pub fn goal_book(&self) -> Option<&OpenBook> {
        self.book.as_ref().filter(|_| self.screen == Screen::Page)
    }
    pub fn ask_goals(&mut self) {
        if self.ask.is_some() {
            return;
        }
        self.load_goals();
        self.fit_today();
        self.refused = None;
        let shown = |goal: u64| match goal {
            0 => String::new(),
            goal => figure(goal),
        };
        let book = self.goal_book().map_or(0, OpenBook::goal);
        self.ask = Some(Ask::Goals {
            typed: [
                shown(self.daily_goal),
                shown(book),
                figure(self.sprint_target),
            ],
            small: false,
            day: chart::LAST,
            table: false,
            back: self.focus,
        });
        self.focus = Some(0);
    }
    pub fn goal_choices(&self) -> Vec<(String, Msg)> {
        let own = |label: &str, msg| (label.to_owned(), msg);
        let fields = LABELS.iter().take(self.goal_fields());
        let mut all = Vec::new();
        if let Some(Ask::Goals { table, .. }) = self.ask.as_ref().filter(|_| self.has_chart()) {
            let words = if *table {
                "Hide the table"
            } else {
                "Show as a table"
            };
            let today = Msg::ChartDay(chart::LAST);
            all.push(own("Written over the last 30 days", today));
            all.push(own(words, Msg::GoalTable));
        }
        all.extend(fields.map(|label| own(label, Msg::Stay)));
        all.push(own("Earlier", Msg::DayEnds(false)));
        all.push(own("Later", Msg::DayEnds(true)));
        if self.sprint().is_some() {
            all.push(own("End sprint", Msg::SprintEnd));
        } else if self.has_chart() {
            all.push(own("Sprint", Msg::SprintStart));
            all.push(own("Start sprint", Msg::SprintStart));
        }
        if self.goals_failed.is_some() {
            all.push(own("Retry", Msg::Retry));
        }
        all.push(own("Done", Msg::Stay));
        all
    }
    pub fn has_chart(&self) -> bool {
        self.goal_book().is_some()
    }
    // The chart and the button of its table come before the fields.
    fn before_fields(&self) -> usize {
        if self.has_chart() { 2 } else { 0 }
    }
    fn goal_fields(&self) -> usize {
        1 + usize::from(self.goal_book().is_some())
    }
    // The sprint comes after the two buttons that move the day's end.
    fn sprint_at(&self) -> usize {
        self.before_fields() + self.goal_fields() + 2
    }
    // Whether the keyboard is in the field for a new sprint.
    pub fn on_sprint(&self) -> bool {
        self.has_chart() && self.sprint().is_none() && self.focus == Some(self.sprint_at())
    }
    // The field that has the keyboard.
    pub fn goal_field(&self) -> Option<&'static str> {
        if self.on_sprint() {
            return Some(SPRINT);
        }
        let at = self.focus?.checked_sub(self.before_fields())?;
        FIELDS[..self.goal_fields()].get(at).copied()
    }
    // A valid goal is kept at once. Another one leaves the last valid goal.
    pub fn type_goal(&mut self, at: usize, words: String) {
        let goal = target(&words);
        if let Some(Ask::Goals { typed, small, .. }) = &mut self.ask {
            typed[at] = words;
            *small = false;
        }
        // The target of a sprint is not kept anywhere.
        if at == 2 {
            self.focus = Some(self.sprint_at());
            return;
        }
        self.focus = Some(self.before_fields() + at);
        match (at, goal) {
            (_, None) => return,
            (0, Some(goal)) => {
                if goal == self.daily_goal {
                    return;
                }
                self.daily_goal = goal;
                self.goals_unsaved = true;
            }
            (_, Some(goal)) => match &mut self.book {
                Some(open) if open.goal() != goal => open.unsaved_goal = Some(goal),
                _ => return,
            },
        }
        self.save_goals();
    }
    // The hours go round. Days that are over keep their words.
    pub fn move_day_end(&mut self, later: bool) {
        self.day_ends = (self.day_ends + if later { 1 } else { 23 }) % 24;
        self.goals_unsaved = true;
        self.fit_today();
        self.save_goals();
    }
    pub fn save_goals(&mut self) {
        let mut failed = None;
        if self.goals_unsaved {
            match self.write_library_goals() {
                Ok(()) => self.goals_unsaved = false,
                Err(why) => failed = Some(why),
            }
        }
        let total = self.words();
        if let Some(open) = &mut self.book
            && let Some(goal) = open.unsaved_goal
        {
            match open.book.keep_goal(goal, total) {
                Ok(()) => open.unsaved_goal = None,
                Err(error) => failed = Some(error.to_string()),
            }
        }
        self.goals_failed = failed;
    }
    // Only what the writer changed is written.
    fn write_library_goals(&self) -> Result<(), String> {
        let home = self.own_home.as_ref();
        let dir = own::ensure(home.ok_or("NeoFlash has no folder on this computer.")?)?;
        let write = || {
            let mut seed = own::read(&dir)?;
            for (key, new) in [
                ("dailyGoal", self.daily_goal),
                ("dayEndsAt", self.day_ends.into()),
            ] {
                if seed[key].as_u64().unwrap_or(0) != new {
                    seed[key] = new.into();
                }
            }
            own::write(&dir, &seed)
        };
        write().map_err(|error: io::Error| error.to_string())
    }
    // What stayed, when the last entry was not a goal.
    pub fn note_wrong_goals(&mut self, typed: &[String; 3]) {
        let goals = [self.daily_goal, self.goal_book().map_or(0, OpenBook::goal)];
        let wrong = typed.iter().map(|words| target(words).is_none());
        let kept = wrong.zip(LABELS).zip(goals);
        let notes = kept.filter(|((wrong, _), _)| *wrong);
        let notes = notes.map(|((_, label), goal)| match goal {
            0 => format!("{label} is still off."),
            goal => format!("{label} stays {}.", figure(goal)),
        });
        let notes: Vec<_> = notes.collect();
        self.refused = (!notes.is_empty()).then(|| notes.join(" "));
    }

    // What the counter below the page says.
    pub fn counter(&self) -> String {
        if let Some(said) = &self.said {
            return menu::keys_here(said);
        }
        if let Some(sprint) = self.sprint() {
            let written = figure(sprint.written as u64);
            return format!("{written} / {} sprint", figure(sprint.target));
        }
        let today = figure(self.today() as u64);
        match self.daily_goal {
            0 => format!("{today} today"),
            goal => format!("{today} / {} today", figure(goal)),
        }
    }
    // Hidden controls leave their room empty. A sprint and a message stay.
    pub fn counter_colour(&self, quiet: bool) -> Color {
        let colours = self.paint();
        if self.said.is_some() || self.sprint().is_some() {
            colours.ink
        } else if quiet {
            Color::TRANSPARENT
        } else if self.daily_goal > 0 && self.today() as u64 >= self.daily_goal {
            colours.accent
        } else {
            colours.ink
        }
    }
    pub fn counter_view(&self, focused: bool, quiet: bool) -> Element<'static, Msg> {
        let (colour, ring) = (self.counter_colour(quiet), self.paint().ink);
        button(text(self.counter()).size(14))
            .padding([2, 6])
            .on_press_maybe((!quiet).then_some(Msg::Goals))
            .style(move |theme, status| {
                let mut style = button::text(theme, status);
                style.text_color = colour;
                if focused {
                    style.border = iced::border::color(ring).width(2).rounded(4);
                }
                style
            })
            .into()
    }

    // What the empty fields suggest for a day and for a book.
    pub fn usual_goals(&self) -> [u64; 2] {
        match self.unit {
            Unit::Words => [500, 80_000],
            Unit::Characters => [2_000, 100_000],
        }
    }
    pub fn hints(&self) -> [String; 2] {
        self.usual_goals().map(figure)
    }
    pub fn goals_title(&self) -> String {
        self.goal_book().map_or("Goals".into(), |open| {
            format!("{} — progress", open.book.title)
        })
    }
    pub fn goals_view<'a>(
        &self,
        typed: &[String; 3],
        small: bool,
        (day, table): (usize, bool),
        look: Look,
    ) -> Vec<Element<'a, Msg>> {
        let mut all: Vec<Element<'a, Msg>> = Vec::new();
        let choices = self.goal_choices();
        let step = |at: usize| {
            let (label, msg) = choices[at].clone();
            plain(label, msg, self.focus == Some(at), look)
        };
        if let Some(open) = self.goal_book() {
            let total = self.words();
            let big = |number: String, label: &'static str| {
                let number = text(number).font(Font::with_name("Georgia")).size(28);
                column![number, text(label).size(13)].width(Fill)
            };
            all.push(
                row![
                    big(
                        figure(total as u64),
                        match self.unit {
                            Unit::Words => "total words",
                            Unit::Characters => "total characters",
                        },
                    ),
                    big(figure(self.today() as u64), "today"),
                    big(percent(total, open.goal()), "of book goal"),
                ]
                .into(),
            );
            let (rows, goals) = (self.history(), [self.daily_goal, open.goal()]);
            all.push(self.chart_view(&rows, day, goals, look));
            all.push(step(1));
            if table {
                all.push(self.table_view(&rows, day, goals, look));
            }
        }
        let line = |label: &'static str, control: Element<'a, Msg>| {
            row![text(label).size(15).width(Fill), control].align_y(iced::Center)
        };
        let entry = |at: usize, id: &'static str, hint: &str| {
            text_input(hint, &typed[at])
                .id(id)
                .on_input(move |words| Msg::Typed(at, words))
                .size(16)
                .padding([5, 8])
        };
        let hints = self.hints();
        for (at, words) in typed.iter().enumerate().take(self.goal_fields()) {
            let field = entry(at, FIELDS[at], &hints[at]).width(130);
            let wrong = target(words).is_none();
            let note = wrong.then(|| text("Enter a whole number, or leave it blank.").size(13));
            all.push(marked(
                column![line(LABELS[at], field.into()), note].spacing(3),
                self.goal_field() == Some(FIELDS[at]),
            ));
        }
        let first = self.before_fields() + self.goal_fields();
        let hour = text(hour_name(self.day_ends)).size(16);
        let hours = row![hour, step(first), step(first + 1)];
        let hours = hours.spacing(10).align_y(iced::Center);
        all.push(line("Day ends at", hours.into()).into());
        let at = self.sprint_at();
        if let Some(sprint) = self.sprint() {
            let now = row![text(self.sprint_line(sprint)).size(15), step(at)];
            let now = now.spacing(12).align_y(iced::Center);
            all.push(line("Sprint", now.into()).into());
        } else if self.has_chart() {
            let field = entry(2, SPRINT, &hints[0]).width(90);
            let new = row![field, text(self.unit.name(2)).size(15), step(at + 1)];
            let new = new.spacing(10).align_y(iced::Center);
            let least = format!("Choose a target of at least {}.", sprint::LEAST);
            let note = small.then(|| text(least).size(13));
            all.push(marked(
                column![line("Sprint", new.into()), note].spacing(3),
                self.on_sprint(),
            ));
        }
        if let Some(why) = &self.goals_failed {
            all.push(text(format!("Goals not saved · {why}")).size(15).into());
        }
        all
    }
}
#[cfg(test)]
#[path = "goals_tests.rs"]
mod tests;
