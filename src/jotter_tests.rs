use super::*;
use crate::stickies;
use crate::{
    aside::tests::{caret_of, darlings, file, html, read_only, said, select, set_aside},
    neo::tests::put,
    shelf::tests::{Desk, desk_relaunch, imported, open, press, read, type_in},
    studio::tests::drawn,
};
use keyboard::{
    Key, Modifiers as M,
    key::{Code, Named, Physical},
};
use std::fs;
use text_editor::{Binding::Custom, Motion};

// As NEO writes it. The words are escaped already.
fn mark(words: &str) -> String {
    format!("<span class=\"fn\" data-note=\"{words}\" contenteditable=\"false\">\u{200b}</span>")
}
const FLAG: &str = r#"<span class="ph-mark" data-sid="s1" contenteditable="false">⚑</span>"#;

// The last chapter of the made-up book with these words, and footnotes turned on.
fn begin(desk: &Desk, words: &str) -> (App, PathBuf) {
    let (mut app, id, dir) = imported(desk);
    // No other chapter has one, so that these are counted from 1.
    put(&dir, "book-salt/chapters/c1.html", "<p>One</p>");
    put(&dir, "book-salt/chapters/c3.html", words);
    app.clock = || Now {
        day: 20_000,
        hour: 12,
    };
    app.moment = || 1_798_114_445_678;
    read(&mut app, id, "book-salt");
    let _ = app.update(Msg::OpenChapter("c3".into()));
    app.footnotes = true;
    (app, dir.join("book-salt"))
}
fn at(app: &mut App, line: usize, column: usize) {
    select(app, (line, column), (line, column));
}
fn send(app: &mut App, msg: Msg) {
    let _ = app.update(msg);
}
fn edit(app: &mut App, edit: Edit) {
    send(app, Msg::Edit(Action::Edit(edit)));
}
fn jot(app: &mut App, words: &str) {
    let words = words.to_owned().into();
    send(app, Msg::Jot(Action::Edit(Edit::Paste(words))));
}
fn box_words(app: &App) -> Option<String> {
    app.jotter.as_ref().map(|jotter| jotter.page.text())
}
// Writes a footnote here from beginning to end.
fn write(app: &mut App, words: &str) {
    send(app, Msg::Footnote);
    jot(app, words);
    done(app);
}
fn done(app: &mut App) {
    send(app, Msg::JotDone);
    send(app, Msg::EnterReleased);
}
// The words of the Darlings of this book, the newest first.
fn kept(book: &Path) -> Vec<String> {
    let all = darlings(book);
    all.iter().map(|d| d.text().to_owned()).collect()
}

