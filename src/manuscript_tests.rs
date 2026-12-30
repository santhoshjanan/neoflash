use super::*;
use crate::{
    chapters::Book,
    import,
    neo::tests::{listing, neo_library, put},
};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};
use tempfile::{TempDir, tempdir};

fn words(para: &Para) -> String {
    let all = para.runs.iter().map(|run| match run {
        Run::Text { words, .. } => words.clone(),
        Run::Line => "\n".into(),
        Run::Note(words) => format!("[{words}]"),
    });
    all.collect()
}
fn lines(html: &str) -> Vec<String> {
    said(&paras(html, true))
}
fn said(all: &[Para]) -> Vec<String> {
    all.iter()
        .map(|p| format!("{:?} {}", p.set, words(p)))
        .collect()
}
// Each stretch of words with a letter for each style it has.
fn styles(html: &str) -> Vec<String> {
    let all = paras(html, true);
    let runs = all.iter().flat_map(|p| &p.runs);
    runs.filter_map(|run| match run {
        Run::Text {
            words,
            bold,
            italic,
            under,
            strike,
        } => {
            let marks = [(bold, 'b'), (italic, 'i'), (under, 'u'), (strike, 's')];
            let marks = marks.into_iter().filter(|m| *m.0).map(|m| m.1);
            Some(format!("{words}|{}", marks.collect::<String>()))
        }
        _ => None,
    })
    .collect()
}

#[test]
fn no_words_are_lost() {
    let html = "loose start<div>in a div</div><table><tr><td>cell one</td><td>cell two</td>\
        </tr></table><ul>\n<li>first</li><li>second</li>\n</ul><!-- not words -->\
        <p>a<br>b <foo>unknown</foo> &lt;tag&gt;</p>lone<br>after<style>p {}</style>\
        <blockquote><p>quoted</p></blockquote><p>held open<br></p><p>damaged <b>end</p></di";
    assert_eq!(
        lines(html),
        [
            "Prose loose start",
            "Prose in a div",
            "Prose cell one",
            "Prose cell two",
            "Prose first",
            "Prose second",
            "Prose a\nb unknown <tag>",
            "Prose lone",
            "Prose after",
            "Prose quoted",
            "Prose held open",
            "Prose damaged end",
        ]
    );
    assert_eq!(
        lines("<p>one\n two<p>three"),
        ["Prose one  two", "Prose three"]
    );
}
#[test]
fn flags_and_gray_lines_stay_home() {
    let html = "<p>One<span class=\"ph-mark\" data-sid=\"s\" contenteditable=\"false\">⚑</span> two</p>\
        <p class=\"ghost\" data-sec-id=\"a\">Outline <b>line</b></p>\
        <p class=\"scene-break\" data-sec-brk=\"a\">***</p>\
        <p class=\"scene-break\">* * *</p>\
        <p>Three<span class=\"darling-anchor\" data-darling-id=\"d\"></span></p>\
        <p class=\"scene-break\" data-sec-brk=\"b\">***</p>\
        <p class=\"scene-break\">words here</p>";
    assert_eq!(
        lines(html),
        [
            "Prose One two",
            "Break ",
            "Prose Three",
            "Break ",
            "Prose words here"
        ]
    );
}
#[test]
fn blank_lines_come_out_as_on_the_page() {
    let html = "<p><br></p><p>a</p><p><br></p><p>&nbsp;</p><p>\u{200b}</p><p>b</p><p><br></p>";
    assert_eq!(lines(html), ["Prose a", "Blank ", "Prose b"]);
    assert_eq!(said(&paras(html, false)), ["Prose a", "Prose b"]);
    let boxed = "<p class=\"litrpg\"><br></p><p class=\"litrpg\">HP  10 </p>\
        <p class=\"litrpg\"><br></p><p class=\"litrpg\">MP  5</p><p class=\"litrpg\"><br></p>\
        <p>x</p>";
    assert_eq!(
        lines(boxed),
        ["Box HP  10 ", "Box ", "Box MP  5", "Prose x"]
    );
    let noted = "<p>a</p><p><span class=\"fn\" data-note=\"Kept &amp; said\">\u{200b}</span></p>";
    assert_eq!(lines(noted), ["Prose a", "Prose [Kept & said]"]);
    assert_eq!(said(&paras(noted, false)), lines(noted));
}
#[test]
fn emphasis_in_emphasis_is_upright() {
    let html = "<p><i>a<i>b</i><em>c</em></i><b style=\"font-style: italic\">d</b>\
        <span style=\"font-weight: 700; text-decoration: underline\">e</span><s>f</s>\
        <u><strike>g</strike></u>h</p>";
    assert_eq!(
        styles(html),
        ["a|i", "bc|", "d|bi", "e|bu", "f|s", "g|us", "h|"]
    );
    assert_eq!(styles("<p class=\"litrpg\"><i><i>a</i></i></p>"), ["a|i"]);
    // Stretches set alike are one.
    assert_eq!(styles("<p><b>a</b><b>b</b></p>"), ["ab|b"]);
}
#[test]
fn no_break_spaces_of_the_writer_stay() {
    let html = "<p>&nbsp;a&nbsp;&nbsp;b <i>10&nbsp;</i>km\u{1}&#2;&nbsp;</p>";
    assert_eq!(lines(html), ["Prose  a  b 10\u{a0}km "]);
    let set = "<p style=\"text-align: center;\">c</p><p style=\"text-align: right\">r</p>\
        <p style=\"text-align: justify\">j</p><p class=\"poetry\">p</p><p class=\"flush\">f</p>";
    let all = paras(set, true);
    let found: Vec<_> = all.iter().map(|p| (p.set, p.align)).collect();
    use {Align::*, Set::*};
    assert_eq!(
        found,
        [
            (Prose, Center),
            (Prose, Right),
            (Prose, Natural),
            (Poetry, Natural),
            (Flush, Natural)
        ]
    );
}

