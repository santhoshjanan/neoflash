use super::*;
use crate::shelf::tests::{Desk, desk_relaunch, focused, labels, press, type_in};
use keyboard::key::Named;
use std::fs;

fn started(desk: &Desk) -> App {
    let mut app = desk.launch();
    app.own_home = Some(desk.root.path().join("NeoFlash"));
    let _ = app.update(Msg::New);
    app
}
fn library(desk: &Desk) -> std::path::PathBuf {
    desk.root.path().join("NeoFlash").join(own::FOLDER)
}
fn seed(desk: &Desk) -> serde_json::Value {
    crate::neo::json(&library(desk), "library.json").unwrap()
}
fn author(app: &App) -> String {
    app.book.as_ref().unwrap().book.details().1
}

#[test]
fn the_first_new_book_asks_who_is_writing() {
    let desk = Desk::new();
    let app = started(&desk);
    assert!(matches!(app.ask, Some(Ask::Setup { looks: false, .. })));
    assert!(app.book.is_none());
    assert_eq!(
        labels(&app),
        [
            "Author name",
            "Pen name",
            "• Explorer",
            "Architect",
            "Skip setup",
            "Continue"
        ]
    );
    assert_eq!(app.field(), Some("setup-author"));
}
#[test]
fn skip_uses_anonymous_and_explorer() {
    let desk = Desk::new();
    let mut app = started(&desk);
    let _ = app.update(Msg::Typed(0, "Not wanted".into()));
    let _ = app.update(Msg::SetupStyle(true));
    let _ = app.update(Msg::SetupSkip);
    assert!(app.ask.is_none() && app.writing());
    let seed = seed(&desk);
    assert_eq!(seed["authorName"], "");
    assert_eq!(seed["penNames"], serde_json::json!([]));
    assert_eq!(seed["writingStyle"], "pantser");
    assert_eq!(seed["firstRunDone"], true);
    assert_eq!(author(&app), "");
}
#[test]
fn back_keeps_every_answer() {
    let desk = Desk::new();
    let mut app = started(&desk);
    let _ = app.update(Msg::Typed(0, " അനു ".into()));
    let _ = app.update(Msg::Typed(1, "A. Flash".into()));
    let _ = app.update(Msg::SetupStyle(true));
    let _ = app.update(Msg::SetupNext);
    assert!(matches!(app.ask, Some(Ask::Setup { looks: true, .. })));
    let _ = app.update(Msg::SetupBack);
    assert_eq!(app.setup.author, " അനു ");
    assert_eq!(app.setup.pen, "A. Flash");
    assert!(app.setup.architect && labels(&app).contains(&"• Architect".to_owned()));
    // Escape leaves without a book, and New brings the same answers back.
    press(&mut app, Named::Escape);
    assert!(app.ask.is_none() && app.book.is_none());
    assert_eq!(seed(&desk)["firstRunDone"], false);
    let _ = app.update(Msg::New);
    assert_eq!(app.setup.pen, "A. Flash");
    let _ = app.update(Msg::SetupNext);
    let _ = app.update(Msg::SetupDone);
    let seed = seed(&desk);
    assert_eq!(seed["authorName"], "അനു");
    assert_eq!(seed["penNames"], serde_json::json!(["A. Flash"]));
    assert_eq!(seed["writingStyle"], "plotter");
    assert_eq!(author(&app), "A. Flash");
}
#[test]
fn a_failed_save_keeps_the_answers_and_retry_succeeds() {
    let desk = Desk::new();
    let mut app = started(&desk);
    let _ = app.update(Msg::Typed(0, "Anu".into()));
    let _ = app.update(Msg::SetupNext);
    let list = library(&desk).join("library.json");
    let mut rights = fs::metadata(&list).unwrap().permissions();
    rights.set_readonly(true);
    fs::set_permissions(&list, rights.clone()).unwrap();
    let _ = app.update(Msg::SetupDone);
    #[allow(clippy::permissions_set_readonly_false)]
    rights.set_readonly(false);
    fs::set_permissions(&list, rights).unwrap();
    assert!(
        matches!(&app.ask, Some(Ask::Setup { failed: Some(why), .. }) if why.contains("read-only"))
    );
    assert!(labels(&app).contains(&"Retry".to_owned()) && app.book.is_none());
    assert_eq!(app.setup.author, "Anu");
    let _ = app.update(Msg::SetupDone);
    assert!(app.ask.is_none());
    assert_eq!(author(&app), "Anu");
}
#[test]
fn a_recovered_draft_opens_before_setup() {
    let desk = Desk::new();
    let mut app = desk.launch();
    type_in(&mut app, "not yet saved");
    let _ = app.update(Msg::Close);
    let mut app = desk_relaunch(&desk, app);
    app.own_home = Some(desk.root.path().join("NeoFlash"));
    assert!(app.ask.is_none() && app.screen == Screen::Page);
    assert_eq!(app.editor.text(), "not yet saved");
    let _ = app.update_with_confirmation(Msg::New, || false);
    assert!(app.ask.is_none());
    assert_eq!(app.editor.text(), "not yet saved");
    // Giving the draft up opens setup, and leaving setup keeps the draft.
    let _ = app.update_with_confirmation(Msg::New, || true);
    assert!(app.ask.is_some());
    press(&mut app, Named::Escape);
    assert_eq!(app.editor.text(), "not yet saved");
}
#[test]
fn setup_does_not_return_once_finished() {
    let desk = Desk::new();
    let mut app = started(&desk);
    let _ = app.update(Msg::SetupSkip);
    let mut app = desk_relaunch(&desk, app);
    app.own_home = Some(desk.root.path().join("NeoFlash"));
    let _ = app.update(Msg::New);
    assert!(app.ask.is_none() && app.writing());
}
#[test]
fn setup_works_from_the_keyboard_alone() {
    let desk = Desk::new();
    let mut app = started(&desk);
    let _ = app.update(Msg::Typed(0, "Anu".into()));
    press(&mut app, Named::Tab);
    assert_eq!(app.field(), Some("setup-pen"));
    press(&mut app, Named::Tab);
    press(&mut app, Named::Tab);
    assert_eq!(focused(&app), "Architect");
    press(&mut app, Named::Enter);
    assert!(app.setup.architect);
    let _ = app.update(Msg::Released);
    assert_eq!(focused(&app), "• Architect");
    press(&mut app, Named::Tab);
    press(&mut app, Named::Tab);
    assert_eq!(focused(&app), "Continue");
    press(&mut app, Named::Enter);
    let _ = app.update(Msg::Released);
    assert_eq!(focused(&app), "Start writing");
    press(&mut app, Named::Enter);
    let _ = app.update(Msg::Released);
    // An Architect's book opens in Outline, and Escape goes to the page.
    assert!(matches!(app.ask, Some(Ask::Outline { .. })));
    press(&mut app, Named::Escape);
    assert!(app.ask.is_none() && app.typing());
}
#[test]
fn enter_in_a_name_goes_on_unless_it_is_composing() {
    let desk = Desk::new();
    let mut app = started(&desk);
    let _ = app.update(Msg::Composing(true));
    press(&mut app, Named::Enter);
    assert!(matches!(app.ask, Some(Ask::Setup { looks: false, .. })));
    let _ = app.update(Msg::Composing(false));
    press(&mut app, Named::Enter);
    assert!(matches!(app.ask, Some(Ask::Setup { looks: true, .. })));
}
#[test]
fn both_steps_and_a_failure_can_be_drawn() {
    let desk = Desk::new();
    let mut app = started(&desk);
    let _ = app.update(Msg::Typed(0, "അനു".into()));
    let _ = app.view();
    let _ = app.update(Msg::SetupNext);
    let _ = app.view();
    let list = library(&desk).join("library.json");
    fs::write(&list, "damaged").unwrap();
    let _ = app.update(Msg::SetupDone);
    assert!(labels(&app).contains(&"Retry".to_owned()));
    let _ = app.view();
    let _ = app.update(Msg::SetupBack);
    let _ = app.view();
}
#[test]
fn a_skip_that_fails_offers_retry_and_stray_messages_do_nothing() {
    let desk = Desk::new();
    let mut app = started(&desk);
    let list = library(&desk).join("library.json");
    fs::write(&list, "damaged").unwrap();
    let _ = app.update(Msg::SetupSkip);
    assert!(labels(&app).contains(&"Retry".to_owned()));
    press(&mut app, Named::Escape);
    for msg in [
        Msg::SetupNext,
        Msg::SetupStyle(true),
        Msg::SetupSkip,
        Msg::SetupDone,
    ] {
        let _ = app.update(msg);
    }
    assert!(app.ask.is_none() && app.book.is_none() && !app.setup.architect);
    app.ask_setup();
    app.own_home = None;
    let _ = app.update(Msg::SetupDone);
    assert!(app.ask.is_some() && app.book.is_none());
}
