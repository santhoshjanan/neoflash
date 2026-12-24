use super::*;

fn at(date: &str, hour: u8) -> Now {
    Now {
        day: day(date).unwrap(),
        hour,
    }
}
fn writing(date: &str, hour: u8, ends: u8) -> String {
    name(writing_day(at(date, hour), ends))
}

#[test]
fn a_day_ends_at_the_chosen_hour() {
    assert_eq!(writing("2026-12-24", 0, 0), "2026-12-24");
    assert_eq!(writing("2026-12-24", 2, 3), "2026-12-23");
    assert_eq!(writing("2026-12-24", 3, 3), "2026-12-24");
    assert_eq!(writing("2026-12-24", 22, 23), "2026-12-23");
    assert_eq!(writing("2026-12-24", 23, 23), "2026-12-24");
}
#[test]
fn the_year_turns() {
    assert_eq!(writing("2027-01-01", 1, 3), "2026-12-31");
    assert_eq!(writing("2028-03-01", 1, 3), "2028-02-29");
}
#[test]
fn names_go_both_ways() {
    for (date, days) in [
        ("1970-01-01", 0),
        ("1969-12-31", -1),
        ("2000-02-29", 11_016),
    ] {
        assert_eq!(day(date), Some(days));
        assert_eq!(name(days), date);
    }
    for days in -800_000..800_000 {
        let text = name(days);
        if text.len() == 10 && !text.starts_with('-') {
            assert_eq!(day(&text), Some(days), "{text}");
        }
    }
}
#[test]
fn a_wrong_name_is_no_day() {
    for text in [
        "2026-02-30",
        "2026-13-01",
        "2026-1-1",
        "2026-12-24 ",
        "x",
        "",
        "+026-12-24",
    ] {
        assert_eq!(day(text), None, "{text:?}");
    }
}
#[test]
fn the_computer_tells_a_local_time() {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let utc = i64::try_from(seconds / 3600).unwrap();
    let now = now();
    assert!(now.hour < 24);
    // No place is more than 14 hours from UTC.
    assert!((now.day * 24 + i64::from(now.hour) - utc).abs() <= 15);
}