// A book of these chapters, each with its kind, title and page.
fn book(chapters: &[(&str, &str, &str, &str)], more: Value) -> (TempDir, PathBuf) {
    let root = tempdir().unwrap();
    let source = neo_library(root.path());
    let copy = root.path().join("copy");
    import::copy(&source, &copy, &AtomicBool::new(false)).unwrap();
    write_book(&copy, chapters, more);
    (root, copy)
}
fn write_book(library: &Path, chapters: &[(&str, &str, &str, &str)], more: Value) {
    let mut meta = json!({ "title": "Rain", "chapterOrder": [] });
    for (id, kind, title, html) in chapters {
        meta["chapterOrder"]
            .as_array_mut()
            .unwrap()
            .push((*id).into());
        meta["chapterKinds"][id] = (*kind).into();
        meta["chapterTitles"][id] = (*title).into();
        put(library, &format!("book-salt/chapters/{id}.html"), html);
    }
    for (name, value) in more.as_object().unwrap() {
        meta[name] = value.clone();
    }
    put(library, "book-salt/book.json", meta.to_string());
}
fn read(library: &Path) -> Manuscript {
    let book = Book::open(library, "book-salt").unwrap();
    book.manuscript("id".into()).unwrap()
}
fn settings(library: &Path, value: Value) {
    put(library, "library.json", value.to_string());
}
fn headings(all: &Manuscript) -> Vec<String> {
    let all = all.sections.iter();
    all.map(|s| format!("{}|{}|{}|{}", s.kind, s.heading, s.own, s.in_part))
        .collect()
}

