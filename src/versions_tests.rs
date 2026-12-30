use super::*;
use crate::{
    neo::tests::{listing, put},
    shelf::tests::{Desk, imported, open, read, set_up, type_in},
    studio::tests::drawn,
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
pub fn all(app: &App) -> Vec<Snapshot> {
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
pub fn press(app: &mut App, key: Named) {
    let _ = app.update(Msg::Key(Key::Named(key), Modifiers::empty(), false));
    let _ = app.update(Msg::Released);
}
fn past(app: &App) -> &Past {
    app.past.as_ref().unwrap()
}
pub fn look(app: &mut App) {
    let _ = app.update(Msg::Versions(Act::Open));
}
fn marked(app: &App) -> Vec<String> {
    let lines = past(app).lines.iter();
    let words = lines.flat_map(|l| l.gone.iter().map(|range| l.text[range.clone()].to_owned()));
    words.collect()
}
// A book with a chapter that changed, one that left and one that is new.
pub fn with_changes(desk: &Desk) -> (App, PathBuf) {
    let (mut app, dir) = begin(desk);
    put(
        &dir,
        "book-salt/chapters/c1.html",
        "<p>The ferry left at six.</p><p>Meera turned the <i>blue</i> envelope over.</p><p>മഴ പെയ്തു</p>",
    );
    go(&mut app, "c3");
    go(&mut app, "c1");
    save(&mut app);
    set_moment(next_midnight(NOON) + HOUR);
    let now = "<p>The ferry left at six.</p><p>Meera turned the envelope over twice.</p>";
    put(&dir, "book-salt/chapters/c1.html", now);
    let list = r#"{"title":"Salt and Cedar","chapterOrder":["c9","p1","c1","n1","p2","c3"],
        "chapterTitles":{"n1":"New"},"chapterKinds":{"c9":"prologue","p1":"part","p2":"part"}}"#;
    put(&dir, "book-salt/book.json", list);
    put(&dir, "book-salt/chapters/n1.html", "<p>New words.</p>");
    let owner = app.book.as_ref().unwrap().owner;
    read(&mut app, owner, "book-salt");
    go(&mut app, "c1");
    (app, dir)
}

// The expected values come from running NEO's own wordsGone.
#[test]
fn gone_words_are_those_neo_marks() {
    let old = [
        "The ferry left at six.",
        "Meera turned the blue envelope over.",
        "Gone line here.",
        "",
    ];
    let now = [
        "The  ferry left at six.",
        "Meera turned the envelope over twice.",
    ];
    let wanted = [
        Gone::Nothing,
        Gone::Words(vec![3, 5]),
        Gone::All,
        Gone::Nothing,
    ];
    assert_eq!(gone(&old, &now), wanted);
    assert_eq!(gone(&["a"], &[]), [Gone::All]);
    // Words side by side are marked as one.
    let line = "മഴ  പെയ്തു and stopped";
    let marks = places(line, &Gone::Words(vec![0, 1, 3]));
    let marks: Vec<_> = marks.into_iter().map(|range| &line[range]).collect();
    assert_eq!(marks, ["മഴ  പെയ്തു", "stopped"]);
}
#[test]
fn times_are_said_as_the_writer_reads_them() {
    let midnight = next_midnight(NOON);
    let noon = midnight + 12 * HOUR;
    assert_eq!(when(midnight, noon), "today at 12:00 AM");
    assert_eq!(when(noon, noon), "today at 12:00 PM");
    assert_eq!(when(midnight - 60_000, noon), "yesterday at 11:59 PM");
    assert_eq!(row_time(midnight, noon), ("Today", "12:00 AM".into()));
    assert_eq!(
        row_time(midnight - 1, noon),
        ("Yesterday", "11:59 PM".into())
    );
    // Months apart, so summer time began or ended between them.
    for back in [2, 40, 170, 400] {
        let at = midnight - back * 24 * HOUR;
        let (day, hour, minute) = clock::local(at);
        let (year, _, number) = clock::date(day);
        let said = when(at, noon);
        assert!(said.ends_with(&format!(" at {}", clock::time((day, hour, minute)))));
        assert!(said.contains(&format!(" {number}")), "{said}");
        let this_year = year == clock::date(clock::local(noon).0).0;
        assert_eq!(said.contains(&year.to_string()), !this_year, "{said}");
        assert_eq!(row_time(at, noon).0, "Earlier");
    }
}
#[test]
fn the_list_is_grouped_and_newest_first() {
    let desk = Desk::new();
    let (mut app, _) = with_changes(&desk);
    type_in(&mut app, "More ");
    assert!(app.save_book());
    save(&mut app);
    look(&mut app);
    assert!(app.screen == Screen::Versions && past(&app).at == 2);
    let rows: Vec<_> = (0..3).map(|at| past(&app).about(at)).collect();
    assert_eq!(rows[0], ("Taken by you", "The whole book".into()));
    assert_eq!(rows[1], ("Start of the day", "2 chapters changed".into()));
    assert_eq!(rows[2], ("Taken by you", "1 chapter changed".into()));
    let shown = drawn(&app);
    let at = |words: &str| shown.iter().position(|line| line == words);
    assert!(at("Today").unwrap() < at("Yesterday").unwrap(), "{shown:?}");
    assert!(at("Earlier").is_none());
    // Up from the newest does nothing, and Down goes back in time.
    press(&mut app, Named::ArrowUp);
    assert_eq!(past(&app).at, 2);
    press(&mut app, Named::ArrowDown);
    press(&mut app, Named::ArrowDown);
    press(&mut app, Named::ArrowDown);
    assert_eq!(past(&app).at, 0);
}
#[test]
fn an_empty_list_says_how_to_begin() {
    let desk = Desk::new();
    let (mut app, _) = begin(&desk);
    look(&mut app);
    let begin = &menu::keys_here("Press Ctrl+S to save and take a snapshot.");
    assert!(drawn(&app).iter().any(|line| line == begin));
    // It works here as well.
    let ctrl = |c: &str| Msg::Key(Key::Character(c.into()), Modifiers::COMMAND, false);
    let _ = app.update(ctrl("s"));
    assert!(app.screen == Screen::Versions && past(&app).all.len() == 1);
    assert!(!drawn(&app).iter().any(|line| line == begin));
    assert_eq!(past(&app).zone, Zone::Snapshots);
}
#[test]
fn the_first_chapter_that_differs_is_open() {
    let desk = Desk::new();
    let (mut app, _) = with_changes(&desk);
    look(&mut app);
    let old = &past(&app).chapters[past(&app).open];
    assert_eq!((&old.id[..], old.fate), ("c1", Fate::Differs));
    // The paragraph without a twin is gone whole.
    assert_eq!(marked(&app), ["blue", "over.", "മഴ പെയ്തു"]);
    assert_eq!((past(&app).differing(), past(&app).added()), (2, 1));
    let shown = drawn(&app);
    for words in [
        "2 chapters differ from now, and 1 was added since. Read only.",
        "Differs from now",
        "Same as now",
        "No longer in the book",
    ] {
        assert!(shown.iter().any(|line| line == words), "{words}: {shown:?}");
    }
}
#[test]
fn a_chapter_that_left_the_book_is_named() {
    let desk = Desk::new();
    let (mut app, _) = with_changes(&desk);
    look(&mut app);
    let left = past(&app).chapters.iter().find(|c| c.fate == Fate::Left);
    let left = left.unwrap();
    assert_eq!((&left.id[..], &left.label[..]), ("c2", "2 · The Ferry"));
}
#[test]
fn words_that_moved_to_another_chapter_are_not_gone() {
    let desk = Desk::new();
    let (mut app, dir) = with_changes(&desk);
    put(&dir, "book-salt/chapters/n1.html", "<p>മഴ പെയ്തു</p>");
    look(&mut app);
    assert_eq!(marked(&app), ["blue", "over."]);
}
#[test]
fn keys_reach_everything_and_escape_returns_to_the_caret() {
    let desk = Desk::new();
    let (mut app, _) = with_changes(&desk);
    app.move_caret(1, 5);
    let caret = app.editor.content.cursor().position;
    look(&mut app);
    assert!(!app.typing() && past(&app).zone == Zone::Snapshots);
    press(&mut app, Named::Tab);
    assert_eq!((past(&app).zone, past(&app).open), (Zone::Chapters, 2));
    press(&mut app, Named::ArrowDown);
    assert_eq!(
        (past(&app).open, &marked(&app)[..]),
        (3, &["***".to_owned()][..])
    );
    press(&mut app, Named::ArrowUp);
    press(&mut app, Named::ArrowUp);
    assert_eq!(past(&app).open, 1);
    press(&mut app, Named::PageDown);
    press(&mut app, Named::Tab);
    assert_eq!(past(&app).zone, Zone::Button(0));
    let _ = app.update(Msg::Key(Key::Named(Named::Tab), Modifiers::SHIFT, false));
    assert_eq!(past(&app).zone, Zone::Chapters);
    // Letters go nowhere.
    let text = app.editor.text();
    let _ = app.update(Msg::Key(
        Key::Character("x".into()),
        Modifiers::empty(),
        false,
    ));
    assert!(app.editor.text() == text && app.screen == Screen::Versions);
    press(&mut app, Named::Escape);
    assert!(app.screen == Screen::Page && app.past.is_none() && app.typing());
    assert_eq!(app.editor.content.cursor().position, caret);
    // Enter on Close does the same, and types nothing.
    look(&mut app);
    press(&mut app, Named::Tab);
    press(&mut app, Named::Tab);
    press(&mut app, Named::ArrowDown);
    press(&mut app, Named::ArrowDown);
    press(&mut app, Named::Enter);
    assert!(app.screen == Screen::Page && app.editor.text() == text && !app.dirty);
}
#[test]
fn looking_writes_nothing() {
    let desk = Desk::new();
    let (mut app, dir) = with_changes(&desk);
    let before = listing(&dir);
    let today = app.today();
    look(&mut app);
    for key in [
        Named::ArrowDown,
        Named::Tab,
        Named::ArrowDown,
        Named::Escape,
    ] {
        press(&mut app, key);
    }
    assert!(listing(&dir) == before && app.today() == today);
}
#[test]
fn a_page_that_cannot_be_saved_stays() {
    let desk = Desk::new();
    let (mut app, dir) = begin(&desk);
    type_in(&mut app, "More ");
    fs::remove_file(dir.join(import::MARK)).unwrap();
    look(&mut app);
    assert!(app.screen == Screen::Page && app.dirty && app.failed.is_some());
}
#[test]
fn an_unreadable_version_keeps_the_list() {
    let desk = Desk::new();
    let (mut app, dir) = with_changes(&desk);
    save(&mut app);
    let first = all(&app)[0].name.clone();
    put(
        &dir,
        &format!("book-salt/snapshots/{first}/snapshot.json"),
        "{",
    );
    look(&mut app);
    assert!(past(&app).why.is_none());
    press(&mut app, Named::ArrowDown);
    assert!(past(&app).why.is_some() && past(&app).all.len() == 2);
    let shown = drawn(&app);
    let said = shown
        .iter()
        .any(|l| l.starts_with("This version cannot be read."));
    assert!(said, "{shown:?}");
    press(&mut app, Named::ArrowUp);
    assert!(past(&app).why.is_none() && !past(&app).chapters.is_empty());
}
#[test]
fn a_book_for_reading_only_shows_its_snapshots() {
    let desk = Desk::new();
    let (mut app, dir) = with_changes(&desk);
    fs::remove_file(dir.join(import::MARK)).unwrap();
    let owner = app.book.as_ref().unwrap().owner;
    read(&mut app, owner, "book-salt");
    let before = listing(&dir);
    look(&mut app);
    let ctrl = Msg::Key(Key::Character("s".into()), Modifiers::COMMAND, false);
    let _ = app.update(ctrl);
    assert!(past(&app).all.len() == 1 && listing(&dir) == before);
}
#[test]
fn the_menus_offer_only_what_works_there() {
    use menu::Menu;
    let desk = Desk::new();
    let (mut app, _) = with_changes(&desk);
    let labels = |app: &App, menu| -> Vec<&str> {
        app.items(menu).into_iter().map(|item| item.label).collect()
    };
    assert!(labels(&app, Menu::View).contains(&"&Snapshots…"));
    look(&mut app);
    assert_eq!(labels(&app, Menu::File), ["E&xit"]);
    assert_eq!(labels(&app, Menu::Edit), ["&Copy"]);
    assert!(labels(&app, Menu::View).is_empty() && labels(&app, Menu::Format).is_empty());
    let _ = app.update(Msg::Night(true));
    assert!(app.menu_model().night);
}

#[test]
fn a_snapshots_folder_that_cannot_be_read_is_said() {
    let desk = Desk::new();
    let (mut app, dir) = begin(&desk);
    let folder = dir.join("book-salt/snapshots");
    let _ = fs::remove_dir_all(&folder);
    fs::write(folder, "not a folder").unwrap();
    look(&mut app);
    let shown = drawn(&app);
    let said = |words: &str| shown.iter().any(|line| line.starts_with(words));
    assert!(said("The snapshots cannot be read."), "{shown:?}");
    assert!(!said(&menu::keys_here("Press Ctrl+S")));
    press(&mut app, Named::Escape);
    assert!(app.screen == Screen::Page);
}
#[test]
fn a_click_and_a_key_choose_the_same() {
    let desk = Desk::new();
    let (mut app, _) = with_changes(&desk);
    save(&mut app);
    look(&mut app);
    let click = |app: &mut App, act| drop(app.update(Msg::Versions(act)));
    click(&mut app, Act::Show(0));
    assert_eq!((past(&app).at, past(&app).zone), (0, Zone::Snapshots));
    click(&mut app, Act::Show(9));
    assert_eq!(past(&app).at, 0);
    click(&mut app, Act::Chapter(1));
    assert_eq!((past(&app).open, past(&app).zone), (1, Zone::Chapters));
    click(&mut app, Act::Chapter(99));
    assert_eq!(past(&app).open, 1);
    // Enter goes on from a list, and past the last button nothing happens.
    press(&mut app, Named::Enter);
    assert_eq!(past(&app).zone, Zone::Button(0));
    for _ in 0..4 {
        press(&mut app, Named::ArrowDown);
    }
    assert!(matches!(past(&app).zone, Zone::Button(_)));
    // Without the list these do nothing.
    click(&mut app, Act::Close);
    click(&mut app, Act::Step(true));
    click(&mut app, Act::Turn(true));
    click(&mut app, Act::Chapter(0));
    assert!(app.screen == Screen::Page && app.past.is_none());
}
#[test]
fn copy_takes_the_words_of_the_open_chapter() {
    let desk = Desk::new();
    let (mut app, _) = with_changes(&desk);
    look(&mut app);
    assert!(app.may_copy_version());
    let text = app.editor.text();
    let copy = Msg::Key(Key::Character("c".into()), Modifiers::COMMAND, false);
    crate::carried::seed_copy(&mut app);
    let task = app.update(copy);
    assert!(app.carried.is_none());
    assert_eq!(task.units(), app.settle().units() + 1);
    assert!(app.screen == Screen::Versions && app.editor.text() == text);
    // The Contents page is built, so it has no words to copy.
    let contents = app.past.as_mut().unwrap();
    contents.lines.clear();
    assert!(!app.may_copy_version() && app.items(menu::Menu::Edit).is_empty());
}
#[test]
fn a_contents_page_is_not_read_as_a_chapter() {
    let desk = Desk::new();
    let (mut app, dir) = begin(&desk);
    let list = r#"{"title":"Salt","chapterOrder":["t","c1"],"chapterKinds":{"t":"contents"}}"#;
    put(&dir, "book-salt/book.json", list);
    put(&dir, "book-salt/chapters/t.html", "<p>Old list</p>");
    let owner = app.book.as_ref().unwrap().owner;
    read(&mut app, owner, "book-salt");
    go(&mut app, "c1");
    save(&mut app);
    look(&mut app);
    assert!(
        past(&app).chapters[0].contents,
        "{}",
        past(&app).chapters[0].label
    );
    assert!(past(&app).lines.is_empty());
    let shown = drawn(&app);
    assert!(shown.iter().any(|line| line == "Built from your chapters"));
    let same = "Every chapter is the same as now. Read only.";
    assert!(shown.iter().any(|line| line == same), "{shown:?}");
}
#[test]
fn a_very_long_paragraph_is_not_compared_word_by_word() {
    let words = |tail: &str| format!("{}{tail}", "word ".repeat(2_001));
    let (old, now) = (words("old"), words("new"));
    assert_eq!(gone(&[&old], &[&now]), [Gone::All]);
}
#[test]
fn an_earlier_version_counts_its_footnotes_from_one() {
    const NOTE: &str = "<span class=\"fn\" data-note=\"n\">\u{200b}</span>";
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    set_moment(NOON);
    app.moment = || AT.get();
    let two = format!("<p>One{NOTE} two</p>");
    put(&dir, "book-salt/chapters/c1.html", &two);
    let words = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"];
    let ten = words.map(|word| format!("{word}{NOTE} ")).concat();
    let ten = format!("<p>{ten}red sky.</p>");
    put(&dir, "book-salt/chapters/c3.html", &ten);
    read(&mut app, id, "book-salt");
    go(&mut app, "c3");
    save(&mut app);
    act(
        &mut app,
        Action::Move(iced::widget::text_editor::Motion::DocumentEnd),
    );
    for _ in 0..8 {
        act(&mut app, Action::Edit(Edit::Backspace));
    }
    set_moment(NOON + HOUR);
    look(&mut app);
    let line = &past(&app).lines[0];
    assert!(
        line.text.starts_with("a¹ b² ") && line.text.ends_with("j¹⁰ red sky."),
        "{}",
        line.text
    );
    // Only the words that are gone are marked, and not the numbers.
    assert_eq!(marked(&app), ["red sky."]);
    assert_eq!(line.said(), format!("{} red sky.", words.join(" ")));
}
