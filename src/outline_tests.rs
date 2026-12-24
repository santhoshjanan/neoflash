use super::*;
use crate::shelf::tests::{Desk, desk_relaunch, imported, labels, press, read, set_up, type_in};
use keyboard::{Key, Modifiers, key::Named};
use std::{fs, path::PathBuf};

fn meta(dir: &std::path::Path) -> serde_json::Value {
    serde_json::from_slice(&fs::read(dir.join("book-salt/book.json")).unwrap()).unwrap()
}
fn file(dir: &std::path::Path, id: &str) -> String {
    fs::read_to_string(dir.join(format!("book-salt/chapters/{id}.html"))).unwrap()
}
// The made-up book, with summaries as NEO writes them.
fn outlined() -> (Desk, App, PathBuf) {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    let mut list = meta(&dir);
    list["chapterNotes"]["c1"] = "The crossing".into();
    list["sectionNotes"]["c1"] =
        serde_json::json!([{ "id": "s1", "text": "On the quay", "mood": "grey" }]);
    let data = serde_json::to_vec_pretty(&list).unwrap();
    fs::write(dir.join("book-salt/book.json"), data).unwrap();
    read(&mut app, id, "book-salt");
    (desk, app, dir)
}
fn shown(app: &App) -> Vec<String> {
    let lines = app.outline_lines().into_iter();
    lines.map(|l| format!("{} {}", l.label, l.text)).collect()
}
fn at(chapter: &str) -> At {
    (chapter.into(), None)
}
fn section(chapter: &str, id: &str) -> At {
    (chapter.into(), Some(id.into()))
}
fn order(dir: &std::path::Path) -> Vec<String> {
    crate::neo::strings(&meta(dir)["chapterOrder"])
}

