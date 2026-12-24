// How much was written.
// Rules follow reference/neo at d01b351, app/core.js (MIT, Hugh Howey).
use crate::marks::BOUNDS;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Words,
    #[cfg_attr(not(test), expect(dead_code, reason = "Options offers it in Task 43"))]
    Characters,
}
fn is_mark(c: char) -> bool {
    BOUNDS.partition_point(|bound| *bound <= u32::from(c)) % 2 == 1
}
// Space as JavaScript has it.
fn is_space(c: char) -> bool {
    c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}')
}
// Thai, Lao, Burmese and Khmer put no spaces between words.
fn is_unspaced(c: char) -> bool {
    matches!(c, '\u{e00}'..='\u{eff}' | '\u{1000}'..='\u{109f}' | '\u{1780}'..='\u{17ff}')
}
pub fn count(text: &str, unit: Unit) -> usize {
    match unit {
        // NEO parts these with a dictionary, so its number is another one.
        Unit::Words if text.chars().any(is_unspaced) => text.unicode_words().count(),
        // A word holds a letter or a digit, so a dash between spaces is none.
        Unit::Words => {
            let pieces = text.split(is_space);
            pieces.filter(|p| p.contains(char::is_alphanumeric)).count()
        }
        Unit::Characters => {
            let unseen = |c| matches!(c, '\u{200b}'..='\u{200d}' | '\u{2060}' | '\u{ad}');
            let seen = |c: &char| !is_space(*c) && !unseen(*c) && !is_mark(*c);
            text.chars().filter(seen).count()
        }
    }
}
#[cfg(test)]
#[path = "progress_tests.rs"]
mod tests;
