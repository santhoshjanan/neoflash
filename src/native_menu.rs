// The menu bar that Windows draws. Every function here runs on the window's thread.
use crate::menu::Model;
use iced::futures::{Stream, channel::mpsc};
use iced::window::{Window, raw_window_handle::RawWindowHandle};

#[cfg(windows)]
mod bar {
    use super::Model;
    use muda::{CheckMenuItem, IsMenuItem, Menu, MenuItem, MenuTheme, Submenu};
    use std::cell::RefCell;

    struct Bar {
        menu: Menu,
        parts: Vec<(&'static str, Submenu)>,
    }
    thread_local! {
        static BAR: RefCell<Option<Bar>> = const { RefCell::new(None) };
    }

    pub fn show(window: isize, model: &Model) -> muda::Result<()> {
        BAR.with_borrow_mut(|held| {
            let new = held.is_none();
            let bar = held.get_or_insert_with(|| Bar {
                menu: Menu::new(),
                parts: Vec::new(),
            });
            // The titles stay in place while only their commands change.
            let same = bar.parts.iter().map(|(title, _)| title);
            if !same.eq(model.menus.iter().map(|(title, _)| title)) {
                for (_, part) in bar.parts.drain(..) {
                    bar.menu.remove(&part)?;
                }
                for (title, _) in &model.menus {
                    let part = Submenu::new(title, true);
                    bar.menu.append(&part)?;
                    bar.parts.push((title, part));
                }
            }
            for ((_, rows), (_, part)) in model.menus.iter().zip(&bar.parts) {
                while part.remove_at(0).is_some() {}
                for row in rows {
                    let item: Box<dyn IsMenuItem> = match row.checked {
                        Some(on) => {
                            Box::new(CheckMenuItem::with_id(row.id, &row.text, true, on, None))
                        }
                        None => Box::new(MenuItem::with_id(row.id, &row.text, true, None)),
                    };
                    part.append(item.as_ref())?;
                }
            }
            let theme = if model.night {
                MenuTheme::Dark
            } else {
                MenuTheme::Light
            };
            // The window handle belongs to the window this thread is showing.
            unsafe {
                if new {
                    bar.menu.init_for_hwnd_with_theme(window, theme)
                } else {
                    bar.menu.set_theme_for_hwnd(window, theme)
                }
            }
        })
    }
}

fn handle(window: &dyn Window) -> Option<isize> {
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(window) => Some(window.hwnd.get()),
        _ => None,
    }
}

pub fn show(window: &dyn Window, model: &Model) {
    #[cfg(windows)]
    if let Some(window) = handle(window) {
        // Without a menu, the keyboard shortcuts still work.
        let _ = bar::show(window, model);
    }
    #[cfg(not(windows))]
    let _ = (handle(window), model);
}

// Opens the menu with this letter. The layer under Iced passes F10 and Alt alone
// to Windows, but not Alt with a letter.
pub fn open(window: &dyn Window, letter: char) {
    #[cfg(windows)]
    if let Some(window) = handle(window) {
        use windows_sys::Win32::UI::WindowsAndMessaging as win;
        // Posted, so that the menu opens after this message has been dealt with.
        unsafe {
            win::PostMessageW(
                window as _,
                win::WM_SYSCOMMAND,
                win::SC_KEYMENU as usize,
                letter as isize,
            );
        }
    }
    #[cfg(not(windows))]
    let _ = (handle(window), letter);
}

// The commands chosen from the menu.
pub fn chosen() -> impl Stream<Item = String> {
    let (send, receive) = mpsc::unbounded();
    #[cfg(windows)]
    muda::MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |event: muda::MenuEvent| {
        let _ = send.unbounded_send(event.id.0);
    })));
    #[cfg(not(windows))]
    drop(send);
    receive
}
