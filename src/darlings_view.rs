// How Darlings are drawn: their list and the one that is chosen, or the chapters and the
// page that it can go to.
use super::*;
use darlings::Act;
use darlings_page::{Page, Placing, Zone};
use iced::{
    Rectangle, Vector,
    advanced::widget::{
        Id,
        operation::{Operation, Outcome, Scrollable, scrollable::scroll_to},
    },
    widget::{column, scrollable, text::Wrapping},
};
use studio::{LIST, label_font};

// The heights of the rows, which are also used to bring them into view.
pub const DARLING: f32 = 68.;
pub const CHAPTER: f32 = 36.;
const EMPTY: &str = "When a passage you love no longer fits, select it and press Ctrl+Shift+D. \
                     It leaves the page and waits here.";

fn cut_line<'a>(words: String, size: f32, colour: Color) -> Element<'a, Msg> {
    let font = label_font(&words);
    let words = text(words).font(font).size(size).color(colour);
    container(words.wrapping(Wrapping::None))
        .width(Fill)
        .clip(true)
        .into()
}
impl App {
    pub fn darlings_view(&self) -> Element<'_, Msg> {
        let Some(page) = &self.aside else {
            return space().into();
        };
        let colours = self.paint();
        let list = match &page.placing {
            Some(placing) => self.place_list(page, placing),
            None => self.darling_list(page),
        };
        let list = container(list)
            .width(LIST)
            .height(Fill)
            .style(move |_| container::background(colours.list));
        let inside: Element<'_, Msg> = match &page.placing {
            Some(placing) => self.old_words(&placing.lines, Some(placing.first)),
            None if page.all.is_empty() && page.why.is_none() => {
                // As the keyboard of this computer names the keys.
                let keys = if cfg!(target_os = "macos") {
                    EMPTY.replace("Ctrl", "Cmd")
                } else {
                    EMPTY.into()
                };
                text(keys).size(17).color(colours.soft).into()
            }
            None => self.old_words(&page.lines, None),
        };
        column![
            self.darlings_head(page),
            row![list, self.old_paper(Some(inside), page.zone == Zone::Page)]
        ]
        .into()
    }
    fn darlings_head<'a>(&'a self, page: &'a Page) -> Element<'a, Msg> {
        let colours = self.paint();
        let soft = |words: String| {
            let font = label_font(&words);
            text(words).font(font).size(14).color(colours.soft)
        };
        let title = match page.placing {
            Some(_) => "Where should this go?",
            None => "Darlings",
        };
        let why = page.why.as_ref().or(self.refused.as_ref());
        let lines: Element<'_, Msg> = match (why, &page.placing) {
            (Some(why), _) => text(why).size(14).color(colours.accent).into(),
            (None, Some(placing)) => column![
                soft(placing.why.into()),
                soft(
                    match page.zone {
                        Zone::List => "Up and Down choose a chapter. Enter places the passage.",
                        _ => "Up and Down move the passage. Tab goes to the chapters.",
                    }
                    .into()
                )
            ]
            .spacing(3)
            .into(),
            (None, None) if page.all.is_empty() => space().into(),
            (None, None) => {
                let (from, size) = self.about_darling(page, page.at);
                let parts = [from, size].into_iter().filter(|part| !part.is_empty());
                soft(parts.collect::<Vec<_>>().join(" · ")).into()
            }
        };
        let at = match page.zone {
            Zone::Button(at) => Some(at),
            _ => None,
        };
        self.old_head(title.into(), lines, self.darling_choices(), at)
    }
    fn darling_list<'a>(&'a self, page: &'a Page) -> Element<'a, Msg> {
        let colours = self.paint();
        let rows = page.all.iter().enumerate().map(|(at, darling)| {
            let first = darling.text().lines().find(|line| !line.trim().is_empty());
            let first = first.unwrap_or_default().trim().chars().take(80).collect();
            let (from, size) = self.about_darling(page, at);
            let now = at == page.at;
            let ink = if now { colours.accent } else { colours.ink };
            let inside = column![
                cut_line(first, 15., ink),
                cut_line(from, 13., colours.soft),
                cut_line(size, 13., colours.soft)
            ]
            .spacing(1);
            let msg = Msg::Darling(Act::Show(at));
            let keys = now && page.zone == Zone::List;
            self.old_row(inside.into(), DARLING, now, keys, msg)
        });
        self.titled("Darlings", "old-darlings", rows.collect())
    }
    fn place_list<'a>(&'a self, page: &'a Page, placing: &'a Placing) -> Element<'a, Msg> {
        let colours = self.paint();
        let rows = placing.chapters.iter().enumerate().map(|(at, (_, name))| {
            let now = at == placing.open;
            let ink = if now { colours.accent } else { colours.ink };
            let inside = cut_line(name.clone(), 15., ink);
            let msg = Msg::Darling(Act::Chapter(at));
            let keys = now && page.zone == Zone::List;
            self.old_row(inside, CHAPTER, now, keys, msg)
        });
        self.titled("Chapters", "old-chapters", rows.collect())
    }
}
// Finds the passage in its new place, and scrolls the page so that it stands a little below
// the top, with the words before it in sight.
#[derive(Default)]
pub struct Placed {
    view: Option<Rectangle>,
    line: Option<Rectangle>,
}
impl Operation<Msg> for Placed {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Msg>)) {
        operate(self);
    }
    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        if id == Some(&Id::new("placed")) {
            self.line = Some(bounds);
        }
    }
    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        _: Rectangle,
        _: Vector,
        _: &mut dyn Scrollable,
    ) {
        if id == Some(&Id::new("old")) {
            self.view = Some(bounds);
        }
    }
    fn finish(&self) -> Outcome<Msg> {
        let Some((view, line)) = self.view.zip(self.line) else {
            return Outcome::None;
        };
        let y = (line.y - view.y - view.height / 4.).max(0.);
        Outcome::Chain(Box::new(scroll_to(
            Id::new("old"),
            scrollable::AbsoluteOffset {
                x: None,
                y: Some(y),
            },
        )))
    }
}
