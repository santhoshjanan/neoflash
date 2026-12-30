use super::*;
use crate::shelf::tests::{Desk, focused, imported, open, press, read, set_up};
use keyboard::{
    Location,
    key::{Code, NativeCode},
};
use menu::Menu::*;

fn letter(app: &mut App, c: &str, modifiers: Modifiers) {
    let _ = app.update(Msg::Key(Key::Character(c.into()), modifiers, false));
}
fn text_page(desk: &Desk) -> App {
    let mut app = desk.launch();
    app.drawn = true;
    open(&mut app, &desk.file("page.txt", "Words"));
    app
}
fn labels(app: &App) -> Vec<&'static str> {
    let (_, items, _) = app.opened().unwrap();
    items.iter().map(|item| item.label).collect()
}
fn row(app: &App) -> &'static str {
    let (_, items, at) = app.opened().unwrap();
    items[at].label
}
fn shown(app: &App) -> Option<Menu> {
    app.opened().map(|(menu, ..)| menu)
}

#[test]
fn alt_and_a_letter_opens_its_menu_and_the_arrows_move() {
    let desk = Desk::new();
    let mut app = text_page(&desk);
    letter(&mut app, "f", Modifiers::ALT);
    assert_eq!((shown(&app), row(&app)), (Some(File), "&New"));
    assert!(!app.typing() && app.field().is_none());
    let _ = app.view();
    press(&mut app, Named::ArrowUp);
    assert_eq!(row(&app), "E&xit");
    press(&mut app, Named::ArrowDown);
    press(&mut app, Named::ArrowDown);
    assert_eq!(row(&app), "&Open…");
    press(&mut app, Named::End);
    assert_eq!(row(&app), "E&xit");
    press(&mut app, Named::Home);
    assert_eq!(row(&app), "&New");
    press(&mut app, Named::ArrowLeft);
    assert_eq!(
        (shown(&app), row(&app)),
        (Some(Help), "&Keyboard shortcuts")
    );
    press(&mut app, Named::ArrowRight);
    press(&mut app, Named::ArrowRight);
    assert_eq!(shown(&app), Some(Edit));
    // Another letter with Alt changes the menu, and Escape goes back to the page.
    letter(&mut app, "v", Modifiers::ALT);
    assert_eq!(shown(&app), Some(View));
    press(&mut app, Named::Escape);
    assert!(app.opened().is_none() && app.typing());
}
#[test]
fn f10_opens_the_first_menu_and_closes_it() {
    let desk = Desk::new();
    let mut app = text_page(&desk);
    press(&mut app, Named::F10);
    assert_eq!(shown(&app), Some(File));
    press(&mut app, Named::F10);
    assert!(app.opened().is_none() && app.typing());
}
#[test]
fn enter_or_the_underlined_letter_does_the_command() {
    let desk = Desk::new();
    let mut app = text_page(&desk);
    letter(&mut app, "h", Modifiers::ALT);
    press(&mut app, Named::ArrowDown);
    press(&mut app, Named::Enter);
    assert!(matches!(app.ask, Some(Ask::About)) && app.opened().is_none());
    // The key is still down. It must not press Close.
    assert!(app.held);
    let _ = app.update(Msg::Released);
    press(&mut app, Named::Escape);
    letter(&mut app, "v", Modifiers::ALT);
    letter(&mut app, "N", Modifiers::empty());
    assert!(app.prefs.night && app.opened().is_none() && app.held);
    let _ = app.update(Msg::Released);
    // A letter that no command has does nothing.
    letter(&mut app, "v", Modifiers::ALT);
    letter(&mut app, "z", Modifiers::empty());
    letter(&mut app, "n", Modifiers::CTRL);
    assert_eq!(shown(&app), Some(View));
    assert_eq!(app.editor.text(), "Words");
}
#[test]
fn a_held_key_chooses_nothing() {
    let desk = Desk::new();
    let mut app = text_page(&desk);
    let again = |app: &mut App, key: Key, modifiers| {
        let _ = app.update(Msg::Key(key, modifiers, true));
    };
    again(&mut app, Key::Character("f".into()), Modifiers::ALT);
    assert!(app.opened().is_none());
    letter(&mut app, "v", Modifiers::ALT);
    again(&mut app, Key::Named(Named::Enter), Modifiers::empty());
    again(&mut app, Key::Character("n".into()), Modifiers::empty());
    assert!(shown(&app) == Some(View) && !app.prefs.night);
    // An arrow key may be held.
    again(&mut app, Key::Named(Named::ArrowDown), Modifiers::empty());
    assert_eq!(row(&app), "Page: &Night");
}
#[test]
fn the_input_method_keeps_its_keys() {
    let desk = Desk::new();
    let mut app = text_page(&desk);
    let _ = app.update(Msg::Composing(true));
    letter(&mut app, "f", Modifiers::ALT);
    press(&mut app, Named::F10);
    assert!(app.opened().is_none());
}
#[test]
fn only_what_works_is_offered() {
    let desk = Desk::new();
    let mut app = set_up(&desk);
    app.drawn = true;
    let was = focused(&app);
    // The Bookshelf has no Edit menu.
    letter(&mut app, "e", Modifiers::ALT);
    assert!(app.opened().is_none());
    letter(&mut app, "f", Modifiers::ALT);
    assert!(labels(&app).contains(&"&Import…"));
    let _ = app.view();
    press(&mut app, Named::Escape);
    assert_eq!(focused(&app), was);
    // Over a question only leaving is offered.
    let _ = app.update(Msg::About);
    letter(&mut app, "f", Modifiers::ALT);
    assert_eq!(labels(&app), ["E&xit"]);
    press(&mut app, Named::Escape);
    assert!(app.opened().is_none() && app.ask.is_some());
}
#[test]
fn the_bar_hides_while_typing_and_the_text_stays() {
    use crate::theme::tests::page_bounds;
    let desk = Desk::new();
    let (mut app, id, _) = imported(&desk);
    read(&mut app, id, "book-salt");
    let size = iced::Size::new(1050., 780.);
    let without = page_bounds(&app, size);
    app.drawn = true;
    let before = page_bounds(&app, size);
    assert_eq!(before.y, without.y + HEIGHT);
    crate::shelf::tests::type_in(&mut app, "x");
    assert!(app.quiet());
    assert_eq!(page_bounds(&app, size), before);
    letter(&mut app, "f", Modifiers::ALT);
    assert!(!app.quiet() && app.opened().is_some());
    assert_eq!(page_bounds(&app, size), before);
}
#[test]
fn the_pointer_works_the_menu_too() {
    let desk = Desk::new();
    let mut app = text_page(&desk);
    let _ = app.update(Msg::Bar(Some(View)));
    assert_eq!(shown(&app), Some(View));
    let _ = app.update(Msg::Chosen("Page: &Night".into()));
    assert!(app.opened().is_none() && app.prefs.night);
    let _ = app.update(Msg::Bar(Some(File)));
    let _ = app.update(Msg::Bar(None));
    assert!(app.opened().is_none());
    // Another window takes the keyboard, and the menu closes.
    let _ = app.update(Msg::Bar(Some(File)));
    let _ = app.update(Msg::Unfocused);
    assert!(app.opened().is_none());
}
#[test]
fn where_the_system_has_a_menu_none_is_drawn() {
    let desk = Desk::new();
    let mut app = desk.launch();
    open(&mut app, &desk.file("page.txt", "Words"));
    letter(&mut app, "f", Modifiers::ALT);
    let _ = app.update(Msg::Bar(Some(File)));
    press(&mut app, Named::F10);
    assert!(app.opened().is_none() && app.typing());
    assert_eq!(NEEDED, cfg!(target_os = "linux"));
}

