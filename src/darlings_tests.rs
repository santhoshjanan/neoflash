use super::*;
use crate::markup::Protected;
use tempfile::{TempDir, tempdir};

// 2026-12-24 12:14:05.678 UTC
const NOON: i64 = 1_798_114_445_678;

fn nothing(_: &Path) -> io::Result<()> {
    Ok(())
}
fn read(html: &str) -> Chapter {
    Chapter::parse(html).unwrap()
}
fn with(data: &str) -> TempDir {
    let book = tempdir().unwrap();
    fs::write(book.path().join(LIST), data).unwrap();
    book
}
fn stored(book: &TempDir) -> String {
    fs::read_to_string(book.path().join(LIST)).unwrap()
}
fn ids(book: &TempDir) -> Vec<String> {
    let all = list(book.path()).unwrap();
    all.iter().map(|d| d.id().to_owned()).collect()
}
// A passage cut from a chapter, as it is kept.
fn moved(chapter: &Chapter, a: Place, b: Place) -> Result<(Chapter, Darling), Protected> {
    let (rest, passage, at) = chapter.cut(a, b)?;
    let around = Some(rest.around(at));
    let darling = Darling::new(&passage, Some("ch-1"), "2 · The Storm", around, NOON);
    Ok((rest, darling))
}
fn add(darling: &Darling) -> Edit {
    Edit::Add {
        at: 0,
        darling: darling.clone(),
    }
}
fn drop(id: &str) -> Edit {
    Edit::Drop { id: id.into() }
}