// For acceptance: tools/check-neo-copy.js --footnotes <library> <book> <folder>
//   NEOFLASH_COPY=<folder>/<book> NEOFLASH_NAMES=<its output> cargo test footnotes_match -- --ignored
#[test]
#[ignore = "needs a copy and the output of tools/check-neo-copy.js"]
fn footnotes_match_what_neo_reads_and_writes() {
    let var = |name| std::env::var_os(name).expect("both variables are set");
    let book = PathBuf::from(var("NEOFLASH_COPY"));
    let printed = std::fs::read_to_string(var("NEOFLASH_NAMES")).unwrap();
    let theirs = printed
        .lines()
        .filter_map(|l| l.strip_prefix("NEO footnote\t"));
    let theirs: Vec<serde_json::Value> = theirs.map(|l| serde_json::from_str(l).unwrap()).collect();
    let meta: serde_json::Value =
        serde_json::from_slice(&std::fs::read(book.join("book.json")).unwrap()).unwrap();
    let (mut ours, mut first) = (Vec::new(), 1);
    for id in meta["chapterOrder"].as_array().unwrap() {
        let id = id.as_str().unwrap();
        let file = book.join(format!("chapters/{id}.html"));
        let html = std::fs::read_to_string(file).unwrap_or_default();
        let chapter = Chapter::parse(&html).unwrap();
        let (_, numbers) = chapter.numbered(first);
        for (place, words) in chapter.notes() {
            let n = numbers.at(place).expect("a number for every footnote");
            ours.push(serde_json::json!({ "chapter": id, "n": n, "words": words }));
            first += 1;
        }
    }
    assert!(theirs.len() > 2);
    assert_eq!(ours, theirs);
}
#[test]
fn the_keys_open_no_new_book() {
    let keys = |modifiers| {
        super::super::binding(text_editor::KeyPress {
            key: Key::Character("n".into()),
            modified_key: Key::Character("N".into()),
            modifiers,
            physical_key: Physical::Code(Code::KeyN),
            text: None,
            status: text_editor::Status::Focused { is_hovered: true },
        })
    };
    let shifted = keys(M::COMMAND | M::SHIFT);
    assert!(matches!(shifted, Some(Custom(Msg::Footnote))));
    assert!(matches!(keys(M::COMMAND), Some(Custom(Msg::New))));

    let desk = Desk::new();
    let (mut app, _) = begin(&desk, "<p>One two.</p>");
    app.footnotes = false;
    type_in(&mut app, "New ");
    let before = html(&app);
    send(&mut app, Msg::Footnote);
    assert!(app.jotter.is_none() && app.dirty && app.screen == Screen::Page);
    assert_eq!((html(&app), said(&app)), (before.clone(), ""));
    app.footnotes = true;
    send(&mut app, Msg::Footnote);
    assert!(app.jotter.is_some() && app.dirty && app.screen == Screen::Page);
    send(&mut app, Msg::JotDone);
    assert_eq!(html(&app), before);

    // A text file has none.
    let desk = Desk::new();
    let mut app = desk.launch();
    app.footnotes = true;
    open(&mut app, &desk.file("page.txt", "Words"));
    type_in(&mut app, "New ");
    send(&mut app, Msg::Footnote);
    assert!(app.jotter.is_none() && app.dirty);
    assert_eq!(app.editor.text(), "New Words");
}
#[test]
fn a_number_opens_with_the_switch_off() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk, &format!("<p>One{} two</p>", mark("A note")));
    app.footnotes = false;
    for column in ["One".len(), "One¹".len()] {
        at(&mut app, 0, column);
        send(&mut app, Msg::Footnote);
        assert_eq!(box_words(&app).as_deref(), Some("A note"));
        send(&mut app, Msg::JotDone);
        assert_eq!(caret_of(&app), (0, "One¹".len()));
    }
    // Looking at one changes nothing.
    assert!(!app.dirty && !app.can_undo());
}
#[test]
fn a_footnote_has_the_form_of_neo() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>One <i>two</i>.</p>");
    at(&mut app, 0, "One two".len());
    write(&mut app, "a & b < c > \"d\"\u{a0}e  ");
    let note = mark("a &amp; b &lt; c &gt; &quot;d&quot;&nbsp;e");
    let whole = format!("<p>One <i>two{note}</i>.</p>");
    assert_eq!(html(&app), whole);
    assert_eq!(app.editor.text(), "One two¹.");
    assert_eq!(caret_of(&app), (0, "One two¹".len()));
    send(&mut app, Msg::Save);
    assert_eq!(file(&book), whole);
}
#[test]
fn a_selection_is_kept_and_the_number_follows_it() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk, "<p>One two</p><p>Three</p>");
    select(&mut app, (1, 2), (0, 3));
    write(&mut app, "Note");
    let whole = format!("<p>One two</p><p>Th{}ree</p>", mark("Note"));
    assert_eq!(html(&app), whole);
    // Nothing is selected after it, so the next words do not take its place.
    assert!(app.editor.content.selection().is_none());
    type_in(&mut app, "x");
    assert_eq!(app.editor.text(), "One two\nTh¹xree");
}
#[test]
fn an_open_note_is_changed_in_place() {
    let odd = "<span lang=en class=\"fn\" data-note='a &amp; b' title=\"x > y\">\u{200b}</span>";
    let desk = Desk::new();
    let (mut app, _) = begin(&desk, &format!("<p>One{odd} two{}</p>", mark("Other")));
    at(&mut app, 0, "One¹".len());
    send(&mut app, Msg::Footnote);
    assert_eq!(box_words(&app).as_deref(), Some("a & b"));
    // The caret stands after the last word.
    jot(&mut app, "!");
    let now = odd.replace("'a &amp; b'", "\"a &amp; b!\"");
    let whole = format!("<p>One{now} two{}</p>", mark("Other"));
    // It is in the chapter at once.
    assert_eq!(html(&app), whole);
    send(&mut app, Msg::JotDone);
    assert_eq!(html(&app), whole);
    // One without words gets the attribute.
    for (tag, now) in [
        (
            "<span class=\"fn\">",
            "<span class=\"fn\" data-note=\"New\">",
        ),
        (
            "<span data-note class=\"fn\">",
            "<span data-note=\"New\" class=\"fn\">",
        ),
    ] {
        let page = format!("<p>a{tag}\u{200b}</span></p>");
        let chapter = Chapter::parse(&page).unwrap();
        let next = chapter.set_note((0, 1), "New").unwrap();
        assert_eq!(next.html(), page.replace(tag, now));
    }
}
#[test]
fn an_empty_note_leaves_nothing() {
    let desk = Desk::new();
    let start = format!("<p>One{} two</p>", mark("Old"));
    let (mut app, book) = begin(&desk, &start);
    // A new one, also with nothing but spaces.
    for words in ["", "  "] {
        at(&mut app, 0, "One¹ two".len());
        send(&mut app, Msg::Footnote);
        assert_eq!(app.editor.text(), "One¹ two²");
        jot(&mut app, words);
        send(&mut app, Msg::JotDone);
        assert_eq!(html(&app), start);
        assert!(!app.dirty && !app.can_undo());
        assert_eq!(caret_of(&app), (0, "One¹ two".len()));
    }
    // An old one that is emptied goes, in one step.
    at(&mut app, 0, "One¹".len());
    send(&mut app, Msg::Footnote);
    send(&mut app, Msg::SelectAll);
    send(&mut app, Msg::Jot(Action::Edit(Edit::Delete)));
    send(&mut app, Msg::JotDone);
    assert_eq!(html(&app), "<p>One two</p>");
    assert_eq!(caret_of(&app), (0, "One".len()));
    assert!(kept(&book).is_empty());
    send(&mut app, Msg::Undo);
    assert!(html(&app) == start && !app.can_undo());
}
#[test]
fn one_undo_takes_a_whole_footnote() {
    let desk = Desk::new();
    let start = format!("<p>One{} two</p>", mark("Old"));
    let (mut app, _) = begin(&desk, &start);
    at(&mut app, 0, "One¹ two".len());
    send(&mut app, Msg::Footnote);
    for words in ["One ", "word ", "more"] {
        jot(&mut app, words);
    }
    send(&mut app, Msg::JotDone);
    let whole = html(&app);
    assert_eq!(app.editor.text(), "One¹ two²");
    send(&mut app, Msg::Undo);
    assert_eq!((html(&app), app.editor.text()), (start, "One¹ two".into()));
    assert!(!app.can_undo());
    send(&mut app, Msg::Redo);
    assert_eq!((html(&app), app.editor.text()), (whole, "One¹ two²".into()));
}
#[test]
fn undo_in_the_box_takes_only_what_was_typed_there() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk, "<p>Two</p>");
    type_in(&mut app, "One ");
    send(&mut app, Msg::Footnote);
    assert!(!app.can_undo());
    jot(&mut app, "Note");
    assert!(app.can_undo());
    for _ in 0..3 {
        send(&mut app, Msg::Undo);
    }
    assert_eq!(box_words(&app).as_deref(), Some(""));
    assert_eq!(html(&app), format!("<p>One {}Two</p>", mark("")));
    send(&mut app, Msg::Redo);
    assert_eq!(html(&app), format!("<p>One {}Two</p>", mark("Note")));
}
#[test]
fn what_is_typed_in_the_box_is_recovered() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>One two</p>");
    at(&mut app, 0, 3);
    send(&mut app, Msg::Footnote);
    jot(&mut app, "മഴ note");
    // The computer stops here.
    app.store.as_ref().unwrap().write(&app.draft()).unwrap();
    let mut app = desk_relaunch(&desk, app);
    let whole = format!("<p>One{} two</p>", mark("മഴ note"));
    assert_eq!((html(&app), app.dirty), (whole.clone(), true));
    assert!(app.jotter.is_none());
    send(&mut app, Msg::Save);
    assert_eq!(file(&book), whole);
}
#[test]
fn a_text_copy_pairs_each_note_with_its_displayed_number() {
    let desk = Desk::new();
    let html = format!("<p>A{} B{}</p>", mark("മഴ"), mark("Rain"));
    let (mut app, _) = begin(&desk, &html);
    let path = desk.settings().join("copy.txt");
    app.file(Msg::SaveAs, |_| Some(path.clone())).unwrap();
    assert_eq!(
        std::fs::read_to_string(path).unwrap(),
        "A¹ B²\n\n¹ മഴ\n\n² Rain"
    );
}

#[test]
fn recovered_text_copy_keeps_the_rich_draft_until_reconnected() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>One <i>two</i></p>");
    at(&mut app, 0, 3);
    send(&mut app, Msg::Footnote);
    jot(&mut app, "മഴ & mist");
    app.store.as_ref().unwrap().write(&app.draft()).unwrap();
    let away = book.with_file_name("away");
    std::fs::rename(&book, &away).unwrap();
    let mut app = desk_relaunch(&desk, app);
    let before = app.draft();
    app.file(Msg::SaveAs, |_| None).unwrap();
    let taken = desk.file("taken.txt", "keep");
    assert!(app.file(Msg::SaveAs, |_| Some(taken.clone())).is_err());
    assert_eq!(std::fs::read_to_string(taken).unwrap(), "keep");
    assert_eq!(app.store.as_ref().unwrap().read().unwrap(), Some(before));
    at(&mut app, 0, "One¹ two".len());
    type_in(&mut app, "!");
    let expected = app.draft();
    let path = desk.settings().join("rescue.txt");
    app.file(Msg::SaveAs, |_| Some(path.clone())).unwrap();
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "One¹ two!\n\n¹ മഴ & mist"
    );
    assert!(app.dirty && app.lost.is_some() && app.doc.path.is_none());
    assert_eq!(
        app.store.as_ref().unwrap().read().unwrap(),
        Some(expected.clone())
    );
    let mut app = desk_relaunch(&desk, app);
    assert_eq!(app.draft(), expected);
    std::fs::rename(&away, &book).unwrap();
    send(&mut app, Msg::Retry);
    send(&mut app, Msg::Save);
    assert!(file(&book).contains("മഴ &amp; mist"));
    assert!(file(&book).contains("<i>two"));
    assert!(app.store.as_ref().unwrap().read().unwrap().is_none());
}

