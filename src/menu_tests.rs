use super::*;
use crate::{
    App, Ask, Msg, Screen,
    shelf::tests::{Desk, imported, open, press, read},
    theme::tests::page_bounds,
    typography::{ENGLISH, INDIC, SIZES},
};
use iced::{
    Size,
    widget::text_editor::{Action, Edit, Motion},
};
use keyboard::{Key, Modifiers, key::Named};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Draft,
    Text,
    Book,
    Locked,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Typed,
    Selected,
    Undone,
}
fn act(app: &mut App, action: Action) {
    let _ = app.update(Msg::Edit(action));
}
fn paste(app: &mut App, words: &str) {
    act(app, Action::Edit(Edit::Paste(words.to_owned().into())));
}
fn page(kind: Kind, state: State) -> (Desk, App) {
    let desk = Desk::new();
    let app = match kind {
        Kind::Draft => {
            let mut app = desk.launch();
            let _ = app.update(Msg::New);
            app
        }
        Kind::Text => {
            let mut app = desk.launch();
            open(&mut app, &desk.file("page.txt", "Words"));
            app
        }
        Kind::Book | Kind::Locked => {
            let (mut app, id, dir) = imported(&desk);
            if kind == Kind::Locked {
                std::fs::remove_file(dir.join(crate::import::MARK)).unwrap();
            }
            read(&mut app, id, "book-salt");
            let _ = app.update(Msg::OpenChapter("c1".into()));
            app
        }
    };
    let mut app = app;
    act(&mut app, Action::Move(Motion::DocumentStart));
    paste(&mut app, "Typed ");
    if state == State::Selected {
        act(&mut app, Action::SelectAll);
    }
    if state == State::Undone {
        let _ = app.update(Msg::Undo);
    }
    (desk, app)
}
fn names(app: &App, menu: Menu) -> Vec<&'static str> {
    app.items(menu).iter().map(|item| item.label).collect()
}
// Everything a command can change.
fn seen(app: &App) -> String {
    format!(
        "{:?}",
        (
            app.editor.text(),
            app.editor.chapter().map(|chapter| chapter.html()),
            app.editor.content.selection(),
            app.screen == Screen::Shelf,
            app.ask.is_some(),
            app.dirty,
            // A command that is refused says so.
            app.refused.is_some(),
            app.prefs.night,
            (app.font, app.size, app.indic, app.indic_size),
        )
    )
}
// These open a window of the computer's own, which a test cannot close.
fn asks_the_computer(app: &App, msg: &Msg) -> bool {
    let unnamed = app.book.is_none() && app.doc.path.is_none();
    matches!(msg, Msg::Open | Msg::SaveAs) || matches!(msg, Msg::Save) && unnamed
}
fn alt(app: &mut App, letter: &str) {
    let key = Key::Character(letter.into());
    let _ = app.update(Msg::Key(key, Modifiers::ALT, false));
}

#[test]
fn every_menu_command_works_or_is_absent() {
    use Menu::*;
    let (_desk, app) = page(Kind::Text, State::Selected);
    assert_eq!(
        names(&app, File),
        ["New", "Open…", "Save", "Save as…", "← Bookshelf", "Exit"]
    );
    assert_eq!(
        names(&app, Edit),
        ["Undo", "Cut", "Copy", "Paste", "Select all"]
    );
    assert_eq!(names(&app, Format), ["Typography…"]);
    let (_desk, app) = page(Kind::Book, State::Undone);
    assert_eq!(
        names(&app, File),
        ["New", "Open…", "Save", "← Bookshelf", "Exit"]
    );
    assert_eq!(names(&app, Edit), ["Redo", "Paste", "Select all"]);
    assert_eq!(names(&app, Format), ["Bold", "Italic", "Typography…"]);
    let (_desk, app) = page(Kind::Locked, State::Selected);
    assert_eq!(names(&app, File), ["New", "Open…", "← Bookshelf", "Exit"]);
    assert_eq!(names(&app, Edit), ["Copy", "Select all"]);
    assert_eq!(names(&app, Format), ["Typography…"]);
    assert_eq!(names(&app, View), ["Page: Paper", "Page: Night"]);
    assert_eq!(names(&app, Window), ["Minimize", "Maximize or restore"]);
    assert_eq!(names(&app, Help), ["Keyboard shortcuts", "About NeoFlash"]);

    for kind in [Kind::Draft, Kind::Text, Kind::Book, Kind::Locked] {
        for state in [State::Typed, State::Selected, State::Undone] {
            for (menu, _, letter) in MENUS {
                let count = page(kind, state).1.items(menu).len();
                for at in 0..count {
                    let (_desk, mut app) = page(kind, state);
                    alt(&mut app, &letter.to_string());
                    assert_eq!(app.menu, Some(menu));
                    for _ in 0..at {
                        press(&mut app, Named::ArrowDown);
                    }
                    let item = app.items(menu)[at].clone();
                    let case = format!("{kind:?} {state:?} {}", item.label);
                    let chosen = app.menu_step(&Key::Named(Named::Enter)).expect(&case);
                    assert_eq!(format!("{chosen:?}"), format!("{:?}", item.msg), "{case}");
                    assert!(app.menu.is_none(), "{case}");
                    // Some show no change: a saved page, all selected, an empty draft, or
                    // Bold and Italic waiting for the next letters.
                    let done = item.checked
                        || matches!(item.msg, Msg::Style(_)) && state != State::Selected
                        || item.label == "Save" && !app.dirty
                        || state == State::Selected && item.label == "Select all"
                        || item.label == "New"
                            && kind == Kind::Draft
                            && app.editor.text().is_empty();
                    if asks_the_computer(&app, &chosen) || done {
                        continue;
                    }
                    let before = seen(&app);
                    // Every message ends by settling the keyboard.
                    let settled = app.settle().units();
                    let task = app.update_with_confirmation(item.msg, || true);
                    let produced = task.units() > settled || matches!(chosen, Msg::Close);
                    assert!(produced || seen(&app) != before, "{case} did nothing");
                }
            }
        }
    }
}

