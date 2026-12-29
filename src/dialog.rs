// The windows that the system draws: choosing a file, and short messages.
// Each one belongs to NeoFlash's own window. Otherwise it can go behind that
// window, which does not answer while the other is open. Everything here runs
// on the window's thread.
use iced::window::{
    Window,
    raw_window_handle::{
        DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawWindowHandle,
        WindowHandle,
    },
};
use rfd::{FileDialog, MessageDialog};
use std::cell::Cell;

thread_local! {
    static OWNER: Cell<Option<RawWindowHandle>> = const { Cell::new(None) };
}
// Only on Windows. On Linux the desktop draws these windows itself.
pub fn own(window: &dyn Window) {
    let handle = window.window_handle().ok().map(|handle| handle.as_raw());
    OWNER.set(handle.filter(|handle| matches!(handle, RawWindowHandle::Win32(_))));
}
fn owner() -> Option<Owner> {
    OWNER.get().map(Owner)
}
struct Owner(RawWindowHandle);
impl HasWindowHandle for Owner {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        // The program has one window, and ends when that is closed.
        Ok(unsafe { WindowHandle::borrow_raw(self.0) })
    }
}
impl HasDisplayHandle for Owner {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(DisplayHandle::windows())
    }
}
// Asks where to write one kind of file.
pub fn save_as(
    (title, kind): (&str, &str),
    ending: &str,
    folder: &std::path::Path,
    name: &str,
) -> Option<std::path::PathBuf> {
    files()
        .set_title(title)
        .set_directory(folder)
        .set_file_name(name)
        .add_filter(kind, &[ending])
        .save_file()
}
pub fn files() -> FileDialog {
    match owner() {
        Some(owner) => FileDialog::new().set_parent(&owner),
        None => FileDialog::new(),
    }
}
pub fn message() -> MessageDialog {
    match owner() {
        Some(owner) => MessageDialog::new().set_parent(&owner),
        None => MessageDialog::new(),
    }
}
// Why a file was not saved, and what to do about it.
pub fn not_saved(error: &std::io::Error) -> String {
    use std::io::ErrorKind::{AlreadyExists, NotFound, PermissionDenied};
    match error.kind() {
        AlreadyExists => {
            "A file with this name is already there. Choose Save As and a new filename.".into()
        }
        // Controlled folder access answers with either of these.
        PermissionDenied | NotFound if cfg!(windows) => format!(
            "NeoFlash cannot write in this folder. Choose Save As and another folder.\n\n\
             Windows may be protecting it. To use it, allow NeoFlash under Controlled folder \
             access in Windows Security.\n\n{error}"
        ),
        _ => format!("{error}\n\nFor Save As, choose a new filename."),
    }
}
#[cfg(all(test, windows))]
#[path = "dialog_tests.rs"]
mod tests;
