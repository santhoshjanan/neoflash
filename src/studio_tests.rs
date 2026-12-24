use super::*;
use crate::{
    chapters::Arranged,
    import,
    neo::tests::{listing, put},
    shelf::tests::{
        Desk, desk_relaunch, focused, imported, labels, open, press, read, run, type_in,
    },
};
use keyboard::{Key, Modifiers, key::Named};
use std::fs;
use text_editor::{Action, Edit, Motion};

fn go(app: &mut App, id: &str) {
    let _ = app.update(Msg::OpenChapter(id.into()));
}
fn act(app: &mut App, action: Action) {
    let _ = app.update(Msg::Edit(action));
}
fn chapter(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("book-salt/chapters/{id}.html"))
}
fn on_disk(dir: &Path, id: &str) -> String {
    fs::read_to_string(chapter(dir, id)).unwrap()
}
fn current(app: &App) -> &str {
    &app.book.as_ref().unwrap().current
}
fn listed(app: &App) -> Vec<String> {
    let entries = app.book.as_ref().unwrap().book.entries.iter();
    entries.map(|e| e.label()).collect()
}
fn lock(path: &Path, locked: bool) {
    let mut rights = fs::metadata(path).unwrap().permissions();
    rights.set_readonly(locked);
    fs::set_permissions(path, rights).unwrap();
}
fn drafted(app: &App) -> bool {
    app.store.as_ref().unwrap().read().unwrap().is_some()
}
fn autosave(app: &mut App) {
    let _ = app.tick(app.due.unwrap());
}