#[test]
fn the_menus_work_from_the_keyboard_and_the_pointer() {
    let (_desk, mut app) = page(Kind::Text, State::Typed);
    press(&mut app, Named::F10);
    assert_eq!(app.menu, Some(Menu::File));
    assert!(!app.typing());
    press(&mut app, Named::ArrowRight);
    assert_eq!(app.menu, Some(Menu::Edit));
    press(&mut app, Named::ArrowLeft);
    press(&mut app, Named::ArrowLeft);
    assert_eq!(app.menu, Some(Menu::Help));
    press(&mut app, Named::ArrowUp);
    assert_eq!(app.menu_at, 1);
    press(&mut app, Named::Enter);
    assert!(matches!(app.ask, Some(Ask::About)));
    let _ = app.view();
    press(&mut app, Named::Escape);
    assert!(app.ask.is_none() && app.menu.is_none());
    alt(&mut app, "H");
    press(&mut app, Named::Enter);
    assert!(matches!(app.ask, Some(Ask::Shortcuts)));
    let _ = app.view();
    let _ = app.update(Msg::Stay);
    alt(&mut app, "v");
    press(&mut app, Named::Escape);
    assert!(app.menu.is_none() && app.focus.is_none());
    let _ = app.update(Msg::Released);
    assert!(app.typing());
    // A click on a title opens it, and any command closes it.
    let _ = app.update(Msg::Menu(Some(Menu::View)));
    assert_eq!(app.menu, Some(Menu::View));
    let _ = app.view();
    let _ = app.update(Msg::Night(true));
    assert!(app.menu.is_none() && app.prefs.night);
    assert!(app.items(Menu::View)[1].checked);
    // F6 reaches the menu titles, and Enter opens one.
    press(&mut app, Named::F6);
    assert_eq!(crate::shelf::tests::focused(&app), "← Bookshelf");
    press(&mut app, Named::ArrowRight);
    press(&mut app, Named::Enter);
    assert_eq!(app.menu, Some(Menu::File));
}

#[test]
fn cut_copy_and_paste_follow_the_typing_rules() {
    let (_desk, mut app) = page(Kind::Text, State::Selected);
    let settled = app.settle().units();
    assert!(app.update(Msg::Copy).units() > settled);
    assert_eq!(app.editor.text(), "Typed Words");
    assert!(app.update(Msg::Cut).units() > settled);
    assert_eq!(app.editor.text(), "");
    let _ = app.update(Msg::Undo);
    assert_eq!(app.editor.text(), "Typed Words");
    act(&mut app, Action::Move(Motion::DocumentEnd));
    let _ = app.update(Msg::Pasted(Some("<b>x</b>".into())));
    assert_eq!(app.editor.text(), "Typed Words<b>x</b>");
    let _ = app.update(Msg::Undo);
    assert_eq!(app.editor.text(), "Typed Words");
    let _ = app.update(Msg::Pasted(None));
    assert_eq!(app.editor.text(), "Typed Words");

    let (_desk, mut app) = page(Kind::Book, State::Selected);
    let words = app.editor.text();
    assert!(words.contains('†'));
    let settled = app.settle().units();
    assert_eq!(app.update(Msg::Cut).units(), settled);
    assert_eq!(app.editor.text(), words);
    assert!(app.refused.is_some());
}

