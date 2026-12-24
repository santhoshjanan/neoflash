use super::*;
use crate::{
    shelf::tests::{Desk, focused, labels, press, set_up, type_in},
    studio::tests::drawn,
};
use keyboard::{Key, Modifiers, key::Named};
use serde_json::Value;
use std::fs;

const MANY: &str = "Enter a whole number, or leave it blank.";

// A writer with a book of their own, and the caret in its first chapter.
fn begin(desk: &Desk) -> App {
    let mut app = set_up(desk);
    let _ = app.update(Msg::New);
    let _ = app.update(Msg::Story);
    app
}
fn library_file(desk: &Desk) -> PathBuf {
    desk.root.path().join("NeoFlash/My Library/library.json")
}
fn book_file(app: &App) -> PathBuf {
    let open = app.book.as_ref().unwrap();
    open.dir.join(&open.folder).join("book.json")
}
fn json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn lock(path: &Path, locked: bool) {
    let mut rights = fs::metadata(path).unwrap().permissions();
    rights.set_readonly(locked);
    fs::set_permissions(path, rights).unwrap();
}
fn goals(app: &mut App) {
    let _ = app.update(Msg::Goals);
}
fn fill(app: &mut App, at: usize, text: &str) {
    let _ = app.update(Msg::Typed(at, text.into()));
}
fn shows(app: &App, words: &str) -> bool {
    drawn(app).iter().any(|line| line == words)
}
const WITH_BOOK: [&str; 5] = ["Daily goal", "Book goal", "Earlier", "Later", "Done"];

