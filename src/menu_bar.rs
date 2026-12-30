// The menu bar that NeoFlash draws where the system has none to give.
use super::*;
use crate::menu::{self, Item, MENUS, Menu};
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, mouse, overlay, renderer,
    widget::{Operation, Tree, tree},
};
use iced::keyboard::{
    Key, Modifiers,
    key::{Named, Physical},
};
use iced::widget::{column, rich_text, span, stack};
use iced::{Event, Length, Rectangle, Renderer, Size, Vector, event};

// Linux and the BSDs have no menu bar that every window may use.
pub const NEEDED: bool = cfg!(all(unix, not(target_os = "macos")));
pub const HEIGHT: f32 = 30.;
const LIST: f32 = 270.;

// The key by its place, so that the menu letters work on a Malayalam layout.
pub fn latin(key: Key, place: Physical) -> Key {
    match key.to_latin(place) {
        Some(c) => Key::Character(c.to_string().into()),
        None => key,
    }
}
fn opens(key: &Key, modifiers: Modifiers) -> Option<Menu> {
    let letter = menu::opened_by(key, modifiers)?;
    let found = MENUS.iter().find(|(.., own)| *own == letter);
    found.map(|(menu, ..)| *menu)
}
// A label before, at and after the letter that picks it.
fn parts(label: &str) -> (&str, &str, &str) {
    let (before, rest) = label.split_once('&').unwrap_or((label, ""));
    let end = rest.chars().next().map_or(0, char::len_utf8);
    (before, &rest[..end], &rest[end..])
}
// These commands end with another window in front, which gets the key's release.
fn takes_release(msg: &Msg) -> bool {
    matches!(
        msg,
        Msg::Open | Msg::Save | Msg::SaveAs | Msg::Import | Msg::Minimize | Msg::Close
    )
}
// While a menu is open every key is for it.
pub fn every(event: Event, _: event::Status, _: window::Id) -> Option<Msg> {
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            physical_key,
            modifiers,
            repeat,
            ..
        }) => Some(Msg::Key(latin(key, physical_key), modifiers, repeat)),
        _ => None,
    }
}
// While none is open, only the keys that open one.
pub fn letters(event: Event, _: event::Status, _: window::Id) -> Option<Msg> {
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            physical_key,
            modifiers,
            repeat: false,
            ..
        }) => {
            let key = latin(key, physical_key);
            opens(&key, modifiers).map(|_| Msg::Key(key, modifiers, false))
        }
        _ => None,
    }
}

impl App {
    // The open menu, its commands and which of them is highlighted.
    pub fn opened(&self) -> Option<(Menu, Vec<Item>, usize)> {
        let (menu, at) = self.bar.filter(|_| self.drawn)?;
        let items = self.items(menu);
        let last = items.len().checked_sub(1)?;
        Some((menu, items, at.min(last)))
    }
    // A menu without commands is not on the bar, and does not open.
    pub fn open_bar(&mut self, menu: Option<Menu>) {
        match menu {
            None => self.bar = None,
            Some(menu) if self.drawn && !self.items(menu).is_empty() => {
                self.stir();
                self.bar = Some((menu, 0));
            }
            Some(_) => {}
        }
    }
    // What a key does to the menu bar, or None if it is not for the bar.
    pub fn bar_key(&mut self, key: &Key, modifiers: Modifiers, repeat: bool) -> Option<Task<Msg>> {
        // While a word is being put together, the keys belong to the input method.
        if !self.drawn || self.composing {
            return None;
        }
        if let Some(menu) = opens(key, modifiers) {
            if !repeat {
                self.open_bar(Some(menu));
            }
            return Some(self.settle());
        }
        let open = self.opened();
        if *key == Key::Named(Named::F10) && modifiers.is_empty() {
            if !repeat {
                self.open_bar(open.is_none().then_some(Menu::File));
            }
            return Some(self.settle());
        }
        let (menu, items, at) = open?;
        let count = items.len();
        let mut go = |at| self.bar = Some((menu, at));
        let chosen = match key {
            Key::Named(Named::Tab) if modifiers.shift() => {
                go((at + count - 1) % count);
                None
            }
            Key::Named(Named::ArrowUp) => {
                go((at + count - 1) % count);
                None
            }
            Key::Named(Named::ArrowDown | Named::Tab) => {
                go((at + 1) % count);
                None
            }
            Key::Named(Named::Home) => {
                go(0);
                None
            }
            Key::Named(Named::End) => {
                go(count - 1);
                None
            }
            Key::Named(Named::ArrowLeft) => {
                self.open_beside(menu, true);
                None
            }
            Key::Named(Named::ArrowRight) => {
                self.open_beside(menu, false);
                None
            }
            Key::Named(Named::Escape) => {
                self.bar = None;
                None
            }
            Key::Named(Named::Enter | Named::Space) if !repeat => Some(at),
            Key::Character(c)
                if !repeat && (modifiers.is_empty() || modifiers == Modifiers::SHIFT) =>
            {
                let same = |item: &Item| parts(item.label).1.eq_ignore_ascii_case(c);
                items.iter().position(same)
            }
            _ => None,
        };
        let Some(chosen) = chosen else {
            return Some(self.settle());
        };
        self.bar = None;
        let msg = items[chosen].msg.clone();
        // The key is still down, and must not press what comes up next.
        self.held = !takes_release(&msg);
        Some(self.update(msg))
    }
    fn open_beside(&mut self, menu: Menu, back: bool) {
        let offered = |menu: &Menu| !self.items(*menu).is_empty();
        let all: Vec<_> = MENUS
            .iter()
            .map(|(menu, ..)| *menu)
            .filter(offered)
            .collect();
        let at = all.iter().position(|one| *one == menu).unwrap_or(0);
        let step = if back { all.len() - 1 } else { 1 };
        self.open_bar(Some(all[(at + step) % all.len()]));
    }

