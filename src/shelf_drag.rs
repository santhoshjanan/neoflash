//! Dragging a cover to another shelf, or a shelf by its name (Task 78).
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dragged {
    Book(Item),
    Shelf(String),
}
// What the mouse holds.
pub struct Held {
    what: Dragged,
    from: Option<iced::Point>,
    moving: bool,
    // The shelf under the pointer, by its place: a bound one may share a name.
    over: Option<usize>,
}
impl App {
    // The pointer came to a cover or a shelf's name, or left it.
    pub(crate) fn point_shelf(&mut self, what: Dragged, there: bool) {
        if there {
            self.shelf_point = Some(what);
        } else if self.shelf_point.as_ref() == Some(&what) {
            self.shelf_point = None;
        }
    }
    pub(crate) fn over_shelf(&mut self, place: usize, there: bool) {
        if let Some(held) = &mut self.shelf_held {
            if there {
                held.over = Some(place);
            } else if held.over == Some(place) {
                held.over = None;
            }
        }
    }
    pub(crate) fn take_hold(&mut self) {
        let free = self.ask.is_none() && self.bar.is_none() && self.settings_dir.is_some();
        self.shelf_held = self.shelf_point.clone().filter(|_| free).map(|what| Held {
            what,
            from: None,
            moving: false,
            over: None,
        });
    }
    pub(crate) fn pull(&mut self, at: iced::Point) {
        if let Some(held) = &mut self.shelf_held {
            let from = *held.from.get_or_insert(at);
            held.moving |= from.distance(at) > 5.;
        }
    }
    // A button reports its click when a drag ends on it.
    pub(crate) fn pulling(&self) -> bool {
        self.shelf_held.as_ref().is_some_and(|held| held.moving)
    }
    // Whether letting go on this shelf would change anything.
    fn takes(&self, shelf: &shelves::Combined, what: &Dragged) -> bool {
        match what {
            Dragged::Book(item) => !shelf.bound && !shelf.items.contains(item),
            Dragged::Shelf(name) => shelf.name != *name,
        }
    }
    pub(crate) fn marks(&self, place: usize, shelf: &shelves::Combined) -> bool {
        let held = self.shelf_held.as_ref();
        held.is_some_and(|h| h.moving && h.over == Some(place) && self.takes(shelf, &h.what))
    }
    pub(crate) fn let_go(&mut self) {
        let Some(held) = self.shelf_held.take().filter(|held| held.moving) else {
            return;
        };
        let target = held
            .over
            .and_then(|place| self.combined().into_iter().nth(place));
        let Some(target) = target.filter(|shelf| self.takes(shelf, &held.what)) else {
            return;
        };
        // The covers move under the pointer.
        self.shelf_point = None;
        match held.what {
            Dragged::Book(item) => {
                self.ask = Some(Ask::Actions {
                    item,
                    list: Choices::Moves,
                    failed: None,
                });
                self.move_to(&target.name);
            }
            Dragged::Shelf(name) => self.place_shelf(&name, &target.name),
        }
    }
    fn place_shelf(&mut self, name: &str, at: &str) {
        let all = self.combined();
        let placed = self.kept_shelves().and_then(|(dir, mut kept)| {
            kept.take_place(&all, name, at);
            shelves::save(&dir, &kept).map_err(|error| error.to_string())
        });
        if let Err(why) = placed {
            self.ask = Some(Ask::ShelfActions {
                name: name.to_owned(),
                failed: Some(format!("Not moved. {why}")),
            });
            self.focus = Some(0);
            return;
        }
        self.enter_shelf();
        self.focus_shelf(name);
    }
}
