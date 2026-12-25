use super::*;
use crate::{
    shelf::tests::{Desk, focused, labels, open, press, set_up, type_in},
    studio::tests::drawn,
};
use iced::widget::text_editor::{Action, Cursor, Edit, Motion, Position};
use keyboard::key::Named;
use std::cell::Cell;

thread_local! {
    static START: Instant = Instant::now();
    static SECONDS: Cell<u64> = const { Cell::new(0) };
    static DAY: Cell<i64> = const { Cell::new(20_000) };
}
fn wait(seconds: u64) {
    SECONDS.set(SECONDS.get() + seconds);
}
// A writer in the first chapter of their own book.
fn begin(desk: &Desk) -> App {
    DAY.set(20_000);
    let mut app = set_up(desk);
    app.clock = || Now {
        day: DAY.get(),
        hour: 12,
    };
    app.instant = || START.with(|start| *start) + Duration::from_secs(SECONDS.get());
    let _ = app.update(Msg::New);
    let _ = app.update(Msg::Story);
    app
}
fn start(app: &mut App, target: &str) {
    let _ = app.update(Msg::Goals);
    let _ = app.update(Msg::Typed(2, target.into()));
    press(app, Named::Enter);
    let _ = app.update(Msg::Released);
}
fn sprinting(desk: &Desk, target: &str) -> App {
    let mut app = begin(desk);
    start(&mut app, target);
    assert!(app.ask.is_none() && app.typing());
    app
}
fn written(app: &App) -> Option<i64> {
    let sprint = app.book.as_ref()?.tally.sprint.as_ref()?;
    Some(sprint.written)
}
fn shows(app: &App, words: &str) -> bool {
    drawn(app).iter().any(|line| line == words)
}
fn many(times: usize) -> String {
    "word ".repeat(times)
}
fn select(app: &mut App, from: (usize, usize), to: (usize, usize)) {
    let at = |(line, column)| Position { line, column };
    app.editor.content.move_to(Cursor {
        position: at(to),
        selection: Some(at(from)),
    });
}
fn act(app: &mut App, action: Action) {
    let _ = app.update(Msg::Edit(action));
}

