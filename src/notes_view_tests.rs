use super::*;
use crate::{
    aside::tests::read_only,
    neo::tests::{listing, put},
    shelf::tests::{Desk as Place, imported, press, read, run, set_up, type_in},
    studio::tests::drawn,
};
use iced::widget::text_editor::{Action, Edit, Motion};
use keyboard::{Key, Modifiers, key::Named};
use notes_page::Act;
use std::fs;

const EMPTY: &str = "No notes yet";
const HERE: &str = "The chapter you\u{2019}re writing";

// Does it, and everything that follows from it.
fn act(app: &mut App, act: Act) {
    let task = app.update(Msg::Notes(act));
    run(app, task);
}
fn of(id: &str) -> Page {
    Page::Chapter(id.into())
}
// A made-up book: Dedication, Prologue, a part, two chapters, a part and Chapter 1.
fn begin(place: &Place) -> (App, PathBuf) {
    let (mut app, id, dir) = imported(place);
    let book = dir.join("book-salt");
    let mut meta: serde_json::Value =
        serde_json::from_slice(&fs::read(book.join("book.json")).unwrap()).unwrap();
    meta["chapterOrder"] = serde_json::json!(["d1", "c9", "p1", "c1", "c2", "p2", "c3"]);
    meta["chapterKinds"]["d1"] = "dedication".into();
    meta["chapterNotes"] = serde_json::json!({ "c2": " Meera crosses.\nNobody waits. " });
    put(&book, "book.json", meta.to_string());
    put(&book, "chapters/d1.html", "<p>For Appu.</p>");
    read(&mut app, id, "book-salt");
    let _ = app.update(Msg::OpenChapter("c3".into()));
    app.own_home = Some(place.root.path().join("NeoFlash"));
    own::ensure(app.own_home.as_ref().unwrap()).unwrap();
    (app, book)
}
fn switch(app: &mut App, on: bool) {
    let _ = app.update(Msg::Options);
    let _ = app.update(Msg::NotesPages(on));
    let _ = app.update(Msg::Stay);
    assert_eq!(app.chapter_notes, on);
}
fn page(app: &App) -> Page {
    let rows = app.notes_rows();
    let at = app.notes_at();
    rows[at].page.clone()
}
fn lines(app: &App) -> Vec<(String, String, usize)> {
    let rows = app.notes_rows().into_iter();
    rows.map(|row| (row.label, row.first, row.words)).collect()
}
fn names(app: &App) -> Vec<String> {
    lines(app).into_iter().map(|(label, ..)| label).collect()
}
fn row(label: &str, first: &str, words: usize) -> (String, String, usize) {
    (label.into(), first.into(), words)
}
fn text(app: &App) -> String {
    app.sheet().text()
}
fn shows(app: &App, words: &str) -> bool {
    drawn(app).iter().any(|line| line == words)
}
fn focused(app: &App) -> String {
    app.choices()[app.focus.unwrap()].0.clone()
}

