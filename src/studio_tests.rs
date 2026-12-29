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
fn autosave_preserves_uncounted_external_changes() {
    for theirs in [
        r#"<span class="fn" data-note="മഴ"></span>"#,
        r#"<span class="ph-mark">⚑</span>"#,
        "...",
        r#"<p class="ghost">Plan</p>"#,
        "",
    ] {
        let desk = Desk::new();
        let (mut app, id, dir) = imported(&desk);
        read(&mut app, id, "book-salt");
        go(&mut app, "c3");
        type_in(&mut app, "Mine");
        let mine = app.editor.chapter().unwrap().html();
        put(&dir, "book-salt/chapters/c3.html", theirs);
        autosave(&mut app);
        assert!(!app.dirty);
        let app = desk_relaunch(&desk, app);
        assert_eq!(on_disk(&dir, "c3"), mine);
        assert_eq!(ids(&app).len(), if theirs.is_empty() { 6 } else { 7 });
        if !theirs.is_empty() {
            assert!(ids(&app).iter().any(|id| {
                fs::read(chapter(&dir, id)).is_ok_and(|bytes| bytes == theirs.as_bytes())
            }));
        }
    }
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
    // The chapter, and the day's words in the list, with its spare.
    let mut names: Vec<_> = names.into_iter().map(|(name, _)| name).collect();
    names.sort();
    // The day's first snapshot, and the one from Ctrl+S.
    let kept = |name: &PathBuf| name.starts_with("book-salt/snapshots");
    let lists = names
        .iter()
        .filter(|n| kept(n) && n.ends_with("snapshot.json"));
    assert_eq!(lists.count(), 2);
    names.retain(|name| !kept(name));
    let expected = ["book.json", "book.json.bak", "chapters/c1.html"];
    let expected = expected.map(|name| Path::new("book-salt").join(name));
    let names = names.iter().map(|name| Path::new(name).to_owned());
    assert_eq!(names.collect::<Vec<_>>(), expected);
    let close = app.update(Msg::Close);
    assert!(run(&mut app, close));
    let mut app = desk_relaunch(&desk, app);
    assert!(app.screen == Screen::Page && current(&app) == "c1" && !app.dirty);
    read(&mut app, id, "book-salt");
    go(&mut app, "c1");
    assert_eq!(app.editor.text(), "മഴ One two¹\nhidden");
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
fn manuscript_shortcuts_leave_shift_selection_local() {
    use text_editor::{Binding, KeyPress, Status};
    for named in [Named::Home, Named::End] {
        let key = |modifiers| KeyPress {
            key: Key::Named(named),
            modified_key: Key::Named(named),
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Home),
            text: None,
            status: Status::Focused { is_hovered: true },
            modifiers,
        };
        assert!(matches!(manuscript_binding(key(Modifiers::COMMAND)),
            Some(Binding::Custom(Msg::BookEdge(end))) if end == (named == Named::End)));
        assert!(!matches!(
            manuscript_binding(key(Modifiers::COMMAND | Modifiers::SHIFT)),
            Some(Binding::Custom(Msg::BookEdge(_)))
        ));
    }
}
#[test]
fn manuscript_arrows_follow_book_order_without_editing() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    put(&dir, "book-salt/chapters/c1.html", "<p>മഴ</p><p>പുഴ</p>");
    put(&dir, "book-salt/chapters/c2.html", "<p><br></p>");
    read(&mut app, id, "book-salt");
    go(&mut app, "c1");
    act(&mut app, Action::Move(Motion::Down));
    assert_eq!(current(&app), "c1");
    act(&mut app, Action::Move(Motion::Down));
    assert_eq!(current(&app), "c2");
    act(&mut app, Action::Move(Motion::Left));
    assert_eq!(current(&app), "c1");
    let end = app.editor.cursor().position;
    assert_eq!((end.line, end.column), (1, "പുഴ".len()));
    act(&mut app, Action::Move(Motion::Right));
    assert_eq!(current(&app), "c2");
    act(&mut app, Action::Move(Motion::Up));
    assert_eq!(app.editor.cursor().position, end);
    go(&mut app, "c1");
    assert_eq!(
        app.editor.cursor().position,
        text_editor::Position { line: 0, column: 0 }
    );
    let _ = app.update(Msg::BookEdge(true));
    assert_eq!(current(&app), "c3");
    assert_eq!(app.editor.cursor().position.column, "Last.".len());
    act(&mut app, Action::Move(Motion::Right));
    assert_eq!(current(&app), "c3");
    let _ = app.update(Msg::BookEdge(false));
    assert!(app.front.is_some());
    press(&mut app, Named::PageDown);
    assert!(app.front.is_none());
    assert_eq!(current(&app), "c9");
    for expected in ids(&app).into_iter().skip(1) {
        while current(&app) != expected {
            let before = app.editor.cursor().position;
            act(&mut app, Action::Move(Motion::Right));
            assert!(current(&app) == expected || app.editor.cursor().position != before);
        }
    }
    assert!(!app.dirty);
    assert_eq!(on_disk(&dir, "c1"), "<p>മഴ</p><p>പുഴ</p>");
}
#[test]
fn manuscript_wheel_goes_back_from_the_top_and_ignores_zero() {
    let desk = Desk::new();
    let (mut app, id, _) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "c2");
    act(&mut app, Action::Scroll { lines: 0 });
    assert_eq!(current(&app), "c2");
    act(&mut app, Action::Scroll { lines: -2 });
    assert_eq!(current(&app), "c1");
    assert!(!app.dirty);
}
#[test]
fn manuscript_pages_respect_selection_composition_and_saves() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "c1");
    type_in(&mut app, "മഴ");
    act(&mut app, Action::SelectAll);
    act(&mut app, Action::Move(Motion::Right));
    assert_eq!(current(&app), "c1");
    app.composing = true;
    act(&mut app, Action::Move(Motion::Right));
    app.composing = false;
    assert_eq!(current(&app), "c1");
    act(&mut app, Action::Move(Motion::PageDown));
    assert_eq!(current(&app), "c2");
    assert!(on_disk(&dir, "c1").contains("മഴ"));
    act(&mut app, Action::Move(Motion::PageUp));
    assert_eq!(current(&app), "c1");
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
        Msg::BookEdge(true),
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
    assert_eq!(app.editor.text(), "മഴ\nOne two¹\nhidden");
    assert_eq!(app.editor.content.cursor().position, caret);
    let _ = app.view();
    lock(&chapter(&dir, "c1"), false);
    go(&mut app, "c3");
    assert!(!app.dirty && !drafted(&app));
    assert!(on_disk(&dir, "c1").starts_with("<p>മഴ</p><p>One <i>two</i>"));
    let app = desk_relaunch(&desk, app);
    assert!(!app.dirty && current(&app) == "c3" && app.editor.text() == "Last.");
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
    assert!(app.screen == Screen::Page && !app.dirty && app.page_status() == "Saved");
    assert_eq!(app.editor.text(), "Long Before.");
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
    assert_eq!(app.editor.text(), "മഴ One two¹\nhidden");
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

    // A text copy leaves the original draft available for Retry.
    type_in(&mut app, "x");
    app.store.as_ref().unwrap().write(&app.draft()).unwrap();
    let words = app.editor.text();
    fs::rename(&dir, &away).unwrap();
    let mut app = desk_relaunch(&desk, app);
    let _ = app.update(Msg::Shelf);
    assert_eq!(app.ask, Some(Ask::Leave));
    let _ = app.view();
    assert!(labels(&app).contains(&"Save text copy…".into()));
    let text = desk.root.path().join("words.txt");
    app.leave(|_| Some(text.clone())).unwrap();
    assert!(app.screen == Screen::Page && app.dirty && drafted(&app));
    assert_eq!(
        fs::read_to_string(text).unwrap(),
        format!("{words}\n\n¹ a > b")
    );
    assert!(app.lost.is_some());
    let _ = app.update(Msg::Shelf);
    let _ = app.update_with_confirmation(Msg::DiscardRecovered, || false);
    assert!(app.dirty && drafted(&app) && app.lost.is_some());
    let _ = app.update_with_confirmation(Msg::DiscardRecovered, || true);
    assert!(app.screen == Screen::Shelf && !app.dirty && !drafted(&app));
    assert!(app.lost.is_none());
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
    assert_eq!(entries[2].preview(), "One two");
}
#[test]
fn a_refused_edit_is_explained_until_the_next_one() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    let flag = "<p>One two<span class=\"ph-mark\" data-sid=\"s1\">⚑</span></p>";
    put(&dir, "book-salt/chapters/c1.html", flag);
    read(&mut app, id, "book-salt");
    go(&mut app, "c1");
    act(&mut app, Action::Move(Motion::DocumentStart));
    act(&mut app, Action::Move(Motion::End));
    act(&mut app, Action::Edit(Edit::Backspace));
    assert!(!app.dirty && app.editor.text() == "One two⚑");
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
    for _ in 0..4 {
        press(&mut app, Named::ArrowUp);
    }
    // The title page is at the top, and the list goes round past it.
    assert_eq!(focused(&app), "2 · The Ferry");
    let _ = app.view();
    press(&mut app, Named::Enter);
    assert!(current(&app) == "c2" && app.focus.is_none());
    let _ = app.update(Msg::Released);
    assert!(app.typing());
    press(&mut app, Named::F6);
    assert_eq!(focused(&app), "2 · The Ferry");
    press(&mut app, Named::F6);
    assert_eq!(focused(&app), "Title");
    // The controls and the list each go round on their own.
    let _ = app.update(Msg::Key(Key::Named(Named::Tab), Modifiers::SHIFT, false));
    assert_eq!(focused(&app), "0 today");
    press(&mut app, Named::Tab);
    assert_eq!(focused(&app), "Title");
    back(&mut app);
    assert_eq!(focused(&app), "2 · The Ferry");
    back(&mut app);
    assert!(app.focus.is_none());
    back(&mut app);
    assert_eq!(focused(&app), "Title");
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
    // A text file's commands are all in the menu.
    assert!(labels(&app).is_empty());
    let format = app.items(crate::menu::Menu::Format);
    assert!(format.iter().all(|item| item.label != "&Bold"));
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
        "This chapter has Outline lines or flags and cannot be joined yet."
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
    act(&mut app, Action::Move(Motion::DocumentStart));
    for _ in 0.."One two".len() {
        act(&mut app, Action::Edit(Edit::Delete));
    }
    assert_eq!(app.editor.text(), "¹\nhidden");
    // A chapter with nothing but a footnote is not empty.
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
fn with(app: &mut App, modifiers: Modifiers, key: Named) {
    let _ = app.update(Msg::Key(Key::Named(key), modifiers, false));
}
fn point(x: f32, y: f32) -> iced::Point {
    iced::Point::new(x, y)
}
fn titled(app: &App, id: &str) -> String {
    let open = app.book.as_ref().unwrap();
    open.book.title_of(id).to_owned()
}
// Everything a change can touch, as the files have it.
fn stored(dir: &Path) -> Vec<(String, String, String, String)> {
    let list: serde_json::Value =
        serde_json::from_slice(&fs::read(list_file(dir)).unwrap()).unwrap();
    let field = |name: &str, id: &str| list[name][id].as_str().unwrap_or_default().to_owned();
    let ids = crate::neo::strings(&list["chapterOrder"]).into_iter();
    ids.map(|id| {
        let html = fs::read_to_string(chapter(dir, &id)).unwrap();
        (
            field("chapterKinds", &id),
            field("chapterTitles", &id),
            html,
            id,
        )
    })
    .collect()
}

