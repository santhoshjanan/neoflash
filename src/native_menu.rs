// The menu bar that Windows draws. Every function here runs on the window's thread.
use crate::menu::Model;
use iced::futures::{Stream, channel::mpsc};
use iced::window::{Window, raw_window_handle::RawWindowHandle};

#[cfg(windows)]
mod bar {
    use super::Model;
    use muda::{CheckMenuItem, IsMenuItem, Menu, MenuItem, MenuTheme, Submenu};
    use std::cell::RefCell;
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect;

    struct Bar {
        menu: Menu,
        parts: Vec<(&'static str, Submenu)>,
        night: bool,
        hidden: bool,
    }
    // How tall the window's own area is, as Windows measures it, and its scale.
    fn room(window: isize) -> (i32, f32) {
        let mut area = RECT::default();
        // The window handle belongs to the window this thread is showing.
        unsafe {
            GetClientRect(window as _, &mut area);
            (area.bottom, GetDpiForWindow(window as _) as f32 / 96.)
        }
    }
    thread_local! {
        static BAR: RefCell<Option<Bar>> = const { RefCell::new(None) };
    }

    // Returns how tall the menu bar is when that has just been seen.
    pub fn show(window: isize, model: &Model) -> muda::Result<Option<f32>> {
        BAR.with_borrow_mut(|held| {
            let new = held.is_none();
            let bar = held.get_or_insert_with(|| Bar {
                menu: Menu::new(),
                parts: Vec::new(),
                night: model.night,
                hidden: false,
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
            let (before, scale) = room(window);
            // The window handle belongs to the window this thread is showing.
            unsafe {
                if new {
                    bar.menu.init_for_hwnd_with_theme(window, theme)?;
                } else if bar.night != model.night {
                    bar.menu.set_theme_for_hwnd(window, theme)?;
                }
                bar.night = model.night;
                if bar.hidden != model.hidden {
                    if model.hidden {
                        bar.menu.hide_for_hwnd(window)?;
                    } else {
                        bar.menu.show_for_hwnd(window)?;
                    }
                    bar.hidden = model.hidden;
                }
            }
            let change = (room(window).0 - before).unsigned_abs();
            Ok((change > 0).then(|| change as f32 / scale))
        })
    }
}

fn handle(window: &dyn Window) -> Option<isize> {
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(window) => Some(window.hwnd.get()),
        _ => None,
    }
}

pub fn show(window: &dyn Window, model: &Model) -> Option<f32> {
    #[cfg(windows)]
    if let Some(window) = handle(window) {
        // Without a menu, the keyboard shortcuts still work.
        return bar::show(window, model).ok().flatten();
    }
    #[cfg(not(windows))]
    let _ = (handle(window), model);
    None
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
