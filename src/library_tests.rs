use super::*;
use std::fs;
use tempfile::tempdir;

fn file(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, name).unwrap();
    path
}
fn paths(library: &Library) -> Vec<PathBuf> {
    library.books().map(|(_, path)| path.to_owned()).collect()
}

#[test]
fn same_named_files_are_separate_books_and_reopening_reuses_the_entry() {
    let dir = tempdir().unwrap();
    let rain = file(dir.path(), "Rain/മഴ.txt");
    let letters = file(dir.path(), "Letters/മഴ.txt");
    let mut library = Library::default();
    let first = library.register(&rain).unwrap();
    let second = library.register(&letters).unwrap();
    assert_ne!(first, second);
    assert_eq!(library.register(&rain).unwrap(), first);
    assert_eq!(library.path(first), Some(rain.as_path()));
    assert_eq!(library.path(second), Some(letters.as_path()));
    assert_eq!(paths(&library), [rain, letters]);
}
#[test]
fn another_spelling_of_the_same_path_is_the_same_book() {
    let dir = tempdir().unwrap();
    let path = file(dir.path(), "Rain/book.txt");
    let mut library = Library::default();
    let id = library.register(&path).unwrap();
    let detour = dir.path().join("Rain/../Rain/book.txt");
    assert_eq!(library.register(&detour).unwrap(), id);
    #[cfg(windows)]
    assert_eq!(
        library.register(&dir.path().join("RAIN/BOOK.TXT")).unwrap(),
        id
    );
    assert_eq!(paths(&library), [path]);
}
#[test]
fn a_relative_path_is_kept_as_an_absolute_one() {
    let mut library = Library::default();
    let id = library.register(Path::new("Cargo.toml")).unwrap();
    let expected = std::env::current_dir().unwrap().join("Cargo.toml");
    assert_eq!(library.path(id), Some(expected.as_path()));
}
#[test]
fn removing_a_book_leaves_its_file_and_never_reuses_its_id() {
    let dir = tempdir().unwrap();
    let path = file(dir.path(), "one.txt");
    let mut library = Library::default();
    let id = library.register(&path).unwrap();
    library.remove(id);
    assert!(library.path(id).is_none() && library.books().next().is_none());
    assert_eq!(fs::read_to_string(&path).unwrap(), "one.txt");
    assert_ne!(library.register(&path).unwrap(), id);
}
#[test]
fn locating_moves_the_link_but_never_onto_another_book() {
    let dir = tempdir().unwrap();
    let old = file(dir.path(), "old.txt");
    let other = file(dir.path(), "other.txt");
    let moved = file(dir.path(), "moved/old.txt");
    let mut library = Library::default();
    let id = library.register(&old).unwrap();
    library.register(&other).unwrap();
    fs::remove_file(&old).unwrap();
    assert!(library.rebind(id, &other).is_err());
    assert_eq!(library.path(id), Some(old.as_path()));
    library.rebind(id, &moved).unwrap();
    assert_eq!(paths(&library), [moved, other]);
}
#[test]
fn folders_are_shown_as_far_as_needed_to_tell_twins_apart() {
    let dir = tempdir().unwrap();
    let mut library = Library::default();
    let mut add = |name| library.register(&file(dir.path(), name)).unwrap();
    let a = add("2024/Drafts/മഴ.txt");
    let b = add("2025/Drafts/മഴ.txt");
    let c = add("2025/Drafts/Ferry.txt");
    let sep = std::path::MAIN_SEPARATOR;
    assert_eq!(library.place(a), format!("2024{sep}Drafts"));
    assert_eq!(library.place(b), format!("2025{sep}Drafts"));
    assert_eq!(library.place(c), "Drafts");
    assert_eq!(library.title(a), "മഴ");
}