#[test]
fn every_kind_can_be_added_from_the_keyboard() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    put(
        &dir,
        "book-salt/chapters/c1.html",
        "<p style=\"text-align: justify;\">One</p>",
    );
    read(&mut app, id, "book-salt");
    go(&mut app, "c1");
    press(&mut app, Named::F6);
    assert_eq!(focused(&app), "Chapter 1");
    // Tab also stops at each +, and the arrow keys only at entries.
    press(&mut app, Named::Tab);
    assert_eq!(focused(&app), "Add after Chapter 1");
    let _ = app.view();
    press(&mut app, Named::ArrowDown);
    assert_eq!(focused(&app), "2 · The Ferry");
    with(&mut app, Modifiers::SHIFT, Named::Tab);
    press(&mut app, Named::Enter);
    let kinds: Vec<_> = crate::neo::KINDS.iter().map(|(_, name)| *name).collect();
    let shown = labels(&app);
    let first = shown.iter().position(|l| l == "Copyright").unwrap();
    assert!(shown[first..first + 11] == kinds && shown[first + 11] == "Cancel");
    assert_eq!(
        (focused(&app), shown.len()),
        ("Copyright".into(), first + 12)
    );
    let _ = app.view();
    // Escape changes nothing and goes back to the same +.
    let before = listing(&dir);
    press(&mut app, Named::Escape);
    assert!(focused(&app) == "Add after Chapter 1" && listing(&dir) == before);
    for (key, name) in crate::neo::KINDS {
        let count = ids(&app).len();
        let _ = app.update(Msg::AddAt(Some("c1".into())));
        while focused(&app) != name {
            press(&mut app, Named::ArrowDown);
        }
        press(&mut app, Named::Enter);
        let _ = app.update(Msg::Released);
        assert_eq!(ids(&app)[3], current(&app), "{name}");
        assert_eq!(ids(&app).len(), count + 1);
        let kind = &stored(&dir)[3].0;
        assert_eq!(kind, if key == "chapter" { "" } else { key });
        assert!(app.focus.is_none() && app.typing() && !app.dirty);
        let _ = app.view();
        // A story chapter starts as the story is set, and other pages plainly.
        let html = on_disk(&dir, current(&app));
        let set = html.contains("justify");
        assert_eq!(
            set,
            ["prologue", "chapter", "unnumbered", "epilogue"].contains(&key)
        );
    }
    let _ = app.update(Msg::AddAt(None));
    let _ = app.update(Msg::Add("chapter"));
    assert_eq!(ids(&app)[0], current(&app));
    for _ in 0..12 {
        undo(&mut app);
    }
    assert_eq!(ids(&app), ["c9", "p1", "c1", "c2", "p2", "c3"]);
    assert!(!app.can_undo());
}
#[test]
fn a_second_contents_is_unavailable() {
    let desk = Desk::new();
    let (mut app, id, _) = imported(&desk);
    read(&mut app, id, "book-salt");
    let _ = app.update(Msg::AddAt(None));
    let _ = app.update(Msg::Add("contents"));
    assert_eq!(app.page_status(), "Built from your chapters");
    assert!(
        app.editor
            .text()
            .starts_with("Prologue\nPart I\nChapter 1\n2 · The Ferry")
    );
    let _ = app.update(Msg::AddAt(None));
    assert!(!labels(&app).contains(&"Contents".into()));
    let _ = app.view();
    let _ = app.update(Msg::Add("contents"));
    assert_eq!(ids(&app).len(), 7);
    // Contents can be undone while it is on the page.
    let _ = app.update(Msg::AddCancel);
    let edit = app.items(crate::menu::Menu::Edit);
    assert!(edit.iter().any(|item| item.label == "&Undo"));
    undo(&mut app);
    assert!(ids(&app).len() == 6 && current(&app) == "c9");
}
#[test]
fn a_new_copyright_page_names_the_author() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-sea");
    // The first entry of a book without any.
    assert!(labels(&app).contains(&"Add at the start".into()));
    let _ = app.update(Msg::AddAt(None));
    let _ = app.update(Msg::Add("copyright"));
    let text = app.editor.text();
    assert!(text.starts_with("Copyright © 20") && text.ends_with(" Mira\nAll rights reserved."));
    assert!(caret(&app) == (0, 0) && app.page_status() == "Saved");
    let file = dir.join(format!("book-sea/chapters/{}.html", current(&app)));
    assert!(
        fs::read_to_string(file)
            .unwrap()
            .contains("<p>All rights reserved.</p>")
    );
}
#[test]
fn dragging_moves_only_where_the_line_shows() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    type_in(&mut app, "Long ");
    let drag = |app: &mut App, id: &str, to: &[(&str, Option<&str>)]| {
        let own = |after: Option<&str>| after.map(str::to_owned);
        let _ = app.update(Msg::Over(id.into(), None));
        let _ = app.update(Msg::Pressed);
        let _ = app.update(Msg::Drag(point(50., 50.)));
        let _ = app.update(Msg::Drag(point(50., 60.)));
        for (row, after) in to {
            let _ = app.update(Msg::Over(row.to_string(), own(*after)));
            let _ = app.view();
        }
    };
    drag(&mut app, "c3", &[("p2", Some("p2")), ("c1", Some("p1"))]);
    let _ = app.update(Msg::Drop);
    assert_eq!(ids(&app), ["c9", "p1", "c3", "c1", "c2", "p2"]);
    // The page stays, and what was written on it is saved.
    assert!(current(&app) == "c9" && caret(&app) == (0, 5));
    assert_eq!(on_disk(&dir, "c9"), "<p>Long Before.</p>");
    assert_eq!(listed(&app)[2], "Chapter 1");
    undo(&mut app);
    assert!(ids(&app)[5] == "c3" && current(&app) == "c3");
    redo(&mut app);
    assert_eq!(ids(&app)[2], "c3");
    // To the very start.
    drag(&mut app, "c2", &[("c9", None)]);
    let _ = app.update(Msg::Drop);
    assert_eq!(ids(&app)[0], "c2");
    // A press without moving is a click, and the row opens as before.
    let before = listing(&dir);
    let _ = app.update(Msg::Over("c1".into(), None));
    let _ = app.update(Msg::Pressed);
    let _ = app.update(Msg::Drag(point(50., 50.)));
    let _ = app.update(Msg::Drag(point(52., 53.)));
    go(&mut app, "c1");
    let _ = app.update(Msg::Drop);
    assert!(current(&app) == "c1" && listing(&dir) == before);
}
#[test]
fn a_cancelled_drag_changes_nothing() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    let before = listing(&dir);
    let start = |app: &mut App| {
        let _ = app.update(Msg::Over("c3".into(), Some("p2".into())));
        let _ = app.update(Msg::Pressed);
        let _ = app.update(Msg::Drag(point(0., 0.)));
        let _ = app.update(Msg::Drag(point(0., 9.)));
        let _ = app.update(Msg::Over("c1".into(), Some("p1".into())));
    };
    // Escape.
    start(&mut app);
    press(&mut app, Named::Escape);
    let _ = app.update(Msg::Drop);
    // Let go outside the list. A row left earlier does not count.
    start(&mut app);
    let _ = app.update(Msg::Out("c2".into()));
    assert!(app.drag.is_some());
    let _ = app.update(Msg::Out("c1".into()));
    let _ = app.update(Msg::Drop);
    // Back to its own place, on either side.
    for after in [Some("p2"), Some("c3")] {
        start(&mut app);
        let _ = app.update(Msg::Over("c3".into(), after.map(str::to_owned)));
        // The button under the pointer also reports a click.
        go(&mut app, "c3");
        let _ = app.update(Msg::Drop);
    }
    assert!(listing(&dir) == before && current(&app) == "c9" && !app.can_undo());
    // Nothing is held after a press beside the list.
    let _ = app.update(Msg::Out("c3".into()));
    let _ = app.update(Msg::Pressed);
    assert!(app.drag.is_none());
    // Near an edge the list scrolls until the pointer leaves it.
    start(&mut app);
    let _ = app.update(Msg::Edge(1));
    let _ = app.update(Msg::Frame);
    let _ = app.update(Msg::Edge(0));
    let _ = app.update(Msg::Drop);
}
#[test]
fn alt_up_and_down_move_and_undo() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    press(&mut app, Named::F6);
    for _ in 0..3 {
        press(&mut app, Named::ArrowDown);
    }
    assert_eq!(focused(&app), "2 · The Ferry");
    let before = stored(&dir);
    with(&mut app, Modifiers::ALT, Named::ArrowUp);
    assert_eq!(ids(&app), ["c9", "p1", "c2", "c1", "p2", "c3"]);
    assert_eq!(focused(&app), "1 · The Ferry");
    for _ in 0..4 {
        with(&mut app, Modifiers::ALT, Named::ArrowUp);
    }
    assert!(ids(&app)[0] == "c2" && focused(&app) == "1 · The Ferry");
    for _ in 0..9 {
        with(&mut app, Modifiers::ALT, Named::ArrowDown);
    }
    assert!(ids(&app)[5] == "c2" && focused(&app) == "2 · The Ferry");
    assert!(current(&app) == "c9" && !app.dirty);
    while app.can_undo() {
        undo(&mut app);
    }
    assert!(stored(&dir) == before && current(&app) == "c2");
    // On a + the keys only move the focus.
    press(&mut app, Named::F6);
    press(&mut app, Named::Tab);
    with(&mut app, Modifiers::ALT, Named::ArrowUp);
    assert!(stored(&dir) == before);
}
#[test]
fn a_title_is_typed_saved_cleared_and_undone() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "c3");
    let title = |app: &mut App, text: &str| {
        let _ = app.update(Msg::Title(text.into()));
    };
    let before = listing(&dir);
    title(&mut app, "മ");
    title(&mut app, " മഴ ");
    assert!(app.page_status() == "Unsaved changes" && listing(&dir) == before);
    let _ = app.view();
    autosave(&mut app);
    assert_eq!(
        (titled(&app, "c3"), app.page_status()),
        ("മഴ".into(), "Saved".into())
    );
    // The field is still open, and all of this visit is one step.
    title(&mut app, "മഴ and rain");
    let _ = app.update(Msg::TitleDone);
    assert!(app.naming.is_none() && !app.typing());
    let _ = app.update(Msg::Released);
    assert!(app.typing() && listed(&app)[5] == "1 · മഴ and rain");
    assert_eq!(on_disk(&dir, "c3"), "<p>Last.</p>");
    undo(&mut app);
    assert!(titled(&app, "c3").is_empty() && !app.can_undo());
    redo(&mut app);
    assert_eq!(titled(&app, "c3"), "മഴ and rain");
    // Leaving the field saves it: another chapter, the page, the controls.
    title(&mut app, "");
    go(&mut app, "c2");
    assert!(titled(&app, "c3").is_empty() && current(&app) == "c2");
    title(&mut app, "Boat");
    act(&mut app, Action::Move(Motion::DocumentEnd));
    assert_eq!(titled(&app, "c2"), "Boat");
    title(&mut app, "Ship");
    press(&mut app, Named::F6);
    assert!(titled(&app, "c2") == "Ship" && focused(&app) == "2 · Ship");
    // From the keyboard.
    press(&mut app, Named::F6);
    while focused(&app) != "Title" {
        press(&mut app, Named::Tab);
    }
    let _ = app.view();
    press(&mut app, Named::Enter);
    let _ = app.update(Msg::Released);
    assert_eq!(app.naming.as_ref().unwrap().text, "Ship");
    press(&mut app, Named::Escape);
    assert!(app.naming.is_none() && app.typing());
    // An unnumbered chapter goes by its title, and other pages have none.
    let _ = app.update(Msg::AddAt(None));
    let _ = app.update(Msg::Add("unnumbered"));
    title(&mut app, "Before");
    let _ = app.update(Msg::TitleDone);
    assert_eq!(listed(&app)[0], "Before");
    let _ = app.view();
    go(&mut app, "p1");
    assert!(!labels(&app).contains(&"Title".into()));
    title(&mut app, "No");
    assert!(app.naming.is_none());
}
#[test]
fn an_unsaved_title_is_not_lost_on_closing() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "c3");
    lock(&list_file(&dir), true);
    let _ = app.update(Msg::Title("Rain".into()));
    autosave(&mut app);
    let why = "Not saved · The book’s chapter list is read-only.";
    assert_eq!(app.page_status(), why);
    assert!(labels(&app).contains(&"Retry".into()));
    for msg in [Msg::OpenChapter("c1".into()), Msg::Shelf, Msg::Retry] {
        let _ = app.update(msg);
        assert!(current(&app) == "c3" && app.screen == Screen::Page);
        assert!(app.page_status() == why && app.naming.is_some());
    }
    // Writing goes on, and the title waits.
    type_in(&mut app, "x");
    assert!(app.editor.text().contains('x') && app.naming.is_some());
    let mut asked = 0;
    let close = app.update_with_confirmation(Msg::Close, || {
        asked += 1;
        false
    });
    assert!(!run(&mut app, close) && app.naming.is_some());
    assert_eq!(asked, 1);
    lock(&list_file(&dir), false);
    let close = app.update_with_confirmation(Msg::Close, || panic!("asked"));
    assert!(run(&mut app, close) && titled(&app, "c3") == "Rain");
    // Only a clear answer gives it up.
    lock(&list_file(&dir), true);
    let _ = app.update(Msg::Title("Other".into()));
    let close = app.update_with_confirmation(Msg::Close, || true);
    assert!(run(&mut app, close));
    lock(&list_file(&dir), false);
    assert_eq!(stored(&dir)[5].1, "Rain");
}
#[test]
fn only_an_empty_entry_goes_from_the_list_without_a_question() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    press(&mut app, Named::F6);
    press(&mut app, Named::ArrowDown);
    assert_eq!(focused(&app), "Part I");
    press(&mut app, Named::Delete);
    assert!(!ids(&app).contains(&"p1".into()) && current(&app) == "c9");
    assert_eq!(focused(&app), "Chapter 1");
    let before = listing(&dir);
    press(&mut app, Named::Backspace);
    assert!(matches!(&app.ask, Some(Ask::Remove { id, .. }) if id == "c1"));
    press(&mut app, Named::Escape);
    assert_eq!(focused(&app), "Chapter 1");
    press(&mut app, Named::ArrowDown);
    press(&mut app, Named::Delete);
    assert!(matches!(&app.ask, Some(Ask::Remove { id, .. }) if id == "c2"));
    press(&mut app, Named::Escape);
    assert!(listing(&dir) == before && focused(&app) == "2 · The Ferry");
    undo(&mut app);
    assert_eq!(ids(&app)[1], "p1");
    // The entry on the page, and the last one in the list.
    let _ = app.update(Msg::AddAt(Some("c3".into())));
    let _ = app.update(Msg::Add("contents"));
    press(&mut app, Named::F6);
    press(&mut app, Named::Delete);
    assert!(current(&app) == "c3" && focused(&app) == "Chapter 1");
    assert_eq!(caret(&app), (0, 5));
}
#[test]
fn a_book_that_cannot_be_written_offers_none_of_this() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    fs::remove_file(dir.join(import::MARK)).unwrap();
    read(&mut app, id, "book-salt");
    let before = listing(&dir);
    assert!(
        labels(&app)
            .iter()
            .all(|l| !l.starts_with("Add ") && l != "Title")
    );
    let _ = app.view();
    press(&mut app, Named::F6);
    with(&mut app, Modifiers::ALT, Named::ArrowDown);
    press(&mut app, Named::Delete);
    for msg in [
        Msg::AddAt(None),
        Msg::Add("chapter"),
        Msg::Title("x".into()),
        Msg::RemoveEntry("p1".into()),
        Msg::Over("c1".into(), None),
        Msg::Pressed,
        Msg::Drop,
    ] {
        let _ = app.update(msg);
    }
    assert!(listing(&dir) == before && app.drag.is_none() && app.naming.is_none());
}
#[test]
fn undo_all_then_redo_all_returns_both_states() {
    for seed in 1..=4_u64 {
        let desk = Desk::new();
        let (mut app, id, dir) = imported(&desk);
        read(&mut app, id, "book-salt");
        let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let mut random = |below: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 16) as usize % below
        };
        let first = stored(&dir);
        for step in 0..125 {
            let all = ids(&app);
            let any = all[random(all.len())].clone();
            match random(12) {
                0 | 1 => go(&mut app, &any),
                2 => {
                    let _ = app.update(Msg::AddAt(Some(any)));
                    let kind = crate::neo::KINDS[random(11)].0;
                    let _ = app.update(Msg::Add(kind));
                }
                3 => {
                    let after = (random(4) > 0).then(|| all[random(all.len())].clone());
                    app.move_entry(&any, after);
                }
                4 => {
                    let _ = app.update(Msg::Title(["", "", "മഴ", "Two"][random(4)].into()));
                    let _ = app.update(Msg::TitleDone);
                }
                5 | 6 => backspace(&mut app),
                7 => {
                    let _ = app.update(Msg::RemoveEntry(any));
                }
                8 | 9 => {
                    let lines = app.editor.content.line_count();
                    let line = random(lines);
                    let text = app.editor.content.line(line).unwrap().text.into_owned();
                    let stops: Vec<_> = text.char_indices().map(|(i, _)| i).collect();
                    let column = if stops.is_empty() {
                        0
                    } else {
                        stops[random(stops.len())]
                    };
                    caret_at(&mut app, line, column);
                    enter(&mut app, 1 + random(3));
                }
                10 => act(&mut app, Action::Edit(Edit::Delete)),
                _ => type_in(&mut app, ["a ", "മഴ", "ക്ഷ", "x\ny"][random(4)]),
            }
            let what = format!("seed {seed}, step {step}");
            if app.dirty {
                assert!(app.save_book(), "{what}: {}", app.page_status());
            }
            if app.writing() {
                let book = &app.book.as_ref().unwrap().book;
                let first = book.footnotes_before(current(&app)) + 1;
                let page = app.editor.chapter().unwrap().numbered(first).0;
                assert_eq!(app.editor.text(), page.text(), "{what}");
                let html = app.editor.chapter().unwrap().html();
                assert_eq!(on_disk(&dir, current(&app)), html, "{what}");
            }
            let known: Vec<_> = stored(&dir).into_iter().map(|s| s.3).collect();
            assert_eq!(known, ids(&app), "{what}");
        }
        let _ = app.update(Msg::Save);
        let last = stored(&dir);
        assert!(last != first);
        for (back, end) in [(true, &first), (false, &last), (true, &first)] {
            let mut count = 0;
            while if back { app.can_undo() } else { app.can_redo() } {
                let _ = app.update(if back { Msg::Undo } else { Msg::Redo });
                count += 1;
                assert!(count < 1_000, "seed {seed}: {}", app.page_status());
            }
            assert!(!app.dirty || app.save_book());
            assert_eq!(
                &stored(&dir),
                end,
                "seed {seed}, back {back}, {count} steps"
            );
            assert!(count > 40, "seed {seed} made only {count} steps");
        }
    }
}
// Putting the keyboard somewhere is one step, and scrolling to an entry another.
fn on_screen(task: Task<Msg>) -> usize {
    use iced::futures::{StreamExt, executor::block_on};
    let Some(mut stream) = iced_runtime::task::into_stream(task) else {
        return 0;
    };
    let mut count = 0;
    // Each action is dropped at once, because the stream waits for its answer.
    while let Some(action) = block_on(stream.next()) {
        count += usize::from(matches!(action, iced_runtime::Action::Widget(_)));
    }
    count
}
#[test]
fn a_drop_leaves_the_list_where_it_is() {
    let desk = Desk::new();
    let (mut app, id, _) = imported(&desk);
    read(&mut app, id, "book-salt");
    for (after, first) in [(None, "c3"), (Some("c9".to_owned()), "c9")] {
        let _ = app.update(Msg::Over("c3".into(), Some("p2".into())));
        let _ = app.update(Msg::Pressed);
        let _ = app.update(Msg::Drag(point(0., 0.)));
        let _ = app.update(Msg::Drag(point(0., 9.)));
        let _ = app.update(Msg::Over("c9".into(), after));
        // The click that a button reports at the same time changes nothing.
        assert_eq!(on_screen(app.update(Msg::OpenChapter("c9".into()))), 0);
        // The caret returns to the page, and the list does not scroll away.
        assert_eq!(on_screen(app.update(Msg::Drop)), 1);
        assert_eq!(ids(&app)[0], first);
    }
    // From the keyboard the list follows the entry.
    press(&mut app, Named::F6);
    let down = Msg::Key(Key::Named(Named::ArrowDown), Modifiers::ALT, false);
    assert_eq!(on_screen(app.update(down)), 2);
}

