use super::*;
use crate::{
    aside::tests::{darlings, read_only},
    chapters::fault,
    neo::tests::{listing, put},
    shelf::tests::{Desk, read, type_in},
    studio::tests::drawn,
    versions::tests::{all, begin, go, look, press, save, set_moment, with_changes},
};
use iced::keyboard::key::Named;
use std::{collections::BTreeMap, fs, path::Path};

// The book as its files are: its list, and every chapter file.
fn whole(dir: &Path) -> (Value, BTreeMap<String, String>) {
    let list = fs::read(dir.join("book-salt/book.json")).unwrap();
    let mut list: Value = serde_json::from_slice(&list).unwrap();
    // None of these says what is in the book.
    for field in ["removedChapters", "dailyCounts", "wordCount"] {
        list.as_object_mut().unwrap().remove(field);
    }
    let files = fs::read_dir(dir.join("book-salt/chapters")).unwrap();
    let files = files.map(|file| file.unwrap());
    let files = files.map(|file| {
        let name = file.file_name().into_string().unwrap();
        (name, fs::read_to_string(file.path()).unwrap())
    });
    (list, files.collect())
}
fn order(dir: &Path) -> Vec<String> {
    neo::strings(&whole(dir).0["chapterOrder"])
}
fn html(dir: &Path, id: &str) -> String {
    whole(dir).1[&format!("{id}.html")].clone()
}
fn act(app: &mut App, act: Act) {
    let _ = app.update(Msg::Versions(act));
}
// Opens the oldest snapshot and restores a chapter of it, or everything.
fn restore(app: &mut App, chapter: Option<&str>) {
    look(app);
    act(app, Act::Show(0));
    if let Some(id) = chapter {
        let chapters = &app.past.as_ref().unwrap().chapters;
        let at = chapters.iter().position(|c| c.id == id).unwrap();
        act(app, Act::Chapter(at));
    }
    act(app, Act::Restore(chapter.is_none()));
    assert!(matches!(app.ask, Some(Ask::Restore { .. })));
    act(app, Act::Sure);
}
fn done(app: &App) -> bool {
    app.screen == Screen::Page && app.ask.is_none() && app.past.is_none()
}
fn version(chapters: &[(&str, &str)]) -> Version {
    Version {
        order: chapters.iter().map(|(id, _)| (*id).into()).collect(),
        texts: chapters
            .iter()
            .map(|(id, text)| ((*id).into(), (*text).into()))
            .collect(),
        ..Version::default()
    }
}
const OLD: &str =
    "<p>The ferry left at six.</p><p>Meera turned the <i>blue</i> envelope over.</p><p>മഴ പെയ്തു</p>";

