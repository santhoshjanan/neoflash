use super::*;
use crate::{
    aside::tests::{darlings, html, read_only, said, select},
    chapters::fault,
    darlings::Act,
    neo::tests::{listing, put},
    shelf::tests::{Desk, imported, read, type_in},
    studio::tests::drawn,
    versions::tests::press,
};
use iced::widget::text_editor::{Action, Edit as Typing, Motion};
use keyboard::key::Named;
use serde_json::{Value, json};
use std::fs;

const FERRY: &str = "<p>The <i>ferry</i> left.</p><p>മഴ പെയ്തു.</p><!--x-->";

// "2 · The Ferry", with an outline, notes of its own and NEO's own fields.
fn begin(desk: &Desk) -> (App, PathBuf) {
    let (mut app, id, dir) = imported(desk);
    let book = dir.join("book-salt");
    put(&book, "chapters/c2.html", FERRY);
    put(&book, "notes-c2.html", "<p>Ask <b>Appu</b>.</p>");
    let mut list = meta(&book);
    list["chapterNotes"] = json!({"c1": "Stays", "c2": "She leaves & looks back"});
    list["sectionNotes"] = json!({"c2": [{"id": "s1", "text": "The quay", "color": 3}]});
    put(&book, "book.json", list.to_string());
    app.clock = || Now {
        day: 20_000,
        hour: 12,
    };
    app.moment = || 1_798_114_445_678;
    read(&mut app, id, "book-salt");
    let _ = app.update(Msg::OpenChapter("c2".into()));
    (app, book)
}
fn meta(book: &Path) -> Value {
    serde_json::from_slice(&fs::read(book.join("book.json")).unwrap()).unwrap()
}
fn ask(app: &mut App, id: &str) {
    let _ = app.update(Msg::RemoveEntry(id.into()));
}
fn sure(app: &mut App) {
    let _ = app.update(Msg::RemoveSure);
}
fn ids(app: &App) -> Vec<&str> {
    let all = app.book.as_ref().unwrap().book.entries.iter();
    all.map(|entry| &entry.id[..]).collect()
}
fn lines(app: &App) -> Vec<String> {
    match &app.ask {
        Some(Ask::Remove { lines, .. }) => lines.clone(),
        _ => Vec::new(),
    }
}
fn labels(book: &Path) -> Vec<String> {
    let all = darlings(book);
    all.iter().map(|d| d.label().to_owned()).collect()
}

