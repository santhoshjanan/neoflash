use super::*;
use crate::shelf::tests::{Desk, focused, labels, press, set_up, type_in};
use crate::studio::tests::drawn;
use keyboard::key::Named;
use progress::Unit;
use std::fs;

const EXPLORER: &str = "Explorer: blank page";
const ARCHITECT: &str = "Architect: outline first";
const PAGES: &str = "Chapter notes pages";
const NOTES: &str = "Footnotes";

fn list(desk: &Desk) -> std::path::PathBuf {
    desk.root.path().join("NeoFlash/My Library/library.json")
}
fn seed(desk: &Desk) -> serde_json::Value {
    serde_json::from_slice(&fs::read(list(desk)).unwrap()).unwrap()
}
fn options(app: &mut App) {
    let _ = app.update(Msg::Chosen("O&ptions…".into()));
}

#[test]
fn the_writing_style_is_saved_and_no_book_moves() {
    let desk = Desk::new();
    let mut app = set_up(&desk);
    let _ = app.update(Msg::New);
    let _ = app.update(Msg::Shelf);
    let shelves = seed(&desk)["shelves"].clone();
    options(&mut app);
    assert_eq!(
        labels(&app),
        [
            format!("• {EXPLORER}"),
            ARCHITECT.into(),
            "• Words".into(),
            "Characters".into(),
            PAGES.into(),
            NOTES.into(),
            "Done".into()
        ]
    );
    press(&mut app, Named::Tab);
    press(&mut app, Named::Enter);
    let _ = app.update(Msg::Released);
    assert_eq!(seed(&desk)["writingStyle"], "plotter");
    assert_eq!(seed(&desk)["shelves"], shelves);
    assert_eq!(focused(&app), format!("• {ARCHITECT}"));
    let _ = app.view();
}
#[test]
fn stored_features_and_unknown_keys_are_kept() {
    let desk = Desk::new();
    let mut app = set_up(&desk);
    let mut before = seed(&desk);
    before["features"] = serde_json::json!({ "goals": true });
    before["mine"] = 7.into();
    before["writingStyle"] = "plotter".into();
    fs::write(list(&desk), before.to_string()).unwrap();
    options(&mut app);
    assert!(labels(&app).contains(&format!("• {ARCHITECT}")));
    let _ = app.update(Msg::WritingStyle(false));
    before["writingStyle"] = "pantser".into();
    assert_eq!(seed(&desk), before);
}
#[test]
fn a_failed_save_offers_retry() {
    let desk = Desk::new();
    let mut app = set_up(&desk);
    options(&mut app);
    let mut rights = fs::metadata(list(&desk)).unwrap().permissions();
    rights.set_readonly(true);
    fs::set_permissions(list(&desk), rights.clone()).unwrap();
    let _ = app.update(Msg::WritingStyle(true));
    assert!(labels(&app).contains(&"Retry".to_owned()));
    assert!(
        matches!(&app.ask, Some(Ask::Options { failed: Some(why), .. }) if why.contains("read-only"))
    );
    let _ = app.view();
    #[allow(clippy::permissions_set_readonly_false)]
    rights.set_readonly(false);
    fs::set_permissions(list(&desk), rights).unwrap();
    let _ = app.update(Msg::WritingStyle(true));
    assert!(!labels(&app).contains(&"Retry".to_owned()));
    assert_eq!(seed(&desk)["writingStyle"], "plotter");
}
#[test]
fn escape_returns_the_caret() {
    let desk = Desk::new();
    let mut app = set_up(&desk);
    let _ = app.update(Msg::New);
    let _ = app.update(Msg::Story);
    type_in(&mut app, "ab");
    options(&mut app);
    assert!(app.ask.is_some() && !app.typing());
    press(&mut app, Named::Escape);
    assert!(app.ask.is_none() && app.typing());
    type_in(&mut app, "c");
    assert_eq!(app.editor.text(), "abc");
    // On the Bookshelf the focus goes back to where it was.
    let _ = app.update(Msg::Shelf);
    press(&mut app, Named::Tab);
    let was = focused(&app);
    options(&mut app);
    press(&mut app, Named::Escape);
    assert_eq!(focused(&app), was);
}
#[test]
fn options_needs_a_library_and_says_when_it_cannot_have_one() {
    let desk = Desk::new();
    let mut app = desk.launch();
    let _ = app.update(Msg::Options);
    let _ = app.update(Msg::WritingStyle(true));
    assert!(app.ask.is_none());
    app.own_home = Some(desk.root.path().join("NeoFlash"));
    desk.file("NeoFlash/My Library", "in the way");
    let _ = app.update(Msg::Options);
    assert!(matches!(app.ask, Some(Ask::NotMade(_))));
}
#[test]
fn other_features_are_kept() {
    let desk = Desk::new();
    let mut app = set_up(&desk);
    let mut all = seed(&desk);
    all["features"] = serde_json::json!({ "vim": true, "cards": false, "mine": [1] });
    fs::write(list(&desk), all.to_string()).unwrap();
    options(&mut app);
    assert!(!app.chapter_notes && labels(&app).contains(&PAGES.to_owned()));
    let about = "A notes page for each chapter, beside the book\u{2019}s own.";
    assert!(has(&app, about));
    for _ in 0..4 {
        press(&mut app, Named::Tab);
    }
    assert_eq!(focused(&app), PAGES);
    press(&mut app, Named::Enter);
    let _ = app.update(Msg::Released);
    assert_eq!(focused(&app), format!("• {PAGES}"));
    all["features"]["notesPages"] = true.into();
    assert!(app.chapter_notes && seed(&desk) == all);
    press(&mut app, Named::Space);
    let _ = app.update(Msg::Released);
    all["features"]["notesPages"] = false.into();
    assert!(!app.chapter_notes && seed(&desk) == all);
    // Another window may have turned it on.
    let _ = app.update(Msg::Stay);
    all["features"]["notesPages"] = true.into();
    fs::write(list(&desk), all.to_string()).unwrap();
    options(&mut app);
    assert!(labels(&app).contains(&format!("• {PAGES}")));
    // Without the dialog nothing changes.
    let _ = app.update(Msg::Stay);
    let _ = app.update(Msg::NotesPages(false));
    assert!(app.chapter_notes && seed(&desk) == all);
}
#[test]
fn footnotes_are_turned_on_in_options() {
    let desk = Desk::new();
    let mut app = set_up(&desk);
    let mut all = seed(&desk);
    options(&mut app);
    assert!(!app.footnotes && has(&app, "Numbered notes at the foot of the page."));
    // Each choice is on the screen once.
    for label in labels(&app) {
        let shown = drawn(&app).into_iter().filter(|line| *line == label);
        assert_eq!(shown.count(), 1, "{label}");
    }
    for _ in 0..5 {
        press(&mut app, Named::Tab);
    }
    assert_eq!(focused(&app), NOTES);
    press(&mut app, Named::Enter);
    let _ = app.update(Msg::Released);
    assert_eq!(focused(&app), format!("• {NOTES}"));
    all["features"]["footnotes"] = true.into();
    assert!(app.footnotes && !app.chapter_notes && seed(&desk) == all);
    // It is still so after a restart.
    drop(app);
    let home = desk.root.path().join("NeoFlash");
    let mut app = App::resume_in(&desk.settings(), Some(home)).unwrap();
    assert!(app.footnotes);
    // One that cannot be saved is tried again.
    crate::aside::tests::read_only(&list(&desk), true);
    options(&mut app);
    let _ = app.update(Msg::Footnotes(false));
    assert!(app.footnotes);
    crate::aside::tests::read_only(&list(&desk), false);
    app.focus = Some(6);
    press(&mut app, Named::Enter);
    all["features"]["footnotes"] = false.into();
    assert!(!app.footnotes && seed(&desk) == all);
}
#[test]
fn an_option_that_cannot_be_saved_says_so() {
    let desk = Desk::new();
    let mut app = set_up(&desk);
    options(&mut app);
    let before = seed(&desk);
    crate::aside::tests::read_only(&list(&desk), true);
    let _ = app.update(Msg::NotesPages(true));
    assert!(!app.chapter_notes && seed(&desk) == before);
    let why = |app: &App| {
        let all = drawn(app);
        all.iter().any(|l| l.starts_with("Options not saved · "))
    };
    assert!(why(&app));
    assert_eq!(labels(&app)[4..], [PAGES, NOTES, "Retry", "Done"]);
    crate::aside::tests::read_only(&list(&desk), false);
    app.focus = Some(6);
    press(&mut app, Named::Enter);
    let _ = app.update(Msg::Released);
    assert!(app.chapter_notes && !why(&app));
    assert_eq!(focused(&app), format!("• {PAGES}"));
    assert_eq!(seed(&desk)["features"]["notesPages"], true);
    // What is there in its place is never written over.
    let mut odd = seed(&desk);
    odd["features"] = "all".into();
    fs::write(list(&desk), odd.to_string()).unwrap();
    let _ = app.update(Msg::NotesPages(false));
    assert!(why(&app) && seed(&desk) == odd);
}
const WORDS: Unit = Unit::Words;
const CHARS: Unit = Unit::Characters;
// 20,000 days after 1970-01-01.
const DAY: &str = "2024-10-04";
thread_local! {
    static TODAY: std::cell::Cell<i64> = const { std::cell::Cell::new(20_000) };
}
// A writer in the first chapter of their own book.
fn begin(desk: &Desk) -> App {
    TODAY.set(20_000);
    let mut app = set_up(desk);
    app.clock = || Now {
        day: TODAY.get(),
        hour: 12,
    };
    let _ = app.update(Msg::New);
    let _ = app.update(Msg::Story);
    app
}
fn count(app: &mut App, unit: Unit) {
    options(app);
    let _ = app.update(Msg::Count(unit));
}
fn sure(app: &mut App) {
    let _ = app.update(Msg::CountSure);
    let _ = app.update(Msg::Stay);
}
fn book(app: &App) -> serde_json::Value {
    let open = app.book.as_ref().unwrap();
    let file = open.dir.join(&open.folder).join("book.json");
    serde_json::from_slice(&fs::read(file).unwrap()).unwrap()
}
fn has(app: &App, words: &str) -> bool {
    drawn(app).iter().any(|line| line == words)
}
const STORY: &str = "Your story is recounted now. The writing does not change.";

