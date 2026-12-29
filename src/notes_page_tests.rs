use super::*;
use crate::{
    aside::tests::{begin, read_only, said, select},
    chapters::fault,
    neo::tests::{listing, put},
    shelf::tests::{Desk as Place, desk_relaunch, imported, labels, open, read, run, type_in},
    studio::tests::drawn,
    versions::tests::press,
};
use iced::widget::text_editor::{Edit, Motion};
use menu::Menu;
use std::fs;

fn act(app: &mut App, act: Act) {
    let _ = app.update(Msg::Notes(act));
}
fn desk(app: &App) -> &Desk {
    app.notes.as_ref().unwrap()
}
fn words(app: &App) -> String {
    desk(app).editor.text()
}
fn caret(app: &App) -> (usize, usize) {
    let at = desk(app).editor.content.cursor().position;
    (at.line, at.column)
}
fn stored(book: &Path) -> String {
    fs::read_to_string(book.join("notes.html")).unwrap()
}
fn autosave(app: &mut App) {
    let _ = app.tick(app.due.unwrap());
}
fn enter(app: &mut App) {
    let _ = app.update(Msg::Edit(Action::Edit(Edit::Enter)));
}
// The buttons, without the rows of the list.
fn buttons(app: &App) -> Vec<String> {
    labels(app).split_off(app.notes_rows().len())
}
fn drafted(app: &App) -> bool {
    app.store.as_ref().unwrap().read().unwrap().is_some()
}
fn mark(book: &Path) -> PathBuf {
    book.parent().unwrap().join(import::MARK)
}
fn shows(app: &App, words: &str) -> bool {
    drawn(app).iter().any(|line| line.contains(words))
}
fn menu(app: &App, menu: Menu) -> Vec<&'static str> {
    app.items(menu).into_iter().map(|item| item.label).collect()
}
// Everything in the book but its notes, by name.
fn story(book: &Path) -> Vec<(PathBuf, Option<Vec<u8>>)> {
    let all = listing(book).into_iter();
    let all = all.filter(|(name, _)| !name.to_string_lossy().starts_with("notes"));
    all.map(|(name, file)| (name, file.map(|(data, _)| data)))
        .collect()
}

