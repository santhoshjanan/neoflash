use super::*;
use crate::neo::tests::{listing, neo_library};
use keyboard::{Key, Modifiers, key::Named};
use std::{fs, path::PathBuf};
use tempfile::{TempDir, tempdir};

pub struct Desk {
    pub root: TempDir,
}
impl Desk {
    pub fn new() -> Self {
        let root = tempdir().unwrap();
        fs::create_dir(root.path().join("settings")).unwrap();
        Self { root }
    }
    pub fn settings(&self) -> PathBuf {
        self.root.path().join("settings")
    }
    pub fn file(&self, name: &str, text: &str) -> PathBuf {
        let path = self.root.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }
    pub fn launch(&self) -> App {
        App::resume(&self.settings()).unwrap()
    }
}
pub fn open(app: &mut App, path: &Path) {
    app.file(Msg::Open, |_| Some(path.to_owned())).unwrap();
}
fn listed(app: &App) -> Vec<PathBuf> {
    app.library.books().map(|(_, p)| p.to_owned()).collect()
}
pub fn type_in(app: &mut App, text: &str) {
    let _ = app.update(Msg::Edit(text_editor::Action::Edit(
        text_editor::Edit::Paste(text.to_owned().into()),
    )));
}
pub fn press(app: &mut App, key: Named) {
    let _ = app.update(Msg::Key(Key::Named(key), Modifiers::empty(), false));
}
pub fn labels(app: &App) -> Vec<String> {
    app.choices().into_iter().map(|(label, _)| label).collect()
}
pub fn focused(app: &App) -> String {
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
    let _ = app.update(Msg::Close);
    drop(app);
    // The last file opens again, and the list holds all three.
    let app = desk.launch();
    assert!(app.screen == Screen::Page && app.shelf_problem.is_none());
    assert_eq!(app.doc.path.as_ref(), Some(&three));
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
pub fn desk_relaunch(desk: &Desk, app: App) -> App {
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
    assert_eq!(
        labels(&app),
        [
            "Open…",
            "Import…",
            "New shelf",
            "Works in Progress",
            "New book",
            "Completed"
        ]
    );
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
    // A text file has no buttons of its own; its commands are in the menu.
    press(&mut app, Named::F6);
    assert!(app.focus.is_none());
    let _ = app.update(Msg::Shelf);
    assert!(app.screen == Screen::Shelf);
    press(&mut app, Named::Tab);
    press(&mut app, Named::Tab);
    assert_eq!(focused(&app), "New book");
    press(&mut app, Named::Tab);
    assert_eq!(focused(&app), "Completed");
    press(&mut app, Named::Tab);
    assert_eq!(focused(&app), "Open…");
    let _ = app.update(Msg::Key(Key::Named(Named::Tab), Modifiers::SHIFT, false));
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
    let import = |state| {
        Some(Ask::Import {
            source: desk.settings(),
            destination: desk.settings(),
            state,
        })
    };
    for ask in [
        import(Import::Ready),
        import(Import::Copying),
        import(Import::Failed("No".into())),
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
fn begin(app: &mut App, source: &Path, parent: &Path) {
    app.begin_import(Ok(parent.to_owned()), || Some(source.to_owned()));
}
// Runs a task to its end, with its thread, and sends its messages back to the app.
pub fn run(app: &mut App, task: Task<Msg>) -> bool {
    use iced::futures::{StreamExt, executor::block_on};
    let Some(mut stream) = iced_runtime::task::into_stream(task) else {
        return false;
    };
    let mut exit = false;
    while let Some(action) = block_on(stream.next()) {
        match action {
            iced_runtime::Action::Output(msg) => {
                let next = app.update(msg);
                exit |= run(app, next);
            }
            iced_runtime::Action::Exit => exit = true,
            _ => {}
        }
    }
    exit
}
fn import(app: &mut App, source: &Path, parent: &Path) {
    begin(app, source, parent);
    let task = app.update(Msg::ImportStart);
    run(app, task);
}
fn copies(app: &App) -> Vec<PathBuf> {
    app.library.copies().map(|(_, p)| p.to_owned()).collect()
}
fn is_empty(dir: &Path) -> bool {
    !dir.exists() || fs::read_dir(dir).unwrap().next().is_none()
}
#[test]
fn import_lists_every_shelf_in_order_after_the_linked_files() {
    let desk = Desk::new();
    let source = neo_library(desk.root.path());
    let before = listing(&source);
    let mut app = desk.launch();
    open(&mut app, &desk.file("one.txt", "1"));
    let _ = app.update(Msg::Shelf);
    let parent = desk.root.path().join("copies");
    import(&mut app, &source, &parent);
    assert!(app.ask.is_none() && app.shelf_problem.is_none());
    assert_eq!(focused(&app), "The Sea");
    let shown = [
        "Open…",
        "Import…",
        "New shelf",
        "Works in Progress",
        "one",
        "The Sea",
        "New book",
        "Completed",
        "The Orchard",
        "Salt and Cedar",
        "മഴ",
    ];
    assert_eq!(labels(&app), shown);
    assert!(listing(&source) == before);
    assert!(import::tests::copied(&parent.join("NEO Library")) == before);
    let mut app = desk_relaunch(&desk, app);
    let _ = app.update(Msg::Shelf);
    assert_eq!(labels(&app), shown);
    let names = |app: &App| -> Vec<String> {
        let shelves = app
            .copies
            .iter()
            .flat_map(|(_, found)| &found.as_ref().unwrap().shelves);
        shelves.map(|shelf| shelf.name.clone()).collect()
    };
    assert_eq!(names(&app), ["The Orchard", "Works in Progress"]);

    import(&mut app, &source, &parent);
    assert_eq!(
        copies(&app),
        [parent.join("NEO Library"), parent.join("NEO Library 2")]
    );
    assert_eq!(app.focus, Some(6));
    assert!(import::tests::copied(&parent.join("NEO Library")) == before);
}
#[test]
fn a_failed_import_lists_nothing_and_retry_succeeds() {
    let desk = Desk::new();
    let source = neo_library(desk.root.path());
    let before = listing(&source);
    let mut app = desk.launch();
    let blocked = desk.file("copies", "a file is in the way");
    import(&mut app, &source, &blocked);
    let failed = |app: &App| {
        matches!(
            app.ask,
            Some(Ask::Import {
                state: Import::Failed(_),
                ..
            })
        )
    };
    assert!(failed(&app));
    assert_eq!(labels(&app), ["Cancel", "Change…", "Retry"]);
    assert_eq!(focused(&app), "Retry");
    assert!(copies(&app).is_empty() && !desk.settings().join("bookshelf").exists());
    let task = app.update(Msg::ImportStart);
    run(&mut app, task);
    assert!(failed(&app));
    fs::remove_file(&blocked).unwrap();
    let task = app.update(Msg::ImportStart);
    run(&mut app, task);
    assert_eq!(copies(&app), [blocked.join("NEO Library")]);
    assert!(listing(&source) == before);

    // Change… also works after a failure.
    let other = desk.file("other", "in the way");
    import(&mut app, &source, &other);
    app.change_place(|| None);
    assert!(failed(&app));
    app.change_place(|| Some(desk.root.path().join("else")));
    assert_eq!(labels(&app), ["Cancel", "Change…", "Make a copy"]);
    let task = app.update(Msg::ImportStart);
    run(&mut app, task);
    assert_eq!(copies(&app).len(), 2);
}
#[test]
fn a_folder_that_is_not_a_library_is_refused_before_copying() {
    let desk = Desk::new();
    let folder = desk.file("Documents/letter.txt", "private");
    let parent = desk.root.path().join("copies");
    let mut app = desk.launch();
    app.begin_import(Ok(parent.clone()), || None);
    assert!(app.ask.is_none());
    begin(&mut app, folder.parent().unwrap(), &parent);
    assert!(matches!(&app.ask, Some(Ask::Refused(why)) if why.contains("not a NEO library")));
    assert_eq!(labels(&app), ["Close"]);
    let _ = app.view();
    press(&mut app, Named::Enter);
    assert!(app.ask.is_none() && focused(&app) == "Import…" && !parent.exists());
}
#[test]
fn cancelling_an_import_changes_nothing() {
    let desk = Desk::new();
    let source = neo_library(desk.root.path());
    let before = listing(&source);
    let parent = desk.root.path().join("copies");
    let mut app = desk.launch();
    begin(&mut app, &source, &parent);
    press(&mut app, Named::Escape);
    assert!(app.ask.is_none() && !parent.exists());

    begin(&mut app, &source, &parent);
    let task = app.update(Msg::ImportStart);
    assert_eq!(labels(&app), ["Cancel"]);
    press(&mut app, Named::Escape);
    assert!(app.ask.is_some() && app.screen == Screen::Shelf);
    assert!(!run(&mut app, task));
    assert!(app.ask.is_none() && copies(&app).is_empty());
    assert_eq!(focused(&app), "Import…");
    assert!(is_empty(&parent) && listing(&source) == before);

    // Cancel can come too late. A finished copy is then shown, not hidden.
    begin(&mut app, &source, &parent);
    let _ = app.update(Msg::ImportStart);
    let to = parent.join("NEO Library");
    crate::import::copy(&source, &to, &Default::default()).unwrap();
    let _ = app.update(Msg::ImportCancel);
    let _ = app.update(Msg::Imported(Ok(())));
    assert_eq!(copies(&app), [to]);
}
#[test]
fn closing_while_copying_waits_for_the_clean_up() {
    let desk = Desk::new();
    let source = neo_library(desk.root.path());
    let parent = desk.root.path().join("copies");
    let mut app = desk.launch();
    begin(&mut app, &source, &parent);
    let copying = app.update(Msg::ImportStart);
    let close = app.update(Msg::Close);
    assert!(!run(&mut app, close));
    assert!(run(&mut app, copying));
    assert!(is_empty(&parent) && copies(&app).is_empty());
}
#[test]
fn a_window_that_cannot_save_the_list_cannot_import() {
    let desk = Desk::new();
    let _first = desk.launch();
    let mut second = App::detached(Some(&desk.settings()));
    assert!(!labels(&second).contains(&"Import…".to_owned()));
    second.begin_import(Ok(desk.root.path().to_owned()), || panic!("asked"));
    assert!(second.ask.is_none());
}
#[test]
fn a_published_copy_survives_a_list_that_cannot_be_saved() {
    let desk = Desk::new();
    let source = neo_library(desk.root.path());
    let parent = desk.root.path().join("copies");
    let mut app = desk.launch();
    let blocked = desk.settings().join("bookshelf");
    fs::create_dir(&blocked).unwrap();
    import(&mut app, &source, &parent);
    assert!(app.shelf_problem.is_some() && app.ask.is_none());
    assert_eq!(focused(&app), "The Sea");
    fs::remove_dir(&blocked).unwrap();
    let _ = app.update(Msg::Retry);
    assert!(app.shelf_problem.is_none());
    let app = desk_relaunch(&desk, app);
    assert_eq!(copies(&app), [parent.join("NEO Library")]);
    assert_eq!(fs::read_dir(&parent).unwrap().count(), 1);
}
#[test]
fn a_missing_copy_can_be_located_or_removed_without_deleting() {
    let desk = Desk::new();
    let source = neo_library(desk.root.path());
    let parent = desk.root.path().join("copies");
    let mut app = desk.launch();
    import(&mut app, &source, &parent);
    let (old, new) = (parent.join("NEO Library"), parent.join("Moved"));
    fs::rename(&old, &new).unwrap();
    let mut app = desk_relaunch(&desk, app);
    assert_eq!(
        labels(&app),
        [
            "Open…",
            "Import…",
            "New shelf",
            "Works in Progress",
            "NEO Library",
            "New book",
            "Completed"
        ]
    );
    let _ = app.view();
    let id = app.library.copies().next().unwrap().0;
    let _ = app.update(Msg::OpenBook(id));
    assert!(matches!(app.ask, Some(Ask::Missing(found, None)) if found == id));
    let _ = app.view();
    app.locate(id, |_| Some(desk.settings()));
    assert!(matches!(&app.ask, Some(Ask::Missing(_, Some(why))) if why.contains("NEO library")));
    assert_eq!(copies(&app), std::slice::from_ref(&old));
    app.locate(id, |_| Some(new.clone()));
    assert!(app.ask.is_none() && app.screen == Screen::Shelf);
    assert_eq!(focused(&app), "The Sea");
    let mut app = desk_relaunch(&desk, app);
    assert_eq!(copies(&app), std::slice::from_ref(&new));

    // A folder that comes back while the shelf is open needs no question.
    fs::rename(&new, &old).unwrap();
    app.enter_shelf();
    fs::rename(&old, &new).unwrap();
    let _ = app.update(Msg::OpenBook(id));
    assert!(app.ask.is_none() && focused(&app) == "The Sea");

    let before = listing(&new);
    let _ = app.update(Msg::Remove(id));
    assert!(copies(&desk_relaunch(&desk, app)).is_empty());
    assert!(listing(&new) == before);
}
#[test]
fn the_import_dialog_works_from_the_keyboard() {
    let desk = Desk::new();
    let source = neo_library(desk.root.path());
    let mut app = desk.launch();
    begin(&mut app, &source, &desk.root.path().join("copies"));
    assert_eq!(labels(&app), ["Cancel", "Change…", "Make a copy"]);
    assert_eq!(focused(&app), "Make a copy");
    press(&mut app, Named::Tab);
    assert_eq!(focused(&app), "Cancel");
    press(&mut app, Named::Enter);
    assert!(app.ask.is_none());
    assert_eq!(focused(&app), "Import…");
    begin(&mut app, &source, &desk.root.path().join("copies"));
    press(&mut app, Named::Enter);
    assert_eq!((labels(&app), app.focus), (vec!["Cancel".into()], Some(0)));
}
#[test]
fn books_that_neo_does_not_show_are_mentioned() {
    let found = |unshelved, missing| Overview {
        unshelved,
        missing,
        ..Overview::default()
    };
    assert_eq!(notes(&found(0, 0)), None);
    assert_eq!(
        notes(&found(2, 1)).unwrap(),
        "2 books are not on a shelf in NEO. They were copied too. 1 book was already missing from the original."
    );
    assert_eq!(
        notes(&found(1, 0)).unwrap(),
        "1 book is not on a shelf in NEO. It was copied too."
    );
    assert_eq!(
        notes(&found(0, 3)).unwrap(),
        "3 books were already missing from the original."
    );
}
// A copy on the shelf, with its folder.
pub fn imported(desk: &Desk) -> (App, BookId, PathBuf) {
    let source = neo_library(desk.root.path());
    let parent = desk.root.path().join("copies");
    let mut app = desk.launch();
    import(&mut app, &source, &parent);
    let id = app.library.copies().next().unwrap().0;
    (app, id, parent.join("NEO Library"))
}
pub fn read(app: &mut App, id: BookId, folder: &str) {
    let _ = app.update(Msg::OpenCopied(id, folder.into()));
}
#[test]
fn text_from_an_imported_book_can_be_selected() {
    let desk = Desk::new();
    let (mut app, id, _) = imported(&desk);
    read(&mut app, id, "book-rain");
    let _ = app.update(Msg::Edit(text_editor::Action::SelectAll));
    let all = app.editor.content.selection().unwrap();
    assert!(all.contains("മഴ പെയ്തു."));
    let _ = app.update(Msg::Size(24));
    assert_eq!(app.size, 24);
}
#[test]
fn leaving_an_imported_book_returns_to_it_on_the_shelf() {
    let desk = Desk::new();
    let (mut app, id, _) = imported(&desk);
    read(&mut app, id, "book-sea");
    let _ = app.view();
    let _ = app.update(Msg::Shelf);
    assert!(app.screen == Screen::Shelf && app.ask.is_none());
    assert_eq!(focused(&app), "The Sea");
    press(&mut app, Named::Enter);
    assert!(app.screen == Screen::Page && app.page_name() == "The Sea");
}
#[test]
fn a_new_page_after_reading_can_be_edited_and_saved() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    let before = listing(&dir);
    let file = desk.file("one.txt", "one");
    read(&mut app, id, "book-salt");
    let _ = app.update(Msg::New);
    assert!(app.book.is_none() && app.editor.text().is_empty());
    type_in(&mut app, "mine");
    let new = desk.root.path().join("new.txt");
    app.file(Msg::Save, |_| Some(new.clone())).unwrap();
    assert_eq!(fs::read_to_string(new).unwrap(), "mine");

    let _ = app.update(Msg::Shelf);
    read(&mut app, id, "book-salt");
    assert!(app.doc.path.is_none());
    open(&mut app, &file);
    assert!(app.book.is_none() && app.editor.text() == "one");
    type_in(&mut app, "and ");
    assert!(app.dirty && app.page_status() == "Unsaved changes");
    app.file(Msg::Save, |_| None).unwrap();
    assert_eq!(fs::read_to_string(file).unwrap(), "and one");
    assert!(listing(&dir) == before);
}
#[test]
fn unreadable_chapters_and_missing_books_are_named() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    fs::remove_file(dir.join("book-rain/chapters/c1.html")).unwrap();
    read(&mut app, id, "book-rain");
    assert_eq!(
        app.page_status(),
        "Reading only · This chapter could not be read."
    );
    type_in(&mut app, "x");
    assert!(app.editor.text().is_empty() && !app.dirty);
    let _ = app.update(Msg::Shelf);
    fs::remove_dir_all(dir.join("book-sea")).unwrap();
    read(&mut app, id, "book-sea");
    assert!(app.screen == Screen::Shelf && matches!(app.ask, Some(Ask::Problem(_))));
    let _ = app.update(Msg::Stay);
    fs::remove_dir_all(&dir).unwrap();
    read(&mut app, id, "book-salt");
    assert!(matches!(app.ask, Some(Ask::Missing(found, None)) if found == id));
}
#[test]
fn the_shelf_scrolls_only_as_far_as_the_focus_needs() {
    // A 700 high view of the shelf, and a cover 210 high at the given place.
    let moved = |shown, at| scrolled(700., shown, at - ABOVE, at + 210. + BELOW);
    assert_eq!(moved(0., 200.), None);
    assert_eq!(moved(300., 400.), None);
    assert_eq!(moved(0., 900.), Some(900. + 210. + BELOW - 700.));
    assert_eq!(moved(900., 500.), Some(500. - ABOVE));
    assert_eq!(moved(900., 20.), Some(0.));
    // In a view lower than a cover and its margins, the top of the cover stays in sight.
    assert_eq!(
        scrolled(250., 0., 600. - ABOVE, 810. + BELOW),
        Some(600. - ABOVE)
    );
}

fn with_home(desk: &Desk) -> App {
    let mut app = desk.launch();
    app.own_home = Some(desk.root.path().join("NeoFlash"));
    app
}
// A writer who has been through setup.
pub fn set_up(desk: &Desk) -> App {
    let app = with_home(desk);
    let dir = own::ensure(app.own_home.as_ref().unwrap()).unwrap();
    setup::finish(&dir, &setup::Answers::default()).unwrap();
    app
}
#[test]
fn a_new_book_is_on_the_bookshelf_and_opens_again() {
    let desk = Desk::new();
    let mut app = set_up(&desk);
    let _ = app.update(Msg::New);
    assert!(app.screen == Screen::Page && app.ask.is_none());
    let _ = app.update(Msg::Story);
    assert_eq!(app.book.as_ref().unwrap().book.entries.len(), 1);
    assert!(app.writing());
    type_in(&mut app, "First words");
    let _ = app.update(Msg::Save);
    let _ = app.update(Msg::Shelf);
    let books = labels(&app);
    assert!(books.contains(&"Untitled".to_owned()), "{books:?}");
    // It is still there, and open, after a restart.
    let app = desk_relaunch(&desk, app);
    assert_eq!(app.editor.text(), "First words");
}
#[test]
fn a_book_that_cannot_be_made_says_why_and_lists_nothing() {
    let desk = Desk::new();
    let mut app = with_home(&desk);
    desk.file("NeoFlash/My Library", "in the way");
    type_in(&mut app, "kept");
    let _ = app.update_with_confirmation(Msg::New, || true);
    assert!(matches!(&app.ask, Some(Ask::NotMade(why)) if why.contains("not a NeoFlash library")));
    assert_eq!(app.library.copies().count(), 0);
    assert_eq!(app.editor.text(), "kept");
}
#[test]
fn ctrl_n_asks_about_unsaved_work_first() {
    let desk = Desk::new();
    let mut app = with_home(&desk);
    type_in(&mut app, "unsaved");
    app.dirty = true;
    app.store = None;
    let mut asked = false;
    let _ = app.update_with_confirmation(Msg::New, || {
        asked = true;
        false
    });
    assert!(asked && app.book.is_none());
    assert_eq!(app.editor.text(), "unsaved");
    assert!(!desk.root.path().join("NeoFlash").exists());
}
// Changes what a book's own file says, and looks at the Bookshelf again.
fn with_goal(app: &mut App, dir: &Path, change: serde_json::Value) {
    let file = dir.join("book-salt/book.json");
    let mut all: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    for (key, value) in change.as_object().unwrap() {
        all[key] = value.clone();
    }
    fs::write(&file, all.to_string()).unwrap();
    app.enter_shelf();
}
fn salt(id: BookId) -> Msg {
    Msg::OpenCopied(id, "book-salt".into())
}
#[test]
fn a_cover_shows_its_goal() {
    use serde_json::json;
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    let before = fs::read(dir.join("book-rain/book.json")).unwrap();
    for (words, percent) in [(0, 0), (40_000, 50), (120_000, 100)] {
        with_goal(
            &mut app,
            &dir,
            json!({"wordCount": words, "wordGoal": 80_000}),
        );
        assert_eq!(app.share(&salt(id)), Some(percent));
        // The bar is not the only sign of it.
        let told = format!("book-salt · {percent}% of book goal");
        assert!(app.location(&salt(id)).ends_with(&told));
        let _ = app.view();
    }
    // The other book has none, and nothing was written to it.
    let rain = Msg::OpenCopied(id, "book-rain".into());
    assert_eq!(app.share(&rain), None);
    assert!(app.location(&rain).ends_with("book-rain"));
    assert_eq!(fs::read(dir.join("book-rain/book.json")).unwrap(), before);
    // A count that cannot be read is none at all.
    with_goal(&mut app, &dir, json!({"wordCount": "many"}));
    assert_eq!(app.share(&salt(id)), Some(0));
}
#[test]
fn a_book_without_a_goal_has_no_bar() {
    use serde_json::json;
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    with_goal(&mut app, &dir, json!({"wordCount": 500, "wordGoal": 1_000}));
    assert_eq!(app.share(&salt(id)), Some(50));
    for damaged in [json!(0), json!(-5), json!("abc"), json!(1.5), json!(null)] {
        with_goal(&mut app, &dir, json!({"wordGoal": damaged}));
        assert_eq!(app.share(&salt(id)), None, "{damaged}");
        assert!(app.location(&salt(id)).ends_with("book-salt"));
    }
    // Neither has a linked file, or New book.
    let path = desk.file("one.txt", "one");
    open(&mut app, &path);
    let _ = app.update(Msg::Shelf);
    let linked = app.library.books().next().unwrap().0;
    assert_eq!(app.share(&Msg::OpenBook(linked)), None);
    assert_eq!(app.share(&Msg::New), None);
}
#[test]
fn the_bar_is_new_after_writing() {
    let desk = Desk::new();
    let mut app = set_up(&desk);
    let _ = app.update(Msg::New);
    let _ = app.update(Msg::Story);
    type_in(&mut app, "one two three");
    let open = app.book.as_ref().unwrap();
    let cover = Msg::OpenCopied(open.owner, open.folder.clone());
    let _ = app.update(Msg::Goals);
    let _ = app.update(Msg::Typed(1, "6".into()));
    let _ = app.update(Msg::Stay);
    let _ = app.update(Msg::Shelf);
    assert_eq!(app.share(&cover), Some(50));
    let _ = app.update(cover.clone());
    type_in(&mut app, " four five six");
    let _ = app.update(Msg::Shelf);
    assert_eq!(app.share(&cover), Some(100));
}
#[test]
fn a_goal_for_older_words_shows_them_at_once() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    // Written before anything kept a count.
    read(&mut app, id, "book-salt");
    let words = app.words();
    let _ = app.update(Msg::Goals);
    let _ = app.update(Msg::Typed(1, (2 * words).to_string()));
    let _ = app.update(Msg::Stay);
    let _ = app.update(Msg::Shelf);
    assert_eq!(app.share(&salt(id)), Some(50));
    let file = fs::read(dir.join("book-salt/book.json")).unwrap();
    let all: serde_json::Value = serde_json::from_slice(&file).unwrap();
    assert_eq!(all["wordCount"], words);
    assert!(all["dailyCounts"].is_null());
}
#[test]
fn covers_keep_their_size_with_a_bar() {
    use iced::advanced::{layout::Limits, renderer::Headless, widget::Tree};
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    let renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        Default::default(),
        iced::Pixels(16.),
        Some("tiny-skia"),
    ))
    .unwrap();
    for goal in [0, 100] {
        let change = serde_json::json!({"wordCount": 30, "wordGoal": goal});
        with_goal(&mut app, &dir, change);
        assert_eq!(app.share(&salt(id)).is_some(), goal > 0);
        for title in ["The Sea", "മഴ", &"A very long title ".repeat(9)] {
            let mut tile = app.tile(title.into(), salt(id), false);
            let mut tree = Tree::new(&tile);
            let limits = Limits::new(iced::Size::ZERO, iced::Size::new(1050., 780.));
            let node = tile.as_widget_mut().layout(&mut tree, &renderer, &limits);
            assert_eq!(node.size(), iced::Size::new(148., 210.), "{title}");
        }
    }
}

