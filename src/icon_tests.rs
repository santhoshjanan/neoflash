use super::*;

#[cfg(not(windows))]
#[test]
fn the_window_has_the_icon() {
    assert!(pixels().is_some());
}
#[cfg(windows)]
#[test]
fn the_program_has_the_icon_in_every_size() {
    for size in [16, 20, 24, 32, 40, 48, 64, 256] {
        assert!(!load(size).is_null(), "{size}");
    }
}
#[cfg(windows)]
#[test]
fn the_window_has_the_icon() {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, ICON_BIG, ICON_SMALL, SendMessageW, WM_GETICON,
    };
    let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
    let none = null_mut();
    unsafe {
        // Never shown.
        let window = CreateWindowExW(
            0,
            class.as_ptr(),
            null(),
            0,
            0,
            0,
            9,
            9,
            none,
            none,
            none,
            null(),
        );
        assert!(!window.is_null());
        set(window);
        let has =
            [ICON_SMALL, ICON_BIG].map(|kind| SendMessageW(window, WM_GETICON, kind as usize, 0));
        DestroyWindow(window);
        assert!(has[0] != 0 && has[1] != 0 && has[0] != has[1], "{has:?}");
    }
}
#[test]
fn the_icon_file_holds_the_sizes_windows_asks_for() {
    let file = include_bytes!("../assets/icon.ico");
    let count = usize::from(file[4]);
    let mut sizes: Vec<_> = (0..count).map(|i| file[6 + 16 * i]).collect();
    sizes.sort();
    // 256 does not fit in a byte, and is written as 0.
    assert_eq!(sizes, [0, 16, 20, 24, 32, 40, 48, 64]);
}