#[test]
fn summaries_written_by_neo_are_listed() {
    let (_desk, app, _dir) = outlined();
    let lines = shown(&app);
    let start = lines
        .iter()
        .position(|l| l.ends_with("The crossing"))
        .unwrap();
    assert_eq!(lines[start..start + 2], ["1 The crossing", "A On the quay"]);
    assert!(app.outline_lines().iter().any(|l| l.part));
    // Pages a book carries have nothing to outline.
    let story = app.book.as_ref().unwrap().book.entries.iter();
    assert!(lines.len() > story.filter(|e| e.story).count());
}
#[test]
fn a_new_section_adds_a_gray_line_to_the_page() {
    let (_desk, mut app, dir) = outlined();
    let before = file(&dir, "c1");
    let new = app.tab_line(&section("c1", "s1")).unwrap();
    // Without words there is nothing to show on the page yet.
    assert_eq!(file(&dir, "c1"), before);
    assert!(app.write_line(&new, "  The letter\narrives "));
    let id = new.1.clone().unwrap();
    let ghost = format!("<p class=\"ghost\" data-sec-id=\"{id}\">The letter arrives</p>");
    assert!(file(&dir, "c1").contains(&ghost), "{}", file(&dir, "c1"));
    assert!(file(&dir, "c1").contains("class=\"scene-break\""));
    // The page shows it at once, and unknown keys of the other section stay.
    assert!(
        app.editor.text().contains("The letter arrives")
            || app.book.as_ref().unwrap().current != "c1"
    );
    assert_eq!(meta(&dir)["sectionNotes"]["c1"][0]["mood"], "grey");
    // New words for the note change the line.
    assert!(app.write_line(&new, "The letter is late"));
    assert!(file(&dir, "c1").contains(">The letter is late</p>"));
}
#[test]
fn removing_an_empty_section_never_removes_prose() {
    let (_desk, mut app, dir) = outlined();
    assert!(app.write_line(&section("c1", "s1"), "On the quay at dawn"));
    let html = file(&dir, "c1");
    assert!(html.contains("data-sec-id=\"s1\""));
    // Written over, the line is the writer's own.
    let prose = html.replace(
        "<p class=\"ghost\" data-sec-id=\"s1\">",
        "<p data-sec-id=\"s1\">",
    );
    fs::write(dir.join("book-salt/chapters/c1.html"), &prose).unwrap();
    assert!(app.write_line(&section("c1", "s1"), ""));
    let focus = app.remove_line(&section("c1", "s1")).unwrap();
    assert_eq!(focus, at("c1"));
    assert_eq!(file(&dir, "c1"), prose);
    assert!(meta(&dir)["sectionNotes"]["c1"].is_null());

    // A line that is still gray leaves, with the break made for it.
    let (_desk, mut app, dir) = outlined();
    let before = file(&dir, "c1");
    assert!(app.write_line(&section("c1", "s1"), "Gray"));
    assert!(app.write_line(&section("c1", "s1"), ""));
    assert_eq!(file(&dir, "c1"), before);
}
#[test]
fn enter_adds_a_chapter_below() {
    let (_desk, mut app, dir) = outlined();
    let was = order(&dir);
    let place = was.iter().position(|c| c == "c1").unwrap();
    let new = app.enter_line(&at("c1"), false).unwrap();
    assert_eq!(order(&dir)[place + 1], new.0);
    let above = app.enter_line(&at("c1"), true).unwrap();
    assert_eq!(order(&dir)[place], above.0);
    // From a section's line, after its whole chapter.
    let after = app.enter_line(&section("c1", "s1"), false).unwrap();
    assert_eq!(order(&dir)[place + 2], after.0);
}
#[test]
fn tab_adds_a_section_and_shift_tab_makes_it_a_chapter() {
    let (_desk, mut app, dir) = outlined();
    let second = app.tab_line(&section("c1", "s1")).unwrap();
    assert!(app.write_line(&second, "The boat"));
    let third = app.tab_line(&second).unwrap();
    assert!(app.write_line(&third, "Landfall"));
    // B and the sections after it leave together, and A stays.
    let new = app.untab_line(&second).unwrap();
    let list = meta(&dir);
    assert_eq!(list["chapterNotes"][&new.0], "The boat");
    assert_eq!(list["sectionNotes"][&new.0][0]["text"], "Landfall");
    assert_eq!(list["sectionNotes"]["c1"].as_array().unwrap().len(), 1);
    assert!(file(&dir, &new.0).contains(">Landfall</p>"));
    assert!(!file(&dir, "c1").contains("Landfall"));

    // An empty chapter line becomes a section of the chapter above, sections and all.
    let back = app.tab_line(&at(&new.0)).unwrap();
    assert_eq!(back.0, "c1");
    let list = meta(&dir);
    let words: Vec<_> = list["sectionNotes"]["c1"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["text"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(words, ["On the quay", "The boat", "Landfall"]);
    assert!(!order(&dir).contains(&new.0));
    assert!(file(&dir, "c1").contains(">Landfall</p>"));
    // A chapter with words stays a chapter.
    assert!(app.tab_line(&at("c2")).is_none() && app.refused.is_some());
}
#[test]
fn backspace_removes_only_an_empty_line() {
    let (_desk, mut app, dir) = outlined();
    let was = order(&dir);
    assert!(app.remove_line(&at("c1")).is_none(), "a chapter with words");
    assert!(
        app.remove_line(&section("c1", "s1")).is_none(),
        "a line with words"
    );
    let new = app.enter_line(&at("c1"), false).unwrap();
    assert_eq!(app.remove_line(&new).unwrap(), at("c1"));
    assert_eq!(order(&dir), was);
}
#[test]
fn outline_changes_undo_as_one_step() {
    let (_desk, mut app, dir) = outlined();
    let (was, list) = (file(&dir, "c1"), meta(&dir));
    let new = app.tab_line(&section("c1", "s1")).unwrap();
    assert!(app.write_line(&new, "The boat"));
    let with = file(&dir, "c1");
    app.travel(true);
    assert_eq!(file(&dir, "c1"), was);
    assert_eq!(meta(&dir)["sectionNotes"]["c1"][1]["text"], "");
    app.travel(true);
    assert_eq!(meta(&dir)["sectionNotes"], list["sectionNotes"]);
    app.travel(false);
    app.travel(false);
    assert_eq!(file(&dir, "c1"), with);
}
#[test]
fn outline_refusals_keep_the_book_as_it_is() {
    let (_desk, mut app, dir) = outlined();
    let was = meta(&dir);
    // Nothing to do is not a step.
    assert!(app.write_line(&at("c1"), "The crossing"));
    assert!(app.write_line(&section("c1", "s1"), "On the quay"));
    assert!(!app.can_undo() && meta(&dir) == was);
    assert!(!app.write_line(&section("c1", "gone"), "x"));
    assert!(app.untab_line(&at("c1")).is_none());
    let first = app
        .outline_lines()
        .iter()
        .find(|l| !l.part)
        .unwrap()
        .chapter
        .clone();
    assert!(app.tab_line(&at(&first)).is_none());
    assert_eq!(
        app.refused.as_deref(),
        Some("The first line has to be a chapter")
    );
    // A chapter with sections under it is not an empty line.
    let new = app.enter_line(&at("c1"), false).unwrap();
    let under = app.enter_line(&new, false).unwrap();
    assert!(app.write_line(&under, "Summary"));
    assert!(app.remove_line(&under).is_none(), "its line has words");
}
#[test]
fn a_written_section_keeps_its_prose_where_it_is() {
    let (_desk, mut app, dir) = outlined();
    let second = app.tab_line(&section("c1", "s1")).unwrap();
    assert!(app.write_line(&second, "The boat"));
    let third = app.tab_line(&second).unwrap();
    assert!(app.write_line(&third, "Landfall"));
    let id = third.1.clone().unwrap();
    let html = file(&dir, "c1");
    let ghost = format!("<p class=\"ghost\" data-sec-id=\"{id}\">");
    let prose = html.replace(&ghost, &format!("<p data-sec-id=\"{id}\">"));
    fs::write(dir.join("book-salt/chapters/c1.html"), &prose).unwrap();
    let new = app.untab_line(&second).unwrap();
    let list = meta(&dir);
    assert_eq!(list["sectionNotes"]["c1"].as_array().unwrap().len(), 2);
    assert!(list["sectionNotes"][&new.0].is_null());
    assert!(file(&dir, "c1").contains("Landfall"));
}
#[test]
fn removing_the_pages_chapter_moves_the_page() {
    let (_desk, mut app, dir) = outlined();
    let new = app.enter_line(&at("c1"), false).unwrap();
    app.open_chapter(&new.0);
    assert_eq!(app.remove_line(&new).unwrap(), at("c1"));
    assert_eq!(app.book.as_ref().unwrap().current, "c1");
    app.travel(true);
    assert_eq!(app.book.as_ref().unwrap().current, new.0);
    assert!(order(&dir).contains(&new.0));
}
#[test]
fn there_is_no_outline_without_a_book() {
    let desk = Desk::new();
    let mut app = desk.launch();
    assert!(app.outline_lines().is_empty());
    assert!(!app.write_line(&at("c1"), "x"));
    assert!(app.enter_line(&at("c1"), false).is_none());
}

// The line the keyboard is on, and its words.
fn now(app: &App) -> (At, String) {
    match &app.ask {
        Some(Ask::Outline { at, words, .. }) => (at.clone(), words.clone()),
        _ => panic!("the outline is not open"),
    }
}
fn type_line(app: &mut App, words: &str) {
    let _ = app.update(Msg::Typed(0, words.into()));
}
fn command(app: &mut App, letter: &str) {
    let key = Key::Character(letter.into());
    let _ = app.update(Msg::Key(key, Modifiers::COMMAND, false));
}
fn shift_tab(app: &mut App) {
    let key = Key::Named(Named::Tab);
    let _ = app.update(Msg::Key(key, Modifiers::SHIFT, false));
}
fn go(app: &mut App, at: At) {
    let _ = app.update(Msg::Outline(Act::Go(at)));
}
fn view_menu(app: &App) -> Vec<&'static str> {
    let items = app.items(menu::Menu::View).into_iter();
    items.map(|item| item.label).collect()
}

#[test]
fn outline_opens_from_the_view_menu_and_escape_returns() {
    let (_desk, mut app, _dir) = outlined();
    assert!(view_menu(&app).contains(&"O&utline"));
    let _ = app.update(Msg::Outline(Act::Open));
    // It opens at the chapter on the page, in a field.
    let current = app.book.as_ref().unwrap().current.clone();
    assert_eq!(now(&app).0, at(&current));
    assert_eq!(app.field(), Some("outline-line"));
    assert_eq!(labels(&app), ["Close"]);
    let _ = app.view();
    press(&mut app, Named::Escape);
    assert!(app.ask.is_none() && app.field().is_none() && app.focus.is_none());
}
#[test]
fn the_outline_is_written_and_shaped_by_keys() {
    let (_desk, mut app, dir) = outlined();
    let _ = app.update(Msg::Outline(Act::Open));
    go(&mut app, section("c1", "s1"));
    assert_eq!(now(&app).1, "On the quay");
    type_line(&mut app, "On the quay at night");
    press(&mut app, Named::Tab);
    assert_eq!(
        meta(&dir)["sectionNotes"]["c1"][0]["text"],
        "On the quay at night"
    );
    let (second, words) = now(&app);
    assert!(second.1.is_some() && words.is_empty());
    type_line(&mut app, "The boat");
    press(&mut app, Named::ArrowUp);
    assert_eq!(now(&app).0, section("c1", "s1"));
    press(&mut app, Named::ArrowDown);
    assert_eq!(now(&app), (second.clone(), "The boat".into()));
    shift_tab(&mut app);
    let (chapter, words) = now(&app);
    assert!(chapter.1.is_none() && chapter.0 != "c1" && words == "The boat");
    assert_eq!(meta(&dir)["chapterNotes"][&chapter.0], "The boat");
    press(&mut app, Named::Enter);
    let (new, words) = now(&app);
    assert!(new != chapter && words.is_empty());
    // Ctrl+Z takes back the chapter, and Ctrl+Y brings it again.
    command(&mut app, "z");
    assert!(!order(&dir).contains(&new.0) && now(&app).0 != new);
    command(&mut app, "y");
    assert!(order(&dir).contains(&new.0));
}
#[test]
fn a_composing_enter_adds_no_chapter() {
    let (_desk, mut app, dir) = outlined();
    let was = order(&dir);
    let _ = app.update(Msg::Outline(Act::Open));
    let _ = app.update(Msg::Composing(true));
    press(&mut app, Named::Enter);
    press(&mut app, Named::Escape);
    assert_eq!(order(&dir), was);
    assert!(app.ask.is_some());
}
#[test]
fn backspace_takes_an_emptied_line_only_when_pressed_again() {
    let (_desk, mut app, dir) = outlined();
    let _ = app.update(Msg::Outline(Act::Open));
    go(&mut app, section("c1", "s1"));
    // The press that takes the last letter leaves the line.
    type_line(&mut app, "");
    press(&mut app, Named::Backspace);
    assert_eq!(now(&app).0, section("c1", "s1"));
    press(&mut app, Named::Backspace);
    assert_eq!(now(&app).0, at("c1"));
    assert!(meta(&dir)["sectionNotes"]["c1"].is_null());
}
#[test]
fn outline_words_are_saved_by_the_timer_and_on_exit() {
    let (desk, mut app, dir) = outlined();
    let _ = app.update(Msg::Outline(Act::Open));
    go(&mut app, at("c1"));
    type_line(&mut app, "The long");
    let _ = app.tick(app.due.unwrap());
    assert_eq!(meta(&dir)["chapterNotes"]["c1"], "The long");
    type_line(&mut app, "The long crossing");
    let _ = app.tick(app.due.unwrap());
    // One visit to a line is one step.
    command(&mut app, "z");
    assert_eq!(meta(&dir)["chapterNotes"]["c1"], "The crossing");
    type_line(&mut app, "Saved on the way out");
    let _ = app.update(Msg::Close);
    let _app = desk_relaunch(&desk, app);
    assert_eq!(meta(&dir)["chapterNotes"]["c1"], "Saved on the way out");
}
#[test]
fn a_line_that_cannot_be_saved_stays_with_its_reason() {
    let (_desk, mut app, dir) = outlined();
    let _ = app.update(Msg::Outline(Act::Open));
    go(&mut app, at("c1"));
    let list = dir.join("book-salt/book.json");
    let lock = |locked: bool| {
        let mut rights = fs::metadata(&list).unwrap().permissions();
        rights.set_readonly(locked);
        fs::set_permissions(&list, rights).unwrap();
    };
    lock(true);
    type_line(&mut app, "Not yet");
    press(&mut app, Named::Escape);
    assert_eq!(now(&app).1, "Not yet");
    assert!(app.refused.as_ref().unwrap().contains("read-only"));
    let _ = app.view();
    lock(false);
    press(&mut app, Named::Escape);
    assert!(app.ask.is_none());
    assert_eq!(meta(&dir)["chapterNotes"]["c1"], "Not yet");
}
#[test]
fn an_architects_new_book_opens_in_outline() {
    let desk = Desk::new();
    let mut app = set_up(&desk);
    let _ = app.update(Msg::New);
    assert!(app.ask.is_none(), "an Explorer starts on the page");
    let home = app.own_home.clone().unwrap().join(own::FOLDER);
    let mut seed = own::read(&home).unwrap();
    seed["writingStyle"] = "plotter".into();
    own::write(&home, &seed).unwrap();
    let _ = app.update(Msg::New);
    assert_eq!(now(&app).1, "");
    assert_eq!(app.outline_lines().len(), 1);
}
#[test]
fn what_cannot_be_done_in_outline_changes_nothing() {
    let desk = Desk::new();
    let mut app = set_up(&desk);
    // There is no outline on the Bookshelf, and nothing to do in it.
    let _ = app.update(Msg::Outline(Act::Open));
    let _ = app.update(Msg::Outline(Act::Enter));
    assert!(app.ask.is_none());
    let _ = app.update(Msg::New);
    let _ = app.update(Msg::Outline(Act::Open));
    let (first, _) = now(&app);
    command(&mut app, "b");
    let _ = app.update(Msg::Outline(Act::Open));
    press(&mut app, Named::ArrowUp);
    press(&mut app, Named::Backspace);
    assert_eq!(now(&app).0, first);
    // An empty chapter line with a chapter above, but words on its page.
    press(&mut app, Named::Enter);
    let _ = app.update(Msg::Released);
    let (second, _) = now(&app);
    // Words another program put there keep the chapter.
    let open = app.book.as_ref().unwrap();
    let file = open
        .dir
        .join(&open.folder)
        .join(format!("chapters/{}.html", second.0));
    let empty = fs::read(&file).unwrap();
    fs::write(&file, "<p>Theirs.</p>").unwrap();
    press(&mut app, Named::Tab);
    assert!(app.refused.as_ref().unwrap().contains("Another program"));
    fs::write(&file, empty).unwrap();
    press(&mut app, Named::Escape);
    app.open_chapter(&second.0);
    type_in(&mut app, "Words.");
    let _ = app.update(Msg::Outline(Act::Open));
    assert_eq!(now(&app).0, second);
    press(&mut app, Named::Tab);
    assert_eq!(now(&app).0, second);
    assert_eq!(
        app.refused.as_deref(),
        Some("Only an empty chapter can become a section")
    );
    press(&mut app, Named::Backspace);
    assert_eq!(now(&app).0, second);
    assert_eq!(app.refused.as_deref(), Some("This entry is not empty"));
}
