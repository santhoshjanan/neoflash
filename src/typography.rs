use crate::markup::Shown;
pub use iced::advanced::graphics::text::editor::Ink;
use iced::advanced::graphics::text::editor::SizedFont;
use iced::{
    Font, Theme,
    advanced::text::{Highlighter, highlighter::Format},
    font::{Style as Slant, Weight},
};
use std::{
    io::{self, Write},
    ops::Range,
    path::Path,
    rc::Rc,
};
use unicode_script::{Script, UnicodeScript};
use unicode_segmentation::UnicodeSegmentation;

pub const ENGLISH: [&str; 4] = ["Georgia", "Times New Roman", "Segoe UI", "Nirmala UI"];
pub const INDIC: [&str; 2] = ["Rachana", "Nirmala UI"];
// One copy in the program, for the screen and for an EPUB of a Malayalam book.
pub static RACHANA: &[u8] = include_bytes!("../assets/Rachana-Regular.ttf");
pub const SIZES: [u16; 8] = [16, 18, 20, 22, 24, 28, 32, 36];

pub fn line_height(english: u16, indic: u16) -> iced::advanced::text::LineHeight {
    iced::advanced::text::LineHeight::Absolute(iced::Pixels(f32::from(english.max(indic)) * 1.65))
}

pub fn decode(data: &str) -> (&'static str, &'static str, u16, u16) {
    let mut lines = data.lines();
    let english = lines.next().unwrap_or_default();
    let indic = lines.next().unwrap_or_default();
    let mut read_size = || {
        lines
            .next()
            .and_then(|s| s.parse().ok())
            .filter(|n| SIZES.contains(n))
    };
    let size = read_size().unwrap_or(22);
    // Earlier versions stored a single shared size.
    let indic_size = read_size().unwrap_or(size);
    (
        ENGLISH
            .into_iter()
            .find(|v| *v == english)
            .unwrap_or(ENGLISH[0]),
        INDIC.into_iter().find(|v| *v == indic).unwrap_or(INDIC[0]),
        size,
        indic_size,
    )
}
pub fn save(dir: &Path, english: &str, indic: &str, size: u16, indic_size: u16) -> io::Result<()> {
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    writeln!(temp, "{english}\n{indic}\n{size}\n{indic_size}")?;
    temp.persist(dir.join("typography.cfg"))?;
    Ok(())
}

pub fn is_indic(c: char) -> bool {
    matches!(
        c.script(),
        Script::Devanagari
            | Script::Bengali
            | Script::Gurmukhi
            | Script::Gujarati
            | Script::Oriya
            | Script::Tamil
            | Script::Telugu
            | Script::Kannada
            | Script::Malayalam
            | Script::Sinhala
    )
}

