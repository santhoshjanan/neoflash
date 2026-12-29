use super::*;
use crate::library::Library;
use serde_json::{Value, json};
use std::fs;

fn shelf(name: &str, books: &[&str]) -> neo::Shelf {
    let books = books.iter().map(|folder| neo::Entry {
        folder: (*folder).into(),
        title: (*folder).into(),
        words: 0,
        goal: 0,
        author: String::new(),
        cover: None,
        picture: None,
        hidden: false,
    });
    neo::Shelf {
        name: name.into(),
        books: books.collect(),
        bound: false,
    }
}
fn overview(shelves: Vec<neo::Shelf>) -> Option<neo::Overview> {
    Some(neo::Overview {
        shelves,
        unshelved: 0,
        missing: 0,
    })
}
// One linked file and two libraries, as the list would hold them.
fn ids() -> (Vec<(BookId, PathBuf)>, BookId, BookId) {
    let root = std::env::temp_dir().join("neoflash-shelves-never-made");
    let mut list = Library::default();
    list.register(&root.join("one.txt")).unwrap();
    let one = list.add_copy(&root.join("first")).unwrap();
    let two = list.add_copy(&root.join("second")).unwrap();
    let files = list.books().map(|(id, path)| (id, path.to_owned()));
    (files.collect(), one, two)
}
fn names(all: &[Combined]) -> Vec<&str> {
    all.iter().map(|shelf| &shelf.name[..]).collect()
}
fn book(id: BookId, folder: &str) -> Item {
    Item::Book(id, folder.into())
}

#[test]
fn shelves_of_one_name_are_one() {
    let (files, one, two) = ids();
    let copies = [
        (
            one,
            overview(vec![shelf(PROGRESS, &["a"]), shelf(DONE, &["b"])]),
        ),
        (
            two,
            overview(vec![shelf(PROGRESS, &["a"]), shelf(DONE, &["c"])]),
        ),
    ];
    let all = combine(&Kept::default(), &files, &copies);
    assert_eq!(names(&all), [PROGRESS, DONE]);
    assert_eq!(
        all[0].items,
        [Item::File(files[0].0), book(one, "a"), book(two, "a")]
    );
    assert_eq!(all[1].items, [book(one, "b"), book(two, "c")]);
}
#[test]
fn defaults_stand_without_any_book() {
    let all = combine(&Kept::default(), &[], &[]);
    assert_eq!(names(&all), [PROGRESS, DONE]);
    assert!(
        all.iter()
            .all(|shelf| shelf.items.is_empty() && !shelf.bound)
    );
}
#[test]
fn a_bound_shelf_stands_alone() {
    let (_, one, _) = ids();
    let mut bound = shelf(DONE, &["part"]);
    bound.bound = true;
    let copies = [(one, overview(vec![shelf(DONE, &["a"]), bound]))];
    let all = combine(&Kept::default(), &[], &copies);
    assert_eq!(names(&all), [PROGRESS, DONE, DONE]);
    assert!(!all[1].bound && all[2].bound);
    assert_eq!(all[2].items, [book(one, "part")]);
}
#[test]
fn a_book_listed_twice_shows_once() {
    let (_, one, two) = ids();
    let copies = [
        (
            one,
            overview(vec![shelf(PROGRESS, &["a", "a"]), shelf(DONE, &["a"])]),
        ),
        (two, None),
    ];
    let all = combine(&Kept::default(), &[], &copies);
    assert_eq!(all[0].items, [book(one, "a"), Item::Gone(two)]);
    assert!(all[1].items.is_empty());
}
#[test]
fn the_kept_file_places_files_and_orders_shelves() {
    let (files, one, _) = ids();
    let kept = Kept {
        order: vec![
            "Poems".into(),
            DONE.into(),
            "Gone in NEO".into(),
            PROGRESS.into(),
        ],
        own: vec!["Poems".into()],
        files: vec![(files[0].1.clone(), DONE.into())],
        ..Kept::default()
    };
    let copies = [(one, overview(vec![shelf("Novels", &[])]))];
    let all = combine(&kept, &files, &copies);
    assert_eq!(names(&all), ["Poems", DONE, PROGRESS, "Novels"]);
    assert_eq!(all[1].items, [Item::File(files[0].0)]);
    assert!(all[2].items.is_empty());
}
#[test]
fn the_kept_file_is_read_and_a_missing_one_is_empty() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(load(dir.path()).unwrap(), Kept::default());
    let path = dir.path().join(FILE);
    let file = std::env::temp_dir().join("മഴ.txt");
    let data = serde_json::json!({
        "order": ["Completed"],
        "own": ["കവിത"],
        "files": { file.to_str().unwrap(): "കവിത" }
    });
    fs::write(&path, data.to_string()).unwrap();
    let kept = load(dir.path()).unwrap();
    assert_eq!(kept.order, ["Completed"]);
    assert_eq!(kept.own, ["കവിത"]);
    assert_eq!(kept.files, [(file, "കവിത".into())]);
}
#[test]
fn a_damaged_kept_file_is_an_error_and_stays() {
    for data in ["{", "[]", "{\"files\":[1]}", "{\"order\":[1]}"] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE);
        fs::write(&path, data).unwrap();
        let error = load(dir.path()).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{data}");
        assert_eq!(fs::read_to_string(&path).unwrap(), data);
    }
}

