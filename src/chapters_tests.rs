use super::*;
use crate::{
    import,
    neo::tests::{Listing, listing, neo_library, put},
};
use std::{fs, sync::atomic::AtomicBool};
use tempfile::{TempDir, tempdir};

// A marked working copy of the made-up library.
fn working_copy() -> (TempDir, PathBuf) {
    let root = tempdir().unwrap();
    let source = neo_library(root.path());
    let copy = root.path().join("copy");
    import::copy(&source, &copy, &AtomicBool::new(false)).unwrap();
    (root, copy)
}
fn salt(copy: &Path) -> Book {
    Book::open(copy, "book-salt").unwrap()
}
fn file(copy: &Path, id: &str) -> PathBuf {
    copy.join(format!("book-salt/chapters/{id}.html"))
}
fn changed(before: &Listing, after: &Listing) -> Vec<String> {
    let names = before.keys().chain(after.keys());
    let mut all: Vec<_> = names
        .filter(|name| before.get(*name) != after.get(*name))
        .map(|name| name.to_string_lossy().replace('\\', "/"))
        .collect();
    all.sort();
    all.dedup();
    all
}
fn names(book: &Book) -> Vec<String> {
    let all = book.entries.iter();
    all.map(|e| format!("{}|{}", e.name, e.title)).collect()
}
fn reason(book: &mut Book, id: &str) -> Reason {
    book.chapter(id).unwrap_err().0
}