#[test]
fn with_nothing_to_lose_the_count_changes_at_once() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    options(&mut app);
    let all = labels(&app);
    assert_eq!(all[2..], ["• Words", "Characters", PAGES, NOTES, "Done"]);
    for _ in 0..3 {
        press(&mut app, Named::Tab);
    }
    press(&mut app, Named::Enter);
    let _ = app.update(Msg::Released);
    assert_eq!(app.unit, CHARS);
    assert_eq!(seed(&desk)["countUnit"], "chars");
    assert_eq!(
        labels(&app)[2..],
        ["Words", "• Characters", PAGES, NOTES, "Done"]
    );
    assert_eq!(focused(&app), "• Characters");
    // The same again asks nothing.
    let _ = app.update(Msg::Count(CHARS));
    assert!(matches!(app.ask, Some(Ask::Options { .. })));
    // It is still so after a restart.
    let _ = app.update(Msg::Close);
    drop(app);
    let home = desk.root.path().join("NeoFlash");
    let app = App::resume_in(&desk.settings(), Some(home)).unwrap();
    assert_eq!(app.unit, CHARS);
}
#[test]
fn changing_count_asks_first() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    type_in(&mut app, "aaaa bbbb cccc");
    count(&mut app, CHARS);
    assert_eq!(labels(&app), ["Cancel", "Count characters"]);
    assert_eq!(focused(&app), "Cancel");
    assert_eq!(app.unit, WORDS);
    let today = "Today’s 3 words become 12 characters.";
    let past = "Past days keep the numbers they have, counted in words.";
    let daily = "Your daily goal stays 500, now counted in characters.";
    let whole = "Your book goal stays 80,000, now counted in characters.";
    let sprint = "Your running sprint ends.";
    let lines = |app: &App| {
        let all = [STORY, today, daily, whole, past, sprint];
        all.map(|line| has(app, line))
    };
    assert!(has(&app, "Count characters instead?"));
    assert_eq!(lines(&app), [true, true, false, false, false, false]);
    let _ = app.update(Msg::Stay);
    let _ = app.update(Msg::Stay);
    // Everything there is to say.
    TODAY.set(20_001);
    let _ = app.update(Msg::Goals);
    let _ = app.update(Msg::Typed(0, "500".into()));
    let _ = app.update(Msg::Typed(1, "80,000".into()));
    let _ = app.update(Msg::Typed(2, "50".into()));
    let _ = app.update(Msg::SprintStart);
    type_in(&mut app, " d");
    count(&mut app, CHARS);
    assert!(has(&app, "Today’s 1 word becomes 3 characters."));
    assert_eq!(lines(&app), [true, false, true, true, true, true]);
    sure(&mut app);
    assert!(app.sprint().is_none() && app.said.is_none());
    assert_eq!((app.unit, app.daily_goal), (CHARS, 500));
    assert_eq!(book(&app)["wordGoal"], 80_000);
    // On the Bookshelf only the daily goal is left to ask about.
    let _ = app.update(Msg::Shelf);
    count(&mut app, WORDS);
    let daily = "Your daily goal stays 500, now counted in words.";
    assert!(has(&app, "Count words instead?") && has(&app, daily));
    assert!(!has(&app, STORY));
    assert_eq!(labels(&app), ["Cancel", "Count words"]);
}
#[test]
fn cancel_keeps_words() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    type_in(&mut app, "one two three");
    let _ = app.update(Msg::Save);
    let before = (seed(&desk), book(&app));
    for key in [Named::Enter, Named::Escape] {
        count(&mut app, CHARS);
        press(&mut app, key);
        let _ = app.update(Msg::Released);
        // Back in Options, where it was.
        assert_eq!(focused(&app), "Characters");
        let _ = app.update(Msg::Stay);
        assert!(app.typing() && app.unit == WORDS);
        assert_eq!((app.words(), app.today()), (3, 3));
    }
    assert_eq!((seed(&desk), book(&app)), before);
}
#[test]
fn today_is_recounted_without_credit() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    // Thirty old words of nine letters, and ten new ones of five.
    TODAY.set(19_999);
    type_in(&mut app, &"ninechars ".repeat(30));
    TODAY.set(20_000);
    type_in(&mut app, &"fives ".repeat(10));
    count(&mut app, CHARS);
    sure(&mut app);
    // A quarter of the story, as it was.
    assert_eq!((app.words(), app.today()), (320, 80));
    type_in(&mut app, "ab cd");
    assert_eq!((app.words(), app.today()), (324, 84));
    let _ = app.update(Msg::Undo);
    assert_eq!(app.today(), 80);
    count(&mut app, WORDS);
    sure(&mut app);
    assert_eq!((app.words(), app.today()), (40, 10));
}
#[test]
fn a_day_keeps_its_unit_in_the_book() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    type_in(&mut app, "aaaa bbbb");
    let _ = app.update(Msg::Save);
    let words = serde_json::json!({"start": 0, "end": 2});
    assert_eq!(book(&app)["dailyCounts"][DAY], words);
    TODAY.set(20_001);
    type_in(&mut app, " cccc");
    // The change is written by itself, with the page.
    count(&mut app, CHARS);
    sure(&mut app);
    assert!(!app.dirty);
    let all = book(&app);
    assert_eq!(all["dailyCounts"][DAY], words);
    let day = serde_json::json!({"start": 8, "end": 12, "unit": "chars"});
    assert_eq!(all["dailyCounts"]["2024-10-05"], day);
    assert_eq!(all["wordCount"], 12);
    // Read again, each day is what it was.
    let open = app.book.as_ref().unwrap();
    let (id, folder) = (open.owner, open.folder.clone());
    let _ = app.update(Msg::Shelf);
    let _ = app.update(Msg::OpenCopied(id, folder));
    assert_eq!((app.words(), app.today()), (12, 4));
    let days = app.book.as_ref().unwrap().tally.days();
    let units: Vec<_> = days.values().map(|day| day.unit).collect();
    assert_eq!(units, [WORDS, CHARS]);
    // Also after a restart, with words that were not in the file yet.
    type_in(&mut app, " dd");
    app.store.as_ref().unwrap().write(&app.draft()).unwrap();
    let clock = app.clock;
    drop(app);
    let home = desk.root.path().join("NeoFlash");
    let mut app = App::resume_in(&desk.settings(), Some(home)).unwrap();
    app.clock = clock;
    app.load_goals();
    app.count(progress::Change::Typed);
    assert_eq!((app.words(), app.today()), (14, 6));
}
#[test]
fn undo_after_changing_count_adds_no_old_numbers() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    type_in(&mut app, &"old ".repeat(100));
    type_in(&mut app, "aaaa bbbb");
    assert_eq!(app.today(), 2);
    count(&mut app, CHARS);
    sure(&mut app);
    // Eight letters of 308, for two words of 102, is six.
    assert_eq!((app.words(), app.today()), (308, 6));
    let mut seen = Vec::new();
    for msg in [Msg::Undo, Msg::Redo, Msg::Undo, Msg::Undo, Msg::Redo] {
        let _ = app.update(msg);
        seen.push(app.today());
    }
    // The large paste earned nothing, and still does not.
    assert_eq!(seen, [0, 8, 0, 0, 0]);
    // A cut from before is forgotten.
    type_in(&mut app, "cccc");
    let _ = app.update(Msg::Edit(text_editor::Action::SelectAll));
    let _ = app.update(Msg::Cut);
    count(&mut app, WORDS);
    let _ = app.update(Msg::CountSure);
    let _ = app.update(Msg::Stay);
    let open = app.book.as_ref().unwrap();
    assert!(!open.tally.remembers_a_cut());
}
#[test]
fn a_count_that_cannot_be_saved_keeps_words_and_offers_retry() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    type_in(&mut app, "aaaa bbbb");
    let _ = app.update(Msg::Save);
    let before = book(&app);
    let mut rights = fs::metadata(list(&desk)).unwrap().permissions();
    rights.set_readonly(true);
    fs::set_permissions(list(&desk), rights.clone()).unwrap();
    count(&mut app, CHARS);
    let _ = app.update(Msg::CountSure);
    assert_eq!((app.unit, app.words(), app.today()), (WORDS, 2, 2));
    assert_eq!(book(&app), before);
    assert_eq!(
        labels(&app)[2..],
        ["• Words", "Characters", PAGES, NOTES, "Retry", "Done"]
    );
    let failed = |app: &App| {
        drawn(app)
            .iter()
            .any(|l| l.starts_with("Options not saved · "))
    };
    assert!(failed(&app));
    #[allow(clippy::permissions_set_readonly_false)]
    rights.set_readonly(false);
    fs::set_permissions(list(&desk), rights).unwrap();
    // It was answered already, so Retry does not ask again.
    let at = labels(&app).iter().position(|l| l == "Retry");
    app.focus = at;
    press(&mut app, Named::Enter);
    let _ = app.update(Msg::Released);
    assert_eq!((app.unit, app.words(), app.today()), (CHARS, 8, 8));
    assert!(!failed(&app) && !labels(&app).contains(&"Retry".into()));
    assert_eq!(focused(&app), "• Characters");
}
#[test]
fn another_window_may_have_changed_the_count() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    type_in(&mut app, "aaaa bbbb");
    let _ = app.update(Msg::Save);
    let before = book(&app);
    TODAY.set(20_001);
    let mut all = seed(&desk);
    all["countUnit"] = "chars".into();
    fs::write(list(&desk), all.to_string()).unwrap();
    let _ = app.update(Msg::Goals);
    assert_eq!((app.unit, app.words(), app.today()), (CHARS, 8, 0));
    // Looking writes nothing.
    assert_eq!(book(&app), before);
    // The end of a day can also bring back a day in the other unit.
    let _ = app.update(Msg::Stay);
    let _ = app.update(Msg::DayEnds(false));
    assert_eq!(app.today(), 8);
    type_in(&mut app, "c");
    assert_eq!(app.today(), 9);
}
#[test]
fn every_label_follows_the_unit() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    TODAY.set(19_998);
    type_in(&mut app, "word ");
    TODAY.set(20_000);
    count(&mut app, CHARS);
    sure(&mut app);
    type_in(&mut app, "aa bb");
    assert!(has(&app, "8 characters"));
    let _ = app.update(Msg::Goals);
    for line in ["total characters", "today", "characters"] {
        assert!(has(&app, line), "{line}");
    }
    assert!(has(&app, "4 characters · 8 total · Fri, Oct 4, today"));
    let left =
        "Days up to Oct 2 were counted in words. The chart leaves them out. The table has them.";
    assert!(has(&app, left));
    // The chart stops at its first day.
    press(&mut app, Named::Home);
    assert!(has(&app, "0 characters · 4 total · Thu, Oct 3"));
    press(&mut app, Named::ArrowLeft);
    assert!(has(&app, "0 characters · 4 total · Thu, Oct 3"));
    let _ = app.update(Msg::GoalTable);
    assert!(has(&app, "1 word") && has(&app, "4 characters"));
    assert_eq!(app.hints(), ["2,000", "100,000"]);
    let _ = app.update(Msg::Typed(2, "50".into()));
    let _ = app.update(Msg::SprintStart);
    let _ = app.update(Msg::Goals);
    assert!(has(&app, "0 / 50 characters · less than a minute"));
    let _ = app.update(Msg::Stay);
    // 399 letters are typing, and 400 are not.
    type_in(&mut app, &"a".repeat(400));
    assert_eq!((app.today(), app.sprint().is_some()), (4, true));
    type_in(&mut app, &"a".repeat(399));
    let said = "Sprint finished: 399 characters in less than a minute.";
    assert_eq!((app.today(), app.said.as_deref()), (403, Some(said)));
    // A text file too.
    let file = desk.file("one.txt", "one");
    crate::shelf::tests::open(&mut app, &file);
    assert!(drawn(&app).iter().any(|line| line.ends_with(" characters")));
    count(&mut app, WORDS);
    assert!(matches!(app.ask, Some(Ask::Options { .. })));
    assert_eq!(app.hints(), ["500", "80,000"]);
}
