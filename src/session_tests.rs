use super::*;
use crate::{
    App, Ask, Msg, Screen,
    neo::tests::{listing, put},
    shelf::tests::{Desk, desk_relaunch, imported, labels, open, read, type_in},
};
use iced::widget::text_editor::{Action, Motion};
use std::fs;

fn text(path: &str, line: usize, column: usize) -> Spot {
    Spot::Text {
        path: path.into(),
        line,
        column,
    }
}
fn caret(app: &App) -> (usize, usize) {
    let at = app.editor.content.cursor().position;
    (at.line, at.column)
}
fn act(app: &mut App, action: Action) {
    let _ = app.update(Msg::Edit(action));
}
fn go(app: &mut App, id: &str) {
    let _ = app.update(Msg::OpenChapter(id.into()));
}
fn current(app: &App) -> &str {
    &app.book.as_ref().unwrap().current
}
fn leave(desk: &Desk, mut app: App) -> App {
    let _ = app.update(Msg::Close);
    desk_relaunch(desk, app)
}

#[test]
fn places_are_kept_newest_first_and_a_damaged_file_is_empty() {
    let dir = tempfile::tempdir().unwrap();
    assert!(read_places(dir.path()).is_empty());
    let book = |folder: &str, id: &str| Spot::Chapter {
        copy: "C:/copies/മഴ\tbooks".into(),
        folder: folder.into(),
        id: id.into(),
        line: 1,
        column: 2,
    };
    for spot in [text("one.txt", 0, 0), book("a", "c1"), book("b", "c1")] {
        keep(dir.path(), spot).unwrap();
    }
    keep(dir.path(), book("a", "c2")).unwrap();
    keep(dir.path(), text("one.txt", 3, 4)).unwrap();
    assert_eq!(
        read_places(dir.path()),
        [text("one.txt", 3, 4), book("a", "c2"), book("b", "c1")]
    );
    for n in 0..120 {
        keep(dir.path(), text(&format!("{n}.txt"), 0, 0)).unwrap();
    }
    assert_eq!(read_places(dir.path()).len(), 100);
    for damaged in ["", "NFP1\nT\t1\n", "NFP1\nT\tx\t0\ta\n", "other"] {
        fs::write(dir.path().join(FILE), damaged).unwrap();
        assert!(read_places(dir.path()).is_empty(), "{damaged:?}");
    }
}
#[test]
fn a_column_moves_back_to_a_whole_letter() {
    let words = "ab\nക്ഷ x";
    assert_eq!(nearest(words, 0, 1), (0, 1));
    // A line that is gone means the end of the text.
    assert_eq!(nearest(words, 9, 0), (1, 11));
    assert_eq!(nearest(words, 0, 9), (0, 2));
    // Inside the conjunct, and inside a byte of a letter.
    assert_eq!(nearest(words, 1, 4), (1, 0));
    assert_eq!(nearest(words, 1, 1), (1, 0));
    assert_eq!(nearest(words, 1, 9), (1, 9));
    assert_eq!(nearest("", 2, 2), (0, 0));
}
#[test]
fn the_last_place_is_kept_outside_the_library() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "c1");
    act(&mut app, Action::Move(Motion::DocumentStart));
    type_in(&mut app, "Long ");
    let _ = app.update(Msg::Save);
    let saved = listing(&dir);
    let original = listing(&desk.root.path().join("NEO Library"));
    let app = leave(&desk, app);
    assert!(listing(&dir) == saved);
    assert!(listing(&desk.root.path().join("NEO Library")) == original);
    assert_eq!(current(&app), "c1");
    fs::write(desk.settings().join(FILE), "damaged").unwrap();
    let app = desk_relaunch(&desk, app);
    assert!(app.screen == Screen::Shelf && app.ask.is_none() && app.shelf_problem.is_none());
}
#[test]
fn losing_focus_keeps_the_place() {
    let desk = Desk::new();
    let path = desk.file("one.txt", "words");
    let mut app = desk.launch();
    open(&mut app, &path);
    act(&mut app, Action::Move(Motion::End));
    let _ = app.update(Msg::Unfocused);
    assert_eq!(
        read_places(&desk.settings()),
        [text(path.to_str().unwrap(), 0, 5)]
    );
}
#[test]
fn recovery_then_last_place_then_bookshelf() {
    let desk = Desk::new();
    let app = desk.launch();
    assert!(app.screen == Screen::Shelf);
    // A text file opens again at its caret.
    let path = desk.file("one.txt", "first\nsecond line");
    let mut app = app;
    open(&mut app, &path);
    act(&mut app, Action::Move(Motion::DocumentEnd));
    let mut app = leave(&desk, app);
    assert!(app.screen == Screen::Page && !app.dirty);
    assert_eq!(
        (app.editor.text(), caret(&app)),
        ("first\nsecond line".into(), (1, 11))
    );
    // Even after closing from the Bookshelf.
    let _ = app.update(Msg::Shelf);
    let mut app = leave(&desk, app);
    assert!(app.screen == Screen::Page && caret(&app) == (1, 11));
    // A draft that was never saved comes first.
    let _ = app.update(Msg::New);
    type_in(&mut app, "draft");
    let app = leave(&desk, app);
    assert!(app.screen == Screen::Page && app.dirty);
    assert_eq!(app.editor.text(), "draft");
}
#[test]
fn a_chapter_opens_again_at_its_caret() {
    let desk = Desk::new();
    let (mut app, id, _) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "c3");
    act(&mut app, Action::Move(Motion::DocumentEnd));
    let app = leave(&desk, app);
    assert!(app.screen == Screen::Page && app.writing());
    assert_eq!((current(&app), caret(&app)), ("c3", (0, 5)));
}
#[test]
fn a_stale_place_moves_to_the_nearest_safe_one() {
    let desk = Desk::new();
    let path = desk.file("one.txt", "one\ntwo\nthree");
    let mut app = desk.launch();
    open(&mut app, &path);
    act(&mut app, Action::Move(Motion::DocumentEnd));
    let _ = app.update(Msg::Close);
    drop(app);
    fs::write(&path, "ക്ഷ").unwrap();
    let app = desk.launch();
    assert!(app.screen == Screen::Page && !app.dirty);
    assert_eq!(caret(&app), (0, 9));
    assert_eq!(fs::read_to_string(&path).unwrap(), "ക്ഷ");
    drop(app);
    // A chapter that is gone gives the book's own start.
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    go(&mut app, "c3");
    let _ = app.update(Msg::Close);
    drop(app);
    put(
        &dir,
        "book-salt/book.json",
        r#"{"chapterOrder":["c9","c1"]}"#,
    );
    let app = desk.launch();
    assert!(app.screen == Screen::Page);
    assert_eq!(current(&app), "c9");
}
#[test]
fn a_missing_last_book_is_never_created() {
    let desk = Desk::new();
    let path = desk.file("one.txt", "words");
    let mut app = desk.launch();
    open(&mut app, &path);
    let _ = app.update(Msg::Close);
    drop(app);
    fs::rename(&path, desk.root.path().join("moved.txt")).unwrap();
    let mut app = desk.launch();
    assert!(app.screen == Screen::Shelf && matches!(app.ask, Some(Ask::Missing(..))));
    assert!(labels(&app).contains(&"Locate…".into()) && !path.exists());
    let _ = app.update(Msg::Stay);
    drop(app);

    // A moved copy asks too, and no folder is made where it was.
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    read(&mut app, id, "book-salt");
    let _ = app.update(Msg::Close);
    drop(app);
    let moved = desk.root.path().join("moved");
    fs::rename(&dir, &moved).unwrap();
    let mut app = desk.launch();
    assert!(app.screen == Screen::Shelf && matches!(app.ask, Some(Ask::Missing(..))));
    assert!(!dir.exists());
    // A book taken off the Bookshelf is not reopened.
    let _ = app.update(Msg::Remove(id));
    let app = desk_relaunch(&desk, app);
    assert!(app.screen == Screen::Shelf && app.ask.is_none());
}
#[test]
fn each_book_returns_to_its_own_place() {
    let desk = Desk::new();
    let one = desk.file("one.txt", "alpha beta");
    let (mut app, id, _) = imported(&desk);
    open(&mut app, &one);
    act(&mut app, Action::Move(Motion::End));
    let _ = app.update(Msg::Shelf);
    read(&mut app, id, "book-salt");
    go(&mut app, "c3");
    act(&mut app, Action::Move(Motion::DocumentEnd));
    let mut app = leave(&desk, app);
    assert_eq!(current(&app), "c3");
    let _ = app.update(Msg::Shelf);
    let text = app.library.books().next().unwrap().0;
    let _ = app.update(Msg::OpenBook(text));
    assert_eq!(caret(&app), (0, 10));
    let mut app = desk_relaunch(&desk, app);
    let _ = app.update(Msg::Shelf);
    read(&mut app, id, "book-salt");
    assert_eq!((current(&app), caret(&app)), ("c3", (0, 5)));
}
// The steps the page widget takes: lay out, then give the fonts while drawing.
// Returns how far down the page the caret is painted, over the next frames.
fn painted_caret(app: &App, size: (f32, f32), frames: usize) -> Vec<f32> {
    use iced::advanced::{
        graphics::text as graphics,
        text::{
            Editor as _, Highlighter as _, Wrapping,
            editor::{Cursor, Selection},
        },
    };
    graphics::font_system()
        .write()
        .unwrap()
        .load_font(std::borrow::Cow::Borrowed(include_bytes!(
            "../assets/Rachana-Regular.ttf"
        )));
    let look = typography::Look {
        english: app.font,
        size: app.size,
        indic: app.indic,
        indic_size: app.indic_size,
        styles: app.editor.styles.clone(),
        page: 0,
    };
    let mut page = typography::Page::new(&look);
    let font = iced::Font::with_name(app.font);
    let mut editor = graphics::Editor::with_text(&app.editor.text());
    let at = app.editor.content.cursor().position;
    let position = iced::advanced::text::editor::Position {
        line: at.line,
        column: at.column,
    };
    editor.move_to(Cursor {
        position,
        selection: None,
    });
    let mut seen = Vec::new();
    for frame in 0..=frames {
        editor.update(
            iced::Size::new(size.0, size.1),
            font,
            iced::Pixels(f32::from(app.size)),
            typography::line_height(app.size, app.indic_size),
            Wrapping::default(),
            &mut page,
        );
        editor.highlight(font, &mut page, |face| {
            typography::format(face, &iced::Theme::Light)
        });
        // What the app does once a new page has been drawn.
        if frame == 0 {
            let cursor = editor.cursor();
            nudge(cursor, |cursor| editor.move_to(cursor));
            continue;
        }
        let Selection::Caret(caret) = editor.selection() else {
            panic!("expected a caret")
        };
        seen.push(caret.y);
    }
    seen
}
fn returned(words: &str, sizes: Option<(u16, u16)>) -> App {
    let desk = Desk::new();
    let path = desk.file("long.txt", words);
    let mut app = desk.launch();
    open(&mut app, &path);
    if let Some((english, indic)) = sizes {
        let _ = app.update(Msg::Size(english));
        let _ = app.update(Msg::IndicSize(indic));
    }
    act(&mut app, Action::Move(Motion::DocumentStart));
    for _ in 0..250 {
        act(&mut app, Action::Move(Motion::Down));
    }
    app.move_caret(250, 0);
    let app = leave(&desk, app);
    assert_eq!(caret(&app), (250, 0));
    app
}
#[test]
fn the_returned_caret_is_on_screen() {
    let (width, height) = (440.0, 200.0);
    let english = "The boat waited.\n".repeat(300);
    let malayalam = "കേരളത്തിലെ മഴക്കാലത്ത് പുഴകൾ നിറഞ്ഞൊഴുകുന്നത് കാണാം, ക്ഷമയോടെ.\n".repeat(300);
    for (words, sizes) in [(english, None), (malayalam, Some((16, 36)))] {
        let app = returned(&words, sizes);
        let line = f32::from(app.size.max(app.indic_size)) * 1.65;
        for y in painted_caret(&app, (width, height), 3) {
            assert!(
                y >= -0.5 && y + line <= height + 0.5,
                "caret at {y} of {height}, sizes {sizes:?}"
            );
        }
    }
}
#[test]
fn a_new_page_shows_its_caret_once_it_is_drawn() {
    let mut app = returned(&"line\n".repeat(300), None);
    assert!(app.reveal > 0);
    let before = caret(&app);
    while app.reveal > 0 {
        let _ = app.update(Msg::Reveal);
    }
    assert_eq!(caret(&app), before);
}

