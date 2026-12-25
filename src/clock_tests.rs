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
#[test]
fn a_moment_is_shown_on_the_writers_clock() {
    let (moment, clock) = (moment(), now());
    let (day, hour, _) = local(moment);
    // The hour may turn between the two.
    let hours = |day: i64, hour: u8| day * 24 + i64::from(hour);
    let apart = hours(day, hour) - hours(clock.day, clock.hour);
    assert!((-1..=1).contains(&apart), "{apart}");
    // No zone is a whole day away, and minutes go by together.
    for at in [0, 1_798_114_445_678, 1_782_000_000_000] {
        let (day, hour, minute) = local(at);
        let shown = (day * 24 + i64::from(hour)) * 60 + i64::from(minute);
        assert!((shown - at / 60_000).abs() <= 14 * 60, "{at}");
        assert_eq!((shown - at / 60_000) % 15, 0, "{at}");
    }
}
#[test]
fn a_time_is_said_with_its_half_of_the_day() {
    for (hour, minute, said) in [
        (0, 5, "12:05 AM"),
        (9, 40, "9:40 AM"),
        (12, 0, "12:00 PM"),
        (22, 14, "10:14 PM"),
    ] {
        assert_eq!(time((0, hour, minute)), said);
    }
}