#[test]
fn a_sprint_of_49_is_refused() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    const SHORT: &str = "Choose a target of at least 50.";
    let _ = app.update(Msg::Goals);
    assert!(!shows(&app, SHORT));
    for wrong in ["49", "0", "", "abc"] {
        let _ = app.update(Msg::Typed(2, wrong.into()));
        assert!(!shows(&app, SHORT), "{wrong:?} is still being typed");
        assert_eq!(app.field(), Some("goal-sprint"));
        press(&mut app, Named::Enter);
        let _ = app.update(Msg::Released);
        assert!(shows(&app, SHORT), "{wrong:?}");
        assert!(written(&app).is_none() && app.ask.is_some());
    }
    // The button starts it too.
    let _ = app.update(Msg::Typed(2, "50".into()));
    press(&mut app, Named::Tab);
    assert_eq!(focused(&app), "Start sprint");
    press(&mut app, Named::Enter);
    assert!(written(&app) == Some(0) && app.ask.is_none());
}
#[test]
fn a_running_sprint_shows_its_time_and_can_be_ended() {
    let desk = Desk::new();
    let mut app = sprinting(&desk, "1,500");
    type_in(&mut app, &many(12));
    let _ = app.update(Msg::Goals);
    assert!(shows(&app, "12 / 1,500 words · less than a minute"));
    let _ = app.update(Msg::Stay);
    wait(4 * 60 + 20);
    let _ = app.update(Msg::Goals);
    assert!(shows(&app, "12 / 1,500 words · 4 min"));
    let all = labels(&app);
    assert_eq!(all[4..], ["Earlier", "Later", "End sprint", "Done"]);
    // Neither is it a field now.
    app.focus = Some(6);
    assert!(app.field().is_none());
    press(&mut app, Named::Enter);
    assert!(written(&app).is_none() && app.ask.is_none());
    assert_eq!(
        app.said.as_deref(),
        Some("Sprint ended: 12 words in 4 min.")
    );
}
#[test]
fn time_is_said_in_whole_minutes() {
    for (seconds, words) in [
        (0, "less than a minute"),
        (29, "less than a minute"),
        (30, "1 min"),
        (89, "1 min"),
        (90, "2 min"),
        (7_200, "120 min"),
    ] {
        assert_eq!(time(Duration::from_secs(seconds)), words);
    }
}
#[test]
fn the_counter_shows_the_sprint_while_typing() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    let bounds = |app: &App| crate::theme::tests::page_bounds(app, iced::Size::new(1050., 780.));
    let before = bounds(&app);
    start(&mut app, "500");
    type_in(&mut app, &many(12));
    assert!(app.quiet());
    assert_eq!(app.counter(), "12 / 500 sprint");
    assert!(shows(&app, "12 / 500 sprint"));
    assert_eq!(app.counter_colour(app.quiet()), app.paint().ink);
    assert_eq!(bounds(&app), before);
    // So does the message, at the same height.
    let _ = app.update(Msg::SprintEnd);
    type_in(&mut app, "more");
    assert!(app.quiet());
    assert!(shows(&app, "Sprint ended: 12 words in less than a minute."));
    assert_eq!(app.counter_colour(app.quiet()), app.paint().ink);
    assert_eq!(bounds(&app), before);
}
#[test]
fn a_sprint_counts_with_its_own_floor() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    type_in(&mut app, "a b c d e f g h i j ");
    start(&mut app, "50");
    type_in(&mut app, "k l m n o");
    assert_eq!((written(&app), app.today()), (Some(5), 15));
    select(&mut app, (0, 0), (0, 18));
    act(&mut app, Action::Edit(Edit::Delete));
    assert_eq!((written(&app), app.today()), (Some(0), 6));
    act(&mut app, Action::Move(Motion::DocumentEnd));
    type_in(&mut app, " p q");
    assert_eq!((written(&app), app.today()), (Some(2), 8));
}
#[test]
fn a_large_paste_does_not_finish_a_sprint() {
    let desk = Desk::new();
    let mut app = sprinting(&desk, "50");
    type_in(&mut app, &many(100));
    assert_eq!((written(&app), app.said.is_none()), (Some(0), true));
    type_in(&mut app, &many(99));
    assert!(written(&app).is_none());
    let said = "Sprint finished: 99 words in less than a minute.";
    assert_eq!(app.said.as_deref(), Some(said));
}
#[test]
fn a_sprint_finishes_once() {
    let desk = Desk::new();
    let mut app = sprinting(&desk, "50");
    type_in(&mut app, &many(49));
    assert!(app.said.is_none());
    wait(22 * 60);
    type_in(&mut app, "last ");
    assert!(written(&app).is_none());
    let said = "Sprint finished: 50 words in 22 min.";
    assert_eq!(app.said.as_deref(), Some(said));
    wait(6);
    let _ = app.update(Msg::Unsaid);
    type_in(&mut app, "more ");
    let _ = app.update(Msg::Undo);
    let _ = app.update(Msg::Undo);
    let _ = app.update(Msg::Redo);
    assert!(written(&app).is_none() && app.said.is_none());
    assert_eq!(app.counter(), "50 today");
}
#[test]
fn undo_and_redo_from_before_the_sprint_leave_it_alone() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    type_in(&mut app, &many(20));
    start(&mut app, "50");
    let _ = app.update(Msg::Undo);
    let _ = app.update(Msg::Redo);
    assert_eq!((written(&app), app.today()), (Some(0), 20));
    // A step of its own gives back what it earned, and takes it again.
    type_in(&mut app, &many(7));
    let mut seen = Vec::new();
    for msg in [Msg::Undo, Msg::Undo, Msg::Redo, Msg::Redo] {
        let _ = app.update(msg);
        seen.push(written(&app).unwrap());
    }
    assert_eq!(seen, [0, 0, 0, 7]);
    // A later sprint does not know those words.
    let _ = app.update(Msg::SprintEnd);
    start(&mut app, "50");
    let _ = app.update(Msg::Undo);
    let _ = app.update(Msg::Redo);
    assert_eq!(written(&app), Some(0));
}
#[test]
fn a_moved_passage_leaves_the_sprint_alone() {
    let desk = Desk::new();
    let mut app = sprinting(&desk, "50");
    type_in(&mut app, "one two three four five six");
    let take = |app: &mut App| {
        select(app, (0, 0), (0, 13));
        let _ = app.update(Msg::Cut);
    };
    let give = |app: &mut App| {
        act(app, Action::Move(Motion::DocumentEnd));
        type_in(app, " one two three");
    };
    take(&mut app);
    assert_eq!(written(&app), Some(3));
    // A new day does not matter to the sprint.
    DAY.set(20_001);
    give(&mut app);
    assert_eq!((written(&app), app.today()), (Some(6), 0));
    // Words cut before the sprint earn nothing in it.
    let _ = app.update(Msg::SprintEnd);
    select(&mut app, (0, 0), (0, 15));
    let _ = app.update(Msg::Cut);
    start(&mut app, "50");
    act(&mut app, Action::Move(Motion::DocumentEnd));
    type_in(&mut app, " four five six");
    assert_eq!(written(&app), Some(0));
}
#[test]
fn midnight_does_not_end_a_sprint() {
    let desk = Desk::new();
    let mut app = sprinting(&desk, "50");
    type_in(&mut app, &many(10));
    DAY.set(20_001);
    assert_eq!((written(&app), app.today()), (Some(10), 0));
    type_in(&mut app, &many(5));
    assert_eq!((written(&app), app.today()), (Some(15), 5));
    // Undo gives back to the sprint what yesterday earned.
    let _ = app.update(Msg::Undo);
    let _ = app.update(Msg::Undo);
    assert_eq!((written(&app), app.today()), (Some(0), 0));
}
#[test]
fn leaving_the_book_ends_the_sprint_and_says_so() {
    let ended = "Your sprint in Untitled ended: 12 words in less than a minute.";
    for way in ["shelf", "new", "sample", "file", "book"] {
        let desk = Desk::new();
        let file = desk.file("one.txt", "one");
        let mut app = begin(&desk);
        let first = app.book.as_ref().unwrap();
        let (id, folder) = (first.owner, first.folder.clone());
        let _ = app.update(Msg::New);
        let _ = app.update(Msg::Story);
        start(&mut app, "50");
        type_in(&mut app, &many(12));
        // Another entry is still the same book.
        let _ = app.update(Msg::TitlePage);
        let _ = app.update(Msg::Story);
        assert_eq!(written(&app), Some(12), "{way}");
        assert_eq!(app.said, None, "{way}");
        let _ = app.update(Msg::Save);
        let _ = match way {
            "shelf" => app.update(Msg::Shelf),
            "new" => app.update(Msg::New),
            "sample" => app.update(Msg::Sample),
            "book" => app.update(Msg::OpenCopied(id, folder)),
            _ => {
                open(&mut app, &file);
                Task::none()
            }
        };
        assert!(written(&app).is_none(), "{way}");
        assert_eq!(app.said.as_deref(), Some(ended), "{way}");
        assert!(shows(&app, ended), "{way}");
    }
}
#[test]
fn a_long_title_does_not_push_the_rest_away() {
    let sprint = Sprint {
        id: 1,
        target: 50,
        unit: Unit::Words,
        written: 1,
        started: Instant::now(),
    };
    let said = sprint.left("A very long title that goes on and on", sprint.started);
    let wanted = "Your sprint in A very long title that goes… ended: 1 word in less than a minute.";
    assert_eq!(said, wanted);
}
#[test]
fn the_message_goes_after_six_seconds() {
    let desk = Desk::new();
    let mut app = sprinting(&desk, "50");
    type_in(&mut app, &many(3));
    let _ = app.update(Msg::SprintEnd);
    wait(5);
    type_in(&mut app, "more ");
    // An older timer does not take a newer message away.
    let _ = app.update(Msg::Unsaid);
    assert!(app.said.is_some());
    wait(1);
    let _ = app.update(Msg::Unsaid);
    assert!(app.said.is_none());
    assert_eq!(app.counter(), "4 today");
}
#[test]
fn a_sprint_is_never_written_down() {
    let desk = Desk::new();
    let mut app = sprinting(&desk, "50");
    type_in(&mut app, &many(3));
    let _ = app.update(Msg::Save);
    let open = app.book.as_ref().unwrap();
    for file in [
        open.dir.join(&open.folder).join("book.json"),
        open.dir.join("library.json"),
    ] {
        let text = std::fs::read_to_string(file).unwrap();
        assert!(!text.contains("sprint"));
    }
}
