use super::*;
use crate::{
    App, Msg, Screen,
    shelf::tests::{Desk, desk_relaunch, open},
};
use iced::{
    Rectangle, Size, Theme,
    advanced::{
        layout::{Layout, Limits},
        renderer::Headless,
        widget::{Id, Operation, Tree, operation::Focusable},
    },
    widget::text_editor,
};

// Where the editor is laid out in a window of this size.
pub fn page_bounds(app: &App, size: Size) -> Rectangle {
    struct Find(Vec<Rectangle>);
    impl Operation for Find {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        // The editor is named "draft".
        fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, _: &mut dyn Focusable) {
            if id == Some(&Id::new("draft")) {
                self.0.push(bounds);
            }
        }
    }
    let renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        Default::default(),
        iced::Pixels(16.),
        Some("tiny-skia"),
    ))
    .unwrap();
    let mut view = app.view();
    let mut tree = Tree::new(&view);
    let node = view
        .as_widget_mut()
        .layout(&mut tree, &renderer, &Limits::new(Size::ZERO, size));
    let mut find = Find(Vec::new());
    view.as_widget_mut()
        .operate(&mut tree, Layout::new(&node), &renderer, &mut find);
    assert_eq!(find.0.len(), 1, "one editor");
    find.0[0]
}

#[test]
fn night_keeps_text_readable_and_still() {
    for night in [false, true] {
        let p = palette(night);
        for (name, text, ground) in [
            ("ink on page", p.ink, p.page),
            ("ink on selection", p.ink, p.selection),
            ("ink on the chapter list", p.ink, p.list),
            ("ink on the current chapter", p.ink, p.now),
            ("soft on bar", p.soft, p.bar),
            ("soft on list", p.soft, p.list),
            ("accent on page", p.accent, p.page),
            ("page on accent", p.page, p.accent),
        ] {
            let ratio = contrast(text, ground);
            assert!(ratio >= 4.5, "{name}, night {night}: {ratio}");
        }
    }
    assert!(contrast(palette(true).page, palette(false).page) > 7.);
    let desk = Desk::new();
    let mut app = desk.launch();
    open(&mut app, &desk.file("page.txt", "Words on the page."));
    for size in [Size::new(780., 480.), Size::new(1050., 780.)] {
        let _ = app.update(Msg::Night(false));
        let paper = page_bounds(&app, size);
        let _ = app.update(Msg::Night(true));
        assert_eq!(page_bounds(&app, size), paper);
    }
}

#[test]
fn night_colours_the_page_and_leaves_the_bookshelf() {
    let desk = Desk::new();
    let mut app = desk.launch();
    open(&mut app, &desk.file("page.txt", "Words."));
    assert_eq!(app.theme(), Theme::Light);
    let _ = app.update(Msg::Night(true));
    assert_eq!(app.theme().palette().background, palette(true).page);
    assert_eq!(app.theme().palette().text, palette(true).ink);
    let style = crate::draft_style(&app.theme(), text_editor::Status::Active);
    assert_eq!(style.background, palette(true).page.into());
    assert_eq!(style.value, palette(true).ink);
    assert_eq!(style.selection, palette(true).selection);
    let _ = app.update(Msg::Shelf);
    assert!(app.screen == Screen::Shelf);
    assert_eq!(app.theme(), Theme::Light);
}

#[test]
fn the_page_colour_is_remembered() {
    let desk = Desk::new();
    let mut app = desk.launch();
    assert!(!app.prefs.night);
    let _ = app.update(Msg::Night(true));
    assert!(app.notice.is_none());
    let mut app = desk_relaunch(&desk, app);
    assert!(app.prefs.night);
    let _ = app.update(Msg::Night(false));
    let app = desk_relaunch(&desk, app);
    assert!(!app.prefs.night);
    let pinned = Prefs {
        night: true,
        pinned: true,
    };
    save(&desk.settings(), pinned).unwrap();
    assert_eq!(read(&desk.settings()), pinned);
    std::fs::write(desk.settings().join("view.cfg"), "nonsense\n").unwrap();
    drop(app);
    assert!(!desk.launch().prefs.night);
}