#[test]
fn breaks_and_tabs_in_a_footnote_are_spaces() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk, "<p>One</p>");
    at(&mut app, 0, 3);
    send(&mut app, Msg::Footnote);
    jot(&mut app, "a\r\n\r\n\tb\n");
    jot(&mut app, "c");
    send(&mut app, Msg::Jot(Action::Edit(Edit::Enter)));
    send(&mut app, Msg::Jot(Action::Edit(Edit::Insert('d'))));
    send(&mut app, Msg::JotDone);
    assert_eq!(html(&app), format!("<p>One{}</p>", mark("a b c d")));
}
#[test]
fn a_footnote_goes_only_into_the_story() {
    let page = "<p class=\"ghost\">Gray</p><p class=\"scene-break\">***</p>\
                <p class=\"litrpg\">HP</p><p>One</p>";
    let desk = Desk::new();
    let (mut app, _) = begin(&desk, page);
    for line in 0..3 {
        at(&mut app, line, 1);
        app.said = None;
        send(&mut app, Msg::Footnote);
        assert!(app.jotter.is_none() && html(&app) == page, "line {line}");
        assert_eq!(said(&app), WHERE);
    }
    // Neither do pages of Notes, or the title page.
    send(&mut app, Msg::Notes(notes_page::Act::Open));
    assert!(app.screen == Screen::Notes);
    send(&mut app, Msg::Footnote);
    assert!(app.jotter.is_none() && app.screen == Screen::Notes);
    send(&mut app, Msg::Notes(notes_page::Act::Leave));
    send(&mut app, Msg::TitlePage);
    assert!(app.front.is_some());
    send(&mut app, Msg::Footnote);
    assert!(app.jotter.is_none());
}
#[test]
fn the_box_closes_before_anything_that_leaves_the_page() {
    let desk = Desk::new();
    let click = || Msg::Edit(Action::Click(iced::Point::ORIGIN));
    for (what, msg) in [
        ("click", click()),
        ("chapter", Msg::OpenChapter("c1".into())),
        ("shelf", Msg::Shelf),
        ("options", Msg::Options),
        ("goals", Msg::Goals),
        ("notes", Msg::Notes(notes_page::Act::Open)),
        (
            "escape",
            Msg::Key(Key::Named(Named::Escape), M::empty(), false),
        ),
        (
            "controls",
            Msg::Key(Key::Named(Named::F6), M::empty(), false),
        ),
        ("the keys again", Msg::Footnote),
    ] {
        let desk = Desk::new();
        let (mut app, book) = begin(&desk, "<p>One</p>");
        at(&mut app, 0, 3);
        send(&mut app, Msg::Footnote);
        jot(&mut app, " Note ");
        send(&mut app, msg);
        assert!(app.jotter.is_none(), "{what}");
        if app.screen == Screen::Page && what != "chapter" {
            send(&mut app, Msg::Stay);
            send(&mut app, Msg::Save);
        }
        let whole = format!("<p>One{}</p>", mark("Note"));
        assert_eq!(file(&book), whole, "{what}");
    }
    // It stays while another window is in front, and while the chapter is saved.
    let (mut app, book) = begin(&desk, "<p>One</p>");
    at(&mut app, 0, 3);
    send(&mut app, Msg::Footnote);
    jot(&mut app, "Note");
    for msg in [Msg::Unfocused, Msg::Refocused, Msg::Save] {
        send(&mut app, msg);
        assert_eq!(box_words(&app).as_deref(), Some("Note"));
    }
    assert_eq!(file(&book), format!("<p>One{}</p>", mark("Note")));
}
#[test]
fn page_up_and_down_go_through_the_footnotes() {
    let desk = Desk::new();
    let page = |a: &str, c: &str| format!("<p>a{}b{}</p><p>c{}</p>", mark(a), mark("B"), mark(c));
    let (mut app, _) = begin(&desk, &page("A", "C"));
    at(&mut app, 0, "a¹".len());
    send(&mut app, Msg::Footnote);
    // There is none before the first.
    send(&mut app, Msg::JotTurn(true));
    assert_eq!(box_words(&app).as_deref(), Some("A"));
    jot(&mut app, "1");
    for words in ["B", "C", "C"] {
        send(&mut app, Msg::JotTurn(false));
        assert_eq!(box_words(&app).as_deref(), Some(words));
    }
    jot(&mut app, "3");
    send(&mut app, Msg::JotTurn(true));
    assert_eq!(box_words(&app).as_deref(), Some("B"));
    assert!(drawn(&app).contains(&"Footnote 2".into()));
    // One that is emptied on the way is gone.
    send(&mut app, Msg::SelectAll);
    send(&mut app, Msg::Jot(Action::Edit(Edit::Delete)));
    send(&mut app, Msg::JotTurn(false));
    assert_eq!(box_words(&app).as_deref(), Some("C3"));
    assert!(drawn(&app).contains(&"Footnote 2".into()));
    send(&mut app, Msg::JotDone);
    let two = format!("<p>a{}b</p><p>c{}</p>", mark("A1"), mark("C3"));
    assert_eq!(html(&app), two);
    // Each is a step of its own.
    send(&mut app, Msg::Undo);
    assert_eq!(html(&app), page("A1", "C3"));
    send(&mut app, Msg::Undo);
    assert_eq!(html(&app), page("A1", "C"));
    send(&mut app, Msg::Undo);
    assert_eq!(html(&app), page("A", "C"));
}
#[test]
fn deleted_footnotes_go_to_darlings() {
    let start = format!("<p>a{}b{}c</p>", mark("One &amp; 1"), mark("Two"));
    let one = "Footnote removed. Its words are in Darlings. Ctrl+Z brings it back.";
    let two = "2 footnotes removed. Their words are in Darlings. Ctrl+Z brings them back.";
    let (first, second) = ("a¹".len(), "a¹b".len());
    for (from, to, how, rest, words, message) in [
        (first, first, Edit::Backspace, "ab¹c", &["One & 1"][..], one),
        (second, second, Edit::Delete, "a¹bc", &["Two"], one),
        (
            0,
            second + 2,
            Edit::Backspace,
            "c",
            &["Two", "One & 1"],
            two,
        ),
        (1, second, Edit::Insert('x'), "ax¹c", &["One & 1"], one),
        (
            1,
            second,
            Edit::Paste("x".to_owned().into()),
            "ax¹c",
            &["One & 1"],
            one,
        ),
    ] {
        let desk = Desk::new();
        let (mut app, book) = begin(&desk, &start);
        let what = format!("{how:?} {from} {to}");
        select(&mut app, (0, from), (0, to));
        edit(&mut app, how);
        assert_eq!(
            (app.editor.text(), said(&app)),
            (rest.into(), message),
            "{what}"
        );
        assert_eq!(kept(&book), words, "{what}");
        let after = html(&app);
        // Nothing of it waits to be saved.
        assert!(file(&book) == after && !app.dirty, "{what}");
        // One step brings all of it back, and takes the words out of Darlings.
        send(&mut app, Msg::Undo);
        assert_eq!(
            (html(&app), kept(&book).len()),
            (start.clone(), 0),
            "{what}"
        );
        assert!(!app.can_undo(), "{what}");
        send(&mut app, Msg::Redo);
        assert_eq!(
            (html(&app), kept(&book).len()),
            (after, words.len()),
            "{what}"
        );
    }
}
#[test]
fn a_removed_footnote_is_kept_as_neo_keeps_it() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, &format!("<p>a{}</p>", mark("One &amp; 1")));
    at(&mut app, 0, "a¹".len());
    edit(&mut app, Edit::Backspace);
    let all: serde_json::Value =
        serde_json::from_slice(&std::fs::read(book.join("darlings.json")).unwrap()).unwrap();
    let mut entry = all[0].clone();
    let id = entry.as_object_mut().unwrap().remove("id").unwrap();
    assert!(id.as_str().unwrap().starts_with('d'));
    let expected = serde_json::json!({
        "html": "<p>One &amp; 1</p>",
        "text": "One & 1",
        "chapterId": "c3",
        "chapterLabel": "Footnote",
        "date": "2026-12-24T12:14:05.678Z",
    });
    assert_eq!(entry, expected);
}
#[test]
fn a_footnote_without_words_just_goes() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, &format!("<p>a{}b</p>", mark(" ")));
    at(&mut app, 0, "a¹".len());
    edit(&mut app, Edit::Backspace);
    assert_eq!((html(&app), said(&app)), ("<p>ab</p>".into(), ""));
    assert!(app.dirty && kept(&book).is_empty());
    send(&mut app, Msg::Undo);
    assert_eq!(app.editor.text(), "a¹b");
}
#[test]
fn darlings_that_cannot_be_saved_keep_the_footnote() {
    let desk = Desk::new();
    let start = format!("<p>a{}b</p>", mark("One"));
    let (mut app, book) = begin(&desk, &start);
    let list = book.join("darlings.json");
    std::fs::write(&list, "[]").unwrap();
    read_only(&list, true);
    at(&mut app, 0, "a¹".len());
    edit(&mut app, Edit::Backspace);
    let why = "Darlings could not be saved, so the footnote stayed on your page.";
    assert_eq!(app.refused.as_deref(), Some(why));
    assert_eq!((html(&app), file(&book)), (start.clone(), start));
    assert_eq!(caret_of(&app), (0, "a¹".len()));
    assert!(!app.can_undo());
    read_only(&list, false);
    edit(&mut app, Edit::Backspace);
    assert!(app.refused.is_none());
    assert_eq!(
        (app.editor.text(), kept(&book)),
        ("ab".into(), vec!["One".into()])
    );
}
#[test]
fn a_chapter_that_cannot_be_saved_keeps_the_footnote() {
    let desk = Desk::new();
    let start = format!("<p>a{}b</p>", mark("One"));
    let (mut app, book) = begin(&desk, &start);
    at(&mut app, 0, "a¹b".len());
    type_in(&mut app, "c");
    let page = book.join("chapters/c3.html");
    read_only(&page, true);
    at(&mut app, 0, "a¹".len());
    edit(&mut app, Edit::Backspace);
    let why = "The chapter could not be saved, so the footnote stayed on your page.";
    assert_eq!(app.refused.as_deref(), Some(why));
    assert_eq!((app.editor.text(), file(&book)), ("a¹bc".into(), start));
    assert!(app.dirty && kept(&book).is_empty());
    read_only(&page, false);
    edit(&mut app, Edit::Backspace);
    assert_eq!(
        (file(&book), kept(&book)),
        ("<p>abc</p>".into(), vec!["One".into()])
    );
}
#[test]
fn keys_for_the_story_do_nothing_in_the_box() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>One two</p>");
    select(&mut app, (0, 0), (0, 3));
    send(&mut app, Msg::Footnote);
    jot(&mut app, "Note");
    let before = html(&app);
    for msg in [Msg::Style(Style::Bold), Msg::Darling(darlings::Act::Move)] {
        send(&mut app, msg);
        assert_eq!(
            (html(&app), box_words(&app).as_deref()),
            (before.clone(), Some("Note"))
        );
    }
    assert!(kept(&book).is_empty());
}
#[test]
fn a_flag_goes_with_the_footnotes_beside_it_and_comes_back() {
    let desk = Desk::new();
    let start = format!("<p>a{}{FLAG}b</p>", mark("One"));
    let (mut app, book) = begin(&desk, &start);
    send(&mut app, Msg::Edit(Action::SelectAll));
    edit(&mut app, Edit::Delete);
    assert_eq!(
        (html(&app), kept(&book)),
        ("<p><br></p>".into(), vec!["One".into()])
    );
    send(&mut app, Msg::Undo);
    assert_eq!(html(&app), start);
}
#[test]
fn a_passage_takes_its_footnotes_along() {
    let desk = Desk::new();
    let start = format!("<p>a{}b c</p>", mark("One"));
    let (mut app, book) = begin(&desk, &start);
    select(&mut app, (0, 0), (0, "a¹b".len()));
    set_aside(&mut app);
    assert_eq!(
        (html(&app), kept(&book)),
        ("<p> c</p>".into(), vec!["ab".into()])
    );
    send(&mut app, Msg::Undo);
    assert_eq!(html(&app), start);
}
#[test]
fn cut_words_leave_no_footnote_behind() {
    let desk = Desk::new();
    let start = format!("<p>a{}b c</p>", mark("One"));
    let (mut app, book) = begin(&desk, &start);
    select(&mut app, (0, 0), (0, "a¹b".len()));
    send(&mut app, Msg::Cut);
    assert_eq!((html(&app), kept(&book)), ("<p> c</p>".into(), vec![]));
    send(&mut app, Msg::Pasted(Some("ab".into())));
    assert_eq!(html(&app), start);
    send(&mut app, Msg::Undo);
    send(&mut app, Msg::Undo);
    assert_eq!((html(&app), kept(&book).len()), (start, 0));
}