    // The bar above the window's content, and the open menu in front of it.
    pub fn with_bar<'a>(&'a self, content: Element<'a, Msg>) -> Element<'a, Msg> {
        if !self.drawn {
            return Element::new(Shield {
                content,
                drawn: false,
                open: false,
            });
        }
        // The Bookshelf is always dark.
        let colours = palette(self.screen == Screen::Shelf || self.prefs.night);
        let quiet = self.quiet();
        let open = self.opened();
        let now = open.as_ref().map(|(menu, ..)| *menu);
        let offered = MENUS
            .into_iter()
            .filter(|(menu, ..)| !self.items(*menu).is_empty());
        let titles = offered.clone().map(|(menu, name, _)| {
            let this = now == Some(menu);
            let title = button(label(name, colours.ink))
                .padding([5, 10])
                .on_press(Msg::Bar((!this).then_some(menu)))
                .style(move |_, status| flat(colours, this || status == button::Status::Hovered));
            container(title)
                .id(if this { "menu-title" } else { "other-title" })
                .into()
        });
        // Hidden while typing, the bar leaves its room empty, so nothing moves.
        let bar = container((!quiet).then(|| row(titles)))
            .width(Fill)
            .height(HEIGHT)
            .padding([0, 6])
            .align_y(iced::Center)
            .style(move |_| container::background(if quiet { colours.desk } else { colours.bar }));
        let layer: Element<'_, Msg> = match open {
            None => space().into(),
            Some((menu, items, at)) => {
                // The titles before it, unseen, put the menu under its own.
                let before =
                    offered
                        .take_while(move |(one, ..)| *one != menu)
                        .map(|(_, name, _)| {
                            container(label(name, Color::TRANSPARENT))
                                .padding([0, 10])
                                .into()
                        });
                let list = container(column(
                    items
                        .into_iter()
                        .enumerate()
                        .map(|(i, item)| command(item, i == at, colours)),
                ))
                .id("menu-list")
                .width(LIST)
                .padding(4)
                .style(move |_| container::Style {
                    background: Some(colours.page.into()),
                    border: iced::border::color(colours.rule).width(1),
                    ..Default::default()
                });
                let place = row(before).push(opaque(list)).padding([0, 6]);
                opaque(
                    mouse_area(container(place).width(Fill).height(Fill)).on_press(Msg::Bar(None)),
                )
            }
        };
        let all = column![bar, stack![content, layer].height(Fill)];
        Element::new(Shield {
            content: all.into(),
            drawn: true,
            open: now.is_some(),
        })
    }
}
fn label<'a>(name: &'static str, colour: Color) -> Element<'a, Msg> {
    let (before, letter, after) = parts(name);
    let all: [text::Span<'a, ()>; 3] = [span(before), span(letter).underline(true), span(after)];
    rich_text(all).size(14).color(colour).into()
}
fn flat(colours: theme::Palette, lit: bool) -> button::Style {
    button::Style {
        background: lit.then(|| colours.now.into()),
        text_color: colours.ink,
        ..Default::default()
    }
}
fn command<'a>(item: Item, now: bool, colours: theme::Palette) -> Element<'a, Msg> {
    let mark = if item.checked == Some(true) {
        "•"
    } else {
        ""
    };
    let line = row![
        text(mark).size(14).width(16),
        label(item.label, colours.ink),
        space().width(Fill),
        text(item.keys).size(13).color(colours.soft)
    ]
    .align_y(iced::Center);
    button(line)
        .width(Fill)
        .padding([5, 8])
        .on_press(Msg::Chosen(item.label.to_owned()))
        .style(move |_, status| flat(colours, now || status == button::Status::Hovered))
        .into()
}

// Keeps the keys of the menu bar, and the letters of shortcuts, from being typed on the
// page or in a field.
struct Shield<'a> {
    content: Element<'a, Msg>,
    drawn: bool,
    open: bool,
}
impl Widget<Msg, Theme, Renderer> for Shield<'_> {
    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }
    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }
    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }
    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content.as_widget_mut().layout(tree, renderer, limits)
    }
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let content = self.content.as_widget();
        content.draw(tree, renderer, theme, style, layout, cursor, viewport);
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let content = self.content.as_widget_mut();
        content.operate(tree, layout, renderer, operation);
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Msg>,
        viewport: &Rectangle,
    ) {
        if let Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            physical_key,
            modifiers,
            ..
        }) = event
            && self.drawn
            && (self.open || opens(&latin(key.clone(), *physical_key), *modifiers).is_some())
        {
            return;
        }
        // With Cmd, macOS still gives the letter as text, and a field would type it.
        let mut bare = None;
        if let Event::Keyboard(keyboard::Event::KeyPressed {
            modifiers,
            text: Some(_),
            ..
        }) = event
            && modifiers.macos_command()
        {
            let mut key = event.clone();
            if let Event::Keyboard(keyboard::Event::KeyPressed { text, .. }) = &mut key {
                *text = None;
            }
            bare = Some(key);
        }
        let event = bare.as_ref().unwrap_or(event);
        self.content.as_widget_mut().update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
    }
    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let content = self.content.as_widget();
        content.mouse_interaction(tree, layout, cursor, viewport, renderer)
    }
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Msg, Theme, Renderer>> {
        let content = self.content.as_widget_mut();
        content.overlay(tree, layout, renderer, viewport, translation)
    }
}

#[cfg(test)]
#[path = "menu_bar_tests.rs"]
mod tests;
