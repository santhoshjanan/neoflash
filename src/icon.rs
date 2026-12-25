// The NeoFlash icon, drawn by tools/make-icon.py. On Windows it is in the program
// file, where build.rs puts it, and the window uses that same copy. Elsewhere the
// window is given its pixels.
use iced::window::{Icon, Window};

#[cfg(not(windows))]
pub fn pixels() -> Option<Icon> {
    let rgba = include_bytes!("../assets/icon-64.rgba");
    iced::window::icon::from_rgba(rgba.to_vec(), 64, 64).ok()
}
#[cfg(windows)]
pub fn pixels() -> Option<Icon> {
    None
}
#[cfg(not(windows))]
pub fn show(_: &dyn Window) {}
#[cfg(windows)]
pub fn show(window: &dyn Window) {
    use iced::window::raw_window_handle::RawWindowHandle::Win32;
    if let Ok(handle) = window.window_handle()
        && let Win32(handle) = handle.as_raw()
    {
        set(handle.hwnd.get() as _);
    }
}
// The title bar takes the small one. The taskbar and Alt+Tab take the big one.
#[cfg(windows)]
fn set(window: windows_sys::Win32::Foundation::HWND) {
    use windows_sys::Win32::UI::{
        HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi},
        WindowsAndMessaging::{
            ICON_BIG, ICON_SMALL, SM_CXICON, SM_CXSMICON, SendMessageW, WM_SETICON,
        },
    };
    unsafe {
        let dpi = GetDpiForWindow(window);
        for (kind, metric) in [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)] {
            let icon = load(GetSystemMetricsForDpi(metric, dpi));
            if !icon.is_null() {
                SendMessageW(window, WM_SETICON, kind as usize, icon as isize);
            }
        }
    }
}
// Icon 1 of the program file, in the picture nearest to this size.
#[cfg(windows)]
fn load(size: i32) -> windows_sys::Win32::UI::WindowsAndMessaging::HICON {
    use windows_sys::Win32::{
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::{IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW},
    };
    unsafe {
        let program = GetModuleHandleW(std::ptr::null());
        LoadImageW(program, 1 as _, IMAGE_ICON, size, size, LR_DEFAULTCOLOR)
    }
}
#[cfg(test)]
#[path = "icon_tests.rs"]
mod tests;
