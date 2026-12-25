// The menu bar that Windows or macOS draws. Every function here runs on the window's thread.
use crate::menu::Model;
use iced::futures::{Stream, channel::mpsc};
use iced::window::Window;
#[cfg(windows)]
use iced::window::raw_window_handle::RawWindowHandle;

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

#[cfg(target_os = "macos")]
mod bar {
    use crate::menu::{Model, Row, for_mac};
    use muda::{
        CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu,
        accelerator::Accelerator,
    };
    use std::cell::RefCell;

    struct Bar {
        menu: Menu,
        // Named after the program by macOS, and always first.
        own: Submenu,
        parts: Vec<(&'static str, Submenu)>,
    }
    thread_local! {
        static BAR: RefCell<Option<Bar>> = const { RefCell::new(None) };
    }

    // Ctrl is Command here. The other keys, such as F6, are left to the window.
    pub fn shortcut(keys: &str) -> Option<Accelerator> {
        let keys = keys.strip_prefix("Ctrl+")?;
        format!("Cmd+{keys}").parse().ok()
    }
    fn command(row: &Row, takes_keys: bool) -> Box<dyn IsMenuItem> {
        let (name, keys) = row.text.split_once('\t').unwrap_or((&row.text, ""));
        let keys = shortcut(keys).filter(|_| takes_keys);
        match row.checked {
            Some(on) => Box::new(CheckMenuItem::with_id(row.id, name, true, on, keys)),
            None => Box::new(MenuItem::with_id(row.id, name, true, keys)),
        }
    }

    // It stays in sight while the writer types, as it is not on the window.
    pub fn show(model: &Model) -> muda::Result<()> {
        let (own, menus) = for_mac(model.menus.clone());
        BAR.with_borrow_mut(|held| {
            let new = held.is_none();
            let bar = held.get_or_insert_with(|| Bar {
                menu: Menu::new(),
                own: Submenu::new("NeoFlash", true),
                parts: Vec::new(),
            });
            if new {
                bar.menu.append(&bar.own)?;
            }
            // The titles stay in place while only their commands change.
            let same = bar.parts.iter().map(|(title, _)| title);
            if !same.eq(menus.iter().map(|(title, _)| title)) {
                for (_, part) in bar.parts.drain(..) {
                    bar.menu.remove(&part)?;
                }
                for (title, _) in &menus {
                    let part = Submenu::new(title, true);
                    bar.menu.append(&part)?;
                    bar.parts.push((title, part));
                }
            }
            for ((_, rows), (_, part)) in menus.iter().zip(&bar.parts) {
                while part.remove_at(0).is_some() {}
                for row in rows {
                    part.append(command(row, model.takes_keys).as_ref())?;
                }
            }
            while bar.own.remove_at(0).is_some() {}
            for row in &own {
                if row.id == "E&xit" {
                    bar.own.append_items(&[
                        &PredefinedMenuItem::hide(Some("Hide NeoFlash")),
                        &PredefinedMenuItem::hide_others(None),
                        &PredefinedMenuItem::show_all(None),
                        &PredefinedMenuItem::separator(),
                    ])?;
                }
                // Nothing else in this menu may be typed, so Quit always works.
                bar.own.append(command(row, true).as_ref())?;
                if row.id != "E&xit" {
                    bar.own.append(&PredefinedMenuItem::separator())?;
                }
            }
            if new {
                bar.menu.init_for_nsapp();
            }
            Ok(())
        })
    }
}

#[cfg(windows)]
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
    #[cfg(target_os = "macos")]
    // Without a menu, the keyboard shortcuts still work.
    let _ = (window, bar::show(model));
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = (window, model);
    None
}

// The commands chosen from the menu.
pub fn chosen() -> impl Stream<Item = String> {
    let (send, receive) = mpsc::unbounded();
    #[cfg(any(windows, target_os = "macos"))]
    muda::MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |event: muda::MenuEvent| {
        let _ = send.unbounded_send(event.id.0);
    })));
    #[cfg(not(any(windows, target_os = "macos")))]
    drop(send);
    receive
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::bar::shortcut;

    #[test]
    fn every_shortcut_in_the_menus_is_one_macos_can_take() {
        for keys in ["N", "O", "S", "Shift+S", ",", "Q", "Z", "Shift+Z"] {
            assert!(shortcut(&format!("Ctrl+{keys}")).is_some(), "{keys}");
        }
        for keys in ["X", "C", "V", "A", "B", "I", "Shift+D"] {
            assert!(shortcut(&format!("Ctrl+{keys}")).is_some(), "{keys}");
        }
        for keys in ["", "F6", "Alt+F4"] {
            assert!(shortcut(keys).is_none(), "{keys}");
        }
    }
}
