use super::*;
use crate::{
    chapters::fault,
    neo::tests::put,
    shelf::tests::{Desk, imported, read, type_in},
};
use iced::widget::text_editor::{Action, Cursor, Edit as Typing, Motion, Position};
use keyboard::{
    Key, Modifiers,
    key::{Code, Physical},
};
use std::fs;

const PAGE: &str = "<p>He <i>waited</i> here.</p><p>മഴ പെയ്തു.</p><p class=\"ghost\">A note</p>\
                    <p>Then he left.</p>";
pub const REST: &str = "<p>He <i>wa</i> he left.</p>";
const SELECT: &str = "Select a passage first, then press Ctrl+Shift+D.";

// The last chapter of the made-up book, "Chapter 1" of its second part.
pub fn begin(desk: &Desk) -> (App, PathBuf) {
    let (mut app, id, dir) = imported(desk);
    put(&dir, "book-salt/chapters/c3.html", PAGE);
    app.clock = || Now {
        day: 20_000,
        hour: 12,
    };
    app.moment = || 1_798_114_445_678;
    read(&mut app, id, "book-salt");
    let _ = app.update(Msg::OpenChapter("c3".into()));
    (app, dir.join("book-salt"))
}
pub fn select(app: &mut App, from: (usize, usize), to: (usize, usize)) {
    let at = |(line, column)| Position { line, column };
    app.editor.content.move_to(Cursor {
        position: at(to),
        selection: Some(at(from)),
    });
}
pub fn set_aside(app: &mut App) {
    let _ = app.update(Msg::Darling(Act::Move));
}
// From the middle of the italic word to the middle of the last paragraph.
pub fn halves(app: &mut App) {
    select(app, (0, 5), (3, 4));
}
pub fn file(book: &Path) -> String {
    fs::read_to_string(book.join("chapters/c3.html")).unwrap()
}
fn stored(book: &Path) -> String {
    fs::read_to_string(book.join("darlings.json")).unwrap()
}
pub fn darlings(book: &Path) -> Vec<Darling> {
    darlings::list(book).unwrap()
}
pub fn html(app: &App) -> String {
    app.editor.chapter().unwrap().html()
}
pub fn caret_of(app: &App) -> (usize, usize) {
    let at = app.editor.content.cursor().position;
    (at.line, at.column)
}
pub fn said(app: &App) -> &str {
    app.said.as_deref().unwrap_or_default()
}
pub fn read_only(path: &Path, on: bool) {
    let mut rights = fs::metadata(path).unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    rights.set_readonly(on);
    fs::set_permissions(path, rights).unwrap();
}