#[test]
fn an_imported_book_can_be_written_and_reopened() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    let before = listing(&dir);
    read(&mut app, id, "book-salt");
    assert!(app.screen == Screen::Page && current(&app) == "c9");
    assert_eq!(
        (app.page_name(), app.page_status()),
        ("Salt and Cedar".into(), "Saved".into())
    );
    assert_eq!(
        listed(&app),
        [
            "Prologue",
            "Part I",
            "Chapter 1",
            "2 · The Ferry",
            "Part II",
            "Chapter 1"
        ]
    );
    go(&mut app, "c1");
    act(&mut app, Action::Move(Motion::DocumentStart));
    type_in(&mut app, "മഴ ");
    assert!(app.dirty && app.page_status() == "Unsaved changes");
    // Nothing is written before the pause.
    assert!(listing(&dir) == before);
    autosave(&mut app);
    assert!(!app.dirty && app.page_status() == "Saved" && !drafted(&app));
    let html = on_disk(&dir, "c1");
    assert!(html.starts_with("<p>മഴ One <i>two</i><span class=\"fn\" data-note=\"a > b\">"));
    assert!(html.ends_with("<p class=\"ghost\">hidden</p>"));
    // Ctrl+B, and Ctrl+S saves at once.
    act(&mut app, Action::SelectAll);
    let _ = app.update(Msg::Style(Style::Bold));
    assert!(app.dirty);
    let _ = app.update(Msg::Save);
    assert!(!app.dirty && on_disk(&dir, "c1").starts_with("<p><b>മഴ One"));
    let mut names: Vec<_> = listing(&dir).into_iter().collect();
    names.retain(|(name, file)| before.get(name) != Some(file));
    assert_eq!(names.len(), 1, "only the chapter itself changed");
    let close = app.update(Msg::Close);
    assert!(run(&mut app, close));
    let mut app = desk_relaunch(&desk, app);
    assert!(app.screen == Screen::Shelf);
    read(&mut app, id, "book-salt");
    go(&mut app, "c1");
    assert_eq!(app.editor.text(), "മഴ One two†");
    assert!(app.editor.styles[0][0].bold);
}
#[test]
fn a_book_opens_at_the_place_saved_in_neo() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    put(
        &dir,
        "book-salt/book.json",
        r#"{"chapterOrder":["c9","c1"],"lastPosition":{"chapterId":"c1","pIdx":0,"off":4}}"#,
    );
    read(&mut app, id, "book-salt");
    assert_eq!(current(&app), "c1");
    let caret = app.editor.content.cursor().position;
    assert_eq!((caret.line, caret.column), (0, 4));
}
#[test]
fn changing_chapter_saves_first_and_keeps_undo() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    type_in(&mut app, "Long ");
    go(&mut app, "c3");
    assert!(on_disk(&dir, "c9") == "<p>Long Before.</p>" && !app.dirty && !drafted(&app));
    assert_eq!(app.editor.text(), "Last.");
    go(&mut app, "c9");
    let _ = app.update(Msg::Undo);
    assert!(app.editor.text() == "Before." && app.dirty);
    // The Bookshelf saves too, and coming back keeps the chapter and its undo.
    let _ = app.update(Msg::Shelf);
    assert!(app.screen == Screen::Shelf && app.ask.is_none());
    assert_eq!(on_disk(&dir, "c9"), "<p>Before.</p>");
    assert_eq!(focused(&app), "Salt and Cedar");
    read(&mut app, id, "book-salt");
    assert!(current(&app) == "c9" && app.can_redo());
    // A chapter changed by another program is read again.
    go(&mut app, "c3");
    put(&dir, "book-salt/chapters/c9.html", "<p>Elsewhere.</p>");
    go(&mut app, "c9");
    assert!(app.editor.text() == "Elsewhere." && !app.can_redo());
    // New and Open save instead of asking to discard.
    type_in(&mut app, "And ");
    let _ = app.update_with_confirmation(Msg::New, || panic!("asked"));
    assert!(app.book.is_none() && on_disk(&dir, "c9") == "<p>And Elsewhere.</p>");
}
#[test]
fn a_failed_save_keeps_the_chapter_on_the_page() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    let file = chapter(&dir, "c9");
    lock(&file, true);
    type_in(&mut app, "Long ");
    for msg in [
        Msg::OpenChapter("c3".into()),
        Msg::Shelf,
        Msg::Save,
        Msg::Retry,
    ] {
        let _ = app.update(msg);
        assert!(app.screen == Screen::Page && app.ask.is_none() && app.dirty);
        assert!(current(&app) == "c9" && app.editor.text() == "Long Before.");
        assert_eq!(
            app.page_status(),
            "Not saved · This chapter’s file is read-only."
        );
    }
    assert!(drafted(&app));
    let _ = app.view();
    let shown = labels(&app);
    assert!(shown.contains(&"Retry".into()) && shown.contains(&"Save as…".into()));
    // The words can go to a text file. The chapter itself is still not saved.
    let text = desk.root.path().join("words.txt");
    app.file(Msg::SaveAs, |_| Some(text.clone())).unwrap();
    assert_eq!(fs::read_to_string(&text).unwrap(), "Long Before.");
    assert!(app.dirty && app.page_status().contains("without formatting"));
    assert!(app.library.books().count() == 0 && app.book.is_some());
    // Only a clear answer gives the changes up.
    let _ = app.update_with_confirmation(Msg::New, || false);
    assert!(app.book.is_some() && app.dirty);
    lock(&file, false);
    let _ = app.update(Msg::Retry);
    assert!(!app.dirty && app.page_status() == "Saved" && !drafted(&app));
    assert!(!labels(&app).contains(&"Retry".into()));
    assert_eq!(on_disk(&dir, "c9"), "<p>Long Before.</p>");
}
#[test]
fn closing_with_an_unsaved_chapter_recovers_it() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "c1");
    lock(&chapter(&dir, "c1"), true);
    act(&mut app, Action::Move(Motion::DocumentStart));
    act(
        &mut app,
        Action::Edit(Edit::Paste("മഴ\n".to_owned().into())),
    );
    let _ = app.update(Msg::Style(Style::Italic));
    let caret = app.editor.content.cursor().position;
    let close = app.update(Msg::Close);
    assert!(run(&mut app, close));
    let mut app = desk_relaunch(&desk, app);
    assert!(app.screen == Screen::Page && app.dirty && current(&app) == "c1");
    assert_eq!(app.page_status(), "Recovered draft");
    assert_eq!(app.editor.text(), "മഴ\nOne two†");
    assert_eq!(app.editor.content.cursor().position, caret);
    let _ = app.view();
    lock(&chapter(&dir, "c1"), false);
    go(&mut app, "c3");
    assert!(!app.dirty && !drafted(&app));
    assert!(on_disk(&dir, "c1").starts_with("<p>മഴ</p><p>One <i>two</i>"));
    assert!(desk_relaunch(&desk, app).screen == Screen::Shelf);
}
#[test]
fn a_draft_that_reached_the_book_is_not_offered_again() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    type_in(&mut app, "Long ");
    app.store.as_ref().unwrap().write(&app.draft()).unwrap();
    // The power went after the chapter was written and before the draft was cleared.
    put(&dir, "book-salt/chapters/c9.html", "<p>Long Before.</p>");
    let app = desk_relaunch(&desk, app);
    assert!(app.screen == Screen::Shelf && !app.dirty && app.book.is_none());
    assert!(!drafted(&app));
}
#[test]
fn a_draft_older_than_the_file_keeps_both() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    type_in(&mut app, "Long ");
    app.store.as_ref().unwrap().write(&app.draft()).unwrap();
    put(&dir, "book-salt/chapters/c9.html", "<p>Written in NEO.</p>");
    let mut app = desk_relaunch(&desk, app);
    assert!(app.dirty && app.editor.text() == "Long Before.");
    let _ = app.update(Msg::Save);
    assert!(!app.dirty && on_disk(&dir, "c9") == "<p>Long Before.</p>");
    assert_eq!(listed(&app)[1], "1 · (other version)");
    let other = app.book.as_ref().unwrap().book.entries[1].id.clone();
    go(&mut app, &other);
    assert_eq!(app.editor.text(), "Written in NEO.");
}
#[test]
fn both_versions_are_listed_after_a_conflict() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "c2");
    act(&mut app, Action::Move(Motion::DocumentEnd));
    act(&mut app, Action::Edit(Edit::Enter));
    type_in(&mut app, "Mine.");
    put(&dir, "book-salt/chapters/c2.html", "<p>Theirs.</p>");
    autosave(&mut app);
    assert!(!app.dirty && current(&app) == "c2");
    assert_eq!(app.page_status(), "Saved · Both versions kept");
    assert_eq!(
        listed(&app)[3..5],
        ["2 · The Ferry", "3 · The Ferry (other version)"]
    );
    // Typing goes on in the same chapter.
    type_in(&mut app, " More.");
    autosave(&mut app);
    assert!(on_disk(&dir, "c2").contains("Mine. More."));
    assert_eq!((listed(&app).len(), app.page_status()), (7, "Saved".into()));
}
#[test]
fn a_draft_without_its_book_can_still_be_saved() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "c1");
    type_in(&mut app, "മഴ ");
    app.store.as_ref().unwrap().write(&app.draft()).unwrap();
    let away = desk.root.path().join("away");
    fs::rename(&dir, &away).unwrap();
    let mut app = desk_relaunch(&desk, app);
    assert!(app.screen == Screen::Page && app.dirty && app.book.is_none());
    assert_eq!(app.page_status(), "Recovered draft");
    assert_eq!(app.editor.text(), "മഴ One two†");
    assert!(labels(&app).contains(&"Retry".into()));
    let _ = app.view();
    // Changes are kept with the chapter's place and formatting.
    type_in(&mut app, "പുഴ ");
    autosave(&mut app);
    let _ = app.update(Msg::Retry);
    assert!(app.book.is_none() && app.dirty);
    let mut app = desk_relaunch(&desk, app);
    assert!(app.book.is_none() && app.editor.text().contains("പുഴ "));
    fs::rename(&away, &dir).unwrap();
    let _ = app.update(Msg::Retry);
    assert!(app.dirty && current(&app) == "c1");
    let _ = app.update(Msg::Save);
    assert!(!app.dirty && on_disk(&dir, "c1").contains("<i>two</i>"));
    assert!(on_disk(&dir, "c1").contains("പുഴ "));

    // Without its book, the words can become a text file.
    type_in(&mut app, "x");
    app.store.as_ref().unwrap().write(&app.draft()).unwrap();
    let words = app.editor.text();
    fs::rename(&dir, &away).unwrap();
    let mut app = desk_relaunch(&desk, app);
    let _ = app.update(Msg::Shelf);
    assert_eq!(app.ask, Some(Ask::Leave));
    let text = desk.root.path().join("words.txt");
    app.leave(|_| Some(text.clone())).unwrap();
    assert!(app.screen == Screen::Shelf && !app.dirty && !drafted(&app));
    assert_eq!(fs::read_to_string(text).unwrap(), words);
}
#[test]
fn a_book_that_cannot_be_written_is_read_only_and_says_why() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    fs::remove_file(dir.join(import::MARK)).unwrap();
    let before = listing(&dir);
    read(&mut app, id, "book-salt");
    go(&mut app, "c1");
    let why = "Reading only · Import this library again to write in it.";
    assert_eq!(app.page_status(), why);
    let shown = app.editor.text();
    assert!(shown.starts_with("One two"));
    type_in(&mut app, "words");
    for edit in [
        Edit::Insert('x'),
        Edit::Enter,
        Edit::Backspace,
        Edit::Delete,
    ] {
        act(&mut app, Action::Edit(edit));
    }
    for msg in [
        Msg::Undo,
        Msg::Redo,
        Msg::Style(Style::Bold),
        Msg::Save,
        Msg::SaveAs,
        Msg::Wake,
    ] {
        let _ = app.update(msg);
    }
    assert!(app.editor.text() == shown && !app.dirty && app.due.is_none());
    assert!(listing(&dir) == before && !drafted(&app));
    let own = labels(&app);
    assert!(!own.contains(&"Save".into()) && !own.contains(&"Bold".into()));
    let _ = app.view();
    let close = app.update(Msg::Close);
    assert!(run(&mut app, close));
    // A book with no chapters says so.
    read(&mut app, id, "book-sea");
    assert_eq!(
        app.page_status(),
        "Reading only · This book has no chapters yet."
    );
    type_in(&mut app, "x");
    assert!(app.editor.text().is_empty() && !app.dirty);
    let _ = app.view();
}
#[test]
fn contents_is_built_from_the_chapters() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    put(
        &dir,
        "book-salt/book.json",
        r#"{"chapterOrder":["c9","p1","c1","c2"],"chapterTitles":{"c2":"The Ferry"},
        "chapterKinds":{"c9":"copyright","p1":"contents"}}"#,
    );
    read(&mut app, id, "book-salt");
    assert_eq!(current(&app), "c1");
    go(&mut app, "p1");
    assert_eq!(app.page_status(), "Built from your chapters");
    assert_eq!(app.editor.text(), "Chapter 1\n2 · The Ferry");
    type_in(&mut app, "x");
    assert!(!app.dirty && app.editor.text() == "Chapter 1\n2 · The Ferry");
    let entries = &app.book.as_ref().unwrap().book.entries;
    assert_eq!(entries[1].preview(), "Built from your chapters");
    assert_eq!(entries[2].preview(), "One two†");
}
#[test]
fn a_refused_edit_is_explained_until_the_next_one() {
    let desk = Desk::new();
    let (mut app, id, _) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "c1");
    act(&mut app, Action::Move(Motion::DocumentEnd));
    act(&mut app, Action::Edit(Edit::Backspace));
    assert!(!app.dirty && app.editor.text() == "One two†");
    assert_eq!(app.page_status(), "This part cannot be changed yet");
    type_in(&mut app, "!");
    assert_eq!(app.page_status(), "Unsaved changes");
    let _ = app.update(Msg::Undo);
    assert_eq!(app.page_status(), "Saved");
}
#[test]
fn the_chapter_list_works_from_the_keyboard() {
    let desk = Desk::new();
    let (mut app, id, _) = imported(&desk);
    read(&mut app, id, "book-salt");
    let back = |app: &mut App| {
        let _ = app.update(Msg::Key(Key::Named(Named::F6), Modifiers::SHIFT, false));
    };
    press(&mut app, Named::F6);
    assert_eq!(focused(&app), "Prologue");
    press(&mut app, Named::ArrowUp);
    press(&mut app, Named::ArrowUp);
    press(&mut app, Named::ArrowUp);
    assert_eq!(focused(&app), "2 · The Ferry");
    let _ = app.view();
    press(&mut app, Named::Enter);
    assert!(current(&app) == "c2" && app.focus.is_none());
    let _ = app.update(Msg::Released);
    assert!(app.typing());
    press(&mut app, Named::F6);
    assert_eq!(focused(&app), "2 · The Ferry");
    press(&mut app, Named::F6);
    assert_eq!(focused(&app), "← Bookshelf");
    // The controls and the list each go round on their own.
    let _ = app.update(Msg::Key(Key::Named(Named::Tab), Modifiers::SHIFT, false));
    assert_eq!(focused(&app), "Hide fonts");
    back(&mut app);
    assert_eq!(focused(&app), "2 · The Ferry");
    back(&mut app);
    assert!(app.focus.is_none());
    back(&mut app);
    assert_eq!(focused(&app), "← Bookshelf");
    press(&mut app, Named::F6);
    assert!(app.focus.is_none());
    press(&mut app, Named::F6);
    press(&mut app, Named::Escape);
    assert!(app.typing());
}
#[test]
fn the_story_count_leaves_out_other_pages() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    put(&dir, "book-salt/chapters/p1.html", "<p>Not story words</p>");
    read(&mut app, id, "book-salt");
    assert_eq!(app.words(), 4);
    type_in(&mut app, "മഴ പെയ്തു. ");
    assert_eq!(app.words(), 6);
    go(&mut app, "p1");
    assert_eq!(app.words(), 6);
    type_in(&mut app, "more ");
    assert_eq!(app.words(), 6);
    let _ = app.update(Msg::New);
    assert_eq!(app.words(), 0);
}
#[test]
fn a_window_without_recovery_saves_chapters_by_hand() {
    let desk = Desk::new();
    let (first, id, dir) = imported(&desk);
    let mut second = App::detached(Some(&desk.settings()));
    read(&mut second, id, "book-salt");
    type_in(&mut second, "Long ");
    assert!(second.dirty && second.due.is_none());
    let _ = second.update(Msg::Save);
    assert!(!second.dirty && on_disk(&dir, "c9") == "<p>Long Before.</p>");
    lock(&chapter(&dir, "c9"), true);
    type_in(&mut second, "x");
    let mut asked = false;
    let _ = second.update_with_confirmation(Msg::Close, || {
        asked = true;
        false
    });
    assert!(asked && second.dirty);
    lock(&chapter(&dir, "c9"), false);
    let close = second.update_with_confirmation(Msg::Close, || panic!("asked"));
    assert!(run(&mut second, close) && !second.dirty);
    drop(first);
}
#[test]
fn text_files_still_behave_as_before() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    let before = listing(&dir);
    read(&mut app, id, "book-salt");
    let path = desk.file("one.txt", "<b>one</b>");
    open(&mut app, &path);
    assert!(app.book.is_none() && app.editor.text() == "<b>one</b>");
    act(&mut app, Action::SelectAll);
    let _ = app.update(Msg::Style(Style::Bold));
    assert!(!app.dirty && !app.can_undo());
    let own = labels(&app);
    assert_eq!(
        own,
        [
            "← Bookshelf",
            "New",
            "Open",
            "Save as",
            "Save",
            "Hide fonts"
        ]
    );
    press(&mut app, Named::F6);
    assert_eq!(focused(&app), "← Bookshelf");
    press(&mut app, Named::F6);
    assert!(app.focus.is_none());
    type_in(&mut app, "two");
    autosave(&mut app);
    assert_eq!(fs::read_to_string(path).unwrap(), "two");
    assert!(listing(&dir) == before);
}
// Enter pressed and released, as often as asked.
fn enter(app: &mut App, times: usize) {
    for _ in 0..times {
        act(app, Action::Edit(Edit::Enter));
        let _ = app.update(Msg::EnterReleased);
    }
}
fn backspace(app: &mut App) {
    act(app, Action::Move(Motion::DocumentStart));
    act(app, Action::Edit(Edit::Backspace));
}
fn caret_at(app: &mut App, line: usize, column: usize) {
    act(app, Action::Move(Motion::DocumentStart));
    app.editor.content.move_to(text_editor::Cursor {
        position: text_editor::Position { line, column },
        selection: None,
    });
}
fn caret(app: &App) -> (usize, usize) {
    let at = app.editor.content.cursor().position;
    (at.line, at.column)
}
fn undo(app: &mut App) {
    let _ = app.update(Msg::Undo);
}
fn redo(app: &mut App) {
    let _ = app.update(Msg::Redo);
}
fn ids(app: &App) -> Vec<String> {
    let entries = app.book.as_ref().unwrap().book.entries.iter();
    entries.map(|e| e.id.clone()).collect()
}
fn list_file(dir: &Path) -> PathBuf {
    dir.join("book-salt/book.json")
}