fn text_bounds(app: &App) -> iced::Rectangle {
    crate::theme::tests::page_bounds(app, iced::Size::new(1000., 700.))
}
fn peek(app: &mut App, on: bool) {
    let _ = app.update(Msg::Peek(on));
}
#[test]
fn the_list_opens_from_the_edge_and_the_keyboard() {
    let desk = Desk::new();
    let (mut app, id, _) = imported(&desk);
    read(&mut app, id, "book-salt");
    assert!(!app.list_shown());
    // The list lies over the desk, so the words stay where they are.
    let still = text_bounds(&app);
    peek(&mut app, true);
    assert!(app.list_shown() && text_bounds(&app) == still);
    peek(&mut app, false);
    assert!(!app.list_shown());

    press(&mut app, Named::F6);
    assert!(app.list_shown() && text_bounds(&app) == still);
    press(&mut app, Named::Escape);
    assert!(!app.list_shown() && app.typing());
    press(&mut app, Named::F6);
    press(&mut app, Named::Enter);
    let _ = app.update(Msg::Released);
    assert!(!app.list_shown());

    let _ = app.update(Msg::Chosen("&Chapters".into()));
    assert!(app.list_shown());
    assert_eq!(focused(&app), "Prologue");
    type_in(&mut app, "x");
    assert!(!app.list_shown());
    peek(&mut app, true);
    type_in(&mut app, "y");
    assert!(!app.list_shown());
    peek(&mut app, true);
    go(&mut app, "c1");
    assert!(!app.list_shown());
    peek(&mut app, true);
    press(&mut app, Named::Escape);
    assert!(!app.list_shown());

    // A text file has no chapters.
    let _ = app.update_with_confirmation(Msg::New, || true);
    peek(&mut app, true);
    assert!(!app.list_shown());
    let view = app.items(crate::menu::Menu::View);
    assert!(view.iter().all(|item| !item.label.contains("hapters")));
}
#[test]
fn a_pinned_list_stays_after_a_restart() {
    let desk = Desk::new();
    let (mut app, id, _) = imported(&desk);
    read(&mut app, id, "book-salt");
    assert_eq!(labels(&app)[2], "Keep open");
    let still = text_bounds(&app);
    let _ = app.update(Msg::Chosen("Keep chapters &open".into()));
    assert!(app.list_shown() && text_bounds(&app) != still);
    assert_eq!(labels(&app)[2], "• Keep open");
    type_in(&mut app, "x");
    press(&mut app, Named::Escape);
    peek(&mut app, false);
    assert!(app.list_shown());
    let close = app.update(Msg::Close);
    assert!(run(&mut app, close));
    let mut app = desk_relaunch(&desk, app);
    assert!(app.screen == Screen::Page && app.list_shown());
    // The button at the head of the list lets it close again.
    let _ = app.update(Msg::KeepChapters);
    assert!(!app.list_shown());
}
#[test]
fn the_list_is_arranged_the_same_pinned_or_not() {
    for pinned in [false, true] {
        let desk = Desk::new();
        let (mut app, id, _) = imported(&desk);
        read(&mut app, id, "book-salt");
        if pinned {
            let _ = app.update(Msg::KeepChapters);
        }
        // Adding by mouse keeps the list while the kind is chosen.
        peek(&mut app, true);
        let _ = app.update(Msg::AddAt(Some("c1".into())));
        peek(&mut app, false);
        assert!(app.list_shown());
        let _ = app.update(Msg::Add("chapter"));
        assert_eq!(ids(&app).len(), 7);
        assert_eq!(app.list_shown(), pinned);
        let new = current(&app).to_owned();

        // So does a drag.
        peek(&mut app, true);
        let _ = app.update(Msg::Over("c3".into(), None));
        let _ = app.update(Msg::Pressed);
        let _ = app.update(Msg::Drag(point(50., 50.)));
        let _ = app.update(Msg::Drag(point(50., 60.)));
        peek(&mut app, false);
        assert!(app.list_shown());
        let _ = app.update(Msg::Over("c9".into(), None));
        let _ = app.update(Msg::Drop);
        assert_eq!(ids(&app)[0], "c3");
        assert_eq!(app.list_shown(), pinned);

        press(&mut app, Named::F6);
        let _ = app.update(Msg::Key(Key::Named(Named::ArrowUp), Modifiers::ALT, false));
        assert!(app.list_shown());
        let at = ids(&app).iter().position(|id| *id == new).unwrap();
        press(&mut app, Named::Delete);
        assert_eq!(ids(&app).len(), 6, "{at}");
        assert!(!ids(&app).contains(&new));
        press(&mut app, Named::Escape);
        assert_eq!(app.list_shown(), pinned);
    }
}