fn listed(dir: &Path) -> PathBuf {
    dir.join("bookshelf")
}
#[test]
fn a_missing_list_is_empty_and_a_saved_one_keeps_ids_order_and_paths() {
    let dir = tempdir().unwrap();
    let mut library = Library::load(dir.path()).unwrap();
    assert!(library.books().next().is_none());
    let one = file(dir.path(), "100% മഴ/one.txt");
    let two = file(dir.path(), "two.txt");
    let gone = library.register(&file(dir.path(), "zero.txt")).unwrap();
    let first = library.register(&one).unwrap();
    let second = library.register(&two).unwrap();
    library.remove(gone);
    library.store(dir.path()).unwrap();
    let mut again = Library::load(dir.path()).unwrap();
    assert_eq!(paths(&again), [one.as_path(), two.as_path()]);
    assert_eq!(again.path(first), Some(one.as_path()));
    assert_eq!(again.register(&two).unwrap(), second);
    let new = again.register(&file(dir.path(), "three.txt")).unwrap();
    assert!(![gone, first, second].contains(&new));
    again.store(dir.path()).unwrap();
    again.store(dir.path()).unwrap();
}
#[cfg(windows)]
#[test]
fn a_path_that_is_not_valid_unicode_survives_the_list() {
    use std::os::windows::ffi::OsStringExt;
    let dir = tempdir().unwrap();
    let odd = std::ffi::OsString::from_wide(&[0x43, 0x3a, 0x5c, 0xd83d, 0x2e, 0x74]);
    let mut library = Library::default();
    let id = library.register(Path::new(&odd)).unwrap();
    library.store(dir.path()).unwrap();
    let again = Library::load(dir.path()).unwrap();
    assert_eq!(again.path(id), Some(Path::new(&odd)));
}
#[test]
fn a_damaged_list_is_reported_and_never_overwritten() {
    let dir = tempdir().unwrap();
    let book = file(dir.path(), "book.txt");
    for damaged in [
        &b"something else"[..],
        b"NFB1 1 1\n",
        b"NFB1 1 1\n0 C:\\cut off",
        b"NFB1 2 2\n0 C:\\a.txt\n0 C:\\b.txt\n",
        b"NFB1 1 1\n5 C:\\a.txt\n",
        b"NFB1 1 1\n0 C:\\a%00G0.txt\n",
        b"NFB1 1 1\n0 relative.txt\n",
        b"NFB2 1 1\n0 C:\\a.txt\n",
        b"\xff\xfe",
    ] {
        fs::write(listed(dir.path()), damaged).unwrap();
        assert!(Library::load(dir.path()).is_err());
        let mut library = Library::default();
        library.register(&book).unwrap();
        assert!(library.store(dir.path()).is_err());
        assert!(library.retry(dir.path()).is_err());
        assert_eq!(fs::read(listed(dir.path())).unwrap(), damaged);
    }
    // Moving the damaged list away lets Retry start a new one.
    fs::rename(listed(dir.path()), dir.path().join("damaged")).unwrap();
    let mut library = Library::default();
    library.register(&book).unwrap();
    library.retry(dir.path()).unwrap();
    assert_eq!(paths(&Library::load(dir.path()).unwrap()), [book]);
}
#[test]
fn a_list_changed_elsewhere_is_kept_and_retry_combines_both() {
    let dir = tempdir().unwrap();
    let [a, b, c] = ["a.txt", "b.txt", "c.txt"].map(|name| file(dir.path(), name));
    let mut mine = Library::default();
    mine.register(&a).unwrap();
    mine.store(dir.path()).unwrap();
    let mut theirs = Library::load(dir.path()).unwrap();
    theirs.register(&b).unwrap();
    theirs.store(dir.path()).unwrap();
    mine.register(&c).unwrap();
    assert!(mine.store(dir.path()).is_err());
    assert_eq!(
        paths(&Library::load(dir.path()).unwrap()),
        [a.clone(), b.clone()]
    );
    mine.retry(dir.path()).unwrap();
    assert_eq!(paths(&mine), [a.clone(), b.clone(), c.clone()]);
    assert_eq!(
        paths(&Library::load(dir.path()).unwrap()),
        [a.clone(), b.clone(), c.clone()]
    );
}
#[test]
fn an_interrupted_save_keeps_the_old_list_and_retry_keeps_a_removal() {
    let dir = tempdir().unwrap();
    let settings = dir.path().join("settings");
    fs::create_dir(&settings).unwrap();
    let [a, b] = ["a.txt", "b.txt"].map(|name| file(dir.path(), name));
    let mut library = Library::default();
    let id = library.register(&a).unwrap();
    library.register(&b).unwrap();
    library.store(&settings).unwrap();
    let before = fs::read(listed(&settings)).unwrap();
    library.remove(id);
    let failed = crate::recovery::replace(&listed(&settings), |file| {
        file.write_all(b"partial")?;
        Err(io::Error::from(io::ErrorKind::StorageFull))
    });
    assert_eq!(failed.unwrap_err().kind(), io::ErrorKind::StorageFull);
    assert_eq!(fs::read(listed(&settings)).unwrap(), before);
    assert_eq!(fs::read_dir(&settings).unwrap().count(), 1);
    library.retry(&settings).unwrap();
    assert_eq!(paths(&Library::load(&settings).unwrap()), [b]);
}
#[test]
fn copies_survive_a_restart_beside_linked_files() {
    let dir = tempfile::tempdir().unwrap();
    let (file, one, two) = (
        dir.path().join("a.txt"),
        dir.path().join("NEO Library"),
        dir.path().join("കടൽ v1.2"),
    );
    let mut library = Library::default();
    let first = library.add_copy(&one).unwrap();
    let linked = library.register(&file).unwrap();
    let second = library.add_copy(&two).unwrap();
    library.store(dir.path()).unwrap();
    let data = fs::read_to_string(dir.path().join(LIST)).unwrap();
    assert!(data.starts_with("NFB2 3 1 2\n1 "), "{data}");
    let mut library = Library::load(dir.path()).unwrap();
    let copies: Vec<_> = library.copies().map(|(id, p)| (id, p.to_owned())).collect();
    assert_eq!(copies, [(first, one.clone()), (second, two.clone())]);
    assert_eq!(library.books().count(), 1);
    assert_eq!(library.path(linked), Some(file.as_path()));
    assert_eq!(library.path(second), Some(two.as_path()));
    assert_eq!(library.title(second), "കടൽ v1.2");

    let moved = dir.path().join("moved");
    library.rebind(first, &moved).unwrap();
    assert!(library.rebind(first, &two).is_err());
    assert_eq!(library.path(first), Some(moved.as_path()));
    library.remove(first);
    assert_eq!((library.copies().count(), library.books().count()), (1, 1));
    assert_ne!(library.add_copy(&one).unwrap(), first);
}
#[test]
fn a_list_without_copies_is_still_the_old_format() {
    let dir = tempfile::tempdir().unwrap();
    let mut library = Library::default();
    let file = dir.path().join("a.txt");
    library.register(&file).unwrap();
    let copy = library.add_copy(&dir.path().join("copy")).unwrap();
    library.remove(copy);
    library.store(dir.path()).unwrap();
    assert_eq!(
        fs::read_to_string(dir.path().join(LIST)).unwrap(),
        format!("NFB1 2 1\n0 {}\n", file.display())
    );
}
#[test]
fn a_wrong_copy_count_is_damaged_and_left_alone() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("copy").display().to_string();
    for data in [
        format!("NFB2 1 0 2\n0 {path}\n"),
        format!("NFB2 1 1 1\n0 {path}\n"),
        format!("NFB2 1 0\n0 {path}\n"),
        format!("NFB2 2 1 1\n0 {path}\n0 {path}\n"),
        format!("NFB1 1 0 1\n0 {path}\n"),
        "NFB2 1 18446744073709551615 1\n".into(),
        format!("NFB3 1 0 1\n0 {path}\n"),
    ] {
        fs::write(dir.path().join(LIST), &data).unwrap();
        let error = Library::load(dir.path()).err().expect(&data);
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(Library::default().store(dir.path()).is_err());
        assert_eq!(fs::read_to_string(dir.path().join(LIST)).unwrap(), data);
    }
}
#[test]
fn retry_combines_copies_from_both_lists() {
    let dir = tempfile::tempdir().unwrap();
    let (one, two) = (dir.path().join("one"), dir.path().join("two"));
    let mut mine = Library::default();
    mine.add_copy(&one).unwrap();
    let mut other = Library::default();
    other.add_copy(&two).unwrap();
    other.store(dir.path()).unwrap();
    assert!(mine.store(dir.path()).is_err());
    mine.retry(dir.path()).unwrap();
    let saved = Library::load(dir.path()).unwrap();
    let paths: Vec<_> = saved.copies().map(|(_, path)| path).collect();
    assert_eq!(paths, [two.as_path(), one.as_path()]);
}
#[test]
fn the_same_copy_is_listed_once() {
    let dir = tempfile::tempdir().unwrap();
    let mut library = Library::default();
    let id = library.add_copy(dir.path()).unwrap();
    assert_eq!(library.add_copy(&dir.path().join(".")).unwrap(), id);
    assert_eq!(library.copies().count(), 1);
}