#[test]
fn notes_never_reach_the_story() {
    let place = Place::new();
    let (mut app, book) = begin(&place);
    let _ = app.update(Msg::Goals);
    let _ = app.update(Msg::Typed(2, "50".into()));
    let _ = app.update(Msg::SprintStart);
    type_in(&mut app, "One ");
    // The story is saved before Notes opens.
    act(&mut app, Act::Open);
    assert!(app.screen == Screen::Notes && app.typing() && !app.dirty);
    let (before, text) = (story(&book), app.editor.text());
    let counts = |app: &App| {
        let sprint = app.sprint().map(|sprint| sprint.written);
        (app.words(), app.today(), sprint)
    };
    let had = counts(&app);
    assert_eq!((had.1, had.2), (1, Some(1)));
    assert!(!book.join("notes.html").exists(), "opening writes nothing");
    type_in(&mut app, "Ask Appu about the tide");
    assert!(desk(&app).dirty && !app.dirty && drafted(&app) == app.due.is_none());
    autosave(&mut app);
    assert_eq!(stored(&book), "<p>Ask Appu about the tide</p>");
    assert!(!desk(&app).dirty && !drafted(&app));
    // Every way to change the page.
    let _ = app.update(Msg::Undo);
    assert_eq!(words(&app), "");
    let _ = app.update(Msg::Redo);
    let _ = app.update(Msg::SelectAll);
    let _ = app.update(Msg::Style(Style::Bold));
    let _ = app.update(Msg::Cut);
    assert_eq!(words(&app), "");
    let _ = app.update(Msg::Pasted(Some("Ask Appu".into())));
    let _ = app.update(Msg::Edit(Action::Edit(Edit::Insert('!'))));
    enter(&mut app);
    let _ = app.update(Msg::Edit(Action::Edit(Edit::Backspace)));
    assert_eq!(words(&app), "Ask Appu!");
    autosave(&mut app);
    assert_eq!((counts(&app), app.editor.text()), (had, text.clone()));
    assert!(story(&book) == before);
    press(&mut app, Named::Escape);
    assert!(app.screen == Screen::Page && app.typing());
    // Undo there is the story's own.
    let kept = stored(&book);
    let _ = app.update(Msg::Undo);
    assert!(app.editor.text() != text && stored(&book) == kept);
    assert_eq!(app.today(), 0);
    let _ = app.update(Msg::Redo);
    assert!(app.editor.text() == text && counts(&app) == had);
}
#[test]
fn an_interrupted_page_returns_to_notes() {
    let place = Place::new();
    let (mut app, book) = begin(&place);
    put(&book, "notes.html", "<p>Tide</p>");
    act(&mut app, Act::Open);
    type_in(&mut app, "\u{d2e}\u{d34} Meera ");
    for _ in 0.."Meera ".len() + 1 {
        let _ = app.update(Msg::Edit(Action::Move(Motion::Left)));
    }
    assert_eq!(caret(&app), (0, 6));
    // The computer goes off while the page is written.
    fault::stop_at(0, true);
    autosave(&mut app);
    assert!(fault::clear());
    assert_eq!(stored(&book), "<p>Tide</p>");
    let mut app = desk_relaunch(&place, app);
    assert!(app.screen == Screen::Notes && app.typing() && desk(&app).dirty);
    assert_eq!((words(&app), caret(&app)), ("മഴ Meera Tide".into(), (0, 6)));
    assert!(shows(&app, "Recovered draft"));
    assert_eq!(app.book.as_ref().unwrap().current, "c3");
    let _ = app.update(Msg::Edit(Action::Edit(Edit::Insert('!'))));
    let _ = app.update(Msg::Save);
    assert_eq!(stored(&book), "<p>മഴ! Meera Tide</p>");
    assert!(!drafted(&app));
    act(&mut app, Act::Leave);
    assert!(app.screen == Screen::Page && !app.dirty);
    // What reached the file is not brought back again, and the start is the story.
    act(&mut app, Act::Open);
    type_in(&mut app, "x");
    let draft = desk(&app).draft();
    let _ = app.update(Msg::Save);
    app.store.as_ref().unwrap().write(&draft).unwrap();
    let app = desk_relaunch(&place, app);
    assert!(app.screen == Screen::Page && app.notes.is_none() && !drafted(&app));
    assert_eq!(app.book.as_ref().unwrap().current, "c3");
}
#[test]
fn notes_without_their_book_are_not_lost() {
    let place = Place::new();
    let (mut app, book) = begin(&place);
    act(&mut app, Act::Open);
    type_in(&mut app, "Meera knows");
    let draft = desk(&app).draft();
    app.store.as_ref().unwrap().write(&draft).unwrap();
    let away = book.with_file_name("away");
    fs::rename(&book, &away).unwrap();
    let mut app = desk_relaunch(&place, app);
    assert!(app.screen == Screen::Page && app.dirty && app.ask.is_none());
    assert_eq!(app.editor.text(), "Meera knows");
    assert_eq!(app.draft(), draft);
    let path = place.settings().join("notes.txt");
    app.file(Msg::Save, |_| Some(path.clone())).unwrap();
    assert_eq!(fs::read_to_string(path).unwrap(), "Meera knows");
    assert!(app.dirty && app.lost.is_some());
    assert_eq!(app.store.as_ref().unwrap().read().unwrap(), Some(draft));
    fs::rename(&away, &book).unwrap();
    let _ = app.update(Msg::Retry);
    assert!(app.screen == Screen::Notes && !app.dirty && desk(&app).dirty);
    assert_eq!(words(&app), "Meera knows");
    act(&mut app, Act::Leave);
    assert!(stored(&book) == "<p>Meera knows</p>" && app.screen == Screen::Page);
}
#[test]
fn each_page_has_its_own_undo() {
    let place = Place::new();
    let (mut app, book) = begin(&place);
    act(&mut app, Act::Open);
    type_in(&mut app, "Tide");
    let _ = app.update(Msg::Edit(Action::Move(Motion::Left)));
    act(&mut app, Act::Turn(notes::Page::Chapter("c1".into())));
    assert_eq!((&stored(&book)[..], &words(&app)[..]), ("<p>Tide</p>", ""));
    assert!(!app.can_undo());
    let shown = drawn(&app);
    assert!(shown.contains(&"Chapter 1".to_owned()), "{shown:?}");
    // Nothing to undo or redo here, whatever the other page has.
    let _ = app.update(Msg::Undo);
    let _ = app.update(Msg::Redo);
    assert!(words(&app).is_empty() && !desk(&app).dirty);
    type_in(&mut app, "Quay");
    act(&mut app, Act::Turn(notes::Page::Book));
    assert_eq!((&words(&app)[..], caret(&app)), ("Tide", (0, 3)));
    let own = fs::read_to_string(book.join("notes-c1.html")).unwrap();
    assert_eq!(own, "<p>Quay</p>");
    assert!(app.can_undo() && !app.can_redo());
    let _ = app.update(Msg::Undo);
    assert!(words(&app).is_empty() && !app.can_undo() && app.can_redo());
    act(&mut app, Act::Leave);
    assert_eq!(app.editor.text().lines().next(), Some("He waited here."));
    // It is all still there when Notes opens again.
    act(&mut app, Act::Open);
    let _ = app.update(Msg::Redo);
    assert_eq!(words(&app), "Tide");
    act(&mut app, Act::Turn(notes::Page::Chapter("c1".into())));
    let _ = app.update(Msg::Undo);
    assert_eq!(words(&app), "");
    // An empty page without a file keeps its undo too.
    act(&mut app, Act::Turn(notes::Page::Chapter("c2".into())));
    type_in(&mut app, "x");
    let _ = app.update(Msg::Edit(Action::Edit(Edit::Backspace)));
    act(&mut app, Act::Turn(notes::Page::Book));
    act(&mut app, Act::Turn(notes::Page::Chapter("c2".into())));
    let _ = app.update(Msg::Refocused);
    assert!(!book.join("notes-c2.html").exists() && app.can_undo());
    let _ = app.update(Msg::Undo);
    assert_eq!(words(&app), "x");
    // Another book has its own.
    act(&mut app, Act::Leave);
    let owner = app.library.copies().next().unwrap().0;
    read(&mut app, owner, "book-sea");
    act(&mut app, Act::Open);
    assert!(words(&app).is_empty() && desk(&app).page == notes::Page::Book);
    assert!(!app.can_undo() && !app.can_redo());
}
#[test]
fn enter_three_times_is_three_paragraphs() {
    let place = Place::new();
    let (mut app, book) = begin(&place);
    let count = app.book.as_ref().unwrap().book.entries.len();
    act(&mut app, Act::Open);
    type_in(&mut app, "One");
    for _ in 0..3 {
        enter(&mut app);
        let _ = app.update(Msg::EnterReleased);
    }
    type_in(&mut app, "Two");
    let _ = app.update(Msg::Save);
    assert_eq!(words(&app), "One\n\n\nTwo");
    let html = stored(&book);
    assert_eq!(html.matches("<p").count(), 4, "{html}");
    assert!(!html.contains("scene") && !html.contains("<hr"), "{html}");
    assert!(app.screen == Screen::Notes);
    assert_eq!(app.book.as_ref().unwrap().book.entries.len(), count);
}
#[test]
fn notes_that_cannot_be_saved_stay_open() {
    let place = Place::new();
    let (mut app, book) = begin(&place);
    put(&book, "notes.html", "<p>Tide</p>");
    act(&mut app, Act::Open);
    assert_eq!(buttons(&app), ["Close"]);
    type_in(&mut app, "High ");
    read_only(&book.join("notes.html"), true);
    press(&mut app, Named::Escape);
    let why = "Notes not saved · notes.html is read-only.";
    assert!(app.screen == Screen::Notes && shows(&app, why));
    assert!(app.typing(), "the caret is still on the page");
    assert_eq!(buttons(&app), ["Retry", "Close"]);
    act(&mut app, Act::Turn(notes::Page::Chapter("c1".into())));
    assert!(desk(&app).page == notes::Page::Book && words(&app) == "High Tide");
    let _ = app.update(Msg::Shelf);
    assert!(app.screen == Screen::Notes);
    // A new book asks first. No keeps the page.
    let _ = app.update_with_confirmation(Msg::New, || false);
    assert!(app.screen == Screen::Notes && desk(&app).dirty);
    // Without a recovery copy, closing asks too.
    let store = app.store.take();
    let close = app.update_with_confirmation(Msg::Close, || false);
    assert!(!run(&mut app, close) && app.screen == Screen::Notes);
    assert!(shows(&app, why));
    app.store = store;
    // With one, the words come back at the next start.
    let close = app.update_with_confirmation(Msg::Close, || panic!("nothing is lost"));
    assert!(run(&mut app, close));
    let mut app = desk_relaunch(&place, app);
    assert_eq!(words(&app), "High Tide");
    read_only(&book.join("notes.html"), false);
    act(&mut app, Act::Retry);
    assert_eq!(stored(&book), "<p>High Tide</p>");
    assert!(shows(&app, "Saved") && buttons(&app) == ["Close"]);
    press(&mut app, Named::Escape);
    assert!(app.screen == Screen::Page);
}
#[test]
fn a_new_page_leaves_notes_that_were_given_up() {
    let place = Place::new();
    let (mut app, book) = begin(&place);
    put(&book, "notes.html", "<p>Tide</p>");
    act(&mut app, Act::Open);
    type_in(&mut app, "High ");
    // Saved notes need no question.
    let _ = app.update_with_confirmation(Msg::New, || panic!("nothing is lost"));
    assert!(app.screen == Screen::Page && app.book.is_none());
    assert_eq!(stored(&book), "<p>High Tide</p>");
    let owner = app.library.copies().next().unwrap().0;
    read(&mut app, owner, "book-salt");
    act(&mut app, Act::Open);
    type_in(&mut app, "Very ");
    read_only(&book.join("notes.html"), true);
    let _ = app.update_with_confirmation(Msg::New, || true);
    assert!(app.screen == Screen::Page && app.book.is_none());
    assert!(!drafted(&app));
    read_only(&book.join("notes.html"), false);
    // The timer of the new page writes none of them.
    type_in(&mut app, "New");
    autosave(&mut app);
    assert_eq!(stored(&book), "<p>High Tide</p>");
    let draft = app.store.as_ref().unwrap().read().unwrap();
    assert!(matches!(draft, Some(Draft::Text { text, .. }) if text == "New"));
    let _ = app.update_with_confirmation(Msg::New, || true);
    // The words that were given up are not on the page later.
    read(&mut app, owner, "book-salt");
    act(&mut app, Act::Open);
    assert_eq!(words(&app), "High Tide");
    // The Bookshelf needs no question either.
    let _ = app.update(Msg::Shelf);
    assert!(app.screen == Screen::Shelf);
}
#[test]
fn an_unsaved_story_keeps_notes_closed() {
    let place = Place::new();
    let (mut app, book) = begin(&place);
    type_in(&mut app, "More ");
    fs::remove_file(mark(&book)).unwrap();
    act(&mut app, Act::Open);
    assert!(app.screen == Screen::Page && app.dirty && app.failed.is_some());
    assert!(app.notes.is_none());
}
#[test]
fn a_page_changed_elsewhere_is_taken_or_kept_beside() {
    let place = Place::new();
    let (mut app, book) = begin(&place);
    put(&book, "notes.html", "<p>One</p>");
    act(&mut app, Act::Open);
    type_in(&mut app, "x");
    let _ = app.update(Msg::Save);
    // Nothing is unsaved, so what the other program wrote is shown.
    put(&book, "notes.html", "<p>Two</p>");
    let _ = app.update(Msg::Refocused);
    assert_eq!(words(&app), "Two");
    assert!(!app.can_undo() && !desk(&app).dirty);
    // An unchanged page keeps its undo and its caret.
    type_in(&mut app, "y");
    let _ = app.update(Msg::Save);
    let _ = app.update(Msg::Refocused);
    assert!(app.can_undo() && caret(&app) == (0, 1));
    // Unsaved words stay, and both versions are kept.
    type_in(&mut app, "z");
    put(&book, "notes.html", "<p>Three</p>");
    let _ = app.update(Msg::Refocused);
    assert_eq!(words(&app), "yzTwo");
    autosave(&mut app);
    assert_eq!(stored(&book), "<p>yzTwo</p>");
    let beside = fs::read_to_string(book.join("notes.html.bak")).unwrap();
    assert_eq!(beside, "<p>Three</p>");
    const SAYS: &str = "This page also changed in another program. \
                        That version is kept beside it as notes.html.bak.";
    assert!(shows(&app, SAYS));
    // It is said until the page is left.
    type_in(&mut app, "!");
    autosave(&mut app);
    assert!(shows(&app, SAYS));
    act(&mut app, Act::Leave);
    act(&mut app, Act::Open);
    assert!(!shows(&app, SAYS) && words(&app) == "yz!Two");
    // The same when Notes was closed meanwhile.
    act(&mut app, Act::Leave);
    put(&book, "notes.html", "<p>Four</p>");
    act(&mut app, Act::Open);
    assert!(words(&app) == "Four" && !app.can_undo());
}
#[test]
fn notes_that_cannot_be_read_are_never_written() {
    let place = Place::new();
    let (mut app, book) = begin(&place);
    let bad = [b'<', b'p', b'>', 0xff, 0xfe];
    put(&book, "notes.html", bad);
    act(&mut app, Act::Open);
    assert!(app.screen == Screen::Notes && shows(&app, "These notes cannot be read."));
    assert!(!shows(&app, "Notes for the whole book") && !app.may_write());
    assert_eq!(buttons(&app), ["Retry", "Close"]);
    type_in(&mut app, "x");
    let _ = app.update(Msg::Style(Style::Bold));
    let _ = app.update(Msg::Save);
    assert!(app.due.is_none() && !desk(&app).dirty);
    assert_eq!(fs::read(book.join("notes.html")).unwrap(), bad);
    // The keys go to the buttons, because there is no page to type on.
    put(&book, "notes.html", "<p>Tide</p>");
    press(&mut app, Named::Enter);
    assert!(words(&app) == "Tide" && app.may_write() && app.typing());
    // It can also become unreadable while it is shown.
    put(&book, "notes.html", bad);
    let _ = app.update(Msg::Refocused);
    assert!(!app.may_write());
    press(&mut app, Named::Escape);
    assert!(app.screen == Screen::Page && app.typing());
}
#[test]
fn a_book_for_reading_shows_its_notes() {
    let place = Place::new();
    let (mut app, id, dir) = imported(&place);
    let book = dir.join("book-salt");
    put(&book, "notes.html", "<p>Tide</p>");
    fs::remove_file(mark(&book)).unwrap();
    read(&mut app, id, "book-salt");
    act(&mut app, Act::Open);
    assert_eq!(words(&app), "Tide");
    type_in(&mut app, "x");
    let _ = app.update(Msg::Style(Style::Bold));
    let _ = app.update(Msg::Save);
    assert!(words(&app) == "Tide" && !desk(&app).dirty && said(&app).is_empty());
    let _ = app.update(Msg::SelectAll);
    assert_eq!(menu(&app, Menu::Edit), ["&Copy", "Select &all"]);
    assert_eq!(menu(&app, Menu::Format), ["&Typography…"]);
    assert!(!menu(&app, Menu::File).contains(&"&Save and take snapshot"));
    assert!(shows(&app, "Reading only"));
    act(&mut app, Act::Leave);
    assert!(app.screen == Screen::Page);
}
#[test]
fn the_menu_offers_only_what_works_in_notes() {
    let place = Place::new();
    let (mut app, _) = begin(&place);
    assert!(menu(&app, Menu::View).contains(&"Not&es"));
    let _ = app.update(Msg::Shortcuts);
    assert!(menu(&app, Menu::View).is_empty());
    let _ = app.update(Msg::Stay);
    let _ = app.update(Msg::Chosen("Not&es".into()));
    assert!(app.screen == Screen::Notes);
    let file = ["&New", "&Open…", "&Save and take snapshot", "← &Bookshelf"];
    assert_eq!(menu(&app, Menu::File), [&file[..], &["E&xit"]].concat());
    assert_eq!(menu(&app, Menu::Edit), ["&Paste"]);
    assert_eq!(
        menu(&app, Menu::Format),
        ["&Bold", "&Italic", "&Typography…"]
    );
    assert_eq!(
        menu(&app, Menu::View),
        ["Notes &list", "Page: &Paper", "Page: &Night"]
    );
    assert_eq!(
        menu(&app, Menu::Help),
        ["&Keyboard shortcuts", "&About NeoFlash"]
    );
    type_in(&mut app, "Tide");
    let _ = app.update(Msg::SelectAll);
    let all = ["&Undo", "Cu&t", "&Copy", "&Paste", "Select &all"];
    assert_eq!(menu(&app, Menu::Edit), all);
    // The keys of what is not offered do nothing here.
    let _ = app.update(Msg::Darling(darlings::Act::Move));
    let _ = app.update(Msg::Goals);
    let _ = app.update(Msg::SaveAs);
    assert!(app.screen == Screen::Notes && app.ask.is_none() && words(&app) == "Tide");
    // Each of these comes back to Notes.
    for (label, title) in [
        ("&Typography…", "Typography"),
        ("&Keyboard shortcuts", "Keyboard shortcuts"),
    ] {
        let _ = app.update(Msg::Chosen(label.into()));
        assert!(app.ask.is_some() && shows(&app, title));
        press(&mut app, Named::Escape);
        assert!(app.screen == Screen::Notes && app.ask.is_none() && app.typing());
    }
    let _ = app.update(Msg::Chosen("Page: &Paper".into()));
    assert!(app.theme() == Theme::Light);
    let _ = app.update(Msg::Chosen("Page: &Night".into()));
    assert!(app.theme() != Theme::Light && app.screen == Screen::Notes);
}
#[test]
fn a_text_file_has_no_notes() {
    let place = Place::new();
    let mut app = place.launch();
    open(&mut app, &place.file("one.txt", "One"));
    assert!(!menu(&app, Menu::View).contains(&"Not&es"));
    act(&mut app, Act::Open);
    assert!(app.screen == Screen::Page && app.notes.is_none());
    // Neither does the Bookshelf, and the other commands are nothing there.
    let _ = app.update(Msg::Shelf);
    for lost in [Act::Open, Act::Leave, Act::Retry] {
        act(&mut app, lost);
        assert!(app.screen == Screen::Shelf);
    }
    // Without a book there is no page to draw, to type on or to save.
    app.screen = Screen::Notes;
    let _ = app.view();
    type_in(&mut app, "x");
    let _ = app.update(Msg::Undo);
    let _ = app.update(Msg::Refocused);
    assert!(!app.save_notes() && app.notes.is_none());
}
#[test]
fn ctrl_s_saves_the_page_and_takes_a_snapshot_of_the_story() {
    let place = Place::new();
    let (mut app, book) = begin(&place);
    act(&mut app, Act::Open);
    type_in(&mut app, "Tide");
    let _ = app.update(Msg::Save);
    assert_eq!(stored(&book), "<p>Tide</p>");
    assert!(said(&app).starts_with("Snapshot taken, "), "{}", said(&app));
    // It takes the place of "Saved", so that the page does not move while one writes.
    let all = drawn(&app);
    let taken = all
        .iter()
        .filter(|line| line.starts_with("Snapshot taken, "));
    assert!(taken.count() == 1 && !all.contains(&"Saved".to_owned()));
    // Notes are no part of it.
    type_in(&mut app, "!");
    let _ = app.update(Msg::Save);
    let same = "Saved. Nothing has changed since your last snapshot.";
    assert_eq!((said(&app), &stored(&book)[..]), (same, "<p>Tide!</p>"));
}
#[test]
fn keys_reach_the_buttons_and_controls_hide_while_typing() {
    let place = Place::new();
    let (mut app, _) = begin(&place);
    app.move_caret(1, 0);
    act(&mut app, Act::Open);
    assert!(app.typing() && !app.quiet());
    type_in(&mut app, "Tide");
    assert!(app.quiet(), "the menu bar hides as in the story");
    press(&mut app, Named::F6);
    assert!(!app.typing() && !app.quiet() && app.focus == Some(0));
    press(&mut app, Named::Tab);
    // The page is not typed on from there, and Tab goes round.
    let letter = Key::Character("x".into());
    let _ = app.update(Msg::Key(letter, Modifiers::empty(), false));
    press(&mut app, Named::ArrowDown);
    press(&mut app, Named::ArrowUp);
    press(&mut app, Named::PageDown);
    assert_eq!((app.focus, &words(&app)[..]), (Some(1), "Tide"));
    press(&mut app, Named::F6);
    assert!(app.typing());
    press(&mut app, Named::F6);
    press(&mut app, Named::Tab);
    let key = Key::Named(Named::Enter);
    let _ = app.update(Msg::Key(key, Modifiers::empty(), false));
    assert!(app.screen == Screen::Page && !app.typing(), "its Enter");
    let _ = app.update(Msg::Released);
    assert!(app.typing());
    let at = app.editor.content.cursor().position;
    assert_eq!((at.line, at.column), (1, 0));
    // An Escape that ends a word of the input method leaves nothing.
    act(&mut app, Act::Open);
    let _ = app.update(Msg::Composing(true));
    press(&mut app, Named::Escape);
    assert!(app.screen == Screen::Notes);
    let _ = app.update(Msg::Composing(false));
    // The story is where a normal start begins.
    let close = app.update(Msg::Close);
    assert!(run(&mut app, close));
    let app = desk_relaunch(&place, app);
    assert!(app.screen == Screen::Page && app.notes.is_none());
}
#[test]
fn cut_and_copy_take_what_is_selected_in_notes() {
    let place = Place::new();
    let (mut app, _) = begin(&place);
    select(&mut app, (0, 0), (0, 2));
    act(&mut app, Act::Open);
    type_in(&mut app, "Tide");
    // Nothing is selected here, whatever is selected in the story.
    let _ = app.update(Msg::Cut);
    assert_eq!(words(&app), "Tide");
    assert!(!menu(&app, Menu::Edit).contains(&"&Copy"));
    // What NeoFlash does not know stays, and it is said.
    act(&mut app, Act::Leave);
    let book = app.book.as_ref().unwrap();
    let book = book.dir.join(&book.folder);
    let page = "<p>A</p><ul><li>one</li></ul><p>B</p>";
    put(&book, "notes.html", page);
    act(&mut app, Act::Open);
    let _ = app.update(Msg::SelectAll);
    let _ = app.update(Msg::Cut);
    assert!(app.refused.is_some() && shows(&app, FIXED));
    assert!(!desk(&app).dirty && stored(&book) == page);
}
#[test]
fn words_cut_from_notes_count_as_pasted_in_the_story() {
    let words = "The tide turned at six";
    let pasted = |cut: bool| {
        let place = Place::new();
        let (mut app, _) = begin(&place);
        if cut {
            act(&mut app, Act::Open);
            type_in(&mut app, words);
            let _ = app.update(Msg::SelectAll);
            let _ = app.update(Msg::Cut);
            act(&mut app, Act::Leave);
        }
        type_in(&mut app, words);
        (app.words(), app.today())
    };
    assert_eq!(pasted(true), pasted(false));
    assert!(pasted(true).1 > 0);
}
#[test]
fn recovered_notes_come_before_setup() {
    let place = Place::new();
    let (mut app, _) = begin(&place);
    act(&mut app, Act::Open);
    type_in(&mut app, "Tide");
    let draft = desk(&app).draft();
    app.store.as_ref().unwrap().write(&draft).unwrap();
    let mut app = desk_relaunch(&place, app);
    app.own_home = Some(place.root.path().join("home"));
    app.welcome();
    assert!(app.ask.is_none() && app.screen == Screen::Notes);
    // Without them it is asked.
    act(&mut app, Act::Leave);
    app.welcome();
    assert!(app.ask.is_some());
}
#[test]
fn the_page_can_be_opened_from_the_title_page() {
    let place = Place::new();
    let (mut app, _) = begin(&place);
    let _ = app.update(Msg::TitlePage);
    act(&mut app, Act::Open);
    assert!(app.screen == Screen::Notes && app.typing());
    type_in(&mut app, "Tide");
    let _ = app.update(Msg::Save);
    assert_eq!(words(&app), "Tide");
    press(&mut app, Named::Escape);
    assert!(app.front.is_some() && app.field().is_some());
}