#[test]
fn a_place_of_an_unknown_kind_empties_the_file() {
    let desk = Desk::new();
    let dir = desk.settings();
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(FILE), format!("{HEADER}\nX\t1\t2\tnowhere\n")).unwrap();
    assert!(read_places(&dir).is_empty());
}
#[test]
fn a_place_is_found_again_beside_a_wide_number() {
    const NOTE: &str = "<span class=\"fn\" data-note=\"n\">\u{200b}</span>";
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    let eleven = format!("<p>{}</p>", format!("a{NOTE}").repeat(11));
    put(&dir, "book-salt/chapters/c9.html", &eleven);
    let html = format!("<p>One{NOTE} two</p>");
    put(&dir, "book-salt/chapters/c1.html", &html);
    read(&mut app, id, "book-salt");
    let copy = app.book.as_ref().unwrap().dir.clone();
    let _ = app.update(Msg::Close);
    drop(app);
    // As 0.16.0 wrote it: before the w, with a mark of three bytes.
    let place = Spot::Chapter {
        copy,
        folder: "book-salt".into(),
        id: "c1".into(),
        line: 0,
        column: "One† t".len(),
    };
    keep(&desk.settings(), place.clone()).unwrap();
    let app = desk.launch();
    assert_eq!(app.editor.text(), "One¹² two");
    assert_eq!(caret(&app), (0, "One¹² t".len()));
    // And it is kept in the same way.
    drop(leave(&desk, app));
    assert_eq!(read_places(&desk.settings())[0], place);
}
