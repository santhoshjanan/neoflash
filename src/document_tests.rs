use super::*;
#[test]
fn preserves_malayalam_bom_and_windows_line_endings() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.txt");
    let original = "\u{feff}Hello\r\nകേരളം ൻ ന\u{d4d}\u{200d}\r\n";
    fs::write(&path, original).unwrap();
    let mut doc = Document::open(&path).unwrap();
    assert_eq!(doc.text, "Hello\nകേരളം ൻ ന\u{d4d}\u{200d}\n");
    doc.save(&path, &format!("{}!", doc.text)).unwrap();
    assert_eq!(fs::read_to_string(path).unwrap(), format!("{original}!"));
}
#[test]
fn refuses_external_edits_and_deletions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("draft.txt");
    let mut doc = Document::default();
    doc.save(&path, "first").unwrap();
    fs::write(&path, "another writer").unwrap();
    assert!(doc.save(&path, "mine").is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "another writer");
    fs::remove_file(&path).unwrap();
    assert!(doc.save(&path, "mine").is_err());
    assert_eq!(doc.text, "first");
}
#[test]
fn never_overwrites_an_unopened_file_or_accepts_binary() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("draft.txt");
    for bytes in [vec![255], vec![0, 65]] {
        fs::write(&path, &bytes).unwrap();
        assert!(Document::open(&path).is_err());
        assert!(Document::default().save(&path, "oops").is_err());
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
}
#[test]
fn failed_save_as_keeps_original_path() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("one.txt");
    let mut d = Document::default();
    d.save(&p, "one").unwrap();
    assert!(d.save(&dir.path().join("missing/two.txt"), "two").is_err());
    assert_eq!(d.path.as_ref(), Some(&p));
    assert_eq!(d.text, "one");
}
#[test]
fn never_edit_neo_chapters_or_metadata_as_plain_text() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["book.json", "chapter.html", "notes.md", "draft"] {
        let path = dir.path().join(name);
        assert!(Document::default().save(&path, "draft").is_err());
        assert!(!path.exists());
        fs::write(&path, "contents").unwrap();
        assert!(Document::open(&path).is_err());
    }
    let path = dir.path().join("BOOK.TXT");
    Document::default().save(&path, "draft").unwrap();
    assert_eq!(Document::open(&path).unwrap().text, "draft");
}