#[test]
fn a_darling_with_only_a_footnote_has_a_name_in_the_list() {
    let html = "<p><span class=\"fn\" data-note=\"One\">\u{200b}</span></p>";
    let first = |html: &str, text: &str| {
        let passage = Passage {
            html: html.into(),
            text: text.into(),
            ..Passage::default()
        };
        Darling::new(&passage, None, "", None, 0).opening()
    };
    assert_eq!(first(html, ""), "†");
    assert_eq!(first(html, "\u{200b}"), "†");
    assert_eq!(first("<p>x</p>", "\n  Two\nthree"), "Two");
    assert_eq!(first("", ""), "");
}
#[test]
fn a_darling_is_kept_as_neo_keeps_it() {
    let book = tempdir().unwrap();
    assert_eq!(list(book.path()).unwrap(), []);
    let chapter = read("<p>He waited.</p><p>മഴ <i>x</i></p><p>Then left.</p>");
    let (_, darling) = moved(&chapter, (1, 0), (1, 8)).unwrap();
    change(book.path(), &[add(&darling)], &mut nothing).unwrap();
    let all: Value = serde_json::from_str(&stored(&book)).unwrap();
    let keys: Vec<_> = all[0].as_object().unwrap().keys().collect();
    assert_eq!(
        keys,
        [
            "id",
            "html",
            "text",
            "chapterId",
            "chapterLabel",
            "anchorPrefix",
            "anchorSuffix",
            "date",
            "neoflash"
        ]
    );
    assert!(darling.id().starts_with("d-"));
    assert_eq!(all[0]["date"], "2026-12-24T12:14:05.678Z");
    let kept = &list(book.path()).unwrap()[0];
    assert_eq!(kept, &darling);
    assert_eq!(kept.html(), Some("<p>മഴ <i>x</i></p>"));
    assert_eq!((kept.text(), kept.label()), ("മഴ x", "2 · The Storm"));
    assert_eq!((kept.chapter(), kept.date()), (Some("ch-1"), Some(NOON)));
    assert_eq!(all[0]["anchorPrefix"], "He waited.");
    assert_eq!(all[0]["anchorSuffix"], "Then left.");
}
// The whole way: out, into the file, read again, and back to its place.
#[test]
fn a_passage_comes_back_from_the_file() {
    let html = "<p>One <i>two</i></p><p><br></p><p>മഴ 😀</p><p>Three</p><p>Last</p>";
    let chapter = read(html);
    for (a, b) in [
        ((0, 5), (2, 7)),
        ((2, 0), (2, 11)),
        ((0, 0), (3, 2)),
        ((0, 1), (0, 6)),
        ((4, 0), (4, 4)),
        ((3, 5), (4, 4)),
        ((0, 0), (4, 4)),
    ] {
        let book = tempdir().unwrap();
        let (rest, darling) = moved(&chapter, a, b).unwrap();
        change(book.path(), &[add(&darling)], &mut nothing).unwrap();
        let (rest, kept) = (read(&rest.html()), list(book.path()).unwrap().remove(0));
        let Home::Sure(at) = home(Some(&rest), &kept) else {
            panic!("{a:?} to {b:?} is not certain");
        };
        let (back, _, _) = rest.put(at, &kept.passage()).unwrap();
        assert_eq!(back.html(), html, "{a:?} to {b:?}");
    }
}
#[test]
fn half_an_emoji_at_the_edge_is_left_out() {
    let other = r#"{"id":"b","text":"a \ud83d\ude00 \\ud83d \"q\" \u0d2e","n":1.50}"#;
    let book = with(&format!(
        r#"[{{"id":"a","anchorPrefix":"\ude00 left","anchorSuffix":"right \ud83d"}},{other}]"#
    ));
    let all = list(book.path()).unwrap();
    assert_eq!(all[0].0["anchorPrefix"], " left");
    assert_eq!(all[0].0["anchorSuffix"], "right ");
    let new = Darling::new(&Passage::default(), None, "x", None, NOON);
    change(book.path(), &[add(&new)], &mut nothing).unwrap();
    let after: Value = serde_json::from_str(&stored(&book)).unwrap();
    assert_eq!(after[2], serde_json::from_str::<Value>(other).unwrap());
    assert_eq!(after[2]["text"], "a 😀 \\ud83d \"q\" മ");
    // The number too is as it was written.
    assert!(stored(&book).contains("1.50"));
    // Two first halves in a row, a half before another escape, and one cut short.
    for (text, wanted) in [
        (r#"["\ud83d\ud83d\ude00"]"#, Some("😀")),
        (r#"["\ud83d\n"]"#, Some("\n")),
        (r#"["\ud83d\u0041"]"#, Some("A")),
        (r#"["\ud8"]"#, None),
    ] {
        let read = parse(text.as_bytes());
        assert_eq!(read.as_ref().and_then(|v| v[0].as_str()), wanted, "{text}");
    }
}
#[test]
fn only_one_exact_match_is_certain() {
    let chapter = read("<p>He waited. The rain came. He left.</p>");
    let (rest, darling) = moved(&chapter, (0, 10), (0, 25)).unwrap();
    assert_eq!(home(Some(&rest), &darling), Home::Sure((0, 10)));
    let unsure = |chapter: Option<&str>, darling: &Darling| {
        let chapter = chapter.map(read);
        match home(chapter.as_ref(), darling) {
            Home::Unsure { why, at } => (why, at),
            sure => panic!("{sure:?}"),
        }
    };
    assert_eq!(
        unsure(None, &darling),
        ("Its chapter is no longer in the book.", vec![])
    );
    // NEO takes the first of these.
    assert_eq!(
        unsure(
            Some("<p>He waited. He left.</p><p>He waited. He left.</p>"),
            &darling
        ),
        (
            "The wording around it appears more than once.",
            vec![(0, 10), (1, 10)]
        )
    );
    // And the first of either half here.
    assert_eq!(
        unsure(Some("<p>He waited. Then he ran. He left.</p>"), &darling),
        ("The wording around it has changed.", vec![(0, 10), (0, 23)])
    );
    assert_eq!(
        unsure(Some("<p>Nothing alike.</p>"), &darling),
        ("The wording around it has changed.", vec![])
    );
    // All of a chapter's words.
    let (rest, darling) = moved(&chapter, (0, 0), (0, 34)).unwrap();
    assert_eq!(home(Some(&rest), &darling), Home::Sure((0, 0)));
    assert_eq!(
        unsure(Some("<p>New.</p>"), &darling),
        ("Its chapter has new writing.", vec![])
    );
    // A whole chapter that was removed has no words around it.
    let whole = Darling::new(&Passage::default(), Some("ch-1"), "2", None, NOON);
    assert_eq!(
        unsure(Some("<p>New.</p>"), &whole).0,
        "Its chapter has new writing."
    );
    assert_eq!(home(Some(&rest), &whole), Home::Sure((0, 0)));
}
#[test]
fn what_neo_wrote_keeps_its_fields_and_order() {
    let data = r#"[{"zeta":[1,{"b":2,"a":3}],"id":"n1","html":null,"text":"plain & <b>","chapterId":null,"date":"soon"},"odd",{"text":"no id"},{"id":"n2","html":"in <i>line</i>","text":"in line","anchorPrefix":"a","anchorSuffix":"b"}]"#;
    let book = with(data);
    let before: Value = serde_json::from_str(data).unwrap();
    let all = list(book.path()).unwrap();
    // What is not a Darling is not shown, and stays in the file.
    assert_eq!(all.len(), 3);
    let new = Darling::new(&Passage::default(), None, "x", None, NOON);
    let undo = change(book.path(), &[add(&new), drop("n1")], &mut nothing).unwrap();
    assert_eq!(ids(&book), [new.id(), "", "n2"]);
    let undone = change(book.path(), &undo, &mut nothing).unwrap();
    let after: Value = serde_json::from_str(&stored(&book)).unwrap();
    assert_eq!(after.to_string(), before.to_string());
    // And that can be taken back too.
    change(book.path(), &undone, &mut nothing).unwrap();
    assert_eq!(ids(&book), [new.id(), "", "n2"]);
    // Plain words are not read as tags. More than one line becomes paragraphs.
    let plain = all[0].passage();
    assert_eq!(plain.html, "plain &amp; &lt;b&gt;");
    assert_eq!(plain.joins, [true; 2]);
    let lines = Darling(json!({ "text": "a\n\nb" })).passage();
    assert_eq!(
        (&lines.html[..], lines.joins),
        ("<p>a</p><p>b</p>", [false; 2])
    );
    assert_eq!((all[0].chapter(), all[0].date()), (None, None));
    // Words from inside a paragraph go back into it.
    assert_eq!(all[2].passage().joins, [true; 2]);
    let place = home(Some(&read("<p>ab</p>")), &all[2]);
    assert_eq!(place, Home::Sure((0, 1)));
}
#[test]
fn a_list_that_cannot_be_read_is_not_written_over() {
    let new = Darling::new(&Passage::default(), None, "x", None, NOON);
    for data in ["", "{}", "[1", "null", "[]x", "[\"\\ud8\"]"] {
        let book = with(data);
        assert!(list(book.path()).is_err(), "{data}");
        assert!(change(book.path(), &[add(&new)], &mut nothing).is_err());
        assert_eq!(stored(&book), data);
    }
    let book = tempdir().unwrap();
    fs::create_dir(book.path().join(LIST)).unwrap();
    assert!(list(book.path()).is_err());
    // NEO reads what an interrupted write left when the file itself is gone.
    for spare in ["darlings.json.tmp", "darlings.json.bak"] {
        let book = tempdir().unwrap();
        fs::write(book.path().join(spare), r#"[{"id":"n1"}]"#).unwrap();
        assert_eq!(ids(&book), ["n1"]);
        change(book.path(), &[add(&new)], &mut nothing).unwrap();
        assert_eq!(ids(&book), [new.id(), "n1"]);
    }
}
#[test]
fn another_programs_darling_survives_a_change() {
    let book = with(r#"[{"id":"n1"},{"id":"n2"}]"#);
    let seen = list(book.path()).unwrap();
    assert_eq!(seen.len(), 2);
    fs::write(
        book.path().join(LIST),
        r#"[{"id":"n3"},{"id":"n1"},{"id":"n2"}]"#,
    )
    .unwrap();
    let undo = change(book.path(), &[drop("n1")], &mut nothing).unwrap();
    assert_eq!(ids(&book), ["n3", "n2"]);
    // The place it had is no longer there.
    fs::write(book.path().join(LIST), "[]").unwrap();
    change(book.path(), &undo, &mut nothing).unwrap();
    assert_eq!(ids(&book), ["n1"]);
}
#[test]
fn a_change_happens_whole_or_not_at_all() {
    let book = with(r#"[{"id":"n1"}]"#);
    // What is there already, or gone already, is not written again.
    let same = list(book.path()).unwrap().remove(0);
    let writes = std::cell::Cell::new(0);
    let mut count = |_: &Path| {
        writes.set(writes.get() + 1);
        Ok(())
    };
    let edits = [add(&same), drop("n9")];
    assert_eq!(change(book.path(), &edits, &mut count).unwrap(), []);
    assert_eq!(writes.get(), 0);
    change(book.path(), &[drop("n1")], &mut count).unwrap();
    assert!(writes.get() > 2);
    let (before, new) = (stored(&book), add(&same));
    for stop in 0..writes.get() - 1 {
        let mut left = stop;
        let mut fail = |_: &Path| {
            left -= 1;
            if left < 0 {
                return Err(io::Error::other("stopped"));
            }
            Ok(())
        };
        assert!(change(book.path(), std::slice::from_ref(&new), &mut fail).is_err());
        assert_eq!(stored(&book), before, "{stop}");
    }
    // The message is about this file, not about a chapter.
    let file = book.path().join(LIST);
    let mut rights = fs::metadata(&file).unwrap().permissions();
    rights.set_readonly(true);
    fs::set_permissions(&file, rights.clone()).unwrap();
    let error = change(book.path(), &[new], &mut nothing).unwrap_err();
    assert_eq!(error.to_string(), "darlings.json is read-only.");
    #[allow(clippy::permissions_set_readonly_false)]
    rights.set_readonly(false);
    fs::set_permissions(&file, rights).unwrap();
}
// For acceptance: tools/check-neo-copy.js --darlings <library> <book> <folder>
//   NEOFLASH_COPY=<folder>/<book> NEOFLASH_NAMES=<its output> cargo test darlings_match -- --ignored
#[test]
#[ignore = "needs a copy and the output of tools/check-neo-copy.js"]
fn darlings_match_what_neo_finds() {
    let var = |name| std::env::var_os(name).expect("both variables are set");
    let book = std::path::PathBuf::from(var("NEOFLASH_COPY"));
    let printed = fs::read_to_string(var("NEOFLASH_NAMES")).unwrap();
    let theirs = printed
        .lines()
        .filter_map(|l| l.strip_prefix("NEO darling\t"));
    let theirs: Vec<Value> = theirs.map(|l| serde_json::from_str(l).unwrap()).collect();
    let all = list(&book).unwrap();
    // The two that NEO added are read, and the half of an emoji is left out.
    assert_eq!((all[0].id(), all[1].id()), ("d-other", "d-own"));
    assert_eq!(all[1].text(), "Written in NEO മഴ");
    assert_eq!(all[1].0["anchorSuffix"], "cut ");
    let mut certain = 0;
    for neo in theirs {
        let darling = all.iter().find(|d| d.id() == neo["id"]).unwrap();
        let page = book.join(format!("chapters/{}.html", darling.chapter().unwrap()));
        let chapter = fs::read_to_string(page).ok().map(|html| read(&html));
        let Home::Sure((line, column)) = home(chapter.as_ref(), darling) else {
            println!("asks: {}, NEO {}", darling.id(), neo["at"]);
            continue;
        };
        // NEO counts UTF-16 units through the page, without its line ends.
        let text = chapter.unwrap().text();
        let lines: Vec<_> = text.split('\n').collect();
        let before = lines[..line].concat() + &lines[line][..column];
        assert_eq!(neo["at"], before.encode_utf16().count(), "{}", darling.id());
        certain += 1;
    }
    println!("the same place in both: {certain}");
    assert!(certain > 1);
}