#[test]
fn the_bookshelf_shows_each_name_once() {
    let desk = Desk::new();
    let (mut app, ..) = imported(&desk);
    let own = crate::own::ensure(&desk.root.path().join("home")).unwrap();
    crate::own::new_book(&own).unwrap();
    app.library.add_copy(&own).unwrap();
    app.enter_shelf();
    let all = labels(&app);
    let at = |name: &str| {
        let found: Vec<_> = (0..all.len()).filter(|&i| all[i] == name).collect();
        assert_eq!(found.len(), 1, "{name} in {all:?}");
        found[0]
    };
    // New book ends Works in Progress, which holds the books of both.
    assert!(at("Works in Progress") < at("Untitled"));
    assert!(at("Untitled") < at("New book") && at("New book") < at("Completed"));
    let _ = app.view();
    // A shelf's name opens its actions, and the Bookshelf stays.
    assert!(app.focus_on(|msg| matches!(msg, Msg::ShelfName(_))));
    press(&mut app, Named::Enter);
    assert!(app.screen == Screen::Shelf && matches!(app.ask, Some(Ask::ShelfActions { .. })));
}
#[test]
fn a_text_file_stands_where_the_list_of_shelves_puts_it() {
    let desk = Desk::new();
    let file = desk.file("one.txt", "1");
    let mut app = desk.launch();
    open(&mut app, &file);
    let listed = serde_json::json!({ "files": { file.to_str().unwrap(): "Completed" } });
    fs::write(desk.settings().join("shelves"), listed.to_string()).unwrap();
    let mut app = desk_relaunch(&desk, app);
    let _ = app.update(Msg::Shelf);
    let all = labels(&app);
    assert_eq!(all[all.len() - 2..], ["Completed", "one"]);
}
#[test]
fn a_damaged_list_of_shelves_is_said_and_left_alone() {
    let desk = Desk::new();
    let list = desk.settings().join("shelves");
    fs::write(&list, "{").unwrap();
    let mut app = desk.launch();
    open(&mut app, &desk.file("one.txt", "1"));
    let _ = app.update(Msg::Shelf);
    assert!(app.shelves_failed.as_ref().unwrap().contains("shelves"));
    assert!(labels(&app).contains(&"one".into()));
    let _ = app.view();
    assert_eq!(fs::read_to_string(&list).unwrap(), "{");
}

