use super::*;
use crate::{
    App, Ask, Msg, Screen,
    neo::tests::{listing, put},
    shelf::tests::{Desk, desk_relaunch, imported, labels, open, read, type_in},
};
use iced::widget::text_editor::{Action, Motion};
use std::fs;

fn text(path: &str, line: usize, column: usize) -> Spot {
    Spot::Text {
        path: path.into(),
        line,
        column,
    }
}
fn caret(app: &App) -> (usize, usize) {
    let at = app.editor.content.cursor().position;
    (at.line, at.column)
}
fn act(app: &mut App, action: Action) {
    let _ = app.update(Msg::Edit(action));
}
fn go(app: &mut App, id: &str) {
    let _ = app.update(Msg::OpenChapter(id.into()));
}
fn current(app: &App) -> &str {
    &app.book.as_ref().unwrap().current
}
fn leave(desk: &Desk, mut app: App) -> App {
    let _ = app.update(Msg::Close);
    desk_relaunch(desk, app)
}

#[test]
fn places_are_kept_newest_first_and_a_damaged_file_is_empty() {
    let dir = tempfile::tempdir().unwrap();
    assert!(read_places(dir.path()).is_empty());
    let book = |folder: &str, id: &str| Spot::Chapter {
        copy: "C:/copies/മഴ\tbooks".into(),
        folder: folder.into(),
        id: id.into(),
        line: 1,
        column: 2,
    };
    for spot in [text("one.txt", 0, 0), book("a", "c1"), book("b", "c1")] {
        keep(dir.path(), spot).unwrap();
    }
    keep(dir.path(), book("a", "c2")).unwrap();
    keep(dir.path(), text("one.txt", 3, 4)).unwrap();
    assert_eq!(
        read_places(dir.path()),
        [text("one.txt", 3, 4), book("a", "c2"), book("b", "c1")]
    );
    for n in 0..120 {
        keep(dir.path(), text(&format!("{n}.txt"), 0, 0)).unwrap();
    }
    assert_eq!(read_places(dir.path()).len(), 100);
    for damaged in ["", "NFP1\nT\t1\n", "NFP1\nT\tx\t0\ta\n", "other"] {
        fs::write(dir.path().join(FILE), damaged).unwrap();
        assert!(read_places(dir.path()).is_empty(), "{damaged:?}");
    }
}
#[test]
fn a_column_moves_back_to_a_whole_letter() {
    let words = "ab\nക്ഷ x";
    assert_eq!(nearest(words, 0, 1), (0, 1));
    // A line that is gone means the end of the text.
    assert_eq!(nearest(words, 9, 0), (1, 11));
    assert_eq!(nearest(words, 0, 9), (0, 2));
    // Inside the conjunct, and inside a byte of a letter.
    assert_eq!(nearest(words, 1, 4), (1, 0));
    assert_eq!(nearest(words, 1, 1), (1, 0));
    assert_eq!(nearest(words, 1, 9), (1, 9));
    assert_eq!(nearest("", 2, 2), (0, 0));
}
#[test]
fn the_last_place_is_kept_outside_the_library() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "c1");
    act(&mut app, Action::Move(Motion::DocumentStart));
    type_in(&mut app, "Long ");
    let _ = app.update(Msg::Save);
    let saved = listing(&dir);
    let original = listing(&desk.root.path().join("NEO Library"));
    let app = leave(&desk, app);
    assert!(listing(&dir) == saved);
    assert!(listing(&desk.root.path().join("NEO Library")) == original);
    assert_eq!(current(&app), "c1");
    fs::write(desk.settings().join(FILE), "damaged").unwrap();
    let app = desk_relaunch(&desk, app);
    assert!(app.screen == Screen::Shelf && app.ask.is_none() && app.shelf_problem.is_none());
}
#[test]
fn losing_focus_keeps_the_place() {
    let desk = Desk::new();
    let path = desk.file("one.txt", "words");
    let mut app = desk.launch();
    open(&mut app, &path);
    act(&mut app, Action::Move(Motion::End));
    let _ = app.update(Msg::Unfocused);
    assert_eq!(
        read_places(&desk.settings()),
        [text(path.to_str().unwrap(), 0, 5)]
    );
}
#[test]
fn recovery_then_last_place_then_bookshelf() {
    let desk = Desk::new();
    let app = desk.launch();
    assert!(app.screen == Screen::Shelf);
    // A text file opens again at its caret.
    let path = desk.file("one.txt", "first\nsecond line");
    let mut app = app;
    open(&mut app, &path);
    act(&mut app, Action::Move(Motion::DocumentEnd));
    let mut app = leave(&desk, app);
    assert!(app.screen == Screen::Page && !app.dirty);
    assert_eq!(
        (app.editor.text(), caret(&app)),
        ("first\nsecond line".into(), (1, 11))
    );
    // Even after closing from the Bookshelf.
    let _ = app.update(Msg::Shelf);
    let mut app = leave(&desk, app);
    assert!(app.screen == Screen::Page && caret(&app) == (1, 11));
    // A draft that was never saved comes first.
    let _ = app.update(Msg::New);
    type_in(&mut app, "draft");
    let app = leave(&desk, app);
    assert!(app.screen == Screen::Page && app.dirty);
    assert_eq!(app.editor.text(), "draft");
}
#[test]
fn a_chapter_opens_again_at_its_caret() {
    let desk = Desk::new();
    let (mut app, id, _) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "c3");
    act(&mut app, Action::Move(Motion::DocumentEnd));
    let app = leave(&desk, app);
    assert!(app.screen == Screen::Page && app.writing());
    assert_eq!((current(&app), caret(&app)), ("c3", (0, 5)));
}
#[test]
fn a_stale_place_moves_to_the_nearest_safe_one() {
    let desk = Desk::new();
    let path = desk.file("one.txt", "one\ntwo\nthree");
    let mut app = desk.launch();
    open(&mut app, &path);
    act(&mut app, Action::Move(Motion::DocumentEnd));
    let _ = app.update(Msg::Close);
    drop(app);
    fs::write(&path, "ക്ഷ").unwrap();
    let app = desk.launch();
    assert!(app.screen == Screen::Page && !app.dirty);
    assert_eq!(caret(&app), (0, 9));
    assert_eq!(fs::read_to_string(&path).unwrap(), "ക്ഷ");
    drop(app);
    // A chapter that is gone gives the book's own start.
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "c3");
    let _ = app.update(Msg::Close);
    drop(app);
    put(
        &dir,
        "book-salt/book.json",
        r#"{"chapterOrder":["c9","c1"]}"#,
    );
    let app = desk.launch();
    assert!(app.screen == Screen::Page);
    assert_eq!(current(&app), "c9");
}
#[test]
fn a_missing_last_book_is_never_created() {
    let desk = Desk::new();
    let path = desk.file("one.txt", "words");
    let mut app = desk.launch();
    open(&mut app, &path);
    let _ = app.update(Msg::Close);
    drop(app);
    fs::rename(&path, desk.root.path().join("moved.txt")).unwrap();
    let mut app = desk.launch();
    assert!(app.screen == Screen::Shelf && matches!(app.ask, Some(Ask::Missing(..))));
    assert!(labels(&app).contains(&"Locate…".into()) && !path.exists());
    let _ = app.update(Msg::Stay);
    drop(app);

    // A moved copy asks too, and no folder is made where it was.
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    let _ = app.update(Msg::Close);
    drop(app);
    let moved = desk.root.path().join("moved");
    fs::rename(&dir, &moved).unwrap();
    let mut app = desk.launch();
    assert!(app.screen == Screen::Shelf && matches!(app.ask, Some(Ask::Missing(..))));
    assert!(!dir.exists());
    // A book taken off the Bookshelf is not reopened.
    let _ = app.update(Msg::Remove(id));
    let app = desk_relaunch(&desk, app);
    assert!(app.screen == Screen::Shelf && app.ask.is_none());
}
#[test]
fn each_book_returns_to_its_own_place() {
    let desk = Desk::new();
    let one = desk.file("one.txt", "alpha beta");
    let (mut app, id, _) = imported(&desk);
    open(&mut app, &one);
    act(&mut app, Action::Move(Motion::End));
    let _ = app.update(Msg::Shelf);
    read(&mut app, id, "book-salt");
    go(&mut app, "c3");
    act(&mut app, Action::Move(Motion::DocumentEnd));
    let mut app = leave(&desk, app);
    assert_eq!(current(&app), "c3");
    let _ = app.update(Msg::Shelf);
    let text = app.library.books().next().unwrap().0;
    let _ = app.update(Msg::OpenBook(text));
    assert_eq!(caret(&app), (0, 10));
    let mut app = desk_relaunch(&desk, app);
    let _ = app.update(Msg::Shelf);
    read(&mut app, id, "book-salt");
    assert_eq!((current(&app), caret(&app)), ("c3", (0, 5)));
}