#[test]
fn plain_paste_skips_notes_without_consuming_the_internal_copy() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk, &format!("<p>a{}</p>", mark("private")));
    select(&mut app, (0, 0), (0, "a¹".len()));
    send(&mut app, Msg::Copy);
    at(&mut app, 0, "a¹".len());
    let key = crate::binding(text_editor::KeyPress {
        key: Key::Character("v".into()),
        modified_key: Key::Character("V".into()),
        modifiers: M::COMMAND | M::SHIFT,
        physical_key: Physical::Code(Code::KeyV),
        text: None,
        status: text_editor::Status::Focused { is_hovered: true },
    });
    assert!(matches!(key, Some(Custom(Msg::PastePlain))));
    let request = app.choose("Paste as plain te&xt", || false);
    assert!(request.units() > app.settle().units());
    send(&mut app, Msg::PlainText(Some("a".into())));
    assert_eq!(app.editor.text(), "a¹a");
    for n in 2..=3 {
        send(&mut app, Msg::Pasted(Some("a".into())));
        assert_eq!(app.editor.chapter().unwrap().notes().len(), n);
    }
}
#[test]
fn stale_clipboard_cannot_restore_private_notes() {
    for replacement in [
        Msg::Pasted(Some("different".into())),
        Msg::Pasted(None),
        Msg::Unfocused,
    ] {
        let desk = Desk::new();
        let (mut app, _) = begin(&desk, &format!("<p>a{}</p>", mark("private")));
        select(&mut app, (0, 0), (0, "a¹".len()));
        send(&mut app, Msg::Copy);
        at(&mut app, 0, "a¹".len());
        send(&mut app, replacement);
        send(&mut app, Msg::Pasted(Some("a".into())));
        assert_eq!(app.editor.chapter().unwrap().notes().len(), 1);
    }
}
#[test]
fn copied_styles_and_footnotes_paste_into_a_line() {
    let desk = Desk::new();
    let note = mark("One");
    let (mut app, _) = begin(
        &desk,
        &format!("<p><b>The</b>{note} <i>scale</i></p><p>ab</p>"),
    );
    select(&mut app, (0, 0), (0, "The¹ scale".len()));
    send(&mut app, Msg::Copy);
    assert_eq!(app.carried.as_ref().unwrap().words, "The scale");
    at(&mut app, 1, 1);
    // Copy with no selection leaves the previous clipboard intact.
    send(&mut app, Msg::Copy);
    send(&mut app, Msg::Pasted(Some("The scale".into())));
    assert!(html(&app).ends_with(&format!("<p>a<b>The</b>{note} <i>scale</i>b</p>")));
}