// The words drawn on the page's window, whatever their colour.
pub fn drawn(app: &App) -> Vec<String> {
    use iced::advanced::{layout, renderer::Headless, widget};
    struct Words(Vec<String>);
    impl widget::Operation for Words {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn widget::Operation)) {
            operate(self);
        }
        fn text(&mut self, _: Option<&widget::Id>, _: iced::Rectangle, text: &str) {
            self.0.push(text.to_owned());
        }
    }
    let renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        Default::default(),
        iced::Pixels(16.),
        Some("tiny-skia"),
    ))
    .unwrap();
    let mut view = app.view();
    let mut tree = widget::Tree::new(&view);
    let limits = layout::Limits::new(iced::Size::ZERO, iced::Size::new(1050., 780.));
    let node = view.as_widget_mut().layout(&mut tree, &renderer, &limits);
    let mut words = Words(Vec::new());
    let place = layout::Layout::new(&node);
    view.as_widget_mut()
        .operate(&mut tree, place, &renderer, &mut words);
    words.0
}
#[test]
fn typing_hides_controls_without_moving_the_text() {
    use crate::theme::tests::page_bounds;
    for pinned in [false, true] {
        for night in [false, true] {
            for (width, height) in [(780., 480.), (1050., 780.)] {
                let desk = Desk::new();
                let (mut app, id, _) = imported(&desk);
                read(&mut app, id, "book-salt");
                let _ = app.update(Msg::MenuHeight(20.));
                let _ = app.update(Msg::Night(night));
                if pinned {
                    let _ = app.update(Msg::KeepChapters);
                }
                let before = page_bounds(&app, iced::Size::new(width, height));
                assert!(!app.quiet() && !app.menu_model().hidden);
                type_in(&mut app, "x");
                assert!(app.quiet() && app.menu_model().hidden);
                // Without the menu bar the window starts that much higher, so the
                // same place on the screen is that much further down in it.
                let after = page_bounds(&app, iced::Size::new(width, height + 20.));
                let moved = iced::Rectangle {
                    y: before.y + 20.,
                    ..before
                };
                assert_eq!(after, moved, "{pinned} {night} {width}");
                assert_eq!(app.page_status(), "Unsaved changes");
                assert!(drawn(&app).contains(&"Unsaved changes".into()));
                assert!(drawn(&app).iter().any(|word| word.ends_with(" words")));
                // An entry only the list names.
                assert!(!drawn(&app).contains(&"Part I".into()));
            }
        }
    }
}
#[test]
fn quiet_ends_with_the_pointer_a_menu_key_or_a_question() {
    let desk = Desk::new();
    let (mut app, id, _) = imported(&desk);
    read(&mut app, id, "book-salt");
    let quieten = |app: &mut App| {
        type_in(app, "x");
        assert!(app.quiet());
    };
    // The first report only says where the pointer is: hiding the bar moves the
    // window under a pointer that stays still.
    quieten(&mut app);
    let _ = app.update(Msg::Stir(point(300., 300.)));
    let _ = app.update(Msg::Stir(point(301., 301.)));
    assert!(app.quiet());
    let _ = app.update(Msg::Stir(point(310., 300.)));
    assert!(!app.quiet());
    for key in [Named::Alt, Named::F10, Named::Escape, Named::F6] {
        quieten(&mut app);
        press(&mut app, key);
        assert!(!app.quiet(), "{key:?}");
        press(&mut app, Named::Escape);
    }
    quieten(&mut app);
    let _ = app.update(Msg::Chosen("&About NeoFlash".into()));
    assert!(!app.quiet());
    let _ = app.update(Msg::Stay);
    assert!(!app.quiet());
    quieten(&mut app);
    let _ = app.update(Msg::Unfocused);
    assert!(!app.quiet());
    quieten(&mut app);
    let _ = app.update(Msg::Shelf);
    assert!(!app.quiet());
    // A title is writing too.
    read(&mut app, id, "book-salt");
    let _ = app.update(Msg::TitleEdit);
    assert!(!app.quiet());
    let _ = app.update(Msg::Title("Sea".into()));
    assert!(app.quiet());
}
#[test]
fn a_failed_save_stays_in_view_while_quiet() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "c1");
    lock(&chapter(&dir, "c1"), true);
    type_in(&mut app, "x");
    autosave(&mut app);
    type_in(&mut app, "y");
    assert!(app.quiet());
    let words = drawn(&app);
    for shown in [&app.page_status()[..], "Retry", "Save as…"] {
        assert!(words.contains(&shown.into()), "{shown}: {words:?}");
    }
    assert!(app.page_status().starts_with("Not saved"));
    lock(&chapter(&dir, "c1"), false);
    let _ = app.update(Msg::Retry);
    assert!(!app.dirty);
}
#[test]
fn composing_does_not_hide_controls_or_lose_escape() {
    let desk = Desk::new();
    let (mut app, id, _) = imported(&desk);
    read(&mut app, id, "book-salt");
    let _ = app.update(Msg::Composing(true));
    assert!(!app.quiet());
    let _ = app.update(Msg::Composing(false));
    type_in(&mut app, "മഴ");
    assert!(app.quiet());
    let _ = app.update(Msg::Composing(true));
    press(&mut app, Named::Escape);
    assert!(!app.quiet());
    let _ = app.update(Msg::Composing(false));
    assert!(app.typing());
}
const NOTE: &str = "<span class=\"fn\" data-note=\"n\" contenteditable=\"false\">\u{200b}</span>";
#[test]
fn numbers_run_through_the_book() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    put(
        &dir,
        "book-salt/chapters/c1.html",
        format!("<p>a{NOTE}b{NOTE}</p>"),
    );
    put(
        &dir,
        "book-salt/chapters/c2.html",
        format!("<p>c{NOTE}d</p>"),
    );
    let files = listing(&dir);
    read(&mut app, id, "book-salt");
    go(&mut app, "c1");
    assert_eq!(app.editor.text(), "a¹b²");
    go(&mut app, "c2");
    assert_eq!(app.editor.text(), "c³d");
    // Its number is its own again when it stands above Chapter 1.
    act(&mut app, Action::Move(Motion::DocumentEnd));
    app.move_entry("c2", Some("p1".into()));
    let _ = app.update(Msg::Frame);
    assert_eq!(app.editor.text(), "c¹d");
    assert_eq!(app.editor.content.cursor().position.column, "c¹d".len());
    go(&mut app, "c1");
    assert_eq!(app.editor.text(), "a²b³");
    let _ = app.update(Msg::Undo);
    go(&mut app, "c1");
    assert_eq!(app.editor.text(), "a¹b²");
    // The list of chapters changed, and no chapter did.
    let chapters = |all: &std::collections::BTreeMap<PathBuf, _>| {
        let own = all
            .keys()
            .filter(|name| name.starts_with("book-salt/chapters"));
        own.cloned().collect::<Vec<_>>()
    };
    let now = listing(&dir);
    for name in chapters(&files) {
        assert!(files[&name] == now[&name], "{name:?}");
    }
}
#[test]
fn numbering_changes_no_file() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    put(
        &dir,
        "book-salt/chapters/c9.html",
        format!("<p>{}</p>", format!("a{NOTE}").repeat(11)),
    );
    put(
        &dir,
        "book-salt/chapters/c1.html",
        format!("<p>One{NOTE} two</p>"),
    );
    let files = listing(&dir);
    read(&mut app, id, "book-salt");
    go(&mut app, "c1");
    assert_eq!(app.editor.text(), "One¹² two");
    assert!(!app.dirty && !app.modified() && !app.history.can(true) && !drafted(&app));
    assert_eq!(app.page_status(), "Saved");
    go(&mut app, "c2");
    go(&mut app, "c1");
    assert!(!app.dirty && !app.history.can(true) && listing(&dir) == files);
    // What is typed after it comes back after a crash, with its caret.
    act(&mut app, Action::Move(Motion::DocumentStart));
    for _ in 0..4 {
        act(&mut app, Action::Move(Motion::Right));
    }
    type_in(&mut app, " മഴ");
    let caret = app.editor.content.cursor().position;
    assert_eq!(caret.column, "One¹² മഴ".len());
    let store = app.store.as_ref().unwrap();
    store.write(&app.draft()).unwrap();
    let app = desk_relaunch(&desk, app);
    assert_eq!(app.editor.text(), "One¹² മഴ two");
    assert_eq!(app.editor.content.cursor().position, caret);
}