#[test]
fn notes_open_on_the_chapter_being_written() {
    let place = Place::new();
    let (mut app, book) = begin(&place);
    // Off, and the chapter has none.
    act(&mut app, Act::Open);
    assert_eq!(page(&app), Page::Book);
    act(&mut app, Act::Leave);
    // Off, and it has notes.
    put(&book, "notes-c3.html", "<p>Tide</p>");
    act(&mut app, Act::Open);
    assert_eq!((page(&app), &text(&app)[..]), (of("c3"), "Tide"));
    // It is so each time, wherever Notes was left.
    act(&mut app, Act::Turn(Page::Book));
    act(&mut app, Act::Leave);
    act(&mut app, Act::Open);
    assert_eq!(page(&app), of("c3"));
    act(&mut app, Act::Leave);
    // Notes that cannot be read are notes.
    put(&book, "notes-c3.html", [0xff, 0xfe]);
    act(&mut app, Act::Open);
    assert!(page(&app) == of("c3") && !app.may_write());
    act(&mut app, Act::Leave);
    // On, and the chapter has none. Looking makes no file.
    switch(&mut app, true);
    let _ = app.update(Msg::OpenChapter("c1".into()));
    act(&mut app, Act::Open);
    assert_eq!((page(&app), &text(&app)[..]), (of("c1"), ""));
    assert!(shows(&app, "Notes for this chapter") || app.may_write());
    act(&mut app, Act::Leave);
    assert!(!book.join("notes-c1.html").exists());
    // A page that is no chapter has notes only when some are there.
    let _ = app.update(Msg::OpenChapter("p1".into()));
    act(&mut app, Act::Open);
    assert_eq!(page(&app), Page::Book);
    act(&mut app, Act::Leave);
    put(&book, "notes-p1.html", "<p>North</p>");
    act(&mut app, Act::Open);
    assert_eq!(page(&app), of("p1"));
    act(&mut app, Act::Leave);
    // On the title page no chapter is being written.
    let _ = app.update(Msg::TitlePage);
    act(&mut app, Act::Open);
    assert_eq!(page(&app), Page::Book);
    assert!(app.notes_rows().iter().all(|row| !row.here));
}
#[test]
fn turning_the_option_off_hides_no_notes() {
    let place = Place::new();
    let (mut app, book) = begin(&place);
    put(&book, "notes-c2.html", "<p>The boat is blue.</p>");
    put(&book, "notes-c1.html", "<p>&nbsp;</p>");
    switch(&mut app, true);
    act(&mut app, Act::Open);
    let every = [
        "The Book",
        "Prologue",
        "Chapter 1",
        "2 · The Ferry",
        "Chapter 1",
    ];
    assert_eq!(names(&app), every);
    act(&mut app, Act::Leave);
    let before = listing(&book);
    switch(&mut app, false);
    act(&mut app, Act::Open);
    assert_eq!(names(&app), ["The Book", "2 · The Ferry"]);
    // The page that is open stays in the list, with nothing on it.
    act(&mut app, Act::Turn(of("c2")));
    let _ = app.update(Msg::SelectAll);
    let _ = app.update(Msg::Cut);
    assert_eq!(lines(&app)[1], row("2 · The Ferry", EMPTY, 0));
    let _ = app.update(Msg::Undo);
    act(&mut app, Act::Leave);
    assert!(listing(&book) == before);
}
#[test]
fn switching_pages_keeps_text_caret_and_undo() {
    let place = Place::new();
    let (mut app, book) = begin(&place);
    switch(&mut app, true);
    act(&mut app, Act::Open);
    type_in(&mut app, "Tide at six");
    let _ = app.update(Msg::Edit(Action::Move(Motion::Left)));
    act(&mut app, Act::Turn(of("c2")));
    assert!(text(&app).is_empty() && app.typing() && !app.can_undo());
    type_in(&mut app, "Boat");
    // What was written is in the list at once, and so is what is being written.
    let all = lines(&app);
    assert_eq!(all[4], row("Chapter 1", "Tide at six", 3));
    assert_eq!(all[3], row("2 · The Ferry", "Boat", 1));
    act(&mut app, Act::Turn(of("c3")));
    let at = app.sheet().content.cursor().position;
    assert_eq!((&text(&app)[..], at.column), ("Tide at six", 10));
    let _ = app.update(Msg::Undo);
    assert!(text(&app).is_empty() && app.can_redo());
    act(&mut app, Act::Turn(of("c2")));
    assert_eq!(text(&app), "Boat");
    let own = |id: &str| fs::read_to_string(book.join(format!("notes-{id}.html"))).unwrap();
    assert_eq!(own("c2"), "<p>Boat</p>");
    // The row that is open again changes nothing.
    type_in(&mut app, "s");
    act(&mut app, Act::Turn(of("c2")));
    assert!(text(&app) == "Boats" && app.notes_unsaved() && app.typing());
}
#[test]
fn an_unreadable_page_is_listed_and_says_so() {
    let place = Place::new();
    let (mut app, book) = begin(&place);
    let bad = [b'<', b'p', b'>', 0xff];
    put(&book, "notes-c1.html", bad);
    act(&mut app, Act::Open);
    const UNREAD: &str = "These notes cannot be read.";
    assert_eq!(lines(&app)[1], row("Chapter 1", UNREAD, 0));
    act(&mut app, Act::Turn(of("c1")));
    assert!(!app.may_write() && focused(&app) == "Retry");
    assert_eq!(lines(&app)[1], row("Chapter 1", UNREAD, 0));
    // The keys go between the list and the buttons, because there is no page.
    press(&mut app, Named::F6);
    assert_eq!((focused(&app), app.focus), ("Chapter 1".into(), Some(1)));
    press(&mut app, Named::F6);
    assert_eq!(focused(&app), "Retry");
    act(&mut app, Act::Turn(Page::Book));
    assert_eq!(lines(&app)[1], row("Chapter 1", UNREAD, 0));
    assert_eq!(fs::read(book.join("notes-c1.html")).unwrap(), bad);
}
#[test]
fn the_list_goes_by_the_books_order() {
    let place = Place::new();
    let (mut app, book) = begin(&place);
    put(
        &book,
        "notes.html",
        "<p><br></p><p> The <b>ferry</b> stops. </p><p>More</p>",
    );
    put(&book, "notes-d1.html", "<p>Ask Appu</p>");
    put(&book, "notes-c2.html", "<p><img src=\"a.png\"></p>");
    // Notes of a chapter that is not in the book.
    put(&book, "notes-gone.html", "<p>Old</p>");
    switch(&mut app, true);
    act(&mut app, Act::Open);
    assert_eq!(
        lines(&app),
        [
            row("The Book", "The ferry stops.", 4),
            row("Dedication", "Ask Appu", 2),
            row("Prologue", EMPTY, 0),
            row("Chapter 1", EMPTY, 0),
            row("2 · The Ferry", "…", 0),
            row("Chapter 1", EMPTY, 0),
        ]
    );
    let here = app.notes_rows().into_iter().map(|row| row.here);
    assert_eq!(
        here.collect::<Vec<_>>(),
        [false, false, false, false, false, true]
    );
    // The mark is also said in words.
    assert!(shows(&app, HERE) && shows(&app, "• Chapter 1"));
    // The open page goes by what is on it, also when that is a picture.
    act(&mut app, Act::Turn(of("c2")));
    assert_eq!(lines(&app)[4], row("2 · The Ferry", "…", 0));
    // The only chapter is a chapter like any other.
    act(&mut app, Act::Leave);
    let owner = app.library.copies().next().unwrap().0;
    read(&mut app, owner, "book-rain");
    act(&mut app, Act::Open);
    assert_eq!(names(&app), ["The Book", "Chapter 1"]);
}
#[test]
fn keys_reach_every_row() {
    let place = Place::new();
    let (mut app, _) = begin(&place);
    switch(&mut app, true);
    app.move_caret(0, 2);
    act(&mut app, Act::Open);
    assert!(app.typing());
    press(&mut app, Named::F6);
    // It begins at the page that is shown.
    assert_eq!((app.focus, app.typing()), (Some(4), false));
    press(&mut app, Named::ArrowDown);
    assert_eq!(app.focus, Some(4), "the list ends here");
    let mut seen = vec![focused(&app)];
    for _ in 0..6 {
        press(&mut app, Named::ArrowUp);
        seen.push(focused(&app));
    }
    let up = [
        "Chapter 1",
        "2 · The Ferry",
        "Chapter 1",
        "Prologue",
        "The Book",
    ];
    assert_eq!(seen[..5], up);
    assert_eq!(seen[5..], ["The Book", "The Book"]);
    press(&mut app, Named::End);
    assert_eq!(app.focus, Some(4));
    press(&mut app, Named::Home);
    assert_eq!(app.focus, Some(0));
    // Moving opens nothing.
    assert_eq!(page(&app), of("c3"));
    press(&mut app, Named::F6);
    for key in [Named::Enter, Named::Space] {
        press(&mut app, Named::F6);
        press(&mut app, Named::ArrowUp);
        let to = app.notes_rows()[app.focus.unwrap()].page.clone();
        press(&mut app, key);
        assert!(!app.typing(), "the key is still down");
        let _ = app.update(Msg::Released);
        assert!(page(&app) == to && app.typing());
    }
    assert_eq!(page(&app), of("c1"));
    // Tab goes on to the buttons, and back to the page that is shown.
    press(&mut app, Named::F6);
    press(&mut app, Named::Tab);
    assert_eq!(focused(&app), "Close");
    press(&mut app, Named::Tab);
    assert_eq!(app.focus, Some(2));
    let back = Msg::Key(Key::Named(Named::Tab), Modifiers::SHIFT, false);
    let _ = app.update(back.clone());
    assert_eq!(focused(&app), "Close");
    let _ = app.update(back);
    assert_eq!(app.focus, Some(2));
    press(&mut app, Named::F6);
    assert!(app.typing());
    // The menu leads there too.
    let _ = app.update(Msg::Chosen("Notes &list".into()));
    assert_eq!(app.focus, Some(2));
    press(&mut app, Named::Escape);
    assert!(app.screen == Screen::Page && app.typing());
    let at = app.editor.content.cursor().position;
    assert_eq!((at.line, at.column), (0, 2));
}
#[test]
fn a_chapters_page_has_its_name_and_its_summary() {
    let place = Place::new();
    let (mut app, _) = begin(&place);
    switch(&mut app, true);
    let _ = app.update(Msg::OpenChapter("c2".into()));
    act(&mut app, Act::Open);
    let all = drawn(&app);
    for words in [
        "‹ The Book",
        "2 · The Ferry",
        "Outline",
        "Meera crosses.\nNobody waits.",
    ] {
        assert!(all.iter().any(|line| line == words), "{words}: {all:?}");
    }
    act(&mut app, Act::Turn(of("c1")));
    assert!(!shows(&app, "Outline") && shows(&app, "‹ The Book"));
    act(&mut app, Act::Turn(Page::Book));
    assert!(!shows(&app, "‹ The Book") && !shows(&app, "Outline"));
}
#[test]
fn the_list_fills_in_after_the_page() {
    let place = Place::new();
    let (mut app, book) = begin(&place);
    let mut meta: serde_json::Value =
        serde_json::from_slice(&fs::read(book.join("book.json")).unwrap()).unwrap();
    let mut ids: Vec<_> = (0..30).map(|n| format!("n{n}")).collect();
    // Another book has a chapter with this ID too.
    ids[3] = "c1".into();
    meta["chapterOrder"] = serde_json::json!(ids);
    for id in &ids {
        put(&book, &format!("chapters/{id}.html"), "<p>x</p>");
        put(
            &book,
            &format!("notes-{id}.html"),
            format!("<p>Note {id}</p>"),
        );
    }
    put(&book, "book.json", meta.to_string());
    let owner = app.library.copies().next().unwrap().0;
    read(&mut app, owner, "book-salt");
    let _ = app.update(Msg::OpenChapter("n29".into()));
    // The page is there before any other file was read.
    let more = app.update(Msg::Notes(Act::Open));
    assert_eq!((page(&app), &text(&app)[..]), (of("n29"), "Note n29"));
    assert_eq!(names(&app).len(), 2);
    // What has the keys keeps them while rows come in above it.
    press(&mut app, Named::F6);
    assert_eq!(app.focus, Some(1));
    // What is written meanwhile is newer than what is being read.
    act(&mut app, Act::Turn(of("n0")));
    type_in(&mut app, "New ");
    let round = app.notes.as_ref().unwrap().round;
    let old = peek(&book, &of("n0"), app.unit);
    act(&mut app, Act::Turn(of("n29")));
    act(&mut app, Act::Found(round, vec![(of("n0"), old)]));
    assert!(lines(&app).iter().any(|line| line.1 == "New Note n0"));
    press(&mut app, Named::F6);
    app.look();
    run(&mut app, more);
    let all = lines(&app);
    assert_eq!(all.len(), 31);
    assert_eq!((app.focus, page(&app)), (Some(30), of("n29")));
    assert_eq!(all[1].1, "New Note n0");
    assert_eq!(all[25].1, "Note n24");
    // Another program's pages are seen when the window has the keyboard again.
    put(&book, "notes-n5.html", "<p>From NEO</p>");
    fs::remove_file(book.join("notes-n6.html")).unwrap();
    let task = app.update(Msg::Refocused);
    run(&mut app, task);
    assert_eq!((names(&app).len(), &lines(&app)[6].1[..]), (30, "From NEO"));
    assert_eq!((app.focus, page(&app)), (Some(29), of("n29")));
    // Results for a book that was left reach no other book.
    let late = app.update(Msg::Refocused);
    act(&mut app, Act::Leave);
    read(&mut app, owner, "book-rain");
    let _ = app.update(Msg::Notes(Act::Open));
    run(&mut app, late);
    assert_eq!(names(&app), ["The Book"]);
}
#[test]
fn a_page_that_changed_elsewhere_keeps_the_keys_in_the_list() {
    let place = Place::new();
    let (mut app, book) = begin(&place);
    act(&mut app, Act::Open);
    press(&mut app, Named::F6);
    put(&book, "notes.html", "<p>From NEO</p>");
    let task = app.update(Msg::Refocused);
    run(&mut app, task);
    assert_eq!((app.focus, &lines(&app)[0].1[..]), (Some(0), "From NEO"));
}
#[test]
fn a_page_that_cannot_be_saved_stays_when_a_row_is_chosen() {
    let place = Place::new();
    let (mut app, book) = begin(&place);
    put(&book, "notes.html", "<p>Tide</p>");
    put(&book, "notes-c1.html", "<p>One</p>");
    act(&mut app, Act::Open);
    type_in(&mut app, "High ");
    read_only(&book.join("notes.html"), true);
    act(&mut app, Act::Turn(of("c1")));
    assert!(page(&app) == Page::Book && text(&app) == "High Tide");
    read_only(&book.join("notes.html"), false);
    act(&mut app, Act::Turn(of("c1")));
    assert_eq!((page(&app), &text(&app)[..]), (of("c1"), "One"));
}
#[test]
fn pages_are_counted_as_the_story_is() {
    let place = Place::new();
    let mut app = set_up(&place);
    let _ = app.update(Msg::New);
    let _ = app.update(Msg::Story);
    switch(&mut app, true);
    let _ = app.update(Msg::Options);
    let _ = app.update(Msg::Count(progress::Unit::Characters));
    let _ = app.update(Msg::Stay);
    act(&mut app, Act::Open);
    type_in(&mut app, "ab cd");
    let _ = app.update(Msg::Edit(Action::Edit(Edit::Insert('e'))));
    assert_eq!(lines(&app)[1].2, 5);
    act(&mut app, Act::Turn(Page::Book));
    assert_eq!(lines(&app)[1].2, 5);
    act(&mut app, Act::Leave);
    act(&mut app, Act::Open);
    assert_eq!(lines(&app)[1].2, 5);
}
#[test]
fn a_page_of_notes_is_listed_without_numbers() {
    let note = "<span class=\"fn\" data-note=\"n\">\u{200b}</span>";
    let editor = |html: &str| Editor::styled(Chapter::of_notes(html).unwrap());
    let words = format!("<p>{note}</p><p>Tide{note} table</p>");
    let peek = Peek::of(&editor(&words), &words).unwrap();
    assert_eq!((&peek.first[..], peek.words), ("Tide table", 2));
    let only = format!("<p>{note}</p>");
    assert_eq!(Peek::of(&editor(&only), &only).unwrap().first, WORDLESS);
    assert!(Peek::of(&editor("<p><br></p>"), "<p><br></p>").is_none());
}
