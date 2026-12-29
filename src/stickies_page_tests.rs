use super::*;
use crate::{
    aside::tests::{caret_of, html, read_only, said},
    neo::tests::put,
    shelf::tests::{Desk, imported, read},
    studio::tests::drawn,
    versions::tests::look,
};
use iced::widget::text_editor::{Action, Edit as Typing, Motion};
use keyboard::{Key, Modifiers, key::Named};

use serde_json::{Value, json};
use std::fs;
use stickies::{Edit, Sticky};

fn flag(id: &str) -> String {
    format!("<span class=\"ph-mark\" data-sid=\"{id}\" contenteditable=\"false\">⚑</span>")
}
fn note(book: &Path, id: &str, chapter: &str, words: &str) {
    let sticky = Sticky::new(id, chapter).with_text(words);
    let put = Edit::Put {
        at: usize::MAX,
        sticky,
    };
    stickies::change(book, &[put], &mut |_| Ok(())).unwrap();
}
// Two chapters: two flags in one line of the first, and one in the second.
fn begin(desk: &Desk) -> (App, PathBuf) {
    let (mut app, id, dir) = imported(desk);
    let book = dir.join("book-salt");
    put(
        &dir,
        "book-salt/book.json",
        r#"{"id":"book-salt","title":"Salt","chapterOrder":["c1","c2"]}"#,
    );
    let first = format!("<p>Tide {} and ferry {} times.</p>", flag("a1"), flag("a2"));
    put(&dir, "book-salt/chapters/c1.html", first);
    let second = format!("<p>മഴ പെയ്തു.{}</p>", flag("b"));
    put(&dir, "book-salt/chapters/c2.html", second);
    note(&book, "b", "c2", "Rain?");
    note(&book, "a1", "c1", "Check the tide\nand the moon");
    note(&book, "a2", "c1", "Ferry");
    note(&book, "lost", "gone", "Nowhere now");
    app.moment = || 1_798_114_445_678;
    read(&mut app, id, "book-salt");
    let _ = app.update(Msg::OpenChapter("c2".into()));
    (app, book)
}
fn press(app: &mut App, key: Key, held: Modifiers) {
    let _ = app.update(Msg::Key(key, held, false));
    let _ = app.update(Msg::Released);
}
fn act(app: &mut App, act: Act) {
    let _ = app.update(Msg::Stickies(act));
}
fn ctrl(app: &mut App, letter: &str) {
    let key = Key::Character(letter.into());
    let _ = app.update(Msg::Key(key, Modifiers::COMMAND, false));
}
fn rows(app: &App) -> Vec<&str> {
    let page = app.noted_page.as_ref().unwrap();
    page.rows.iter().map(|row| &row.id[..]).collect()
}
fn kept(book: &Path) -> Vec<(String, String, String)> {
    let all = stickies::list(book).unwrap();
    all.iter()
        .map(|note| {
            let chapter = note.chapter().unwrap_or_default().to_owned();
            (note.id().into(), chapter, note.text().into())
        })
        .collect()
}
fn chapter(book: &Path, id: &str) -> String {
    fs::read_to_string(book.join(format!("chapters/{id}.html"))).unwrap_or_default()
}
// The pages and the list, to the byte.
fn whole(book: &Path) -> [String; 3] {
    let list = fs::read_to_string(book.join("stickies.json")).unwrap();
    [chapter(book, "c1"), chapter(book, "c2"), list]
}
fn labels(app: &App) -> Vec<String> {
    app.controls().into_iter().map(|(label, _)| label).collect()
}
fn shows(app: &App, words: &str) -> bool {
    drawn(app).iter().any(|line| line.contains(words))
}