#[test]
fn a_passage_goes_to_darlings_and_the_caret_stays() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    halves(&mut app);
    set_aside(&mut app);
    assert_eq!((&html(&app)[..], &file(&book)[..]), (REST, REST));
    assert!(!app.dirty && app.refused.is_none());
    assert_eq!(said(&app), "Moved to Darlings. Ctrl+Z brings it back.");
    let all = darlings(&book);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].text(), "ited here.\nമഴ പെയ്തു.\nA note\nThen");
    assert_eq!(
        (all[0].chapter(), all[0].label()),
        (Some("c3"), "Chapter 1")
    );
    assert_eq!(all[0].date(), Some(1_798_114_445_678));
    let caret = app.editor.content.cursor();
    assert_eq!((caret.position.line, caret.position.column), (0, 5));
    assert!(caret.selection.is_none());
    // The newest is first, and what was typed goes into the book too.
    type_in(&mut app, "new ");
    select(&mut app, (0, 0), (0, 2));
    set_aside(&mut app);
    assert!(file(&book).contains("new "));
    let texts: Vec<_> = darlings(&book).iter().map(|d| d.text().len()).collect();
    assert_eq!((texts.len(), texts[0]), (2, 2));
}
// Everything is stopped at every step of writing, once as an error, and once as if the
// computer went off there. The passage is always in the book or in Darlings.
#[test]
fn a_passage_is_in_darlings_before_it_leaves_the_page() {
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Do {
        Move,
        Undo,
        Redo,
    }
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    // Today's snapshot of the book is there already.
    app.keep_morning();
    let list = book.join("darlings.json");
    for what in [Do::Move, Do::Undo, Do::Redo] {
        for off in [false, true] {
            let mut stops = 0;
            loop {
                fs::write(book.join("chapters/c3.html"), PAGE).unwrap();
                let _ = fs::remove_file(&list);
                let _ = app.update(Msg::OpenChapter("c1".into()));
                let _ = app.update(Msg::OpenChapter("c3".into()));
                app.history.clear();
                halves(&mut app);
                if what != Do::Move {
                    set_aside(&mut app);
                }
                if what == Do::Redo {
                    let _ = app.update(Msg::Undo);
                }
                let before = (html(&app), app.today());
                fault::stop_at(stops, off);
                match what {
                    Do::Move => set_aside(&mut app),
                    Do::Undo => drop(app.update(Msg::Undo)),
                    Do::Redo => drop(app.update(Msg::Redo)),
                }
                let stopped = fault::clear();
                let at = format!("{what:?} {off} {stops}");
                let there = file(&book) == PAGE;
                let kept = darlings(&book).iter().any(|d| d.text().contains("പെയ്തു"));
                assert!(there || kept, "nowhere: {at}");
                assert!(there || file(&book) == REST, "{at}");
                if !stopped {
                    assert!(app.refused.is_none(), "{at}");
                    assert_eq!(there, what == Do::Undo, "{at}");
                    assert_ne!(there, kept, "{at}");
                    break;
                }
                if !off {
                    // It is done, or it says so. The page is what the file is.
                    if app.refused.is_none() {
                        assert_eq!((there, kept), (what == Do::Undo, what != Do::Undo), "{at}");
                    } else if !(there && kept) {
                        assert_eq!((html(&app), app.today()), before, "{at}");
                    }
                    assert_eq!(html(&app), file(&book), "{at}");
                    assert!(!app.dirty && app.failed.is_none(), "{at}");
                }
                stops += 1;
            }
            assert!(stops >= 6, "{what:?} {off} {stops}");
        }
    }
}
#[test]
fn undo_and_redo_move_it_back_and_forth() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    // Typing before and after it is undone as before.
    let _ = app.update(Msg::Edit(Action::Move(Motion::DocumentEnd)));
    type_in(&mut app, " Yes.");
    let typed = html(&app);
    halves(&mut app);
    set_aside(&mut app);
    let (moved, list) = (html(&app), stored(&book));
    type_in(&mut app, "x");
    let more = html(&app);
    let go = |app: &mut App, msg: Msg| {
        let _ = app.update(msg);
        assert!(app.refused.is_none());
    };
    go(&mut app, Msg::Undo);
    assert_eq!(html(&app), moved);
    go(&mut app, Msg::Undo);
    assert_eq!((&html(&app), &file(&book)), (&typed, &typed));
    assert_eq!(stored(&book), "[]");
    // What was said about the move is no longer true.
    assert_eq!(said(&app), "");
    // The passage is selected again.
    assert_eq!(app.editor.selected(), ((0, 5), (3, 4)));
    go(&mut app, Msg::Undo);
    assert_eq!(html(&app), PAGE);
    go(&mut app, Msg::Redo);
    go(&mut app, Msg::Redo);
    assert_eq!((&html(&app), &file(&book)), (&moved, &moved));
    assert_eq!(stored(&book), list);
    go(&mut app, Msg::Redo);
    assert_eq!(html(&app), more);
    // From another chapter too.
    let _ = app.update(Msg::OpenChapter("c1".into()));
    go(&mut app, Msg::Undo);
    go(&mut app, Msg::Undo);
    assert_eq!((&html(&app), &file(&book)), (&typed, &typed));
    assert_eq!(app.book.as_ref().unwrap().current, "c3");
}
#[test]
fn darlings_that_cannot_be_saved_leave_the_page_alone() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    fs::write(book.join("darlings.json"), "{}").unwrap();
    halves(&mut app);
    let today = app.today();
    set_aside(&mut app);
    assert_eq!(
        app.page_status(),
        "Darlings could not be saved, so the passage stayed on your page."
    );
    assert_eq!((&html(&app)[..], &file(&book)[..]), (PAGE, PAGE));
    assert_eq!((stored(&book), app.today()), ("{}".into(), today));
    assert!(!app.can_undo() && !app.dirty && app.said.is_none());
    assert_eq!(app.editor.selected(), ((0, 5), (3, 4)));
    // The chapter's file is what fails.
    fs::write(book.join("darlings.json"), "[]").unwrap();
    let chapter = book.join("chapters/c3.html");
    read_only(&chapter, true);
    set_aside(&mut app);
    assert_eq!(
        app.page_status(),
        "The chapter could not be saved, so the passage stayed on your page."
    );
    assert_eq!((&html(&app)[..], &stored(&book)[..]), (PAGE, "[]"));
    read_only(&chapter, false);
    set_aside(&mut app);
    assert_eq!((html(&app), darlings(&book).len()), (REST.into(), 1));
    read_only(&chapter, true);
    let _ = app.update(Msg::Undo);
    assert_eq!(
        app.page_status(),
        "The chapter could not be saved, so the passage stayed in Darlings."
    );
    assert_eq!((html(&app), darlings(&book).len()), (REST.into(), 1));
    read_only(&chapter, false);
    // Now Darlings cannot let it go. It is in both places, and redo goes on from there.
    read_only(&book.join("darlings.json"), true);
    let _ = app.update(Msg::Undo);
    assert_eq!(
        app.page_status(),
        "The passage is back. Darlings could not be saved, so it is there too."
    );
    assert_eq!((file(&book), darlings(&book).len()), (PAGE.into(), 1));
    read_only(&book.join("darlings.json"), false);
    let _ = app.update(Msg::Redo);
    assert_eq!((file(&book), darlings(&book).len()), (REST.into(), 1));
}
// The writer's own NEO library has no mark, and is never written.
#[test]
fn a_folder_that_is_not_a_copy_gets_no_darlings() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    fs::remove_file(book.parent().unwrap().join(import::MARK)).unwrap();
    halves(&mut app);
    set_aside(&mut app);
    assert!(app.refused.is_some() && !book.join("darlings.json").exists());
    assert_eq!((&html(&app)[..], &file(&book)[..]), (PAGE, PAGE));
}
#[test]
fn undo_after_neo_changed_the_list_keeps_both() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    halves(&mut app);
    set_aside(&mut app);
    let mut list: serde_json::Value = serde_json::from_str(&stored(&book)).unwrap();
    let theirs = serde_json::json!({ "id": "d-neo", "text": "Theirs" });
    list.as_array_mut().unwrap().insert(0, theirs);
    fs::write(book.join("darlings.json"), list.to_string()).unwrap();
    let _ = app.update(Msg::Undo);
    let left: Vec<_> = darlings(&book).iter().map(|d| d.text().into()).collect();
    assert_eq!(
        (file(&book), left),
        (PAGE.into(), vec!["Theirs".to_owned()])
    );
    let _ = app.update(Msg::Redo);
    assert_eq!((file(&book), darlings(&book).len()), (REST.into(), 2));
    // NEO wrote in the chapter meanwhile. Its version becomes the next chapter.
    let theirs = "<p>Written in NEO.</p>";
    fs::write(book.join("chapters/c3.html"), theirs).unwrap();
    let _ = app.update(Msg::Undo);
    assert_eq!(file(&book), PAGE);
    let open = app.book.as_ref().unwrap();
    let other = open.book.entries.last().unwrap();
    assert_eq!(open.book.file_of(&other.id), Some(theirs));
}
#[test]
fn nothing_selected_says_what_to_do() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let refuses = |app: &mut App| {
        app.said = None;
        set_aside(app);
        assert_eq!(said(app), SELECT);
        assert!(!book.join("darlings.json").exists());
        assert_eq!(file(&book), PAGE);
    };
    refuses(&mut app);
    // A gray line, all of it and a part of it, and the space between two words.
    for (from, to) in [((2, 0), (2, 6)), ((2, 2), (2, 4)), ((0, 9), (0, 10))] {
        select(&mut app, from, to);
        refuses(&mut app);
    }
    halves(&mut app);
    let _ = app.update(Msg::TitleEdit);
    assert!(app.naming.is_some());
    app.editor.apply(Action::Move(Motion::DocumentStart));
    refuses(&mut app);
    app.open_front();
    assert!(app.front.is_some());
    refuses(&mut app);
    // Half of a gray line cannot leave, although there are words beside it.
    let _ = app.update(Msg::OpenChapter("c1".into()));
    let _ = app.update(Msg::OpenChapter("c3".into()));
    app.said = None;
    select(&mut app, (2, 3), (3, 4));
    set_aside(&mut app);
    assert_eq!((app.page_status(), app.said.clone()), (FIXED.into(), None));
    assert_eq!(file(&book), PAGE);
}
#[test]
fn a_text_file_and_a_book_for_reading_have_no_darlings() {
    let desk = Desk::new();
    let mut app = desk.launch();
    let _ = app.update(Msg::New);
    type_in(&mut app, "Some words");
    let _ = app.update(Msg::SelectAll);
    set_aside(&mut app);
    assert_eq!((app.editor.text(), said(&app)), ("Some words".into(), ""));
    drop(app);
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    fs::remove_file(dir.join(import::MARK)).unwrap();
    read(&mut app, id, "book-salt");
    let _ = app.update(Msg::OpenChapter("c1".into()));
    let _ = app.update(Msg::SelectAll);
    set_aside(&mut app);
    assert_eq!(said(&app), "");
    assert!(!dir.join("book-salt/darlings.json").exists());
}
#[test]
fn today_goes_down_and_comes_back() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    app.sprints = 1;
    let _ = app.update(Msg::Goals);
    let _ = app.update(Msg::SprintStart);
    let sprint = |app: &App| app.sprint().map(|sprint| sprint.written);
    assert_eq!(sprint(&app), Some(0));
    let _ = app.update(Msg::Edit(Action::Move(Motion::DocumentEnd)));
    type_in(&mut app, " one two three four five");
    assert_eq!((app.today(), sprint(&app)), (5, Some(5)));
    // Three words of the first line go.
    select(&mut app, (0, 0), (0, 15));
    set_aside(&mut app);
    assert_eq!((app.today(), sprint(&app)), (2, Some(2)));
    let list: serde_json::Value = serde_json::from_str(&stored(&book)).unwrap();
    let day = clock::name(20_000);
    assert_eq!(list[0]["neoflash"]["taken"], serde_json::json!({ day: 3 }));
    let _ = app.update(Msg::Undo);
    assert_eq!((app.today(), sprint(&app)), (5, Some(5)));
    let _ = app.update(Msg::Redo);
    assert_eq!((app.today(), sprint(&app)), (2, Some(2)));
    // One that cannot leave takes nothing.
    fs::write(book.join("darlings.json"), "{}").unwrap();
    select(&mut app, (0, 0), (0, 6));
    let line = app.editor.text();
    set_aside(&mut app);
    assert!(app.refused.is_some());
    assert_eq!(
        (app.editor.text(), app.today(), sprint(&app)),
        (line, 2, Some(2))
    );
}
#[test]
fn the_key_works_with_a_malayalam_keyboard_too() {
    let press = |letter: &str, code, modifiers| {
        binding(text_editor::KeyPress {
            key: Key::Character(letter.into()),
            modified_key: Key::Character(letter.into()),
            physical_key: Physical::Code(code),
            modifiers,
            text: None,
            status: text_editor::Status::Focused { is_hovered: false },
        })
    };
    let both = Modifiers::COMMAND | Modifiers::SHIFT;
    for letter in ["d", "D", "്"] {
        let known = press(letter, Code::KeyD, both);
        let Some(text_editor::Binding::Custom(Msg::Darling(Act::Move))) = known else {
            panic!("{letter}: {known:?}");
        };
    }
    // The same for a key that was there before.
    let save = press("സ", Code::KeyS, Modifiers::COMMAND);
    assert!(matches!(
        save,
        Some(text_editor::Binding::Custom(Msg::Save))
    ));
    let alone = press("d", Code::KeyD, Modifiers::COMMAND);
    assert!(!matches!(alone, Some(text_editor::Binding::Custom(_))));
}
#[test]
fn the_command_is_in_the_edit_menu_when_words_are_selected() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk);
    let listed = |app: &App| {
        let all = app.items(menu::Menu::Edit);
        let found = all.into_iter().find(|i| i.label == "Move to &Darlings");
        found.map(|item| item.keys)
    };
    assert_eq!(listed(&app), None);
    halves(&mut app);
    assert_eq!(listed(&app), Some("Ctrl+Shift+D"));
    let _ = app.update(Msg::Chosen("Move to &Darlings".into()));
    assert_eq!(html(&app), REST);
    assert!(menu::KEYS.iter().any(|(keys, _)| *keys == "Ctrl+Shift+D"));
    // Typing afterwards goes where the passage was.
    let _ = app.update(Msg::Edit(Action::Edit(Typing::Insert('!'))));
    assert!(app.editor.text().starts_with("He wa!"));
}
