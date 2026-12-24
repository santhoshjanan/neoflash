use super::*;
use crate::{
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
    assert!(!app.editor.can_undo());
    go(&mut app, "c9");
    let _ = app.update(Msg::Undo);
    assert!(app.editor.text() == "Before." && app.dirty);
    // The Bookshelf saves too, and coming back keeps the chapter and its undo.
    let _ = app.update(Msg::Shelf);
    assert!(app.screen == Screen::Shelf && app.ask.is_none());
    assert_eq!(on_disk(&dir, "c9"), "<p>Before.</p>");
    assert_eq!(focused(&app), "Salt and Cedar");
    read(&mut app, id, "book-salt");
    assert!(current(&app) == "c9" && app.editor.can_redo());
    // A chapter changed by another program is read again.
    go(&mut app, "c3");
    put(&dir, "book-salt/chapters/c9.html", "<p>Elsewhere.</p>");
    go(&mut app, "c9");
    assert!(app.editor.text() == "Elsewhere." && !app.editor.can_redo());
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
    assert!(!app.dirty && !app.editor.can_undo());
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
