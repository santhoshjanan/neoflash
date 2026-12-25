use super::*;
use tempfile::{TempDir, tempdir};

// 2026-12-24 12:14:05.678 UTC
const NOON: i64 = 1_798_114_445_678;

fn version(chapters: &[(&str, &str)]) -> Version {
    Version {
        order: chapters.iter().map(|(id, _)| (*id).to_owned()).collect(),
        texts: chapters
            .iter()
            .map(|(id, text)| ((*id).into(), (*text).into()))
            .collect(),
        ..Version::default()
    }
}
fn take_at(book: &TempDir, now: &Version, kind: Kind, wall: i64) -> Taken {
    take(book.path(), now, "Salt", kind, wall, &mut |_| Ok(())).unwrap()
}
fn new(taken: Taken) -> Snapshot {
    match taken {
        Taken::New(snapshot) | Taken::First(snapshot) => snapshot,
        other => panic!("{other:?}"),
    }
}
fn files(book: &TempDir, snapshot: &Snapshot) -> Vec<String> {
    let folder = book.path().join("snapshots").join(&snapshot.name);
    let all = fs::read_dir(folder).unwrap();
    let mut all: Vec<_> = all
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .collect();
    all.sort();
    all
}
fn folders(book: &TempDir) -> usize {
    fs::read_dir(book.path().join("snapshots")).map_or(0, Iterator::count)
}
fn newest(book: &TempDir) -> Version {
    let all = list(book.path()).unwrap();
    read(book.path(), &all, all.len() - 1).unwrap()
}

