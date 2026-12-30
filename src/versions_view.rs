// How the earlier versions of a book are drawn: their list, the chapters of the
// one that is chosen, and one of these to read.
use super::*;
use iced::widget::{column, responsive, rich_text, scrollable, span, text::Wrapping};
use shelf::{Look, plain};
use studio::{LIST, label_font};
use versions::{Act, Fate, Line, Past, Zone, row_time, when};

// The heights of the rows, which are also used to bring them into view.
pub const CHAPTER: f32 = 50.;
const SNAPSHOT: f32 = 68.;
const GROUP: f32 = 32.;
// Below this width there is room for one list beside the page.
const WIDE: f32 = 900.;

// Where the chosen snapshot is in the list.
pub fn row_top(past: &Past) -> f32 {
    let (mut top, mut group) = (0., "");
    for (at, snapshot) in past.all.iter().enumerate().rev() {
        let (now, _) = row_time(snapshot.at, past.since);
        if now != group {
            (group, top) = (now, top + GROUP);
        }
        if at == past.at {
            break;
        }
        top += SNAPSHOT;
    }
    top
}
// What is said about the version as a whole.
fn note(past: &Past) -> String {
    let differ = match past.differing() {
        0 if past.moved() => "Every chapter is the same as now, in another order".into(),
        0 => "Every chapter is the same as now".into(),
        1 => "1 chapter differs from now".into(),
        many => format!("{many} chapters differ from now"),
    };
    let added = match past.added() {
        0 => String::new(),
        1 => ", and 1 was added since".into(),
        many => format!(", and {many} were added since"),
    };
    format!("{differ}{added}. Read only.")
}
impl App {
    pub fn versions_view(&self) -> Element<'_, Msg> {
        let Some(past) = &self.past else {
            return space().into();
        };
        let colours = self.paint();
        let body = responsive(move |size| {
            let list = |inside| {
                container(inside)
                    .width(LIST)
                    .height(Fill)
                    .style(move |_| container::background(colours.list))
            };
            let page = self.old_page(past);
            if size.width >= WIDE {
                row![
                    list(self.old_chapters(past)),
                    page,
                    list(self.snapshot_list(past))
                ]
                .into()
            } else {
                // Both lists share the left side.
                let both = column![
                    container(self.snapshot_list(past)).height(Fill),
                    container(self.old_chapters(past)).height(Fill),
                ];
                row![list(both.into()), page].into()
            }
        });
        column![self.versions_head(past), body].into()
    }
    fn versions_head<'a>(&'a self, past: &'a Past) -> Element<'a, Msg> {
        let colours = self.paint();
        let soft = |words: String| text(words).size(14).color(colours.soft);
        let title = match past.shown() {
            Some(shown) => format!("Your book, {}", when(shown.at, past.since)),
            None => "Snapshots".into(),
        };
        let lines: Element<'_, Msg> = if let Some(why) = &past.why {
            text(why).size(14).color(colours.accent).into()
        } else if past.chapters.is_empty() {
            space().into()
        } else {
            let marks = past.differing() > 0;
            let marks = marks.then(|| {
                rich_text::<(), Msg, Theme, iced::Renderer>([
                    span("Underlined words")
                        .underline(true)
                        .background(colours.selection)
                        .color(colours.ink),
                    span(" are no longer in your book.").color(colours.soft),
                ])
                .size(14)
            });
            column![soft(note(past)), marks].spacing(3).into()
        };
        let at = match past.zone {
            Zone::Button(at) => Some(at),
            _ => None,
        };
        self.old_head(title, lines, self.version_choices(), at)
    }
    // The title, what is said below it, and the buttons. One of them may have the keys.
    pub fn old_head<'a>(
        &self,
        title: String,
        lines: Element<'a, Msg>,
        choices: Vec<(String, Msg)>,
        at: Option<usize>,
    ) -> Element<'a, Msg> {
        let colours = self.paint();
        let title = text(title).font(Font::with_name("Georgia")).size(23);
        let look = Look::of(colours);
        let choices = choices.into_iter().enumerate();
        let buttons = choices.map(|(i, (label, msg))| {
            let focused = at == Some(i) && self.ask.is_none();
            plain(label, msg, focused, look)
        });
        // Notes say it below the title, so that the page they are typed on does not move.
        let said = self.said.as_ref().filter(|_| !self.on_paper());
        let said = said.map(|said| {
            text(menu::keys_here(said))
                .size(14)
                .color(colours.ink)
                .align_x(iced::Right)
        });
        let side = column![row(buttons).spacing(8), said]
            .spacing(8)
            .align_x(iced::Right);
        let head = row![column![title, lines].spacing(6).width(Fill), side].spacing(20);
        container(head.align_y(iced::Center))
            .padding([12, 24])
            .width(Fill)
            .style(move |_| container::Style {
                text_color: Some(colours.ink),
                ..container::background(colours.bar)
            })
            .into()
    }
    // A row that can be chosen. The one that is shown is shaded, and the one that has
    // the keys has a ring.
    pub fn old_row<'a>(
        &self,
        inside: Element<'a, Msg>,
        height: f32,
        now: bool,
        keys: bool,
        msg: Msg,
    ) -> Element<'a, Msg> {
        let colours = self.paint();
        let ring = keys && self.ask.is_none();
        button(inside)
            .width(Fill)
            .height(height)
            .padding([6, 10])
            .on_press(msg)
            .style(move |_, status| button::Style {
                background: (now || status == button::Status::Hovered).then(|| colours.now.into()),
                border: iced::border::color(if ring {
                    colours.ink
                } else {
                    Color::TRANSPARENT
                })
                .width(2)
                .rounded(4),
                ..Default::default()
            })
            .into()
    }
    fn snapshot_list<'a>(&'a self, past: &'a Past) -> Element<'a, Msg> {
        let colours = self.paint();
        let soft = |words: String| text(words).size(13).color(colours.soft);
        let mut rows: Vec<Element<'a, Msg>> = Vec::new();
        let mut group = "";
        for (at, snapshot) in past.all.iter().enumerate().rev() {
            let (now, time) = row_time(snapshot.at, past.since);
            if now != group {
                group = now;
                let head = container(text(now).size(13).color(colours.soft));
                rows.push(
                    head.height(GROUP)
                        .padding([8, 10])
                        .align_y(iced::Bottom)
                        .into(),
                );
            }
            let (why, what) = past.about(at);
            let time = text(time).size(15).color(if at == past.at {
                colours.accent
            } else {
                colours.ink
            });
            let inside = column![time, soft(why.into()), soft(what)].spacing(1);
            let keys = at == past.at && past.zone == Zone::Snapshots;
            let msg = Msg::Versions(Act::Show(at));
            rows.push(self.old_row(inside.into(), SNAPSHOT, at == past.at, keys, msg));
        }
        if rows.is_empty() && past.why.is_none() {
            let may = self.book.as_ref().is_some_and(|o| o.book.may_change());
            let empty = if may {
                &menu::keys_here("Press Ctrl+S to save and take a snapshot.")
            } else {
                "This book has no snapshots."
            };
            rows.push(container(soft(empty.into())).padding([8, 10]).into());
        }
        self.titled("Snapshots", "old-snapshots", rows)
    }
    fn old_chapters<'a>(&'a self, past: &'a Past) -> Element<'a, Msg> {
        let colours = self.paint();
        let line = |words: &'a str, size: f32, colour: Color| {
            let words = text(words).font(label_font(words)).size(size).color(colour);
            container(words.wrapping(Wrapping::None))
                .width(Fill)
                .clip(true)
        };
        let rows = past.chapters.iter().enumerate().map(|(at, old)| {
            let now = at == past.open;
            let ink = if now { colours.accent } else { colours.ink };
            let differs = old.fate != Fate::Same;
            let fate = if differs { colours.ink } else { colours.soft };
            let inside = column![line(&old.label, 15., ink), line(old.fate.name(), 13., fate)];
            let keys = now && past.zone == Zone::Chapters;
            let msg = Msg::Versions(Act::Chapter(at));
            self.old_row(inside.into(), CHAPTER, now, keys, msg)
        });
        self.titled("Chapters", "old-chapters", rows.collect())
    }
    pub fn titled<'a>(
        &self,
        name: &'static str,
        id: &'static str,
        rows: Vec<Element<'a, Msg>>,
    ) -> Element<'a, Msg> {
        let head = text(name).size(13).color(self.paint().soft);
        let rows = column(rows).padding(iced::Padding::from([0, 10]));
        column![
            container(head).padding([8, 20]),
            scrollable(rows).id(id).height(Fill)
        ]
        .into()
    }
    fn old_page<'a>(&'a self, past: &'a Past) -> Element<'a, Msg> {
        let colours = self.paint();
        let old = past.chapters.get(past.open);
        let inside = old.map(|old| {
            let quiet = |words: &'static str| text(words).size(15).color(colours.soft);
            let title = text(&old.label)
                .font(Font::with_name(if studio::is_indic(&old.label) {
                    self.indic
                } else {
                    self.font
                }))
                .size(26);
            let words: Element<'a, Msg> = if old.contents {
                quiet("Built from your chapters").into()
            } else {
                self.old_words(&past.lines, None)
            };
            let inside = column![title, quiet(old.fate.name()), space().height(14), words];
            inside.spacing(4).into()
        });
        self.old_paper(inside, false)
    }
    // A page that is only read, with a ring while the keys go to it.
    pub fn old_paper<'a>(&self, inside: Option<Element<'a, Msg>>, keys: bool) -> Element<'a, Msg> {
        let colours = self.paint();
        let (edge, width) = if keys {
            (colours.ink, 2)
        } else {
            (colours.rule, 1)
        };
        // Rows of a scrollable keep clear of its bar.
        let inside = container(inside).padding(iced::Padding::from([28, 40]));
        let paper = container(scrollable(inside.width(Fill)).id("old").height(Fill))
            .width(Fill)
            .height(Fill)
            .max_width(810)
            .style(move |_| container::Style {
                text_color: Some(colours.ink),
                background: Some(colours.page.into()),
                border: iced::border::color(edge).width(width).rounded(4),
                ..Default::default()
            });
        container(paper)
            .padding([12, 14])
            .center_x(Fill)
            .height(Fill)
            .style(move |_| container::background(colours.desk))
            .into()
    }
    // Words that are marked are underlined as well as shaded. One line may be named, so
    // that it can be brought into view.
    pub fn old_words<'a>(&self, lines: &'a [Line], named: Option<usize>) -> Element<'a, Msg> {
        let colours = self.paint();
        let look = typography::Look {
            english: self.font,
            size: self.size,
            indic: self.indic,
            indic_size: self.indic_size,
            styles: std::rc::Rc::new(lines.iter().map(|line| line.styles.clone()).collect()),
            page: 0,
        };
        let texts: Vec<_> = lines.iter().map(|line| &line.text[..]).collect();
        let faces = typography::runs(&look, &texts);
        let every = lines
            .iter()
            .zip(faces)
            .enumerate()
            .map(|(i, (line, runs))| {
                let mut spans = Vec::new();
                for run in runs {
                    for (range, gone) in cut(run.range, &line.gone) {
                        spans.push(
                            span(&line.text[range])
                                .font(run.face.font)
                                .size(run.face.size)
                                .color(typography::colour(run.ink, &colours))
                                .underline(gone)
                                .background_maybe(gone.then_some(colours.selection)),
                        );
                    }
                }
                if spans.is_empty() {
                    spans.push(span(" ").size(f32::from(self.size)));
                }
                let line = rich_text::<(), Msg, Theme, iced::Renderer>(spans)
                    .line_height(typography::line_height(self.size, self.indic_size))
                    .width(Fill);
                if named == Some(i) {
                    container(line).id("placed").into()
                } else {
                    line.into()
                }
            });
        column(every).into()
    }
}
// Cuts a run where words that are gone begin and end.
fn cut(
    run: std::ops::Range<usize>,
    gone: &[std::ops::Range<usize>],
) -> Vec<(std::ops::Range<usize>, bool)> {
    let (mut all, mut at) = (Vec::new(), run.start);
    for place in gone {
        let (start, end) = (place.start.max(at), place.end.min(run.end));
        if start >= end {
            continue;
        }
        if at < start {
            all.push((at..start, false));
        }
        all.push((start..end, true));
        at = end;
    }
    if at < run.end {
        all.push((at..run.end, false));
    }
    all
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_run_is_cut_where_words_are_gone() {
        assert_eq!(cut(0..9, &[]), [(0..9, false)]);
        assert_eq!(
            cut(2..9, &[0..3, 5..6, 8..12]),
            [
                (2..3, true),
                (3..5, false),
                (5..6, true),
                (6..8, false),
                (8..9, true)
            ]
        );
        assert_eq!(cut(4..6, std::slice::from_ref(&(0..9))), [(4..6, true)]);
    }
}
