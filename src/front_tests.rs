use super::*;
use crate::shelf::tests::{Desk, desk_relaunch, imported, labels, press, read, set_up, type_in};
use keyboard::{Key, Modifiers, key::Named};
use std::fs;

fn book(desk: &Desk) -> App {
    let mut app = set_up(desk);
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
fn count(app: &App) -> usize {
    app.book.as_ref().unwrap().book.entries.len()
}
fn field(app: &mut App, at: usize, words: &str) {
    let _ = app.update(Msg::Typed(at, words.into()));
}
fn enter(app: &mut App) {
    press(app, Named::Enter);
    let _ = app.update(Msg::Released);
}
fn lock(path: &Path, locked: bool) {
    let mut rights = fs::metadata(path).unwrap().permissions();
    rights.set_readonly(locked);
    fs::set_permissions(path, rights).unwrap();
}

#[test]
fn title_page_is_before_the_first_entry_in_both_directions() {
    use text_editor::{Action, Motion};
    let desk = Desk::new();
    let mut app = book(&desk);
    enter(&mut app);
    type_in(&mut app, "മഴ");
    let _ = app.update(Msg::Edit(Action::Move(Motion::DocumentStart)));
    for action in [
        Action::Move(Motion::Up),
        Action::Scroll { lines: -1 },
        Action::Move(Motion::PageUp),
        Action::Move(Motion::Left),
    ] {
        let _ = app.update(Msg::Edit(action));
        assert_eq!(app.field(), Some("front-author"));
        assert!(!app.dirty);
        press(&mut app, Named::ArrowDown);
        assert!(app.front.is_none());
        assert_eq!(app.editor.cursor().position.column, 0);
        assert_eq!(app.editor.text(), "മഴ");
    }
    let _ = app.update(Msg::BookEdge(false));
    assert_eq!(app.field(), Some("front-title"));
    let _ = app.update(Msg::Edit(Action::Scroll { lines: -1 }));
    assert!(app.front.is_some());
    let _ = app.update(Msg::Edit(Action::Scroll { lines: 1 }));
    assert!(app.front.is_none());
    let _ = app.update(Msg::BookEdge(false));
    let _ = app.update(Msg::Key(Key::Named(Named::End), Modifiers::COMMAND, false));
    assert!(app.front.is_none());
    assert_eq!(app.editor.cursor().position.column, "മഴ".len());
}
#[test]
fn title_navigation_respects_composition_and_failed_writes() {
    let desk = Desk::new();
    let mut app = book(&desk);
    press(&mut app, Named::PageDown);
    assert_eq!(count(&app), 0);
    enter(&mut app);
    let _ = app.update(Msg::TitlePage);
    let list = file(&app);
    let _ = app.update(Msg::Composing(true));
    press(&mut app, Named::PageDown);
    assert!(app.front.is_some());
    let _ = app.update(Msg::Composing(false));
    lock(&list, true);
    field(&mut app, 0, "മഴ");
    let _ = app.update(Msg::Edit(text_editor::Action::Scroll { lines: 1 }));
    assert_eq!(app.front.as_ref().unwrap().words[0], "മഴ");
    assert!(app.page_status().contains("read-only"));
    lock(&list, false);
    press(&mut app, Named::PageDown);
    assert!(app.front.is_none());
    assert_eq!(meta(&app)["title"], "മഴ");
}
#[test]
fn a_new_book_opens_on_its_title_page_without_chapters() {
    let desk = Desk::new();
    let app = book(&desk);
    assert!(app.ask.is_none() && app.front.is_some());
    assert_eq!(app.field(), Some("front-title"));
    assert_eq!(count(&app), 0);
    assert_eq!(meta(&app)["chapterOrder"], serde_json::json!([]));
    assert_eq!(app.front.as_ref().unwrap().words, ["", "", "Anonymous"]);
    assert_eq!(app.page_status(), "Saved");
    let _ = app.view();
}
#[test]
fn enter_starts_the_story_and_a_lone_chapter_has_no_heading() {
    let desk = Desk::new();
    let mut app = book(&desk);
    field(&mut app, 0, "The Long Rain");
    enter(&mut app);
    assert!(app.front.is_none() && app.writing() && app.typing());
    assert_eq!((count(&app), app.page_name()), (1, "The Long Rain".into()));
    // It is just the story until there is a second chapter.
    assert!(app.heading().is_none() && !app.may_title());
    assert!(labels(&app).contains(&"The Long Rain".to_owned()));
    type_in(&mut app, "Rain.");
    let _ = app.update(Msg::Save);
    let first = app.book.as_ref().unwrap().current.clone();
    let _ = app.update(Msg::AddAt(Some(first)));
    let _ = app.update(Msg::Add("chapter"));
    assert!(app.heading().is_some() && app.may_title());
    assert!(labels(&app).contains(&"Chapter 1".to_owned()));
    // Going back to the title page and on makes no more chapters.
    let _ = app.update(Msg::Chosen("&Title page".into()));
    assert!(app.front.is_some());
    enter(&mut app);
    assert_eq!((count(&app), app.editor.text()), (2, "Rain.".into()));
}
#[test]
fn the_title_page_is_saved_and_keeps_what_it_does_not_know() {
    let desk = Desk::new();
    let mut app = book(&desk);
    let mut before = meta(&app);
    before["mine"] = serde_json::json!({ "deep": [1, 2] });
    fs::write(file(&app), before.to_string()).unwrap();
    field(&mut app, 0, "  മഴക്കാലം ");
    field(&mut app, 1, "A novel");
    field(&mut app, 2, "അനു");
    assert_eq!(app.page_status(), "Unsaved changes");
    // After a pause, like the story.
    app.flush();
    let after = meta(&app);
    assert_eq!(after["title"], "മഴക്കാലം");
    assert_eq!(after["subtitle"], "A novel");
    assert_eq!(after["author"], "അനു");
    assert_eq!(after["mine"], before["mine"]);
    let _ = app.view();
    // A book left before its first chapter opens on the same page again.
    let mut app = desk_relaunch(&desk, app);
    let front = app.front.as_ref().unwrap();
    assert_eq!(front.words, ["മഴക്കാലം", "A novel", "അനു"]);
    field(&mut app, 0, "");
    field(&mut app, 2, "");
    let _ = app.update(Msg::Shelf);
    assert!(app.front.is_none() && labels(&app).contains(&"Untitled".to_owned()));
}
#[test]
fn the_title_page_works_from_the_keyboard_alone() {
    let desk = Desk::new();
    let mut app = book(&desk);
    let at = |app: &App| app.field().unwrap();
    press(&mut app, Named::ArrowUp);
    press(&mut app, Named::Tab);
    assert_eq!(at(&app), "front-subtitle");
    press(&mut app, Named::ArrowDown);
    assert_eq!(at(&app), "front-author");
    press(&mut app, Named::Tab);
    assert_eq!(at(&app), "front-title");
    let _ = app.update(Msg::Key(Key::Named(Named::Tab), Modifiers::SHIFT, false));
    assert_eq!(at(&app), "front-author");
    // Without a chapter there is nothing to go back or down to.
    for key in [Named::Escape, Named::ArrowDown, Named::Home] {
        press(&mut app, key);
        assert_eq!(at(&app), "front-author");
    }
    // Enter belongs to the input method while it puts a word together.
    let _ = app.update(Msg::Composing(true));
    enter(&mut app);
    assert!(app.front.is_some());
    let _ = app.update(Msg::Composing(false));
    field(&mut app, 0, "Kept");
    let save = Key::Character("s".into());
    let _ = app.update(Msg::Key(save, Modifiers::COMMAND, false));
    assert_eq!(meta(&app)["title"], "Kept");
    // F6 goes to its row in the list, and Enter comes back.
    press(&mut app, Named::F6);
    assert_eq!(crate::shelf::tests::focused(&app), "Title page");
    let _ = app.view();
    enter(&mut app);
    assert!(app.field().is_some());
    press(&mut app, Named::ArrowDown);
    press(&mut app, Named::ArrowDown);
    enter(&mut app);
    type_in(&mut app, "Words");
    let _ = app.update(Msg::TitlePage);
    press(&mut app, Named::Escape);
    assert!(app.front.is_none() && app.editor.text() == "Words");
    let _ = app.update(Msg::TitlePage);
    let _ = app.update(Msg::Key(Key::Named(Named::Tab), Modifiers::SHIFT, false));
    press(&mut app, Named::ArrowDown);
    assert!(
        app.front.is_none(),
        "down from the author goes to the story"
    );
}
#[test]
fn what_cannot_be_saved_stays_on_the_title_page() {
    let desk = Desk::new();
    let mut app = book(&desk);
    let list = file(&app);
    lock(&list, true);
    field(&mut app, 0, "Not yet");
    enter(&mut app);
    assert!(app.front.is_some() && count(&app) == 0);
    assert!(app.page_status().contains("read-only"));
    assert!(labels(&app).contains(&"Retry".to_owned()));
    let _ = app.update_with_confirmation(Msg::New, || false);
    assert_eq!(app.front.as_ref().unwrap().words[0], "Not yet");
    lock(&list, false);
    let _ = app.update(Msg::Retry);
    assert_eq!(meta(&app)["title"], "Not yet");
    // Given up only after a clear answer.
    lock(&list, true);
    field(&mut app, 0, "Given up");
    let _ = app.update_with_confirmation(Msg::New, || true);
    lock(&list, false);
    assert_eq!(app.front.as_ref().unwrap().words[0], "");
}
#[test]
fn keys_for_the_story_do_nothing_on_the_title_page() {
    let desk = Desk::new();
    let (mut app, id, _) = imported(&desk);
    read(&mut app, id, "book-salt");
    type_in(&mut app, "New ");
    let text = app.editor.text();
    let _ = app.update(Msg::TitlePage);
    assert!(!app.dirty, "the chapter is saved first");
    for msg in [
        Msg::Undo,
        Msg::Style(Style::Bold),
        Msg::SelectAll,
        Msg::Save,
    ] {
        let _ = app.update(msg);
    }
    type_in(&mut app, "lost");
    assert!(app.front.is_some() && app.editor.text() == text);
    assert!(app.items(menu::Menu::Edit).is_empty());
    let _ = app.view();
    press(&mut app, Named::Escape);
    assert_eq!(app.editor.text(), text);
}
#[test]
fn there_is_no_title_page_without_a_book() {
    let desk = Desk::new();
    let mut app = desk.launch();
    let _ = app.update(Msg::New);
    let _ = app.update(Msg::TitlePage);
    let _ = app.update(Msg::Story);
    field(&mut app, 0, "x");
    assert!(app.front.is_none() && !app.may_front());
}
#[test]
fn undo_never_empties_a_new_book() {
    let desk = Desk::new();
    let mut app = book(&desk);
    let _ = app.update(Msg::AddAt(None));
    let _ = app.update(Msg::Add("prologue"));
    assert!(app.front.is_none() && count(&app) == 1 && !app.can_undo());
}
#[test]
fn the_list_and_the_outline_keep_the_title_page() {
    let desk = Desk::new();
    let mut app = book(&desk);
    // The first outline line is a real chapter, and Escape shows the title page.
    let _ = app.update(Msg::Outline(outline::Act::Open));
    assert!(count(&app) == 1 && app.ask.is_some());
    enter(&mut app);
    let _ = app.view();
    press(&mut app, Named::Escape);
    assert!(app.front.is_some() && count(&app) == 2);
    // Taking an empty chapter away stays here too. Adding a page goes to it.
    let gone = app.book.as_ref().unwrap().current.clone();
    let _ = app.update(Msg::RemoveEntry(gone));
    assert!(app.front.is_some() && count(&app) == 1);
    let _ = app.update(Msg::AddAt(None));
    let _ = app.update(Msg::Add("contents"));
    assert!(app.front.is_none() && count(&app) == 2);
}
#[test]
fn letters_leave_the_caret_where_it_is_in_a_field() {
    let desk = Desk::new();
    let mut app = book(&desk);
    let before = app.focus;
    let letter = Key::Character("a".into());
    let _ = app.update(Msg::Key(letter.clone(), Modifiers::empty(), false));
    let _ = app.update(Msg::Key(letter, Modifiers::COMMAND, false));
    assert!(app.focus == before && app.field() == Some("front-title"));
}
#[test]
fn a_new_book_after_a_blank_one_can_be_begun() {
    let desk = crate::shelf::tests::Desk::new();
    let mut app = crate::shelf::tests::set_up(&desk);
    for _ in 0..2 {
        let _ = app.update(Msg::New);
        assert!(app.front.is_some() && !app.dirty);
        let _ = app.update(Msg::Story);
        assert!(app.front.is_none() && app.failed.is_none());
    }
}