#[test]
fn a_chapter_with_writing_asks_and_goes_to_darlings() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let before = listing(&book);
    press(&mut app, Named::F6);
    press(&mut app, Named::Delete);
    assert_eq!(
        lines(&app),
        [
            "2 · The Ferry · 5 words",
            "Its words go to Darlings.",
            "Its Outline lines go to Darlings.",
            "Its notes go to Darlings."
        ]
    );
    assert_eq!((app.focus, listing(&book) == before), (Some(0), true));
    let shown = drawn(&app);
    assert!(shown.iter().any(|line| line == "Remove this chapter?"));
    assert!(menu::KEYS.iter().any(|(keys, _)| keys.ends_with("Delete")));
    press(&mut app, Named::Tab);
    press(&mut app, Named::Enter);
    assert!(app.ask.is_none() && !ids(&app).contains(&"c2"));
    assert!(meta(&book)["chapterNotes"]["c2"].is_null());
    assert!(meta(&book)["sectionNotes"]["c2"].is_null());
    assert_eq!(meta(&book)["chapterNotes"]["c1"], "Stays");
    assert_eq!(
        said(&app),
        "Chapter removed. Its words are in Darlings. Ctrl+Z brings it back."
    );
    // The caret is in the chapter above, and the keys are still in the list.
    assert_eq!(app.book.as_ref().unwrap().current, "c1");
    let focused = app.controls().swap_remove(app.focus.unwrap()).1;
    assert!(matches!(focused, Msg::OpenChapter(id) if id == "p2"));
    assert_eq!(
        labels(&book),
        [
            "deleted Chapter 2",
            "outline for Chapter 2",
            "notes for Chapter 2"
        ]
    );
    let all = darlings(&book);
    assert!(all.iter().all(|darling| darling.chapter().is_none()));
    // Made in one moment, and no two may ever share a name, or one would be lost.
    let times: std::collections::BTreeSet<_> =
        all.iter().map(|d| d.id().split('-').nth(1)).collect();
    assert_eq!(times.len(), 3);
    assert_eq!(all[0].html(), Some(FERRY));
    assert_eq!(all[0].text(), "The ferry left.\nമഴ പെയ്തു.");
    assert_eq!(
        all[1].html(),
        Some("<p>She leaves &amp; looks back</p><p>The quay</p>")
    );
    assert_eq!(all[2].html(), Some("<p>Ask <b>Appu</b>.</p>"));
    // Its own files stay.
    for file in ["chapters/c2.html", "notes-c2.html"] {
        assert!(book.join(file).is_file(), "{file}");
    }
    // Their row says what they are.
    let _ = app.update(Msg::Darling(Act::Open));
    let shown = drawn(&app);
    for words in ["Deleted Chapter 2", "Outline for Chapter 2"] {
        assert!(shown.iter().any(|line| line == words), "{shown:?}");
    }
    let _ = app.update(Msg::Darling(Act::Restore));
    let why = &app.aside.as_ref().unwrap().placing.as_ref().unwrap().why;
    assert_eq!(*why, "Its chapter is no longer in the book.");
}
#[test]
fn cancel_keeps_the_chapter() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let before = listing(&book);
    press(&mut app, Named::F6);
    let focus = app.focus;
    for key in [Named::Escape, Named::Enter] {
        press(&mut app, Named::Backspace);
        assert!(!lines(&app).is_empty());
        press(&mut app, key);
        assert!(app.ask.is_none() && app.focus == focus);
    }
    sure(&mut app);
    assert!(listing(&book) == before && !app.can_undo());
}
#[test]
fn an_empty_one_still_goes_without_asking() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    ask(&mut app, "p1");
    assert!(app.ask.is_none() && !ids(&app).contains(&"p1"));
    assert!(darlings(&book).is_empty());
}
#[test]
fn a_page_is_named_and_says_only_what_goes() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let mut list = meta(&book);
    list["chapterKinds"]["c1"] = "dedication".into();
    list["chapterNotes"] = json!({});
    put(&book, "book.json", list.to_string());
    ask(&mut app, "c1");
    assert!(drawn(&app).iter().any(|line| line == "Remove this page?"));
    assert_eq!(lines(&app).len(), 2);
    sure(&mut app);
    assert_eq!(labels(&book), ["Dedication"]);
    let says = "Dedication removed. Its words are in Darlings. Ctrl+Z brings it back.";
    assert_eq!(said(&app), says);
    // A title alone asks as well, and nothing goes to Darlings.
    let _ = app.update(Msg::AddAt(None));
    let _ = app.update(Msg::Add("unnumbered"));
    let new = app.book.as_ref().unwrap().current.clone();
    let _ = app.update(Msg::Title("Alone".into()));
    let _ = app.update(Msg::TitleDone);
    ask(&mut app, &new);
    assert_eq!(lines(&app), ["Alone · 0 words"]);
    sure(&mut app);
    assert_eq!(labels(&book), ["Dedication"]);
    assert_eq!(said(&app), "Alone removed. Ctrl+Z brings it back.");
    let _ = app.update(Msg::Undo);
    assert_eq!(app.title_now(), "Alone");
}
#[test]
fn outline_lines_and_notes_go_along() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    put(&book, "chapters/c2.html", "<p><br></p>");
    for (outline, notes, says) in [
        (true, false, "Its Outline lines are in Darlings."),
        (false, true, "Its notes are in Darlings."),
    ] {
        let mut list = meta(&book);
        if !outline {
            list["chapterNotes"] = json!({});
            list["sectionNotes"] = json!({});
        }
        put(&book, "book.json", list.to_string());
        put(
            &book,
            "notes-c2.html",
            if notes { "<p>Ask.</p>" } else { "<p><br></p>" },
        );
        put(&book, "darlings.json", "[]");
        ask(&mut app, "c2");
        assert_eq!(lines(&app).len(), 2, "{says}");
        sure(&mut app);
        assert_eq!(darlings(&book).len(), 1);
        let says = format!("Chapter removed. {says} Ctrl+Z brings it back.");
        assert_eq!(said(&app), says);
        let _ = app.update(Msg::Undo);
        assert!(darlings(&book).is_empty() && ids(&app).contains(&"c2"));
    }
}
#[test]
fn one_undo_brings_all_of_it_back() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    put(&book, "darlings.json", "[]");
    app.move_caret(1, 0);
    let (first, list) = (listing(&book), meta(&book));
    let same = |book: &Path, what: &str| {
        for (name, data) in &first {
            let name = name.to_string_lossy().replace('\\', "/");
            if !name.contains("book.json") && !name.contains("snapshots") {
                let now = listing(book);
                let now = now
                    .iter()
                    .find(|(known, _)| known.to_string_lossy().replace('\\', "/") == name);
                let words =
                    |file: &Option<(Vec<u8>, _)>| file.as_ref().map(|(data, _)| data.clone());
                assert!(
                    now.is_some_and(|(_, now)| words(now) == words(data)),
                    "{what} {name}"
                );
            }
        }
        let (mut now, mut then) = (meta(book), list.clone());
        for own in ["dailyCounts", "wordCount"] {
            now.as_object_mut().unwrap().remove(own);
            then.as_object_mut().unwrap().remove(own);
        }
        assert_eq!(now, then, "{what}");
    };
    ask(&mut app, "c2");
    sure(&mut app);
    let _ = app.update(Msg::Undo);
    same(&book, "undone");
    assert_eq!((&html(&app)[..], said(&app)), (FERRY, ""));
    let caret = app.editor.content.cursor().position;
    assert_eq!((caret.line, caret.column), (1, 0));
    let _ = app.update(Msg::Redo);
    assert_eq!((labels(&book).len(), ids(&app).contains(&"c2")), (3, false));
    let _ = app.update(Msg::Undo);
    same(&book, "undone twice");
    // From another page, which stays.
    let _ = app.update(Msg::OpenChapter("c3".into()));
    ask(&mut app, "c2");
    sure(&mut app);
    assert_eq!(app.book.as_ref().unwrap().current, "c3");
    let _ = app.update(Msg::Undo);
    same(&book, "from another page");
}
// Stopped at every step of writing: as an error once, twice in a row, and as if the
// computer went off.
#[test]
fn a_removal_stopped_at_any_write_loses_nothing() {
    for undo in [false, true] {
        for times in [1, 2, usize::MAX] {
            let desk = Desk::new();
            let (mut app, book) = begin(&desk);
            app.keep_morning();
            let list = fs::read(book.join("book.json")).unwrap();
            let owner = app.book.as_ref().unwrap().owner;
            let mut stops = 0;
            loop {
                fs::write(book.join("book.json"), &list).unwrap();
                fs::write(book.join("chapters/c2.html"), FERRY).unwrap();
                let _ = fs::remove_file(book.join("darlings.json"));
                app.history.clear();
                read(&mut app, owner, "book-salt");
                let _ = app.update(Msg::OpenChapter("c2".into()));
                ask(&mut app, "c2");
                if undo {
                    sure(&mut app);
                }
                fault::stop_for(stops, times);
                if undo {
                    let _ = app.update(Msg::Undo);
                } else {
                    sure(&mut app);
                }
                let stopped = fault::clear();
                let at = format!("{undo} {times} {stops}");
                let order = meta(&book)["chapterOrder"].clone();
                let order = order.as_array().unwrap();
                let there = order.iter().any(|id| id == "c2");
                assert!(!there || chapter(&book) == FERRY, "{at}");
                let kept = labels(&book).len();
                assert!(there || kept == 3, "nowhere: {at}");
                // A chapter that stayed is not in Darlings as well.
                assert!(undo || !there || times > 1 || kept == 0, "twice: {at}");
                if times == 1 {
                    // What is on the screen is what is in the book.
                    assert_eq!(ids(&app).contains(&"c2"), there, "{at}");
                }
                if !stopped {
                    assert_eq!((there, kept), (undo, if undo { 0 } else { 3 }), "{at}");
                    break;
                }
                stops += 1;
            }
            assert!(stops >= 8, "{undo} {times} {stops}");
        }
    }
}
fn chapter(book: &Path) -> String {
    fs::read_to_string(book.join("chapters/c2.html")).unwrap()
}
#[test]
fn a_removal_that_fails_changes_nothing_and_says_so() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    put(&book, "darlings.json", "[]");
    let before = listing(&book);
    for (file, why) in [
        (
            "darlings.json",
            "Darlings could not be saved. Nothing was changed.",
        ),
        ("book.json", "Not changed · "),
    ] {
        ask(&mut app, "c2");
        read_only(&book.join(file), true);
        sure(&mut app);
        read_only(&book.join(file), false);
        let said = app.refused.clone().unwrap_or_default();
        assert!(said.starts_with(why), "{file}: {said}");
        assert!(ids(&app).contains(&"c2") && !app.can_undo());
        assert!(darlings(&book).is_empty() && app.today() == 0);
        for file in ["book.json", "chapters/c2.html"] {
            let of = |all: &crate::neo::tests::Listing| {
                let mut all = all.iter();
                all.find(|(name, _)| name.ends_with(file))
                    .map(|f| f.1.clone())
            };
            assert!(of(&before) == of(&listing(&book)), "{file}");
        }
    }
    // Undo that cannot take the words out of Darlings brings the chapter back all the same.
    ask(&mut app, "c2");
    sure(&mut app);
    read_only(&book.join("darlings.json"), true);
    let _ = app.update(Msg::Undo);
    read_only(&book.join("darlings.json"), false);
    assert!(ids(&app).contains(&"c2") && labels(&book).len() == 3);
    let why = "The chapter is back. Darlings could not be saved, so its words are there too.";
    assert_eq!(app.refused.as_deref(), Some(why));
}
#[test]
fn the_last_a_damaged_and_a_flagged_chapter_stay() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    put(&book, "stickies.json", r#"[{"id":"n","chapterId":"c2"}]"#);
    ask(&mut app, "c2");
    let why = "This chapter has flags from NEO and cannot be removed yet.";
    assert_eq!((app.refused.as_deref(), &app.ask), (Some(why), &None));
    fs::remove_file(book.join("stickies.json")).unwrap();
    // One that NeoFlash cannot write back whole.
    put(
        &book,
        "chapters/c2.html",
        "<p>One</p><p>Two <script>'</script>",
    );
    ask(&mut app, "c2");
    let why = "This chapter cannot be changed yet.";
    assert_eq!((app.refused.as_deref(), &app.ask), (Some(why), &None));
    put(&book, "chapters/c2.html", FERRY);
    fs::write(book.join("notes-c2.html"), b"\xff").unwrap();
    ask(&mut app, "c2");
    let why = "The notes of this chapter cannot be read, so it stays.";
    assert_eq!((app.refused.as_deref(), &app.ask), (Some(why), &None));
    // The last one.
    put(&book, "book.json", r#"{"chapterOrder":["c3"]}"#);
    ask(&mut app, "c3");
    assert!(app.ask.is_none() && app.refused.is_none());
    ask(&mut app, "c3");
    assert!(app.ask.is_none() && ids(&app) == ["c3"]);
    assert!(darlings(&book).is_empty());
}
#[test]
fn what_changes_while_it_asks_goes_along_or_stops_it() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let _ = app.update(Msg::OpenChapter("c3".into()));
    ask(&mut app, "c2");
    put(&book, "chapters/c2.html", "<p>Written in NEO.</p>");
    sure(&mut app);
    assert_eq!(darlings(&book)[0].text(), "Written in NEO.");
    let _ = app.update(Msg::Undo);
    assert_eq!(chapter(&book), "<p>Written in NEO.</p>");
    ask(&mut app, "c2");
    put(&book, "stickies.json", r#"[{"id":"n","chapterId":"c2"}]"#);
    sure(&mut app);
    assert!(app.refused.is_some() && ids(&app).contains(&"c2"));
}
#[test]
fn a_book_that_is_damaged_while_it_asks_stays_as_it_is() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    ask(&mut app, "c2");
    put(&book, "book.json", "{");
    sure(&mut app);
    let why = "Not changed · The list of chapters is damaged.";
    assert_eq!((app.refused.as_deref(), &app.ask), (Some(why), &None));
    assert!(darlings(&book).is_empty() && chapter(&book) == FERRY);
}
#[test]
fn a_book_that_lost_the_open_chapter_while_it_asks_is_not_changed() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let _ = app.update(Msg::OpenChapter("c3".into()));
    ask(&mut app, "c2");
    let mut list = meta(&book);
    list["chapterOrder"] = json!(["c1", "c2"]);
    put(&book, "book.json", list.to_string());
    sure(&mut app);
    let why = "The book changed in another program, or it cannot be saved.";
    assert_eq!((app.refused.as_deref(), &app.ask), (Some(why), &None));
    assert!(darlings(&book).is_empty() && ids(&app) == ["c1", "c2"]);
}
#[test]
fn a_page_without_words_of_its_own_and_one_without_a_name() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let mut list = meta(&book);
    list["chapterKinds"]["c2"] = "contents".into();
    list["chapterKinds"]["c3"] = "unnumbered".into();
    list["chapterNotes"] = json!({});
    list["sectionNotes"] = json!({});
    list["chapterTitles"] = json!({});
    put(&book, "book.json", list.to_string());
    // The words of a Contents page are built from the others. Only its notes go.
    ask(&mut app, "c2");
    assert_eq!(
        lines(&app),
        ["Contents · 0 words", "Its notes go to Darlings."]
    );
    sure(&mut app);
    assert_eq!(labels(&book), ["notes for Contents"]);
    ask(&mut app, "c3");
    sure(&mut app);
    assert_eq!(labels(&book), ["Untitled", "notes for Contents"]);
    let _ = app.update(Msg::Undo);
    let _ = app.update(Msg::Undo);
    assert!(darlings(&book).is_empty());
    assert_eq!(meta(&book)["chapterKinds"]["c2"], "contents");
    assert_eq!(chapter(&book), FERRY);
}
#[test]
fn darlings_from_a_chapter_do_not_stop_a_join() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let _ = app.update(Msg::RemoveEntry("p2".into()));
    let _ = app.update(Msg::OpenChapter("c3".into()));
    let _ = app.update(Msg::Edit(Action::Move(Motion::DocumentEnd)));
    type_in(&mut app, " Then more.");
    select(&mut app, (0, 0), (0, 5));
    let _ = app.update(Msg::Darling(Act::Move));
    assert_eq!(darlings(&book)[0].chapter(), Some("c3"));
    let _ = app.update(Msg::Edit(Action::Move(Motion::DocumentStart)));
    let _ = app.update(Msg::Edit(Action::Edit(Typing::Backspace)));
    assert!(!ids(&app).contains(&"c3"), "{:?}", app.refused);
    let _ = app.update(Msg::Darling(Act::Open));
    let _ = app.update(Msg::Darling(Act::Restore));
    assert!(app.aside.as_ref().unwrap().placing.is_some());
}
#[test]
fn a_removal_takes_from_today_what_deleting_by_hand_would() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk);
    app.sprints = 1;
    let _ = app.update(Msg::Goals);
    let _ = app.update(Msg::SprintStart);
    let now = |app: &App| (app.today(), app.sprint().map(|sprint| sprint.written));
    let _ = app.update(Msg::Edit(Action::Move(Motion::DocumentEnd)));
    type_in(&mut app, " one two three four five six seven");
    let _ = app.update(Msg::OpenChapter("c3".into()));
    let _ = app.update(Msg::Edit(Action::Move(Motion::DocumentEnd)));
    type_in(&mut app, " a b c d e f g h");
    let (all, start) = (app.words(), now(&app));
    assert_eq!(start.0, 15);
    // Twelve words, of which five are old.
    ask(&mut app, "c2");
    sure(&mut app);
    assert_eq!((all - app.words(), now(&app).0), (12, 3));
    let _ = app.update(Msg::Undo);
    assert_eq!((app.words(), now(&app)), (all, start));
    let _ = app.update(Msg::Redo);
    assert_eq!(now(&app).0, 3);
    let _ = app.update(Msg::Undo);
    // One that fails takes nothing.
    let file = desk
        .root
        .path()
        .join("copies/NEO Library/book-salt/darlings.json");
    ask(&mut app, "c2");
    read_only(&file, true);
    sure(&mut app);
    read_only(&file, false);
    assert!(app.refused.is_some());
    assert_eq!((app.words(), now(&app)), (all, start));
    // Restored from Darlings on the same day, it gives the same back.
    ask(&mut app, "c2");
    sure(&mut app);
    let _ = app.update(Msg::Darling(Act::Open));
    let _ = app.update(Msg::Darling(Act::Restore));
    let _ = app.update(Msg::Darling(Act::Place));
    assert_eq!((app.words(), now(&app)), (all, start));
}
#[test]
fn a_long_chapter_is_whole_in_darlings_although_neo_shortens_its_text() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let page = "<p>മഴ 😀 പെയ്തു.</p>".repeat(700);
    put(&book, "chapters/c2.html", &page);
    ask(&mut app, "c2");
    sure(&mut app);
    let all = darlings(&book);
    let short = all[0].text();
    assert!((1999..=2000).contains(&short.encode_utf16().count()));
    assert_eq!(all[0].html(), Some(&page[..]));
    // Counted, shown and copied whole.
    let _ = app.update(Msg::Darling(Act::Open));
    let page = app.aside.as_ref().unwrap();
    assert_eq!((page.sizes[0], page.lines.len()), (1400, 700));
    assert_eq!(all[0].whole().split('\n').count(), 700);
}