#[test]
fn a_cut_passage_between_books_is_not_new_today() {
    let desk = &Desk::new();
    let words = "word ".repeat(50);
    let note = mark("Source");
    let (mut app, _) = begin(desk, &format!("<p>{words}{note}</p>"));
    send(&mut app, Msg::Edit(Action::SelectAll));
    send(&mut app, Msg::Cut);
    let saved = app.carried.clone().unwrap();
    let (mut app, _) = begin(&Desk::new(), "<p>Other </p>");
    app.carried = Some(saved);
    at(&mut app, 0, 6);
    send(&mut app, Msg::Pasted(Some(words.clone())));
    assert_eq!(app.today(), 0);
    assert_eq!(html(&app), format!("<p>Other {words}{note}</p>"));
}

#[test]
fn multiline_paste_joins_both_ends_and_newer_words_win() {
    let desk = Desk::new();
    let (mut app, _) = begin(
        &desk,
        "<p><b>one</b></p><p>two</p><p><i>three</i></p><p>ab</p>",
    );
    select(&mut app, (0, 0), (2, 5));
    send(&mut app, Msg::Copy);
    at(&mut app, 3, 1);
    send(&mut app, Msg::Pasted(Some("one\r\ntwo\r\nthree".into())));
    assert!(html(&app).ends_with("<p>a<b>one</b></p><p>two</p><p><i>three</i>b</p>"));
    send(&mut app, Msg::Undo);
    at(&mut app, 3, 1);
    send(&mut app, Msg::Pasted(Some("new".into())));
    assert!(html(&app).ends_with("<p>anewb</p>"));
}

#[test]
fn plain_fallback_keeps_the_footnote_in_darlings() {
    let desk = Desk::new();
    let note = mark("Keep this");
    let section = "<p class=\"scene-break\">***</p>";
    let (mut app, book) = begin(&desk, &format!("<p>a</p><p>b{note}</p>{section}"));
    select(&mut app, (0, 1), (1, "b¹".len()));
    send(&mut app, Msg::Copy);
    at(&mut app, 2, 3);
    send(&mut app, Msg::Pasted(Some("\nb".into())));
    assert!(html(&app).ends_with(&format!("{section}<p>b</p>")));
    assert_eq!(kept(&book), vec!["Keep this"]);
    send(&mut app, Msg::Undo);
    assert!(kept(&book).is_empty());
    assert!(html(&app).ends_with(section));
}

#[test]
fn rich_paste_does_not_take_the_section_break_after_the_selection() {
    let desk = Desk::new();
    let section = "<p class=\"scene-break\" data-sec-brk=\"s1\">***</p>";
    let (mut app, _) = begin(&desk, &format!("<p><b>x</b></p><p>before</p>{section}"));
    select(&mut app, (0, 0), (1, 0));
    send(&mut app, Msg::Copy);
    select(&mut app, (1, 0), (2, 0));
    send(&mut app, Msg::Pasted(Some("x\n".into())));
    assert_eq!(
        html(&app),
        format!("<p><b>x</b></p><p><b>x</b></p>{section}")
    );
}

#[test]
fn a_rich_paste_keeps_the_note_it_replaces() {
    let desk = Desk::new();
    let incoming = mark("Incoming");
    let original = mark("Original");
    let (mut app, book) = begin(&desk, &format!("<p>one{incoming}</p><p>two{original}</p>"));
    select(&mut app, (0, 0), (0, "one¹".len()));
    send(&mut app, Msg::Copy);
    select(&mut app, (1, 0), (1, "two²".len()));
    send(&mut app, Msg::Pasted(Some("one".into())));
    assert_eq!(
        html(&app),
        format!("<p>one{incoming}</p><p>one{incoming}</p>")
    );
    assert_eq!(kept(&book), vec!["Original"]);
    send(&mut app, Msg::Undo);
    assert_eq!(
        html(&app),
        format!("<p>one{incoming}</p><p>two{original}</p>")
    );
    assert!(kept(&book).is_empty());
}

#[test]
fn pasting_a_cut_sentence_twice_counts_the_second_copy() {
    let desk = Desk::new();
    let (mut app, _) = begin(
        &desk,
        &format!("<p>one two{}</p><p>three</p>", mark("Note")),
    );
    select(&mut app, (0, 0), (0, "one two¹".len()));
    send(&mut app, Msg::Cut);
    send(&mut app, Msg::Pasted(Some("one two".into())));
    assert_eq!(app.today(), 0);
    at(&mut app, 0, 0);
    send(&mut app, Msg::Pasted(Some("one two ".into())));
    assert_eq!(app.today(), 2);
    at(&mut app, 0, 0);
    send(&mut app, Msg::Pasted(Some("one two".into())));
    assert_eq!(app.today(), 3);
}