#[test]
fn a_book_lists_its_chapters_as_neo_does() {
    let (_root, copy) = working_copy();
    let mut book = salt(&copy);
    assert_eq!(book.title, "Salt and Cedar");
    assert_eq!(
        names(&book),
        [
            "Prologue|",
            "Part I|",
            "Chapter 1|",
            "Chapter 2|The Ferry",
            "Part II|",
            "Chapter 1|"
        ]
    );
    let one = &book.entries[2];
    assert_eq!((&one.opening[..], one.words), ("One two†", 2));
    let story: Vec<_> = book.entries.iter().map(|e| e.story).collect();
    assert_eq!(story, [true, false, true, true, false, true]);
    assert_eq!(book.words(), 4);
    assert_eq!(book.chapter("c1").unwrap().text(), "One two†");
    assert_eq!(book.chapter("p2").unwrap().text(), "");
    assert!(Book::open(&copy, "../copy").is_err() && Book::open(&copy, "book-none").is_err());
}
#[test]
fn saving_changes_one_file_only() {
    let (_root, copy) = working_copy();
    let mut book = salt(&copy);
    let mut chapter = book.chapter("c1").unwrap();
    chapter.replace((0, 0), (0, 3), "മഴ").unwrap();
    let before = listing(&copy);
    assert_eq!(book.save("c1", &chapter.html()).unwrap(), Saved::Done);
    let after = listing(&copy);
    assert_eq!(changed(&before, &after), ["book-salt/chapters/c1.html"]);
    assert_eq!(
        fs::read_to_string(file(&copy, "c1")).unwrap(),
        chapter.html()
    );
    let one = &book.entries[2];
    assert_eq!((&one.opening[..], one.words), ("മഴ two†", 2));
    assert_eq!(salt(&copy).chapter("c1").unwrap().text(), chapter.text());
}
#[test]
fn an_unchanged_chapter_is_not_written() {
    let (_root, copy) = working_copy();
    let mut book = salt(&copy);
    let html = book.chapter("c1").unwrap().html();
    let before = listing(&copy);
    assert_eq!(book.save("c1", &html).unwrap(), Saved::Done);
    // Another program already wrote the same words.
    put(&copy, "book-salt/chapters/c1.html", "<p>Same.</p>");
    let same = listing(&copy);
    assert_eq!(book.save("c1", "<p>Same.</p>").unwrap(), Saved::Done);
    assert!(listing(&copy) == same && changed(&before, &same).len() == 1);
}
#[test]
fn a_book_that_may_not_be_written_says_why() {
    let (_root, copy) = working_copy();
    let list = fs::read_to_string(copy.join("book-salt/book.json")).unwrap();
    type Change = fn(&Path);
    let cases: [(&str, Reason, Change); 7] = [
        ("c1", Reason::Unmarked, |copy| {
            fs::remove_file(copy.join(import::MARK)).unwrap();
        }),
        ("c1", Reason::Script, |copy| {
            put(
                copy,
                "book-salt/book.json",
                r#"{"format":"screenplay","chapterOrder":["c1"]}"#,
            );
        }),
        ("c1", Reason::DamagedList, |copy| {
            let list = fs::read(copy.join("book-salt/book.json")).unwrap();
            put(copy, "book-salt/book.json.bak", list);
            put(copy, "book-salt/book.json", "{");
        }),
        ("c1", Reason::Unreadable, |copy| {
            put(copy, "book-salt/chapters/c1.html", [255, 254]);
        }),
        ("c1", Reason::Unreadable, |copy| {
            fs::remove_file(file(copy, "c1")).unwrap();
        }),
        ("c1", Reason::Unsupported, |copy| {
            put(copy, "book-salt/chapters/c1.html", "<p>open");
        }),
        ("c1", Reason::Contents, |copy| {
            put(
                copy,
                "book-salt/book.json",
                r#"{"chapterOrder":["c1","c2"],"chapterKinds":{"c1":"contents"}}"#,
            );
        }),
    ];
    for (id, why, change) in cases {
        change(&copy);
        let before = listing(&copy);
        let mut book = salt(&copy);
        assert_eq!(reason(&mut book, id), why);
        let error = book.save(id, "<p>New.</p>").unwrap_err();
        assert_eq!(error.to_string(), why.to_string());
        assert!(listing(&copy) == before, "{why:?}");
        // Everything back for the next case.
        put(&copy, import::MARK, "NeoFlash working copy 1\n");
        put(&copy, "book-salt/book.json", &list);
        put(&copy, "book-salt/chapters/c1.html", "<p>One two</p>");
        assert!(salt(&copy).chapter("c1").is_ok());
    }
    // The mark is looked for at every save, not only when the book opens.
    let mut book = salt(&copy);
    book.chapter("c1").unwrap();
    fs::remove_file(copy.join(import::MARK)).unwrap();
    assert!(book.save("c1", "<p>New.</p>").is_err());
    let (_, text) = salt(&copy).chapter("c1").unwrap_err();
    assert_eq!(text, "One two");
}
#[test]
fn a_chapter_changed_elsewhere_keeps_both_versions() {
    let (_root, copy) = working_copy();
    let mut book = salt(&copy);
    book.chapter("c2").unwrap();
    put(&copy, "book-salt/chapters/c2.html", "<p>Theirs.</p>");
    let Saved::KeptBoth { other } = book.save("c2", "<p>Mine.</p>").unwrap() else {
        panic!("only one version was kept")
    };
    assert_eq!(
        fs::read_to_string(file(&copy, "c2")).unwrap(),
        "<p>Mine.</p>"
    );
    assert_eq!(
        fs::read_to_string(file(&copy, &other)).unwrap(),
        "<p>Theirs.</p>"
    );
    let listed = [
        "Prologue|",
        "Part I|",
        "Chapter 1|",
        "Chapter 2|The Ferry",
        "Chapter 3|The Ferry (other version)",
        "Part II|",
        "Chapter 1|",
    ];
    assert!(names(&book) == listed && names(&salt(&copy)) == listed);
    assert_eq!(book.entries[4].id, other);

    // Saving goes on, and a sync tool that puts the same version back adds nothing.
    assert_eq!(book.save("c2", "<p>Mine 2.</p>").unwrap(), Saved::Done);
    put(&copy, "book-salt/chapters/c2.html", "<p>Theirs.</p>");
    assert_eq!(book.save("c2", "<p>Mine 3.</p>").unwrap(), Saved::Done);
    // Neither does a version without words.
    put(&copy, "book-salt/chapters/c2.html", "<p><br></p>");
    assert_eq!(book.save("c2", "<p>Mine 4.</p>").unwrap(), Saved::Done);
    assert_eq!(names(&salt(&copy)), listed);
    // A chapter without a title.
    book.chapter("c1").unwrap();
    put(&copy, "book-salt/chapters/c1.html", "<p>Theirs.</p>x");
    book.save("c1", "<p>Mine.</p>").unwrap();
    assert_eq!(names(&book)[3], "Chapter 2|(other version)");
}
#[test]
fn a_deleted_chapter_file_is_written_again() {
    let (_root, copy) = working_copy();
    let mut book = salt(&copy);
    book.chapter("c1").unwrap();
    fs::remove_file(file(&copy, "c1")).unwrap();
    assert_eq!(book.save("c1", "<p>Mine.</p>").unwrap(), Saved::Done);
    assert_eq!(
        fs::read_to_string(file(&copy, "c1")).unwrap(),
        "<p>Mine.</p>"
    );
    // Not when the whole folder went.
    fs::remove_dir_all(copy.join("book-salt")).unwrap();
    assert!(book.save("c1", "<p>More.</p>").is_err());
    assert!(!copy.join("book-salt").exists());
}
#[test]
fn a_list_changed_elsewhere_is_not_overwritten() {
    let (_root, copy) = working_copy();
    let mut book = salt(&copy);
    book.chapter("c1").unwrap();
    let list =
        r#"{"title":"New name","chapterOrder":["new","c1"],"chapterTitles":{"new":"Fresh"}}"#;
    put(&copy, "book-salt/book.json", list);
    put(&copy, "book-salt/chapters/new.html", "<p>New.</p>");
    put(&copy, "book-salt/chapters/c1.html", "<p>Theirs.</p>");
    book.save("c1", "<p>Mine.</p>").unwrap();
    let listed = ["Chapter 1|Fresh", "Chapter 2|", "Chapter 3|(other version)"];
    assert!(names(&book) == listed && names(&salt(&copy)) == listed);
    assert_eq!(book.title, "New name");
    assert_eq!(
        fs::read_to_string(copy.join("book-salt/book.json.bak")).unwrap(),
        list
    );
    // A list that cannot be read stops the save, and both versions are still there.
    put(&copy, "book-salt/book.json", "{\"chapterOrder\":");
    put(&copy, "book-salt/chapters/c1.html", "<p>Again.</p>");
    let before = listing(&copy);
    assert!(book.save("c1", "<p>Mine 2.</p>").is_err());
    let after = listing(&copy);
    assert!(
        changed(&before, &after)
            .iter()
            .all(|name| name.contains("/ch-"))
    );
}
#[test]
fn unknown_fields_order_and_numbers_are_kept() {
    let (_root, copy) = working_copy();
    let list = r#"{"z":1,"big":12345678901234567890123,"chapterOrder":["c1"],"small":0.1,"far":1e21,"a":{"y":[],"x":{},"t":"മഴ\u2028"},"minus":-0.0,"chapterTitles":{"c1":"One"}}"#;
    put(&copy, "book-salt/book.json", list);
    let mut book = salt(&copy);
    book.chapter("c1").unwrap();
    put(&copy, "book-salt/chapters/c1.html", "<p>Theirs.</p>");
    let Saved::KeptBoth { other } = book.save("c1", "<p>Mine.</p>").unwrap() else {
        panic!()
    };
    let expected = list
        .replace("[\"c1\"]", &format!("[\"c1\",\"{other}\"]"))
        .replace(
            "\"c1\":\"One\"",
            &format!("\"c1\":\"One\",\"{other}\":\"One (other version)\""),
        )
        .replace("\\u2028", "\u{2028}")
        // The same number, written as NEO writes it.
        .replace("1e21", "1e+21");
    let now = fs::read_to_string(copy.join("book-salt/book.json")).unwrap();
    // The same words without the spaces that NEO puts between fields.
    let tight: String = now.lines().map(str::trim_start).collect();
    assert_eq!(tight.replace("\": ", "\":"), expected);
    assert!(now.starts_with("{\n  \"z\": 1,\n") && now.ends_with('}'));
}
#[test]
fn an_interrupted_save_leaves_a_whole_version() {
    let (theirs, mine) = ("<p>Theirs.</p>", "<p>Mine മഴ.</p>");
    let mut fail = 0;
    loop {
        let (_root, copy) = working_copy();
        let old = fs::read(copy.join("book-salt/book.json")).unwrap();
        let mut book = salt(&copy);
        book.chapter("c1").unwrap();
        put(&copy, "book-salt/chapters/c1.html", theirs);
        let mut step = 0;
        let result = book.save_with("c1", mine, &mut |_| {
            step += 1;
            if step > fail {
                Err(io::Error::other("stopped"))
            } else {
                Ok(())
            }
        });
        // Every file is whole, whether the program goes on or starts again.
        let now = fs::read_to_string(file(&copy, "c1")).unwrap();
        assert!([theirs, mine].contains(&&now[..]), "{fail}: {now}");
        let list = fs::read(copy.join("book-salt/book.json")).unwrap();
        assert!(list == old || serde_json::from_slice::<Value>(&list).is_ok());
        let spare = copy.join("book-salt/book.json.bak");
        assert!(!spare.exists() || fs::read(spare).unwrap() == old);
        let words = |book: &Book| -> Vec<String> {
            let ids = book.entries.iter().map(|e| &e.id);
            ids.map(|id| fs::read_to_string(file(&copy, id)).unwrap())
                .collect()
        };
        if now == mine {
            assert!(words(&salt(&copy)).contains(&theirs.to_owned()), "{fail}");
        }
        if result.is_ok() {
            assert!(fail >= 16, "only {fail} steps");
            break;
        }
        book.save("c1", mine).unwrap();
        for book in [&book, &salt(&copy)] {
            let words = words(book);
            for text in [theirs, mine] {
                assert_eq!(words.iter().filter(|w| *w == text).count(), 1, "{fail}");
            }
        }
        let left = fs::read_dir(copy.join("book-salt/chapters")).unwrap();
        assert_eq!(left.count(), 7, "{fail}: a stray file was left");
        fail += 1;
    }
}
#[test]
fn a_chapter_that_keeps_changing_is_not_overwritten() {
    let (_root, copy) = working_copy();
    let mut book = salt(&copy);
    book.chapter("c1").unwrap();
    let mut n = 0;
    put(&copy, "book-salt/chapters/c1.html", "<p>Theirs 0.</p>");
    let result = book.save_with("c1", "<p>Mine.</p>", &mut |path| {
        // Another program writes again each time the list is changed.
        if path.ends_with("book.json") {
            n += 1;
            put(
                &copy,
                "book-salt/chapters/c1.html",
                format!("<p>Theirs {n}.</p>"),
            );
        }
        Ok(())
    });
    assert!(result.unwrap_err().to_string().contains("keeps changing"));
    let now = fs::read_to_string(file(&copy, "c1")).unwrap();
    assert!(now.starts_with("<p>Theirs"));
}
#[cfg(windows)]
#[test]
fn cloud_only_and_linked_chapters_are_refused() {
    let (root, copy) = working_copy();
    let mut book = salt(&copy);
    book.chapter("c1").unwrap();
    let attrib = |change: &str, path: &Path| {
        let done = std::process::Command::new("attrib")
            .arg(change)
            .arg(path)
            .status();
        assert!(done.unwrap().success());
    };
    // The attribute that Windows gives a file whose words are elsewhere.
    for (on, off) in [("+O", "-O"), ("+R", "-R")] {
        attrib(on, &file(&copy, "c1"));
        let before = listing(&copy);
        let start = std::time::Instant::now();
        assert!(book.save("c1", "<p>Mine.</p>").is_err(), "{on}");
        assert!(start.elapsed().as_millis() < 500 && listing(&copy) == before);
        if on == "+O" {
            assert_eq!(reason(&mut salt(&copy), "c1"), Reason::Unreadable);
        }
        attrib(off, &file(&copy, "c1"));
    }
    // A folder of chapters that is really somewhere else.
    let other = root.path().join("other");
    fs::rename(copy.join("book-salt/chapters"), &other).unwrap();
    import::tests::junction(&copy.join("book-salt").join("chapters"), &other);
    let before = listing(&other);
    assert!(book.save("c1", "<p>Mine.</p>").is_err());
    assert!(listing(&other) == before);
}
#[test]
fn the_book_opens_where_neo_left_it() {
    let (_root, copy) = working_copy();
    let at = |position: &str| {
        let list = format!(
            r#"{{"chapterOrder":["p1","c1","c2"],"chapterKinds":{{"p1":"part"}},"lastPosition":{position}}}"#
        );
        put(&copy, "book-salt/book.json", list);
        put(
            &copy,
            "book-salt/chapters/c2.html",
            "<p class=\"ghost\">x</p><p>മഴ 👩 x</p>",
        );
        let mut book = salt(&copy);
        let (id, paragraph, off) = book.start().unwrap();
        let place = book.chapter(&id).unwrap().place(paragraph, off);
        (id, place)
    };
    let spot = |id: &str, column: usize| (id.to_owned(), (0, column));
    assert_eq!(at(r#"{"chapterId":"c2","pIdx":1,"off":2}"#), spot("c2", 6));
    assert_eq!(at(r#"{"chapterId":"c2","pIdx":1,"off":5}"#), spot("c2", 11));
    assert_eq!(
        at(r#"{"chapterId":"c2","pIdx":9,"off":99}"#),
        spot("c2", 13)
    );
    assert_eq!(at(r#"{"chapterId":"c2","scroll":120}"#), spot("c2", 0));
    assert_eq!(
        at(r#"{"chapterId":"c2","pIdx":-1,"off":"x"}"#),
        spot("c2", 0)
    );
    // Otherwise the first page of the story.
    for none in ["null", r#"{"chapterId":"gone","pIdx":1,"off":1}"#] {
        assert_eq!(at(none), spot("c1", 0));
    }
    assert!(Book::open(&copy, "book-sea").unwrap().start().is_none());
}
