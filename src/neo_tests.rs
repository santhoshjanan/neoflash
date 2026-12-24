use super::*;
use std::{collections::BTreeMap, path::PathBuf, time::SystemTime};
use tempfile::tempdir;

pub fn put(root: &Path, name: &str, data: impl AsRef<[u8]>) -> PathBuf {
    let path = root.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, data).unwrap();
    path
}
// A made-up library with the shapes NEO writes.
pub fn neo_library(root: &Path) -> PathBuf {
    let dir = root.join("NEO Library");
    let put = |name: &str, data: &str| put(&dir, name, data);
    put(
        "library.json",
        r#"{"authorName":"Mira","future":{"z":1,"a":2},"shelves":[
        {"id":"s2","name":"The Orchard","bookIds":["book-salt","book-rain"]},
        {"id":"s1","name":"Works in Progress","bookIds":["book-sea"]}]}"#,
    );
    put(
        "book-salt/book.json",
        r#"{"id":"book-salt","title":"Salt and Cedar","restartNumbering":true,
        "chapterOrder":["c9","p1","c1","c2","p2","c3"],
        "chapterTitles":{"c2":" The Ferry "},
        "chapterKinds":{"c9":"prologue","p1":"part","p2":"part"},"unknown":[1,2]}"#,
    );
    put("book-salt/chapters/c9.html", "<p>Before.</p>");
    put("book-salt/chapters/p1.html", "<p><br></p>");
    put(
        "book-salt/chapters/c1.html",
        r#"<p>One <i>two</i><span class="fn" data-note="a > b"></span></p><p class="ghost">hidden</p>"#,
    );
    put(
        "book-salt/chapters/c2.html",
        "<p class=\"scene-break\">***</p>",
    );
    put("book-salt/chapters/p2.html", "");
    put("book-salt/chapters/c3.html", "<p>Last.</p>");
    put("book-salt/snapshots/2026-01-01/snapshot.json", "{}");
    put("book-salt/cover-1.png", "not really a picture");
    put(
        "book-rain/book.json",
        r#"{"id":"book-rain","title":"മഴ","chapterOrder":["c1"]}"#,
    );
    put("book-rain/chapters/c1.html", "<p>മഴ പെയ്തു.</p>");
    put(
        "book-sea/book.json",
        r#"{"title":"The Sea","chapterOrder":[]}"#,
    );
    put("book-sea/book.json.bak", "{}");
    put("notes from me.dat", "kept as it is");
    fs::create_dir_all(dir.join("book-sea/chapters")).unwrap();
    dir
}
pub type Listing = BTreeMap<PathBuf, Option<(Vec<u8>, SystemTime)>>;
pub fn listing(dir: &Path) -> Listing {
    fn walk(root: &Path, dir: &Path, out: &mut Listing) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.strip_prefix(root).unwrap().to_owned();
            if path.is_dir() {
                out.insert(name, None);
                walk(root, &path, out);
            } else {
                let time = fs::metadata(&path).unwrap().modified().unwrap();
                out.insert(name, Some((fs::read(&path).unwrap(), time)));
            }
        }
    }
    let mut out = Listing::new();
    walk(dir, dir, &mut out);
    out
}
fn shelves(dir: &Path) -> Vec<(String, Vec<String>)> {
    let shelves = overview(dir).unwrap().shelves.into_iter();
    shelves
        .map(|s| (s.name, s.books.into_iter().map(|b| b.title).collect()))
        .collect()
}
fn shelf(name: &str, books: &[&str]) -> (String, Vec<String>) {
    (name.into(), books.iter().map(|b| b.to_string()).collect())
}