#[test]
fn cut_renumbers_the_remaining_notes_on_the_page() {
    let desk = Desk::new();
    let (mut app, _) = begin(
        &desk,
        &format!("<p>{}</p>", format!("a{} ", mark("Note")).repeat(10)),
    );
    select(&mut app, (0, 0), (0, "a¹ ".len()));
    send(&mut app, Msg::Cut);
    assert!(app.editor.text().starts_with("a¹ "));
    assert!(app.editor.text().ends_with("a⁹ "));
}
#[test]
fn a_footnote_is_not_counted_today() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk, "<p>One two</p>");
    at(&mut app, 0, 7);
    type_in(&mut app, " three");
    let before = (app.words(), app.today());
    assert_eq!(before.1, 1);
    let note = "word ".repeat(40);
    write(&mut app, &note);
    assert_eq!((app.words(), app.today()), before);
    edit(&mut app, Edit::Backspace);
    assert_eq!(app.editor.text(), "One two three");
    assert_eq!((app.words(), app.today()), before);
    for msg in [Msg::Undo, Msg::Undo, Msg::Redo, Msg::Redo] {
        send(&mut app, msg);
        assert_eq!((app.words(), app.today()), before);
    }
    // Words that go or come together with one are counted as ever.
    send(&mut app, Msg::Undo);
    select(&mut app, (0, "One two".len()), (0, "One two three¹".len()));
    type_in(&mut app, " and four");
    assert_eq!(app.editor.text(), "One two and four");
    assert_eq!((app.words(), app.today()), (before.0 + 1, before.1 + 1));
    send(&mut app, Msg::Undo);
    assert_eq!((app.words(), app.today()), before);
}
#[test]
fn old_words_pasted_over_a_footnote_are_not_new() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, &format!("<p>One two three{}</p>", mark("Note")));
    select(&mut app, (0, 3), (0, "One two".len()));
    send(&mut app, Msg::Cut);
    let end = "One three".len();
    select(&mut app, (0, end), (0, end + "¹".len()));
    send(&mut app, Msg::Pasted(Some(" two".into())));
    assert_eq!(app.editor.text(), "One three two");
    assert_eq!(app.today(), 0);
    assert_eq!(kept(&book), ["Note"]);
}
// A sprint gets back what a passage took from it. A footnote took nothing.
#[test]
fn a_footnote_gives_a_sprint_nothing_back() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, &format!("<p>{}</p>", mark("Note")));
    send(&mut app, Msg::Goals);
    send(&mut app, Msg::Typed(2, "50".into()));
    send(&mut app, Msg::SprintStart);
    assert!(app.sprint().is_some());
    at(&mut app, 0, 0);
    type_in(&mut app, "One two three");
    select(&mut app, (0, 3), (0, "One two three¹".len()));
    edit(&mut app, Edit::Delete);
    let all = darlings(&book);
    assert_eq!(all.len(), 1);
    assert_eq!(app.history.sprint_of(all[0].id()), None);
}
#[test]
fn enter_ends_a_composition_first() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk, "<p>One</p>");
    at(&mut app, 0, 3);
    send(&mut app, Msg::Footnote);
    send(&mut app, Msg::Composing(true));
    send(&mut app, Msg::JotDone);
    press(&mut app, Named::Escape);
    assert!(app.jotter.is_some());
    send(&mut app, Msg::Composing(false));
    jot(&mut app, "മഴ");
    send(&mut app, Msg::JotDone);
    assert!(app.jotter.is_none());
    // The key that closed the box is still down, and adds no line to the page.
    edit(&mut app, Edit::Enter);
    let whole = format!("<p>One{}</p>", mark("മഴ"));
    assert_eq!(html(&app), whole);
    send(&mut app, Msg::EnterReleased);
    edit(&mut app, Edit::Enter);
    assert_eq!(html(&app), format!("{whole}<p><br></p>"));
}
#[test]
fn the_box_says_which_footnote_it_is() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk, &format!("<p>a{}b</p>", mark("One")));
    assert!(!drawn(&app).contains(&"Enter to go back".into()));
    send(&mut app, Msg::Edit(Action::Move(Motion::DocumentEnd)));
    send(&mut app, Msg::Footnote);
    let shown = drawn(&app);
    assert!(shown.contains(&"Footnote 2".into()), "{shown:?}");
    assert!(shown.contains(&"Enter to go back".into()), "{shown:?}");
    let key = |key, focused| {
        let status = if focused {
            text_editor::Status::Focused { is_hovered: false }
        } else {
            text_editor::Status::Active
        };
        binding(text_editor::KeyPress {
            key: Key::Named(key),
            modified_key: Key::Named(key),
            modifiers: M::empty(),
            physical_key: Physical::Code(Code::Enter),
            text: None,
            status,
        })
    };
    let is = |found, wanted: fn(&Msg) -> bool| matches!(found, Some(Custom(m)) if wanted(&m));
    let done: fn(&Msg) -> bool = |m| matches!(m, Msg::JotDone);
    assert!(is(key(Named::Enter, true), done) && is(key(Named::Escape, true), done));
    assert!(is(key(Named::PageUp, true), |m| matches!(
        m,
        Msg::JotTurn(true)
    )));
    assert!(is(key(Named::PageDown, true), |m| matches!(
        m,
        Msg::JotTurn(false)
    )));
    // The others do in the box what they do on the page.
    let left = key(Named::ArrowLeft, true);
    assert!(
        matches!(left, Some(text_editor::Binding::Move(Motion::Left))),
        "{left:?}"
    );
    // Keys that are for the page are not for the box.
    assert!(key(Named::Enter, false).is_none());
}
#[test]
fn edit_lists_footnote_only_where_one_can_go() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk, "<p>One</p>");
    let listed = |app: &App| {
        let all = app.items(menu::Menu::Edit);
        let mut names = all.iter().map(|item| item.label.replace('&', ""));
        names.any(|name| name == "Footnote")
    };
    assert!(listed(&app));
    send(&mut app, Msg::Footnote);
    assert!(!listed(&app));
    send(&mut app, Msg::JotDone);
    app.footnotes = false;
    assert!(!listed(&app));
    app.footnotes = true;
    send(&mut app, Msg::Notes(notes_page::Act::Open));
    assert!(!listed(&app));
}
// A sticky note with these words, from beginning to end.
fn flagged(app: &mut App, words: &str) {
    send(app, Msg::Sticky);
    jot(app, words);
    done(app);
}
fn notes(book: &Path) -> Vec<(String, String)> {
    let all = stickies::list(book).unwrap();
    let kept = |s: &stickies::Sticky| (s.chapter().unwrap_or_default().into(), s.text().into());
    all.iter().map(kept).collect()
}
fn flag_id(html: &str) -> String {
    let after = html.split_once("data-sid=\"").expect("a flag").1;
    after.split_once('"').unwrap().0.into()
}
fn flag(id: &str) -> String {
    format!("<span class=\"ph-mark\" data-sid=\"{id}\" contenteditable=\"false\">⚑</span>")
}