#[test]
fn one_chapter_goes_back_with_its_title() {
    let desk = Desk::new();
    let (mut app, dir) = with_changes(&desk);
    let before = whole(&dir);
    restore(&mut app, Some("c1"));
    assert!(done(&app), "{:?}", app.ask);
    assert_eq!(html(&dir, "c1"), OLD);
    assert_eq!(app.editor.chapter().unwrap().html(), OLD);
    let (list, mut files) = whole(&dir);
    assert_eq!(list["chapterOrder"], before.0["chapterOrder"]);
    // Nothing else changed.
    files.insert("c1.html".into(), before.1["c1.html"].clone());
    assert!(files == before.1);
    let kinds: Vec<_> = all(&app).iter().map(|s| s.kind).collect();
    assert_eq!(kinds, [Some(Kind::Kept), Some(Kind::Restore)]);
    let said = app.said.clone().unwrap();
    assert!(said.starts_with("Restored from yesterday at "), "{said}");
    assert!(said.ends_with(". Ctrl+Z undoes it."));
}
#[test]
fn a_title_goes_back_without_new_words() {
    let desk = Desk::new();
    let (mut app, dir) = begin(&desk);
    save(&mut app);
    let file = dir.join("book-salt/book.json");
    let mut list: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    let title = list["chapterTitles"]["c2"].clone();
    assert!(title.is_string());
    list["chapterTitles"]["c2"] = "Other".into();
    fs::write(&file, list.to_string()).unwrap();
    restore(&mut app, Some("c2"));
    assert!(done(&app));
    assert_eq!(whole(&dir).0["chapterTitles"]["c2"], title);
}
#[test]
fn a_chapter_that_left_returns_to_its_place() {
    let desk = Desk::new();
    let (mut app, dir) = with_changes(&desk);
    let old = html(&dir, "c2");
    fs::remove_file(dir.join("book-salt/chapters/c2.html")).unwrap();
    restore(&mut app, Some("c2"));
    assert!(done(&app), "{:?}", app.ask);
    assert_eq!(html(&dir, "c2"), old);
    let now = order(&dir);
    let at = now.iter().position(|id| id == "c2").unwrap();
    assert_eq!(now.len(), 7);
    // The snapshot has it after c1.
    assert_eq!(now[at - 1], "c1", "{now:?}");
    assert_eq!(whole(&dir).0["chapterTitles"]["c2"], " The Ferry ");
    assert_eq!(app.book.as_ref().unwrap().current, "c2");
}
#[test]
fn words_left_in_an_unlisted_file_are_set_aside() {
    for left in [
        "<p>Left behind</p>",
        r#"<span class="fn" data-note="മഴ"></span>"#,
        "!",
        r#"<span class="ph-mark">⚑</span>"#,
        r#"<p class="ghost">Plan</p>"#,
        "",
    ] {
        let desk = Desk::new();
        let (mut app, dir) = with_changes(&desk);
        let old = html(&dir, "c2");
        put(&dir, "book-salt/chapters/c2.html", left);
        restore(&mut app, Some("c2"));
        assert!(done(&app), "{:?}", app.ask);
        let files = whole(&dir).1;
        assert_eq!(files["c2.html"], old);
        let aside: Vec<_> = files.iter().filter(|(n, _)| n.ends_with(".bak")).collect();
        assert_eq!(aside.len(), usize::from(!left.is_empty()), "{left}");
        if !left.is_empty() {
            assert!(aside[0].0.starts_with("c2.html.") && aside[0].1 == left);
        }
        // No second chapter appears in the book.
        assert_eq!(order(&dir).len(), 7);
    }
}
#[test]
fn the_whole_book_goes_back() {
    let desk = Desk::new();
    let (mut app, dir) = begin(&desk);
    let rich = "<p>മഴ<sup class=\"footnote-ref\">1</sup> <b>പെയ്തു</b></p><!-- kept --><p class=\"ghost-note\">hidden</p>";
    if Chapter::parse(rich).is_some() {
        put(&dir, "book-salt/chapters/c3.html", rich);
    }
    go(&mut app, "c1");
    save(&mut app);
    let before = whole(&dir);
    let order = r#"["n1","c3","c1","c9"]"#;
    let list = format!(
        r#"{{"title":"Salt and Cedar","chapterOrder":{order},"chapterTitles":{{"n1":"New"}},"chapterKinds":{{"c1":"epilogue"}}}}"#
    );
    put(&dir, "book-salt/book.json", &list);
    put(&dir, "book-salt/chapters/n1.html", "<p>New words.</p>");
    put(&dir, "book-salt/chapters/c3.html", "<p>മഴ</p>");
    let owner = app.book.as_ref().unwrap().owner;
    read(&mut app, owner, "book-salt");
    let changed = whole(&dir);
    restore(&mut app, None);
    assert!(done(&app), "{:?}", app.ask);
    let after = whole(&dir);
    for field in ["chapterOrder", "chapterTitles", "chapterKinds"] {
        assert_eq!(after.0[field], before.0[field], "{field}");
    }
    for (name, text) in &before.1 {
        assert_eq!(&after.1[name], text, "{name}");
    }
    // The new chapter left the list, and its file stays.
    assert_eq!(after.1["n1.html"], "<p>New words.</p>");
    // Undo gives back the exact book, and Redo restores it again.
    app.travel(true);
    let undone = whole(&dir);
    for field in ["chapterOrder", "chapterTitles", "chapterKinds", "title"] {
        assert_eq!(undone.0[field], changed.0[field], "{field}");
    }
    for id in ["n1", "c3", "c1", "c9"] {
        let name = format!("{id}.html");
        assert_eq!(undone.1[&name], changed.1[&name], "{id}");
    }
    app.travel(false);
    let again = whole(&dir);
    assert_eq!(again.0["chapterOrder"], before.0["chapterOrder"]);
    assert!(again.1 == after.1);
}
#[test]
fn undo_gives_back_the_exact_book() {
    let desk = Desk::new();
    let (mut app, dir) = with_changes(&desk);
    let before = whole(&dir);
    restore(&mut app, Some("c1"));
    // One chapter is undone on the page, and saved like typing.
    let _ = app.update(Msg::Undo);
    assert!(app.save_book());
    assert_eq!(whole(&dir), before);
    assert!(all(&app).len() == 2, "undo removes no snapshot");
    let _ = app.update(Msg::Redo);
    assert!(app.save_book());
    assert_eq!(html(&dir, "c1"), OLD);
}
#[test]
fn undo_takes_back_every_chapter_that_got_its_old_words() {
    let desk = Desk::new();
    let (mut app, dir) = begin(&desk);
    save(&mut app);
    let then = whole(&dir);
    for id in ["c1", "c3"] {
        put(&dir, &format!("book-salt/chapters/{id}.html"), "<p>Now</p>");
    }
    let owner = app.book.as_ref().unwrap().owner;
    read(&mut app, owner, "book-salt");
    let now = whole(&dir);
    restore(&mut app, None);
    assert!(whole(&dir).1 == then.1);
    let _ = app.update(Msg::Undo);
    assert!(app.save_book() && whole(&dir).1 == now.1);
    let _ = app.update(Msg::Redo);
    assert!(app.save_book() && whole(&dir).1 == then.1);
}
#[test]
fn only_an_order_that_changed_goes_back() {
    let desk = Desk::new();
    let (mut app, dir) = begin(&desk);
    save(&mut app);
    let before = order(&dir);
    let file = dir.join("book-salt/book.json");
    let mut list: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    let mut moved = before.clone();
    moved.swap(2, 4);
    list["chapterOrder"] = moved.into();
    fs::write(&file, list.to_string()).unwrap();
    look(&mut app);
    let _ = app.update(Msg::Versions(Act::Restore(true)));
    assert!(matches!(app.ask, Some(Ask::Restore { .. })));
    act(&mut app, Act::Sure);
    assert_eq!(order(&dir), before);
}
#[test]
fn a_failed_safety_snapshot_changes_nothing_and_can_be_retried() {
    let desk = Desk::new();
    let (mut app, dir) = with_changes(&desk);
    look(&mut app);
    act(&mut app, Act::Restore(true));
    // The snapshots folder is replaced by a file for a while.
    let (folder, away) = (dir.join("book-salt/snapshots"), dir.join("away"));
    fs::rename(&folder, &away).unwrap();
    fs::write(&folder, "in the way").unwrap();
    let before = whole(&dir);
    act(&mut app, Act::Sure);
    let Some(Ask::Restore { failed, .. }) = &app.ask else {
        panic!("the question is gone");
    };
    let failed = failed.clone().unwrap();
    let says = "The safety snapshot could not be taken. Nothing was changed.";
    assert!(failed.starts_with(says), "{failed}");
    assert!(whole(&dir) == before);
    assert!(app.choices().iter().any(|(label, _)| label == "Retry"));
    assert!(drawn(&app).contains(&failed));
    fs::remove_file(&folder).unwrap();
    fs::rename(&away, &folder).unwrap();
    act(&mut app, Act::Sure);
    assert!(done(&app) && html(&dir, "c1") == OLD);
}
#[test]
fn a_restore_that_cannot_write_puts_everything_back() {
    let desk = Desk::new();
    let (mut app, dir) = with_changes(&desk);
    let before = whole(&dir);
    look(&mut app);
    act(&mut app, Act::Restore(true));
    let list = dir.join("book-salt/book.json");
    let mut rights = fs::metadata(&list).unwrap().permissions();
    rights.set_readonly(true);
    fs::set_permissions(&list, rights.clone()).unwrap();
    act(&mut app, Act::Sure);
    let failed = matches!(&app.ask, Some(Ask::Restore { failed: Some(why), .. }) if why.starts_with("Nothing was changed."));
    #[allow(clippy::permissions_set_readonly_false)]
    rights.set_readonly(false);
    fs::set_permissions(&list, rights).unwrap();
    assert!(failed, "{:?}", app.ask);
    assert!(whole(&dir) == before);
    let _ = app.update(Msg::Stay);
    assert!(app.screen == Screen::Versions && app.ask.is_none());
}
#[test]
fn another_programs_change_is_kept_beside_the_restored_one() {
    let desk = Desk::new();
    let (mut app, dir) = with_changes(&desk);
    look(&mut app);
    act(&mut app, Act::Restore(false));
    put(&dir, "book-salt/chapters/c1.html", "<p>From elsewhere.</p>");
    act(&mut app, Act::Sure);
    assert!(done(&app), "{:?}", app.ask);
    assert_eq!(html(&dir, "c1"), OLD);
    let files = whole(&dir).1;
    assert!(files.values().any(|text| text == "<p>From elsewhere.</p>"));
    assert_eq!(order(&dir).len(), 7);
}
#[test]
fn restored_words_are_not_todays() {
    let desk = Desk::new();
    let (mut app, _) = with_changes(&desk);
    type_in(&mut app, "One two ");
    assert!(app.save_book());
    let today = app.today();
    assert_eq!(today, 2);
    restore(&mut app, None);
    assert_eq!(app.today(), today);
    app.travel(true);
    assert_eq!(app.today(), today);
    app.travel(false);
    assert_eq!(app.today(), today);
}
#[test]
fn notes_summaries_and_darlings_stay() {
    let desk = Desk::new();
    let (mut app, dir) = with_changes(&desk);
    let names = ["notes.html", "notes-c1.html", "darlings.json"];
    for name in names {
        put(&dir, &format!("book-salt/{name}"), "[]");
    }
    let file = dir.join("book-salt/book.json");
    let mut list: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    list["chapterNotes"] = serde_json::json!({ "c1": "Now", "c2": "Kept" });
    fs::write(&file, list.to_string()).unwrap();
    restore(&mut app, None);
    assert!(done(&app), "{:?}", app.ask);
    let after = whole(&dir).0;
    assert_eq!(after["chapterNotes"], list["chapterNotes"]);
    for name in names {
        let file = dir.join("book-salt").join(name);
        assert_eq!(fs::read_to_string(file).unwrap(), "[]");
    }
}
const NOTE: &str = "<p>Ask <i>Appu</i></p>";

