use super::*;
use crate::shelf::tests::{Desk, desk_relaunch, labels, press, type_in};
use keyboard::key::Named;
use std::fs;

fn book(desk: &Desk) -> App {
    let mut app = desk.launch();
    app.own_home = Some(desk.root.path().join("NeoFlash"));
    let _ = app.update(Msg::New);
    app
}
fn file(app: &App) -> std::path::PathBuf {
    let open = app.book.as_ref().unwrap();
    open.dir.join(&open.folder).join("book.json")
}
fn meta(app: &App) -> serde_json::Value {
    serde_json::from_slice(&fs::read(file(app)).unwrap()).unwrap()
}
fn name(app: &mut App, title: &str, author: &str) {
    let _ = app.update(Msg::Details);
    let _ = app.update(Msg::Typed(0, title.into()));
    let _ = app.update(Msg::Typed(1, author.into()));
    let _ = app.update(Msg::DetailsDone);
}

#[test]
fn a_title_is_saved_to_book_json_and_shown_on_the_bookshelf() {
    let desk = Desk::new();
    let mut app = book(&desk);
    type_in(&mut app, "Words");
    name(&mut app, "  The Long Rain ", "Anu");
    assert!(app.ask.is_none() && app.page_name() == "The Long Rain");
    let meta = meta(&app);
    assert_eq!(
        (&meta["title"], &meta["author"]),
        (&"The Long Rain".into(), &"Anu".into())
    );
    let _ = app.update(Msg::Shelf);
    assert!(labels(&app).contains(&"The Long Rain".to_owned()));
}
#[test]
fn a_malayalam_title_survives_a_restart() {
    let desk = Desk::new();
    let mut app = book(&desk);
    name(&mut app, "മഴക്കാലം", "അനു");
    let app = desk_relaunch(&desk, app);
    assert_eq!(app.page_name(), "മഴക്കാലം");
    assert_eq!(meta(&app)["author"], "അനു");
}
#[test]
fn unknown_keys_in_book_json_are_kept() {
    let desk = Desk::new();
    let mut app = book(&desk);
    let mut before = meta(&app);
    before["mine"] = serde_json::json!({ "deep": [1, 2] });
    fs::write(file(&app), before.to_string()).unwrap();
    name(&mut app, "", "");
    let after = meta(&app);
    assert_eq!(after["mine"], before["mine"]);
    assert_eq!(
        (&after["title"], &after["author"]),
        (&"Untitled".into(), &"Anonymous".into())
    );
    assert_eq!(after["chapterOrder"], before["chapterOrder"]);
}
#[test]
fn the_dialog_works_from_the_keyboard_alone() {
    let desk = Desk::new();
    let mut app = book(&desk);
    let _ = app.update(Msg::Chosen("&Title and author…".into()));
    assert_eq!(app.field(), Some("book-title"));
    press(&mut app, Named::Tab);
    assert_eq!(app.field(), Some("book-author"));
    press(&mut app, Named::ArrowLeft);
    press(&mut app, Named::Space);
    assert_eq!(app.field(), Some("book-author"));
    press(&mut app, Named::Tab);
    assert_eq!(app.field(), None);
    let _ = app.update(Msg::Typed(0, "Given up".into()));
    press(&mut app, Named::Escape);
    assert!(app.ask.is_none() && app.typing());
    assert_eq!(meta(&app)["title"], "Untitled");
    let _ = app.update(Msg::Details);
    let _ = app.update(Msg::Typed(0, "Kept".into()));
    let _ = app.update(Msg::Composing(true));
    press(&mut app, Named::Enter);
    assert!(app.ask.is_some(), "Enter belongs to the input method");
    let _ = app.update(Msg::Composing(false));
    press(&mut app, Named::Enter);
    assert!(app.ask.is_none());
    assert_eq!(meta(&app)["title"], "Kept");
}
#[test]
fn a_title_that_cannot_be_saved_stays_in_the_dialog() {
    let desk = Desk::new();
    let mut app = book(&desk);
    let file = file(&app);
    let mut rights = fs::metadata(&file).unwrap().permissions();
    rights.set_readonly(true);
    fs::set_permissions(&file, rights.clone()).unwrap();
    name(&mut app, "Not yet", "");
    #[allow(clippy::permissions_set_readonly_false)]
    rights.set_readonly(false);
    fs::set_permissions(&file, rights).unwrap();
    assert!(matches!(
        &app.ask,
        Some(Ask::Details { title, failed: Some(why), .. })
            if title == "Not yet" && why.contains("read-only")
    ));
    let _ = app.update(Msg::DetailsDone);
    assert!(app.ask.is_none() && app.page_name() == "Not yet");
}
#[test]
fn there_is_nothing_to_name_without_a_book() {
    let desk = Desk::new();
    let mut app = desk.launch();
    let _ = app.update(Msg::New);
    let _ = app.update(Msg::Details);
    assert!(app.ask.is_none() && !app.may_detail());
    let _ = app.update(Msg::DetailsDone);
    let _ = app.update(Msg::Typed(0, "x".into()));
    assert!(app.ask.is_none());
}