#[test]
fn the_keys_cut_nothing() {
    let shifted = super::super::binding(text_editor::KeyPress {
        key: Key::Character("x".into()),
        modified_key: Key::Character("X".into()),
        modifiers: M::COMMAND | M::SHIFT,
        physical_key: Physical::Code(Code::KeyX),
        text: None,
        status: text_editor::Status::Focused { is_hovered: true },
    });
    assert!(matches!(shifted, Some(Custom(Msg::Sticky))));
    let desk = Desk::new();
    let (mut app, _) = begin(&desk, "<p>One two</p>");
    select(&mut app, (0, 0), (0, 3));
    send(&mut app, Msg::Sticky);
    assert_eq!(app.editor.text(), "One⚑  two");
}
#[test]
fn a_flag_has_the_form_of_neo() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>One two</p>");
    at(&mut app, 0, 4);
    flagged(&mut app, "Tide");
    let id = flag_id(&html(&app));
    assert!(id.starts_with("s-"), "{id}");
    assert_eq!(html(&app), format!("<p>One {} two</p>", flag(&id)));
    assert_eq!(file(&book), html(&app));
    // Just past the flag and its space.
    assert_eq!(caret_of(&app), (0, "One ⚑ ".len()));
    assert!(box_words(&app).is_none());
}
#[test]
fn the_note_is_saved_beside_the_book() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>One two</p>");
    at(&mut app, 0, 3);
    send(&mut app, Msg::Sticky);
    assert!(drawn(&app).contains(&"Sticky note".to_string()));
    jot(&mut app, "Check the tide");
    send(&mut app, Msg::Jot(Action::Edit(Edit::Enter)));
    jot(&mut app, "കടൽ");
    done(&mut app);
    let words = "Check the tide\nകടൽ".to_string();
    assert_eq!(notes(&book), [("c3".to_string(), words)]);
    assert!(!app.dirty);
    // Beside the flag the same keys open it again, and new words replace the old.
    at(&mut app, 0, "One⚑".len());
    send(&mut app, Msg::Sticky);
    assert_eq!(box_words(&app).unwrap(), "Check the tide\nകടൽ");
    jot(&mut app, "! ");
    done(&mut app);
    assert_eq!(notes(&book).len(), 1);
    assert_eq!(file(&book).matches("ph-mark").count(), 1);
}
#[test]
fn one_undo_takes_flag_and_note() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>One two</p>");
    at(&mut app, 0, 3);
    flagged(&mut app, "Tide");
    let with = html(&app);
    send(&mut app, Msg::Undo);
    assert_eq!(html(&app), "<p>One two</p>");
    assert_eq!(file(&book), "<p>One two</p>");
    assert!(notes(&book).is_empty());
    send(&mut app, Msg::Redo);
    assert_eq!(html(&app), with);
    assert_eq!(notes(&book), [("c3".to_string(), "Tide".to_string())]);
    // Words changed since are not lost by going back and forth.
    at(&mut app, 0, "One⚑".len());
    flagged(&mut app, "High ");
    let after = notes(&book);
    send(&mut app, Msg::Undo);
    send(&mut app, Msg::Redo);
    assert_eq!(notes(&book), after);
}
#[test]
fn backspace_on_a_flag_drops_its_note() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>One two</p>");
    at(&mut app, 0, 4);
    flagged(&mut app, "Tide");
    // The space after it first, then the flag.
    edit(&mut app, Edit::Backspace);
    assert_eq!(notes(&book).len(), 1);
    edit(&mut app, Edit::Backspace);
    assert_eq!(html(&app), "<p>One two</p>");
    assert!(notes(&book).is_empty());
    assert_eq!(said(&app), "Sticky note removed. Ctrl+Z brings it back.");
    send(&mut app, Msg::Undo);
    assert_eq!(notes(&book), [("c3".to_string(), "Tide".to_string())]);
    assert!(html(&app).contains("ph-mark"));
}
#[test]
fn delete_over_a_selection_drops_its_note() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>One two</p>");
    at(&mut app, 0, 3);
    flagged(&mut app, "Tide");
    select(&mut app, (0, 0), (0, "One⚑ ".len()));
    edit(&mut app, Edit::Delete);
    // The second space stays.
    assert_eq!(html(&app), "<p> two</p>");
    assert!(notes(&book).is_empty());
}
#[test]
fn a_cut_flag_keeps_its_note() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>One two</p>");
    at(&mut app, 0, 3);
    flagged(&mut app, "Tide");
    select(&mut app, (0, 0), (0, "One⚑ ".len()));
    send(&mut app, Msg::Cut);
    assert!(!html(&app).contains("ph-mark"));
    assert_eq!(notes(&book).len(), 1);
    // Pasting brings the flag back to its note.
    let words = app.carried.as_ref().unwrap().words.clone();
    send(&mut app, Msg::Pasted(Some(words)));
    assert!(html(&app).contains("ph-mark"));
    assert_eq!(notes(&book).len(), 1);
}
#[test]
fn a_flag_without_a_note_gets_one_when_its_box_closes() {
    let desk = Desk::new();
    let start = "<p>a<span class=\"ph-mark\" data-sid=\"s1\">⚑</span> b</p>";
    let (mut app, book) = begin(&desk, start);
    at(&mut app, 0, "a⚑".len());
    send(&mut app, Msg::Sticky);
    done(&mut app);
    assert_eq!(notes(&book), [("c3".to_string(), String::new())]);
}
#[test]
fn a_note_is_recovered() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>One two</p>");
    at(&mut app, 0, 3);
    send(&mut app, Msg::Sticky);
    jot(&mut app, "മഴ soon");
    assert!(app.dirty);
    // The computer stops here.
    app.store.as_ref().unwrap().write(&app.draft()).unwrap();
    let mut app = desk_relaunch(&desk, app);
    assert_eq!(box_words(&app).unwrap(), "മഴ soon");
    assert!(app.dirty);
    // Windows says how large the screen's dots are, as the window opens.
    send(&mut app, Msg::Scaled(1.5));
    assert_eq!(box_words(&app).unwrap(), "മഴ soon");
    // The caret is after the words, ready to go on.
    jot(&mut app, "!");
    send(&mut app, Msg::Save);
    assert_eq!(notes(&book), [("c3".to_string(), "മഴ soon!".to_string())]);
    assert!(!app.dirty);
    assert!(file(&book).contains("ph-mark"));
}
#[test]
fn a_list_that_cannot_be_saved_says_so() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>One two</p>");
    put(&book, "stickies.json", "{");
    at(&mut app, 0, 3);
    send(&mut app, Msg::Sticky);
    jot(&mut app, "Tide");
    done(&mut app);
    assert_eq!(box_words(&app).unwrap(), "Tide", "the box stays open");
    let why = app.failed.clone().unwrap();
    assert_eq!(why, "Sticky notes cannot be read.");
    // Going elsewhere does not throw the words away.
    send(&mut app, Msg::OpenChapter("c1".into()));
    assert_eq!(app.on_page(), Some("c3"));
    fs::remove_file(book.join("stickies.json")).unwrap();
    send(&mut app, Msg::Save);
    assert_eq!(notes(&book), [("c3".to_string(), "Tide".to_string())]);
    assert!(app.failed.is_none() && !app.dirty);
    done(&mut app);
    assert!(box_words(&app).is_none());
}
#[test]
fn a_flag_taken_from_between_two_spaces_leaves_one() {
    for (before, after) in [
        (format!("<p>a {} b</p>", flag("s1")), "<p>a b</p>"),
        (format!("<p>a {}&nbsp;b</p>", flag("s1")), "<p>a b</p>"),
        (format!("<p>a{}b</p>", flag("s1")), "<p>ab</p>"),
    ] {
        let chapter = Chapter::parse(&before).unwrap();
        let (at, _) = chapter.marks().remove(0);
        assert_eq!(chapter.without_flag(at).unwrap().html(), after, "{before}");
    }
}
#[test]
fn the_keys_open_a_note_from_past_its_space_and_shift_enter_adds_a_line() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>One two</p>");
    at(&mut app, 0, 3);
    flagged(&mut app, "Tide");
    at(&mut app, 0, "One⚑ ".len());
    send(&mut app, Msg::Sticky);
    assert_eq!(box_words(&app).unwrap(), "Tide");
    let enter = |modifiers| text_editor::KeyPress {
        key: Key::Named(Named::Enter),
        modified_key: Key::Named(Named::Enter),
        physical_key: Physical::Code(Code::Enter),
        modifiers,
        text: None,
        status: text_editor::Status::Focused { is_hovered: false },
    };
    assert!(matches!(
        super::binding(enter(M::SHIFT)),
        Some(text_editor::Binding::Enter)
    ));
    assert!(matches!(
        super::binding(enter(M::empty())),
        Some(Custom(Msg::JotDone))
    ));
    // A sticky note has no next one to turn to.
    send(&mut app, Msg::JotTurn(false));
    assert_eq!(box_words(&app).unwrap(), "Tide");
    // The box has its own way back.
    jot(&mut app, "!");
    send(&mut app, Msg::Undo);
    assert_eq!(box_words(&app).unwrap(), "Tide");
    send(&mut app, Msg::Redo);
    done(&mut app);
    assert_eq!(notes(&book)[0].1, "Tide!");
}
#[test]
fn two_flags_taken_at_once_come_back_together() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>One two</p>");
    at(&mut app, 0, 3);
    flagged(&mut app, "First");
    at(&mut app, 0, "One⚑ two".len());
    flagged(&mut app, "Second");
    let marked = html(&app);
    send(&mut app, Msg::Edit(Action::SelectAll));
    edit(&mut app, Edit::Delete);
    assert!(notes(&book).is_empty());
    assert_eq!(
        said(&app),
        "2 sticky notes removed. Ctrl+Z brings them back."
    );
    send(&mut app, Msg::Undo);
    assert_eq!((html(&app), notes(&book).len()), (marked, 2));
}
#[test]
fn an_unreadable_list_is_left_alone() {
    let desk = Desk::new();
    let flag = "<p>a<span class=\"ph-mark\" data-sid=\"s1\">⚑</span> b</p>";
    let (mut app, book) = begin(&desk, flag);
    put(&book, "stickies.json", "{");
    at(&mut app, 0, "a⚑".len());
    send(&mut app, Msg::Sticky);
    assert!(box_words(&app).is_none());
    assert_eq!(said(&app), "Sticky notes cannot be read.");
    edit(&mut app, Edit::Backspace);
    assert!(!html(&app).contains("ph-mark"));
    assert_eq!(fs::read_to_string(book.join("stickies.json")).unwrap(), "{");
}
#[test]
fn a_flag_taken_while_the_list_is_locked_keeps_its_note() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>One two</p>");
    at(&mut app, 0, 3);
    flagged(&mut app, "Tide");
    let list = book.join("stickies.json");
    read_only(&list, true);
    at(&mut app, 0, "One⚑".len());
    edit(&mut app, Edit::Backspace);
    assert!(app.refused.is_some(), "it says why");
    read_only(&list, false);
    assert_eq!(notes(&book).len(), 1);
}
#[test]
fn a_note_is_recovered_though_the_list_cannot_be_read() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>One two</p>");
    at(&mut app, 0, 3);
    send(&mut app, Msg::Sticky);
    jot(&mut app, "Tide");
    app.store.as_ref().unwrap().write(&app.draft()).unwrap();
    put(&book, "stickies.json", "{");
    let app = desk_relaunch(&desk, app);
    assert_eq!(box_words(&app).unwrap(), "Tide");
    assert!(app.dirty);
}
#[test]
fn a_flag_goes_only_into_the_story() {
    let desk = Desk::new();
    let start = "<p>One</p><p class=\"ghost\">A hint</p>";
    let (mut app, _) = begin(&desk, start);
    at(&mut app, 1, 2);
    send(&mut app, Msg::Sticky);
    assert_eq!((html(&app), box_words(&app)), (start.into(), None));
    assert_eq!(
        said(&app),
        "A sticky note goes into the story. Click into a line of it first."
    );
    // A text file has none.
    let desk = Desk::new();
    let mut app = desk.launch();
    open(&mut app, &desk.file("page.txt", "Words"));
    send(&mut app, Msg::Sticky);
    assert_eq!((app.editor.text(), box_words(&app)), ("Words".into(), None));
}
#[test]
fn a_note_waits_for_a_book_that_cannot_be_found() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>One two</p>");
    at(&mut app, 0, 3);
    send(&mut app, Msg::Sticky);
    jot(&mut app, "Tide");
    app.store.as_ref().unwrap().write(&app.draft()).unwrap();
    let away = book.with_extension("away");
    fs::rename(&book, &away).unwrap();
    let mut app = desk_relaunch(&desk, app);
    assert_eq!(box_words(&app).unwrap(), "Tide");
    // Nothing is written, and the words stay in the box.
    done(&mut app);
    assert_eq!(box_words(&app).unwrap(), "Tide");
    assert!(!book.exists());
    fs::rename(&away, &book).unwrap();
    // The button on the status bar, with the box still open.
    send(&mut app, Msg::Retry);
    assert_eq!(box_words(&app).unwrap(), "Tide");
    done(&mut app);
    assert_eq!(notes(&book), [("c3".to_string(), "Tide".to_string())]);
}
#[test]
fn enter_in_a_footnote_box_stays_on_one_line() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk, "<p>One two</p>");
    at(&mut app, 0, 3);
    send(&mut app, Msg::Footnote);
    jot(&mut app, "A");
    send(&mut app, Msg::Jot(Action::Edit(Edit::Enter)));
    jot(&mut app, "B");
    assert_eq!(box_words(&app).unwrap(), "A B");
}
#[test]
fn a_footnote_is_one_line_and_a_late_keystroke_goes_nowhere() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk, "<p>Word</p>");
    at(&mut app, 0, 4);
    send(&mut app, Msg::Footnote);
    jot(&mut app, "one\ntwo");
    send(&mut app, Msg::Jot(Action::Edit(Edit::Enter)));
    jot(&mut app, "three");
    assert_eq!(box_words(&app).as_deref(), Some("one two three"));
    done(&mut app);
    let before = app.editor.text();
    jot(&mut app, "late");
    assert_eq!((app.editor.text(), box_words(&app)), (before, None));
}
#[test]
fn a_flag_that_cannot_be_saved_keeps_its_note() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>Word</p>");
    at(&mut app, 0, 4);
    send(&mut app, Msg::Sticky);
    jot(&mut app, "Keep");
    send(&mut app, Msg::Redo);
    assert_eq!(box_words(&app).as_deref(), Some("Keep"));
    done(&mut app);
    let page = book.join("chapters/c3.html");
    crate::aside::tests::read_only(&page, true);
    edit(&mut app, Edit::Backspace);
    edit(&mut app, Edit::Backspace);
    crate::aside::tests::read_only(&page, false);
    assert_eq!(notes(&book).len(), 1);
}
#[test]
fn a_damaged_note_list_does_not_hold_a_flag_on_the_page() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>Word</p>");
    at(&mut app, 0, 4);
    flagged(&mut app, "Keep");
    fs::write(book.join("stickies.json"), "{").unwrap();
    // The space after the flag, and then the flag.
    edit(&mut app, Edit::Backspace);
    edit(&mut app, Edit::Backspace);
    assert_eq!(app.editor.text(), "Word");
    assert_eq!(fs::read_to_string(book.join("stickies.json")).unwrap(), "{");
}
// Cuts the word and its flag from the chapter that `begin` made.
fn cut_flag(app: &mut App, words: &str) {
    at(app, 0, 3);
    flagged(app, words);
    select(app, (0, 0), (0, "One⚑ ".len()));
    send(app, Msg::Cut);
}
fn paste(app: &mut App) {
    let words = app.carried.as_ref().unwrap().words.clone();
    send(app, Msg::Pasted(Some(words)));
}
#[test]
fn a_flag_pasted_into_another_chapter_takes_its_note_along() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>One two</p>");
    cut_flag(&mut app, "Tide");
    send(&mut app, Msg::OpenChapter("c1".into()));
    paste(&mut app);
    send(&mut app, Msg::Save);
    assert_eq!(notes(&book), [("c1".to_string(), "Tide".to_string())]);
}
#[test]
fn a_flag_pasted_twice_gets_a_note_of_its_own() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>One two</p>");
    cut_flag(&mut app, "Tide");
    paste(&mut app);
    paste(&mut app);
    let ids = app.editor.chapter().unwrap().flags();
    assert!(ids.len() == 2 && ids[0] != ids[1], "{ids:?}");
    let two = ("c3".to_string(), "Tide".to_string());
    assert_eq!(notes(&book), [two.clone(), two.clone()]);
    // Undo takes the copy and its note, and redo brings them back.
    send(&mut app, Msg::Undo);
    assert_eq!(notes(&book), std::slice::from_ref(&two));
    send(&mut app, Msg::Redo);
    assert_eq!(notes(&book), [two.clone(), two.clone()]);
    // The same into a chapter other than the one that has the flag.
    send(&mut app, Msg::OpenChapter("c1".into()));
    paste(&mut app);
    let other = app.editor.chapter().unwrap().flags();
    assert!(other.len() == 1 && !ids.contains(&other[0]), "{other:?}");
    assert_eq!(notes(&book)[2], ("c1".to_string(), "Tide".to_string()));
}
#[test]
fn a_pasted_flag_without_a_note_gets_an_empty_one() {
    let desk = Desk::new();
    let (mut app, book) = begin(&desk, "<p>One two</p>");
    cut_flag(&mut app, "Tide");
    fs::write(book.join("stickies.json"), "[]").unwrap();
    paste(&mut app);
    assert_eq!(notes(&book), [("c3".to_string(), String::new())]);
    send(&mut app, Msg::Undo);
    assert!(notes(&book).is_empty());
}