#[test]
fn alt_gr_and_composition_never_open_a_menu() {
    let (_desk, mut app) = page(Kind::Text, State::Typed);
    for modifiers in [
        Modifiers::ALT | Modifiers::CTRL,
        Modifiers::ALT | Modifiers::SHIFT,
        Modifiers::empty(),
    ] {
        let _ = app.update(Msg::Key(Key::Character("f".into()), modifiers, false));
        assert_eq!(app.menu, None, "{modifiers:?}");
    }
    let _ = app.update(Msg::Composing(true));
    alt(&mut app, "f");
    press(&mut app, Named::F10);
    assert_eq!(app.menu, None);
    let _ = app.update(Msg::Composing(false));
    alt(&mut app, "f");
    assert_eq!(app.menu, Some(Menu::File));
}

#[test]
fn an_open_menu_does_not_move_the_text() {
    let (_desk, mut app) = page(Kind::Book, State::Typed);
    for size in [Size::new(780., 480.), Size::new(1050., 780.)] {
        let closed = page_bounds(&app, size);
        for (menu, ..) in MENUS {
            let _ = app.update(Msg::Menu(Some(menu)));
            assert_eq!(page_bounds(&app, size), closed, "{menu:?}");
            let _ = app.update(Msg::Menu(None));
        }
    }
}
// Moves to a button of the dialog with Tab, and presses it.
fn choose(app: &mut App, at: usize) {
    while app.focus != Some(at) {
        press(app, Named::Tab);
    }
    press(app, Named::Enter);
    let _ = app.update(Msg::Released);
}

#[test]
fn fonts_change_from_the_format_menu() {
    let (desk, mut app) = page(Kind::Text, State::Typed);
    act(&mut app, Action::Move(Motion::DocumentStart));
    act(&mut app, Action::Select(Motion::WordRight));
    let before = (
        app.editor.text(),
        app.editor.content.cursor(),
        app.can_undo(),
    );
    alt(&mut app, "o");
    let at = names(&app, Menu::Format)
        .iter()
        .position(|name| *name == "Typography…")
        .unwrap();
    for _ in 0..at {
        press(&mut app, Named::ArrowDown);
    }
    press(&mut app, Named::Enter);
    let _ = app.update(Msg::Released);
    assert!(matches!(app.ask, Some(Ask::Typography)));
    assert_eq!(
        crate::shelf::tests::labels(&app),
        [
            "Georgia",
            "Times New Roman",
            "Segoe UI",
            "Nirmala UI",
            "Smaller",
            "Larger",
            "Rachana",
            "Nirmala UI",
            "Smaller",
            "Larger",
            "Done"
        ]
    );
    // It opens on the English font in use.
    assert_eq!(app.focus, Some(0));
    for (at, name) in ENGLISH.into_iter().enumerate().rev() {
        choose(&mut app, at);
        assert_eq!(app.font, name);
    }
    for (at, name) in INDIC.into_iter().enumerate().rev() {
        choose(&mut app, 6 + at);
        assert_eq!(app.indic, name);
    }
    let _ = app.update(Msg::Font("Segoe UI"));
    // Each size goes through the same steps as before, and stops at the ends.
    for (smaller, larger) in [(4, 5), (8, 9)] {
        let size = |app: &App| {
            if smaller == 4 {
                app.size
            } else {
                app.indic_size
            }
        };
        for _ in 0..SIZES.len() {
            choose(&mut app, smaller);
        }
        assert_eq!(size(&app), 16);
        for expected in SIZES.into_iter().skip(1) {
            choose(&mut app, larger);
            assert_eq!(size(&app), expected);
        }
        choose(&mut app, larger);
        assert_eq!(size(&app), 36);
    }
    assert!(matches!(app.ask, Some(Ask::Typography)));
    let _ = app.view();
    press(&mut app, Named::Escape);
    assert!(app.ask.is_none() && app.typing());
    let after = (
        app.editor.text(),
        app.editor.content.cursor(),
        app.can_undo(),
    );
    assert_eq!(after, before);
    let kept = std::fs::read_to_string(desk.settings().join("typography.cfg")).unwrap();
    assert_eq!(
        crate::typography::decode(&kept),
        ("Segoe UI", "Rachana", 36, 36)
    );
    // Done closes it too.
    let _ = app.update(Msg::Typography);
    choose(&mut app, 10);
    assert!(app.ask.is_none());
}
