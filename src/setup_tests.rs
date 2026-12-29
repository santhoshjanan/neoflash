use super::*;
use crate::shelf::tests::{Desk, desk_relaunch, focused, labels, press, type_in};
use keyboard::key::Named;
use std::fs;

fn started(desk: &Desk) -> App {
    let mut app = desk.launch();
    app.own_home = Some(desk.root.path().join("NeoFlash"));
    app.welcome();
    app
}
fn library(desk: &Desk) -> std::path::PathBuf {
    desk.root.path().join("NeoFlash").join(own::FOLDER)
}
fn seed(desk: &Desk) -> serde_json::Value {
    crate::neo::json(&library(desk), "library.json").unwrap()
}
fn author(app: &App) -> String {
    app.book.as_ref().unwrap().book.details()[2].clone()
}

#[test]
fn the_first_start_asks_who_is_writing() {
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
    // The Bookshelf comes next, and no book is made.
    assert!(app.ask.is_none() && app.book.is_none() && app.screen == Screen::Shelf);
    let seed = seed(&desk);
    assert_eq!(seed["authorName"], "");
    assert_eq!(seed["penNames"], serde_json::json!([]));
    assert_eq!(seed["writingStyle"], "pantser");
    assert_eq!(seed["firstRunDone"], true);
    let _ = app.update(Msg::New);
    assert_eq!(author(&app), "Anonymous");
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
    // Escape leaves it for the next start.
    press(&mut app, Named::Escape);
    assert!(app.ask.is_none() && app.book.is_none());
    assert!(!library(&desk).exists());
    app.welcome();
    assert_eq!(app.setup.pen, "A. Flash");
    let _ = app.update(Msg::SetupNext);
    let _ = app.update(Msg::SetupDone);
    let seed = seed(&desk);
    assert_eq!(seed["authorName"], "അനു");
    assert_eq!(seed["penNames"], serde_json::json!(["A. Flash"]));
    assert_eq!(seed["writingStyle"], "plotter");
    let _ = app.update(Msg::New);
    assert_eq!(author(&app), "A. Flash");
}
#[test]
fn a_failed_save_keeps_the_answers_and_retry_succeeds() {
    let desk = Desk::new();
    let mut app = started(&desk);
    let _ = app.update(Msg::Typed(0, "Anu".into()));
    let _ = app.update(Msg::SetupNext);
    own::ensure(app.own_home.as_ref().unwrap()).unwrap();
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
    let _ = app.update(Msg::New);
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
    app.welcome();
    assert!(app.ask.is_none() && app.screen == Screen::Page);
    assert_eq!(app.editor.text(), "not yet saved");
}
#[test]
fn new_never_asks_who_is_writing() {
    let desk = Desk::new();
    let mut app = started(&desk);
    press(&mut app, Named::Escape);
    let _ = app.update(Msg::New);
    assert!(app.ask.is_none() && app.front.is_some());
    // It was not finished, so the next start asks again.
    let mut app = desk_relaunch(&desk, app);
    app.own_home = Some(desk.root.path().join("NeoFlash"));
    app.welcome();
    assert!(matches!(app.ask, Some(Ask::Setup { .. })));
    // A window without its own storage, and a folder that is not ours, do not ask.
    app.ask = None;
    fs::write(library(&desk).join("library.json"), "damaged").unwrap();
    app.welcome();
    assert!(app.ask.is_none());
    fs::remove_dir_all(library(&desk)).unwrap();
    app.store = None;
    app.welcome();
    assert!(app.ask.is_none());
}
#[test]
fn setup_does_not_return_once_finished() {
    let desk = Desk::new();
    let mut app = started(&desk);
    let _ = app.update(Msg::SetupSkip);
    let mut app = desk_relaunch(&desk, app);
    app.own_home = Some(desk.root.path().join("NeoFlash"));
    app.welcome();
    assert!(app.ask.is_none() && app.screen == Screen::Shelf);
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
    assert!(app.ask.is_none() && focused(&app) == "New book");
    // An Architect's book opens in Outline, and Escape goes to the title page.
    let _ = app.update(Msg::New);
    assert!(matches!(app.ask, Some(Ask::Outline { .. })));
    press(&mut app, Named::Escape);
    assert!(app.ask.is_none() && app.field() == Some("front-title"));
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
    own::ensure(app.own_home.as_ref().unwrap()).unwrap();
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
    own::ensure(app.own_home.as_ref().unwrap()).unwrap();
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

// A draft of a book whose folder has been removed, as NeoFlash writes it.
fn left_over(desk: &Desk, id: &str, html: &str) {
    let store = recovery::Recovery::acquire(&desk.settings()).unwrap();
    store
        .write(&Draft::Chapter {
            copy: library(desk),
            folder: "book-gone".into(),
            id: id.into(),
            before: String::new(),
            html: html.into(),
            line: 0,
            column: 0,
        })
        .unwrap();
}
#[test]
fn a_blank_draft_of_a_removed_book_does_not_hide_setup() {
    for id in ["", "c1"] {
        for html in ["<p> </p>", "<p><br></p>", "<p> </p><p>\u{a0}</p>"] {
            let desk = Desk::new();
            left_over(&desk, id, html);
            let app = started(&desk);
            assert!(!app.dirty && app.screen == Screen::Shelf, "{html}");
            assert!(matches!(app.ask, Some(Ask::Setup { .. })), "{html}");
            assert!(!desk.settings().join("draft.nf").exists());
        }
    }
    // The same for a blank page that never had a book.
    let desk = Desk::new();
    let store = recovery::Recovery::acquire(&desk.settings()).unwrap();
    let (text, line, column) = (" \n ".into(), 0, 0);
    store.write(&Draft::Text { text, line, column }).unwrap();
    drop(store);
    assert!(matches!(started(&desk).ask, Some(Ask::Setup { .. })));
}
#[test]
fn setup_follows_a_recovered_draft_with_words() {
    let desk = Desk::new();
    left_over(&desk, "c1", "<p>മഴ</p>");
    let mut app = started(&desk);
    assert!(app.dirty && app.ask.is_none() && app.editor.text() == "മഴ");
    let _ = app.update(Msg::Shelf);
    assert!(matches!(app.ask, Some(Ask::Leave)));
    // Nothing is given up when no file is chosen.
    app.leave(|_| None).unwrap();
    assert!(app.dirty && app.ask.is_none());
    let file = desk.root.path().join("kept.txt");
    app.leave(|_| Some(file.clone())).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "മഴ");
    assert!(app.dirty && app.lost.is_some() && app.ask.is_none());
    let _ = app.update(Msg::Shelf);
    let _ = app.update_with_confirmation(Msg::DiscardRecovered, || true);
    assert!(matches!(app.ask, Some(Ask::Setup { .. })));
}
#[test]
fn a_blank_page_is_left_without_a_question() {
    let desk = Desk::new();
    let mut app = desk.launch();
    let _ = app.update(Msg::New);
    type_in(&mut app, "  \n ");
    assert!(!app.dirty);
    let _ = app.update(Msg::Shelf);
    assert!(app.screen == Screen::Shelf && app.ask.is_none());
    // A file whose words were all taken out has changed.
    let path = desk.file("one.txt", "one");
    crate::shelf::tests::open(&mut app, &path);
    let _ = app.update(Msg::SelectAll);
    type_in(&mut app, " ");
    assert!(app.dirty);
}