// What the page and its fields make of a key, as the window would send it.
fn typed(app: &App, field: &'static str, c: &str, code: Code, modifiers: Modifiers) -> Vec<Msg> {
    use iced::advanced::{clipboard, renderer::Headless, widget::operation::focusable};
    use iced_runtime::{UserInterface, user_interface::Cache};
    let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        Font::DEFAULT,
        iced::Pixels(16.),
        Some("tiny-skia"),
    ))
    .unwrap();
    let size = iced::Size::new(1050., 780.);
    let mut ui = UserInterface::build(app.view(), size, Cache::new(), &mut renderer);
    ui.operate(&renderer, &mut focusable::focus::<()>(field.into()));
    let key = Event::Keyboard(keyboard::Event::KeyPressed {
        key: Key::Character(c.into()),
        modified_key: Key::Character(c.into()),
        physical_key: Physical::Code(code),
        location: Location::Standard,
        modifiers,
        text: Some(c.into()),
        repeat: false,
    });
    let mut all = Vec::new();
    let _ = ui.update(
        &[key],
        iced::mouse::Cursor::Unavailable,
        &mut renderer,
        &mut clipboard::Null,
        &mut all,
    );
    all
}
#[test]
fn a_menu_letter_is_never_typed() {
    let desk = Desk::new();
    let mut app = set_up(&desk);
    app.drawn = true;
    let _ = app.update(Msg::New);
    let field = app.field().unwrap();
    let plain = Modifiers::empty();
    assert!(!typed(&app, field, "f", Code::KeyF, plain).is_empty());
    assert!(typed(&app, field, "f", Code::KeyF, Modifiers::ALT).is_empty());
    // The same key on a Malayalam layout.
    assert!(typed(&app, field, "ി", Code::KeyF, Modifiers::ALT).is_empty());
    assert!(!typed(&app, field, "ി", Code::KeyF, plain).is_empty());
    letter(&mut app, "f", Modifiers::ALT);
    assert!(typed(&app, field, "f", Code::KeyF, plain).is_empty());
}
#[test]
fn keys_are_read_by_their_place_on_other_layouts() {
    let ka = Key::Character("ി".into());
    assert_eq!(
        latin(ka.clone(), Physical::Code(Code::KeyF)),
        Key::Character("f".into())
    );
    let enter = Key::Named(Named::Enter);
    assert_eq!(latin(enter.clone(), Physical::Code(Code::Enter)), enter);
    let unknown = Physical::Unidentified(NativeCode::Unidentified);
    assert_eq!(latin(ka.clone(), unknown), ka);
}
#[test]
fn a_closed_bar_hears_only_its_letters_and_an_open_one_every_key() {
    let pressed = |c: &str, code, modifiers, repeat| {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Character(c.into()),
            modified_key: Key::Character(c.into()),
            physical_key: Physical::Code(code),
            location: Location::Standard,
            modifiers,
            text: Some(c.into()),
            repeat,
        })
    };
    let from = |hear: fn(Event, event::Status, window::Id) -> Option<Msg>, event| match hear(
        event,
        event::Status::Ignored,
        window::Id::unique(),
    ) {
        Some(Msg::Key(Key::Character(c), ..)) => Some(c.to_string()),
        _ => None,
    };
    let (alt, plain) = (Modifiers::ALT, Modifiers::empty());
    // Alt+F, also on a Malayalam layout.
    for c in ["f", "ി"] {
        let heard = from(letters, pressed(c, Code::KeyF, alt, false));
        assert_eq!(heard.as_deref(), Some("f"));
    }
    assert!(from(letters, pressed("f", Code::KeyF, plain, false)).is_none());
    assert!(from(letters, pressed("f", Code::KeyF, alt, true)).is_none());
    assert!(from(letters, pressed("z", Code::KeyZ, alt, false)).is_none());
    let heard = from(every, pressed("ി", Code::KeyF, plain, false));
    assert_eq!(heard.as_deref(), Some("f"));
    let moved = Event::Mouse(iced::mouse::Event::CursorLeft);
    assert!(from(every, moved.clone()).is_none() && from(letters, moved).is_none());
}
#[test]
fn each_menu_opens_under_its_title() {
    use iced::advanced::{
        layout::Limits,
        renderer::Headless,
        widget::{Id, operation::Operation},
    };
    struct Find(Vec<(Id, Rectangle)>);
    impl Operation for Find {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
            self.0.extend(id.map(|id| (id.clone(), bounds)));
        }
    }
    let renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        Font::DEFAULT,
        iced::Pixels(16.),
        Some("tiny-skia"),
    ))
    .unwrap();
    let desk = Desk::new();
    let mut app = text_page(&desk);
    let mut last = 0.;
    for (menu, ..) in MENUS {
        let _ = app.update(Msg::Bar(Some(menu)));
        let mut view = app.view();
        let mut tree = Tree::new(&view);
        // The smallest window there is.
        let limits = Limits::new(Size::ZERO, Size::new(780., 480.));
        let node = view.as_widget_mut().layout(&mut tree, &renderer, &limits);
        let mut found = Find(Vec::new());
        let place = Layout::new(&node);
        view.as_widget_mut()
            .operate(&mut tree, place, &renderer, &mut found);
        let of = |name: &'static str| {
            let mut all = found.0.iter().filter(|(id, _)| *id == Id::new(name));
            all.next().unwrap().1
        };
        let (title, list) = (of("menu-title"), of("menu-list"));
        assert!(
            (title.x - list.x).abs() < 0.5,
            "{menu:?} {title:?} {list:?}"
        );
        assert!(list.x + list.width <= 780. && list.y >= title.y + title.height);
        assert!(menu == File || title.x > last, "{menu:?}");
        last = title.x;
    }
}
// macOS gives the letter of a shortcut as text to type.
#[cfg(target_os = "macos")]
#[test]
fn a_shortcut_is_never_typed() {
    let desk = Desk::new();
    let mut app = set_up(&desk);
    let _ = app.update(Msg::New);
    let title = app.field().unwrap();
    let plain = Modifiers::empty();
    let typed_on = |app: &App, field| {
        assert!(!typed(app, field, "k", Code::KeyK, plain).is_empty());
        assert!(!typed(app, field, "˚", Code::KeyK, Modifiers::ALT).is_empty());
        for keys in [Modifiers::COMMAND, Modifiers::COMMAND | Modifiers::SHIFT] {
            let all = typed(app, field, "k", Code::KeyK, keys);
            assert!(all.is_empty(), "{field}: {all:?}");
            let all = typed(app, field, "ക", Code::KeyK, keys);
            assert!(all.is_empty(), "{field}: {all:?}");
        }
    };
    typed_on(&app, title);
    let _ = app.update(Msg::Story);
    typed_on(&app, "title");
    typed_on(&app, "draft");
    // A shortcut of the page still works there.
    let all = typed(&app, "draft", "b", Code::KeyB, Modifiers::COMMAND);
    assert!(!all.is_empty());
}
