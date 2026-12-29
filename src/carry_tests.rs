use super::*;
use crate::{
    aside::tests::{darlings, html, read_only},
    chapters::fault,
    neo::tests::{listing, put},
    notes_page::Act,
    shelf::tests::{Desk, imported, read, type_in},
    versions::tests::press,
};
use crate::{history::Step, stickies};
use iced::widget::text_editor::{Action, Edit as Typing};
use keyboard::key::Named;
use serde_json::{Value, json};
use std::fs;

const FIRST: &str = "<p>First <b>മഴ</b></p>";
const SECOND: &str = "<p>Second</p>";
const EMPTY: &str = "<p><br></p>";

// Two written chapters, an empty one and a page. The first two have notes.
fn begin(desk: &Desk) -> (App, PathBuf) {
    let (mut app, owner, dir) = imported(desk);
    let book = dir.join("book-salt");
    reset(&book);
    app.clock = || Now {
        day: 20_000,
        hour: 12,
    };
    app.moment = || 1_798_114_445_678;
    read(&mut app, owner, "book-salt");
    go(&mut app, "c2");
    (app, book)
}
fn reset(book: &Path) {
    let list = json!({
        "title": "Salt",
        "chapterOrder": ["c1", "c2", "c3", "p1"],
        "chapterKinds": { "p1": "dedication" },
    });
    put(book, "book.json", list.to_string());
    for (id, html) in [("c1", "<p>One.</p>"), ("c2", "<p>Two.</p>")] {
        put(book, &format!("chapters/{id}.html"), html);
    }
    put(book, "chapters/c3.html", EMPTY);
    put(book, "chapters/p1.html", EMPTY);
    put(book, "notes-c1.html", FIRST);
    put(book, "notes-c2.html", SECOND);
}
fn go(app: &mut App, id: &str) {
    let _ = app.update(Msg::OpenChapter(id.into()));
}
fn backspace(app: &mut App) {
    app.move_caret(0, 0);
    let _ = app.update(Msg::Edit(Action::Edit(Typing::Backspace)));
}
fn undo(app: &mut App) {
    let _ = app.update(Msg::Undo);
}
fn redo(app: &mut App) {
    let _ = app.update(Msg::Redo);
}
fn order(book: &Path) -> Vec<String> {
    let list: Value = serde_json::from_slice(&fs::read(book.join("book.json")).unwrap()).unwrap();
    neo::strings(&list["chapterOrder"])
}
fn own(book: &Path, id: &str) -> String {
    fs::read_to_string(book.join(format!("notes-{id}.html"))).unwrap_or_default()
}
// Writes at the start of a page of the notes, and goes back to the story.
fn write(app: &mut App, id: &str, words: &str) {
    let _ = app.update(Msg::Notes(Act::Open));
    let _ = app.update(Msg::Notes(Act::Turn(Page::Chapter(id.into()))));
    type_in(app, words);
    let _ = app.update(Msg::Notes(Act::Leave));
    assert!(app.screen == Screen::Page && !app.notes_unsaved());
}
fn line(id: &str) -> outline::At {
    (id.into(), None)
}