// The expected values come from running NEO's own textHash.
#[test]
fn prints_are_the_same_as_neos() {
    for (text, wanted) in [
        ("", "wvjl67o803:0"),
        ("a", "262p94epp1d:1"),
        ("<p>The ferry</p>", "w5fcjbgs8x:16"),
        ("<p>മഴ പെയ്തു</p>", "23bobboo70w:16"),
        ("<p>😀</p>", "37o1n9iuxq:9"),
    ] {
        assert_eq!(print(text), wanted, "{text}");
    }
}
#[test]
fn a_name_carries_what_the_list_shows() {
    let made = name(NOON, Kind::Kept, 3, 84_210, "x7q2");
    assert_eq!(made, "20261224T121405Z-k-3-84210-x7q2");
    let read = parse(&made).unwrap();
    assert_eq!(read.at, NOON - 678);
    assert_eq!(
        (read.kind, read.changed, read.words),
        (Some(Kind::Kept), 3, 84_210)
    );
    assert_eq!(iso(NOON), "2026-12-24T12:14:05.678Z");
    assert_eq!(from_iso(&iso(NOON)), Some(NOON));
    // A kind that only a later NEO knows is still a snapshot.
    assert_eq!(parse("20261224T121405Z-z-0-1-a").unwrap().kind, None);
    for wrong in [
        "",
        "x",
        "20261224T121405Z-k-3-84210",
        "20261324T121405Z-k-3-1-a",
        "20261224T251405Z-k-3-1-a",
        "20261224T121405Z-K-3-1-a",
        "20261224T121405Z-k--1-a",
        "20261224T121405Z-k-3-1-A",
        "20261224T121405Z-k-3-1-",
        "20261224T12140മZ-k-3-1-a",
        "2026122xT121405Z-k-3-1-a",
    ] {
        assert!(parse(wrong).is_none(), "{wrong}");
    }
}
#[test]
fn only_chapters_that_changed_are_written() {
    let book = tempdir().unwrap();
    let first = version(&[("c1", "<p>One two</p>"), ("c2", "<p>മഴ</p>")]);
    let whole = new(take_at(&book, &first, Kind::Kept, NOON));
    assert_eq!((whole.changed, whole.words), (2, 3));
    assert_eq!(files(&book, &whole), ["c1.html", "c2.html", LIST]);
    let mut second = first.clone();
    second.texts.insert("c2".into(), "<p>മഴ പെയ്തു</p>".into());
    second.summaries.insert("c1".into(), "A letter".into());
    let part = new(take_at(&book, &second, Kind::Day, NOON + 60_000));
    assert_eq!((part.changed, part.words), (1, 4));
    assert_eq!(files(&book, &part), ["c2.html", LIST]);
    let all = list(book.path()).unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(read(book.path(), &all, 0).unwrap(), first);
    assert_eq!(read(book.path(), &all, 1).unwrap(), second);
    assert!(read(book.path(), &all, 2).is_err());
    // What NEO needs to go on from here.
    let inside = read_list(book.path(), &part.name).unwrap();
    assert_eq!(inside["v"], 1);
    assert_eq!(inside["kind"], "d");
    assert_eq!(inside["title"], "Salt");
    assert_eq!(inside["changed"], json!(["c2"]));
    assert_eq!(inside["hashes"]["c2"], print("<p>മഴ പെയ്തു</p>"));
    assert_eq!(
        (&inside["words"]["c1"], &inside["total"]),
        (&json!(2), &json!(4))
    );
}
#[test]
fn an_unchanged_book_takes_no_second_snapshot() {
    let book = tempdir().unwrap();
    let now = version(&[("c1", "<p>One</p>")]);
    let day = new(take_at(&book, &now, Kind::Day, NOON));
    for kind in [Kind::Day, Kind::Restore] {
        let Taken::Same(same) = take_at(&book, &now, kind, NOON + 5000) else {
            panic!("{kind:?}");
        };
        assert_eq!(same.name, day.name);
    }
    // The writer's own is kept even so. It costs no chapter.
    let kept = new(take_at(&book, &now, Kind::Kept, NOON + 6000));
    assert_eq!((kept.changed, files(&book, &kept).len()), (0, 1));
    assert!(matches!(
        take_at(&book, &now, Kind::Kept, NOON + 7000),
        Taken::Same(_)
    ));
    // A new title, kind or order is a change.
    let mut other = now.clone();
    other.titles.insert("c1".into(), "Rain".into());
    new(take_at(&book, &other, Kind::Kept, NOON + 8000));
    other.kinds.insert("c1".into(), "prologue".into());
    new(take_at(&book, &other, Kind::Kept, NOON + 9000));
    assert_eq!(newest(&book), other);
}
#[test]
fn a_new_book_has_nothing_to_keep() {
    let book = tempdir().unwrap();
    let blank = version(&[("c1", "<p><br></p>")]);
    assert_eq!(take_at(&book, &blank, Kind::Day, NOON), Taken::Empty);
    assert_eq!(folders(&book), 0);
    new(take_at(&book, &blank, Kind::Kept, NOON));
}
#[test]
fn a_clock_that_goes_back_keeps_the_order() {
    let book = tempdir().unwrap();
    for (text, wall) in [("<p>One</p>", NOON), ("<p>Two</p>", NOON - 3_600_000)] {
        new(take_at(&book, &version(&[("c1", text)]), Kind::Kept, wall));
    }
    assert_eq!(newest(&book).texts["c1"], "<p>Two</p>");
}
#[test]
fn two_in_one_second_keep_the_order() {
    let book = tempdir().unwrap();
    for n in 0..12 {
        let now = version(&[("c1", &format!("<p>{n}</p>"))]);
        new(take_at(&book, &now, Kind::Kept, NOON));
    }
    let all = list(book.path()).unwrap();
    for n in 0..12 {
        let then = read(book.path(), &all, n).unwrap();
        assert_eq!(then.texts["c1"], format!("<p>{n}</p>"));
    }
}
#[test]
fn a_folder_without_its_list_is_not_a_snapshot() {
    let book = tempdir().unwrap();
    assert_eq!(list(book.path()).unwrap(), []);
    let now = version(&[("c1", "<p>One</p>")]);
    let whole = new(take_at(&book, &now, Kind::Kept, NOON));
    let root = book.path().join("snapshots");
    let unfinished = root.join("20261224T131405Z-k-1-1-abcd");
    fs::create_dir_all(&unfinished).unwrap();
    fs::write(unfinished.join("c1.html"), "<p>Half").unwrap();
    fs::create_dir_all(root.join("something-else")).unwrap();
    fs::write(root.join("20261224T141405Z-k-1-1-abcd"), "a file").unwrap();
    let all = list(book.path()).unwrap();
    // A list knows whole seconds only.
    assert_eq!((all.len(), &all[0].name), (1, &whole.name));
    // The next one does not count on it, and does not touch it.
    let mut next = now.clone();
    next.texts.insert("c1".into(), "<p>Two</p>".into());
    new(take_at(&book, &next, Kind::Kept, NOON + 9_000_000));
    assert_eq!(newest(&book), next);
    assert!(unfinished.join("c1.html").exists());
}
#[test]
fn a_failed_write_leaves_the_book_and_older_snapshots_alone() {
    let book = tempdir().unwrap();
    let first = version(&[("c1", "<p>One</p>"), ("c2", "<p>Two</p>")]);
    new(take_at(&book, &first, Kind::Kept, NOON));
    let mut next = first.clone();
    next.texts.insert("c1".into(), "<p>Other</p>".into());
    next.texts.insert("c2".into(), "<p>Words</p>".into());
    let mut stop = 0;
    loop {
        let mut step = 0;
        let watch: Watch<'_> = &mut |_| {
            step += 1;
            if step > stop {
                return Err(io::Error::other("full"));
            }
            Ok(())
        };
        let done = take(book.path(), &next, "Salt", Kind::Kept, NOON + 9000, watch);
        if done.is_ok() {
            break;
        }
        assert_eq!(folders(&book), 1, "{stop}");
        assert_eq!(newest(&book), first);
        stop += 1;
    }
    assert!(stop >= 9, "{stop}");
    assert_eq!(newest(&book), next);
}
#[test]
fn a_missing_text_is_an_error_not_an_empty_chapter() {
    let book = tempdir().unwrap();
    let first = version(&[("c1", "<p>One</p>"), ("c2", "<p>Two</p>")]);
    let whole = new(take_at(&book, &first, Kind::Kept, NOON));
    let mut next = first.clone();
    next.texts.insert("c2".into(), "<p>Three</p>".into());
    new(take_at(&book, &next, Kind::Kept, NOON + 9000));
    let folder = book.path().join("snapshots").join(&whole.name);
    fs::remove_file(folder.join("c1.html")).unwrap();
    let all = list(book.path()).unwrap();
    let error = read(book.path(), &all, 1).unwrap_err().to_string();
    assert!(error.contains("c1"), "{error}");
    // The next snapshot writes that chapter again, though it did not change.
    let healed = new(take_at(&book, &next, Kind::Kept, NOON + 19_000));
    assert_eq!(files(&book, &healed), ["c1.html", LIST]);
    assert_eq!(newest(&book), next);
    // Nor may a book without all its words be kept.
    next.texts.remove("c2");
    let taken = take(book.path(), &next, "", Kind::Kept, NOON, &mut |_| Ok(()));
    assert!(taken.is_err() && folders(&book) == 3);
}
#[test]
fn a_damaged_list_does_not_stop_the_next_snapshot() {
    let book = tempdir().unwrap();
    let now = version(&[("c1", "<p>One</p>")]);
    let whole = new(take_at(&book, &now, Kind::Kept, NOON));
    let folder = book.path().join("snapshots").join(&whole.name);
    fs::write(folder.join(LIST), "{").unwrap();
    let all = list(book.path()).unwrap();
    assert!(read(book.path(), &all, 0).is_err());
    // It comes after the damaged one, which could have been late in its second.
    let next = new(take_at(&book, &now, Kind::Kept, NOON));
    assert!(next.at >= NOON - 678 + 1000 && next.changed == 1);
    assert_eq!(newest(&book), now);
}
// NEO knows nothing of the names that NeoFlash writes down, and NEO's snapshots
// have none.
#[test]
fn chapters_are_found_with_and_without_the_names_written_down() {
    let book = tempdir().unwrap();
    let mut now = version(&[("c1", "<p>One</p>"), ("c2", "<p>Two</p>")]);
    let mut taken = Vec::new();
    for (n, word) in ["Three", "Four", "Five"].iter().enumerate() {
        now.texts.insert("c2".into(), format!("<p>{word}</p>"));
        let at = NOON + 10_000 * n as i64;
        taken.push((new(take_at(&book, &now, Kind::Kept, at)), now.clone()));
    }
    let root = book.path().join("snapshots");
    let inside = read_list(book.path(), &taken[2].0.name).unwrap();
    assert_eq!(inside["holders"]["c1"], taken[0].0.name[..]);
    assert_eq!(inside["holders"]["c2"], taken[2].0.name[..]);
    // As NEO tidies up: the first goes, and hands its chapter on.
    let (first, second) = (root.join(&taken[0].0.name), root.join(&taken[1].0.name));
    fs::rename(first.join("c1.html"), second.join("c1.html")).unwrap();
    fs::remove_dir_all(first).unwrap();
    let all = list(book.path()).unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(read(book.path(), &all, 0).unwrap(), taken[1].1);
    assert_eq!(read(book.path(), &all, 1).unwrap(), taken[2].1);
    // As NEO writes them, and with a name that leads out of the folder.
    for holders in [Value::Null, json!({"c1": "../../elsewhere", "c2": 5})] {
        let mut list_file = inside.clone();
        list_file["holders"] = holders;
        let file = root.join(&taken[2].0.name).join(LIST);
        fs::write(file, list_file.to_string()).unwrap();
        assert_eq!(read(book.path(), &all, 1).unwrap(), taken[2].1);
    }
}

