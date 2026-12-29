use super::*;
use crate::{
    import,
    neo::{
        strings,
        tests::{Listing, listing, neo_library, put},
    },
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
    // Marks are none of the words.
    assert_eq!((&one.opening[..], one.words), ("One two", 2));
    let story: Vec<_> = book.entries.iter().map(|e| e.story).collect();
    assert_eq!(story, [true, false, true, true, false, true]);
    assert_eq!(book.words(), 4);
    assert_eq!(book.chapter("c1").unwrap().text(), "One two†\nhidden");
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
    assert_eq!((&one.opening[..], one.words), ("മഴ two", 2));
    assert_eq!(salt(&copy).chapter("c1").unwrap().text(), chapter.text());
}
#[test]
fn a_chapter_with_only_a_flag_is_not_called_empty() {
    let (_root, copy) = working_copy();
    let html = "<p><span class=\"ph-mark\" data-sid=\"s\">⚑</span></p>";
    fs::write(file(&copy, "c1"), html).unwrap();
    let book = salt(&copy);
    let one = &book.entries[2];
    assert_eq!((one.preview(), one.words), ("⚑", 0));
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
fn conflicts_preserve_content_without_counted_words() {
    for theirs in [
        r#"<span class="fn" data-note="മഴ"></span>"#,
        r#"<span class="ph-mark" data-sid="s1">⚑</span>"#,
        "<p>...</p>",
        r#"<p class="ghost">Plan</p>"#,
        "",
    ] {
        let (_root, copy) = working_copy();
        let mut book = salt(&copy);
        book.chapter("c2").unwrap();
        put(&copy, "book-salt/chapters/c2.html", theirs);
        let mine = "<p>Mine.</p>";
        if !theirs.is_empty() {
            assert!(
                book.save_with("c2", mine, &mut |_| Err(io::Error::other("full")))
                    .is_err()
            );
            assert_eq!(fs::read(file(&copy, "c2")).unwrap(), theirs.as_bytes());
        }
        let saved = book.save("c2", mine).unwrap();
        let reopened = salt(&copy);
        assert_eq!(fs::read(file(&copy, "c2")).unwrap(), mine.as_bytes());
        if let Saved::KeptBoth { other } = saved {
            assert!(!theirs.is_empty() && reopened.lists(&other));
            assert_eq!(fs::read(file(&copy, &other)).unwrap(), theirs.as_bytes());
        } else {
            assert!(theirs.is_empty(), "{theirs}");
        }
    }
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
    // The gray line above is a line of the page too.
    let spot = |id: &str, column: usize| (id.to_owned(), (1, column));
    assert_eq!(at(r#"{"chapterId":"c2","pIdx":1,"off":2}"#), spot("c2", 6));
    assert_eq!(at(r#"{"chapterId":"c2","pIdx":1,"off":5}"#), spot("c2", 11));
    assert_eq!(
        at(r#"{"chapterId":"c2","pIdx":9,"off":99}"#),
        spot("c2", 13)
    );
    assert_eq!(
        at(r#"{"chapterId":"c2","scroll":120}"#),
        ("c2".to_owned(), (0, 0))
    );
    assert_eq!(
        at(r#"{"chapterId":"c2","pIdx":-1,"off":"x"}"#),
        ("c2".to_owned(), (0, 0))
    );
    // Otherwise the first page of the story.
    for none in ["null", r#"{"chapterId":"gone","pIdx":1,"off":1}"#] {
        assert_eq!(at(none), ("c1".to_owned(), (0, 0)));
    }
    assert!(Book::open(&copy, "book-sea").unwrap().start().is_none());
}
fn list_of(copy: &Path) -> Value {
    serde_json::from_slice(&fs::read(copy.join("book-salt/book.json")).unwrap()).unwrap()
}
fn insert(id: &str, after: Option<&str>, kind: &str) -> ListEdit {
    ListEdit::Insert {
        id: id.into(),
        after: after.map(Into::into),
        kind: kind.into(),
        title: String::new(),
    }
}
fn shift(id: &str, after: Option<&str>) -> ListEdit {
    ListEdit::Move {
        id: id.into(),
        after: after.map(Into::into),
    }
}
fn remove(id: &str) -> ListEdit {
    ListEdit::Remove { id: id.into() }
}
fn title(id: &str, title: &str) -> ListEdit {
    ListEdit::Title {
        id: id.into(),
        title: title.into(),
    }
}
fn change(files: &[(&str, &str)], edits: Vec<ListEdit>) -> Change {
    let own = |(id, html): &(&str, &str)| (id.to_string(), html.to_string());
    Change {
        files: files.iter().map(own).collect(),
        edits,
    }
}
fn arrange(book: &mut Book, edits: Vec<ListEdit>) {
    let done = book.arrange(&change(&[], edits)).unwrap();
    assert!(done == Arranged::default());
}
const EMPTY: &str = "<p><br></p>";

#[test]
fn a_new_entry_goes_exactly_where_it_was_asked() {
    let (_root, copy) = working_copy();
    for (i, (kind, _)) in neo::KINDS.into_iter().enumerate() {
        let after = [None, Some("c1"), Some("c3")][i % 3];
        let mut book = salt(&copy);
        let id = book.fresh_id();
        let mut early = false;
        let watch = &mut |path: &Path| {
            // The list must never name a file that is not there.
            early |= path.ends_with("book.json") && !file(&copy, &id).exists();
            Ok(())
        };
        let new = change(&[(&id, EMPTY)], vec![insert(&id, after, kind)]);
        book.arrange_with(&new, watch).unwrap();
        assert!(!early);
        let list = list_of(&copy);
        let order = strings(&list["chapterOrder"]);
        let at = order.iter().position(|c| *c == id).unwrap();
        assert_eq!(at.checked_sub(1).map(|i| &order[i][..]), after, "{kind}");
        let stored = list["chapterKinds"][&id].as_str().unwrap_or("chapter");
        assert_eq!(stored, kind);
        assert_eq!(fs::read_to_string(file(&copy, &id)).unwrap(), EMPTY);
        assert_eq!(names(&book), names(&salt(&copy)));
    }
    assert_eq!(salt(&copy).entries.len(), 17);
}
#[test]
fn moving_a_chapter_rewrites_no_chapter() {
    let (_root, copy) = working_copy();
    let mut book = salt(&copy);
    let before = listing(&copy);
    arrange(&mut book, vec![shift("c3", Some("p1"))]);
    let only = ["book-salt/book.json", "book-salt/book.json.bak"];
    assert_eq!(changed(&before, &listing(&copy)), only);
    let moved = [
        "Prologue|",
        "Part I|",
        "Chapter 1|",
        "Chapter 2|",
        "Chapter 3|The Ferry",
        "Part II|",
    ];
    assert_eq!(names(&book), moved);
    assert_eq!(names(&salt(&copy)), moved);
    assert_eq!(book.entries[2].opening, "Last.");
    arrange(&mut book, vec![shift("c3", None)]);
    assert_eq!(book.entries[0].id, "c3");
    // Its place is gone: after the last chapter, before the pages at the back.
    arrange(&mut book, vec![shift("c9", Some("gone"))]);
    assert_eq!(strings(&book.meta["chapterOrder"])[4], "c9");
}
#[test]
fn a_title_changes_only_its_own_field() {
    let (_root, copy) = working_copy();
    let list = r#"{"z":12345678901234567890,"chapterOrder":["c1","c2"],"prologue":"c1","chapterTitles":{"c2":"Old","x":" y "},"a":[0.10]}"#;
    put(&copy, "book-salt/book.json", list);
    let mut book = salt(&copy);
    let now = || -> String {
        let text = fs::read_to_string(copy.join("book-salt/book.json")).unwrap();
        let lines = text.lines().map(str::trim_start);
        lines.collect::<String>().replace("\": ", "\":")
    };
    arrange(&mut book, vec![title("c2", "മഴ")]);
    assert_eq!(now(), list.replace("Old", "മഴ"));
    arrange(&mut book, vec![title("c1", "One")]);
    arrange(&mut book, vec![title("c2", ""), title("c1", "")]);
    assert_eq!(now(), list.replace("\"c2\":\"Old\",", ""));
    // Nothing to change is not written.
    let before = listing(&copy);
    arrange(&mut book, vec![title("c1", "")]);
    assert!(listing(&copy) == before);
}
#[test]
fn a_removed_chapter_is_named_and_its_file_stays() {
    let (_root, copy) = working_copy();
    let mut book = salt(&copy);
    let undo = book.putting_back("p1").unwrap();
    arrange(&mut book, vec![remove("p1")]);
    let list = list_of(&copy);
    assert_eq!(list["removedChapters"], serde_json::json!(["p1"]));
    assert!(list["chapterKinds"].get("p1").is_none());
    assert!(file(&copy, "p1").exists());
    arrange(&mut book, vec![undo]);
    let list = list_of(&copy);
    assert!(list.get("removedChapters").is_none());
    assert_eq!(list["chapterKinds"]["p1"], "part");
    assert_eq!(names(&book)[1], "Part I|");
    // Only the last 400 are kept.
    let mut list = list_of(&copy);
    let old: Vec<_> = (0..400).map(|i| format!("old-{i}")).collect();
    list["removedChapters"] = old.into();
    put(&copy, "book-salt/book.json", list.to_string());
    arrange(&mut book, vec![remove("p1")]);
    let gone = strings(&list_of(&copy)["removedChapters"]);
    assert_eq!(
        (gone.len(), &gone[0][..], &gone[399][..]),
        (400, "old-1", "p1")
    );
    // The last entry always stays.
    put(&copy, "book-salt/book.json", r#"{"chapterOrder":["c1"]}"#);
    let before = listing(&copy);
    assert!(book.arrange(&change(&[], vec![remove("c1")])).is_err());
    assert!(listing(&copy) == before);
}
#[test]
fn changes_made_elsewhere_stay() {
    let (_root, copy) = working_copy();
    let mut book = salt(&copy);
    assert!(!book.catch_up());
    let list = r#"{"title":"New","chapterOrder":["new","c2","c1","p2"],"chapterTitles":{"c1":"Theirs"},"chapterKinds":{"p2":"part"}}"#;
    put(&copy, "book-salt/book.json", list);
    put(&copy, "book-salt/chapters/new.html", "<p>New.</p>");
    arrange(&mut book, vec![shift("c2", Some("p2"))]);
    assert!(!book.catch_up());
    let listed = ["Chapter 1|", "Chapter 2|Theirs", "Part I|", "Chapter 3|"];
    assert!(names(&book) == listed && names(&salt(&copy)) == listed);
    assert_eq!(
        (&book.title[..], &book.entries[0].opening[..]),
        ("New", "New.")
    );
    // A chapter written elsewhere is not taken away with its new words.
    put(&copy, "book-salt/chapters/new.html", "<p>Newer.</p>");
    let before = listing(&copy);
    let error = book.arrange(&change(&[], vec![remove("new")])).unwrap_err();
    assert_eq!(error.to_string(), "Another program changed this chapter.");
    assert!(listing(&copy) == before);
    // Another order is noticed once.
    let list = fs::read_to_string(copy.join("book-salt/book.json")).unwrap();
    put(&copy, "book-salt/book.json", r#"{"chapterOrder":["c1"]}"#);
    assert!(book.catch_up() && !book.catch_up() && book.entries.len() == 1);
    put(&copy, "book-salt/book.json", list);
    assert!(book.catch_up());
    // Both versions of one that gains words are kept.
    let joined = change(&[("c1", "<p>One two. More.</p>")], vec![remove("c2")]);
    put(&copy, "book-salt/chapters/c1.html", "<p>Theirs.</p>");
    assert!(book.arrange(&joined).unwrap().both);
    assert_eq!(names(&book)[2], "Chapter 3|Theirs (other version)");
}
#[test]
fn old_prologue_and_epilogue_fields_become_kinds() {
    let (_root, copy) = working_copy();
    let list = r#"{"chapterOrder":["c1","c2","c3"],"prologue":"c1","epilogue":"c3"}"#;
    put(&copy, "book-salt/book.json", list);
    let mut book = salt(&copy);
    arrange(&mut book, vec![shift("c2", None)]);
    assert_eq!(names(&book), ["Chapter 1|", "Prologue|", "Epilogue|"]);
    let list = list_of(&copy);
    assert!(list.get("prologue").is_none() && list.get("epilogue").is_none());
}
#[test]
fn an_interrupted_split_or_join_loses_no_words() {
    let whole = "<p>One two</p><p>three</p>";
    let split = |id: &str| {
        let files = [("c1", "<p>One tw</p>"), (id, "<p>o</p><p>three</p>")];
        change(&files, vec![insert(id, Some("c1"), "chapter")])
    };
    let join = |id: &str| change(&[("c1", whole)], vec![remove(id)]);
    let mut stops = 0;
    for undone in [false, true] {
        for fail in 0.. {
            let (_root, copy) = working_copy();
            put(&copy, "book-salt/chapters/c1.html", whole);
            let mut book = salt(&copy);
            let id = book.fresh_id();
            if undone {
                book.arrange(&split(&id)).unwrap();
            }
            let next = if undone { join(&id) } else { split(&id) };
            let mut step = 0;
            let result = book.arrange_with(&next, &mut |_| {
                step += 1;
                if step > fail {
                    Err(io::Error::other("stopped"))
                } else {
                    Ok(())
                }
            });
            let again = salt(&copy);
            let ids = again.entries.iter().map(|e| &e.id);
            let words: String = ids
                .map(|id| shown(&fs::read_to_string(file(&copy, id)).unwrap()))
                .collect();
            let words = words.replace('\n', "");
            assert!(words.contains("One two"), "{undone} {fail}: {words}");
            assert!(words.contains("three"), "{undone} {fail}: {words}");
            if step <= fail {
                assert!(result.unwrap() == Arranged::default());
                assert_eq!(words.matches("three").count(), 1);
                stops += fail;
                break;
            }
            // Trying again finishes the change, with every word once.
            if result.is_err() {
                book.arrange(&next).unwrap();
            } else {
                let (id, html) = &next.files[0];
                book.save(id, html).unwrap();
            }
            let again = salt(&copy);
            let text: Vec<_> = again.entries.iter().map(|e| e.words).collect();
            assert_eq!(
                text.iter().sum::<usize>(),
                if undone { 5 } else { 6 },
                "{undone} {fail}"
            );
            let left = fs::read_dir(copy.join("book-salt/chapters")).unwrap();
            assert_eq!(left.count(), 7, "{undone} {fail}: a stray file was left");
        }
    }
    assert!(stops >= 28, "only {stops} steps");
}
#[test]
fn a_refused_list_changes_nothing() {
    let (_root, copy) = working_copy();
    let mut book = salt(&copy);
    let new = change(
        &[("c1", "<p>One</p>"), ("new", "<p>two</p>")],
        vec![insert("new", Some("c1"), "chapter")],
    );
    let lock = |name: &str, locked: bool| {
        let path = copy.join("book-salt").join(name);
        let mut rights = fs::metadata(&path).unwrap().permissions();
        rights.set_readonly(locked);
        fs::set_permissions(path, rights).unwrap();
    };
    let shown = names(&book);
    for (name, why) in [
        ("book.json", "The book’s chapter list is read-only."),
        ("chapters/c1.html", "This chapter’s file is read-only."),
    ] {
        lock(name, true);
        let before = listing(&copy);
        assert_eq!(book.arrange(&new).unwrap_err().to_string(), why);
        assert!(listing(&copy) == before && names(&book) == shown);
        lock(name, false);
    }
    // The disk fills up at the list: what was written before it is taken back.
    let before = listing(&copy);
    let mut full = true;
    let joined = change(
        &[("c1", "<p>One two Last.</p>"), ("new", "<p>x</p>")],
        vec![insert("new", None, "chapter"), remove("c3")],
    );
    put(&copy, "book-salt/chapters/c1.html", "<p>One two</p>");
    let mut book = salt(&copy);
    let result = book.arrange_with(&joined, &mut |path| {
        if path.ends_with("book.json") && std::mem::take(&mut full) {
            return Err(io::Error::other("The disk is full."));
        }
        Ok(())
    });
    assert_eq!(result.unwrap_err().to_string(), "The disk is full.");
    assert_eq!(
        fs::read_to_string(file(&copy, "c1")).unwrap(),
        "<p>One two</p>"
    );
    assert!(!file(&copy, "new").exists() && names(&book) == shown);
    let after = changed(&before, &listing(&copy));
    assert_eq!(
        after,
        ["book-salt/book.json.bak", "book-salt/chapters/c1.html"]
    );
    // An unmarked copy, a script and a damaged list allow no change at all.
    for (name, data) in [
        (import::MARK, "x"),
        (
            "book-salt/book.json",
            r#"{"format":"screenplay","chapterOrder":["c1"]}"#,
        ),
        ("book-salt/book.json", "{"),
    ] {
        let old = fs::read(copy.join(name)).unwrap();
        put(&copy, name, data);
        let before = listing(&copy);
        assert!(salt(&copy).arrange(&new).is_err(), "{data}");
        assert!(listing(&copy) == before);
        put(&copy, name, old);
    }
}
#[test]
fn a_chapter_that_loses_words_may_be_saved_later() {
    let (_root, copy) = working_copy();
    let mut book = salt(&copy);
    let new = change(
        &[("c1", "<p>One</p>"), ("new", "<p>two†</p>")],
        vec![insert("new", Some("c1"), "chapter")],
    );
    let done = book.arrange_with(&new, &mut |path| {
        if path.ends_with("c1.html") {
            return Err(io::Error::other("The disk is full."));
        }
        Ok(())
    });
    let left = Some(("c1".to_owned(), "The disk is full.".to_owned()));
    assert_eq!(done.unwrap(), Arranged { both: false, left });
    assert_eq!(names(&book).len(), 7);
    assert!(
        fs::read_to_string(file(&copy, "c1"))
            .unwrap()
            .contains("two")
    );
}
#[test]
fn notes_of_every_kind_stop_a_join() {
    let (_root, copy) = working_copy();
    put(&copy, "book-salt/chapters/p2.html", EMPTY);
    let list = fs::read_to_string(copy.join("book-salt/book.json")).unwrap();
    let with = |field: &str| list.replacen('{', &format!("{{{field},"), 1);
    let at = "book-salt/book.json";
    for (name, data) in [
        (at, with(r#""chapterNotes":{"p2":"note"}"#)),
        (
            at,
            with(r#""sectionNotes":{"p2":[{"id":"s","text":"note"}]}"#),
        ),
        ("book-salt/notes-p2.html", "<p>note</p>".into()),
    ] {
        put(&copy, name, &data);
        let book = salt(&copy);
        // A page of notes goes along with a chapter that joins, but does not just go.
        let page = name.contains("notes-");
        let join = if page { Ok(()) } else { Err(Obstacle::Notes) };
        let gone = if page {
            Obstacle::Page
        } else {
            Obstacle::Notes
        };
        assert_eq!(book.may_join("p2"), join, "{data}");
        assert_eq!(book.may_remove("p2"), Err(gone), "{data}");
        if name == at {
            put(&copy, at, &list);
        } else {
            fs::remove_file(copy.join(name)).unwrap();
        }
    }
    // Notes of other chapters, and places without a note, do not matter.
    // Sticky notes stop nothing.
    put(&copy, "book-salt/stickies.json", r#"[{"chapterId":"p2"}]"#);
    put(&copy, "book-salt/darlings.json", r#"[{"chapterId":"p2"}]"#);
    put(&copy, "book-salt/notes-p2.html", EMPTY);
    put(
        &copy,
        at,
        with(r#""chapterNotes":{"p2":" "},"sectionNotes":{"p2":[]}"#),
    );
    let book = salt(&copy);
    assert_eq!(
        (book.may_join("p2"), book.may_remove("p2")),
        (Ok(()), Ok(()))
    );
    assert_eq!(book.may_join("c3"), Ok(()));
    assert_eq!(book.may_remove("c3"), Err(Obstacle::Words));
    assert_eq!(book.may_join("c2"), Err(Obstacle::Title));
    assert_eq!(book.may_remove("c2"), Err(Obstacle::Title));
    // Contents has no words of its own.
    put(
        &copy,
        at,
        r#"{"chapterOrder":["c3","c1"],"chapterKinds":{"c3":"contents"}}"#,
    );
    assert_eq!(salt(&copy).may_remove("c3"), Ok(()));
    put(&copy, at, r#"{"chapterOrder":["p2"]}"#);
    assert_eq!(salt(&copy).may_remove("p2"), Err(Obstacle::Last));
}
#[test]
fn only_a_list_that_can_be_read_says_that_a_chapter_is_in_it() {
    let (_root, copy) = working_copy();
    let book = salt(&copy);
    assert!(book.lists_on_disk("c3"));
    for list in [r#"{"chapterOrder":["c1"]}"#, "{", "{}"] {
        put(&copy, "book-salt/book.json", list);
        assert!(!book.lists_on_disk("c3"), "{list}");
    }
}
#[test]
fn a_copyright_page_names_the_author() {
    let (_root, copy) = working_copy();
    let page = salt(&copy).copyright();
    let year: u32 = page["<p>Copyright © ".len()..][..4].parse().unwrap();
    assert!((2026..3000).contains(&year), "{page}");
    assert!(
        page.ends_with(" Mira</p><p>All rights reserved.</p>"),
        "{page}"
    );
    put(
        &copy,
        "book-salt/book.json",
        r#"{"author":"A & B","chapterOrder":["c1"]}"#,
    );
    assert!(salt(&copy).copyright().contains(" A &amp; B</p>"));
    put(&copy, "book-salt/book.json", r#"{"chapterOrder":["c1"]}"#);
    put(&copy, "library.json", "{}");
    assert!(salt(&copy).copyright().contains(" Anonymous</p>"));
    // Days before and after the turn of a year.
    for (day, year) in [
        (0, 1970),
        (364, 1970),
        (365, 1971),
        (20_453, 2025),
        (20_454, 2026),
    ] {
        assert_eq!(year_of(day), year);
    }
}
#[test]
fn a_snapshot_keeps_the_whole_book() {
    let (_root, copy) = working_copy();
    let mut book = salt(&copy);
    let before = listing(&copy);
    let taken = book.snapshot(Kind::Kept, 1_798_114_445_678).unwrap();
    assert!(matches!(taken, Taken::First(_)));
    let now = listing(&copy);
    // Nothing else in the copy changes.
    let new = changed(&before, &now);
    assert!(
        new.iter().all(|f| f.starts_with("book-salt/snapshots/")),
        "{new:?}"
    );
    let was = book.version().unwrap();
    let ids: Vec<_> = book.entries.iter().map(|e| e.id.clone()).collect();
    assert_eq!(was.order, ids);
    assert_eq!(
        was.texts["c1"],
        fs::read_to_string(file(&copy, "c1")).unwrap()
    );
    let mut chapter = book.chapter("c1").unwrap();
    chapter.replace((0, 0), (0, 3), "മഴ").unwrap();
    book.save("c1", &chapter.html()).unwrap();
    let all = book.snapshots().unwrap();
    assert_eq!(book.earlier(&all, all.len() - 1).unwrap(), was);
    assert_ne!(book.version().unwrap(), was);
}
#[test]
fn an_unreadable_chapter_stops_the_snapshot() {
    let (_root, copy) = working_copy();
    for damage in ["not text", "gone"] {
        if damage == "gone" {
            fs::remove_file(file(&copy, "c1")).unwrap();
        } else {
            put(&copy, "book-salt/chapters/c1.html", [255, 254]);
        }
        let before = listing(&copy);
        let book = salt(&copy);
        let error = book.snapshot(Kind::Kept, 0).unwrap_err().to_string();
        assert!(error.starts_with("Chapter 1 cannot be read."), "{error}");
        assert!(listing(&copy) == before);
    }
}
#[test]
fn reading_only_books_take_none() {
    let (_root, copy) = working_copy();
    fs::remove_file(copy.join(import::MARK)).unwrap();
    let before = listing(&copy);
    let error = salt(&copy).snapshot(Kind::Kept, 0).unwrap_err();
    assert_eq!(error.to_string(), Reason::Unmarked.to_string());
    assert!(listing(&copy) == before);
}

#[test]
fn a_restore_stopped_at_any_write_loses_nothing() {
    let texts = |book: &Book| book.version().unwrap().texts;
    let mut stops = 0;
    for crash in [false, true] {
        for fail in 1.. {
            let (_root, copy) = working_copy();
            let old = salt(&copy).version().unwrap();
            put(&copy, "book-salt/chapters/c1.html", "<p>മഴ one</p>");
            put(&copy, "book-salt/chapters/c3.html", "<p>Now three</p>");
            put(&copy, "book-salt/chapters/n1.html", "<p>New</p>");
            let mut book = salt(&copy);
            arrange(
                &mut book,
                vec![insert("n1", Some("c1"), "chapter"), remove("c2")],
            );
            let now = book.version().unwrap();
            book.snapshot(Kind::Restore, 1_800_000_000_000).unwrap();
            let plan = crate::restore::plan(&now, &old, None);
            assert_eq!((plan.files.len(), plan.returning.len()), (3, 1));
            let files = plan.files.iter();
            let files = files.map(|id| (id.clone(), plan.to.texts[id].clone()));
            let next = Change {
                files: files.collect(),
                edits: plan.edits,
            };
            let mut step = 0;
            let result = book.arrange_with(&next, &mut |_| {
                step += 1;
                if step == fail || crash && step > fail {
                    Err(io::Error::other("stopped"))
                } else {
                    Ok(())
                }
            });
            let again = salt(&copy);
            let after = again.version().unwrap();
            if result.is_ok() {
                assert!(step < fail);
                assert!(after.order == old.order && after.texts == old.texts);
                stops += fail;
                break;
            }
            // Either program finds a whole book, and the snapshot has every word.
            let last = after.order == old.order;
            assert!(last || after.order == now.order, "{crash} {fail}");
            if last && crash {
                // The list was written, and it is written last.
                assert_eq!(after.texts, old.texts);
            }
            for (id, text) in &after.texts {
                let known = [now.texts.get(id), old.texts.get(id)];
                assert!(known.contains(&Some(text)), "{crash} {fail} {id}");
            }
            // A write that fails leaves the old list, so this stop is only a crash.
            if !crash && !last {
                assert_eq!(texts(&book), now.texts, "{fail}");
            }
            let all = again.snapshots().unwrap();
            assert_eq!(again.earlier(&all, all.len() - 1).unwrap().texts, now.texts);
        }
    }
    assert!(stops > 8, "{stops}");
}
#[test]
fn notes_are_only_written_in_a_book_that_may_be_written() {
    let (_root, copy) = working_copy();
    let page = Page::Chapter("c1".into());
    let book = salt(&copy);
    assert_eq!(book.notes(&page).unwrap(), "");
    let before = listing(&copy);
    let save = |book: &Book| book.keep_notes(&page, "<p>Tide</p>", "");
    assert_eq!(save(&book).unwrap(), Kept::Done);
    assert_eq!(
        changed(&before, &listing(&copy)),
        ["book-salt/notes-c1.html"]
    );
    assert_eq!(book.notes(&page).unwrap(), "<p>Tide</p>");
    assert_eq!(book.notes_page("c1").unwrap().unwrap(), "<p>Tide</p>");
    // What NEO leaves on a page that was emptied is no note.
    for empty in ["<br>", "<p><br></p>"] {
        put(&copy, "book-salt/notes-c1.html", empty);
        assert_eq!(book.notes_page("c1").unwrap(), None, "{empty}");
    }
    let list = fs::read_to_string(copy.join("book-salt/book.json")).unwrap();
    let script = list.replacen('{', r#"{"format":"screenplay","#, 1);
    for data in [&script[..], "{"] {
        put(&copy, "book-salt/book.json", data);
        let before = listing(&copy);
        assert!(save(&salt(&copy)).is_err(), "{data}");
        assert!(before == listing(&copy));
    }
    put(&copy, "book-salt/book.json", &list);
    // The mark goes while the book is open.
    let open = salt(&copy);
    fs::remove_file(copy.join(import::MARK)).unwrap();
    let before = listing(&copy);
    assert!(save(&open).is_err() && save(&salt(&copy)).is_err());
    assert!(before == listing(&copy));
}
#[test]
fn a_first_chapter_goes_after_what_comes_before_the_story() {
    let (_root, copy) = working_copy();
    put(
        &copy,
        "book-salt/book.json",
        r#"{"chapterOrder":["c1"],"chapterKinds":{"c1":"dedication"}}"#,
    );
    let book = salt(&copy);
    assert_eq!(book.story_end().as_deref(), Some("c1"));
}