#[test]
fn joined_chapters_keep_both_notes() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let both = format!("{FIRST}{SECOND}");
    backspace(&mut app);
    for _ in 0..2 {
        assert_eq!(order(&book), ["c1", "c3", "p1"]);
        assert_eq!(
            (own(&book, "c1"), html(&app)),
            (both.clone(), "<p>One.</p><p>Two.</p>".into())
        );
        // Its own file stays.
        assert_eq!(own(&book, "c2"), SECOND);
        undo(&mut app);
        assert_eq!(order(&book), ["c1", "c2", "c3", "p1"]);
        assert_eq!(
            (own(&book, "c1"), own(&book, "c2")),
            (FIRST.into(), SECOND.into())
        );
        redo(&mut app);
    }
    // They are there to read and to write.
    let _ = app.update(Msg::Notes(Act::Open));
    assert_eq!(app.sheet().text(), "First മഴ\nSecond");
    let _ = app.update(Msg::Notes(Act::Leave));
    undo(&mut app);
    // An empty chapter with notes becomes a section, onto a page without a file.
    put(&book, "notes-c3.html", "<p>Third</p>");
    fs::remove_file(book.join("notes-c2.html")).unwrap();
    assert!(app.tab_line(&line("c3")).is_some(), "{:?}", app.refused);
    for _ in 0..2 {
        assert_eq!(
            (order(&book).len(), &own(&book, "c2")[..]),
            (3, "<p>Third</p>")
        );
        undo(&mut app);
        assert_eq!((order(&book).len(), &own(&book, "c2")[..]), (4, ""));
        redo(&mut app);
    }
    undo(&mut app);
    // Backspace in the empty one does the same, without a question.
    go(&mut app, "c3");
    backspace(&mut app);
    assert!(app.ask.is_none() && order(&book) == ["c1", "c2", "p1"]);
    assert_eq!(own(&book, "c2"), "<p>Third</p>");
    assert_eq!(
        (html(&app), darlings(&book).len()),
        ("<p>Two.</p>".into(), 0)
    );
}
#[test]
fn undo_keeps_notes_written_since() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    backspace(&mut app);
    // Above what was added.
    write(&mut app, "c1", "New ");
    undo(&mut app);
    assert_eq!(own(&book, "c1"), "<p>New First <b>മഴ</b></p>");
    redo(&mut app);
    // Below it, so nothing is taken out.
    let more = format!("{}<p>Later</p>", own(&book, "c1"));
    put(&book, "notes-c1.html", &more);
    undo(&mut app);
    assert_eq!((order(&book).len(), own(&book, "c1")), (4, more.clone()));
    // They are there already, and do not come twice.
    redo(&mut app);
    assert_eq!((order(&book).len(), own(&book, "c1")), (3, more));
    // Nothing is taken out when the other page lost it.
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    backspace(&mut app);
    put(&book, "notes-c2.html", "");
    undo(&mut app);
    assert!(own(&book, "c1").ends_with(SECOND));
}
#[test]
fn notes_written_between_undo_and_redo_go_along() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    fs::remove_file(book.join("notes-c2.html")).unwrap();
    backspace(&mut app);
    assert_eq!(own(&book, "c1"), FIRST);
    undo(&mut app);
    write(&mut app, "c2", "Since");
    redo(&mut app);
    assert!(own(&book, "c1").starts_with(FIRST) && own(&book, "c1").contains("Since"));
    undo(&mut app);
    assert_eq!(own(&book, "c1"), FIRST);
    // The same for a chapter that was removed.
    let _ = app.update(Msg::RemoveEntry("c2".into()));
    let _ = app.update(Msg::RemoveSure);
    let notes = |book: &Path| -> Vec<String> {
        let all = darlings(book).into_iter();
        let all = all.filter(|d| d.label().starts_with("notes for "));
        all.map(|d| d.text().to_owned()).collect()
    };
    assert_eq!(notes(&book), ["Since"]);
    undo(&mut app);
    // The caret is where it was left.
    write(&mut app, "c2", " then");
    redo(&mut app);
    assert_eq!(notes(&book), ["Since then"]);
    undo(&mut app);
    assert!(darlings(&book).is_empty() && order(&book).len() == 4);
}
#[test]
fn notes_of_a_chapter_that_undo_takes_away_go_to_darlings() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let _ = app.update(Msg::AddAt(Some("c2".into())));
    let _ = app.update(Msg::Add("chapter"));
    let new = app.book.as_ref().unwrap().current.clone();
    app.chapter_notes = true;
    write(&mut app, &new, "Idea");
    undo(&mut app);
    assert!(!order(&book).contains(&new));
    let all = darlings(&book);
    assert_eq!(
        (all.len(), all[0].text(), all[0].label()),
        (1, "Idea", "notes for Chapter 3")
    );
    redo(&mut app);
    assert!(order(&book).contains(&new) && darlings(&book).is_empty());
    assert!(own(&book, &new).contains("Idea"));
    undo(&mut app);
    assert_eq!(darlings(&book).len(), 1);
}
#[test]
fn an_empty_chapter_with_notes_asks_when_nothing_takes_them() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let mut list: Value =
        serde_json::from_slice(&fs::read(book.join("book.json")).unwrap()).unwrap();
    list["chapterOrder"] = json!(["p1", "c3", "c1"]);
    put(&book, "book.json", list.to_string());
    put(&book, "notes-c3.html", "<p>Third</p>");
    let owner = app.book.as_ref().unwrap().owner;
    read(&mut app, owner, "book-salt");
    go(&mut app, "c3");
    let before = listing(&book);
    for key in [Named::Escape, Named::Enter] {
        backspace(&mut app);
        let Some(Ask::Remove { lines, .. }) = &app.ask else {
            panic!("{:?}", app.refused);
        };
        assert_eq!(lines[1], "Its notes go to Darlings.");
        press(&mut app, key);
        // The keys are on the page again.
        assert!(app.ask.is_none() && app.focus.is_none() && listing(&book) == before);
    }
    backspace(&mut app);
    let _ = app.update(Msg::RemoveSure);
    assert!(app.focus.is_none() && !order(&book).contains(&"c3".into()));
    assert_eq!(darlings(&book)[0].text(), "Third");
    undo(&mut app);
    // In the Outline there is no room for a question.
    assert!(app.remove_line(&line("c3")).is_none());
    let why = "This chapter has notes. Remove it in the chapter list.";
    assert_eq!(app.refused.as_deref(), Some(why));
    assert!(order(&book).contains(&"c3".into()));
}
#[test]
fn notes_that_cannot_be_read_stop_a_join() {
    for (id, says) in [("c1", "Chapter 1"), ("c2", "Chapter 2")] {
        let desk = Desk::new();
        let (mut app, book) = begin(&desk);
        for bad in [&b"\xff"[..], b"<p>One</p><p>Two <script>'</script>"] {
            fs::write(book.join(format!("notes-{id}.html")), bad).unwrap();
            let before = listing(&book);
            backspace(&mut app);
            let why = format!("Not changed · {says}: These notes cannot be read.");
            assert_eq!(app.refused, Some(why));
            assert!(listing(&book) == before && !app.can_undo());
        }
    }
    // Without notes to move, the other page does not matter.
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    fs::write(book.join("notes-c1.html"), b"\xff").unwrap();
    put(&book, "notes-c2.html", EMPTY);
    backspace(&mut app);
    assert_eq!(order(&book).len(), 3);
}
#[test]
fn words_outside_paragraphs_do_not_run_together() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    put(&book, "notes-c1.html", "Tide");
    put(&book, "notes-c2.html", "Boat");
    backspace(&mut app);
    let notes = Chapter::of_notes(&own(&book, "c1")).unwrap().text();
    let lines: Vec<_> = notes.lines().filter(|line| !line.is_empty()).collect();
    assert_eq!(lines, ["Tide", "Boat"]);
    undo(&mut app);
    assert_eq!(own(&book, "c1"), "Tide");
}
#[test]
fn an_open_page_is_saved_before_its_chapter_leaves() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let _ = app.update(Msg::Notes(Act::Open));
    type_in(&mut app, "Just now ");
    assert!(app.notes_unsaved());
    assert!(app.ready_to_arrange());
    assert!(!app.notes_unsaved() && own(&book, "c2").contains("Just now Second"));
    // When that fails, nothing is arranged.
    type_in(&mut app, "And ");
    read_only(&book.join("notes-c2.html"), true);
    assert!(!app.ready_to_arrange() && app.notes_unsaved());
    read_only(&book.join("notes-c2.html"), false);
}
#[test]
fn outline_lines_still_stop_a_join() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let why = "This chapter has Outline lines and cannot be joined yet.";
    let mut list: Value =
        serde_json::from_slice(&fs::read(book.join("book.json")).unwrap()).unwrap();
    list["chapterNotes"] = json!({ "c2": "She leaves" });
    put(&book, "book.json", list.to_string());
    let before = listing(&book);
    backspace(&mut app);
    assert_eq!(app.refused.as_deref(), Some(why));
    assert!(listing(&book) == before);
}
#[test]
fn notes_that_cannot_be_saved_leave_the_book_as_it_is() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    app.keep_morning();
    let before = listing(&book);
    for file in ["notes-c1.html", "book.json"] {
        read_only(&book.join(file), true);
        backspace(&mut app);
        read_only(&book.join(file), false);
        assert!(
            app.refused
                .as_ref()
                .is_some_and(|why| why.starts_with("Not changed · ")),
            "{file}"
        );
        assert_eq!(
            (own(&book, "c1"), order(&book).len()),
            (FIRST.into(), 4),
            "{file}"
        );
        assert_eq!(listing(&book).len(), before.len(), "{file}");
    }
    // The chapter comes back all the same.
    backspace(&mut app);
    read_only(&book.join("notes-c1.html"), true);
    undo(&mut app);
    read_only(&book.join("notes-c1.html"), false);
    assert_eq!(order(&book).len(), 4);
    let why = "The chapter is back. Its notes are still on the other page too, because that page could not be saved.";
    assert_eq!(app.refused.as_deref(), Some(why));
}
// Stopped at every step of writing: as an error once, twice in a row, and as if the
// computer went off. Restore is in restore_tests.rs.
#[test]
fn a_failure_at_any_write_leaves_the_notes_somewhere() {
    for section in [false, true] {
        for back in [false, true] {
            for times in [1, 2, usize::MAX] {
                let desk = Desk::new();
                let (mut app, book) = begin(&desk);
                app.keep_morning();
                let owner = app.book.as_ref().unwrap().owner;
                let mut stops = 0;
                loop {
                    reset(&book);
                    if section {
                        put(&book, "chapters/c2.html", EMPTY);
                    }
                    app.history.clear();
                    read(&mut app, owner, "book-salt");
                    go(&mut app, "c2");
                    let join = |app: &mut App| {
                        if section {
                            app.tab_line(&line("c2"));
                        } else {
                            backspace(app);
                        }
                    };
                    if back {
                        join(&mut app);
                    }
                    fault::stop_for(stops, times);
                    if back {
                        undo(&mut app);
                    } else {
                        join(&mut app);
                    }
                    let stopped = fault::clear();
                    let at = format!("section {section}, back {back}, {times} times, step {stops}");
                    let there = order(&book).contains(&"c2".into());
                    let above = own(&book, "c1");
                    assert!(above.starts_with(FIRST), "{at}");
                    assert!(there || above.ends_with(SECOND), "nowhere: {at}");
                    assert_eq!(own(&book, "c2"), SECOND, "{at}");
                    if !back && there && times == 1 {
                        assert_eq!(above, FIRST, "twice: {at}");
                    }
                    if !stopped {
                        assert_eq!((there, above == FIRST), (back, back), "{at}");
                        break;
                    }
                    stops += 1;
                }
                assert!(stops >= 12, "{section} {back} {times} {stops}");
            }
        }
    }
}
// For acceptance: tools/check-neo-copy.js --notes <library> <book> <folder>
//   NEOFLASH_COPY=<folder>/<book> NEOFLASH_NAMES=<its output> cargo test notes_match -- --ignored
#[test]
#[ignore = "needs a copy and the output of tools/check-neo-copy.js"]
fn notes_match_what_neo_reads_and_joins() {
    let var = |name| std::env::var_os(name).expect("both variables are set");
    let book = std::path::PathBuf::from(var("NEOFLASH_COPY"));
    let printed = fs::read_to_string(var("NEOFLASH_NAMES")).unwrap();
    let find = |kind: &str| -> Vec<serde_json::Value> {
        let lines = printed.lines().filter_map(|line| line.strip_prefix(kind));
        lines.map(|l| serde_json::from_str(l).unwrap()).collect()
    };
    let lines = |html: &str| {
        let text = Chapter::of_notes(html).unwrap().text();
        let lines = text.split('\n').map(str::trim).filter(|l| !l.is_empty());
        lines.collect::<Vec<_>>().join("\n")
    };
    let pages = find("NEO notes\t");
    assert!(pages.len() > 2);
    for neo in &pages {
        let file = neo["file"].as_str().unwrap();
        let id = file
            .strip_prefix("notes-")
            .map(|id| id.trim_end_matches(".html"));
        let page = id.map_or(Page::Book, |id| Page::Chapter(id.into()));
        let html = notes::read(&book, &page).unwrap();
        assert_eq!(neo["html"], html, "{file}");
        assert_eq!(neo["lines"], lines(&html), "{file}");
    }
    let both = &find("NEO joined\t")[0];
    let part = |name: &str| both[name].as_str().unwrap();
    assert_eq!(
        joined(part("above"), part("below")).as_deref(),
        Some(part("both"))
    );
    // NeoFlash meets the same change as NEO did, and keeps the same words in the same file.
    let kept = &find("NEO kept\t")[0];
    let part = |name: &str| kept[name].as_str().unwrap();
    assert_eq!(lines(part("own")).lines().next(), Some("Written in NEO"));
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("notes.html"), part("own")).unwrap();
    let (last, before) = (part("last"), part("before"));
    let done = notes::write(dir.path(), &Page::Book, last, before, &mut |_| Ok(())).unwrap();
    assert_eq!(done, Kept::Beside(part("file").into()));
    for (name, words) in [(part("file"), part("own")), ("notes.html", last)] {
        let mine = fs::read(dir.path().join(name)).unwrap();
        assert_eq!(mine, fs::read(book.join(name)).unwrap(), "{name}");
        assert_eq!(mine, words.as_bytes(), "{name}");
    }
    println!("the same in both: {} pages", pages.len());
}
// A step that only puts a sticky note into the list, with the way back.
fn noted() -> Step {
    let caret = || crate::history::Caret {
        id: "c2".into(),
        cursor: None,
    };
    let sticky = stickies::Sticky::new("s-1", "c2");
    Step {
        chapters: Vec::new(),
        edits: Vec::new(),
        back: Vec::new(),
        darlings: Vec::new(),
        darlings_back: Vec::new(),
        stickies: vec![stickies::Edit::Put { at: 0, sticky }],
        stickies_back: vec![stickies::Edit::Drop { id: "s-1".into() }],
        notes: Vec::new(),
        from: caret(),
        to: caret(),
        credit: Vec::new(),
        sprint: None,
        unit: crate::progress::Unit::Words,
    }
}
#[test]
fn a_step_writes_its_sticky_notes_and_takes_them_back() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    let ids = || -> Vec<String> {
        let all = stickies::list(&book).unwrap();
        all.iter().map(|sticky| sticky.id().to_owned()).collect()
    };
    assert!(app.carry_out(&noted()), "{:?}", app.refused);
    assert_eq!(ids(), ["s-1"]);
    assert!(app.carry_out(&noted().turned()), "{:?}", app.refused);
    assert!(ids().is_empty());
    // A list that cannot be read stops the whole step.
    put(&book, "stickies.json", "{");
    assert!(!app.carry_out(&noted()));
    let said = app.refused.clone().unwrap();
    assert!(said.contains("Sticky notes cannot be read."), "{said}");
    assert_eq!(fs::read_to_string(book.join("stickies.json")).unwrap(), "{");
}
#[test]
fn a_damaged_note_list_does_not_hold_back_darlings() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk);
    put(&book, "stickies.json", "{");
    crate::aside::tests::select(&mut app, (0, 0), (0, 3));
    let _ = app.update(Msg::Darling(darlings::Act::Move));
    assert_eq!(app.refused, None);
    assert_eq!(crate::darlings::list(&book).unwrap().len(), 1);
}
