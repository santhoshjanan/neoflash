use super::*;
use crate::{
    App, Ask, Msg,
    shelf::tests::{Desk, imported, open, press, read},
    typography::{ENGLISH, INDIC, SIZES},
};
use iced::widget::text_editor::{Action, Edit, Motion};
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
fn names(app: &App, menu: Menu) -> Vec<String> {
    let items = app.items(menu);
    items
        .iter()
        .map(|item| item.label.replace('&', ""))
        .collect()
}
// Everything a command can change.
fn seen(app: &App) -> String {
    format!(
        "{:?}",
        (
            app.editor.text(),
            app.editor.chapter().map(|chapter| chapter.html()),
            app.editor.content.selection(),
            app.screen,
            app.ask.is_some(),
            app.dirty,
            // A command that is refused says so.
            app.refused.is_some(),
            app.said.is_some(),
            app.front.is_some(),
            (app.prefs.night, app.prefs.pinned, app.list_shown()),
            (app.font, app.size, app.indic, app.indic_size),
        )
    )
}
// These open a window of the computer's own, which a test cannot close.
fn asks_the_computer(app: &App, msg: &Msg) -> bool {
    let unnamed = app.book.is_none() && app.doc.path.is_none();
    matches!(msg, Msg::Open | Msg::SaveAs | Msg::Export(_)) || matches!(msg, Msg::Save) && unnamed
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
        [
            "New",
            "Open…",
            "Save and take snapshot",
            "← Bookshelf",
            "Export as EPUB…",
            "Export as Word…",
            "Goals…",
            "Exit"
        ]
    );
    assert_eq!(
        names(&app, Edit),
        ["Redo", "Paste", "Sticky note", "Select all"]
    );
    assert_eq!(names(&app, Format), ["Bold", "Italic", "Typography…"]);
    let (_desk, app) = page(Kind::Locked, State::Selected);
    assert_eq!(
        names(&app, File),
        [
            "New",
            "Open…",
            "← Bookshelf",
            "Export as EPUB…",
            "Export as Word…",
            "Goals…",
            "Exit"
        ]
    );
    assert_eq!(names(&app, Edit), ["Copy", "Select all"]);
    assert_eq!(names(&app, Format), ["Typography…"]);
    assert_eq!(
        names(&app, View),
        [
            "Snapshots…",
            "Darlings",
            "Notes",
            "Sticky notes",
            "Chapters",
            "Keep chapters open",
            "Page: Paper",
            "Page: Night"
        ]
    );
    assert_eq!(names(&app, Window), ["Minimize", "Maximize or restore"]);
    assert_eq!(names(&app, Help), ["Keyboard shortcuts", "About NeoFlash"]);

    for kind in [Kind::Draft, Kind::Text, Kind::Book, Kind::Locked] {
        for state in [State::Typed, State::Selected, State::Undone] {
            for (menu, ..) in MENUS {
                let count = page(kind, state).1.items(menu).len();
                for at in 0..count {
                    let (_desk, mut app) = page(kind, state);
                    let item = app.items(menu)[at].clone();
                    let case = format!("{kind:?} {state:?} {}", item.label);
                    let chosen = item.msg.clone();
                    // Some show no change: a saved page, all selected, an empty draft, or
                    // Bold and Italic waiting for the next letters.
                    let done = item.checked == Some(true)
                        || matches!(item.msg, Msg::Style(_)) && state != State::Selected
                        || matches!(item.msg, Msg::Save) && !app.dirty
                        || state == State::Selected && item.label == "Select &all"
                        || item.label == "&New"
                            && kind == Kind::Draft
                            && app.editor.text().is_empty();
                    if asks_the_computer(&app, &chosen) || done {
                        continue;
                    }
                    let before = seen(&app);
                    // Every message ends by settling the keyboard.
                    let settled = app.settle().units();
                    let choice = Msg::Chosen(item.label.to_owned());
                    let task = app.update_with_confirmation(choice, || true);
                    let produced = task.units() > settled || matches!(chosen, Msg::Close);
                    assert!(produced || seen(&app) != before, "{case} did nothing");
                }
            }
        }
    }
}

#[test]
fn the_bookshelf_and_a_question_offer_only_what_works() {
    let desk = Desk::new();
    let mut app = desk.launch();
    let titles = |app: &App| {
        let model = app.menu_model();
        model
            .menus
            .iter()
            .map(|(title, _)| *title)
            .collect::<Vec<_>>()
    };
    assert_eq!(titles(&app), ["&File", "&Window", "&Help"]);
    assert_eq!(names(&app, Menu::File), ["New", "Open…", "Import…", "Exit"]);
    let _ = app.update(Msg::Chosen("&About NeoFlash".into()));
    assert!(matches!(app.ask, Some(Ask::About)));
    let _ = app.view();
    assert_eq!(titles(&app), ["&File", "&Window"]);
    assert_eq!(names(&app, Menu::File), ["Exit"]);
    let _ = app.update(Msg::Stay);
    let _ = app.update(Msg::Chosen("&Keyboard shortcuts".into()));
    assert!(matches!(app.ask, Some(Ask::Shortcuts)));
    let _ = app.view();
}

