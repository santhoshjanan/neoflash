use super::*;
use tempfile::tempdir;

fn text(text: &str, line: usize, column: usize) -> Draft {
    let text = text.into();
    Draft::Text { text, line, column }
}
#[test]
fn recovery_survives_restart_and_is_exclusive() {
    let dir = tempdir().unwrap();
    let store = Recovery::acquire(dir.path()).unwrap();
    assert!(store.read().unwrap().is_none());
    assert!(Recovery::acquire(dir.path()).is_err());
    store.write(&text("മഴ\nhello", 1, 3)).unwrap();
    drop(store);
    let store = Recovery::acquire(dir.path()).unwrap();
    assert_eq!(store.read().unwrap(), Some(text("മഴ\nhello", 1, 3)));
    store.clear().unwrap();
    store.clear().unwrap();
    assert!(store.read().unwrap().is_none());
}
#[test]
fn partial_replacement_leaves_previous_draft() {
    let dir = tempdir().unwrap();
    let store = Recovery::acquire(dir.path()).unwrap();
    store.write(&text("before", 0, 6)).unwrap();
    let failed = store.replace(|file| {
        file.write_all(b"partial")?;
        Err(io::Error::from(io::ErrorKind::PermissionDenied))
    });
    assert_eq!(failed.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
    assert_eq!(store.read().unwrap(), Some(text("before", 0, 6)));
    store.write(&text("after", 0, 5)).unwrap();
    assert_eq!(store.read().unwrap(), Some(text("after", 0, 5)));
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
fn chapter() -> Draft {
    Draft::Chapter {
        copy: if cfg!(windows) {
            r"C:\എന്റെ 100% പുസ്തകം".into()
        } else {
            "/എന്റെ 100% പുസ്തകം".into()
        },
        folder: "book-മഴ".into(),
        id: "ch-1".into(),
        before: "<p>Old.</p>\r\n".into(),
        html: "<p>One</p><p><i>മഴ ന്\u{200d}</i></p>".into(),
        line: 1,
        column: 3,
    }
}
#[test]
fn a_chapter_draft_returns_exactly() {
    let dir = tempdir().unwrap();
    let store = Recovery::acquire(dir.path()).unwrap();
    store.write(&chapter()).unwrap();
    drop(store);
    let store = Recovery::acquire(dir.path()).unwrap();
    assert_eq!(store.read().unwrap(), Some(chapter()));
    // An empty chapter that was empty before.
    let empty = Draft::Chapter {
        copy: dir.path().into(),
        folder: "b".into(),
        id: "c".into(),
        before: String::new(),
        html: String::new(),
        line: 0,
        column: 0,
    };
    store.write(&empty).unwrap();
    assert_eq!(store.read().unwrap(), Some(empty));
}
#[test]
fn a_cut_or_changed_chapter_draft_is_refused_and_kept() {
    let dir = tempdir().unwrap();
    let store = Recovery::acquire(dir.path()).unwrap();
    store.write(&chapter()).unwrap();
    let whole = fs::read(&store.path).unwrap();
    let mut wrong: Vec<Vec<u8>> = (0..whole.len()).map(|end| whole[..end].to_vec()).collect();
    wrong.push([&whole[..], b"x"].concat());
    let change = |from: &str, to: &str| {
        let text = String::from_utf8(whole.clone()).unwrap();
        assert!(text.contains(from));
        text.replacen(from, to, 1).into_bytes()
    };
    wrong.push(change("NF2 1 3", "NF2 1 4"));
    wrong.push(change("NF2 1 3", "NF2 9 0"));
    wrong.push(change("NF2 1 3", "NF2 1 3 7"));
    wrong.push(change("NF2 1 3", "NF4 1 3"));
    wrong.push(change("<i>", "<p>"));
    wrong.push(change("0025", "00zz"));
    for bytes in wrong {
        fs::write(&store.path, &bytes).unwrap();
        assert!(store.read().is_err(), "{}", String::from_utf8_lossy(&bytes));
        assert_eq!(fs::read(&store.path).unwrap(), bytes);
    }
}
#[test]
fn a_draft_of_notes_returns_exactly_and_a_cut_one_is_refused() {
    let dir = tempdir().unwrap();
    let store = Recovery::acquire(dir.path()).unwrap();
    // NEO can leave words outside any paragraph, and the caret may be in them.
    for (page, html) in [
        (Page::Book, "മഴ Appu<p>Tide</p>"),
        (Page::Chapter("ch-1".into()), "<p>മഴ</p>"),
        (Page::Book, "മഴ"),
    ] {
        let draft = Draft::Notes {
            copy: dir.path().join("100% പുസ്തകം"),
            folder: "book-മഴ".into(),
            page,
            before: "Old\r\n".into(),
            html: html.into(),
            line: 0,
            column: 6,
        };
        store.write(&draft).unwrap();
        assert_eq!(store.read().unwrap(), Some(draft));
    }
    let whole = fs::read(&store.path).unwrap();
    assert!(whole.starts_with(b"NF3 0 6 "));
    for end in 0..whole.len() {
        fs::write(&store.path, &whole[..end]).unwrap();
        assert!(store.read().is_err());
    }
}
#[test]
fn text_drafts_keep_their_exact_format() {
    let dir = tempdir().unwrap();
    let store = Recovery::acquire(dir.path()).unwrap();
    store.write(&text("മഴ\nhello", 1, 3)).unwrap();
    let bytes = fs::read_to_string(&store.path).unwrap();
    assert_eq!(bytes, "NF1 1 3 12\nമഴ\nhello");
}

// A program being started holds a copy of every open file for a moment.
#[test]
fn closing_recovery_frees_it_even_while_a_copy_of_the_file_is_open() {
    let dir = tempfile::tempdir().unwrap();
    let held = Recovery::acquire(dir.path()).unwrap();
    let _copy = held._lock.try_clone().unwrap();
    assert!(Recovery::acquire(dir.path()).is_err());
    drop(held);
    assert!(Recovery::acquire(dir.path()).is_ok());
}
