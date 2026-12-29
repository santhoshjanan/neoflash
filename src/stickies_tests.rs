use super::*;
use crate::{
    chapters::fault,
    shelf::tests::{Desk, imported, read},
};
use serde_json::json;
use std::fs;
use tempfile::{TempDir, tempdir};

const FILE: &str = "stickies.json";
const NEO: &str = r#"[
  { "id": "s-1", "chapterId": "c1", "text": "Check the tide", "resolved": false, "colour": "red" },
  { "id": "s-2", "chapterId": "c2", "text": "Done", "resolved": true },
  7
]"#;

fn nothing(_: &Path) -> io::Result<()> {
    Ok(())
}
fn with(data: &str) -> TempDir {
    let book = tempdir().unwrap();
    fs::write(book.path().join(FILE), data).unwrap();
    book
}
fn stored(book: &TempDir) -> String {
    fs::read_to_string(book.path().join(FILE)).unwrap()
}
fn value(book: &TempDir) -> Value {
    serde_json::from_str(&stored(book)).unwrap()
}
fn note(id: &str, chapter: &str, text: &str) -> Sticky {
    Sticky(json!({ "id": id, "chapterId": chapter, "text": text, "resolved": false }))
}
fn put(sticky: Sticky) -> Edit {
    Edit::Put {
        at: usize::MAX,
        sticky,
    }
}
fn pages(all: &[(&str, &[&str])]) -> Vec<(String, Vec<String>)> {
    let owned = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect();
    all.iter()
        .map(|(c, ids)| (c.to_string(), owned(ids)))
        .collect()
}
fn paired(all: &[Sticky], on: &[(&str, &[&str])]) -> Paired {
    let mut n = 0;
    pair(all, &pages(on), &mut || {
        n += 1;
        format!("s-new{n}")
    })
}

#[test]
fn a_list_from_neo_is_read() {
    let book = with(NEO);
    let all = list(book.path()).unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].id(), "s-1");
    assert_eq!(all[0].chapter(), Some("c1"));
    assert_eq!(all[0].text(), "Check the tide");
    assert!(!all[0].resolved() && all[1].resolved());
    assert_eq!(stored(&book), NEO);
}
#[test]
fn a_new_note_has_neo_s_form_and_goes_last() {
    let book = with(NEO);
    let new = put(Sticky::new("s-3", "c1"));
    change(book.path(), &[new], &mut nothing).unwrap();
    let all = value(&book);
    let wanted = json!({ "id": "s-3", "chapterId": "c1", "text": "", "resolved": false });
    assert_eq!(all[3], wanted);
    assert_eq!(all[0]["colour"], "red");
}
#[test]
fn a_change_is_undone_as_it_was() {
    let book = with(NEO);
    let before = value(&book);
    let mut edited = list(book.path()).unwrap().remove(0);
    edited.0["text"] = "Ask the harbour".into();
    let edits = [put(edited), Edit::Drop { id: "s-2".into() }];
    let back = undo(book.path(), &edits).unwrap();
    assert_eq!(value(&book), before, "asking writes nothing");
    assert_eq!(change(book.path(), &edits, &mut nothing).unwrap(), back);
    assert_eq!(value(&book)[0]["text"], "Ask the harbour");
    assert_eq!(value(&book)[0]["colour"], "red");
    change(book.path(), &back, &mut nothing).unwrap();
    assert_eq!(value(&book), before);
    // What is so already is not written again.
    let mut writes = 0;
    let mut count = |_: &Path| {
        writes += 1;
        Ok(())
    };
    let same = [put(list(book.path()).unwrap().remove(0))];
    assert_eq!(change(book.path(), &same, &mut count).unwrap(), []);
    assert_eq!(writes, 0);
}
#[test]
fn a_copied_flag_gets_its_own_note() {
    let all = [note("s-1", "c1", "Words")];
    let found = paired(&all, &[("c1", &["s-1"]), ("c2", &["s-1"])]);
    assert_eq!(found.flags, [("c2".to_string(), 0, "s-new1".to_string())]);
    assert_eq!(found.edits, [put_at(1, note("s-new1", "c2", "Words"))]);
}
fn put_at(at: usize, sticky: Sticky) -> Edit {
    Edit::Put { at, sticky }
}
#[test]
fn a_moved_flag_belongs_to_its_new_chapter() {
    let mut known = note("s-1", "c1", "Words");
    known.0["colour"] = "red".into();
    let found = paired(std::slice::from_ref(&known), &[("c2", &["s-1"])]);
    known.0["chapterId"] = "c2".into();
    assert_eq!(found.edits, [put_at(0, known)]);
    assert!(found.flags.is_empty());
}
#[test]
fn a_flag_without_a_note_gets_an_empty_one() {
    let found = paired(&[], &[("c1", &["s-9", ""])]);
    assert_eq!(found.edits, [put_at(0, note("s-9", "c1", ""))]);
}
#[test]
fn a_note_without_a_flag_stays() {
    let all = [note("s-1", "c1", "Words")];
    assert_eq!(paired(&all, &[("c1", &[])]), Paired::default());
}
#[test]
fn opening_a_book_writes_no_list() {
    let desk = Desk::new();
    let (mut app, owner, dir) = imported(&desk);
    let book = dir.join("book-salt");
    let flag =
        "<p>One <span class=\"ph-mark\" data-sid=\"s-9\" contenteditable=\"false\">⚑</span></p>";
    fs::write(book.join("chapters/c1.html"), flag).unwrap();
    read(&mut app, owner, "book-salt");
    assert!(!book.join(FILE).exists());
    assert!(list(tempdir().unwrap().path()).unwrap().is_empty());
}
#[test]
fn a_damaged_list_is_kept() {
    let book = with("{ not a list");
    let said = list(book.path()).unwrap_err().to_string();
    assert_eq!(said, "Sticky notes cannot be read.");
    let new = [put(Sticky::new("s-3", "c1"))];
    assert!(change(book.path(), &new, &mut nothing).is_err());
    assert_eq!(stored(&book), "{ not a list");
}
#[test]
fn a_failed_write_changes_nothing() {
    let new = [put(Sticky::new("s-3", "c1"))];
    let mut failed = 0;
    for step in 0.. {
        let book = with(NEO);
        fault::stop_at(step, false);
        let done = change(book.path(), &new, &mut nothing);
        if fault::clear() {
            assert!(done.is_err());
            // Only the last step comes after the new list is in its place.
            let now = stored(&book);
            assert!(now == NEO || now.contains("s-3"), "{step}: {now}");
            failed += 1;
        } else {
            done.unwrap();
            break;
        }
    }
    assert!(failed > 2);
}
