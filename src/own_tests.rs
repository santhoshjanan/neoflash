use super::*;
use std::fs;

fn files(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut found: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            let name = entry.file_name().into_string().unwrap();
            (name, fs::read(entry.path()).unwrap_or_default())
        })
        .collect();
    found.sort();
    found
}
fn names(dir: &Path) -> Vec<String> {
    files(dir).into_iter().map(|(name, _)| name).collect()
}

#[test]
fn a_missing_library_is_made_in_neo_shape() {
    let desk = tempfile::tempdir().unwrap();
    let home = desk.path().join("NeoFlash");
    let dir = ensure(&home).unwrap();
    assert_eq!(dir, home.join("My Library"));
    assert_eq!(names(&dir), ["library.json", crate::import::MARK]);
    assert!(crate::import::is_marked(&dir));
    crate::neo::recognise(&dir).unwrap();
    assert_eq!(
        crate::neo::json(&dir, "library.json").unwrap(),
        serde_json::json!({
            "authorName": "",
            "penNames": [],
            "firstRunDone": false,
            "pageTheme": "night",
            "shelves": [{ "id": "shelf-1", "name": "Works in Progress", "bookIds": [] }]
        })
    );
    assert_eq!(names(&home), ["My Library"]);
}
#[test]
fn an_existing_library_is_left_byte_for_byte() {
    let desk = tempfile::tempdir().unwrap();
    let dir = ensure(desk.path()).unwrap();
    fs::write(
        dir.join("library.json"),
        "{\"authorName\":\"അനു\",\"mine\":1}",
    )
    .unwrap();
    fs::create_dir(dir.join("book-x")).unwrap();
    let before = files(&dir);
    assert_eq!(ensure(desk.path()).unwrap(), dir);
    assert_eq!(files(&dir), before);
    // What an interrupted save by NEO leaves is still a library.
    fs::rename(dir.join("library.json"), dir.join("library.json.bak")).unwrap();
    let before = files(&dir);
    assert_eq!(ensure(desk.path()).unwrap(), dir);
    assert_eq!(files(&dir), before);
}
#[test]
fn a_folder_that_is_not_a_library_is_refused() {
    let mark = "NeoFlash working copy 1\n";
    let cases: [&[(&str, &str)]; 4] = [
        &[],
        &[("letter.txt", "mine")],
        &[("library.json", "{}")],
        &[(crate::import::MARK, mark), ("library.json", "not json")],
    ];
    for case in cases {
        let desk = tempfile::tempdir().unwrap();
        let dir = desk.path().join(FOLDER);
        fs::create_dir(&dir).unwrap();
        for (name, data) in case {
            fs::write(dir.join(name), data).unwrap();
        }
        let before = files(&dir);
        let refused = ensure(desk.path()).unwrap_err();
        assert!(refused.contains("is not a NeoFlash library"), "{refused}");
        assert_eq!(files(&dir), before);
        assert_eq!(names(desk.path()), [FOLDER]);
    }
}
#[test]
fn a_file_in_the_way_is_left_alone() {
    let desk = tempfile::tempdir().unwrap();
    fs::write(desk.path().join(FOLDER), "mine").unwrap();
    assert!(ensure(desk.path()).is_err());
    assert_eq!(
        fs::read_to_string(desk.path().join(FOLDER)).unwrap(),
        "mine"
    );
}
#[test]
fn a_failed_start_leaves_nothing_listed() {
    let desk = tempfile::tempdir().unwrap();
    let failed = make(desk.path(), |staging| {
        assert!(staging.join("library.json").is_file());
        Err(io::Error::other("disk full"))
    });
    assert!(failed.is_err());
    assert_eq!(names(desk.path()), Vec::<String>::new());
    // A home that cannot be made gives a reason.
    let file = desk.path().join("file");
    fs::write(&file, "").unwrap();
    let reason = ensure(&file).unwrap_err();
    assert!(
        reason.starts_with("NeoFlash could not make its library · "),
        "{reason}"
    );
}
#[test]
fn a_new_book_reads_as_a_neo_book_without_chapters() {
    let desk = tempfile::tempdir().unwrap();
    let dir = ensure(desk.path()).unwrap();
    let mut seed = crate::neo::json(&dir, "library.json").unwrap();
    seed["authorName"] = "അനു".into();
    seed["mine"] = 7.into();
    fs::write(dir.join("library.json"), seed.to_string()).unwrap();
    let id = new_book(&dir).unwrap();
    let parts: Vec<_> = id.split('-').collect();
    assert!(
        parts.len() == 3 && parts[0] == "book" && parts[2].len() == 5,
        "{id}"
    );
    assert_eq!(
        names(&dir.join(&id)),
        [
            "book.json",
            "chapters",
            "darlings.json",
            "notes.html",
            "outline.html",
            "stickies.json"
        ]
    );
    let meta = crate::neo::json(&dir.join(&id), "book.json").unwrap();
    assert_eq!(meta["id"], id.as_str());
    assert_eq!(meta["title"], "Untitled");
    assert_eq!(meta["author"], "അനു");
    let created = meta["created"].as_str().unwrap();
    assert!(created.len() == 24 && created.ends_with('Z'), "{created}");
    assert_eq!(meta["chapterOrder"], serde_json::json!([]));
    let book = crate::chapters::Book::open(&dir, &id).unwrap();
    assert!(book.entries.is_empty() && book.may_change());
    let after = crate::neo::json(&dir, "library.json").unwrap();
    assert_eq!(after["shelves"][0]["bookIds"], serde_json::json!([id]));
    assert_eq!(after["mine"], 7);
}
#[test]
fn two_new_books_never_share_a_folder() {
    let desk = tempfile::tempdir().unwrap();
    let dir = ensure(desk.path()).unwrap();
    let (one, two) = (new_book(&dir).unwrap(), new_book(&dir).unwrap());
    assert_ne!(one, two);
    let listed = crate::neo::json(&dir, "library.json").unwrap();
    assert_eq!(
        listed["shelves"][0]["bookIds"],
        serde_json::json!([one, two])
    );
}
#[test]
fn a_library_without_a_shelf_is_given_one() {
    let desk = tempfile::tempdir().unwrap();
    let dir = ensure(desk.path()).unwrap();
    fs::write(dir.join("library.json"), "{}").unwrap();
    let id = new_book(&dir).unwrap();
    let listed = crate::neo::json(&dir, "library.json").unwrap();
    assert_eq!(listed["shelves"][0]["bookIds"], serde_json::json!([id]));
    assert_eq!(listed["shelves"][0]["name"], "Works in Progress");
}
#[test]
fn a_failed_write_leaves_no_book() {
    let desk = tempfile::tempdir().unwrap();
    let dir = ensure(desk.path()).unwrap();
    let list = dir.join("library.json");
    let mut rights = fs::metadata(&list).unwrap().permissions();
    rights.set_readonly(true);
    fs::set_permissions(&list, rights.clone()).unwrap();
    let before = files(&dir);
    let reason = new_book(&dir).unwrap_err();
    #[allow(clippy::permissions_set_readonly_false)]
    rights.set_readonly(false);
    fs::set_permissions(&list, rights).unwrap();
    assert!(
        reason.starts_with("NeoFlash could not make the book · "),
        "{reason}"
    );
    assert_eq!(files(&dir), before);
}
#[test]
fn the_date_is_written_as_neo_writes_it() {
    assert_eq!(super::moment(0), "1970-01-01T00:00:00.000Z");
    assert_eq!(super::moment(951_827_696_007), "2000-02-29T12:34:56.007Z");
    assert_eq!(super::moment(1_798_761_599_999), "2026-12-31T23:59:59.999Z");
}
#[test]
fn a_damaged_list_makes_no_book() {
    let desk = tempfile::tempdir().unwrap();
    let dir = ensure(desk.path()).unwrap();
    fs::write(dir.join("library.json"), "not a list").unwrap();
    let before = files(&dir);
    assert!(new_book(&dir).unwrap_err().contains("could not be read"));
    assert_eq!(files(&dir), before);
}
#[test]
fn a_shelf_without_a_book_list_is_given_one() {
    let desk = tempfile::tempdir().unwrap();
    let dir = ensure(desk.path()).unwrap();
    fs::write(
        dir.join("library.json"),
        r#"{"shelves":[{"name":"Works in Progress"}]}"#,
    )
    .unwrap();
    let id = new_book(&dir).unwrap();
    let listed = crate::neo::json(&dir, "library.json").unwrap();
    assert_eq!(listed["shelves"][0]["bookIds"], serde_json::json!([id]));
}
// Another program holds the list, so it cannot be replaced.
#[cfg(windows)]
#[test]
fn a_book_that_cannot_be_listed_is_taken_away_again() {
    use std::os::windows::fs::OpenOptionsExt;
    let desk = tempfile::tempdir().unwrap();
    let dir = ensure(desk.path()).unwrap();
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(dir.join("library.json"))
        .unwrap();
    let before = names(&dir);
    assert!(new_book(&dir).is_err());
    assert_eq!(names(&dir), before);
    drop(held);
}
#[test]
fn a_new_book_goes_to_works_in_progress() {
    let desk = tempfile::tempdir().unwrap();
    let dir = ensure(&desk.path().join("NeoFlash")).unwrap();
    let shelves = |dir: &Path| crate::neo::json(dir, "library.json").unwrap()["shelves"].clone();
    for listed in [
        serde_json::json!([
            { "id": "s2", "name": "Completed", "bookIds": [] },
            { "id": "s1", "name": "Works in Progress", "bookIds": [] }
        ]),
        serde_json::json!([{ "id": "s2", "name": "Completed", "bookIds": [] }]),
        serde_json::json!([
            { "id": "s9", "name": "Works in Progress", "bookIds": [], "binding": { "bound": true } }
        ]),
    ] {
        fs::write(
            dir.join("library.json"),
            serde_json::json!({ "shelves": listed }).to_string(),
        )
        .unwrap();
        let id = new_book(&dir).unwrap();
        let now = shelves(&dir);
        for shelf in now.as_array().unwrap() {
            let here = shelf["name"] == "Works in Progress" && shelf["binding"].is_null();
            let listed = shelf["bookIds"]
                .as_array()
                .unwrap()
                .contains(&id.as_str().into());
            assert_eq!(listed, here, "{shelf}");
        }
        let takes = now.as_array().unwrap().iter();
        assert_eq!(
            takes
                .filter(|s| s["bookIds"] != serde_json::json!([]))
                .count(),
            1
        );
    }
}
#[test]
fn a_new_cover_changes_one_key() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("book-a/book.json");
    fs::create_dir(dir.path().join("book-a")).unwrap();
    let old = r#"{"title":"Rain","coverSeed":"s","coverImage":"c.png","coverMode":"image","unknown":[1]}"#;
    fs::write(&file, old).unwrap();
    set_cover(dir.path(), "book-a", "book-a:1").unwrap();
    let read = |path: &Path| -> Value { serde_json::from_slice(&fs::read(path).unwrap()).unwrap() };
    let mut wanted: Value = serde_json::from_str(old).unwrap();
    wanted["neoflashCover"] = "book-a:1".into();
    assert_eq!(read(&file), wanted);
    let spare = dir.path().join("book-a/book.json.bak");
    assert_eq!(fs::read_to_string(spare).unwrap(), old);
}
#[test]
fn a_damaged_or_read_only_book_is_left_alone() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("book-a")).unwrap();
    let file = dir.path().join("book-a/book.json");
    for damaged in ["{", "[1]"] {
        fs::write(&file, damaged).unwrap();
        assert!(set_cover(dir.path(), "book-a", "s").is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), damaged);
    }
    fs::write(&file, "{}").unwrap();
    let mut permissions = fs::metadata(&file).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&file, permissions).unwrap();
    assert!(set_cover(dir.path(), "book-a", "s").is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), "{}");
    assert!(set_cover(dir.path(), "..", "s").is_err());
}
// A book with a list, and a picture of the writer's beside the library.
fn book_with_picture(dir: &Path) -> (PathBuf, PathBuf) {
    let book = dir.join("lib/book-a");
    fs::create_dir_all(&book).unwrap();
    fs::write(
        book.join("book.json"),
        r#"{"title":"A","coverSeed":"s","unknown":[1]}"#,
    )
    .unwrap();
    let source = dir.join("photo.jpeg");
    image::RgbImage::from_pixel(8, 12, image::Rgb([200, 0, 0]))
        .save(&source)
        .unwrap();
    (book, source)
}
fn list(book: &Path) -> Value {
    serde_json::from_slice(&fs::read(book.join("book.json")).unwrap()).unwrap()
}
fn kept(dir: &Path) -> Vec<String> {
    files(dir).into_iter().map(|(name, _)| name).collect()
}
#[test]
fn setting_copies_then_lists_then_tidies() {
    let dir = tempfile::tempdir().unwrap();
    let (book, source) = book_with_picture(dir.path());
    for name in [
        "cover-1.png",
        "cover-2.webp",
        "art-1.png",
        "cover-notes.txt",
    ] {
        fs::write(book.join(name), "old").unwrap();
    }
    let chosen = fs::read(&source).unwrap();
    set_art(&dir.path().join("lib"), "book-a", &source, 500).unwrap();
    assert_eq!(
        kept(&book),
        [
            "art-1.png",
            "book.json",
            "book.json.bak",
            "cover-500.jpg",
            "cover-notes.txt"
        ]
    );
    assert_eq!(fs::read(book.join("cover-500.jpg")).unwrap(), chosen);
    assert_eq!(fs::read(&source).unwrap(), chosen);
    let wanted = json!({"title":"A","coverSeed":"s","unknown":[1],
        "coverImage":"cover-500.jpg","coverMode":"image"});
    assert_eq!(list(&book), wanted);
}
#[test]
fn the_current_picture_can_be_chosen_again() {
    let dir = tempfile::tempdir().unwrap();
    let (book, source) = book_with_picture(dir.path());
    let library = dir.path().join("lib");
    set_art(&library, "book-a", &source, 500).unwrap();
    let current = book.join("cover-500.jpg");
    let chosen = fs::read(&current).unwrap();
    // At the same moment too, the old file is never written over.
    set_art(&library, "book-a", &current, 500).unwrap();
    assert_eq!(list(&book)["coverImage"], "cover-501.jpg");
    assert_eq!(fs::read(book.join("cover-501.jpg")).unwrap(), chosen);
    assert!(!current.exists());
}
#[test]
fn a_refused_or_failed_set_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (book, source) = book_with_picture(dir.path());
    let library = dir.path().join("lib");
    set_art(&library, "book-a", &source, 1).unwrap();
    let before = files(&book);
    let text = dir.path().join("words.png");
    fs::write(&text, "words").unwrap();
    let long = dir.path().join("long.png");
    fs::File::create(&long)
        .unwrap()
        .set_len(31 * 1024 * 1024)
        .unwrap();
    for wrong in [&text, &long, &dir.path().join("gone.png")] {
        assert!(set_art(&library, "book-a", wrong, 2).is_err());
        assert_eq!(files(&book), before);
    }
    assert!(set_art(&library, "..", &source, 2).is_err());
    let file = book.join("book.json");
    let mut permissions = fs::metadata(&file).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&file, permissions).unwrap();
    assert!(set_art(&library, "book-a", &source, 2).is_err());
    assert!(remove_art(&library, "book-a").is_err());
    assert!(show_art(&library, "book-a", false).is_err());
    assert_eq!(files(&book), before);
}
#[test]
fn a_save_that_fails_leaves_no_copy() {
    let dir = tempfile::tempdir().unwrap();
    let (book, source) = book_with_picture(dir.path());
    // The spare list cannot be written where a folder has its name.
    fs::create_dir(book.join("book.json.bak")).unwrap();
    assert!(set_art(&dir.path().join("lib"), "book-a", &source, 2).is_err());
    assert_eq!(kept(&book), ["book.json", "book.json.bak"]);
    assert_eq!(list(&book)["coverImage"], Value::Null);
}
#[test]
fn removing_saves_the_list_before_deleting() {
    let dir = tempfile::tempdir().unwrap();
    let (book, source) = book_with_picture(dir.path());
    let library = dir.path().join("lib");
    set_art(&library, "book-a", &source, 1).unwrap();
    fs::write(book.join("art-1.png"), "painted").unwrap();
    remove_art(&library, "book-a").unwrap();
    assert_eq!(kept(&book), ["art-1.png", "book.json", "book.json.bak"]);
    assert_eq!(list(&book).get("coverImage"), Some(&Value::Null));
    assert!(source.exists());
}
#[test]
fn hiding_keeps_the_picture() {
    let dir = tempfile::tempdir().unwrap();
    let (book, source) = book_with_picture(dir.path());
    let library = dir.path().join("lib");
    set_art(&library, "book-a", &source, 1).unwrap();
    for (shown, mode) in [(false, "abstract"), (true, "image")] {
        show_art(&library, "book-a", shown).unwrap();
        assert_eq!(list(&book)["coverMode"], mode);
        assert_eq!(list(&book)["coverImage"], "cover-1.jpg");
        assert!(book.join("cover-1.jpg").exists());
    }
}
