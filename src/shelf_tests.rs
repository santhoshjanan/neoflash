use super::*;
use keyboard::{Key, Modifiers, key::Named};
use std::{fs, path::PathBuf};
use tempfile::{TempDir, tempdir};

struct Desk {
    root: TempDir,
}
impl Desk {
    fn new() -> Self {
        let root = tempdir().unwrap();
        fs::create_dir(root.path().join("settings")).unwrap();
        Self { root }
    }
    fn settings(&self) -> PathBuf {
        self.root.path().join("settings")
    }
    fn file(&self, name: &str, text: &str) -> PathBuf {
        let path = self.root.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }
    fn launch(&self) -> App {
        App::resume(&self.settings()).unwrap()
    }
}
fn open(app: &mut App, path: &Path) {
    app.file(Msg::Open, |_| Some(path.to_owned())).unwrap();
}
fn listed(app: &App) -> Vec<PathBuf> {
    app.library.books().map(|(_, p)| p.to_owned()).collect()
}
fn type_in(app: &mut App, text: &str) {
    let _ = app.update(Msg::Edit(text_editor::Action::Edit(
        text_editor::Edit::Paste(text.to_owned().into()),
    )));
}
fn press(app: &mut App, key: Named) {
    let _ = app.update(Msg::Key(Key::Named(key), Modifiers::empty(), false));
}
fn labels(app: &App) -> Vec<String> {
    app.choices().into_iter().map(|(label, _)| label).collect()
}
fn focused(app: &App) -> String {
    labels(app)[app.focus.unwrap()].clone()
}

