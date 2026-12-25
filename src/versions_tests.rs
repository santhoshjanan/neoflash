use super::*;
use crate::{
    neo::tests::{listing, put},
    shelf::tests::{Desk, imported, open, read, set_up, type_in},
};
use iced::widget::text_editor::{Action, Edit};
use snapshots::Taken;
use std::{cell::Cell, fs};

thread_local! {
    static AT: Cell<i64> = const { Cell::new(NOON) };
}
const NOON: i64 = 1_798_114_445_678;
const HOUR: i64 = 3_600_000;

pub fn set_moment(at: i64) {
    AT.set(at);
}
// The second book of the made-up library at its first chapter, at a set time.
pub fn begin(desk: &Desk) -> (App, PathBuf) {
    set_moment(NOON);
    let (mut app, id, dir) = imported(desk);
    app.moment = || AT.get();
    read(&mut app, id, "book-salt");
    go(&mut app, "c1");
    (app, dir)
}
pub fn go(app: &mut App, id: &str) {
    let _ = app.update(Msg::OpenChapter(id.into()));
}
fn act(app: &mut App, action: Action) {
    let _ = app.update(Msg::Edit(action));
}
pub fn save(app: &mut App) {
    let _ = app.update(Msg::Save);
}
fn all(app: &App) -> Vec<Snapshot> {
    app.book.as_ref().unwrap().book.snapshots().unwrap()
}
fn kinds(app: &App) -> Vec<Kind> {
    all(app).iter().map(|s| s.kind.unwrap()).collect()
}
fn text(app: &App, at: usize, id: &str) -> String {
    let open = app.book.as_ref().unwrap();
    open.book.earlier(&all(app), at).unwrap().texts[id].clone()
}
fn said(app: &App) -> &str {
    app.said.as_deref().unwrap_or_default()
}
fn time(at: i64) -> String {
    clock::time(clock::local(at))
}
fn next_midnight(from: i64) -> i64 {
    let day = clock::local(from).0;
    let mut at = from - from % 60_000;
    while clock::local(at).0 == day {
        at += 60_000;
    }
    at
}