#[test]
fn undo_opens_the_chapter_it_changes() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    type_in(&mut app, "Long ");
    go(&mut app, "c3");
    act(&mut app, Action::Move(Motion::DocumentEnd));
    type_in(&mut app, " word");
    act(&mut app, Action::SelectAll);
    let _ = app.update(Msg::Style(Style::Bold));
    undo(&mut app);
    // The selection comes back with the words.
    assert_eq!(app.editor.content.selection().unwrap(), "Last. word");
    undo(&mut app);
    assert!(current(&app) == "c3" && app.editor.text() == "Last." && app.can_undo());
    undo(&mut app);
    assert!(current(&app) == "c9" && app.editor.text() == "Before.");
    assert!(on_disk(&dir, "c3") == "<p>Last.</p>" && app.dirty && !app.can_undo());
    redo(&mut app);
    assert_eq!(
        (app.editor.text(), caret(&app)),
        ("Long Before.".into(), (0, 5))
    );
    redo(&mut app);
    assert!(current(&app) == "c3" && caret(&app) == (0, 10));
    // A new edit ends redo.
    type_in(&mut app, "!");
    assert!(!app.can_redo());
    // A page that cannot be saved is not left.
    let _ = app.update(Msg::Save);
    lock(&chapter(&dir, "c3"), true);
    undo(&mut app);
    undo(&mut app);
    undo(&mut app);
    assert!(current(&app) == "c3" && app.dirty && app.can_undo());
    assert!(app.page_status().starts_with("Not saved"));
    lock(&chapter(&dir, "c3"), false);
    undo(&mut app);
    assert!(current(&app) == "c9" && !app.can_undo());
}
#[test]
fn changes_elsewhere_clear_the_history() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    type_in(&mut app, "Long ");
    go(&mut app, "c3");
    put(&dir, "book-salt/chapters/c9.html", "<p>Elsewhere.</p>");
    undo(&mut app);
    assert!(current(&app) == "c9" && app.editor.text() == "Elsewhere.");
    assert!(!app.can_undo() && !app.can_redo() && !app.dirty);
    // The order of the chapters.
    go(&mut app, "c3");
    caret_at(&mut app, 0, 2);
    enter(&mut app, 3);
    let new = current(&app).to_owned();
    assert!(app.can_undo());
    put(
        &dir,
        "book-salt/book.json",
        format!(r#"{{"chapterOrder":["{new}","c3","c1"]}}"#),
    );
    undo(&mut app);
    assert!(!app.can_undo() && ids(&app) == [&new, "c3", "c1"]);
    assert_eq!(app.editor.text(), "st.");
    // The same while the Bookshelf was open.
    type_in(&mut app, "x");
    let _ = app.update(Msg::Shelf);
    read(&mut app, id, "book-salt");
    assert!(app.can_undo());
    let _ = app.update(Msg::Shelf);
    put(
        &dir,
        &format!("book-salt/chapters/{new}.html"),
        "<p>No.</p>",
    );
    read(&mut app, id, "book-salt");
    assert!(!app.can_undo() && app.editor.text() == "No.");
}
#[test]
fn an_undo_that_cannot_be_saved_changes_nothing() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "c3");
    caret_at(&mut app, 0, 2);
    enter(&mut app, 3);
    let new = current(&app).to_owned();
    lock(&list_file(&dir), true);
    let before = listing(&dir);
    undo(&mut app);
    assert!(current(&app) == new && app.editor.text() == "st." && ids(&app).len() == 7);
    assert_eq!(
        app.page_status(),
        "Not changed · The book’s chapter list is read-only."
    );
    assert!(listing(&dir) == before && app.can_undo() && !app.can_redo());
    lock(&list_file(&dir), false);
    undo(&mut app);
    assert!(current(&app) == "c3" && ids(&app).len() == 6 && app.can_redo());
    assert_eq!(app.page_status(), "Saved");
}
#[test]
fn three_enters_make_a_chapter_and_undo_takes_them_back() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "c3");
    caret_at(&mut app, 0, 2);
    enter(&mut app, 1);
    assert_eq!((app.editor.text(), caret(&app)), ("La\nst.".into(), (1, 0)));
    enter(&mut app, 1);
    assert_eq!(
        (app.editor.text(), caret(&app)),
        ("La\n***\nst.".into(), (2, 0))
    );
    enter(&mut app, 1);
    let new = current(&app).to_owned();
    assert_eq!(ids(&app)[5..], ["c3", &new]);
    assert_eq!((app.editor.text(), caret(&app)), ("st.".into(), (0, 0)));
    assert_eq!(
        (on_disk(&dir, "c3"), on_disk(&dir, &new)),
        ("<p>La</p>".into(), "<p>st.</p>".into())
    );
    assert!(!app.dirty && listed(&app)[6] == "Chapter 2" && app.words() == 5);
    let _ = app.view();
    undo(&mut app);
    assert!(current(&app) == "c3" && ids(&app).len() == 6);
    assert_eq!(
        (app.editor.text(), caret(&app)),
        ("La\n***\nst.".into(), (2, 0))
    );
    // The break goes with both of its Enters.
    undo(&mut app);
    assert_eq!((app.editor.text(), caret(&app)), ("Last.".into(), (0, 2)));
    assert!(!app.can_undo());
    redo(&mut app);
    redo(&mut app);
    assert!(ids(&app)[6] == new && current(&app) == new && app.editor.text() == "st.");
    // Undo starts the count again.
    undo(&mut app);
    enter(&mut app, 1);
    assert_eq!(app.editor.text(), "La\n***\n\nst.");
    // At the end of a chapter, and after another key.
    go(&mut app, "c9");
    act(&mut app, Action::Move(Motion::DocumentEnd));
    enter(&mut app, 1);
    act(&mut app, Action::Move(Motion::Left));
    enter(&mut app, 1);
    assert_eq!(app.editor.text(), "Before.\n\n");
    act(&mut app, Action::Move(Motion::DocumentEnd));
    enter(&mut app, 2);
    assert!(app.editor.text().is_empty() && ids(&app)[0] == "c9");
    assert_eq!(on_disk(&dir, "c9"), "<p>Before.</p>");
}
#[test]
fn a_held_enter_only_makes_paragraphs() {
    let desk = Desk::new();
    let (mut app, id, _) = imported(&desk);
    read(&mut app, id, "book-salt");
    act(&mut app, Action::Move(Motion::DocumentEnd));
    for _ in 0..5 {
        act(&mut app, Action::Edit(Edit::Enter));
    }
    assert_eq!(app.editor.text(), format!("Before.{}", "\n".repeat(5)));
    let _ = app.update(Msg::EnterReleased);
    enter(&mut app, 1);
    assert!(app.editor.text().ends_with("\n***\n"));
    // A release that was never seen does not matter after another key.
    act(&mut app, Action::Edit(Edit::Enter));
    let count = ids(&app).len();
    assert_eq!(count, 7);
    type_in(&mut app, "x");
    enter(&mut app, 2);
    assert_eq!(app.editor.text(), "x\n***\n");
}
#[test]
fn enter_that_confirms_a_word_is_never_counted() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    act(&mut app, Action::Move(Motion::DocumentEnd));
    let _ = app.update(Msg::Composing(true));
    enter(&mut app, 4);
    assert_eq!(app.editor.text(), format!("Before.{}", "\n".repeat(4)));
    backspace(&mut app);
    let _ = app.update(Msg::Composing(false));
    type_in(&mut app, "മഴ");
    enter(&mut app, 1);
    assert!(!app.editor.text().contains("***") && ids(&app).len() == 6);
    enter(&mut app, 1);
    assert!(app.editor.text().contains("മഴ\n***\n"));
    // Backspace belongs to the keyboard too.
    go(&mut app, "c3");
    let _ = app.update(Msg::Composing(true));
    let before = listing(&dir);
    backspace(&mut app);
    assert!(ids(&app).len() == 6 && listing(&dir) == before);
}
#[test]
fn pages_outside_the_story_only_get_new_lines() {
    let desk = Desk::new();
    let (mut app, id, _) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "p1");
    enter(&mut app, 4);
    assert_eq!((app.editor.text(), ids(&app).len()), ("\n".repeat(4), 6));
    // A page never joins the story, and neither does the story join a page.
    type_in(&mut app, "Words");
    backspace(&mut app);
    go(&mut app, "c1");
    backspace(&mut app);
    assert!(ids(&app).len() == 6 && app.page_status() == "Saved");
    let _ = app.update(Msg::New);
    enter(&mut app, 3);
    assert_eq!(app.editor.text(), "\n".repeat(3));
}
#[test]
fn backspace_at_the_start_joins_without_losing_notes() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "c3");
    // The empty part above goes first, then the chapters join.
    backspace(&mut app);
    assert!(ids(&app) == ["c9", "p1", "c1", "c2", "c3"] && current(&app) == "c3");
    put(&dir, "book-salt/stickies.json", r#"[{"chapterId":"c3"}]"#);
    let before = listing(&dir);
    backspace(&mut app);
    assert_eq!(
        app.page_status(),
        "This chapter has notes and cannot be joined yet"
    );
    assert!(listing(&dir) == before && ids(&app).len() == 5);
    fs::remove_file(dir.join("book-salt/stickies.json")).unwrap();
    type_in(&mut app, "The ");
    backspace(&mut app);
    assert_eq!(ids(&app), ["c9", "p1", "c1", "c2"]);
    assert!(current(&app) == "c2" && !app.dirty);
    assert_eq!(
        (app.editor.text(), caret(&app)),
        ("***\nThe Last.".into(), (1, 0))
    );
    assert!(on_disk(&dir, "c2").ends_with("<p>The Last.</p>"));
    // The joined chapter's file stays, although the list no longer names it.
    assert_eq!(on_disk(&dir, "c3"), "<p>The Last.</p>");
    undo(&mut app);
    assert!(current(&app) == "c3" && caret(&app) == (0, 0) && ids(&app).len() == 5);
    assert_eq!(on_disk(&dir, "c2"), "<p class=\"scene-break\">***</p>");
    undo(&mut app);
    assert_eq!(app.editor.text(), "Last.");
    undo(&mut app);
    assert_eq!(ids(&app)[4], "p2");
    assert!(!app.can_undo());
}
#[test]
fn a_titled_or_noted_chapter_is_not_joined_and_says_why() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    let before = listing(&dir);
    go(&mut app, "c2");
    backspace(&mut app);
    assert_eq!(app.page_status(), "Clear the title first");
    assert!(listing(&dir) == before);
    // Selected words are only deleted.
    go(&mut app, "c3");
    act(&mut app, Action::SelectAll);
    act(&mut app, Action::Edit(Edit::Backspace));
    assert!(ids(&app).len() == 6 && app.editor.text().is_empty());
    // Nothing joins Contents, and the first chapter has nothing above it.
    put(
        &dir,
        "book-salt/book.json",
        r#"{"chapterOrder":["c1","p1","c9"],"chapterKinds":{"p1":"contents"}}"#,
    );
    let _ = app.update(Msg::Shelf);
    read(&mut app, id, "book-salt");
    for id in ["c9", "c1"] {
        go(&mut app, id);
        backspace(&mut app);
        assert!(ids(&app).len() == 3 && app.page_status() == "Saved");
    }
}
#[test]
fn an_empty_chapter_goes_and_the_caret_finds_its_place() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    let empty = |app: &mut App| {
        act(app, Action::SelectAll);
        act(app, Action::Edit(Edit::Delete));
    };
    empty(&mut app);
    backspace(&mut app);
    assert!(ids(&app)[0] == "p1" && current(&app) == "p1" && caret(&app) == (0, 0));
    undo(&mut app);
    assert!(current(&app) == "c9" && app.editor.text().is_empty() && !app.dirty);
    go(&mut app, "c1");
    act(&mut app, Action::Move(Motion::DocumentEnd));
    empty(&mut app);
    // The hidden note below still belongs to this chapter.
    backspace(&mut app);
    assert!(current(&app) == "c1" && ids(&app).contains(&"c1".into()));
    go(&mut app, "c3");
    empty(&mut app);
    go(&mut app, "p2");
    go(&mut app, "c3");
    backspace(&mut app);
    assert!(current(&app) == "p2" && !ids(&app).contains(&"c3".into()));
    // The last entry stays.
    put(&dir, "book-salt/book.json", r#"{"chapterOrder":["p2"]}"#);
    let _ = app.update(Msg::Shelf);
    read(&mut app, id, "book-salt");
    backspace(&mut app);
    assert_eq!(ids(&app), ["p2"]);
}
#[test]
fn a_split_that_cannot_be_saved_leaves_the_page_as_it_was() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "c3");
    caret_at(&mut app, 0, 2);
    lock(&list_file(&dir), true);
    enter(&mut app, 3);
    assert!(current(&app) == "c3" && ids(&app).len() == 6);
    assert_eq!(
        (app.editor.text(), caret(&app)),
        ("La\n***\nst.".into(), (2, 0))
    );
    assert!(app.page_status().starts_with("Not changed · The book’s"));
    let kept = fs::read_dir(dir.join("book-salt/chapters")).unwrap();
    assert_eq!(kept.count(), 6);
    lock(&list_file(&dir), false);
    enter(&mut app, 1);
    assert!(app.editor.text() == "st." && ids(&app).len() == 7);
}
#[test]
fn a_chapter_still_holding_moved_words_stays_on_the_page() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "c3");
    caret_at(&mut app, 0, 2);
    enter(&mut app, 3);
    let step = app.history.next(true).unwrap();
    undo(&mut app);
    // As if the last file of the split had failed.
    let step = step.turned();
    let left = Some(("c3".to_owned(), "The disk is full.".to_owned()));
    app.arranged(&step, Arranged { both: false, left });
    assert_eq!(app.page_status(), "Not saved · The disk is full.");
    assert!(app.dirty && current(&app) == "c3" && app.editor.text() == "La");
    let _ = app.update(Msg::Retry);
    assert!(!app.dirty && on_disk(&dir, "c3") == "<p>La</p>");
}
