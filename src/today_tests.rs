use super::*;
use crate::{
    neo::tests::put,
    shelf::tests::{Desk, desk_relaunch, imported, read, type_in},
};
use std::{cell::Cell, fs};
use text_editor::{Action, Cursor, Edit, Motion, Position};

thread_local! {
    static TIME: Cell<Now> = const { Cell::new(Now { day: 20_000, hour: 12 }) };
}
fn time() -> Now {
    TIME.get()
}
fn set_time(day: i64, hour: u8) {
    TIME.set(Now { day, hour });
}
const OLD: &str = "<p>one two three four five six</p><p>seven eight nine ten</p>";
// The last chapter of the sample book, with ten words that were there before.
fn begin(desk: &Desk) -> (App, library::BookId, PathBuf) {
    set_time(20_000, 12);
    let (mut app, id, dir) = imported(desk);
    put(&dir, "book-salt/chapters/c3.html", OLD);
    app.clock = time;
    read(&mut app, id, "book-salt");
    go(&mut app, "c3");
    act(&mut app, Action::Move(Motion::DocumentEnd));
    (app, id, dir)
}
fn go(app: &mut App, id: &str) {
    let _ = app.update(Msg::OpenChapter(id.into()));
}
fn act(app: &mut App, action: Action) {
    let _ = app.update(Msg::Edit(action));
}
fn undo(app: &mut App) {
    let _ = app.update(Msg::Undo);
}
fn redo(app: &mut App) {
    let _ = app.update(Msg::Redo);
}
fn select(app: &mut App, from: (usize, usize), to: (usize, usize)) {
    let at = |(line, column)| Position { line, column };
    app.editor.content.move_to(Cursor {
        position: at(to),
        selection: Some(at(from)),
    });
}
fn end(app: &mut App) {
    act(app, Action::Move(Motion::DocumentEnd));
}
fn many(word: &str, times: usize) -> String {
    format!(" {word}").repeat(times)
}