// For acceptance: tools/check-neo-copy.js --snapshots <library> <book> <folder>
//   NEOFLASH_COPY=<folder>/<book> NEOFLASH_NAMES=<its output> cargo test versions_match -- --ignored
#[test]
#[ignore = "needs a copy and the output of tools/check-neo-copy.js"]
fn versions_match_what_neo_put_together() {
    let var = |name| std::env::var_os(name).expect("both variables are set");
    let book = std::path::PathBuf::from(var("NEOFLASH_COPY"));
    let printed = fs::read_to_string(var("NEOFLASH_NAMES")).unwrap();
    let theirs = printed
        .lines()
        .filter_map(|l| l.strip_prefix("NEO snapshot\t"));
    let theirs: Vec<Value> = theirs.map(|l| serde_json::from_str(l).unwrap()).collect();
    let all = list(&book).unwrap();
    assert!(theirs.len() > 1);
    assert_eq!(all.len(), theirs.len());
    for (at, neo) in theirs.iter().enumerate() {
        assert_eq!(all[at].name, neo["name"]);
        let own = read(&book, &all, at).unwrap();
        let chapters = own
            .order
            .iter()
            .map(|id| serde_json::json!([id, own.texts[id]]));
        assert_eq!(Value::Array(chapters.collect()), neo["chapters"]);
        assert_eq!(Value::Object(own.titles), neo["titles"]);
        assert_eq!(Value::Object(own.kinds), neo["kinds"]);
    }
}