#[test]
fn headings_are_neos() {
    let (_root, copy) = book(
        &[
            ("o", "prologue", "", "<p>x</p>"),
            ("p", "part", "", "<p>The Sea</p><p>A verse</p>"),
            ("a", "chapter", "", "<p>x</p>"),
            ("b", "chapter", "Holston", "<p>x</p>"),
            ("u", "unnumbered", "Interlude", "<p>x</p>"),
            ("v", "unnumbered", "", "<p>x</p>"),
            ("q", "part", "", "<p>— Anon</p>"),
            ("c", "chapter", "", "<p>x</p>"),
            ("e", "epilogue", "After", "<p>x</p>"),
        ],
        json!({ "restartNumbering": true }),
    );
    let all = read(&copy);
    assert_eq!(
        headings(&all),
        [
            "prologue|Prologue||false",
            "part|Part I|The Sea|false",
            "chapter|Chapter 1||true",
            "chapter|Chapter 2 — Holston|Holston|true",
            "unnumbered|Interlude|Interlude|true",
            "unnumbered|||true",
            "part|Part II||false",
            "chapter|Chapter 1||true",
            "epilogue|Epilogue — After|After|false",
        ]
    );
    // The first line of a part is its title and not its text.
    assert_eq!(said(&all.sections[1].paras), ["Prose A verse"]);
    assert_eq!(said(&all.sections[6].paras), ["Prose — Anon"]);

    settings(&copy, json!({ "spellLanguage": "de-DE" }));
    assert_eq!(read(&copy).sections[3].heading, "Chapter 2 – Holston");
    settings(&copy, json!({ "exportCustomChapterTitles": true }));
    assert_eq!(read(&copy).sections[3].heading, "Holston");
    assert_eq!(read(&copy).sections[2].heading, "Chapter 1");

    let (_root, copy) = book(
        &[
            ("d", "dedication", "", "<p>For A.</p>"),
            ("a", "chapter", "Holston", "<p>x</p>"),
        ],
        json!({}),
    );
    // The writer's own name for the only chapter is not lost.
    assert_eq!(
        headings(&read(&copy))[1],
        "chapter|Chapter 1 — Holston|Holston|false"
    );
    let (_root, copy) = book(&[("a", "chapter", "", "<p>x</p>")], json!({}));
    assert_eq!(headings(&read(&copy)), ["chapter|||false"]);
}
#[test]
fn front_pages_come_first() {
    let pages = [
        ("r", "copyright", "", "<p>Mine</p>"),
        ("d", "dedication", "", "<p><br></p><p>For A.</p>"),
        ("g", "epigraph", "", "<p><br></p>"),
        ("a", "chapter", "", "<p>x</p>"),
        ("k", "acknowledgments", "", "<p>Thanks</p>"),
        ("b", "about", "", ""),
    ];
    let front = |all: &Manuscript| {
        let all = all.sections.iter();
        all.map(|s| format!("{}|{}|{}", s.kind, s.heading, s.front))
            .collect::<Vec<_>>()
    };
    let (_root, copy) = book(&pages, json!({}));
    let all = read(&copy);
    assert!(!all.contents);
    assert_eq!(
        front(&all),
        [
            "copyright||true",
            "dedication||true",
            "chapter||false",
            "acknowledgments|Acknowledgments|false"
        ]
    );
    // With a Contents entry, what comes before it is the front.
    let mut pages = pages.to_vec();
    pages.insert(1, ("t", "contents", "", ""));
    let (_root, copy) = book(&pages, json!({}));
    fs::remove_file(copy.join("book-salt/chapters/t.html")).unwrap();
    let all = read(&copy);
    assert!(all.contents);
    assert_eq!(front(&all)[..2], ["copyright||true", "dedication||false"]);
}
#[test]
fn the_language_follows_the_letters() {
    let ml = "<p>മഴ പെയ്തു തുടങ്ങി.</p>";
    let en = "<p>The ferry waited at the pier, and nobody came.</p>";
    let of = |pages: &[&str]| {
        let ids = ["a", "b"];
        let pages: Vec<_> = pages
            .iter()
            .zip(ids)
            .map(|(html, id)| (id, "chapter", "", *html))
            .collect();
        let (root, copy) = book(&pages, json!({}));
        let all = read(&copy);
        let paras = all.sections.iter().flat_map(|s| &s.paras);
        let own: Vec<_> = paras.map(|p| p.language).collect();
        (all.language, own, root, copy)
    };
    let (language, own, ..) = of(&[en]);
    assert_eq!((&language[..], &own[..]), ("en", &[None][..]));
    let (language, own, ..) = of(&[ml]);
    assert_eq!((&language[..], &own[..]), ("ml", &[None][..]));
    let (language, own, ..) = of(&[en, ml]);
    assert_eq!((&language[..], &own[..]), ("en", &[None, Some("ml")][..]));
    assert_eq!(of(&["<p>बारिश होने लगी।</p>"]).0, "hi");
    let (.., root, copy) = of(&[en, ml]);
    settings(&copy, json!({ "spellLanguage": "en-GB" }));
    let all = read(&copy);
    assert_eq!(all.language, "en-GB");
    assert_eq!(all.sections[1].paras[0].language, Some("ml"));
    drop(root);
}
#[test]
fn the_title_page_and_the_cover() {
    let chapters = [("a", "chapter", "", "<p>x</p>")];
    let (_root, copy) = book(&chapters, json!({}));
    let all = read(&copy);
    assert_eq!(
        (
            &all.title[..],
            &all.subtitle[..],
            &all.author[..],
            &all.uuid[..]
        ),
        ("Rain", "", "Anonymous", "id")
    );
    assert!(all.cover.is_none());
    let meta = |name: &str| json!({ "subtitle": " Two ", "author": "Ann", "coverImage": name });
    let (_root, copy) = book(&chapters, meta("cover-1.png"));
    assert!(read(&copy).cover.is_none(), "there is no such file");
    let picture = copy.join("book-salt/cover-1.png");
    image::RgbaImage::new(2, 3).save(&picture).unwrap();
    let all = read(&copy);
    assert_eq!((&all.subtitle[..], &all.author[..]), ("Two", "Ann"));
    let (bytes, kind) = all.cover.unwrap();
    assert_eq!((bytes, kind), (fs::read(&picture).unwrap(), "png"));
    // Not what its name says, and not a name NEO gives.
    for name in ["cover-2.jpg", "picture.png"] {
        write_book(&copy, &chapters, meta(name));
        fs::copy(&picture, copy.join("book-salt").join(name)).unwrap();
        assert!(read(&copy).cover.is_none(), "{name}");
    }
}
#[test]
fn an_unreadable_chapter_stops_the_export() {
    let (_root, copy) = book(&[("a", "chapter", "", "<p>x</p>")], json!({}));
    let opened = Book::open(&copy, "book-salt").unwrap();
    fs::remove_file(copy.join("book-salt/chapters/a.html")).unwrap();
    let Err(said) = opened.manuscript("id".into()) else {
        panic!("a book with a chapter missing was read");
    };
    assert!(said.starts_with("Chapter 1 cannot be read."), "{said}");
}
#[test]
fn the_number_of_a_book_stays() {
    let chapters = [("a", "chapter", "", "<p>x</p>")];
    let (_root, copy) = book(&chapters, json!({ "other": 1 }));
    let mut opened = Book::open(&copy, "book-salt").unwrap();
    let first = opened.keep_uuid();
    assert_eq!(first.len(), 36);
    assert_eq!(&first[14..15], "4");
    let meta: Value =
        serde_json::from_slice(&fs::read(copy.join("book-salt/book.json")).unwrap()).unwrap();
    assert_eq!(
        (meta["uuid"].as_str(), &meta["other"]),
        (Some(&first[..]), &json!(1))
    );
    let mut again = Book::open(&copy, "book-salt").unwrap();
    assert_eq!(again.keep_uuid(), first);
    assert_eq!(opened.keep_uuid(), first);

    // A book that is Reading only is not written, and its number is the same each time.
    let root = tempdir().unwrap();
    let source = neo_library(root.path());
    write_book(&source, &chapters, json!({}));
    let before = listing(&source);
    let number = |folder| Book::open(&source, folder).unwrap().keep_uuid();
    let one = number("book-salt");
    assert_eq!((one.len(), &one[14..15]), (36, "4"));
    assert_eq!(number("book-salt"), one);
    assert_ne!(one, first);
    assert_eq!(listing(&source), before);
}
