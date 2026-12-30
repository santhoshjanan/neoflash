use super::*;
use crate::{
    aside::tests::{REST, begin, darlings, file, halves, html, read_only, said, select, set_aside},
    chapters::fault,
    neo::tests::{listing, put},
    shelf::tests::{Desk, read, type_in},
    studio::tests::drawn,
    versions::tests::press,
};
use iced::widget::text_editor::{Action, Motion};
use serde_json::{Value, json};
use std::fs;

const FIRST: &str = "<p>He <i>waited</i> here.</p><p>മഴ പെയ്തു.</p><p class=\"ghost\">A note</p>\
                     <p>Then he left.</p>";

fn act(app: &mut App, act: Act) {
    let _ = app.update(Msg::Darling(act));
}
fn page(app: &App) -> &Page {
    app.aside.as_ref().unwrap()
}
fn placing(app: &App) -> &Placing {
    page(app).placing.as_ref().unwrap()
}
// The words that are marked as the passage, in the chapter that is shown.
fn marked(app: &App) -> Vec<String> {
    let lines = placing(app).lines.iter();
    let words = lines.flat_map(|l| l.gone.iter().map(|range| l.text[range.clone()].to_owned()));
    words.collect()
}
fn ctrl(app: &mut App, letter: &str) {
    let key = Key::Character(letter.into());
    let _ = app.update(Msg::Key(key, Modifiers::COMMAND, false));
}
fn go(app: &mut App, id: &str) {
    let _ = app.update(Msg::OpenChapter(id.into()));
}
fn chapter(book: &Path, id: &str) -> String {
    fs::read_to_string(book.join(format!("chapters/{id}.html"))).unwrap()
}
// A Darling as NEO writes it.
fn from_neo(id: &str, html: &str, text: &str, before: &str, after: &str) -> Value {
    json!({ "id": id, "html": html, "text": text, "chapterId": "c3", "chapterLabel": "Chapter 1",
        "anchorPrefix": before, "anchorSuffix": after, "date": "2026-12-20T12:00:00.000Z" })
}
fn store(book: &Path, all: &[Value]) {
    fs::write(book.join("darlings.json"), Value::from(all).to_string()).unwrap();
}