#[test]
fn only_files_that_open_or_save_are_listed_and_they_survive_a_restart() {
    let desk = Desk::new();
    let one = desk.file("one.txt", "ഒന്ന്");
    let mut app = desk.launch();
    app.file(Msg::Open, |_| None).unwrap();
    let broken = desk.root.path().join("broken.txt");
    fs::write(&broken, [255, 254]).unwrap();
    assert!(app.file(Msg::Open, |_| Some(broken)).is_err());
    assert!(listed(&app).is_empty() && app.screen == Screen::Shelf);
    open(&mut app, &one);
    open(&mut app, &one);
    assert!(app.screen == Screen::Page);
    assert_eq!(listed(&app), std::slice::from_ref(&one));

    let _ = app.update(Msg::New);
    type_in(&mut app, "new");
    assert_eq!(listed(&app).len(), 1);
    let two = desk.root.path().join("two.txt");
    app.file(Msg::Save, |_| None).unwrap();
    assert_eq!(listed(&app).len(), 1);
    app.file(Msg::Save, |_| Some(two.clone())).unwrap();
    let three = desk.root.path().join("three.txt");
    app.file(Msg::SaveAs, |_| Some(three.clone())).unwrap();
    drop(app);
    let app = desk.launch();
    assert!(app.screen == Screen::Shelf && app.shelf_problem.is_none());
    assert_eq!(listed(&app), [one, two, three]);
}
#[test]
fn a_list_that_cannot_be_saved_never_blocks_the_file_and_retry_adds_it_once() {
    let desk = Desk::new();
    let mut app = desk.launch();
    let blocked = desk.settings().join("bookshelf");
    fs::create_dir(&blocked).unwrap();
    type_in(&mut app, "words");
    let path = desk.root.path().join("draft.txt");
    app.file(Msg::Save, |_| Some(path.clone())).unwrap();
    assert!(!app.dirty && app.status() == "Saved");
    assert_eq!(fs::read_to_string(&path).unwrap(), "words");
    assert!(app.shelf_problem.is_some());
    let _ = app.update(Msg::Retry);
    assert!(app.shelf_problem.is_some());
    fs::remove_dir(&blocked).unwrap();
    let _ = app.update(Msg::Retry);
    assert!(app.shelf_problem.is_none());
    assert_eq!(listed(&desk_relaunch(&desk, app)), [path]);
}
fn desk_relaunch(desk: &Desk, app: App) -> App {
    drop(app);
    desk.launch()
}
#[test]
fn a_damaged_list_is_reported_at_launch_and_left_alone() {
    let desk = Desk::new();
    let list = desk.settings().join("bookshelf");
    fs::write(&list, "NFB1 9 9\n").unwrap();
    let mut app = desk.launch();
    assert!(app.shelf_problem.as_ref().unwrap().contains("damaged"));
    open(&mut app, &desk.file("one.txt", "text"));
    let _ = app.update(Msg::Retry);
    assert!(app.shelf_problem.is_some() && listed(&app).len() == 1);
    assert_eq!(fs::read_to_string(&list).unwrap(), "NFB1 9 9\n");
}
#[test]
fn a_recovered_draft_opens_before_the_bookshelf() {
    let desk = Desk::new();
    let mut app = desk.launch();
    type_in(&mut app, "മഴ");
    let _ = app.update(Msg::Close);
    drop(app);
    let app = desk.launch();
    assert!(app.screen == Screen::Page && app.dirty);
    assert_eq!(app.editor.text(), "മഴ");
}
#[test]
fn a_second_window_shows_the_list_but_cannot_change_it() {
    let desk = Desk::new();
    let one = desk.file("one.txt", "1");
    let mut first = desk.launch();
    open(&mut first, &one);
    let before = fs::read(desk.settings().join("bookshelf")).unwrap();
    assert!(App::resume(&desk.settings()).is_err());
    let mut second = App::detached(Some(&desk.settings()));
    assert_eq!(listed(&second), [one]);
    open(&mut second, &desk.file("two.txt", "2"));
    assert!(second.shelf_problem.is_some());
    let _ = second.update(Msg::Retry);
    assert_eq!(fs::read(desk.settings().join("bookshelf")).unwrap(), before);
}
#[test]
fn leaving_unsaved_work_asks_and_only_a_finished_save_leaves() {
    let desk = Desk::new();
    let mut app = desk.launch();
    let _ = app.update(Msg::New);
    type_in(&mut app, "draft");
    let _ = app.update(Msg::Shelf);
    assert!(app.screen == Screen::Page && app.ask == Some(Ask::Leave));
    let _ = app.update(Msg::Stay);
    assert!(app.ask.is_none() && app.dirty);
    let _ = app.update(Msg::Shelf);
    app.leave(|_| None).unwrap();
    assert!(app.screen == Screen::Page && app.editor.text() == "draft");
    let taken = desk.file("taken.txt", "other");
    assert!(app.leave(|_| Some(taken.clone())).is_err());
    assert!(app.screen == Screen::Page && app.dirty);
    let path = desk.root.path().join("draft.txt");
    app.leave(|_| Some(path.clone())).unwrap();
    assert!(app.screen == Screen::Shelf && !app.dirty);
    assert_eq!(fs::read_to_string(taken).unwrap(), "other");
    assert_eq!(listed(&app), [path]);
}
#[test]
fn same_named_books_open_and_save_their_own_files() {
    let desk = Desk::new();
    let rain = desk.file("Rain/മഴ.txt", "The rain. ");
    let letters = desk.file("Letters/മഴ.txt", "കത്തുകൾ");
    let mut app = desk.launch();
    open(&mut app, &rain);
    open(&mut app, &letters);
    let mut app = desk_relaunch(&desk, app);
    let ids: Vec<_> = app.library.books().map(|(id, _)| id).collect();
    let _ = app.update(Msg::OpenBook(ids[0]));
    assert_eq!(app.editor.text(), "The rain. ");
    type_in(&mut app, "മഴ ");
    app.file(Msg::Save, |_| None).unwrap();
    let _ = app.update(Msg::Shelf);
    let _ = app.update(Msg::OpenBook(ids[1]));
    assert_eq!(app.editor.text(), "കത്തുകൾ");
    assert_eq!(fs::read_to_string(rain).unwrap(), "മഴ The rain. ");
    assert_eq!(fs::read_to_string(letters).unwrap(), "കത്തുകൾ");
    assert_eq!(listed(&app).len(), 2);
}
#[test]
fn returning_to_an_unchanged_book_keeps_undo_and_a_changed_one_is_reread() {
    let desk = Desk::new();
    let path = desk.file("one.txt", "");
    let mut app = desk.launch();
    open(&mut app, &path);
    type_in(&mut app, "first");
    app.file(Msg::Save, |_| None).unwrap();
    let id = app.library.books().next().unwrap().0;
    let _ = app.update(Msg::Shelf);
    let _ = app.update(Msg::OpenBook(id));
    assert!(app.screen == Screen::Page && app.editor.can_undo());
    let _ = app.update(Msg::Shelf);
    fs::write(&path, "elsewhere").unwrap();
    let _ = app.update(Msg::OpenBook(id));
    assert_eq!(app.editor.text(), "elsewhere");
}
#[test]
fn a_missing_book_keeps_its_place_until_located_or_removed() {
    let desk = Desk::new();
    let old = desk.file("old.txt", "old words");
    let other = desk.file("other.txt", "other");
    let mut app = desk.launch();
    open(&mut app, &old);
    open(&mut app, &other);
    let moved = desk.root.path().join("moved.txt");
    fs::rename(&old, &moved).unwrap();
    let mut app = desk_relaunch(&desk, app);
    let id = app.library.books().next().unwrap().0;
    assert_eq!(app.missing, [id]);
    let _ = app.update(Msg::OpenBook(id));
    assert!(matches!(app.ask, Some(Ask::Missing(found, None)) if found == id));
    assert!(app.screen == Screen::Shelf);
    app.locate(id, |_| None);
    assert!(matches!(app.ask, Some(Ask::Missing(_, None))));
    for wrong in [other.clone(), desk.root.path().join("absent.txt")] {
        app.locate(id, |_| Some(wrong));
        assert!(matches!(app.ask, Some(Ask::Missing(_, Some(_)))));
        assert_eq!(listed(&app), [old.clone(), other.clone()]);
    }
    app.locate(id, |_| Some(moved.clone()));
    assert!(app.ask.is_none() && app.screen == Screen::Page);
    assert_eq!(app.editor.text(), "old words");
    let app = desk_relaunch(&desk, app);
    assert!(app.missing.is_empty());
    assert_eq!(listed(&app), [moved, other]);
}
#[test]
fn removing_a_book_updates_the_list_and_never_the_file() {
    let desk = Desk::new();
    let path = desk.file("one.txt", "kept");
    let mut app = desk.launch();
    open(&mut app, &path);
    let _ = app.update(Msg::Shelf);
    let id = app.library.books().next().unwrap().0;
    let _ = app.update(Msg::Remove(id));
    assert!(app.ask.is_none() && app.screen == Screen::Shelf);
    assert_eq!(fs::read_to_string(&path).unwrap(), "kept");
    assert!(listed(&desk_relaunch(&desk, app)).is_empty());
}
#[test]
fn an_unreadable_book_is_explained_without_offering_to_remove_it() {
    let desk = Desk::new();
    let path = desk.file("one.txt", "text");
    let mut app = desk.launch();
    open(&mut app, &path);
    let _ = app.update(Msg::Shelf);
    fs::write(&path, [255]).unwrap();
    let id = app.library.books().next().unwrap().0;
    let _ = app.update(Msg::OpenBook(id));
    assert!(matches!(app.ask, Some(Ask::Problem(_))));
    assert_eq!(app.choices().len(), 1);
    assert_eq!(app.editor.text(), "text");
}
#[test]
fn the_bookshelf_works_from_the_keyboard() {
    let desk = Desk::new();
    let mut app = desk.launch();
    assert_eq!(labels(&app), ["Open…", "New book"]);
    assert_eq!(focused(&app), "New book");
    open(&mut app, &desk.file("one.txt", "1"));
    open(&mut app, &desk.file("two.txt", "2"));
    let _ = app.update(Msg::Shelf);
    assert_eq!(focused(&app), "two");
    press(&mut app, Named::ArrowLeft);
    press(&mut app, Named::Enter);
    assert!(app.screen == Screen::Page && app.editor.text() == "1");

    press(&mut app, Named::Enter);
    assert!(app.screen == Screen::Page && app.focus.is_none());
    press(&mut app, Named::F6);
    assert_eq!(focused(&app), "← Bookshelf");
    press(&mut app, Named::Escape);
    assert!(app.focus.is_none());
    press(&mut app, Named::F6);
    press(&mut app, Named::Enter);
    assert!(app.screen == Screen::Shelf);
    press(&mut app, Named::Tab);
    press(&mut app, Named::Tab);
    assert_eq!(focused(&app), "New book");
    press(&mut app, Named::Tab);
    assert_eq!(focused(&app), "Open…");
    let _ = app.update(Msg::Key(Key::Named(Named::Tab), Modifiers::SHIFT, false));
    assert_eq!(focused(&app), "New book");
    // A held Enter opens one thing, once.
    let _ = app.update(Msg::Key(Key::Named(Named::Enter), Modifiers::empty(), true));
    assert!(app.screen == Screen::Shelf);
    press(&mut app, Named::Space);
    assert!(app.screen == Screen::Page && app.doc.path.is_none());

    type_in(&mut app, "x");
    let _ = app.update(Msg::Shelf);
    assert_eq!(labels(&app), ["Keep writing", "Save as…"]);
    press(&mut app, Named::Escape);
    assert!(app.ask.is_none() && app.screen == Screen::Page && app.dirty);
}
#[test]
fn every_screen_draws() {
    let desk = Desk::new();
    let long = "മഴ പെയ്യുന്ന രാത്രിയിലെ അവസാനത്തെ കടത്തുവള്ളവും കാത്തിരുന്നവരും.txt";
    let gone = desk.file("gone.txt", "");
    let mut app = desk.launch();
    let _ = app.view();
    open(&mut app, &gone);
    open(&mut app, &desk.file(long, ""));
    fs::remove_file(&gone).unwrap();
    app.shelf_problem = Some("Not saved".into());
    let _ = app.view();
    let _ = app.update(Msg::Shelf);
    let id = app.library.books().next().unwrap().0;
    for ask in [
        None,
        Some(Ask::Leave),
        Some(Ask::Missing(id, Some("No".into()))),
        Some(Ask::Problem("No".into())),
    ] {
        app.ask = ask;
        let _ = app.view();
    }
}
#[test]
fn a_key_that_opens_the_page_is_not_typed_into_it() {
    let desk = Desk::new();
    let mut app = desk.launch();
    open(&mut app, &desk.file("one.txt", "1"));
    assert!(app.typing());
    let _ = app.update(Msg::Shelf);
    assert!(!app.typing());
    press(&mut app, Named::Enter);
    assert!(app.screen == Screen::Page && !app.typing());
    let _ = app.update(Msg::Released);
    assert!(app.typing());
    // A click on the page, or another key, also ends the wait.
    press(&mut app, Named::F6);
    press(&mut app, Named::Escape);
    assert!(app.typing());
}
#[test]
fn an_autosave_during_the_question_leaves_nothing_to_save() {
    let desk = Desk::new();
    let path = desk.file("one.txt", "");
    let mut app = desk.launch();
    open(&mut app, &path);
    type_in(&mut app, "words");
    let _ = app.update(Msg::Shelf);
    assert_eq!(labels(&app), ["Keep writing", "Save"]);
    let _ = app.tick(app.due.unwrap());
    assert_eq!(app.ask, Some(Ask::Leave));
    assert_eq!(labels(&app), ["Keep writing", "Bookshelf"]);
    let _ = app.view();
    // Nothing is written again, so another program's change is left alone.
    fs::write(&path, "elsewhere").unwrap();
    app.leave(|_| panic!("no file to choose")).unwrap();
    assert!(app.screen == Screen::Shelf);
    assert_eq!(fs::read_to_string(&path).unwrap(), "elsewhere");
}
#[test]
fn cover_titles_break_only_between_words_or_whole_letters() {
    use unicode_segmentation::UnicodeSegmentation;
    assert_eq!(cover("The Last Ferry"), ("The Last Ferry".into(), 21.));
    assert_eq!(cover("മഴ"), ("മഴ".into(), 24.));
    // Long words shrink before anything is broken.
    let (title, size) = cover("രാത്രിയിലെ അവസാനത്തെ");
    assert!(title == "രാത്രിയിലെ അവസാനത്തെ" && (13. ..24.).contains(&size));
    for (long, most) in [
        ("സ്വാതന്ത്ര്യസമരസേനാനികളുടെകഥകൾ", 8),
        ("Donaudampfschifffahrtsgesellschaft", 16),
    ] {
        let (title, size) = cover(long);
        assert_eq!(size, 13.);
        assert!(title.contains('\n'));
        assert!(
            title
                .split('\n')
                .all(|line| line.graphemes(true).count() <= most)
        );
        let letters: Vec<_> = title.graphemes(true).filter(|g| *g != "\n").collect();
        assert_eq!(letters, long.graphemes(true).collect::<Vec<_>>());
    }
}