#[test]
fn each_command_has_its_own_mnemonic_and_shows_its_shortcut() {
    let (_desk, app) = page(Kind::Book, State::Selected);
    let model = app.menu_model();
    let letter = |label: &str| {
        let at = label.find('&').expect(label);
        label[at + 1..].chars().next().unwrap().to_ascii_lowercase()
    };
    let distinct = |all: Vec<char>| {
        let count = all.len();
        let mut all = all;
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), count, "{all:?}");
    };
    distinct(model.menus.iter().map(|(title, _)| letter(title)).collect());
    for (title, rows) in &model.menus {
        distinct(rows.iter().map(|row| letter(&row.text)).collect());
        assert!(!rows.is_empty(), "{title}");
    }
    let file = &model.menus[0].1;
    assert_eq!(file[0].text, "&New\tCtrl+N");
    assert_eq!(file[0].id, "&New");
    // Paper and Night are the last two.
    let view = &model.menus[3].1;
    let view = &view[view.len() - 2..];
    assert_eq!(
        (view[0].checked, view[1].checked),
        (Some(true), Some(false))
    );
}

#[test]
fn the_menu_is_sent_again_only_when_it_changes() {
    let (_desk, mut app) = page(Kind::Text, State::Typed);
    assert!(app.menu_changed().is_some());
    assert!(app.menu_changed().is_none());
    act(&mut app, Action::SelectAll);
    assert!(app.menu_changed().is_some());
    // A command that is no longer offered does nothing.
    act(&mut app, Action::Move(Motion::DocumentEnd));
    let before = seen(&app);
    let _ = app.update(Msg::Chosen("Cu&t".into()));
    let _ = app.update(Msg::Chosen("nonsense".into()));
    assert_eq!(seen(&app), before);
    // Windows ticks what was clicked, so the menu is sent again after a choice.
    let _ = app.menu_changed();
    let _ = app.update(Msg::Chosen("Page: &Paper".into()));
    assert!(app.menu_changed().is_some());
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

    // What cannot be taken out is not copied.
    let (_desk, mut app) = page(Kind::Book, State::Typed);
    let game = "<p class=\"litrpg\">HP</p><p>e</p>";
    let flagged = crate::markup::Chapter::parse(game).unwrap();
    app.editor.become_chapter(flagged, app.editor.cursor());
    act(&mut app, Action::SelectAll);
    let words = app.editor.text();
    assert_eq!(words, "HP\ne");
    let settled = app.settle().units();
    assert_eq!(app.update(Msg::Cut).units(), settled);
    assert_eq!(app.editor.text(), words);
    assert!(app.refused.is_some());
}

