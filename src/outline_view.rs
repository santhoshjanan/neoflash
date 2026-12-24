// Draws the Outline window: the lines around the one being written.
use super::*;
use iced::widget::{column, text::Wrapping, text_input};
use outline::{Act, Line};

// How many lines are shown, so that the window never needs to scroll.
const ROOM: usize = 9;

impl App {
    pub fn outline_view<'a>(&self, ink: Color, faint: Color) -> Vec<Element<'a, Msg>> {
        let Some(Ask::Outline { at, words, .. }) = &self.ask else {
            return Vec::new();
        };
        let lines = self.outline_lines();
        let is_at = |l: &Line| !l.part && l.chapter == at.0 && l.section == at.1;
        let here = lines.iter().position(is_at).unwrap_or(0);
        let first = here
            .saturating_sub(ROOM / 2)
            .min(lines.len().saturating_sub(ROOM));
        let face = |words: &str| {
            Font::with_name(if words.chars().any(typography::is_indic) {
                self.indic
            } else {
                self.font
            })
        };
        let mut all: Vec<Element<'a, Msg>> = Vec::new();
        for line in lines.into_iter().skip(first).take(ROOM) {
            if line.part {
                all.push(text(line.text).size(13).color(faint).into());
                continue;
            }
            let current = line.chapter == at.0 && line.section == at.1;
            let section = line.section.is_some();
            let label = text(line.label).size(13).color(faint).width(28);
            let field: Element<'a, Msg> = if current {
                let empty = if section {
                    "What happens here"
                } else {
                    "What this chapter is about"
                };
                text_input(empty, words)
                    .id("outline-line")
                    .on_input(|words| Msg::Typed(0, words))
                    .font(face(words))
                    .size(15)
                    .padding([3, 6])
                    .into()
            } else {
                let to = (line.chapter, line.section);
                let shown = text(line.text.clone())
                    .size(15)
                    .color(ink)
                    .font(face(&line.text))
                    .wrapping(Wrapping::None);
                button(shown)
                    .padding([3, 6])
                    .width(Fill)
                    .style(button::text)
                    .on_press(Msg::Outline(Act::Go(to)))
                    .into()
            };
            let indent = space().width(if section { 24 } else { 0 });
            all.push(
                row![indent, label, field]
                    .spacing(6)
                    .align_y(iced::Center)
                    .into(),
            );
        }
        if let Some(why) = &self.refused {
            all.push(text(why.clone()).size(13).color(ink).into());
        }
        let hint = "Enter adds a chapter · Tab makes an empty chapter a section, or adds one below a section · Shift+Tab makes it a chapter · Backspace removes an empty line";
        all.push(column![text(hint).size(12).color(faint)].into());
        all
    }
}
