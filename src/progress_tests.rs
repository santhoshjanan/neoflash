use super::*;

fn words(text: &str) -> usize {
    count(text, Unit::Words)
}
fn characters(text: &str) -> usize {
    count(text, Unit::Characters)
}

// The numbers in these tests are what NEO's own wordsOf and countChars give.
#[test]
fn words_are_counted_as_neo_counts_them() {
    for (text, expected) in [
        ("", 0),
        ("  \n ", 0),
        ("well-known", 1),
        ("don’t stop", 2),
        ("« oui »", 1),
        ("end — start", 2),
        ("3.14 …", 1),
        ("ക്ഷ ജ്ഞ", 2),
        ("one\u{feff}two", 2),
        ("a\u{85}b", 1),
    ] {
        assert_eq!(words(text), expected, "{text:?}");
    }
}
#[test]
fn a_paragraph_end_parts_two_words() {
    assert_eq!(words("the end.\nNext"), 3);
}
// NEO parts these with a dictionary. NeoFlash has none and keeps its own rule.
#[test]
fn a_script_without_spaces_is_not_one_long_word() {
    for text in ["ภาษาไทย", "ພາສາລາວ", "မြန်မာ", "ភាសាខ្មែរ"]
    {
        assert!(words(text) > 1, "{text}");
    }
}
#[test]
fn characters_leave_out_marks_and_spaces() {
    for (text, expected) in [
        ("", 0),
        ("മലയാളം", 4),
        ("ക്ഷ", 2),
        ("😀", 1),
        ("👍🏽", 2),
        ("👨\u{200d}👩\u{200d}👧", 3),
        ("e\u{301}", 1),
        ("か\u{3099}", 1),
        ("ﾊﾞ", 2),
        ("กำ", 2),
        ("a b\u{200b}c\u{ad}\u{2060}\u{feff}d\n", 4),
        ("Hello, world.", 12),
    ] {
        assert_eq!(characters(text), expected, "{text:?}");
    }
}
#[test]
fn every_combining_mark_is_known() {
    let marks = (0..=0x10_ffff)
        .filter_map(char::from_u32)
        .filter(|c| is_mark(*c));
    assert_eq!(marks.count(), 2_543);
}
#[test]
fn a_chapter_and_a_text_file_count_the_same() {
    let text = "A well-known end — start.";
    let chapter = crate::markup::Chapter::parse(&format!("<p>{text}</p>")).unwrap();
    let mut file = crate::editor::Editor::new(text);
    assert_eq!((chapter.words(), file.words), (4, 4));
    let more = iced::widget::text_editor::Edit::Paste("so-so ".to_owned().into());
    file.apply(iced::widget::text_editor::Action::Edit(more));
    assert_eq!(file.words, 5);
}