// Windows opens a menu for Alt and its letter. Asking it again opened File a
// second time, after the command, where Enter then left the program.
#[test]
fn alt_and_a_letter_is_left_to_windows() {
    let (_desk, mut app) = page(Kind::Text, State::Typed);
    app.window = Some(iced::window::Id::unique());
    for (_, _, letter) in MENUS {
        let key = Key::Character(letter.to_string().into());
        let task = app.key(key, Modifiers::ALT, false);
        assert_eq!(task.units(), 0, "Alt+{letter}");
    }
}
#[test]
fn alt_gr_never_opens_a_menu() {
    let letter = |c: &str| Key::Character(c.into());
    assert_eq!(opened_by(&letter("f"), Modifiers::ALT), Some('f'));
    assert_eq!(opened_by(&letter("O"), Modifiers::ALT), Some('o'));
    for modifiers in [
        Modifiers::ALT | Modifiers::CTRL,
        Modifiers::ALT | Modifiers::SHIFT,
        Modifiers::empty(),
    ] {
        assert_eq!(opened_by(&letter("f"), modifiers), None, "{modifiers:?}");
    }
    assert_eq!(opened_by(&letter("z"), Modifiers::ALT), None);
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
    let _ = app.update(Msg::Chosen("&Typography…".into()));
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

#[test]
fn the_menu_is_sent_only_to_a_window_and_only_once() {
    let (_desk, mut app) = page(Kind::Text, State::Typed);
    assert_eq!(app.sync_menu().units(), 0, "no window yet");
    app.window = Some(iced::window::Id::unique());
    app.shown_menu = None;
    assert!(app.sync_menu().units() > 0);
    assert_eq!(app.sync_menu().units(), 0);
}
#[test]
fn cut_and_copy_with_nothing_selected_change_nothing() {
    let (_desk, mut app) = page(Kind::Text, State::Typed);
    let before = seen(&app);
    let _ = app.update(Msg::Copy);
    let _ = app.update(Msg::Cut);
    assert_eq!(seen(&app), before);
}

// macOS puts these three in the menu named after the program.
#[test]
fn macos_has_its_own_menu_for_the_program() {
    let (_desk, mut app) = page(Kind::Text, State::Undone);
    app.own_home = Some("home".into());
    let (own, menus) = for_mac(app.menu_model().menus);
    let ids = |rows: &[Row]| rows.iter().map(|row| row.id).collect::<Vec<_>>();
    assert_eq!(ids(&own), ["&About NeoFlash", "O&ptions…", "E&xit"]);
    assert_eq!(own[2].text, "Quit NeoFlash\tCtrl+Q");
    let titles: Vec<_> = menus.iter().map(|(title, _)| *title).collect();
    assert_eq!(
        titles,
        ["&File", "&Edit", "F&ormat", "&View", "&Window", "&Help"]
    );
    for (_, rows) in &menus {
        assert!(!rows.iter().any(|row| ids(&own).contains(&row.id)));
    }
    let redo = menus[1].1.iter().find(|row| row.id == "&Redo").unwrap();
    assert_eq!(redo.text, "&Redo\tCtrl+Shift+Z");
    // A question leaves nothing in File, so it is not on the bar.
    let _ = app.update(Msg::About);
    let (own, menus) = for_mac(app.menu_model().menus);
    assert_eq!(ids(&own), ["E&xit"]);
    assert_eq!(menus.len(), 1);
    assert_eq!(menus[0].0, "&Window");
}

// macOS gives a shortcut to the menu before the window sees it, so a field that is
// being typed in would lose its own Paste to the page.
#[test]
fn shortcuts_are_the_menus_only_where_the_page_would_take_them() {
    let desk = Desk::new();
    let mut app = desk.launch();
    assert!(app.menu_takes_keys());
    let (_desk, mut book) = page(Kind::Book, State::Typed);
    assert!(book.menu_takes_keys());
    let _ = book.update(Msg::Composing(true));
    assert!(!book.menu_takes_keys(), "a word is being put together");
    let _ = book.update(Msg::Composing(false));
    let _ = book.update(Msg::Key(Key::Named(Named::F6), Modifiers::empty(), false));
    assert!(!book.menu_takes_keys(), "the chapter list has the keyboard");
    let _ = book.update(Msg::TitleEdit);
    assert!(book.naming.is_some());
    assert!(!book.menu_takes_keys(), "a chapter is being named");
    let _ = app.update(Msg::About);
    assert!(app.menu_takes_keys());
}

#[test]
fn shortcuts_are_named_as_on_the_keyboard() {
    let names = |mac| key_names(mac).map(|(keys, _)| keys).collect::<Vec<_>>();
    assert_eq!(names(false).len(), KEYS.len());
    assert!(names(false).contains(&"Ctrl+N, Ctrl+O".into()));
    let mac = names(true);
    assert_eq!(mac[0], "F6");
    assert!(mac.contains(&"Cmd+Z, Cmd+Shift+Z".into()));
    assert!(mac.contains(&"Option+Up, Option+Down, Delete".into()));
    assert!(
        !mac.iter()
            .any(|keys| keys.contains("Ctrl") || keys.contains("Alt"))
    );
}

// The keyboard list names every command that has keys of its own.
#[test]
fn the_keyboard_list_names_plain_paste() {
    let listed = |mac| {
        key_names(mac)
            .find(|(_, what)| *what == "Paste as plain text")
            .map(|(keys, _)| keys)
    };
    assert_eq!(listed(false).as_deref(), Some("Ctrl+Shift+V"));
    assert_eq!(listed(true).as_deref(), Some("Cmd+Shift+V"));
}
#[test]
fn the_keyboard_list_names_the_actions_key() {
    let listed = key_names(false).find(|(_, what)| *what == "Actions for a book or a shelf");
    assert_eq!(listed.map(|(keys, _)| keys).as_deref(), Some("Shift+F10"));
}
#[test]
fn messages_name_the_keys_of_this_computer() {
    let says = "Sticky note removed. Ctrl+Z brings it back.";
    assert_eq!(keys_on(false, says), says);
    assert_eq!(
        keys_on(true, says),
        "Sticky note removed. Cmd+Z brings it back."
    );
    let mut app = App::default();
    app.say(says.into());
    assert_eq!(app.counter(), keys_here(says));
}