#[test]
fn typing_counts_today_and_reading_does_not() {
    let desk = Desk::new();
    let (mut app, _, _) = begin(&desk);
    let total = app.words();
    assert_eq!(app.today(), 0);
    type_in(&mut app, " a b c");
    assert_eq!((app.today(), app.words()), (3, total + 3));
    go(&mut app, "c9");
    go(&mut app, "c3");
    assert_eq!((app.today(), app.words()), (3, total + 3));
    // A text file has no days.
    let _ = app.update(Msg::New);
    type_in(&mut app, "a b c");
    assert_eq!((app.today(), app.words()), (0, 3));
}
#[test]
fn undo_and_redo_return_today_to_what_it_was() {
    let desk = Desk::new();
    let (mut app, _, _) = begin(&desk);
    type_in(&mut app, &many("new", 12));
    select(&mut app, (0, 0), (0, 13));
    act(&mut app, Action::Edit(Edit::Delete));
    let mut seen = vec![app.today()];
    undo(&mut app);
    seen.push(app.today());
    undo(&mut app);
    seen.push(app.today());
    redo(&mut app);
    seen.push(app.today());
    redo(&mut app);
    seen.push(app.today());
    assert_eq!(seen, [9, 12, 0, 12, 9]);
}
#[test]
fn cutting_old_words_and_undoing_earns_nothing() {
    let desk = Desk::new();
    let (mut app, _, _) = begin(&desk);
    type_in(&mut app, " a b");
    act(&mut app, Action::SelectAll);
    act(&mut app, Action::Edit(Edit::Backspace));
    assert_eq!(app.today(), 0);
    undo(&mut app);
    assert_eq!(app.today(), 2);
}
#[test]
fn a_moved_passage_earns_nothing() {
    let desk = Desk::new();
    let (mut app, _, _) = begin(&desk);
    type_in(&mut app, " a b c");
    // The old words go and take the credit with them.
    select(&mut app, (0, 0), (0, 27));
    let _ = app.update(Msg::Cut);
    assert_eq!((app.today(), app.editor.words), (0, 7));
    end(&mut app);
    type_in(&mut app, "\none two three four five six");
    assert_eq!((app.today(), app.editor.words), (3, 13));
    undo(&mut app);
    assert_eq!(app.today(), 0);
    redo(&mut app);
    assert_eq!(app.today(), 3);
    // Undoing a cut brings the words back, so pasting them then makes a copy.
    let (mut app, _, _) = begin(&Desk::new());
    type_in(&mut app, " a b c");
    select(&mut app, (0, 0), (0, 27));
    let _ = app.update(Msg::Cut);
    undo(&mut app);
    end(&mut app);
    type_in(&mut app, "\none two three four five six");
    assert_eq!(app.today(), 9);
}
#[test]
fn ctrl_x_is_a_cut_that_is_remembered() {
    let key = |c: &str| text_editor::KeyPress {
        key: keyboard::Key::Character(c.into()),
        modified_key: keyboard::Key::Character(c.into()),
        physical_key: keyboard::key::Physical::Code(keyboard::key::Code::KeyX),
        modifiers: keyboard::Modifiers::COMMAND,
        text: None,
        status: text_editor::Status::Focused { is_hovered: false },
    };
    // Also while the keyboard writes Malayalam.
    for letter in ["x", "ം"] {
        assert!(
            matches!(
                binding(key(letter)),
                Some(text_editor::Binding::Custom(Msg::Cut))
            ),
            "{letter}"
        );
    }
}
#[test]
fn the_same_words_pasted_twice_count_once_as_new() {
    let desk = Desk::new();
    let (mut app, _, _) = begin(&desk);
    select(&mut app, (0, 0), (0, 27));
    let _ = app.update(Msg::Cut);
    end(&mut app);
    type_in(&mut app, "\none two three four five six");
    assert_eq!(app.today(), 0);
    type_in(&mut app, "\none two three four five six");
    assert_eq!(app.today(), 6);
}
#[test]
fn a_large_paste_adds_only_to_the_total() {
    let desk = Desk::new();
    let (mut app, _, _) = begin(&desk);
    let total = app.words();
    type_in(&mut app, &many("new", 99));
    assert_eq!((app.today(), app.words()), (99, total + 99));
    type_in(&mut app, &many("old", 100));
    assert_eq!((app.today(), app.words()), (99, total + 199));
    undo(&mut app);
    assert_eq!((app.today(), app.words()), (99, total + 99));
    redo(&mut app);
    assert_eq!((app.today(), app.words()), (99, total + 199));
}
#[test]
fn splitting_and_joining_leave_today_alone() {
    let desk = Desk::new();
    let (mut app, _, _) = begin(&desk);
    type_in(&mut app, " a b");
    let total = app.words();
    act(&mut app, Action::Move(Motion::DocumentStart));
    act(&mut app, Action::Move(Motion::End));
    for _ in 0..3 {
        act(&mut app, Action::Edit(Edit::Enter));
        let _ = app.update(Msg::EnterReleased);
    }
    let split = app.book.as_ref().unwrap().current.clone();
    assert!(split != "c3");
    assert_eq!((app.today(), app.words()), (2, total));
    act(&mut app, Action::Move(Motion::DocumentStart));
    act(&mut app, Action::Edit(Edit::Backspace));
    assert_eq!(app.book.as_ref().unwrap().current, "c3");
    assert_eq!((app.today(), app.words()), (2, total));
    undo(&mut app);
    undo(&mut app);
    assert_eq!((app.today(), app.words()), (2, total));
}
#[test]
fn undo_after_the_day_ends_leaves_yesterday_alone() {
    let desk = Desk::new();
    let (mut app, _, _) = begin(&desk);
    app.day_ends = 3;
    set_time(20_001, 2);
    type_in(&mut app, " a b c");
    assert_eq!(app.today(), 3);
    set_time(20_001, 3);
    assert_eq!(app.today(), 0);
    type_in(&mut app, " d");
    assert_eq!(app.today(), 1);
    undo(&mut app);
    undo(&mut app);
    assert_eq!(app.today(), 0);
    // What comes back was written yesterday.
    redo(&mut app);
    assert_eq!(app.today(), 0);
    set_time(20_001, 2);
    assert_eq!(app.today(), 3);
}
#[test]
fn a_cut_from_yesterday_is_not_new_today() {
    let desk = Desk::new();
    let (mut app, _, _) = begin(&desk);
    type_in(&mut app, " a b c");
    select(&mut app, (0, 0), (0, 27));
    let _ = app.update(Msg::Cut);
    set_time(20_001, 12);
    end(&mut app);
    type_in(&mut app, "\none two three four five six");
    assert_eq!(app.today(), 0);
}
#[test]
fn another_programs_words_are_not_mine() {
    let desk = Desk::new();
    let (mut app, id, dir) = begin(&desk);
    type_in(&mut app, " a b");
    // The other version of this chapter is kept beside it.
    put(
        &dir,
        "book-salt/chapters/c3.html",
        "<p>theirs are five more words</p>",
    );
    let _ = app.update(Msg::Save);
    let total = app.words();
    assert_eq!(
        (app.today(), app.book.as_ref().unwrap().book.entries.len()),
        (2, 7)
    );
    // A chapter that is opened again.
    put(
        &dir,
        "book-salt/chapters/c9.html",
        "<p>and here are six more words</p>",
    );
    go(&mut app, "c9");
    assert_eq!((app.today(), app.words()), (2, total + 5));
    type_in(&mut app, "x ");
    assert_eq!(app.today(), 3);
    let _ = app.update(Msg::Shelf);
    put(&dir, "book-salt/chapters/c9.html", "<p>short</p>");
    read(&mut app, id, "book-salt");
    assert_eq!(app.today(), 3);
    type_in(&mut app, "y ");
    assert_eq!(app.today(), 4);
}
#[test]
fn a_recovered_draft_counts_today() {
    let desk = Desk::new();
    let (mut app, _, dir) = begin(&desk);
    type_in(&mut app, " a b c");
    app.store.as_ref().unwrap().write(&app.draft()).unwrap();
    let mut app = desk_relaunch(&desk, app);
    app.clock = time;
    assert!(app.dirty);
    let _ = app.update(Msg::Save);
    assert_eq!(app.today(), 3);
    // Also when another program changed the chapter since.
    type_in(&mut app, " d");
    app.store.as_ref().unwrap().write(&app.draft()).unwrap();
    put(&dir, "book-salt/chapters/c3.html", "<p>theirs</p>");
    let mut app = desk_relaunch(&desk, app);
    app.clock = time;
    let _ = app.update(Msg::Save);
    assert_eq!(app.today(), 1);
    assert_eq!(
        fs::read_dir(dir.join("book-salt/chapters"))
            .unwrap()
            .count(),
        7
    );
}
