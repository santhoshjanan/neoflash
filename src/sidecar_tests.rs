use super::*;
use tempfile::tempdir;

#[test]
fn what_an_interrupted_write_left_is_read() {
    let book = tempdir().unwrap();
    assert!(read(book.path(), "a.json", "No.").unwrap().is_empty());
    fs::write(book.path().join("a.json.bak"), "[1]").unwrap();
    assert_eq!(read(book.path(), "a.json", "No.").unwrap(), [1]);
    fs::write(book.path().join("a.json.tmp"), "[2]").unwrap();
    assert_eq!(read(book.path(), "a.json", "No.").unwrap(), [2]);
    fs::write(book.path().join("a.json"), "{}").unwrap();
    let said = read(book.path(), "a.json", "No.").unwrap_err();
    assert_eq!(said.to_string(), "No.");
}
