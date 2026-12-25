// The last 30 writing days of a book, as two charts and a table.
// The days follow reference/neo at d01b351, app/spellcheck.js statsChartSvg (MIT,
// Hugh Howey). Drawn with plain boxes, so that no drawing library is needed.
use super::*;
use goals::figure;
use iced::{
    Length::{self, FillPortion},
    widget::{column, mouse_area, stack},
};
use progress::{Day, Unit};
use shelf::{Look, marked};
use std::collections::BTreeMap;

pub const LAST: usize = 29;
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const WEEK: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
// The room for the numbers beside a chart.
const SIDE: f32 = 46.;
const LINE: f32 = 2.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub day: i64,
    pub wrote: u64,
    pub total: u64,
    pub unit: Unit,
}
// The last row is today. A day without writing has the total of the day before.
pub fn history(days: &BTreeMap<i64, Day>, today: i64, total: usize, unit: Unit) -> Vec<Row> {
    let first = today - LAST as i64;
    let known = days.range(first..=today).next();
    let other = |(_, day): &(&i64, &Day)| day.unit != unit;
    let last = days.range(first..today).rfind(other).map(|(day, _)| *day);
    let mut now = known.map_or((total as i64, unit), |(_, day)| (day.start, day.unit));
    let row = |day| {
        let entry = days.get(&day);
        // Numbers in another unit do not go on after its last day.
        if last.is_some_and(|last| last + 1 == day) {
            let next = days.range(day..=today).next();
            now = next.map_or((total as i64, unit), |(_, day)| (day.start, unit));
        }
        now = match entry {
            _ if day == today => (total as i64, unit),
            Some(entry) => (entry.end, entry.unit),
            None => now,
        };
        Row {
            day,
            wrote: entry.map_or(0, |entry| entry.credit() as u64),
            total: now.0.max(0) as u64,
            unit: now.1,
        }
    };
    (first..=today).map(row).collect()
}
// The top of a scale: a round number that nothing goes above.
pub fn top(most: u64) -> u64 {
    let mut ten = 10;
    loop {
        for step in [ten, ten * 2, ten * 5 / 2, ten * 5] {
            if step >= most {
                return step;
            }
        }
        ten *= 10;
    }
}
pub fn short(number: u64) -> String {
    let (unit, name) = match number {
        0..10_000 => return figure(number),
        10_000..1_000_000 => (1_000, "K"),
        _ => (1_000_000, "M"),
    };
    let tenths = (number * 10 + unit / 2) / unit;
    match tenths % 10 {
        0 => format!("{}{name}", tenths / 10),
        rest => format!("{}.{rest}{name}", tenths / 10),
    }
}
pub fn name(day: i64, today: i64) -> String {
    if day == today {
        return "Today".into();
    }
    let (_, month, day) = clock::date(day);
    format!("{} {day}", MONTHS[month as usize - 1])
}
pub fn amount(number: u64, unit: Unit) -> String {
    format!("{} {}", figure(number), unit.name(number))
}
// The first day that is counted as today is. The chart begins there.
pub fn start(rows: &[Row]) -> usize {
    let other = rows.iter().rposition(|row| row.unit != rows[LAST].unit);
    other.map_or(0, |at| at + 1)
}
pub fn sentence(row: &Row, today: i64) -> String {
    // The first day that is counted was a Thursday.
    let week = WEEK[(row.day + 4).rem_euclid(7) as usize];
    // `name` says Today for today, so it is asked about another day.
    let date = name(row.day, row.day + 1);
    let end = if row.day == today { ", today" } else { "" };
    let (wrote, total) = (amount(row.wrote, row.unit), figure(row.total));
    format!("{wrote} · {total} total · {week}, {date}{end}")
}
// Why some days are not in the chart.
pub fn left_out(rows: &[Row], today: i64) -> Option<String> {
    let last = &rows[start(rows).checked_sub(1)?];
    let (day, unit) = (name(last.day, today), last.unit.name(2));
    Some(format!(
        "Days up to {day} were counted in {unit}. The chart leaves them out. The table has them."
    ))
}
// How high a number stands. Any writing at all can be seen.
fn height(number: u64, most: u64, room: f32) -> f32 {
    match number {
        0 => 0.,
        _ => (number as f32 / most as f32 * room).clamp(LINE, room),
    }
}