// Iced applies font spans during shaping. The UTF-8 buffer stays unmodified.
struct Indic {
    font: SizedFont,
    next: usize,
}
impl Highlighter for Indic {
    type Settings = (&'static str, u16);
    type Highlight = SizedFont;
    type Iterator<'a> = std::vec::IntoIter<(Range<usize>, SizedFont)>;
    fn new(&(name, size): &Self::Settings) -> Self {
        Self {
            font: SizedFont {
                font: Font::with_name(name),
                size: iced::Pixels(f32::from(size)),
            },
            next: 0,
        }
    }
    fn update(&mut self, name: &Self::Settings) {
        *self = Self::new(name)
    }
    fn change_line(&mut self, line: usize) {
        self.next = self.next.min(line)
    }
    fn current_line(&self) -> usize {
        self.next
    }
    fn highlight_line(&mut self, line: &str) -> Self::Iterator<'_> {
        self.next += 1;
        let mut runs: Vec<(Range<usize>, SizedFont)> = Vec::new();
        if !line.is_ascii() {
            for (start, cluster) in line.grapheme_indices(true) {
                if !cluster.chars().any(is_indic) {
                    continue;
                }
                let end = start + cluster.len();
                if let Some((range, _)) = runs.last_mut()
                    && range.end == start
                {
                    range.end = end;
                } else {
                    runs.push((start..end, self.font));
                }
            }
        }
        runs.into_iter()
    }
}
// How the page looks: the chosen fonts, and the bold and italic words of each line.
#[derive(Clone)]
pub struct Look {
    pub english: &'static str,
    pub size: u16,
    pub indic: &'static str,
    pub indic_size: u16,
    pub styles: Rc<Vec<Vec<Shown>>>,
    // Changes when another text takes the page, so that it is drawn from its start.
    pub page: usize,
}
impl Look {
    fn fonts(&self) -> (&str, u16, &str, u16, usize) {
        let page = self.page;
        (self.english, self.size, self.indic, self.indic_size, page)
    }
}
impl PartialEq for Look {
    // Every change makes a new list, so the lists need no comparing here.
    fn eq(&self, other: &Self) -> bool {
        self.fonts() == other.fonts() && Rc::ptr_eq(&self.styles, &other.styles)
    }
}
// Italic and bold faces hold letters of these scripts. Anything else would
// show as an empty box in them, so it keeps its regular face.
fn has_faces(c: char) -> bool {
    match c.script() {
        Script::Latin | Script::Greek | Script::Cyrillic => true,
        Script::Common | Script::Inherited => c < '\u{2100}',
        _ => false,
    }
}
// An outline note is soft, and a footnote's number or a flag has the accent.
pub fn colour(ink: Ink, colours: &crate::theme::Palette) -> iced::Color {
    match ink {
        Ink::Page => colours.ink,
        Ink::Soft => colours.soft,
        Ink::Accent => colours.accent,
    }
}
// Draws a page: Indic runs in their own font, and bold and italic in the English one.
pub struct Page {
    look: Look,
    indic: Indic,
}
impl Page {
    fn face(&self, bold: bool, italic: bool) -> SizedFont {
        // Nirmala UI comes without an italic.
        let italic = italic && self.look.english != "Nirmala UI";
        SizedFont {
            font: Font {
                weight: if bold { Weight::Bold } else { Weight::Normal },
                style: if italic { Slant::Italic } else { Slant::Normal },
                ..Font::with_name(self.look.english)
            },
            size: iced::Pixels(f32::from(self.look.size)),
        }
    }
}
impl Page {
    // One font for every digit. Nirmala UI has only ¹, ² and ³.
    fn mark(&self) -> SizedFont {
        let plain = self.face(false, false);
        if self.look.english == "Nirmala UI" {
            return SizedFont {
                font: Font::with_name("Segoe UI"),
                ..plain
            };
        }
        plain
    }
}
impl Highlighter for Page {
    type Settings = Look;
    type Highlight = (SizedFont, Ink);
    type Iterator<'a> = std::vec::IntoIter<(Range<usize>, (SizedFont, Ink))>;
    fn new(look: &Look) -> Self {
        Self {
            look: look.clone(),
            indic: Indic::new(&(look.indic, look.indic_size)),
        }
    }
    fn update(&mut self, look: &Look) {
        if self.look.fonts() != look.fonts() {
            *self = Self::new(look);
            return;
        }
        let (old, new) = (&self.look.styles, &look.styles);
        let same = old.iter().zip(new.iter()).take_while(|(a, b)| a == b);
        self.indic.change_line(same.count());
        self.look = look.clone();
    }
    fn change_line(&mut self, line: usize) {
        self.indic.change_line(line)
    }
    fn current_line(&self) -> usize {
        self.indic.current_line()
    }
    fn highlight_line(&mut self, line: &str) -> Self::Iterator<'_> {
        let shown = self.look.styles.get(self.indic.current_line());
        let shown = shown.cloned().unwrap_or_default();
        let mut runs: Vec<_> = self.indic.highlight_line(line).collect();
        let marks = shown.iter().filter(|style| style.mark);
        let marks = marks.map(|style| (style.range.clone(), self.mark()));
        let marks: Vec<_> = marks.filter(|m| line.get(m.0.clone()).is_some()).collect();
        if shown.iter().any(|style| style.gray) {
            // Every letter of a gray line needs a run, so the gaps get the page's face.
            runs.extend(marks);
            runs.sort_by_key(|(range, _)| range.start);
            let (mut all, mut at) = (Vec::new(), 0);
            for (range, face) in runs {
                if at < range.start {
                    all.push((at..range.start, (self.face(false, false), Ink::Soft)));
                }
                at = range.end;
                all.push((range, (face, Ink::Soft)));
            }
            if at < line.len() {
                all.push((at..line.len(), (self.face(false, false), Ink::Soft)));
            }
            return all.into_iter();
        }
        let mut runs: Vec<_> = runs
            .drain(..)
            .map(|(range, face)| (range, (face, Ink::Page)))
            .collect();
        runs.extend(
            marks
                .into_iter()
                .map(|(range, face)| (range, (face, Ink::Accent))),
        );
        for style in shown.into_iter().filter(|style| !style.mark) {
            let mut last: Option<Range<usize>> = None;
            let face = self.face(style.bold, style.italic);
            let words = line.get(style.range.clone()).unwrap_or_default();
            for (i, cluster) in words.grapheme_indices(true) {
                if !cluster.chars().all(has_faces) {
                    continue;
                }
                let start = style.range.start + i;
                let end = start + cluster.len();
                match &mut last {
                    Some(range) if range.end == start => range.end = end,
                    _ => {
                        runs.extend(last.take().map(|range| (range, (face, Ink::Page))));
                        last = Some(start..end);
                    }
                }
            }
            runs.extend(last.map(|range| (range, (face, Ink::Page))));
        }
        runs.sort_by_key(|(range, _)| range.start);
        runs.into_iter()
    }
}
// One stretch of a line in one face.
pub struct Run {
    pub range: Range<usize>,
    pub face: SizedFont,
    pub ink: Ink,
}
// The same faces for lines that are only read. Every letter is in one run.
pub fn runs(look: &Look, lines: &[&str]) -> Vec<Vec<Run>> {
    let mut page = Page::new(look);
    let plain = page.face(false, false);
    let every = lines.iter().map(|line| {
        let (mut all, mut at) = (Vec::new(), 0);
        for (range, (face, ink)) in page.highlight_line(line) {
            if at < range.start {
                all.push(Run {
                    range: at..range.start,
                    face: plain,
                    ink: Ink::Page,
                });
            }
            at = range.end;
            all.push(Run { range, face, ink });
        }
        if at < line.len() {
            all.push(Run {
                range: at..line.len(),
                face: plain,
                ink: Ink::Page,
            });
        }
        all
    });
    every.collect()
}
pub fn format(&(font, ink): &(SizedFont, Ink), theme: &Theme) -> Format<Font> {
    let night = *theme != Theme::Light;
    Format {
        color: (ink != Ink::Page).then(|| colour(ink, &crate::theme::palette(night))),
        font: Some(font.font),
    }
}

#[cfg(test)]
#[path = "typography_tests.rs"]
mod tests;