fn listed(library: &Value) -> Vec<(String, Vec<String>)> {
    let shelves = library["shelves"].as_array().unwrap().iter();
    let word = |value: &Value| value.as_str().unwrap().to_owned();
    shelves
        .map(|shelf| {
            let books = shelf["bookIds"].as_array();
            (
                word(&shelf["name"]),
                books.into_iter().flatten().map(word).collect(),
            )
        })
        .collect()
}
fn on(name: &str, books: &[&str]) -> (String, Vec<String>) {
    (name.into(), books.iter().map(|b| (*b).into()).collect())
}

#[test]
fn a_move_keeps_everything_else() {
    let text = r#"{"future":{"z":1,"a":2},"shelves":[{"id":"s1","name":"Works in Progress","bookIds":["book-a","book-b"],"colour":"red"},{"id":"s2","name":"Completed","bookIds":["book-c"]},{"id":"s3","name":"Other"}],"last":true}"#;
    let mut library: Value = serde_json::from_str(text).unwrap();
    assert!(move_in(&mut library, "book-a", DONE));
    let expected = text
        .replace(r#"["book-a","book-b"]"#, r#"["book-b"]"#)
        .replace(r#"["book-c"]"#, r#"["book-c","book-a"]"#);
    assert_eq!(library.to_string(), expected);
}
#[test]
fn a_move_makes_the_shelf_for_the_same_pen_name() {
    let mut library = json!({
        "authors": [{ "id": "a1" }, { "id": "a2" }],
        "shelves": [
            { "id": "s1", "name": "Completed", "bookIds": [] },
            { "id": "s2", "name": "Works in Progress", "authorId": "a2", "bookIds": ["book-a"] }
        ]
    });
    assert!(move_in(&mut library, "book-a", DONE));
    let new = &library["shelves"][2];
    assert_eq!(new["name"], DONE);
    assert_eq!(new["authorId"], "a2");
    assert_eq!(new["bookIds"], json!(["book-a"]));
    assert!(new["id"].as_str().unwrap().starts_with("shelf-"));
    // And back again, onto the shelf that pen name already has.
    assert!(move_in(&mut library, "book-a", PROGRESS));
    assert_eq!(library["shelves"][1]["bookIds"], json!(["book-a"]));
    assert_eq!(library["shelves"].as_array().unwrap().len(), 3);
}
#[test]
fn a_shelf_that_names_no_pen_name_is_the_first_ones() {
    let mut library = json!({ "shelves": [
        { "id": "s1", "name": "Works in Progress", "bookIds": ["book-a"] },
        { "id": "s2", "name": "Completed", "authorId": "a1", "bookIds": [] }
    ] });
    assert!(move_in(&mut library, "book-a", DONE));
    assert_eq!(library["shelves"][1]["bookIds"], json!(["book-a"]));
    assert_eq!(library["shelves"].as_array().unwrap().len(), 2);
}
#[test]
fn a_move_takes_every_listing() {
    let mut library = json!({ "shelves": [
        { "name": "Works in Progress", "bookIds": ["book-a", "book-a"] },
        { "name": "Old", "bookIds": ["book-a", "book-b"] },
        { "name": "Completed" }
    ] });
    assert!(move_in(&mut library, "book-a", DONE));
    assert_eq!(
        listed(&library),
        [
            on(PROGRESS, &[]),
            on("Old", &["book-b"]),
            on(DONE, &["book-a"])
        ]
    );
}
#[test]
fn a_list_without_shelves_can_take_a_move() {
    let mut library = json!({ "authorName": "ann" });
    assert!(move_in(&mut library, "book-a", DONE));
    assert_eq!(listed(&library), [on(DONE, &["book-a"])]);
}
#[test]
fn a_book_that_left_its_shelf_or_is_bound_is_not_moved() {
    for text in [
        r#"{"shelves":[{"name":"Works in Progress","bookIds":["book-b"]}]}"#,
        r#"{"shelves":[{"name":"One","bookIds":["book-a"],"binding":{"bound":true}}]}"#,
        "[]",
    ] {
        let mut library: Value = serde_json::from_str(text).unwrap();
        assert!(!move_in(&mut library, "book-a", DONE), "{text}");
        assert_eq!(library.to_string(), text);
    }
}
#[test]
fn a_text_files_place_is_kept_and_read_again() {
    let dir = tempfile::tempdir().unwrap();
    let file = std::env::temp_dir().join("മഴ.txt");
    let mut kept = Kept {
        order: vec![DONE.into()],
        own: vec!["കവിത".into()],
        files: Vec::new(),
        ..Kept::default()
    };
    kept.place(&file, DONE);
    kept.place(&file, "കവിത");
    save(dir.path(), &kept).unwrap();
    assert_eq!(load(dir.path()).unwrap(), kept);
    assert_eq!(kept.files, [(file.clone(), "കവിത".into())]);
    kept.place(&file, PROGRESS);
    assert!(kept.files.is_empty());
}
#[test]
fn a_name_in_use_or_empty_is_refused() {
    let all = combine(&Kept::default(), &[], &[]);
    assert_eq!(check_name(&all, "  കവിത "), Ok("കവിത".into()));
    for empty in ["", "   "] {
        assert_eq!(check_name(&all, empty), Err("A shelf needs a name"));
    }
    for taken in [PROGRESS, " Completed "] {
        assert_eq!(
            check_name(&all, taken),
            Err("There is already a shelf with that name")
        );
    }
}
#[test]
fn a_rename_touches_only_the_unbound_shelves_of_that_name() {
    let text = r#"{"shelves":[{"name":" Old ","bookIds":["book-a"],"x":1},{"name":"Old","binding":{"bound":true}},{"name":"Other"}],"last":true}"#;
    let mut library: Value = serde_json::from_str(text).unwrap();
    assert!(rename_in(&mut library, "Old", "New"));
    assert_eq!(library.to_string(), text.replace(r#"" Old ""#, r#""New""#));
    assert!(!rename_in(&mut library, "Gone", "New"));
    let mut none = json!({});
    assert!(!rename_in(&mut none, "Old", "New"));
    assert_eq!(none.to_string(), "{}");
}
#[test]
fn a_deleted_shelf_sends_its_books_to_works_in_progress() {
    let mut library = json!({ "shelves": [
        { "id": "s1", "name": "Works in Progress", "bookIds": ["book-a"] },
        { "id": "s2", "name": "Old", "bookIds": ["book-b", "book-a"] },
        { "id": "s3", "name": "Old", "authorId": "a2", "bookIds": ["book-c"] },
        { "id": "s4", "name": "Old", "bookIds": [], "binding": { "bound": true } }
    ] });
    assert!(delete_in(&mut library, "Old"));
    assert_eq!(
        listed(&library),
        [
            on(PROGRESS, &["book-a", "book-b"]),
            on("Old", &[]),
            on(PROGRESS, &["book-c"])
        ]
    );
    assert_eq!(library["shelves"][2]["authorId"], "a2");
    assert!(!delete_in(&mut library, "Old"));
    assert!(!delete_in(&mut library, PROGRESS));
}
#[test]
fn shelves_are_moved_renamed_and_forgotten_in_neoflashs_own_note() {
    let dir = tempfile::tempdir().unwrap();
    let file = std::env::temp_dir().join("a.txt");
    let mut kept = Kept::default();
    kept.make(&combine(&kept, &[], &[]), "Poems");
    let names = |kept: &Kept| -> Vec<String> {
        let all = combine(kept, &[], &[]);
        all.into_iter().map(|shelf| shelf.name).collect()
    };
    assert_eq!(names(&kept), [PROGRESS, DONE, "Poems"]);
    assert!(kept.shift(&combine(&kept, &[], &[]), "Poems", true));
    assert_eq!(names(&kept), [PROGRESS, "Poems", DONE]);
    assert!(!kept.shift(&combine(&kept, &[], &[]), PROGRESS, true));
    kept.place(&file, "Poems");
    kept.renaming = Some(("Poems".into(), "Verse".into()));
    save(dir.path(), &kept).unwrap();
    assert_eq!(load(dir.path()).unwrap(), kept);
    kept.rename("Poems", "Verse");
    assert_eq!(names(&kept), [PROGRESS, "Verse", DONE]);
    assert_eq!(kept.files, [(file, "Verse".into())]);
    assert_eq!(kept.renaming, None);
    kept.forget("Verse");
    assert_eq!(names(&kept), [PROGRESS, DONE]);
    assert!(kept.files.is_empty() && kept.own.is_empty());
}
#[test]
fn the_note_keeps_covers_and_old_notes_still_load() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(FILE), r#"{"order":[],"own":[],"files":{}}"#).unwrap();
    let mut kept = load(dir.path()).unwrap();
    assert!(kept.covers.is_empty());
    let (old, new) = (PathBuf::from("old.txt"), PathBuf::from("new.txt"));
    kept.cover(&old, "old.txt:1");
    kept.place(&old, DONE);
    save(dir.path(), &kept).unwrap();
    assert_eq!(load(dir.path()).unwrap(), kept);
    kept.relink(&old, &new);
    assert_eq!(kept.covers, [(new.clone(), "old.txt:1".into())]);
    assert_eq!(kept.files, [(new.clone(), DONE.into())]);
    // A file that never had one keeps the picture its old path gave.
    let mut kept = Kept::default();
    kept.relink(&old, &new);
    assert_eq!(kept.covers, [(new, "old.txt".into())]);
}