fn block<'a>(width: Length, height: f32, colour: Color) -> Element<'a, Msg> {
    container(space())
        .width(width)
        .height(height)
        .style(move |_| container::background(colour))
        .into()
}
// Something that stands this far above the foot of a chart.
fn above<'a>(foot: f32, thing: Element<'a, Msg>) -> Element<'a, Msg> {
    column![space().height(Fill), thing, space().height(foot)].into()
}
fn dashes<'a>(count: usize, colour: Color) -> Element<'a, Msg> {
    let dash = |_| [block(FillPortion(3), LINE, colour), gap()];
    row((0..count).flat_map(dash)).into()
}
fn gap<'a>() -> Element<'a, Msg> {
    space().width(FillPortion(2)).into()
}
// One chart: its name and goal, its scale, and one column for each day.
fn plot<'a>(
    title: &'static str,
    (most, goal, room): (u64, u64, f32),
    days: Vec<Element<'a, Msg>>,
    look: Look,
) -> Element<'a, Msg> {
    let goal = (goal > 0).then_some(goal);
    let small = |words: String| text(words).size(12);
    let sample = goal.map(|goal| {
        let dashes = container(dashes(3, look.ring)).width(24);
        row![dashes, small(format!("Goal {}", figure(goal)))]
            .spacing(6)
            .align_y(iced::Center)
    });
    let line = |foot| above(foot, block(Fill, 1., look.rule));
    let chart = stack![row(days).height(Fill), line(0.), line(room - 1.)]
        .push(goal.map(|goal| {
            let foot = height(goal, most, room) - LINE;
            above(foot, dashes(45, look.ring))
        }))
        .width(Fill)
        .height(room);
    let scale = column![small(short(most)), space().height(Fill), small("0".into())];
    column![
        row![
            space().width(SIDE),
            text(title).size(13),
            space().width(Fill),
            sample
        ]
        .align_y(iced::Center),
        row![container(scale).width(SIDE).height(room), chart],
    ]
    .spacing(3)
    .into()
}