#[test]
fn a_restore_loses_no_notes() {
    let desk = Desk::new();
    let (mut app, dir) = with_changes(&desk);
    let book = dir.join("book-salt");
    put(&book, "notes-n1.html", NOTE);
    // It returns with its page, and is not new to the notes.
    put(&book, "notes-c2.html", "<p>Old</p>");
    look(&mut app);
    act(&mut app, Act::Show(0));
    act(&mut app, Act::Restore(true));
    let shown = drawn(&app).join("\n");
    for words in [
        "Its notes go to Darlings: 2 · New",
        "Other notes, Outline summaries and Darlings stay as they are.",
    ] {
        assert!(shown.contains(words), "{words}\n{shown}");
    }
    act(&mut app, Act::Sure);
    assert!(done(&app), "{:?}", app.ask);
    for _ in 0..2 {
        assert!(!order(&dir).contains(&"n1".into()));
        let all = darlings(&book);
        assert_eq!((all.len(), all[0].html()), (1, Some(NOTE)));
        assert_eq!(all[0].label(), "notes for Chapter 2");
        app.travel(true);
        assert_eq!(app.said, None, "Ctrl+Z would undo something else now");
        assert!(order(&dir).contains(&"n1".into()) && darlings(&book).is_empty());
        assert_eq!(
            fs::read_to_string(book.join("notes-n1.html")).unwrap(),
            NOTE
        );
        app.travel(false);
    }
    // Darlings that cannot be saved stop it.
    app.travel(true);
    put(&book, "darlings.json", "[]");
    let before = whole(&dir);
    look(&mut app);
    act(&mut app, Act::Show(0));
    act(&mut app, Act::Restore(true));
    read_only(&book.join("darlings.json"), true);
    act(&mut app, Act::Sure);
    read_only(&book.join("darlings.json"), false);
    let why = "Darlings could not be saved. Nothing was changed.";
    assert!(
        matches!(&app.ask, Some(Ask::Restore { failed: Some(f), .. }) if f == why),
        "{:?}",
        app.ask
    );
    assert_eq!(whole(&dir), before);
    // Notes that cannot be read stop it too.
    fs::write(book.join("notes-n1.html"), b"\xff").unwrap();
    act(&mut app, Act::Sure);
    let why = "Nothing was changed. 2 · New: These notes cannot be read.";
    assert!(
        matches!(&app.ask, Some(Ask::Restore { failed: Some(f), .. }) if f == why),
        "{:?}",
        app.ask
    );
    assert_eq!(whole(&dir), before);
}
#[test]
fn a_restore_stopped_at_any_write_leaves_the_notes_somewhere() {
    for times in [1, usize::MAX] {
        let mut stops = 0;
        loop {
            let desk = Desk::new();
            let (mut app, dir) = with_changes(&desk);
            let book = dir.join("book-salt");
            put(&book, "notes-n1.html", NOTE);
            look(&mut app);
            act(&mut app, Act::Show(0));
            act(&mut app, Act::Restore(true));
            fault::stop_for(stops, times);
            act(&mut app, Act::Sure);
            let stopped = fault::clear();
            let there = order(&dir).contains(&"n1".into());
            let kept = darlings(&book).len();
            assert!(there || kept == 1, "nowhere: {times} {stops}");
            assert!(!there || times > 1 || kept == 0, "twice: {times} {stops}");
            if !stopped {
                assert!(!there);
                break;
            }
            stops += 1;
        }
        assert!(stops >= 12, "{stops}");
    }
}
#[test]
fn a_chapter_that_returns_brings_its_summary() {
    let mut old = version(&[("a", "1"), ("b", "2"), ("c", "3")]);
    old.summaries.insert("b".into(), "Then".into());
    old.kinds.insert("b".into(), "part".into());
    let now = version(&[("a", "1"), ("c", "3")]);
    let one = plan(&now, &old, Some("b"));
    assert_eq!(one.to.order, ["a", "b", "c"]);
    assert_eq!(stored(&one.to.summaries, "b"), "Then");
    let insert = ListEdit::Insert {
        id: "b".into(),
        after: Some("a".into()),
        kind: "part".into(),
        title: String::new(),
    };
    assert_eq!(one.edits[0], insert);
    // Undo takes both away again.
    assert_eq!(one.back.len(), 2);
}
#[test]
fn a_plan_moves_only_what_has_to_move() {
    let old = version(&[("a", "1"), ("b", "2"), ("c", "3"), ("d", "4")]);
    let now = version(&[("x", "9"), ("b", "2"), ("c", "3"), ("d", "4"), ("a", "1")]);
    let all = plan(&now, &old, None);
    let moves = |edits: &[ListEdit]| {
        let moves = edits.iter().filter(|e| matches!(e, ListEdit::Move { .. }));
        moves.count()
    };
    assert_eq!(moves(&all.edits), 1, "{:?}", all.edits);
    assert_eq!((all.leaving.len(), all.files.len()), (1, 0));
    assert!(plan(&old, &old, None).is_empty());
}
#[test]
fn the_question_names_what_changes() {
    let desk = Desk::new();
    let (mut app, _) = with_changes(&desk);
    look(&mut app);
    act(&mut app, Act::Restore(true));
    let shown = drawn(&app).join("\n");
    for words in [
        "Restore the whole book?",
        "Goes back: Chapter 1",
        "Returns to the book: 2 · The Ferry",
        "Leaves the book, because it was added later: 2 · New",
        "Notes, Outline summaries and Darlings stay as they are.",
        "A snapshot of the book as it is now is taken first.",
    ] {
        assert!(shown.contains(words), "{words}\n{shown}");
    }
    let labels: Vec<_> = app.choices().into_iter().map(|(label, _)| label).collect();
    assert_eq!(labels, ["Cancel", "Restore"]);
    assert_eq!(app.focus, Some(0));
    assert_eq!(
        names(vec!["a".into(); 10]),
        "a, a, a, a, a, a, a, a and 2 more"
    );
}
#[test]
fn cancel_changes_nothing() {
    let desk = Desk::new();
    let (mut app, dir) = with_changes(&desk);
    let before = listing(&dir);
    look(&mut app);
    for key in [Named::Enter, Named::Escape] {
        act(&mut app, Act::Restore(false));
        press(&mut app, key);
        assert!(app.ask.is_none() && app.screen == Screen::Versions);
    }
    // The keys go on in the versions.
    press(&mut app, Named::Tab);
    press(&mut app, Named::Escape);
    assert!(done(&app) && listing(&dir) == before);
}
#[test]
fn a_restore_by_keys_alone() {
    let desk = Desk::new();
    let (mut app, dir) = with_changes(&desk);
    look(&mut app);
    press(&mut app, Named::Tab);
    press(&mut app, Named::Tab);
    for key in [Named::Enter, Named::Tab, Named::Enter] {
        press(&mut app, key);
    }
    assert!(done(&app), "{:?}", app.ask);
    assert_eq!(html(&dir, "c1"), OLD);
    let _ = app.update(Msg::Undo);
    assert!(app.editor.chapter().unwrap().html() != OLD);
}
#[test]
fn a_damaged_chapter_stops_the_restore() {
    let desk = Desk::new();
    let (mut app, dir) = with_changes(&desk);
    let odd = "<p>Two <p>open</b> <table><tr>";
    assert!(Chapter::parse(odd).is_none());
    put(&dir, "book-salt/chapters/c1.html", odd);
    let before = whole(&dir);
    restore(&mut app, None);
    let Some(Ask::Restore { failed, .. }) = &app.ask else {
        panic!("restored");
    };
    let failed = failed.clone().unwrap();
    assert!(
        failed.starts_with("Nothing was changed. Chapter 1 holds "),
        "{failed}"
    );
    assert!(whole(&dir) == before);
}
#[test]
fn nothing_is_offered_when_nothing_differs() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk);
    save(&mut app);
    look(&mut app);
    let labels = |app: &App| -> Vec<String> {
        let all = app.version_choices().into_iter();
        all.map(|(label, _)| label).collect()
    };
    assert_eq!(labels(&app), ["Close"]);
    act(&mut app, Act::Restore(true));
    act(&mut app, Act::Restore(false));
    act(&mut app, Act::Sure);
    assert!(app.ask.is_none() && app.screen == Screen::Versions);
    // Nor in a book that is only for reading.
    let desk = Desk::new();
    let (mut app, dir) = with_changes(&desk);
    fs::remove_file(dir.join(import::MARK)).unwrap();
    let owner = app.book.as_ref().unwrap().owner;
    read(&mut app, owner, "book-salt");
    look(&mut app);
    assert_eq!(labels(&app), ["Close"]);
    set_moment(0);
}
#[test]
fn a_chosen_cover_survives_a_restore() {
    let desk = Desk::new();
    let (mut app, dir) = with_changes(&desk);
    crate::own::set_cover(&dir, "book-salt", "book-salt:1").unwrap();
    restore(&mut app, None);
    assert!(done(&app), "{:?}", app.ask);
    assert_eq!(whole(&dir).0["neoflashCover"], "book-salt:1");
}
#[test]
fn a_picture_survives_a_restore() {
    let desk = Desk::new();
    let (mut app, dir) = with_changes(&desk);
    let source = desk.root.path().join("photo.png");
    image::RgbImage::from_pixel(8, 12, image::Rgb([200, 0, 0]))
        .save(&source)
        .unwrap();
    crate::own::set_art(&dir, "book-salt", &source, 7).unwrap();
    restore(&mut app, None);
    assert!(done(&app), "{:?}", app.ask);
    assert_eq!(whole(&dir).0["coverImage"], "cover-7.png");
    assert_eq!(whole(&dir).0["coverMode"], "image");
    assert!(dir.join("book-salt/cover-7.png").exists());
}