fn shift_f10(app: &mut App) {
    let _ = app.update(Msg::Key(Key::Named(Named::F10), Modifiers::SHIFT, false));
}
fn text_of(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}
// Presses Enter on the named choice, found by the keys.
fn choose(app: &mut App, name: &str) {
    let all = labels(app);
    assert!(all.iter().any(|label| label == name), "{name} in {all:?}");
    for _ in 0..all.len() {
        if focused(app) == name {
            break;
        }
        press(app, Named::ArrowDown);
    }
    press(app, Named::Enter);
}
fn focus_folder(app: &mut App, folder: &str) {
    assert!(app.focus_on(|msg| matches!(msg, Msg::OpenCopied(_, known) if known == folder)));
}
// The name of the shelf a label stands on.
fn shelf_of(app: &App, label: &str) -> String {
    let mut shelf = String::new();
    for (name, msg) in app.controls() {
        if matches!(msg, Msg::ShelfName(_)) {
            shelf = name;
        } else if name == label {
            return shelf;
        }
    }
    panic!("{label} is on no shelf")
}

#[test]
fn a_book_is_marked_completed_by_the_keys_and_nothing_inside_it_changes() {
    let desk = Desk::new();
    let (mut app, _, dir) = imported(&desk);
    let book = listing(&dir.join("book-sea"));
    focus_folder(&mut app, "book-sea");
    let at = app.controls()[app.focus.unwrap()].1.clone();
    assert!(app.caption(&at).ends_with("Shift+F10 for actions"));
    shift_f10(&mut app);
    assert_eq!(
        labels(&app),
        ["Mark as completed", "Move to…", "Cover…", "Cancel"]
    );
    let _ = app.view();
    press(&mut app, Named::Enter);
    assert!(app.ask.is_none() && app.screen == Screen::Shelf);
    assert_eq!(focused(&app), "The Sea");
    assert_eq!(shelf_of(&app, "The Sea"), "Completed");
    let mut app = desk_relaunch(&desk, app);
    let _ = app.update(Msg::Shelf);
    assert_eq!(shelf_of(&app, "The Sea"), "Completed");
    assert!(listing(&dir.join("book-sea")) == book);
    focus_folder(&mut app, "book-sea");
    shift_f10(&mut app);
    choose(&mut app, "Return to Works in Progress");
    assert_eq!(shelf_of(&app, "The Sea"), "Works in Progress");
}
#[test]
fn move_to_lists_the_other_shelves() {
    let desk = Desk::new();
    let (mut app, ..) = imported(&desk);
    focus_folder(&mut app, "book-sea");
    press(&mut app, Named::ContextMenu);
    choose(&mut app, "Move to…");
    assert_eq!(
        labels(&app),
        ["Completed", "The Orchard", "New shelf", "Cancel"]
    );
    let _ = app.view();
    choose(&mut app, "The Orchard");
    assert!(app.ask.is_none());
    assert_eq!(shelf_of(&app, "The Sea"), "The Orchard");
    // Escape leaves the keys on the book.
    shift_f10(&mut app);
    press(&mut app, Named::Escape);
    assert!(app.ask.is_none());
    assert_eq!(focused(&app), "The Sea");
}
#[test]
fn f10_alone_still_opens_the_menu_bar() {
    let desk = Desk::new();
    let (mut app, ..) = imported(&desk);
    app.drawn = true;
    focus_folder(&mut app, "book-sea");
    press(&mut app, Named::F10);
    assert!(app.ask.is_none() && app.opened().is_some());
    press(&mut app, Named::F10);
    shift_f10(&mut app);
    assert!(matches!(app.ask, Some(Ask::Actions { .. })) && app.opened().is_none());
}
#[test]
fn what_another_program_wrote_is_kept() {
    let desk = Desk::new();
    let (mut app, _, dir) = imported(&desk);
    focus_folder(&mut app, "book-sea");
    let path = dir.join("library.json");
    let mut list: serde_json::Value = serde_json::from_str(&text_of(&path)).unwrap();
    list["shelves"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "id": "s9", "name": "Added meanwhile", "bookIds": []
        }));
    list["more"] = 1.into();
    fs::write(&path, list.to_string()).unwrap();
    shift_f10(&mut app);
    press(&mut app, Named::Enter);
    let now: serde_json::Value = serde_json::from_str(&text_of(&path)).unwrap();
    assert_eq!(now["more"], 1);
    assert!(labels(&app).contains(&"Added meanwhile".into()));
}
#[test]
fn a_list_that_cannot_be_written_says_why_and_is_left_alone() {
    let desk = Desk::new();
    let (mut app, _, dir) = imported(&desk);
    let path = dir.join("library.json");
    let before = text_of(&path);
    focus_folder(&mut app, "book-sea");
    let open = fs::metadata(&path).unwrap().permissions();
    let mut held = open.clone();
    held.set_readonly(true);
    fs::set_permissions(&path, held).unwrap();
    shift_f10(&mut app);
    assert_eq!(labels(&app), ["Close"]);
    assert!(matches!(&app.ask,
        Some(Ask::Actions { failed: Some(why), .. }) if why.contains("read-only")));
    let _ = app.view();
    press(&mut app, Named::Enter);
    assert_eq!(focused(&app), "The Sea");
    fs::set_permissions(&path, open).unwrap();
    assert_eq!(text_of(&path), before);

    // Without NeoFlash's mark it is for reading only.
    fs::remove_file(dir.join("neoflash-copy.txt")).unwrap();
    shift_f10(&mut app);
    assert_eq!(labels(&app), ["Close"]);
    assert_eq!(text_of(&path), before);
}
#[test]
fn a_book_that_left_the_list_meanwhile_is_not_listed_again() {
    let desk = Desk::new();
    let (mut app, _, dir) = imported(&desk);
    focus_folder(&mut app, "book-sea");
    shift_f10(&mut app);
    let path = dir.join("library.json");
    let changed = text_of(&path).replace("\"book-sea\"", "");
    fs::write(&path, &changed).unwrap();
    press(&mut app, Named::Enter);
    assert!(matches!(
        &app.ask,
        Some(Ask::Actions {
            failed: Some(_),
            ..
        })
    ));
    assert_eq!(text_of(&path), changed);
}
#[test]
fn a_bound_shelf_keeps_its_books() {
    let desk = Desk::new();
    let (mut app, _, dir) = imported(&desk);
    let path = dir.join("library.json");
    let mut list: serde_json::Value = serde_json::from_str(&text_of(&path)).unwrap();
    list["shelves"][1]["binding"] = serde_json::json!({ "bound": true });
    fs::write(&path, list.to_string()).unwrap();
    app.enter_shelf();
    focus_folder(&mut app, "book-sea");
    shift_f10(&mut app);
    assert_eq!(labels(&app), ["Close"]);
}
#[test]
fn a_text_file_moves_without_its_file_or_the_list_changing() {
    let desk = Desk::new();
    let file = desk.file("one.txt", "1");
    let mut app = desk.launch();
    open(&mut app, &file);
    let _ = app.update(Msg::Shelf);
    let list = text_of(&desk.settings().join("bookshelf"));
    shift_f10(&mut app);
    press(&mut app, Named::Enter);
    assert_eq!(focused(&app), "one");
    assert_eq!(shelf_of(&app, "one"), "Completed");
    assert_eq!(text_of(&file), "1");
    assert_eq!(text_of(&desk.settings().join("bookshelf")), list);
    // A file that is gone keeps its shelf and can still be moved.
    fs::remove_file(&file).unwrap();
    let mut app = desk_relaunch(&desk, app);
    let _ = app.update(Msg::Shelf);
    assert_eq!(shelf_of(&app, "one"), "Completed");
    shift_f10(&mut app);
    choose(&mut app, "Return to Works in Progress");
    assert_eq!(shelf_of(&app, "one"), "Works in Progress");
    assert!(!text_of(&desk.settings().join("shelves")).contains("one.txt"));

    // A damaged list of places is never written over.
    let places = desk.settings().join("shelves");
    fs::write(&places, "{").unwrap();
    shift_f10(&mut app);
    assert!(matches!(
        &app.ask,
        Some(Ask::Actions {
            failed: Some(_),
            ..
        })
    ));
    assert_eq!(text_of(&places), "{");
}
#[test]
fn a_second_window_offers_no_move() {
    let desk = Desk::new();
    let (_first, ..) = imported(&desk);
    let mut second = App::detached(Some(&desk.settings()));
    focus_folder(&mut second, "book-sea");
    let at = second.controls()[second.focus.unwrap()].1.clone();
    assert!(!second.caption(&at).contains("Shift+F10"));
    shift_f10(&mut second);
    assert!(second.ask.is_none());
}
#[test]
fn malayalam_words_take_the_malayalam_font_wherever_they_are_written() {
    let rachana = Font::with_name("Rachana");
    assert_eq!(face("എന്റെ എഴുത്ത്"), Some(rachana));
    assert_eq!(face("Move to… കവിത"), Some(rachana));
    assert_eq!(face("Completed"), None);
}
fn on_shelf_name(app: &mut App, name: &str) {
    assert!(app.focus_on(|msg| matches!(msg, Msg::ShelfName(known) if known == name)));
}
fn shelf_names(app: &App) -> Vec<String> {
    app.combined().into_iter().map(|shelf| shelf.name).collect()
}
fn type_name(app: &mut App, name: &str) {
    let _ = app.update(Msg::Typed(0, name.into()));
}
// Makes a shelf from the button in the header.
fn new_shelf(app: &mut App, name: &str) {
    assert!(app.focus_on(|msg| matches!(msg, Msg::NewShelf)));
    press(app, Named::Enter);
    type_name(app, name);
    press(app, Named::Enter);
}
fn rename(app: &mut App, from: &str, to: &str) {
    on_shelf_name(app, from);
    press(app, Named::Enter);
    choose(app, "Rename shelf");
    type_name(app, to);
    press(app, Named::Enter);
}
fn failed_with(app: &App) -> String {
    match &app.ask {
        Some(
            Ask::ShelfName { failed, .. }
            | Ask::ShelfActions { failed, .. }
            | Ask::DeleteShelf { failed, .. },
        ) => failed.clone().unwrap_or_default(),
        _ => String::new(),
    }
}