#[test]
fn a_library_keeps_its_shelves_order_and_titles() {
    let root = tempdir().unwrap();
    let dir = neo_library(root.path());
    recognise(&dir).unwrap();
    assert_eq!(
        shelves(&dir),
        [
            shelf("The Orchard", &["Salt and Cedar", "മഴ"]),
            shelf("Works in Progress", &["The Sea"])
        ]
    );
    let all = overview(&dir).unwrap();
    assert_eq!((all.missing, all.unshelved), (0, 0));
    assert_eq!(all.shelves[0].books[1].folder, "book-rain");
}
#[test]
fn books_missing_or_off_the_shelves_are_counted() {
    let root = tempdir().unwrap();
    let dir = neo_library(root.path());
    put(
        &dir,
        "library.json",
        r#"{"shelves":[{"name":"One","bookIds":["book-salt","book-gone","../book-rain",7]},{"name":"Two"}]}"#,
    );
    let all = overview(&dir).unwrap();
    assert_eq!(
        shelves(&dir),
        [shelf("One", &["Salt and Cedar"]), shelf("Two", &[])]
    );
    assert_eq!((all.missing, all.unshelved), (1, 2));
}
#[test]
fn only_a_library_folder_is_recognised() {
    let root = tempdir().unwrap();
    let dir = neo_library(root.path());
    let empty = root.path().join("empty");
    fs::create_dir(&empty).unwrap();
    for wrong in [
        &empty,
        &dir.join("book-salt"),
        root.path(),
        &root.path().join("none"),
    ] {
        let error = recognise(wrong).unwrap_err().to_string();
        assert_eq!(
            error,
            "This is not a NEO library. Choose the folder that contains library.json."
        );
    }
    fs::remove_file(dir.join("library.json")).unwrap();
    recognise(&dir).unwrap();
}
#[test]
fn damaged_lists_fall_back_as_neo_does() {
    let root = tempdir().unwrap();
    let dir = neo_library(root.path());
    let good = fs::read(dir.join("library.json")).unwrap();
    let before = shelves(&dir);
    put(&dir, "library.json", "{\"shelves\":[");
    put(&dir, "library.json.bak", good);
    assert_eq!(shelves(&dir), before);
    put(&dir, "library.json.tmp", r#"{"shelves":[]}"#);
    assert!(shelves(&dir).is_empty());
    fs::remove_file(dir.join("library.json.bak")).unwrap();
    fs::remove_file(dir.join("library.json.tmp")).unwrap();
    put(&dir, "book-salt/book.json", "\0\0");
    assert_eq!(
        shelves(&dir),
        [shelf("Works in Progress", &["മഴ", "Untitled", "The Sea"])]
    );
    let book = read_book(&dir, "book-salt").unwrap();
    assert_eq!(book.title, "Untitled");
    assert!(book.text.starts_with("Chapter 1\n\nOne two\n\nChapter 2"));
}
#[test]
fn chapters_are_named_and_numbered_as_in_neo() {
    let root = tempdir().unwrap();
    let dir = neo_library(root.path());
    let book = read_book(&dir, "book-salt").unwrap();
    assert_eq!(book.title, "Salt and Cedar");
    assert!(book.unreadable.is_empty());
    assert_eq!(
        book.text,
        "Prologue\n\nBefore.\n\nPart I\n\nChapter 1\n\nOne two\n\n\
         Chapter 2 — The Ferry\n\n***\n\nPart II\n\nChapter 1\n\nLast."
    );
    let kinds = [
        ("copyright", "Copyright"),
        ("dedication", "Dedication"),
        ("epigraph", "Epigraph"),
        ("contents", "Contents"),
        ("unnumbered", "Untitled"),
        ("epilogue", "Epilogue"),
        ("acknowledgments", "Acknowledgments"),
        ("about", "About the Author"),
        ("from the future", "Chapter 1"),
    ];
    for (kind, name) in kinds {
        let meta = serde_json::json!({"chapterOrder": ["a"], "chapterKinds": {"a": kind}});
        assert_eq!(headings(&meta), [("a".to_owned(), name.to_owned())]);
    }
    let meta = serde_json::json!({"chapterOrder": ["a", "b", "c", "d"],
        "prologue": "a", "epilogue": "d", "chapterKinds": {"c": "unnumbered"},
        "chapterTitles": {"c": "Alone"}});
    let names: Vec<_> = headings(&meta).into_iter().map(|(_, name)| name).collect();
    assert_eq!(names, ["Prologue", "Chapter 1", "Alone", "Epilogue"]);
    let order: Vec<_> = (0..14).map(|n| n.to_string()).collect();
    let parts: serde_json::Map<_, _> = order.iter().map(|c| (c.clone(), "part".into())).collect();
    let meta = serde_json::json!({"chapterOrder": order, "chapterKinds": parts});
    assert_eq!(headings(&meta)[3].1, "Part IV");
    assert_eq!(headings(&meta)[13].1, "Part XIV");
}
#[test]
fn text_is_read_without_markup_or_hidden_notes() {
    for (html, text) in [
        (
            r#"<p>One &amp; <i>two</i><span class="fn" data-note="a > b"></span></p><p class="ghost">x</p><p>മഴ</p>"#,
            "One & two\nമഴ",
        ),
        (
            r#"<p>A<span class="ph-mark" data-sid="1" contenteditable="false">⚑</span>B</p>"#,
            "AB",
        ),
        ("<p>a<br>b</p><p><br></p><p>c</p>", "a\nb\n\nc"),
        ("<p>&lt;p&gt; &quot;x&quot;&nbsp;y</p>", "<p> \"x\"\u{a0}y"),
        (
            "<p>&#3390;&#x0d2e;&#xZZ; &bogus; & &amp;lt;</p>",
            "ാമ&#xZZ; &bogus; & &lt;",
        ),
        ("<p>ന്\u{200d} ക്\u{200c}ഷ ൻ</p>", "ന്\u{200d} ക്\u{200c}ഷ ൻ"),
        ("<p class=\"ghost\">a <b>b</b> c</p><p>d</p><!-- e -->", "d"),
        ("no paragraph", "no paragraph"),
        ("<p>മ</p>\n<p> </p>\n<p>b</p>", "മ\n \nb"),
        ("<p>unfinished <i", "unfinished "),
        ("", ""),
    ] {
        assert_eq!(plain_text(html), text, "{html}");
    }
}
#[test]
fn an_unreadable_chapter_is_named_not_blank() {
    let root = tempdir().unwrap();
    let dir = neo_library(root.path());
    fs::remove_file(dir.join("book-salt/chapters/c9.html")).unwrap();
    put(&dir, "book-salt/chapters/c3.html", [255, 254]);
    let book = read_book(&dir, "book-salt").unwrap();
    assert_eq!(book.unreadable, ["Prologue", "Chapter 1"]);
    assert_eq!(
        book.text.matches("This chapter could not be read.").count(),
        2
    );
    put(
        &dir,
        "book-salt/book.json",
        r#"{"chapterOrder":["../../library"]}"#,
    );
    let book = read_book(&dir, "book-salt").unwrap();
    assert_eq!(book.unreadable.len(), 1);
}
#[test]
fn a_book_name_cannot_leave_the_library() {
    let root = tempdir().unwrap();
    let dir = neo_library(root.path());
    for name in ["", ".", "..", "a/b", "a\\b", "a\0b", "C:", "book-none"] {
        assert!(read_book(&dir, name).is_err(), "{name:?}");
    }
}
#[test]
fn reading_changes_nothing() {
    let root = tempdir().unwrap();
    let dir = neo_library(root.path());
    put(&dir, "book-sea/book.json", "broken");
    let before = listing(&dir);
    recognise(&dir).unwrap();
    overview(&dir).unwrap();
    for book in ["book-salt", "book-rain", "book-sea"] {
        read_book(&dir, book).unwrap();
    }
    assert!(listing(&dir) == before);
}
