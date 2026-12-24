use iced::advanced::graphics::text::editor::SizedFont;
use iced::{
    Font, Theme,
    advanced::text::{Highlighter, highlighter::Format},
};
use std::{
    io::{self, Write},
    ops::Range,
    path::Path,
};
use unicode_script::{Script, UnicodeScript};
use unicode_segmentation::UnicodeSegmentation;

pub const ENGLISH: [&str; 4] = ["Georgia", "Times New Roman", "Segoe UI", "Nirmala UI"];
pub const INDIC: [&str; 2] = ["Rachana", "Nirmala UI"];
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
pub struct Indic {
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
pub fn format(font: &SizedFont, _: &Theme) -> Format<Font> {
    Format {
        color: None,
        font: Some(font.font),
    }
}

#[cfg(test)]
#[path = "typography_tests.rs"]
mod tests;