#[test]
fn ctrl_s_saves_then_takes_a_snapshot() {
    let desk = Desk::new();
    let (mut app, dir) = begin(&desk);
    save(&mut app);
    // Nothing was typed, yet the writer asked for one, and it is the first.
    let first = format!("Snapshot taken, {}: the whole book.", time(NOON));
    assert_eq!((kinds(&app), said(&app)), (vec![Kind::Kept], &first[..]));
    type_in(&mut app, "മഴ ");
    set_moment(NOON + HOUR);
    save(&mut app);
    let next = format!("Snapshot taken, {}: 1 chapter changed.", time(NOON + HOUR));
    assert!(!app.dirty && said(&app) == next);
    let file = fs::read_to_string(dir.join("book-salt/chapters/c1.html")).unwrap();
    assert!(file.contains("മഴ ") && text(&app, 1, "c1") == file);
    assert!(!text(&app, 0, "c1").contains("മഴ"));
    // The words show it for a while, and then the counter is back.
    assert_eq!(app.counter(), next);
    app.instant = || Instant::now() + Duration::from_secs(7);
    let _ = app.update(Msg::Unsaid);
    assert!(app.counter().ends_with("today"));
}
#[test]
fn ctrl_s_without_a_change_says_so() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk);
    save(&mut app);
    save(&mut app);
    assert_eq!(kinds(&app), [Kind::Kept]);
    assert_eq!(
        said(&app),
        "Saved. Nothing has changed since your last snapshot."
    );
}
#[test]
fn ctrl_s_with_a_failed_save_takes_none() {
    let desk = Desk::new();
    let (mut app, dir) = begin(&desk);
    save(&mut app);
    type_in(&mut app, "More ");
    let file = dir.join("book-salt/chapters/c1.html");
    let mut rights = fs::metadata(&file).unwrap().permissions();
    rights.set_readonly(true);
    fs::set_permissions(&file, rights.clone()).unwrap();
    app.said = None;
    save(&mut app);
    #[allow(clippy::permissions_set_readonly_false)]
    rights.set_readonly(false);
    fs::set_permissions(&file, rights).unwrap();
    assert!(app.dirty && app.page_status().starts_with("Not saved"));
    assert!(all(&app).len() == 1 && app.said.is_none());
}
#[test]
fn a_failed_snapshot_is_said_and_the_words_are_saved() {
    let desk = Desk::new();
    let (mut app, dir) = begin(&desk);
    // Another chapter cannot be read, so the book cannot be kept whole.
    put(&dir, "book-salt/chapters/c3.html", [255, 254]);
    type_in(&mut app, "More ");
    save(&mut app);
    assert!(!app.dirty && all(&app).is_empty());
    assert_eq!(said(&app), "Saved. The snapshot could not be taken.");
    let file = fs::read_to_string(dir.join("book-salt/chapters/c1.html")).unwrap();
    assert!(file.contains("More "));
}
#[test]
fn the_first_change_of_a_day_keeps_how_the_day_began() {
    let desk = Desk::new();
    let (mut app, dir) = begin(&desk);
    let before = fs::read_to_string(dir.join("book-salt/chapters/c1.html")).unwrap();
    // Opening and reading write nothing.
    let untouched = listing(&dir);
    go(&mut app, "c3");
    go(&mut app, "c1");
    assert!(listing(&dir) == untouched);
    type_in(&mut app, "First ");
    assert!(app.save_book());
    assert_eq!(kinds(&app), [Kind::Day]);
    assert_eq!(text(&app, 0, "c1"), before);
    assert!(app.said.is_none());
    // The next changes of that day take no other.
    type_in(&mut app, "Second ");
    assert!(app.save_book() && all(&app).len() == 1);
    // Neither do they after one that the writer took.
    set_moment(next_midnight(NOON) + HOUR);
    save(&mut app);
    type_in(&mut app, "Third ");
    assert!(app.save_book());
    assert_eq!(kinds(&app), [Kind::Day, Kind::Kept]);
}
#[test]
fn midnight_begins_a_new_day() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk);
    let midnight = next_midnight(NOON);
    for (at, words, many) in [
        (midnight - 60_000, "a ", 1),
        (midnight - 1, "b ", 1),
        (midnight, "c ", 2),
        (midnight + HOUR, "d ", 2),
    ] {
        set_moment(at);
        type_in(&mut app, words);
        assert!(app.save_book());
        assert_eq!(all(&app).len(), many, "{words}");
    }
    // The new day began with all that was written on the one before.
    assert!(text(&app, 1, "c1").contains("a b "));
}
#[test]
fn arranging_titles_and_the_title_page_begin_a_day_too() {
    for way in ["title", "remove", "front"] {
        let desk = Desk::new();
        let (mut app, dir) = begin(&desk);
        match way {
            "title" => {
                let _ = app.update(Msg::TitleEdit);
                let _ = app.update(Msg::Title("Rain".into()));
                let _ = app.update(Msg::TitleDone);
            }
            "remove" => {
                let _ = app.update(Msg::RemoveEntry("p2".into()));
            }
            _ => {
                let _ = app.update(Msg::TitlePage);
                let _ = app.update(Msg::Typed(0, "Rain".into()));
                app.flush();
            }
        }
        let open = app.book.as_ref().unwrap();
        let was = open.book.earlier(&all(&app), 0).unwrap();
        assert_eq!(kinds(&app), [Kind::Day], "{way}");
        assert!(was.order.len() == 6 && was.titles.get("c1").is_none());
        let list = fs::read_to_string(dir.join("book-salt/book.json")).unwrap();
        assert!(list.contains("Rain") || !list.contains("\"p2\","), "{way}");
    }
}
#[test]
fn a_day_that_could_not_be_kept_is_tried_again() {
    let desk = Desk::new();
    let (mut app, dir) = begin(&desk);
    put(&dir, "book-salt/chapters/c3.html", [255, 254]);
    type_in(&mut app, "a ");
    assert!(app.save_book() && all(&app).is_empty() && app.said.is_none());
    put(&dir, "book-salt/chapters/c3.html", "<p>Last.</p>");
    type_in(&mut app, "b ");
    assert!(app.save_book() && kinds(&app) == [Kind::Day]);
}
#[test]
fn a_new_book_begins_without_a_snapshot() {
    let desk = Desk::new();
    let mut app = set_up(&desk);
    let _ = app.update(Msg::New);
    let _ = app.update(Msg::Story);
    act(&mut app, Action::Edit(Edit::Insert('a')));
    assert!(app.save_book() && all(&app).is_empty());
}
#[test]
fn ctrl_s_on_the_title_page_keeps_the_new_name() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk);
    let _ = app.update(Msg::TitlePage);
    let _ = app.update(Msg::Typed(0, "Rain".into()));
    save(&mut app);
    assert_eq!(kinds(&app), [Kind::Day, Kind::Kept]);
    assert!(app.front.is_some() && said(&app).ends_with("no chapters changed."));
}
#[test]
fn a_text_file_only_saves() {
    let desk = Desk::new();
    let mut app = desk.launch();
    let file = desk.file("one.txt", "One");
    open(&mut app, &file);
    type_in(&mut app, "More ");
    save(&mut app);
    assert!(!app.dirty && app.said.is_none());
    assert!(!desk.root.path().join("snapshots").exists());
}
// How long Ctrl+S and the first save of a day take in a long novel.
// Run with --ignored --nocapture in a release build.
#[test]
#[ignore = "a measurement"]
fn a_long_novel_is_kept_quickly() {
    let desk = Desk::new();
    let (mut app, dir) = begin(&desk);
    let book = dir.join("book-salt");
    let line = "The ferry left at six and nobody waved from the quay. ".repeat(8);
    let page: String = (0..20).map(|n| format!("<p>{n} {line}</p>")).collect();
    let ids: Vec<_> = (0..60).map(|n| format!("n{n}")).collect();
    for id in &ids {
        put(&book, &format!("chapters/{id}.html"), &page);
    }
    let list = serde_json::json!({"title": "Long", "chapterOrder": ids});
    put(&book, "book.json", list.to_string());
    let owner = app.book.as_ref().unwrap().owner;
    for days in [0, 400, 1500] {
        for day in all(&app).len()..days {
            let (hour, minute) = (day / 60, day % 60);
            let name = format!("snapshots/20200101T{hour:02}{minute:02}00Z-d-1-9-a");
            put(&book, &format!("{name}/n1.html"), "<p>x</p>");
            put(
                &book,
                &format!("{name}/snapshot.json"),
                r#"{"chapterOrder":["n1"]}"#,
            );
        }
        app.book = None;
        read(&mut app, owner, "book-salt");
        println!("{} words, {days} snapshots", app.words());
        set_moment(AT.get() + 48 * HOUR);
        for what in ["first save of a day", "later save"] {
            type_in(&mut app, "more ");
            let start = Instant::now();
            assert!(app.save_book());
            println!("  {what}: {:?}", start.elapsed());
        }
        for what in ["Ctrl+S", "Ctrl+S, no change"] {
            let start = Instant::now();
            save(&mut app);
            println!("  {what}: {:?} {}", start.elapsed(), said(&app));
        }
        let open = app.book.as_ref().unwrap();
        assert!(!matches!(
            open.book.snapshot(Kind::Kept, AT.get()),
            Err(_) | Ok(Taken::New(_))
        ));
    }
}