#[test]
fn notes_are_listed_in_the_order_of_the_book() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let mut all = fs::read_to_string(book.join("stickies.json")).unwrap();
    all = all.replacen(
        '[',
        r#"[{"id":"done","chapterId":"c1","resolved":true},"#,
        1,
    );
    fs::write(book.join("stickies.json"), all).unwrap();
    act(&mut app, Act::Open);
    assert_eq!(app.screen, Screen::Stickies);
    assert_eq!(rows(&app), ["a1", "a2", "b", "lost"]);
    let page = app.noted_page.as_ref().unwrap();
    assert_eq!(page.rows[0].name, "Chapter 1");
    assert_eq!(page.rows[2].name, "Chapter 2");
    assert_eq!(page.rows[3].name, "Not on a page");
    assert!(page.rows[1].around.contains("ferry ⚑"));
    for words in [
        "Check the tide",
        "Chapter 2",
        "Not on a page",
        "Nowhere now",
    ] {
        assert!(shows(&app, words), "{words}");
    }
}
#[test]
fn a_note_without_a_flag_can_only_be_resolved() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    act(&mut app, Act::Open);
    act(&mut app, Act::Pick(3));
    assert_eq!(labels(&app), ["Resolve", "Close"]);
    press(&mut app, Key::Named(Named::Enter), Modifiers::empty());
    assert_eq!(app.screen, Screen::Stickies);
    let before = kept(&book);
    act(&mut app, Act::Resolve);
    assert_eq!(rows(&app), ["a1", "a2", "b"]);
    assert!(!kept(&book).iter().any(|note| note.0 == "lost"));
    ctrl(&mut app, "z");
    assert_eq!(kept(&book), before);
    assert_eq!(rows(&app), ["a1", "a2", "b", "lost"]);
    ctrl(&mut app, "y");
    assert_eq!(rows(&app), ["a1", "a2", "b"]);
}
#[test]
fn go_to_opens_the_right_flag() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk);
    act(&mut app, Act::Open);
    press(&mut app, Key::Named(Named::ArrowDown), Modifiers::empty());
    press(&mut app, Key::Named(Named::Enter), Modifiers::empty());
    assert_eq!(app.screen, Screen::Page);
    assert_eq!(app.on_page(), Some("c1"));
    assert_eq!(app.unsaved_note(), None);
    assert!(shows(&app, "Sticky note"));
    let _ = app.update(Msg::JotDone);
    assert_eq!(caret_of(&app), (0, "Tide ⚑ and ferry ⚑ ".len()));
}
#[test]
fn go_to_a_flag_that_another_program_removed_opens_the_chapter() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    act(&mut app, Act::Open);
    put(&book, "chapters/c1.html", "<p>Gone.</p>");
    act(&mut app, Act::GoTo);
    assert_eq!((app.screen, app.on_page()), (Screen::Page, Some("c1")));
    assert!(app.jotter.is_none() && html(&app) == "<p>Gone.</p>");
}
#[test]
fn resolve_and_undo_from_the_list() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let _ = app.update(Msg::Edit(Action::Move(Motion::DocumentEnd)));
    let caret = caret_of(&app);
    let before = whole(&book);
    act(&mut app, Act::Open);
    press(&mut app, Key::Named(Named::Delete), Modifiers::empty());
    assert_eq!(app.screen, Screen::Stickies);
    assert_eq!(rows(&app), ["a2", "b", "lost"]);
    assert_eq!(said(&app), "Sticky note removed. Ctrl+Z brings it back.");
    assert!(!chapter(&book, "c1").contains("a1"));
    ctrl(&mut app, "z");
    assert_eq!(app.screen, Screen::Stickies);
    assert_eq!(rows(&app), ["a1", "a2", "b", "lost"]);
    assert_eq!(whole(&book), before);
    ctrl(&mut app, "y");
    assert_eq!(rows(&app), ["a2", "b", "lost"]);
    press(&mut app, Key::Named(Named::Escape), Modifiers::empty());
    assert_eq!((app.screen, app.on_page()), (Screen::Page, Some("c2")));
    assert_eq!(caret_of(&app), caret);
    // And on the page, undo still works.
    let _ = app.update(Msg::Undo);
    assert_eq!(whole(&book), before);
}
#[test]
fn joining_takes_the_flags_along() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    // The chapter's own page of notes goes along, and comes back too.
    put(&book, "notes-c2.html", "<p>About rain</p>");
    let notes = |id| fs::read_to_string(book.join(format!("notes-{id}.html"))).unwrap_or_default();
    let before = whole(&book);
    let _ = app.update(Msg::Edit(Action::Move(Motion::DocumentStart)));
    let _ = app.update(Msg::Edit(Action::Edit(Typing::Backspace)));
    assert!(app.refused.is_none(), "{:?}", app.refused);
    assert_eq!(app.on_page(), Some("c1"));
    assert!(kept(&book).iter().any(|n| n.0 == "b" && n.1 == "c1"));
    assert!(chapter(&book, "c1").contains(&flag("b")));
    assert!(notes("c1").contains("About rain"));
    let _ = app.update(Msg::Undo);
    assert_eq!(whole(&book), before);
    assert!(notes("c2").contains("About rain") && !notes("c1").contains("About rain"));
    // Words written to the note afterwards are not taken back by redo and undo.
    let _ = app.update(Msg::Redo);
    note(&book, "b", "c1", "Later words");
    put(&book, "notes-c1.html", "<p>Typed in NEO since</p>");
    let _ = app.update(Msg::Undo);
    assert!(kept(&book).contains(&("b".into(), "c2".into(), "Later words".into())));
    assert!((notes("c1") + &notes("c2")).contains("Typed in NEO since"));
}
#[test]
fn removing_and_undoing_pairs_them_again() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let before = whole(&book);
    let _ = app.update(Msg::RemoveEntry("c1".into()));
    let _ = app.update(Msg::RemoveSure);
    assert!(app.refused.is_none(), "{:?}", app.refused);
    act(&mut app, Act::Open);
    assert_eq!(rows(&app), ["b", "a1", "a2", "lost"]);
    let page = app.noted_page.as_ref().unwrap();
    assert_eq!(page.rows[1].name, "Not on a page");
    act(&mut app, Act::Leave);
    let _ = app.update(Msg::Undo);
    assert_eq!(whole(&book), before);
    act(&mut app, Act::Open);
    assert_eq!(rows(&app), ["a1", "a2", "b", "lost"]);
}
#[test]
fn the_chapter_list_marks_chapters_with_flags() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk);
    let _ = app.update(Msg::Peek(true));
    assert!(shows(&app, "Chapter 1 ⚑") && shows(&app, "Chapter 2 ⚑"));
    act(&mut app, Act::Open);
    act(&mut app, Act::Pick(2));
    act(&mut app, Act::Resolve);
    act(&mut app, Act::Leave);
    let _ = app.update(Msg::Peek(true));
    assert!(shows(&app, "Chapter 1 ⚑") && !shows(&app, "Chapter 2 ⚑"));
}
#[test]
fn a_restore_with_an_old_flag_loses_nothing() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let _ = app.update(Msg::Save);
    // The note goes, and then the snapshot brings its flag back.
    act(&mut app, Act::Open);
    act(&mut app, Act::Pick(2));
    act(&mut app, Act::Resolve);
    act(&mut app, Act::Leave);
    let others = kept(&book);
    look(&mut app);
    let _ = app.update(Msg::Versions(versions::Act::Show(0)));
    let _ = app.update(Msg::Versions(versions::Act::Restore(true)));
    let _ = app.update(Msg::Versions(versions::Act::Sure));
    assert!(chapter(&book, "c2").contains(&flag("b")));
    let mut with = others.clone();
    with.push(("b".into(), "c2".into(), String::new()));
    assert_eq!(kept(&book), with);
    let _ = app.update(Msg::Undo);
    assert_eq!(kept(&book), others);
}
#[test]
fn an_empty_list_says_so_and_an_unreadable_one_too() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    act(&mut app, Act::Open);
    for _ in 0..4 {
        act(&mut app, Act::Resolve);
    }
    assert!(shows(&app, "No sticky notes."), "{:?}", drawn(&app));
    assert_eq!(labels(&app), ["Close"]);
    act(&mut app, Act::Leave);
    fs::write(book.join("stickies.json"), "{").unwrap();
    act(&mut app, Act::Open);
    assert!(shows(&app, "Sticky notes cannot be read."));
    assert_eq!(labels(&app), ["Close"]);
    act(&mut app, Act::Resolve);
    assert_eq!(fs::read_to_string(book.join("stickies.json")).unwrap(), "{");
}
#[test]
fn the_screen_is_in_view_and_the_keys_stay_on_it() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let names = |app: &App, menu| -> Vec<String> {
        let items = app.items(menu);
        items
            .iter()
            .map(|item| item.label.replace('&', ""))
            .collect()
    };
    assert!(names(&app, menu::Menu::View).contains(&"Sticky notes".into()));
    act(&mut app, Act::Open);
    assert_eq!(names(&app, menu::Menu::File), ["Exit"]);
    assert!(names(&app, menu::Menu::View).is_empty());
    act(&mut app, Act::Resolve);
    assert_eq!(names(&app, menu::Menu::Edit), ["Undo"]);
    // Tab goes to the buttons, and Enter presses the one with the ring.
    press(&mut app, Key::Named(Named::Tab), Modifiers::empty());
    press(&mut app, Key::Named(Named::Tab), Modifiers::empty());
    press(&mut app, Key::Named(Named::Enter), Modifiers::empty());
    assert_eq!(rows(&app), ["b", "lost"]);
    // Nothing that is typed reaches the page.
    let before = whole(&book);
    ctrl(&mut app, "x");
    press(&mut app, Key::Character("q".into()), Modifiers::empty());
    assert_eq!((app.screen, whole(&book)), (Screen::Stickies, before));
    // A list that cannot be written keeps the note and its words, and says why.
    read_only(&book.join("stickies.json"), true);
    act(&mut app, Act::Resolve);
    assert!(app.refused.is_some());
    read_only(&book.join("stickies.json"), false);
    assert!(kept(&book).contains(&("b".into(), "c2".into(), "Rain?".into())));
    assert_eq!(rows(&app), ["b", "lost"]);
    ctrl(&mut app, "z");
    assert!(chapter(&book, "c2").contains(&flag("b")));
}
#[test]
fn the_list_is_moved_through_by_keys_and_left_for_where_it_came_from() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    // One flag twice on a page is one note, and a resolved note's flag is not listed.
    let page = format!("<p>{}{}</p>", flag("b"), flag("b"));
    put(&book, "chapters/c2.html", page);
    let _ = app.update(Msg::OpenChapter("c1".into()));
    let _ = app.update(Msg::OpenChapter("c2".into()));
    let all = fs::read(book.join("stickies.json")).unwrap();
    let mut all: Value = serde_json::from_slice(&all).unwrap();
    for note in all.as_array_mut().unwrap() {
        if note["id"] == "a1" {
            note["resolved"] = json!(true);
        }
    }
    fs::write(book.join("stickies.json"), all.to_string()).unwrap();
    // From the title page.
    app.open_front();
    act(&mut app, Act::Open);
    assert_eq!(rows(&app), ["a2", "b", "lost"]);
    press(&mut app, Key::Named(Named::ArrowDown), Modifiers::empty());
    press(&mut app, Key::Named(Named::ArrowUp), Modifiers::empty());
    // Back from the list is Close, and Enter on it goes back.
    press(&mut app, Key::Named(Named::F6), Modifiers::SHIFT);
    press(&mut app, Key::Named(Named::Enter), Modifiers::empty());
    assert_eq!(app.screen, Screen::Page);
    assert!(app.front.is_some() && app.noted_page.is_none());
}
#[test]
fn nothing_is_resolved_in_a_book_that_changed_underneath() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    act(&mut app, Act::Open);
    // The list breaks after it was read.
    let good = fs::read_to_string(book.join("stickies.json")).unwrap();
    fs::write(book.join("stickies.json"), "{").unwrap();
    act(&mut app, Act::Resolve);
    assert!(app.refused.is_some());
    assert!(chapter(&book, "c1").contains(&flag("a1")));
    assert_eq!(fs::read_to_string(book.join("stickies.json")).unwrap(), "{");
    fs::write(book.join("stickies.json"), &good).unwrap();
    // Another program rewrites the chapter without the flag. Its page stays as it is now.
    act(&mut app, Act::Open);
    let theirs = "<p><script>x</script></p>";
    fs::write(book.join("chapters/c1.html"), theirs).unwrap();
    act(&mut app, Act::Resolve);
    assert_eq!(chapter(&book, "c1"), theirs);
    assert!(!kept(&book).iter().any(|note| note.0 == "a1"));
}
#[test]
fn what_cannot_be_resolved_says_why_and_stays() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    // A paragraph with formatting that NeoFlash does not know, and a chapter that is
    // only for reading.
    let game = format!("<p class=\"litrpg\">HP {}</p>", flag("b"));
    put(&book, "chapters/c2.html", &game);
    let _ = app.update(Msg::OpenChapter("c1".into()));
    put(&book, "chapters/c1.html", "<p><script>");
    let _ = app.update(Msg::OpenChapter("c2".into()));
    act(&mut app, Act::Open);
    let before = kept(&book);
    let at = rows(&app).iter().position(|id| *id == "b").unwrap();
    act(&mut app, Act::Pick(at));
    // It is not called loose, and it cannot be resolved: its flag would stay.
    let page = app.noted_page.as_ref().unwrap();
    assert_eq!(page.rows[at].name, "Chapter 2");
    assert_eq!(labels(&app), ["Go to", "Close"]);
    act(&mut app, Act::Resolve);
    assert_eq!((kept(&book), chapter(&book, "c2")), (before.clone(), game));
    // Another program changes the book's list.
    act(&mut app, Act::Pick(0));
    put(
        &book,
        "book.json",
        r#"{"id":"book-salt","chapterOrder":["c2"]}"#,
    );
    act(&mut app, Act::Resolve);
    assert!(app.refused.is_some());
    assert_eq!(kept(&book), before);
}
#[test]
fn a_stray_key_or_message_does_nothing() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let before = whole(&book);
    // Nothing is listed yet.
    act(&mut app, Act::Leave);
    let _ = app.stickies_view();
    assert_eq!(app.screen, Screen::Page);
    act(&mut app, Act::Open);
    press(&mut app, Key::Named(Named::Home), Modifiers::empty());
    for _ in 0..4 {
        act(&mut app, Act::Resolve);
    }
    act(&mut app, Act::GoTo);
    assert_eq!(app.screen, Screen::Stickies);
    // Redo says what it did.
    ctrl(&mut app, "z");
    ctrl(&mut app, "y");
    assert_eq!(said(&app), "Sticky note removed. Ctrl+Z brings it back.");
    for _ in 0..4 {
        ctrl(&mut app, "z");
    }
    assert_eq!(whole(&book), before);
}
#[test]
fn the_list_does_not_open_over_words_that_cannot_be_saved() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let _ = app.update(Msg::Edit(Action::Edit(Typing::Insert('x'))));
    let page = book.join("chapters/c2.html");
    read_only(&page, true);
    act(&mut app, Act::Open);
    read_only(&page, false);
    assert_eq!((app.screen, app.dirty), (Screen::Page, true));
    assert!(app.noted_page.is_none());
}
#[test]
fn a_restored_flag_that_now_sits_elsewhere_gets_its_own_note() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let _ = app.update(Msg::Save);
    // The flag moves from the second chapter to the first, and then the second is
    // restored from a snapshot that still has it.
    put(&book, "chapters/c2.html", "<p>Dry.</p>");
    put(
        &book,
        "chapters/c1.html",
        format!("<p>Moved {}</p>", flag("b")),
    );
    let _ = app.update(Msg::OpenChapter("c1".into()));
    let _ = app.update(Msg::OpenChapter("c2".into()));
    look(&mut app);
    let _ = app.update(Msg::Versions(versions::Act::Show(0)));
    let chapters = &app.past.as_ref().unwrap().chapters;
    let at = chapters.iter().position(|c| c.id == "c2").unwrap();
    let _ = app.update(Msg::Versions(versions::Act::Chapter(at)));
    let _ = app.update(Msg::Versions(versions::Act::Restore(false)));
    let _ = app.update(Msg::Versions(versions::Act::Sure));
    assert!(chapter(&book, "c2").contains('⚑') && !chapter(&book, "c2").contains(&flag("b")));
    let all = kept(&book);
    let copies = all.iter().filter(|note| note.2 == "Rain?");
    assert_eq!(copies.count(), 2, "{all:?}");
}
// For acceptance: tools/check-neo-copy.js --stickies <library> <book> <folder>
//   NEOFLASH_COPY=<folder>/<book> NEOFLASH_NAMES=<its output> cargo test sticky_notes_match -- --ignored
#[test]
#[ignore = "needs a copy and the output of tools/check-neo-copy.js"]
fn sticky_notes_match_what_neo_reads_and_writes() {
    let var = |name| std::env::var_os(name).expect("both variables are set");
    let book = PathBuf::from(var("NEOFLASH_COPY"));
    let printed = fs::read_to_string(var("NEOFLASH_NAMES")).unwrap();
    let theirs = printed
        .lines()
        .filter_map(|line| line.strip_prefix("NEO sticky\t"));
    let theirs: Vec<Value> = theirs
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let ours = kept(&book);
    let ours: Vec<Value> = ours
        .iter()
        .map(|(id, chapter, text)| json!({ "id": id, "chapter": chapter, "text": text }))
        .collect();
    assert_eq!(ours, theirs);
    // Every flag, NEO's own too, is read on its page and has its note.
    let meta: Value = serde_json::from_slice(&fs::read(book.join("book.json")).unwrap()).unwrap();
    let mut found = 0;
    for id in meta["chapterOrder"].as_array().unwrap() {
        let html = chapter(&book, id.as_str().unwrap());
        for flag in Chapter::parse(&html).unwrap().flags() {
            let note = theirs.iter().find(|note| note["id"] == flag.as_str());
            assert_eq!(note.expect("a note")["chapter"], *id);
            found += 1;
        }
    }
    assert!(found > 2);
}
