use super::*;
use tempfile::tempdir;

#[test]
fn recovery_survives_restart_and_is_exclusive() {
    let dir = tempdir().unwrap();
    let store = Recovery::acquire(dir.path()).unwrap();
    assert!(store.read().unwrap().is_none());
    assert!(Recovery::acquire(dir.path()).is_err());
    store.write("മഴ\nhello", 1, 3).unwrap();
    drop(store);
    let store = Recovery::acquire(dir.path()).unwrap();
    assert_eq!(store.read().unwrap(), Some(("മഴ\nhello".into(), 1, 3)));
    store.clear().unwrap();
    store.clear().unwrap();
    assert!(store.read().unwrap().is_none());
}
#[test]
fn partial_replacement_leaves_previous_draft() {
    let dir = tempdir().unwrap();
    let store = Recovery::acquire(dir.path()).unwrap();
    store.write("before", 0, 6).unwrap();
    let failed = store.replace(|file| {
        file.write_all(b"partial")?;
        Err(io::Error::from(io::ErrorKind::PermissionDenied))
    });
    assert_eq!(failed.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
    assert_eq!(store.read().unwrap().unwrap().0, "before");
    store.write("after", 0, 5).unwrap();
    assert_eq!(store.read().unwrap().unwrap().0, "after");
}
#[test]
fn malformed_recovery_is_never_loaded_or_removed() {
    let dir = tempdir().unwrap();
    let store = Recovery::acquire(dir.path()).unwrap();
    for bytes in [
        "truncated",
        "NF1 0 1 3\nമ",
        "NF1 0 0 12\nshort",
        "NF1 1 0 1\na",
        "NF1 x 0 0\n",
    ] {
        fs::write(&store.path, bytes).unwrap();
        assert!(store.read().is_err());
        assert_eq!(fs::read_to_string(&store.path).unwrap(), bytes);
    }
}
#[test]
fn local_recovery_location_is_application_specific() {
    assert!(directory().unwrap().ends_with("NeoFlash"));
    assert_eq!(
        location(None, Some("home".into())).unwrap(),
        Path::new("home/.local/state/NeoFlash")
    );
    assert!(location(None, None).is_err());
    let dir = tempdir().unwrap();
    let store = Recovery::acquire(dir.path()).unwrap();
    fs::create_dir(&store.path).unwrap();
    assert!(store.read().is_err());
}
