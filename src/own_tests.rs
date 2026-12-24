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
