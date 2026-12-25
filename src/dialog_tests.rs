use super::*;
use iced::window::raw_window_handle::Win32WindowHandle;
use std::num::NonZeroIsize;

struct Fake(isize);
impl HasWindowHandle for Fake {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let raw = Win32WindowHandle::new(NonZeroIsize::new(self.0).unwrap());
        // Only compared, never given to Windows.
        Ok(unsafe { WindowHandle::borrow_raw(raw.into()) })
    }
}
impl HasDisplayHandle for Fake {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(DisplayHandle::windows())
    }
}
// Without an owner, a window can go behind NeoFlash, which then does not answer.
#[test]
fn system_windows_belong_to_neoflash() {
    assert!(owner().is_none());
    own(&Fake(42));
    let known = Fake(42).window_handle().unwrap().as_raw();
    assert_eq!(owner().unwrap().0, known);
    let (files, message) = (format!("{:?}", files()), format!("{:?}", message()));
    assert!(
        files.contains("42") && message.contains("42"),
        "{files} {message}"
    );
}
#[test]
fn a_failed_save_says_what_to_do() {
    use std::io::{Error, ErrorKind};
    for kind in [ErrorKind::PermissionDenied, ErrorKind::NotFound] {
        let said = not_saved(&Error::from(kind));
        assert!(said.contains("another folder") && said.contains("Controlled folder access"));
        assert!(!said.contains("new filename"));
    }
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("there.txt");
    std::fs::write(&path, "first").unwrap();
    let taken = crate::Document::default()
        .save(&path, "second")
        .unwrap_err();
    assert!(not_saved(&taken).starts_with("A file with this name is already there."));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "first");
}
