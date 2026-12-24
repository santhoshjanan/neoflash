use super::*;

fn back_again(day: i64) -> Change {
    Change::Returned { day, sprint: 0 }
}

fn words(text: &str) -> usize {
    count(text, Unit::Words)
}
fn characters(text: &str) -> usize {
    count(text, Unit::Characters)
}

// Goes through changes from a story of `total` that nobody wrote in today.
fn after(total: usize, changes: &[(usize, Change)], unit: Unit) -> (i64, Day) {
    let (mut day, mut total) = (None, total);
    for (now, change) in changes {
        day = Some(turn(day, total, *now, *change, unit).0);
        total = *now;
    }
    let day = day.unwrap();
    (day.credit(), day)
}
#[test]
fn typing_after_a_cut_counts_in_full() {
    use Change::Typed;
    let changes = [(105, Typed), (96, Typed), (98, Typed)];
    let day = Day { start: 96, end: 98 };
    assert_eq!(after(100, &changes, Unit::Words), (2, day));
    let more = [&changes[..], &[(101, Typed)]].concat();
    let day = Day {
        start: 96,
        end: 101,
    };
    assert_eq!(after(100, &more, Unit::Words), (5, day));
}
#[test]
fn a_large_paste_earns_nothing() {
    for (unit, size, credit) in [
        (Unit::Words, 99, 99),
        (Unit::Words, 100, 0),
        (Unit::Characters, 399, 399),
        (Unit::Characters, 400, 0),
    ] {
        let (day, _) = after(50, &[(50 + size, Change::Pasted(size))], unit);
        assert_eq!(day, credit, "{size} {unit:?}");
    }
    // It leaves what was there, also when it takes the place of other words.
    let changes = [(60, Change::Typed), (155, Change::Pasted(100))];
    assert_eq!(after(50, &changes, Unit::Words).0, 10);
}
#[test]
fn what_returns_gives_back_only_what_it_took() {
    // Five words written today, and a hundred older ones cut.
    let (day, gained) = turn(None, 100, 105, Change::Typed, Unit::Words);
    let (day, lost) = turn(Some(day), 105, 5, Change::Typed, Unit::Words);
    assert_eq!((gained, lost, day.credit()), (5, -5, 0));
    let (day, back) = turn(Some(day), 5, 105, back_again(-lost), Unit::Words);
    assert_eq!((back, day.credit()), (5, 5));
    let (day, back) = turn(Some(day), 105, 100, back_again(-gained), Unit::Words);
    assert_eq!(
        (back, day),
        (
            -5,
            Day {
                start: 100,
                end: 100
            }
        )
    );
}
#[test]
fn words_from_elsewhere_move_the_start() {
    let changes = [(12, Change::Typed), (312, Change::Elsewhere)];
    let day = Day {
        start: 310,
        end: 312,
    };
    assert_eq!(after(10, &changes, Unit::Words), (2, day));
    // The story also changed while nobody was looking.
    let (day, gained) = turn(Some(day), 500, 501, Change::Typed, Unit::Words);
    assert_eq!(
        (gained, day),
        (
            1,
            Day {
                start: 498,
                end: 501
            }
        )
    );
}
#[test]
fn a_corrupt_day_counts_as_none() {
    use serde_json::json;
    let good = json!({"start": 100, "end": 139});
    assert_eq!(
        Day::read(&good),
        Some(Day {
            start: 100,
            end: 139
        })
    );
    assert_eq!(
        Day {
            start: 100,
            end: 139
        }
        .write(),
        good
    );
    let less = json!({"start": -3, "end": -5});
    assert_eq!(Day::read(&less).unwrap().credit(), 0);
    for bad in [
        json!(null),
        json!(5),
        json!({"start": 1}),
        json!({"start": "1", "end": 2}),
    ] {
        assert_eq!(Day::read(&bad), None, "{bad}");
    }
    let vast = json!({"start": i64::MIN, "end": i64::MAX});
    assert!(Day::read(&vast).is_none_or(|day| day.credit() >= 0));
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
