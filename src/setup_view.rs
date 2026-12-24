// What the two setup steps draw.
use super::*;
use iced::widget::{column, text_input};

impl App {
    pub fn setup_lines<'a>(
        &self,
        looks: bool,
        failed: Option<&str>,
        ink: Color,
        ring: Color,
        rule: Color,
        fonts: Vec<Element<'a, Msg>>,
    ) -> Vec<Element<'a, Msg>> {
        let mut all: Vec<Element<'a, Msg>> = Vec::new();
        if let Some(why) = failed {
            let note = format!("Your choices could not be saved. They are still here. {why}");
            all.push(text(note).size(14).into());
        }
        if looks {
            let sample = |words: &'static str, font: &'static str, size: u16| {
                text(words)
                    .font(Font::with_name(font))
                    .size(f32::from(size.min(16)))
            };
            // Side by side, so that every choice stays in view below them.
            let english = sample("The last ferry left at six.", self.font, self.size);
            let indic = sample("മഴ പെയ്യും മുമ്പ് നീ വീട്ടിലെത്തണം.", self.indic, self.indic_size);
            all.push(row![english, indic].spacing(18).wrap().into());
            all.extend(fonts);
            return all;
        }
        let names = [
            (
                "setup-author",
                "Author name",
                "Anonymous",
                &self.setup.author,
            ),
            (
                "setup-pen",
                "Pen name",
                "Optional · used on title pages",
                &self.setup.pen,
            ),
        ];
        for (at, (id, label, empty, words)) in names.into_iter().enumerate() {
            let font = if words.chars().any(typography::is_indic) {
                self.indic
            } else {
                self.font
            };
            let field = text_input(empty, words)
                .id(id)
                .on_input(move |words| Msg::Typed(at, words))
                .font(Font::with_name(font))
                .size(18)
                .padding([5, 8]);
            all.push(column![text(label).size(13), field].spacing(3).into());
        }
        all.push(text("How do you like to begin a book?").size(13).into());
        let ways = [
            "Start with a blank page and see where it goes.",
            "Open the outline and plan the story first.",
        ];
        let choices = self.choices();
        for (i, way) in ways.into_iter().enumerate() {
            let (label, msg) = choices[2 + i].clone();
            let focused = self.focus == Some(2 + i);
            let choose = button(text(label).size(15))
                .padding([4, 10])
                .on_press(msg)
                .style(move |theme, status| {
                    let mut style = button::text(theme, status);
                    style.border = iced::border::color(if focused { ring } else { rule })
                        .width(if focused { 2 } else { 1 })
                        .rounded(5);
                    style.text_color = if focused { ring } else { ink };
                    style
                });
            all.push(
                row![choose, text(way).size(13)]
                    .spacing(10)
                    .align_y(iced::Center)
                    .into(),
            );
        }
        all
    }
}