#[test]
fn a_new_shelf_is_made_by_the_keys_and_waits_for_a_composed_name() {
    let desk = Desk::new();
    let mut app = desk.launch();
    let _ = app.update(Msg::Shelf);
    assert!(app.focus_on(|msg| matches!(msg, Msg::NewShelf)));
    press(&mut app, Named::Enter);
    assert_eq!(app.field(), Some("shelf-name"));
    let _ = app.view();
    press(&mut app, Named::Enter);
    assert_eq!(failed_with(&app), "A shelf needs a name");
    type_name(&mut app, "കവിത");
    let _ = app.update(Msg::Composing(true));
    press(&mut app, Named::Enter);
    assert!(matches!(app.ask, Some(Ask::ShelfName { .. })));
    let _ = app.update(Msg::Composing(false));
    press(&mut app, Named::Enter);
    assert!(app.ask.is_none());
    assert_eq!(focused(&app), "കവിത");
    let _ = app.view();
    assert_eq!(
        shelf_names(&app),
        ["Works in Progress", "Completed", "കവിത"]
    );
    new_shelf(&mut app, "കവിത");
    assert_eq!(failed_with(&app), "There is already a shelf with that name");
    press(&mut app, Named::Escape);
    assert_eq!(focused(&app), "New shelf");
    let mut app = desk_relaunch(&desk, app);
    let _ = app.update(Msg::Shelf);
    assert_eq!(
        shelf_names(&app),
        ["Works in Progress", "Completed", "കവിത"]
    );
}
#[test]
fn move_to_a_new_shelf_makes_it_and_moves_the_book() {
    let desk = Desk::new();
    let (mut app, _, dir) = imported(&desk);
    let book = listing(&dir.join("book-sea"));
    focus_folder(&mut app, "book-sea");
    shift_f10(&mut app);
    choose(&mut app, "Move to…");
    assert_eq!(
        labels(&app),
        ["Completed", "The Orchard", "New shelf", "Cancel"]
    );
    choose(&mut app, "New shelf");
    type_name(&mut app, "Poems");
    press(&mut app, Named::Enter);
    assert!(app.ask.is_none());
    assert_eq!(focused(&app), "The Sea");
    assert_eq!(shelf_of(&app, "The Sea"), "Poems");
    assert!(text_of(&dir.join("library.json")).contains("Poems"));
    assert!(listing(&dir.join("book-sea")) == book);
}
#[test]
fn the_defaults_are_moved_but_never_renamed_or_deleted() {
    let desk = Desk::new();
    let (mut app, ..) = imported(&desk);
    on_shelf_name(&mut app, "Works in Progress");
    shift_f10(&mut app);
    assert_eq!(labels(&app), ["Move shelf down", "Cancel"]);
    let _ = app.view();
    press(&mut app, Named::Escape);
    assert_eq!(focused(&app), "Works in Progress");
    on_shelf_name(&mut app, "The Orchard");
    press(&mut app, Named::Enter);
    assert_eq!(
        labels(&app),
        ["Rename shelf", "Move shelf up", "Delete shelf", "Cancel"]
    );
}
#[test]
fn shelf_order_survives_a_restart() {
    let desk = Desk::new();
    let (mut app, ..) = imported(&desk);
    on_shelf_name(&mut app, "The Orchard");
    shift_f10(&mut app);
    choose(&mut app, "Move shelf up");
    assert!(app.ask.is_none());
    assert_eq!(focused(&app), "The Orchard");
    let moved = ["Works in Progress", "The Orchard", "Completed"];
    assert_eq!(shelf_names(&app), moved);
    let mut app = desk_relaunch(&desk, app);
    let _ = app.update(Msg::Shelf);
    assert_eq!(shelf_names(&app), moved);
}
#[test]
fn a_rename_that_reaches_one_library_says_so_and_can_be_finished() {
    let desk = Desk::new();
    let (mut app, ..) = imported(&desk);
    let source = desk.root.path().join("NEO Library");
    let parent = desk.root.path().join("copies");
    import(&mut app, &source, &parent);
    let first = parent.join("NEO Library").join("library.json");
    let second = parent.join("NEO Library 2").join("library.json");
    let open = fs::metadata(&second).unwrap().permissions();
    let mut held = open.clone();
    held.set_readonly(true);
    fs::set_permissions(&second, held).unwrap();
    rename(&mut app, "The Orchard", "Poems");
    let why = failed_with(&app);
    assert!(why.contains("NEO Library 2"), "{why}");
    assert!(text_of(&first).contains("Poems"));
    assert!(text_of(&second).contains("The Orchard"));
    press(&mut app, Named::Escape);
    let names = shelf_names(&app);
    assert!(names.contains(&"Poems".into()) && names.contains(&"The Orchard".into()));
    fs::set_permissions(&second, open).unwrap();
    // Also after a restart, the same rename finishes the work.
    let mut app = desk_relaunch(&desk, app);
    let _ = app.update(Msg::Shelf);
    rename(&mut app, "The Orchard", "Poems");
    assert!(app.ask.is_none(), "{}", failed_with(&app));
    assert_eq!(focused(&app), "Poems");
    assert!(text_of(&second).contains("Poems"));
    assert!(!shelf_names(&app).contains(&"The Orchard".into()));
}
#[test]
fn a_deleted_shelf_leaves_every_book_and_file_on_disk() {
    let desk = Desk::new();
    let (mut app, _, dir) = imported(&desk);
    let file = desk.file("one.txt", "1");
    open(&mut app, &file);
    let _ = app.update(Msg::Shelf);
    shift_f10(&mut app);
    choose(&mut app, "Move to…");
    choose(&mut app, "The Orchard");
    let folders = |dir: &Path| {
        [
            listing(&dir.join("book-salt")),
            listing(&dir.join("book-rain")),
        ]
    };
    let before = folders(&dir);
    on_shelf_name(&mut app, "The Orchard");
    shift_f10(&mut app);
    choose(&mut app, "Delete shelf");
    assert_eq!(labels(&app), ["Cancel", "Delete shelf"]);
    assert_eq!(focused(&app), "Cancel");
    let _ = app.view();
    choose(&mut app, "Delete shelf");
    assert!(app.ask.is_none(), "{}", failed_with(&app));
    assert_eq!(shelf_names(&app), ["Works in Progress", "Completed"]);
    for book in ["one", "Salt and Cedar", "മഴ", "The Sea"] {
        assert_eq!(shelf_of(&app, book), "Works in Progress");
    }
    assert!(folders(&dir) == before);
    assert_eq!(text_of(&file), "1");
    assert!(!text_of(&dir.join("library.json")).contains("The Orchard"));
}
#[test]
fn a_damaged_note_or_a_second_window_changes_no_shelf() {
    let desk = Desk::new();
    let (mut app, _, dir) = imported(&desk);
    let list = text_of(&dir.join("library.json"));
    let note = desk.settings().join("shelves");
    fs::write(&note, "{").unwrap();
    rename(&mut app, "The Orchard", "Poems");
    assert!(!failed_with(&app).is_empty());
    assert_eq!(text_of(&note), "{");
    assert_eq!(text_of(&dir.join("library.json")), list);

    let mut second = App::detached(Some(&desk.settings()));
    assert!(!labels(&second).contains(&"New shelf".into()));
    on_shelf_name(&mut second, "The Orchard");
    press(&mut second, Named::Enter);
    shift_f10(&mut second);
    assert!(second.ask.is_none());
}
fn item(app: &App, title: &str) -> Item {
    let mut all = app.controls().into_iter();
    let found = all.find(|(label, _)| label == title).expect(title);
    app.item_of(&found.1).expect(title)
}
// Takes hold of a cover or a shelf's name and pulls it, as the mouse does.
fn pull(app: &mut App, what: Dragged) {
    let _ = app.update(Msg::ShelfPoint(what, true));
    let _ = app.update(Msg::Pressed);
    let _ = app.update(Msg::Drag(iced::Point::new(50., 50.)));
    let _ = app.update(Msg::Drag(iced::Point::new(50., 80.)));
}
fn drop_on(app: &mut App, what: Dragged, place: Option<usize>) {
    pull(app, what);
    if let Some(place) = place {
        let _ = app.update(Msg::ShelfOver(place, true));
    }
    let _ = app.view();
    let _ = app.update(Msg::Drop);
}

