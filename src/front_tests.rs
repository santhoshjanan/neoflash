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
    begin(&mut app);
    type_in(&mut app, "മഴ");
    let _ = app.update(Msg::Edit(Action::Move(Motion::DocumentStart)));
    for action in [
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
    begin(&mut app);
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
// From the title through the subtitle and author.
fn begin(app: &mut App) {
    while app.front.is_some() {
        let at = app.field();
        enter(app);
        assert_ne!(app.field(), at);
    }
}
#[test]
fn enter_goes_through_the_title_page_to_a_chapter_with_a_name() {
    let desk = Desk::new();
    let mut app = book(&desk);
    field(&mut app, 0, "The Long Rain");
    enter(&mut app);
    assert_eq!((app.field(), count(&app)), (Some("front-subtitle"), 0));
    enter(&mut app);
    assert_eq!((app.field(), count(&app)), (Some("front-author"), 0));
    enter(&mut app);
    assert!(app.front.is_none() && app.writing() && app.typing());
    assert_eq!((count(&app), app.page_name()), (1, "The Long Rain".into()));
    // The only chapter is a chapter like any other, and not the book.
    assert!(app.heading().is_some() && app.may_title());
    assert!(labels(&app).contains(&"Chapter 1".to_owned()));
    assert!(!labels(&app).contains(&"The Long Rain".to_owned()));
    // It is new, so its name comes first, and Enter goes on to the page.
    assert!(app.naming.as_ref().is_some_and(|naming| naming.active));
    let _ = app.update(Msg::Title("Clouds".into()));
    let _ = app.update(Msg::TitleDone);
    let _ = app.update(Msg::Released);
    assert!(app.naming.is_none() && app.typing());
    assert!(labels(&app).contains(&"1 · Clouds".to_owned()));
    type_in(&mut app, "Rain.");
    // Going back to the title page and on makes no more chapters.
    let _ = app.update(Msg::Chosen("&Title page".into()));
    begin(&mut app);
    assert_eq!((count(&app), app.editor.text()), (1, "Rain.".into()));
    assert!(app.naming.is_none(), "a chapter with words is written on");
}
#[test]
fn the_arrows_stop_at_the_name_of_a_chapter() {
    use text_editor::{Action, Motion};
    let desk = Desk::new();
    let mut app = book(&desk);
    begin(&mut app);
    type_in(&mut app, "One");
    let first = app.book.as_ref().unwrap().current.clone();
    let _ = app.update(Msg::AddAt(Some(first.clone())));
    let _ = app.update(Msg::Add("chapter"));
    let second = app.book.as_ref().unwrap().current.clone();
    let naming = |app: &App| app.naming.as_ref().is_some_and(|naming| naming.active);
    // An added chapter is named first.
    assert!(naming(&app) && first != second);
    press(&mut app, Named::ArrowDown);
    assert!(!naming(&app) && app.typing());
    let _ = app.update(Msg::Edit(Action::Move(Motion::Up)));
    assert!(naming(&app) && app.on_page() == Some(&second));
    // An input method uses the arrows for its own list.
    let _ = app.update(Msg::Composing(true));
    press(&mut app, Named::ArrowUp);
    assert!(naming(&app) && app.on_page() == Some(&second));
    let _ = app.update(Msg::Composing(false));
    let _ = app.update(Msg::Title("മഴ".into()));
    press(&mut app, Named::ArrowUp);
    assert!(!naming(&app) && app.on_page() == Some(&first));
    assert!(labels(&app).contains(&"2 · മഴ".to_owned()), "it is saved");
    assert_eq!(app.editor.cursor().position.column, 3);
    let _ = app.update(Msg::Edit(Action::Move(Motion::Down)));
    assert!(naming(&app) && app.on_page() == Some(&second));
    // Tab goes on and Shift+Tab goes back.
    press(&mut app, Named::Tab);
    assert!(!naming(&app) && app.on_page() == Some(&second));
    let _ = app.update(Msg::Edit(Action::Move(Motion::Up)));
    let _ = app.update(Msg::Key(Key::Named(Named::Tab), Modifiers::SHIFT, false));
    assert!(app.on_page() == Some(&first));
    // The same on the way to the title page and back.
    let _ = app.update(Msg::Edit(Action::Move(Motion::DocumentStart)));
    let _ = app.update(Msg::Edit(Action::Move(Motion::Up)));
    assert!(naming(&app) && app.front.is_none());
    press(&mut app, Named::ArrowUp);
    assert_eq!(app.field(), Some("front-author"));
    press(&mut app, Named::ArrowDown);
    assert!(naming(&app) && app.front.is_none());
    press(&mut app, Named::ArrowDown);
    assert!(app.typing() && !naming(&app));
}
#[test]
fn a_name_that_cannot_be_saved_keeps_the_keyboard() {
    let desk = Desk::new();
    let mut app = book(&desk);
    begin(&mut app);
    let list = file(&app);
    lock(&list, true);
    let _ = app.update(Msg::Title("Kept".into()));
    press(&mut app, Named::ArrowUp);
    assert!(app.front.is_none());
    assert_eq!(app.naming.as_ref().unwrap().text, "Kept");
    assert!(app.page_status().contains("read-only"));
    lock(&list, false);
    press(&mut app, Named::ArrowUp);
    assert_eq!(app.field(), Some("front-author"));
}
#[test]
fn shortcuts_work_in_the_name_of_a_chapter() {
    let desk = Desk::new();
    let mut app = book(&desk);
    begin(&mut app);
    type_in(&mut app, "One");
    let first = app.book.as_ref().unwrap().current.clone();
    let _ = app.update(Msg::AddAt(Some(first)));
    let _ = app.update(Msg::Add("chapter"));
    let command = |app: &mut App, c: &str| {
        let key = Key::Character(c.into());
        let _ = app.update(Msg::Key(key, Modifiers::COMMAND, false));
    };
    let _ = app.update(Msg::Title("Two".into()));
    command(&mut app, "s");
    assert_eq!(app.page_status(), "Saved");
    assert!(app.naming.is_some(), "the keyboard stays in the field");
    command(&mut app, "z");
    assert!(labels(&app).contains(&"Chapter 2".to_owned()));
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
