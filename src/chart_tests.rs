use super::*;
use Unit::{Characters, Words};

const TODAY: i64 = 20_000;

fn rows(days: &[(i64, i64, i64)], total: usize) -> Vec<(u64, u64)> {
    let days = days.iter().map(|&(day, start, end)| {
        (
            day,
            Day {
                start,
                end,
                unit: Words,
            },
        )
    });
    let all = history(&days.collect(), TODAY, total, Words);
    assert_eq!(all.len(), 30);
    all.iter().map(|row| (row.wrote, row.total)).collect()
}

#[test]
fn thirty_days_end_today() {
    let all = history(&BTreeMap::new(), TODAY, 0, Words);
    let days: Vec<_> = all.iter().map(|row| row.day).collect();
    assert_eq!(days, (19_971..=20_000).collect::<Vec<_>>());
    assert_eq!(name(days[0], TODAY), "Sep 5");
    assert_eq!(name(days[29], TODAY), "Today");
}
#[test]
fn the_first_day_of_39_words() {
    let all = rows(&[(TODAY, 0, 39)], 39);
    assert!(all[..29].iter().all(|row| *row == (0, 0)));
    assert_eq!(all[29], (39, 39));
    assert_eq!(top(39), 50);
}
#[test]
fn an_empty_history_stays_flat() {
    assert_eq!(rows(&[], 95_383), [(0, 95_383); 30]);
    assert_eq!(rows(&[], 0), [(0, 0); 30]);
    assert_eq!(top(0), 10);
}
#[test]
fn a_missing_day_carries_the_total() {
    let all = rows(&[(TODAY - 3, 100, 140), (TODAY - 1, 140, 150)], 150);
    assert_eq!(all[25], (0, 100));
    assert_eq!(all[26..], [(40, 140), (0, 140), (10, 150), (0, 150)]);
}
#[test]
fn an_old_entry_outside_the_month_is_not_todays_writing() {
    assert_eq!(rows(&[(TODAY - 90, 0, 500)], 500), [(0, 500); 30]);
    // Neither is a day that has not come yet, from a clock that was wrong.
    assert_eq!(rows(&[(TODAY + 1, 0, 500)], 500), [(0, 500); 30]);
}
#[test]
fn words_that_came_from_elsewhere_show_in_todays_total_only() {
    let all = rows(&[(TODAY - 1, 0, 40)], 900);
    assert_eq!(all[28..], [(40, 40), (0, 900)]);
}
#[test]
fn scales_and_short_numbers_are_round() {
    let wanted = [
        (330, 500),
        (500, 500),
        (5_001, 10_000),
        (80_000, 100_000),
        (201, 250),
        (99_999_999, 100_000_000),
    ];
    for (most, scale) in wanted {
        assert_eq!(top(most), scale, "{most}");
    }
    let wanted = [
        (0, "0"),
        (9_999, "9,999"),
        (10_000, "10K"),
        (12_500, "12.5K"),
        (250_000, "250K"),
        (1_200_000, "1.2M"),
        (100_000_000, "100M"),
    ];
    for (number, text) in wanted {
        assert_eq!(short(number), text);
    }
}
#[test]
fn a_day_is_said_in_words() {
    let say = |day, wrote, total| {
        sentence(
            &Row {
                day,
                wrote,
                total,
                unit: Words,
            },
            TODAY,
        )
    };
    assert_eq!(
        say(TODAY, 39, 1_240),
        "39 words · 1,240 total · Fri, Oct 4, today"
    );
    assert_eq!(say(TODAY - 1, 1, 1), "1 word · 1 total · Thu, Oct 3");
    // The last day of a year, and a leap day.
    assert_eq!(say(19_722, 0, 0), "0 words · 0 total · Sun, Dec 31");
    assert_eq!(say(19_782, 0, 0), "0 words · 0 total · Thu, Feb 29");
}
#[test]
fn a_height_stays_inside_the_plot() {
    assert_eq!(height(0, 50, 70.), 0.);
    assert_eq!(height(25, 50, 70.), 35.);
    assert_eq!(height(50, 50, 70.), 70.);
    // A single word can still be seen.
    assert_eq!(height(1, 100_000, 70.), 2.);
}
#[test]
fn the_chart_leaves_out_days_in_the_other_unit() {
    let day = |unit, start, end| Day { start, end, unit };
    let days = [
        (TODAY - 5, day(Words, 100, 140)),
        (TODAY - 3, day(Characters, 700, 900)),
        (TODAY, day(Characters, 900, 1_000)),
    ];
    let all = history(&days.into(), TODAY, 1_000, Characters);
    assert_eq!(start(&all), 25);
    let seen: Vec<_> = all[23..]
        .iter()
        .map(|r| (r.wrote, r.total, r.unit))
        .collect();
    assert_eq!(
        seen,
        [
            (0, 100, Words),
            (40, 140, Words),
            (0, 700, Characters),
            (200, 900, Characters),
            (0, 900, Characters),
            (0, 900, Characters),
            (100, 1_000, Characters),
        ]
    );
    let told = left_out(&all, TODAY).unwrap();
    assert_eq!(
        told,
        "Days up to Sep 29 were counted in words. The chart leaves them out. The table has them."
    );
    assert_eq!(
        sentence(&all[24], TODAY),
        "40 words · 140 total · Sun, Sep 29"
    );
    assert_eq!(
        sentence(&all[26], TODAY),
        "200 characters · 900 total · Tue, Oct 1"
    );
    // Between two units, a day without writing goes with the one before it.
    let mixed = [
        (TODAY - 5, day(Characters, 0, 10)),
        (TODAY - 2, day(Words, 5, 9)),
    ];
    let all = history(&mixed.into(), TODAY, 60, Characters);
    assert_eq!((all[26].total, all[26].unit), (10, Characters));
    assert_eq!(
        (start(&all), all[28].total, all[28].unit),
        (28, 60, Characters)
    );
    // With one unit nothing is left out.
    let all = history(&BTreeMap::new(), TODAY, 60, Characters);
    assert_eq!((start(&all), left_out(&all, TODAY)), (0, None));
}