#[test]
fn a_book_or_file_dragged_to_another_shelf_moves() {
    let desk = Desk::new();
    let (mut app, _, dir) = imported(&desk);
    let folder = listing(&dir.join("book-sea"));
    let sea = Dragged::Book(item(&app, "The Sea"));
    drop_on(&mut app, sea, Some(2));
    assert!(app.ask.is_none() && app.screen == Screen::Shelf);
    assert_eq!(shelf_of(&app, "The Sea"), "The Orchard");
    assert_eq!(focused(&app), "The Sea");
    assert!(listing(&dir.join("book-sea")) == folder);
    let file = desk.file("one.txt", "1");
    open(&mut app, &file);
    let _ = app.update(Msg::Shelf);
    let one = Dragged::Book(item(&app, "one"));
    drop_on(&mut app, one, Some(1));
    assert_eq!(shelf_of(&app, "one"), "Completed");
    assert_eq!(text_of(&file), "1");
}
#[test]
fn a_drop_that_goes_nowhere_writes_nothing() {
    let desk = Desk::new();
    let (app, _, dir) = imported(&desk);
    let file = dir.join("library.json");
    // A shelf NEO made one book of takes no more.
    let mut list: serde_json::Value = serde_json::from_str(&text_of(&file)).unwrap();
    let bound =
        serde_json::json!({ "name": "Trilogy", "bookIds": [], "binding": { "bound": true } });
    list["shelves"].as_array_mut().unwrap().push(bound);
    fs::write(&file, list.to_string()).unwrap();
    let mut app = desk_relaunch(&desk, app);
    let _ = app.update(Msg::Shelf);
    let before = text_of(&file);
    let place = |name: &str| shelf_names(&app).iter().position(|known| known == name);
    let (own, bound) = (place("Works in Progress"), place("Trilogy"));
    let sea = Dragged::Book(item(&app, "The Sea"));
    for to in [own, bound, None] {
        drop_on(&mut app, sea.clone(), to);
        assert!(app.ask.is_none() && app.shelf_held.is_none());
    }
    // Over a shelf and out of it again.
    pull(&mut app, sea.clone());
    let _ = app.update(Msg::ShelfOver(1, true));
    let _ = app.update(Msg::ShelfOver(1, false));
    let _ = app.update(Msg::Drop);
    // Escape lets go, and the release after it does nothing.
    pull(&mut app, sea);
    let _ = app.update(Msg::ShelfOver(1, true));
    press(&mut app, Named::Escape);
    assert!(app.shelf_held.is_none() && app.screen == Screen::Shelf);
    let _ = app.update(Msg::Drop);
    assert_eq!(text_of(&file), before);
    assert!(!desk.settings().join("shelves").exists());
}
#[test]
fn a_click_still_opens_and_a_drag_opens_nothing() {
    let desk = Desk::new();
    let (mut app, ..) = imported(&desk);
    let sea = item(&app, "The Sea");
    let Item::Book(id, folder) = sea.clone() else {
        panic!("The Sea is a book")
    };
    // The button reports its click before the release is heard.
    pull(&mut app, Dragged::Book(sea.clone()));
    let _ = app.update(Msg::OpenCopied(id, folder.clone()));
    assert!(app.screen == Screen::Shelf);
    let _ = app.update(Msg::Drop);
    let _ = app.update(Msg::ShelfPoint(Dragged::Book(sea), true));
    let _ = app.update(Msg::Pressed);
    let _ = app.update(Msg::Drag(iced::Point::new(50., 50.)));
    let _ = app.update(Msg::Drag(iced::Point::new(52., 53.)));
    let _ = app.update(Msg::OpenCopied(id, folder));
    let _ = app.update(Msg::Drop);
    assert!(app.screen != Screen::Shelf && app.shelf_held.is_none());
}
#[test]
fn a_shelf_dropped_on_another_takes_its_place() {
    let desk = Desk::new();
    let (mut app, ..) = imported(&desk);
    drop_on(&mut app, Dragged::Shelf("The Orchard".into()), Some(0));
    let up = ["The Orchard", "Works in Progress", "Completed"];
    assert_eq!(shelf_names(&app), up);
    assert_eq!(focused(&app), "The Orchard");
    drop_on(&mut app, Dragged::Shelf("The Orchard".into()), Some(0));
    assert_eq!(shelf_names(&app), up);
    drop_on(&mut app, Dragged::Shelf("The Orchard".into()), Some(2));
    let down = ["Works in Progress", "Completed", "The Orchard"];
    assert_eq!(shelf_names(&app), down);
    let mut app = desk_relaunch(&desk, app);
    let _ = app.update(Msg::Shelf);
    assert_eq!(shelf_names(&app), down);
}
#[test]
fn a_second_window_or_a_dialog_takes_hold_of_nothing() {
    let desk = Desk::new();
    let (mut app, ..) = imported(&desk);
    let sea = Dragged::Book(item(&app, "The Sea"));
    on_shelf_name(&mut app, "The Orchard");
    press(&mut app, Named::Enter);
    pull(&mut app, sea.clone());
    assert!(app.shelf_held.is_none());
    let mut second = App::detached(Some(&desk.settings()));
    let _ = second.update(Msg::Shelf);
    pull(&mut second, sea);
    pull(&mut second, Dragged::Shelf("The Orchard".into()));
    assert!(second.shelf_held.is_none());
}
// The seeds asked for, as if no picture had been painted yet.
fn asked(app: &mut App) -> Vec<String> {
    app.covers.clear();
    let mut seeds = app.wanted_covers();
    seeds.sort();
    seeds
}
#[test]
fn covers_are_asked_for_once() {
    let desk = Desk::new();
    let (mut app, _, dir) = imported(&desk);
    for folder in ["book-rain", "book-sea"] {
        crate::neo::tests::put(&dir, &format!("{folder}/book.json"), r#"{"title":"Rain"}"#);
    }
    app.enter_shelf();
    assert_eq!(asked(&mut app), ["book-rain", "book-salt", "book-sea"]);
    assert!(app.wanted_covers().is_empty());
}
#[test]
fn a_painted_cover_is_kept_and_an_old_scale_is_not() {
    let desk = Desk::new();
    let (mut app, _, _) = imported(&desk);
    app.covers.clear();
    app.wanted_covers();
    let (width, height) = app.art_size();
    assert_eq!((width, height), (142, 204));
    let pixels = crate::covers::paint("book-sea", width, height);
    let _ = app.update(Msg::Painted("book-sea".into(), 1.0, pixels.clone()));
    assert!(app.covers["book-sea"].is_some());
    let _ = app.update(Msg::Painted("book-rain".into(), 2.0, pixels));
    assert!(app.covers["book-rain"].is_none());
}
#[test]
fn a_new_scale_paints_again() {
    let desk = Desk::new();
    let (mut app, _, _) = imported(&desk);
    app.covers.clear();
    let first = app.wanted_covers().len();
    let _ = app.update(Msg::Scaled(1.5));
    assert_eq!(app.art_size(), (213, 306));
    // The update itself asks again, for every book.
    assert_eq!(app.covers.len(), first);
    assert!(app.covers.values().all(Option::is_none));
}
#[test]
fn a_missing_file_has_no_picture() {
    let desk = Desk::new();
    let path = desk.file("notes/song.txt", "words");
    let mut app = desk.launch();
    open(&mut app, &path);
    app.enter_shelf();
    let id = app.library.books().next().unwrap().0;
    assert_eq!(
        app.seed(&Item::File(id)).as_deref(),
        app.library.path(id).and_then(Path::to_str)
    );
    fs::remove_file(&path).unwrap();
    app.enter_shelf();
    assert_eq!(app.seed(&Item::File(id)), None);
    assert!(asked(&mut app).is_empty());
}
#[test]
fn words_stay_readable_on_any_art() {
    // The palest art there can be, seen through the plate.
    let linear = |value: f32| {
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    let light = |c: Color| 0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b);
    let under = 1. - art::PLATE;
    let ground = light(Color::from_rgb(under, under, under));
    assert!((light(CREAM) + 0.05) / (ground + 0.05) >= 4.5);
}
fn seed_of(app: &App, id: BookId, folder: &str) -> String {
    app.seed(&Item::Book(id, folder.into())).unwrap()
}
fn new_cover(app: &mut App, folder: &str) {
    focus_folder(app, folder);
    shift_f10(app);
    choose(app, "Cover…");
    choose(app, "New cover");
}
#[test]
fn new_cover_is_offered_where_it_can_be_kept() {
    let desk = Desk::new();
    let (mut app, _, dir) = imported(&desk);
    focus_folder(&mut app, "book-sea");
    shift_f10(&mut app);
    let all = labels(&app);
    assert_eq!(all[all.len() - 2..], ["Cover…", "Cancel"]);
    press(&mut app, Named::Escape);
    // A library for reading only.
    fs::remove_file(dir.join("neoflash-copy.txt")).unwrap();
    shift_f10(&mut app);
    assert_eq!(labels(&app), ["Close"]);
    press(&mut app, Named::Escape);
    let path = desk.file("notes/song.txt", "words");
    open(&mut app, &path);
    app.enter_shelf();
    let id = app.library.books().next().unwrap().0;
    app.open_actions(Item::File(id));
    assert!(labels(&app).contains(&"New cover".into()));
    press(&mut app, Named::Escape);
    fs::remove_file(&path).unwrap();
    app.enter_shelf();
    app.open_actions(Item::File(id));
    assert!(!labels(&app).contains(&"New cover".into()));
}
#[test]
fn a_new_cover_survives_restart_move_and_typing() {
    let desk = Desk::new();
    let (mut app, id, _) = imported(&desk);
    assert_eq!(seed_of(&app, id, "book-salt"), "book-salt");
    new_cover(&mut app, "book-salt");
    assert!(app.ask.is_none() && app.screen == Screen::Shelf);
    assert!(matches!(&app.controls()[app.focus.unwrap()].1,
        Msg::OpenCopied(_, folder) if folder == "book-salt"));
    assert_eq!(seed_of(&app, id, "book-salt"), "book-salt:1");
    assert!(app.covers.contains_key("book-salt:1"));
    shift_f10(&mut app);
    choose(&mut app, "Mark as completed");
    read(&mut app, id, "book-salt");
    type_in(&mut app, "more words ");
    let _ = app.update(Msg::Save);
    let _ = app.update(Msg::Close);
    drop(app);
    let mut app = desk.launch();
    app.enter_shelf();
    let id = app.library.copies().next().unwrap().0;
    assert_eq!(seed_of(&app, id, "book-salt"), "book-salt:1");
}
#[test]
fn locate_keeps_the_shelf_and_the_cover() {
    let desk = Desk::new();
    let old = desk.file("notes/song.txt", "words");
    let mut app = desk.launch();
    open(&mut app, &old);
    app.enter_shelf();
    let id = app.library.books().next().unwrap().0;
    let seed = app.seed(&Item::File(id)).unwrap();
    app.open_actions(Item::File(id));
    choose(&mut app, "Mark as completed");
    let new = desk.root.path().join("notes/ferry.txt");
    fs::rename(&old, &new).unwrap();
    app.enter_shelf();
    app.locate(id, |_| Some(new.clone()));
    app.enter_shelf();
    assert_eq!(shelf_of(&app, "ferry"), "Completed");
    assert_eq!(app.seed(&Item::File(id)), Some(seed));
}
#[test]
fn a_cover_that_cannot_be_saved_says_so() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    let file = dir.join("book-sea/book.json");
    let mut permissions = fs::metadata(&file).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&file, permissions).unwrap();
    new_cover(&mut app, "book-sea");
    let failed = match &app.ask {
        Some(Ask::Actions { failed, .. }) => failed.clone().unwrap(),
        _ => panic!("no message"),
    };
    assert!(failed.starts_with("Cover not changed. "), "{failed}");
    assert_eq!(seed_of(&app, id, "book-sea"), "book-sea");
}
// Gives the book in the copy a picture, as NEO would.
fn pictured(app: &mut App, dir: &Path, folder: &str) -> (String, PathBuf) {
    let file = dir.join(folder).join("cover-7.png");
    ::image::RgbImage::from_pixel(30, 40, ::image::Rgb([200, 0, 0]))
        .save(&file)
        .unwrap();
    let list = dir.join(folder).join("book.json");
    let mut meta: serde_json::Value = serde_json::from_slice(&fs::read(&list).unwrap()).unwrap();
    meta["coverImage"] = "cover-7.png".into();
    fs::write(&list, meta.to_string()).unwrap();
    app.enter_shelf();
    let key = asked(app).into_iter().find(|key| key.starts_with('\0'));
    (key.unwrap(), file)
}
#[test]
fn a_pictured_book_shows_no_title() {
    let desk = Desk::new();
    let (mut app, _, dir) = imported(&desk);
    let (key, file) = pictured(&mut app, &dir, "book-sea");
    assert_eq!(key, format!("\0{}", file.display()));
    assert!(crate::studio::tests::drawn(&app).contains(&"The Sea".to_string()));
    let (width, height) = app.art_size();
    let pixels = crate::pictures::read(&file, width, height).unwrap();
    let _ = app.update(Msg::Painted(key.clone(), 1.0, pixels));
    assert!(!crate::studio::tests::drawn(&app).contains(&"The Sea".to_string()));
    // Keys still say which book it is.
    assert!(labels(&app).contains(&"The Sea".into()));
    // Taken away by another program, the cached picture harms nothing.
    fs::remove_file(&file).unwrap();
    app.enter_shelf();
    let _ = crate::studio::tests::drawn(&app);
}
#[test]
fn a_broken_picture_falls_back_to_paint() {
    let desk = Desk::new();
    let (mut app, _, dir) = imported(&desk);
    let (key, _) = pictured(&mut app, &dir, "book-sea");
    let _ = app.update(Msg::Painted(key.clone(), 1.0, Vec::new()));
    assert!(app.covers.contains_key("book-sea"));
    assert!(!app.covers.contains_key(&key));
    assert!(!asked(&mut app).contains(&key));
    assert!(crate::studio::tests::drawn(&app).contains(&"The Sea".to_string()));
}
#[test]
fn covers_are_made_by_several_workers() {
    let desk = Desk::new();
    let file = desk.file("broken.png", "not a picture");
    let mut wanted: Vec<_> = (0..9).map(|n| format!("book-{n}")).collect();
    wanted.push(format!("\0{}", file.display()));
    let made = art::make(wanted.clone(), 14, 20);
    let mut made: Vec<_> = iced::futures::executor::block_on_stream(made).collect();
    made.sort();
    wanted.sort();
    let keys: Vec<_> = made.iter().map(|(key, _)| key.clone()).collect();
    assert_eq!(keys, wanted);
    for (key, pixels) in made {
        let length = if key.starts_with('\0') {
            0
        } else {
            14 * 20 * 4
        };
        assert_eq!(pixels.len(), length, "{key:?}");
    }
}
// The labels of a book's Cover… list.
fn cover_list(app: &mut App, folder: &str) -> Vec<String> {
    focus_folder(app, folder);
    shift_f10(app);
    choose(app, "Cover…");
    labels(app)
}
fn photo(desk: &Desk, name: &str) -> PathBuf {
    let file = desk.root.path().join(name);
    ::image::RgbImage::from_pixel(30, 40, ::image::Rgb([0, 0, 200]))
        .save(&file)
        .unwrap();
    file
}
fn meta_of(dir: &Path, folder: &str) -> serde_json::Value {
    serde_json::from_slice(&fs::read(dir.join(folder).join("book.json")).unwrap()).unwrap()
}
#[test]
fn a_book_offers_its_cover_choices() {
    let desk = Desk::new();
    let (mut app, _, dir) = imported(&desk);
    let none = cover_list(&mut app, "book-sea");
    assert_eq!(none, ["Set cover art…", "New cover", "Cancel"]);
    press(&mut app, Named::Escape);
    assert!(app.ask.is_none());
    cover_list(&mut app, "book-sea");
    let source = photo(&desk, "a.png");
    app.choose_art(|| Some(source.clone()));
    let shown = cover_list(&mut app, "book-sea");
    assert_eq!(
        shown,
        [
            "Replace cover art…",
            "New cover",
            "Remove cover art",
            "Cancel"
        ]
    );
    choose(&mut app, "New cover");
    let hidden = cover_list(&mut app, "book-sea");
    assert_eq!(
        hidden,
        [
            "Replace cover art…",
            "New cover",
            "Show your cover art",
            "Remove cover art",
            "Cancel"
        ]
    );
    press(&mut app, Named::Escape);
    // A library for reading only offers no change.
    fs::remove_file(dir.join("neoflash-copy.txt")).unwrap();
    focus_folder(&mut app, "book-sea");
    shift_f10(&mut app);
    assert_eq!(labels(&app), ["Close"]);
}
#[test]
fn choosing_a_picture_shows_it_after_restart() {
    let desk = Desk::new();
    let (mut app, _, dir) = imported(&desk);
    let source = photo(&desk, "a.jpg");
    cover_list(&mut app, "book-sea");
    app.choose_art(|| Some(source.clone()));
    assert!(app.ask.is_none() && app.screen == Screen::Shelf);
    assert!(matches!(&app.controls()[app.focus.unwrap()].1,
        Msg::OpenCopied(_, folder) if folder == "book-sea"));
    let name = meta_of(&dir, "book-sea")["coverImage"].clone();
    let name = name.as_str().unwrap().to_owned();
    assert!(
        name.starts_with("cover-") && name.ends_with(".jpg"),
        "{name}"
    );
    drop(app);
    let mut app = desk.launch();
    app.enter_shelf();
    let keys = asked(&mut app);
    let file = dir.join("book-sea").join(&name);
    assert!(keys.contains(&format!("\0{}", file.display())), "{keys:?}");
}
#[test]
fn a_cancelled_or_refused_choice_changes_nothing() {
    let desk = Desk::new();
    let (mut app, _, dir) = imported(&desk);
    let list = dir.join("book-sea/book.json");
    let before = text_of(&list);
    cover_list(&mut app, "book-sea");
    app.choose_art(|| None);
    assert!(labels(&app).contains(&"Set cover art…".into()));
    let words = desk.file("words.png", "words");
    app.choose_art(|| Some(words.clone()));
    let failed = match &app.ask {
        Some(Ask::Actions { failed, .. }) => failed.clone().unwrap(),
        _ => panic!("no message"),
    };
    assert_eq!(
        failed,
        "Cover not changed. The file is not a PNG, JPEG or WebP picture."
    );
    assert_eq!(text_of(&list), before);
}
#[test]
fn new_cover_hides_and_show_brings_back() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    let source = photo(&desk, "a.png");
    cover_list(&mut app, "book-sea");
    app.choose_art(|| Some(source.clone()));
    let name = meta_of(&dir, "book-sea")["coverImage"].clone();
    cover_list(&mut app, "book-sea");
    choose(&mut app, "New cover");
    let meta = meta_of(&dir, "book-sea");
    assert_eq!(meta["coverMode"], "abstract");
    assert_eq!(meta["coverImage"], name);
    assert_eq!(meta["neoflashCover"], "book-sea:1");
    let item = Item::Book(id, "book-sea".into());
    assert_eq!(app.art_key(&item).unwrap(), "book-sea:1");
    cover_list(&mut app, "book-sea");
    choose(&mut app, "Show your cover art");
    assert_eq!(meta_of(&dir, "book-sea")["coverMode"], "image");
    assert!(app.art_key(&item).unwrap().starts_with('\0'));
}
#[test]
fn removing_asks_first() {
    let desk = Desk::new();
    let (mut app, _, dir) = imported(&desk);
    let source = photo(&desk, "a.png");
    cover_list(&mut app, "book-sea");
    app.choose_art(|| Some(source.clone()));
    let name = meta_of(&dir, "book-sea")["coverImage"].clone();
    let file = dir.join("book-sea").join(name.as_str().unwrap());
    cover_list(&mut app, "book-sea");
    choose(&mut app, "Remove cover art");
    assert_eq!(labels(&app), ["Cancel", "Remove cover art"]);
    assert_eq!(focused(&app), "Cancel");
    assert!(crate::studio::tests::drawn(&app).contains(
        &"Deletes the image from the book folder. Your own file is not touched.".to_string()
    ));
    press(&mut app, Named::Enter);
    assert!(app.ask.is_none() && file.exists());
    cover_list(&mut app, "book-sea");
    choose(&mut app, "Remove cover art");
    choose(&mut app, "Remove cover art");
    assert!(app.ask.is_none() && !file.exists() && source.exists());
    assert_eq!(
        meta_of(&dir, "book-sea")["coverImage"],
        serde_json::Value::Null
    );
}
