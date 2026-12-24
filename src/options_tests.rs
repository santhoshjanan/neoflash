use super::*;
use crate::shelf::tests::{Desk, focused, labels, press, set_up, type_in};
use keyboard::key::Named;
use std::fs;

const EXPLORER: &str = "Explorer: blank page";
const ARCHITECT: &str = "Architect: outline first";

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
        [format!("• {EXPLORER}"), ARCHITECT.into(), "Done".into()]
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
