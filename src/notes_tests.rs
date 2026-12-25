use super::*;
use tempfile::{TempDir, tempdir};

fn nothing(_: &Path) -> io::Result<()> {
    Ok(())
}
fn with(files: &[(&str, &str)]) -> TempDir {
    let book = tempdir().unwrap();
    for (name, data) in files {
        fs::write(book.path().join(name), data).unwrap();
    }
    book
}
fn stored(book: &TempDir) -> Vec<(String, String)> {
    let all = fs::read_dir(book.path()).unwrap().map(|file| {
        let file = file.unwrap();
        let name = file.file_name().into_string().unwrap();
        (name, fs::read_to_string(file.path()).unwrap())
    });
    let mut all: Vec<_> = all.collect();
    all.sort();
    all
}
fn pairs(all: &[(&str, &str)]) -> Vec<(String, String)> {
    let all = all.iter().map(|(a, b)| ((*a).into(), (*b).into()));
    all.collect()
}
fn beside(name: &str) -> Kept {
    Kept::Beside(name.into())
}

#[test]
fn each_page_is_the_file_that_neo_gives_it() {
    let book = with(&[
        ("notes.html", "<p>Tide</p>"),
        ("notes-c1.html", "<p>മഴ</p>"),
    ]);
    let one = Page::Chapter("c1".into());
    assert_eq!(read(book.path(), &Page::Book).unwrap(), "<p>Tide</p>");
    assert_eq!(read(book.path(), &one).unwrap(), "<p>മഴ</p>");
    assert_eq!(read(book.path(), &Page::Chapter("c2".into())).unwrap(), "");
    // Only this page changes.
    let new = "<p>മഴ പെയ്തു</p>";
    let kept = write(book.path(), &one, new, "<p>മഴ</p>", &mut nothing);
    assert_eq!(kept.unwrap(), Kept::Done);
    let want = pairs(&[("notes-c1.html", new), ("notes.html", "<p>Tide</p>")]);
    assert_eq!(stored(&book), want);
}
#[test]
fn a_page_without_a_word_makes_no_file() {
    let book = with(&[]);
    let page = Page::Chapter("c1".into());
    for blank in ["", "<p><br></p>"] {
        write(book.path(), &page, blank, "", &mut nothing).unwrap();
        assert_eq!(stored(&book), []);
    }
    // One that had words can be emptied.
    write(book.path(), &page, "<p>a</p>", "", &mut nothing).unwrap();
    write(book.path(), &page, "<p><br></p>", "<p>a</p>", &mut nothing).unwrap();
    assert_eq!(stored(&book), pairs(&[("notes-c1.html", "<p><br></p>")]));
}
#[test]
fn both_versions_are_kept_as_in_neo() {
    let book = with(&[("notes.html", "<p>theirs</p>")]);
    let save = |html: &str, expected: &str| {
        write(book.path(), &Page::Book, html, expected, &mut nothing).unwrap()
    };
    assert_eq!(save("<p>mine</p>", "<p>old</p>"), beside("notes.html.bak"));
    let first = [
        ("notes.html", "<p>mine</p>"),
        ("notes.html.bak", "<p>theirs</p>"),
    ];
    assert_eq!(stored(&book), pairs(&first));
    // The same words again need no second copy, and other words get their own.
    fs::write(book.path().join("notes.html"), "<p>theirs</p>").unwrap();
    assert_eq!(save("<p>mine</p>", "<p>old</p>"), beside("notes.html.bak"));
    assert_eq!(stored(&book), pairs(&first));
    fs::write(book.path().join("notes.html"), "<p>more</p>").unwrap();
    assert_eq!(save("<p>mine</p>", "<p>old</p>"), beside("notes.html.bak2"));
    assert_eq!(stored(&book).len(), 3);
    // Nothing is lost here, so nothing is kept.
    for now in ["<p>old</p>", "<p>new</p>", "<p><br></p>", "<p>&nbsp;</p>"] {
        fs::write(book.path().join("notes.html"), now).unwrap();
        assert_eq!(save("<p>new</p>", "<p>old</p>"), Kept::Done, "{now}");
    }
    assert_eq!(stored(&book).len(), 3);
    // A picture, a lone sign and a flag are something.
    for (now, name) in [
        ("<p><img src=\"a\"></p>", ".bak3"),
        ("<p>—</p>", ".bak4"),
        ("<p><span class=\"ph-mark\">Ask</span></p>", ".bak5"),
    ] {
        fs::write(book.path().join("notes.html"), now).unwrap();
        let kept = save("<p>new</p>", "<p>old</p>");
        assert_eq!(kept, beside(&format!("notes.html{name}")));
    }
}
#[test]
fn a_kept_version_is_never_written_over() {
    let book = with(&[("notes.html", "<p>theirs</p>")]);
    // It cannot be read as text, but it is there.
    fs::write(book.path().join("notes.html.bak"), b"\xff").unwrap();
    fs::create_dir(book.path().join("notes.html.bak2")).unwrap();
    let kept = write(book.path(), &Page::Book, "<p>a</p>", "", &mut nothing);
    assert_eq!(kept.unwrap(), beside("notes.html.bak3"));
    assert_eq!(
        fs::read(book.path().join("notes.html.bak")).unwrap(),
        b"\xff"
    );
}
#[test]
fn a_page_that_cannot_be_read_is_not_an_empty_one() {
    let refused = |book: &TempDir| {
        assert!(read(book.path(), &Page::Book).is_err());
        let kept = write(book.path(), &Page::Book, "<p>a</p>", "", &mut nothing);
        assert!(kept.is_err());
    };
    let book = with(&[]);
    fs::write(book.path().join("notes.html"), b"<p>\xff</p>").unwrap();
    refused(&book);
    assert_eq!(
        fs::read(book.path().join("notes.html")).unwrap(),
        b"<p>\xff</p>"
    );
    // iCloud leaves a stand-in where the page was.
    let book = with(&[(".notes.html.icloud", "stand-in")]);
    refused(&book);
    assert_eq!(stored(&book).len(), 1);
    let book = with(&[]);
    fs::create_dir(book.path().join("notes.html")).unwrap();
    refused(&book);
    // The book itself is gone.
    let book = with(&[]);
    let gone = book.path().join("book");
    assert!(read(&gone, &Page::Book).is_err());
}
#[test]
fn a_failed_write_changes_nothing() {
    for step in 0.. {
        let book = with(&[("notes.html", "<p>theirs</p>")]);
        let mut left = step;
        let kept = write(book.path(), &Page::Book, "<p>a</p>", "", &mut |_| {
            left -= 1;
            if left < 0 {
                return Err(io::Error::other("stopped"));
            }
            Ok(())
        });
        let now = stored(&book);
        let has = |words: &str| now.iter().any(|(_, data)| data == words);
        assert!(has("<p>theirs</p>"), "{step}: {now:?}");
        if kept.is_ok() {
            assert!(step >= 8 && has("<p>a</p>"), "{step}: {now:?}");
            break;
        }
        // Only its last step comes after the page is in place.
        assert!(step == 7 || !has("<p>a</p>"), "{step}: {now:?}");
    }
}
#[test]
fn a_page_outside_the_book_is_refused() {
    let root = with(&[]);
    let book = root.path().join("book");
    fs::create_dir(&book).unwrap();
    for id in ["../x", "a/b", "a\\b", "", ".."] {
        let page = Page::Chapter(id.into());
        assert!(read(&book, &page).is_err(), "{id}");
        let kept = write(&book, &page, "<p>a</p>", "", &mut nothing);
        assert!(kept.is_err(), "{id}");
    }
    assert_eq!(fs::read_dir(&book).unwrap().count(), 0);
}
#[test]
fn a_read_only_page_says_which_file_it_is() {
    let book = with(&[("notes.html", "<p>a</p>")]);
    let file = book.path().join("notes.html");
    let lock = |on| {
        let mut may = fs::metadata(&file).unwrap().permissions();
        may.set_readonly(on);
        fs::set_permissions(&file, may).unwrap();
    };
    lock(true);
    let kept = write(
        book.path(),
        &Page::Book,
        "<p>b</p>",
        "<p>a</p>",
        &mut nothing,
    );
    lock(false);
    assert_eq!(kept.unwrap_err().to_string(), "notes.html is read-only.");
}