impl App {
    pub fn history(&self) -> Vec<Row> {
        let days = self.book.as_ref().map(|open| open.tally.days());
        let none = BTreeMap::new();
        history(
            days.unwrap_or(&none),
            self.writing_day(),
            self.words(),
            self.unit,
        )
    }
    // Moves by day where the keyboard is on the chart, or on an open table.
    pub fn chart_key(&mut self, key: keyboard::key::Named) -> bool {
        use keyboard::key::Named::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp, End, Home};
        let has = self.has_chart();
        let first = if has { start(&self.history()) } else { 0 };
        let Some(Ask::Goals { day, table, .. }) = self.ask.as_mut().filter(|_| has) else {
            return false;
        };
        let chart = self.focus == Some(0);
        let rows = *table && self.focus == Some(1);
        *day = match key {
            ArrowLeft | ArrowDown if chart => day.saturating_sub(1).max(first),
            ArrowRight | ArrowUp if chart => (*day + 1).clamp(first, LAST),
            ArrowDown if rows => day.saturating_sub(1),
            ArrowUp if rows => (*day + 1).min(LAST),
            Home if chart => first,
            End if chart => LAST,
            _ => return false,
        };
        true
    }
    pub fn choose_day(&mut self, wanted: usize) {
        if let Some(Ask::Goals { day, .. }) = &mut self.ask {
            *day = wanted.min(LAST);
        }
    }
    pub fn show_table(&mut self) {
        if let Some(Ask::Goals { day, table, .. }) = &mut self.ask {
            (*table, *day) = (!*table, LAST);
        }
    }

    pub fn chart_view<'a>(
        &self,
        rows: &[Row],
        chosen: usize,
        goals: [u64; 2],
        look: Look,
    ) -> Element<'a, Msg> {
        let today = rows[LAST].day;
        // The days that are left out keep their place, and stay empty.
        let first = start(rows);
        let most = |number: fn(&Row) -> u64| rows[first..].iter().map(number).max().unwrap_or(0);
        // The chosen day is marked in both charts.
        let column = |at: usize, inside: Element<'a, Msg>| {
            if at < first {
                return space().width(Fill).into();
            }
            let ground = (at == chosen).then_some(look.hover);
            let day = container(inside)
                .width(Fill)
                .height(Fill)
                .style(move |_| match ground {
                    Some(colour) => container::background(colour),
                    None => container::Style::default(),
                });
            Element::from(mouse_area(day).on_enter(Msg::ChartDay(at)))
        };
        let (room, scale) = (70., top(goals[0].max(most(|row| row.wrote))));
        let bars = rows.iter().enumerate().map(|(at, row)| {
            let colour = if at == chosen {
                look.ring
            } else {
                look.text.scale_alpha(0.6)
            };
            let bar = block(Fill, height(row.wrote, scale, room), colour);
            column(at, above(0., container(bar).padding([0, 2]).into()))
        });
        let each = plot("Each day", (scale, goals[0], room), bars.collect(), look);

        let (room, scale) = (60., top(goals[1].max(most(|row| row.total))));
        let foot = |at: usize| (height(rows[at].total, scale, room) - LINE).max(0.);
        let steps = (0..rows.len()).map(|at| {
            let (from, to) = (foot(at.saturating_sub(1).max(first)), foot(at));
            let rise = (from - to).abs() + LINE;
            let level = above(to, block(Fill, LINE, look.text));
            let rise = above(from.min(to), block(LINE.into(), rise, look.text));
            column(at, stack![level, rise].width(Fill).height(Fill).into())
        });
        let total = plot("Total", (scale, goals[1], room), steps.collect(), look);

        let ends = row![
            space().width(SIDE),
            text(name(rows[0].day, today)).size(12),
            space().width(Fill),
            text("Today").size(12)
        ];
        let left_out = left_out(rows, today).map(|why| text(why).size(12));
        let said = text(sentence(&rows[chosen], today)).size(15);
        let ring = if self.focus == Some(0) {
            look.ring
        } else {
            Color::TRANSPARENT
        };
        let whole = container(column![each, total, ends, left_out, said].spacing(6))
            .padding(8)
            .style(move |_| container::Style {
                border: iced::border::color(ring).width(2).rounded(5),
                ..Default::default()
            });
        let whole = mouse_area(whole).on_exit(Msg::ChartDay(LAST));
        marked(whole, self.focus == Some(0))
    }
    // Today is first. The chosen day is marked, and scrolls into view.
    pub fn table_view<'a>(
        &self,
        rows: &[Row],
        chosen: usize,
        goals: [u64; 2],
        look: Look,
    ) -> Element<'a, Msg> {
        let today = rows[LAST].day;
        let line = |cells: [String; 3]| {
            row(cells.map(|cell| text(cell).size(14).width(Fill).into())).padding([3, 8])
        };
        let goals = goals::LABELS
            .iter()
            .zip(goals)
            .filter(|(_, goal)| *goal > 0);
        let goals: Vec<_> = goals
            .map(|(label, goal)| format!("{label} {}", figure(goal)))
            .collect();
        let goals = (!goals.is_empty()).then(|| text(goals.join(" · ")).size(13));
        let days = rows.iter().enumerate().rev().map(|(at, row)| {
            let on = at == chosen;
            let cells = [
                name(row.day, today),
                amount(row.wrote, row.unit),
                figure(row.total),
            ];
            let ground = if on { look.hover } else { Color::TRANSPARENT };
            let line = container(line(cells)).style(move |_| container::background(ground));
            marked(line, on && self.focus == Some(1))
        });
        let head = line(["Day", "Written", "Total"].map(String::from));
        column![goals, head, block(Fill, 1., look.rule), column(days)]
            .spacing(4)
            .into()
    }
}
#[cfg(test)]
#[path = "chart_tests.rs"]
mod tests;