#[test]
fn a_certain_place_is_used_without_asking() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    halves(&mut app);
    set_aside(&mut app);
    // Also from another chapter, after the book was closed.
    let owner = app.book.as_ref().unwrap().owner;
    app.book = None;
    app.history.clear();
    read(&mut app, owner, "book-salt");
    go(&mut app, "c1");
    act(&mut app, Act::Open);
    assert!(app.screen == Screen::Darlings);
    act(&mut app, Act::Restore);
    assert!(app.screen == Screen::Page && app.aside.is_none() && app.refused.is_none());
    assert_eq!((&html(&app)[..], &file(&book)[..]), (FIRST, FIRST));
    assert!(darlings(&book).is_empty() && !app.dirty);
    assert_eq!(app.editor.selected(), ((0, 5), (3, 4)));
    assert_eq!(said(&app), "Restored to Chapter 1. Ctrl+Z undoes it.");
    let _ = app.update(Msg::Undo);
    assert_eq!((&file(&book)[..], darlings(&book).len()), (REST, 1));
    let _ = app.update(Msg::Redo);
    assert_eq!((&file(&book)[..], darlings(&book).len()), (FIRST, 0));
}
#[test]
fn an_uncertain_place_asks_and_shows_the_passage_there() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    halves(&mut app);
    set_aside(&mut app);
    // What Ctrl+Z does on the page is not said here.
    act(&mut app, Act::Open);
    assert_eq!(said(&app), "");
    act(&mut app, Act::Close);
    // The wording after it is another one now.
    let _ = app.update(Msg::Edit(Action::Move(Motion::DocumentEnd)));
    type_in(&mut app, " Alone.");
    let _ = app.update(Msg::Edit(Action::Move(Motion::DocumentStart)));
    for _ in 0..5 {
        let _ = app.update(Msg::Edit(Action::Move(Motion::Right)));
    }
    type_in(&mut app, "x");
    let changed = html(&app);
    act(&mut app, Act::Open);
    act(&mut app, Act::Restore);
    assert_eq!(placing(&app).why, "The wording around it has changed.");
    assert_eq!(page(&app).zone, Zone::Page);
    let shown = drawn(&app);
    for words in [
        "Where should this go?",
        "The wording around it has changed.",
    ] {
        assert!(shown.iter().any(|line| line == words), "{shown:?}");
    }
    assert_eq!(file(&book), changed, "nothing is written yet");
    // At the first wording that matches, which is still there.
    let all = ["ited here.", "മഴ പെയ്തു.", "A note", "Then"];
    assert_eq!(marked(&app), all);
    let texts = |app: &App| -> Vec<String> {
        let lines = placing(app).lines.iter();
        lines.map(|l| l.text.clone()).collect()
    };
    assert_eq!(texts(&app)[0], "He waited here.", "{:?}", texts(&app));
    // Up is a paragraph of its own above the first one, and there it ends.
    press(&mut app, Named::ArrowUp);
    press(&mut app, Named::ArrowUp);
    assert_eq!(
        (marked(&app), &texts(&app)[0][..]),
        (all.map(String::from).to_vec(), "ited here.")
    );
    let rest = texts(&app)[4].clone();
    assert!(rest.starts_with("He wa"), "{rest}");
    press(&mut app, Named::ArrowDown);
    press(&mut app, Named::ArrowDown);
    press(&mut app, Named::ArrowDown);
    let last = texts(&app);
    assert_eq!((&last[0][..], last.len()), (&rest[..], 5));
    let enter = Key::Named(Named::Enter);
    let _ = app.update(Msg::Key(enter, Modifiers::empty(), false));
    assert!(
        app.screen == Screen::Page && !app.typing(),
        "its Enter types nothing"
    );
    let _ = app.update(Msg::Released);
    assert!(app.typing());
    assert_eq!(app.editor.text(), last.join("\n"));
    assert!(darlings(&book).is_empty() && file(&book) == html(&app));
    assert_eq!(app.editor.selected(), ((1, 0), (4, 4)));
    let _ = app.update(Msg::Undo);
    assert_eq!((file(&book), darlings(&book).len()), (changed, 1));
}
#[test]
fn another_chapter_can_be_chosen() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    select(&mut app, (0, 3), (0, 9));
    set_aside(&mut app);
    // Its chapter leaves the book.
    let list = r#"{"title":"Salt and Cedar","chapterOrder":["c9","c1","k1","c2"],
        "chapterKinds":{"c9":"prologue","k1":"contents"}}"#;
    put(&book, "book.json", list);
    put(&book, "chapters/k1.html", "");
    put(&book, "chapters/c2.html", "<p>One.</p><p>Two.</p>");
    let owner = app.book.as_ref().unwrap().owner;
    read(&mut app, owner, "book-salt");
    go(&mut app, "c1");
    act(&mut app, Act::Open);
    act(&mut app, Act::Restore);
    assert_eq!(placing(&app).why, "Its chapter is no longer in the book.");
    // The Contents page cannot be written in, so it is not offered.
    let offered: Vec<_> = placing(&app).chapters.iter().map(|c| &c.0[..]).collect();
    assert_eq!((offered, placing(&app).open), (vec!["c9", "c1", "c2"], 2));
    // At the end of the last chapter, as a paragraph of its own with its italics.
    let line = placing(&app).lines.last().unwrap();
    assert_eq!((&line.text[..], line.styles.len()), ("waited", 1));
    let hint = |app: &App, words: &str| drawn(app).iter().any(|line| line.starts_with(words));
    assert!(hint(
        &app,
        "Up and Down move the passage. Tab goes to the chapters."
    ));
    press(&mut app, Named::Tab);
    assert_eq!(page(&app).zone, Zone::List);
    assert!(hint(
        &app,
        "Up and Down choose a chapter. Enter places the passage."
    ));
    press(&mut app, Named::ArrowUp);
    assert_eq!(placing(&app).open, 1);
    press(&mut app, Named::ArrowDown);
    act(&mut app, Act::Chapter(9));
    assert_eq!(placing(&app).open, 2);
    let _ = app.update(Msg::Key(Key::Named(Named::Tab), Modifiers::SHIFT, false));
    assert_eq!(page(&app).zone, Zone::Page);
    press(&mut app, Named::ArrowUp);
    press(&mut app, Named::Tab);
    press(&mut app, Named::Tab);
    assert_eq!(page(&app).zone, Zone::Button(0));
    press(&mut app, Named::Enter);
    assert_eq!(
        chapter(&book, "c2"),
        "<p>One.</p><p><i>waited</i></p><p>Two.</p>"
    );
    assert_eq!(app.book.as_ref().unwrap().current, "c2");
}
#[test]
fn cancel_leaves_it_in_darlings() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    store(&book, &[from_neo("d-1", "gone", "gone", "no", "where")]);
    app.move_caret(1, 0);
    act(&mut app, Act::Open);
    let before = listing(&book);
    act(&mut app, Act::Restore);
    press(&mut app, Named::ArrowUp);
    press(&mut app, Named::Escape);
    assert!(app.screen == Screen::Darlings && page(&app).placing.is_none());
    assert_eq!(page(&app).zone, Zone::List);
    // The button does the same.
    act(&mut app, Act::Restore);
    press(&mut app, Named::Tab);
    press(&mut app, Named::Tab);
    press(&mut app, Named::ArrowDown);
    press(&mut app, Named::Enter);
    assert!(app.screen == Screen::Darlings && page(&app).placing.is_none());
    press(&mut app, Named::Escape);
    assert!(app.screen == Screen::Page && listing(&book) == before);
    let caret = app.editor.content.cursor().position;
    assert_eq!((caret.line, caret.column), (1, 0));
}
// Stopped at every step of writing, once as an error and once as if the computer went off.
#[test]
fn a_passage_lands_once() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    app.keep_morning();
    for undo in [false, true] {
        for off in [false, true] {
            let mut stops = 0;
            loop {
                fs::write(book.join("chapters/c3.html"), FIRST).unwrap();
                let _ = fs::remove_file(book.join("darlings.json"));
                go(&mut app, "c1");
                go(&mut app, "c3");
                app.history.clear();
                halves(&mut app);
                set_aside(&mut app);
                go(&mut app, "c1");
                act(&mut app, Act::Open);
                if undo {
                    act(&mut app, Act::Restore);
                }
                fault::stop_at(stops, off);
                if undo {
                    let _ = app.update(Msg::Undo);
                } else {
                    act(&mut app, Act::Restore);
                }
                let stopped = fault::clear();
                let at = format!("{undo} {off} {stops}");
                let (there, kept) = (file(&book) == FIRST, !darlings(&book).is_empty());
                assert!(there || kept, "nowhere: {at}");
                assert!(there || file(&book) == REST, "{at}");
                if !stopped {
                    assert!((there, kept) == (!undo, undo), "{at}");
                    break;
                }
                if !off && !undo && app.refused.is_some() && !there {
                    // It stays where it was, and so does the writer.
                    assert!(app.screen == Screen::Darlings, "{at}");
                    let shown = drawn(&app);
                    let why = app.refused.clone().unwrap();
                    assert!(shown.contains(&why), "{at} {shown:?}");
                    act(&mut app, Act::Close);
                    assert_eq!(app.book.as_ref().unwrap().current, "c1", "{at}");
                    assert!(!app.dirty && app.refused.is_none(), "{at}");
                }
                act(&mut app, Act::Close);
                stops += 1;
            }
            assert!(stops >= 6, "{undo} {off} {stops}");
        }
    }
}
#[test]
fn a_chapter_that_cannot_be_saved_leaves_it_in_darlings() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    halves(&mut app);
    set_aside(&mut app);
    app.open_front();
    act(&mut app, Act::Open);
    let file_of = book.join("chapters/c3.html");
    read_only(&file_of, true);
    act(&mut app, Act::Restore);
    read_only(&file_of, false);
    let why = "The chapter could not be saved, so the passage stayed in Darlings.";
    assert_eq!(app.refused.as_deref(), Some(why));
    assert!(app.screen == Screen::Darlings && app.front.is_some());
    assert_eq!((&file(&book)[..], darlings(&book).len()), (REST, 1));
    // The next key takes the message away, and another try works.
    press(&mut app, Named::Tab);
    assert!(app.refused.is_none());
    press(&mut app, Named::Enter);
    assert_eq!((&file(&book)[..], darlings(&book).len()), (FIRST, 0));
    assert!(app.front.is_none());
}
#[test]
fn one_that_another_program_took_is_not_put_back_twice() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    halves(&mut app);
    set_aside(&mut app);
    act(&mut app, Act::Open);
    store(&book, &[]);
    act(&mut app, Act::Restore);
    assert_eq!(&file(&book)[..], REST);
    assert_eq!(
        app.refused.as_deref(),
        Some("This Darling is no longer there.")
    );
    assert!(page(&app).all.is_empty());
}
#[test]
fn a_chapter_that_changes_while_it_is_asked_about_is_shown_again() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    store(&book, &[from_neo("d-1", "gone", "gone", "no", "where")]);
    let new = "<p>Written in NEO.</p>";
    go(&mut app, "c1");
    act(&mut app, Act::Open);
    act(&mut app, Act::Restore);
    fs::write(book.join("chapters/c3.html"), new).unwrap();
    press(&mut app, Named::Enter);
    assert_eq!(placing(&app).why, "Its chapter has new writing.");
    assert_eq!((&file(&book)[..], darlings(&book).len()), (new, 1));
    assert_eq!(placing(&app).lines[0].text, "Written in NEO.");
    press(&mut app, Named::Enter);
    assert_eq!(file(&book), format!("{new}<p>gone</p>"));
    // Also when it is the chapter on the page.
    store(&book, &[from_neo("d-1", "gone", "gone", "no", "where")]);
    act(&mut app, Act::Open);
    act(&mut app, Act::Restore);
    fs::write(book.join("chapters/c3.html"), new).unwrap();
    press(&mut app, Named::Enter);
    assert!(file(&book).starts_with(new), "{}", file(&book));
    assert!(file(&book).contains("gone") || darlings(&book).len() == 1);
}
#[test]
fn a_chapter_that_can_only_be_read_is_not_offered() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let odd = "<p>One</p><p>Two <script>'</script>";
    store(&book, &[from_neo("d-1", "gone", "gone", "no", "where")]);
    put(&book, "chapters/c3.html", odd);
    go(&mut app, "c1");
    act(&mut app, Act::Open);
    act(&mut app, Act::Restore);
    assert_eq!(placing(&app).why, "Its chapter can only be read here.");
    assert!(placing(&app).chapters.iter().all(|c| c.0 != "c3"));
    assert!(!placing(&app).lines.is_empty());
    // Nothing is left that can take it.
    let list = r#"{"title":"Salt and Cedar","chapterOrder":["c3"]}"#;
    put(&book, "book.json", list);
    let owner = app.book.as_ref().unwrap().owner;
    read(&mut app, owner, "book-salt");
    act(&mut app, Act::Open);
    act(&mut app, Act::Restore);
    let why = "No chapter can take this passage.";
    assert_eq!(app.refused.as_deref(), Some(why));
    assert!(page(&app).placing.is_none() && page(&app).zone == Zone::List);
    assert_eq!((&file(&book)[..], darlings(&book).len()), (odd, 1));
}
#[test]
fn a_page_that_left_the_book_is_said() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    store(&book, &[from_neo("d-1", "gone", "gone", "no", "where")]);
    act(&mut app, Act::Open);
    let list = r#"{"title":"Salt and Cedar","chapterOrder":["c1","c2"]}"#;
    put(&book, "book.json", list);
    act(&mut app, Act::Restore);
    let why = "The book changed in another program, or it cannot be saved.";
    assert_eq!(app.refused.as_deref(), Some(why));
    assert_eq!(darlings(&book).len(), 1);
    act(&mut app, Act::Restore);
    assert_eq!(placing(&app).why, "Its chapter is no longer in the book.");
}
// Loose words beside loose words would be read back as one line.
#[test]
fn a_place_that_cannot_take_it_is_passed_over() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    put(&book, "chapters/c3.html", "one<p>a</p>two<p>b</p>");
    go(&mut app, "c1");
    let loose = from_neo("d-1", "<p>x</p>loose", "x\nloose", "no", "where");
    store(&book, &[loose]);
    act(&mut app, Act::Open);
    act(&mut app, Act::Restore);
    let shown = |app: &App| -> Vec<String> {
        let lines = placing(app).lines.iter();
        lines.map(|l| l.text.clone()).collect()
    };
    assert_eq!(shown(&app), ["one", "a", "two", "b", "x", "loose"]);
    press(&mut app, Named::ArrowUp);
    assert_eq!(shown(&app), ["one", "a", "two", "x", "loose", "b"]);
    // Not above "two".
    press(&mut app, Named::ArrowUp);
    assert_eq!(shown(&app), ["one", "x", "loose", "a", "two", "b"]);
    press(&mut app, Named::ArrowUp);
    assert_eq!(shown(&app), ["one", "x", "loose", "a", "two", "b"]);
    press(&mut app, Named::ArrowDown);
    assert_eq!(shown(&app), ["one", "a", "two", "x", "loose", "b"]);
}
#[test]
fn a_long_one_is_cut_between_words_in_the_question() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let text = "മഴ പെയ്തു ".repeat(40);
    let mut long = from_neo("long", &text, &text, "", "");
    long["chapterLabel"] = "".into();
    store(&book, &[from_neo("one", "One", "One", "", ""), long]);
    act(&mut app, Act::Open);
    // A click chooses as a key does.
    act(&mut app, Act::Forever);
    let _ = app.update(Msg::Stay);
    press(&mut app, Named::Tab);
    act(&mut app, Act::Show(1));
    assert_eq!((page(&app).at, page(&app).zone), (1, Zone::List));
    assert!(app.about_darling(page(&app), 1).0.is_empty());
    act(&mut app, Act::Forever);
    let words = app.excerpt("long");
    assert!(
        words.ends_with(" പെയ്തു…") || words.ends_with(" മഴ…"),
        "{words}"
    );
    assert!(words.chars().count() <= 221 && drawn(&app).contains(&words));
    let _ = app.update(Msg::Stay);
    // Keys that mean nothing here do nothing.
    press(&mut app, Named::PageUp);
    press(&mut app, Named::F5);
    ctrl(&mut app, "b");
    assert_eq!((page(&app).at, app.screen), (1, Screen::Darlings));
}
#[test]
fn delete_forever_asks_and_undo_returns_it_to_its_row() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let all: Vec<_> = ["one", "two", "three"]
        .map(|id| from_neo(id, id, id, "", ""))
        .to_vec();
    store(&book, &all);
    type_in(&mut app, "x");
    let typed = html(&app);
    let ids =
        |book: &Path| -> Vec<String> { darlings(book).iter().map(|d| d.id().to_owned()).collect() };
    act(&mut app, Act::Open);
    press(&mut app, Named::ArrowDown);
    press(&mut app, Named::Delete);
    assert!(matches!(&app.ask, Some(Ask::Forever { id }) if id == "two"));
    assert_eq!(app.focus, Some(0), "Cancel");
    let shown = drawn(&app);
    assert!(shown.iter().any(|l| l == "Delete this Darling forever?"));
    press(&mut app, Named::Enter);
    assert!(app.ask.is_none() && ids(&book).len() == 3);
    press(&mut app, Named::Delete);
    press(&mut app, Named::Tab);
    press(&mut app, Named::Enter);
    assert_eq!(ids(&book), ["one", "three"]);
    assert_eq!(said(&app), "Deleted. Ctrl+Z brings it back.");
    assert_eq!((page(&app).at, app.screen == Screen::Darlings), (1, true));
    // Here, and only this. What was typed is not undone unseen.
    ctrl(&mut app, "z");
    assert_eq!((ids(&book).len(), page(&app).at), (3, 1));
    assert_eq!(ids(&book), ["one", "two", "three"]);
    ctrl(&mut app, "z");
    assert_eq!(html(&app), typed);
    ctrl(&mut app, "y");
    assert_eq!(ids(&book), ["one", "three"]);
    // The last row leaves the one above it chosen.
    press(&mut app, Named::Delete);
    act(&mut app, Act::Sure);
    assert_eq!((ids(&book), page(&app).at), (vec!["one".to_owned()], 0));
    ctrl(&mut app, "z");
    // And from the page.
    act(&mut app, Act::Close);
    let _ = app.update(Msg::Undo);
    assert_eq!(ids(&book), ["one", "two", "three"]);
    assert_eq!(
        (html(&app), said(&app)),
        (typed.clone(), "It is back in Darlings.")
    );
    let _ = app.update(Msg::Redo);
    assert_eq!(
        (ids(&book).len(), said(&app)),
        (2, "Deleted. Ctrl+Z brings it back.")
    );
    // A list that cannot be written stays as it is, and says so.
    read_only(&book.join("darlings.json"), true);
    let _ = app.update(Msg::Undo);
    let why = "Darlings could not be saved. Nothing was changed.";
    assert_eq!((app.page_status(), ids(&book).len()), (why.into(), 2));
    act(&mut app, Act::Open);
    act(&mut app, Act::Forever);
    act(&mut app, Act::Sure);
    assert_eq!((app.refused.as_deref(), ids(&book).len()), (Some(why), 2));
    read_only(&book.join("darlings.json"), false);
}
#[test]
fn a_darling_from_neo_goes_where_neo_would_put_it() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let whole = "<p>Whole one.</p><p>Whole <b>two</b>.</p>";
    let text = "Whole one.\nWhole two.";
    store(
        &book,
        &[
            from_neo("words", "very ", "very ", "Then he ", "left."),
            from_neo("whole", whole, text, "He waited", " here."),
        ],
    );
    act(&mut app, Act::Open);
    act(&mut app, Act::Restore);
    assert!(file(&book).ends_with("<p>Then he very left.</p>"));
    act(&mut app, Act::Open);
    act(&mut app, Act::Restore);
    // After the paragraph of the cut, and not in it.
    let start = format!("<p>He <i>waited</i> here.</p>{whole}<p>മഴ");
    assert!(file(&book).starts_with(&start), "{}", file(&book));
    // Paragraphs that have to be placed have one place between two others.
    store(
        &book,
        &[from_neo("again", whole, text, "Then he very ", "x")],
    );
    act(&mut app, Act::Open);
    act(&mut app, Act::Restore);
    assert_eq!(marked(&app), ["Whole one.", "Whole two."]);
    assert_eq!(placing(&app).spots.len(), 7);
    let shown: Vec<_> = placing(&app).lines.iter().map(|l| &l.text[..]).collect();
    assert_eq!(
        shown[shown.len() - 3..],
        ["Then he very left.", "Whole one.", "Whole two."]
    );
}
#[test]
fn what_cannot_be_written_whole_stays() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let odd = "<p>One</p><p>Two <script>\"</script>";
    let list = [from_neo("odd", odd, "One\nTwo", "He waited", " here.")];
    store(&book, &list);
    act(&mut app, Act::Open);
    let known = page(&app).lines.iter().map(|l| &l.text[..]);
    assert_eq!(known.collect::<Vec<_>>(), ["One", "Two"]);
    act(&mut app, Act::Restore);
    assert_eq!((&file(&book)[..], darlings(&book).len()), (FIRST, 1));
    assert_eq!(app.refused.as_deref(), Some(ODD));
    // What NeoFlash does not show as such but can keep goes back as it was.
    let table = "<p>One</p><table><tr><td>Two</td></tr></table>";
    store(
        &book,
        &[from_neo("table", table, "One\nTwo", "He waited", " here.")],
    );
    act(&mut app, Act::Open);
    act(&mut app, Act::Restore);
    assert!(file(&book).contains(&format!("</p>{table}<p>")));
}
#[test]
fn restored_words_give_back_only_what_moving_took() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk);
    app.sprints = 1;
    let _ = app.update(Msg::Goals);
    let _ = app.update(Msg::SprintStart);
    let now = |app: &App| (app.today(), app.sprint().map(|sprint| sprint.written));
    let _ = app.update(Msg::Edit(Action::Move(Motion::DocumentEnd)));
    type_in(&mut app, " one two three four five");
    select(&mut app, (0, 0), (0, 15));
    set_aside(&mut app);
    assert_eq!(now(&app), (2, Some(2)));
    act(&mut app, Act::Open);
    act(&mut app, Act::Restore);
    assert_eq!(now(&app), (5, Some(5)));
    let _ = app.update(Msg::Undo);
    assert_eq!(now(&app), (2, Some(2)));
    // On the next day the words are old.
    app.clock = || Now {
        day: 20_001,
        hour: 12,
    };
    act(&mut app, Act::Open);
    act(&mut app, Act::Restore);
    assert_eq!(app.today(), 0);
}
#[test]
fn taken_words_follow_the_unit() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    // Less than the passage has, so that its length does not tell.
    let _ = app.update(Msg::Edit(Action::Move(Motion::DocumentEnd)));
    type_in(&mut app, " one");
    app.recount(progress::Unit::Characters);
    let before = app.today();
    select(&mut app, (0, 0), (0, 15));
    set_aside(&mut app);
    let list: Value =
        serde_json::from_slice(&fs::read(book.join("darlings.json")).unwrap()).unwrap();
    assert_eq!(list[0]["neoflash"]["unit"], "chars");
    assert!(app.today() < before);
    act(&mut app, Act::Open);
    act(&mut app, Act::Restore);
    assert_eq!(app.today(), before);
}
#[test]
fn keys_reach_everything_and_escape_returns_to_the_caret() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    store(
        &book,
        &[
            from_neo("one", "One", "One", "", ""),
            from_neo("two", "<p>മഴ <i>x</i></p>", "മഴ x", "", ""),
        ],
    );
    app.move_caret(1, 0);
    let text = app.editor.text();
    act(&mut app, Act::Open);
    assert!(!app.typing() && page(&app).zone == Zone::List && page(&app).at == 0);
    press(&mut app, Named::ArrowUp);
    press(&mut app, Named::ArrowDown);
    press(&mut app, Named::ArrowDown);
    assert_eq!(page(&app).at, 1);
    assert_eq!(
        (&page(&app).lines[0].text[..], page(&app).lines.len()),
        ("മഴ x", 1)
    );
    let date = clock::short(
        clock::local(1_797_768_000_000).0,
        clock::local((app.moment)()).0,
    );
    let about = format!("From Chapter 1 · {date} · 2 words");
    assert!(drawn(&app).contains(&about), "{about} {:?}", drawn(&app));
    press(&mut app, Named::PageDown);
    crate::carried::seed_copy(&mut app);
    ctrl(&mut app, "c");
    assert!(app.carried.is_none());
    let names = |app: &App| -> Vec<String> {
        app.darling_choices()
            .into_iter()
            .map(|(name, _)| name)
            .collect()
    };
    assert_eq!(names(&app), ["Restore", "Delete forever", "Close"]);
    // Enter goes on from the list to the buttons.
    press(&mut app, Named::Enter);
    assert_eq!(page(&app).zone, Zone::Button(0));
    press(&mut app, Named::ArrowUp);
    press(&mut app, Named::ArrowDown);
    press(&mut app, Named::Tab);
    press(&mut app, Named::ArrowDown);
    assert_eq!(page(&app).zone, Zone::Button(2));
    press(&mut app, Named::Tab);
    assert_eq!(page(&app).zone, Zone::List);
    // Letters go nowhere.
    let x = Key::Character("x".into());
    let _ = app.update(Msg::Key(x, Modifiers::empty(), false));
    press(&mut app, Named::Escape);
    assert!(app.screen == Screen::Page && app.typing() && app.editor.text() == text);
    let caret = app.editor.content.cursor().position;
    assert_eq!((caret.line, caret.column), (1, 0));
    // Without the page these do nothing.
    for lost in [
        Act::Step(true),
        Act::Turn(true),
        Act::Show(0),
        Act::Chapter(0),
        Act::Place,
    ] {
        act(&mut app, lost);
    }
    for lost in [
        Act::Restore,
        Act::Forever,
        Act::Sure,
        Act::Copy,
        Act::Press,
        Act::Cancel,
    ] {
        act(&mut app, lost);
    }
    assert!(app.screen == Screen::Page && app.editor.text() == text);
}
#[test]
fn looking_writes_nothing() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    store(&book, &[from_neo("one", "One", "One", "", "")]);
    let (before, today) = (listing(&book), app.today());
    act(&mut app, Act::Open);
    for key in [
        Named::ArrowDown,
        Named::Tab,
        Named::ArrowDown,
        Named::Escape,
    ] {
        press(&mut app, key);
    }
    assert!(listing(&book) == before && app.today() == today);
}
#[test]
fn an_empty_page_says_how_to_begin() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk);
    act(&mut app, Act::Open);
    let mut begin = "When a passage you love no longer fits, select it and press Ctrl+Shift+D. \
                     It leaves the page and waits here."
        .to_string();
    if cfg!(target_os = "macos") {
        begin = begin.replace("Ctrl", "Cmd");
    }
    assert!(drawn(&app).contains(&begin));
    assert_eq!(page(&app).zone, Zone::Button(0));
    for key in [Named::ArrowDown, Named::Delete, Named::Tab, Named::Enter] {
        press(&mut app, key);
    }
    assert!(app.screen == Screen::Page && app.ask.is_none());
}
#[test]
fn a_list_that_cannot_be_read_says_so() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    fs::write(book.join("darlings.json"), "{}").unwrap();
    act(&mut app, Act::Open);
    let shown = drawn(&app);
    assert!(
        shown.iter().any(|l| l == "Darlings cannot be read."),
        "{shown:?}"
    );
    assert!(!shown.iter().any(|l| l.starts_with("When a passage")));
    assert_eq!(
        fs::read_to_string(book.join("darlings.json")).unwrap(),
        "{}"
    );
}
#[test]
fn a_book_for_reading_only_shows_its_darlings() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    store(&book, &[from_neo("one", "One", "One", "", "")]);
    fs::remove_file(book.parent().unwrap().join(import::MARK)).unwrap();
    let owner = app.book.as_ref().unwrap().owner;
    read(&mut app, owner, "book-salt");
    let before = listing(&book);
    act(&mut app, Act::Open);
    assert_eq!((page(&app).all.len(), app.darling_choices().len()), (1, 1));
    act(&mut app, Act::Restore);
    press(&mut app, Named::Delete);
    assert!(app.ask.is_none() && listing(&book) == before);
}
#[test]
fn the_menus_offer_only_what_works_there() {
    use menu::Menu;
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    store(&book, &[from_neo("one", "One", "One", "", "")]);
    let labels = |app: &App, menu| -> Vec<&str> {
        app.items(menu).into_iter().map(|item| item.label).collect()
    };
    assert!(labels(&app, Menu::View).contains(&"&Darlings"));
    let _ = app.update(Msg::Chosen("&Darlings".into()));
    assert!(app.screen == Screen::Darlings);
    assert_eq!(labels(&app, Menu::File), ["E&xit"]);
    assert_eq!(labels(&app, Menu::Edit), ["&Copy"]);
    assert!(labels(&app, Menu::View).is_empty() && labels(&app, Menu::Format).is_empty());
    act(&mut app, Act::Forever);
    act(&mut app, Act::Sure);
    assert_eq!(labels(&app, Menu::Edit), ["&Undo"]);
    let _ = app.update(Msg::Chosen("&Undo".into()));
    assert_eq!(labels(&app, Menu::Edit), ["&Redo", "&Copy"]);
    // A text file has none.
    let mut app = Desk::new().launch();
    let _ = app.update(Msg::New);
    assert!(!labels(&app, Menu::View).contains(&"&Darlings"));
    act(&mut app, Act::Open);
    assert!(app.screen == Screen::Page);
}
#[test]
fn a_page_that_cannot_be_saved_stays() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    type_in(&mut app, "More ");
    fs::remove_file(book.parent().unwrap().join(import::MARK)).unwrap();
    act(&mut app, Act::Open);
    assert!(app.screen == Screen::Page && app.dirty && app.failed.is_some());
}
// How long the page takes with a Darling of 20,000 words, and to place it.
// Run with --ignored --nocapture in a release build.
#[test]
#[ignore = "a measurement"]
fn a_long_darling_is_shown_quickly() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let line = "The ferry left at six and nobody waved from the quay. ".repeat(9);
    let long: String = (0..200).map(|_| format!("<p>{line}</p>")).collect();
    let text = vec![&line[..]; 200].join("\n");
    store(&book, &[from_neo("long", &long, &text, "no", "where")]);
    let timed = |what: &str, app: &mut App, one: &mut dyn FnMut(&mut App)| {
        let start = Instant::now();
        one(app);
        let took = start.elapsed();
        let start = Instant::now();
        drop(app.view());
        println!("{what}: {took:?}, view {:?}", start.elapsed());
    };
    timed("open", &mut app, &mut |app| act(app, Act::Open));
    timed("where", &mut app, &mut |app| act(app, Act::Restore));
    timed("up", &mut app, &mut |app| press(app, Named::ArrowUp));
    timed("place", &mut app, &mut |app| act(app, Act::Place));
}
#[test]
fn a_passage_is_marked_beside_wide_numbers() {
    const NOTE: &str = "<span class=\"fn\" data-note=\"n\">\u{200b}</span>";
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let ten = format!("a{NOTE} ").repeat(10);
    let page = format!("<p>{ten}one</p><p>two{NOTE}</p><p>three{NOTE}</p>");
    put(&book, "chapters/c3.html", &page);
    let owner = app.book.as_ref().unwrap().owner;
    read(&mut app, owner, "book-salt");
    go(&mut app, "c3");
    // The book has one footnote before this chapter.
    let end = |app: &App| app.editor.text().rsplit(' ').next().unwrap().to_owned();
    assert_eq!(end(&app), "one\ntwo¹²\nthree¹³");
    select(&mut app, (1, 0), (2, 0));
    set_aside(&mut app);
    // The number after it is one less now.
    assert_eq!(end(&app), "one\nthree¹²");
    // The words on both sides change, so that its place is asked.
    type_in(&mut app, "x");
    for _ in 0..2 {
        let _ = app.update(Msg::Edit(Action::Move(Motion::Left)));
    }
    type_in(&mut app, "y");
    act(&mut app, Act::Open);
    // Alone it counts from 1.
    let lines = &super::tests::page(&app).lines;
    assert_eq!(lines[0].text, "two¹");
    act(&mut app, Act::Restore);
    assert_eq!(marked(&app), ["two¹²"]);
    act(&mut app, Act::Close);
    act(&mut app, Act::Close);
    for _ in 0..3 {
        let _ = app.update(Msg::Undo);
    }
    assert_eq!((&html(&app)[..], &file(&book)[..]), (&page[..], &page[..]));
    assert_eq!(end(&app), "one\ntwo¹²\nthree¹³");
}