#[test]
fn goals_open_from_the_menu_the_key_and_the_counter() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    type_in(&mut app, "one two three");
    let _ = app.update(Msg::Chosen("&Goals…".into()));
    assert_eq!(labels(&app), WITH_BOOK);
    assert!(shows(&app, "Untitled — progress") && shows(&app, "of book goal"));
    assert_eq!(app.field(), Some("goal-daily"));
    // The caret returns, and typing goes on.
    press(&mut app, Named::Escape);
    assert!(app.ask.is_none() && app.typing());
    let comma = |app: &mut App| {
        let _ = app.update(Msg::Key(
            Key::Character(",".into()),
            Modifiers::COMMAND,
            false,
        ));
    };
    comma(&mut app);
    assert!(matches!(app.ask, Some(Ask::Goals { .. })));
    // Enter in a field is Done, and is not typed on the page.
    press(&mut app, Named::Enter);
    assert!(app.ask.is_none() && !app.typing());
    let _ = app.update(Msg::Released);
    assert!(app.typing());
    // F6 reaches the counter, and focus returns to it.
    press(&mut app, Named::F6);
    press(&mut app, Named::F6);
    assert_eq!(focused(&app), "3 today");
    press(&mut app, Named::Enter);
    let _ = app.update(Msg::Released);
    assert_eq!(labels(&app), WITH_BOOK);
    let pressed = text_editor::KeyPress {
        key: Key::Character(",".into()),
        modified_key: Key::Character(",".into()),
        physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Comma),
        modifiers: Modifiers::COMMAND,
        text: None,
        status: text_editor::Status::Focused { is_hovered: false },
    };
    assert!(matches!(
        binding(pressed),
        Some(text_editor::Binding::Custom(Msg::Goals))
    ));
}
#[test]
fn without_a_book_only_the_daily_goal_shows() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    let _ = app.update(Msg::Shelf);
    let was = focused(&app);
    goals(&mut app);
    assert_eq!(labels(&app), ["Daily goal", "Earlier", "Later", "Done"]);
    assert!(shows(&app, "Goals") && !shows(&app, "of book goal"));
    fill(&mut app, 0, "500");
    press(&mut app, Named::Escape);
    assert_eq!(focused(&app), was);
    assert_eq!(json(&library_file(&desk))["dailyGoal"], 500);
}
#[test]
fn a_target_is_a_whole_number_or_blank() {
    for (text, wanted) in [
        ("", Some(0)),
        ("  ", Some(0)),
        ("0", Some(0)),
        ("500", Some(500)),
        ("80,000", Some(80_000)),
        ("80 000", Some(80_000)),
        ("-5", None),
        ("1.5", None),
        ("abc", None),
        ("+5", None),
        ("123456789", None),
    ] {
        assert_eq!(target(text), wanted, "{text:?}");
    }
}
#[test]
fn percent_stops_at_a_hundred() {
    assert_eq!(percent(39, 0), "—");
    assert_eq!(percent(39, 30), "100%");
    assert_eq!(percent(1, 200), "1%");
    assert_eq!(percent(1, 201), "0%");
    assert_eq!(percent(40_000, 80_000), "50%");
}
#[test]
fn a_wrong_target_is_said_and_not_kept() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    goals(&mut app);
    fill(&mut app, 0, "250");
    for wrong in ["-5", "1.5", "abc"] {
        fill(&mut app, 0, wrong);
        assert!(shows(&app, MANY));
        assert_eq!(app.daily_goal, 250);
        assert_eq!(json(&library_file(&desk))["dailyGoal"], 250);
    }
    // Closing keeps the last valid goal, and says so.
    press(&mut app, Named::Escape);
    assert_eq!(app.page_status(), "Daily goal stays 250.");
    goals(&mut app);
    assert!(!shows(&app, MANY));
    fill(&mut app, 1, "x");
    let _ = app.update(Msg::Stay);
    assert_eq!(app.page_status(), "Book goal is still off.");
    goals(&mut app);
    fill(&mut app, 1, "80,000");
    fill(&mut app, 0, "");
    assert_eq!(json(&book_file(&app))["wordGoal"], 80_000);
    assert_eq!(json(&library_file(&desk))["dailyGoal"], 0);
    let _ = app.update(Msg::Stay);
    assert_eq!(app.page_status(), "Saved");
}
#[test]
fn the_figures_follow_the_book_and_its_goal() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    type_in(&mut app, &"word ".repeat(39));
    goals(&mut app);
    let figures = |app: &App| {
        let all = drawn(app);
        let at = all.iter().position(|line| line == "of book goal").unwrap();
        all[at - 5..at].to_vec()
    };
    assert_eq!(figures(&app), ["39", "total words", "39", "today", "—"]);
    fill(&mut app, 1, "30");
    assert_eq!(figures(&app)[4], "100%");
    let _ = app.update(Msg::Stay);
    assert!(app.controls().iter().any(|(label, _)| label == "39 today"));
    goals(&mut app);
    fill(&mut app, 0, "1500");
    let _ = app.update(Msg::Stay);
    let counter = |app: &App| app.controls().iter().any(|(l, _)| l == "39 / 1,500 today");
    assert!(counter(&app));
    // They are still there after a restart.
    let _ = app.update(Msg::Close);
    drop(app);
    let mut app = desk.launch();
    app.own_home = Some(desk.root.path().join("NeoFlash"));
    app.load_goals();
    assert!(counter(&app));
    goals(&mut app);
    assert_eq!(figures(&app)[4], "100%");
    assert!(labels(&app).len() == 5);
}
#[test]
fn changing_the_day_end_rewrites_no_day() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    app.clock = || Now {
        day: 20_000,
        hour: 1,
    };
    type_in(&mut app, "one two three");
    let _ = app.update(Msg::Save);
    let days = json(&book_file(&app))["dailyCounts"].clone();
    let mut before = json(&library_file(&desk));
    goals(&mut app);
    assert!(shows(&app, "midnight"));
    for (later, hour, name) in [
        (true, 1, "1 am"),
        (true, 2, "2 am"),
        (false, 1, "1 am"),
        (false, 0, "midnight"),
        (false, 23, "11 pm"),
        (true, 0, "midnight"),
        (true, 1, "1 am"),
        (true, 2, "2 am"),
    ] {
        let _ = app.update(Msg::DayEnds(later));
        assert!(shows(&app, name), "{name}");
        assert_eq!(app.day_ends, hour);
    }
    assert_eq!(hour_name(12), "noon");
    assert_eq!(hour_name(13), "1 pm");
    // One in the morning is the day before now, and nothing was written then.
    assert_eq!(app.today(), 0);
    assert_eq!(json(&book_file(&app))["dailyCounts"], days);
    before["dayEndsAt"] = 2.into();
    assert_eq!(json(&library_file(&desk)), before);
}
#[test]
fn looking_at_goals_writes_nothing() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    let read = |app: &App| {
        (
            fs::read(library_file(&desk)).unwrap(),
            fs::read(book_file(app)).unwrap(),
        )
    };
    let before = read(&app);
    goals(&mut app);
    for _ in 0..6 {
        press(&mut app, Named::Tab);
    }
    let _ = app.update(Msg::Stay);
    assert!(read(&app) == before);
}
#[test]
fn stored_goals_that_make_no_sense_are_none() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    let file = library_file(&desk);
    let mut all = json(&file);
    all["dailyGoal"] = (-4).into();
    all["dayEndsAt"] = 24.into();
    fs::write(&file, all.to_string()).unwrap();
    app.load_goals();
    assert_eq!((app.daily_goal, app.day_ends), (0, 0));
}
#[test]
fn a_goal_that_cannot_be_saved_offers_retry() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    let files = [library_file(&desk), book_file(&app)];
    for (at, file) in files.iter().enumerate() {
        lock(file, true);
        goals(&mut app);
        fill(&mut app, at, "700");
        assert!(
            drawn(&app)
                .iter()
                .any(|l| l.starts_with("Goals not saved · "))
        );
        assert_eq!(labels(&app)[4..], ["Retry", "Done"]);
        // The change stays in effect, and the studio still says it.
        let _ = app.update(Msg::Stay);
        assert!(shows(&app, "Goals not saved"));
        type_in(&mut app, "x");
        assert!(app.quiet() && shows(&app, "Goals not saved"));
        let _ = app.update(Msg::Retry);
        assert!(shows(&app, "Goals not saved"));
        // Also on the Bookshelf.
        let _ = app.update(Msg::Shelf);
        assert!(
            drawn(&app)
                .iter()
                .any(|l| l.starts_with("Goals not saved · "))
        );
        assert!(labels(&app).contains(&"Retry".into()));
        lock(file, false);
        let _ = app.update(Msg::Retry);
        assert!(!drawn(&app).iter().any(|l| l.starts_with("Goals not saved")));
        let folder = app.book.as_ref().unwrap().folder.clone();
        let owner = app.book.as_ref().unwrap().owner;
        let _ = app.update(Msg::OpenCopied(owner, folder));
    }
    assert_eq!(json(&files[0])["dailyGoal"], 700);
    assert_eq!(json(&files[1])["wordGoal"], 700);
}
#[test]
fn the_counter_hides_while_typing_without_moving_the_text() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    let colours = app.paint();
    assert_eq!(app.counter_colour(false), colours.ink);
    let bounds = |app: &App| crate::theme::tests::page_bounds(app, iced::Size::new(1050., 780.));
    let before = bounds(&app);
    type_in(&mut app, "one two");
    assert!(app.quiet());
    assert_eq!(app.counter_colour(app.quiet()), Color::TRANSPARENT);
    assert_eq!(bounds(&app), before);
    // The word count stays.
    assert!(shows(&app, "2 words"));
}
#[test]
fn the_counter_takes_the_accent_when_the_goal_is_reached() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    goals(&mut app);
    fill(&mut app, 0, "3");
    let _ = app.update(Msg::Stay);
    type_in(&mut app, "one two ");
    assert_eq!(app.counter_colour(false), app.paint().ink);
    type_in(&mut app, "three");
    assert_eq!(app.counter_colour(false), app.paint().accent);
    assert_eq!(app.counter_colour(true), Color::TRANSPARENT);
}
#[test]
fn goals_wait_while_another_question_is_open() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    let _ = app.update(Msg::About);
    goals(&mut app);
    assert!(matches!(app.ask, Some(Ask::About)));
}
#[test]
fn typing_the_same_goal_again_writes_nothing() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    goals(&mut app);
    fill(&mut app, 0, "500");
    fill(&mut app, 1, "80,000");
    let files = [library_file(&desk), book_file(&app)];
    files.iter().for_each(|file| lock(file, true));
    fill(&mut app, 0, "0500");
    fill(&mut app, 1, "80000");
    assert!(app.goals_failed.is_none());
    files.iter().for_each(|file| lock(file, false));
}
#[test]
fn a_click_outside_keeps_the_change_and_closes() {
    let desk = Desk::new();
    let mut app = begin(&desk);
    goals(&mut app);
    fill(&mut app, 0, "300");
    assert!(clicked(&app, iced::Point::new(525., 390.)).is_empty());
    let all = clicked(&app, iced::Point::new(20., 400.));
    assert!(matches!(all[..], [Msg::Stay]));
    let _ = app.update(Msg::Stay);
    assert!(app.ask.is_none() && app.daily_goal == 300);
    // Other questions wait for an answer.
    let _ = app.update(Msg::About);
    assert!(clicked(&app, iced::Point::new(20., 400.)).is_empty());
}
// What a click there asks for.
fn clicked(app: &App, at: iced::Point) -> Vec<Msg> {
    use iced::advanced::{clipboard, renderer::Headless};
    use iced::mouse::{Button, Cursor, Event};
    use iced_runtime::user_interface::{Cache, UserInterface};
    let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        Font::DEFAULT,
        iced::Pixels(16.),
        Some("tiny-skia"),
    ))
    .unwrap();
    let size = iced::Size::new(1050., 780.);
    let mut ui = UserInterface::build(app.view(), size, Cache::default(), &mut renderer);
    let mut all = Vec::new();
    let press = [
        Event::ButtonPressed(Button::Left),
        Event::ButtonReleased(Button::Left),
    ];
    let _ = ui.update(
        &press.map(iced::Event::Mouse),
        Cursor::Available(at),
        &mut renderer,
        &mut clipboard::Null,
        &mut all,
    );
    all
}
