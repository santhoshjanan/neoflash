use super::*;
use crate::{
    neo::tests::put,
    shelf::tests::{Desk, imported, open, read, type_in},
    zip::tests::unpack,
};
use std::fs;

// A copy of a library with its book on the page, and a folder to export into.
fn writing(desk: &Desk) -> (App, PathBuf, PathBuf) {
    let (mut app, id, library) = imported(desk);
    read(&mut app, id, "book-salt");
    let out = desk.root.path().join("out");
    fs::create_dir(&out).unwrap();
    (app, library, out)
}
fn begin(app: &mut App, kind: Kind, to: &Path) -> Option<Job> {
    app.begin_export(kind, |_, _| Some(to.to_owned()))
}
fn finish(app: &mut App, job: Job) {
    let result = job.run();
    let _ = app.update(Msg::Exported(result));
}
fn words(file: &Path, part: &str) -> String {
    let all = unpack(&fs::read(file).unwrap());
    let found = all.iter().filter(|(name, _)| name.starts_with(part));
    found
        .map(|(_, body)| String::from_utf8_lossy(body).into_owned())
        .collect()
}
fn inside(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(dir).unwrap();
    let mut names: Vec<_> = entries
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn the_newest_words_are_exported() {
    let desk = Desk::new();
    let (mut app, _, out) = writing(&desk);
    for (kind, file, part) in [
        (Kind::Epub, "a.epub", "OEBPS/ch"),
        (Kind::Word, "a.docx", "word/document"),
    ] {
        type_in(&mut app, "Freshly typed. ");
        assert!(app.dirty);
        let to = out.join(file);
        let job = begin(&mut app, kind, &to).unwrap();
        assert!(!app.dirty && app.exporting);
        finish(&mut app, job);
        assert!(words(&to, part).contains("Freshly typed."));
        assert!(!app.exporting && app.refused.is_none());
        assert_eq!(app.said.as_deref(), Some(&format!("Exported · {file}")[..]));
    }
    // The book can still be written and saved.
    type_in(&mut app, "After. ");
    assert!(app.save_book() && !app.dirty);
}
#[test]
fn an_epub_number_is_written_once() {
    let desk = Desk::new();
    let (mut app, library, out) = writing(&desk);
    let number = || {
        let data = fs::read(library.join("book-salt/book.json")).unwrap();
        let meta: serde_json::Value = serde_json::from_slice(&data).unwrap();
        meta["uuid"].as_str().map(str::to_owned)
    };
    assert_eq!(number(), None);
    let job = begin(&mut app, Kind::Word, &out.join("a.docx")).unwrap();
    finish(&mut app, job);
    assert_eq!(number(), None);
    let job = begin(&mut app, Kind::Epub, &out.join("a.epub")).unwrap();
    finish(&mut app, job);
    let first = number().unwrap();
    assert!(words(&out.join("a.epub"), "OEBPS/content.opf").contains(&first));
    let job = begin(&mut app, Kind::Epub, &out.join("a.epub")).unwrap();
    finish(&mut app, job);
    assert_eq!(number(), Some(first));
}
#[test]
fn a_failed_export_keeps_the_old_file() {
    let desk = Desk::new();
    let (mut app, _, out) = writing(&desk);
    let to = out.join("a.epub");
    fs::write(&to, "old").unwrap();
    for stage in ["make", "write", "replace"] {
        let job = begin(&mut app, Kind::Epub, &to).unwrap();
        let result = job.run_with(&mut |at| {
            if at == stage {
                return Err(io::Error::other("no room"));
            }
            Ok(())
        });
        let _ = app.update(Msg::Exported(result));
        assert_eq!(
            app.refused.as_deref(),
            Some("Not exported · no room"),
            "{stage}"
        );
        assert_eq!(fs::read(&to).unwrap(), b"old", "{stage}");
        assert_eq!(inside(&out), ["a.epub"], "{stage}");
    }
}
#[test]
fn a_folder_that_refuses_is_said_so() {
    let desk = Desk::new();
    let (mut app, _, out) = writing(&desk);
    let job = begin(&mut app, Kind::Word, &out.join("a.docx")).unwrap();
    let result = job.run_with(&mut |_| Err(io::ErrorKind::PermissionDenied.into()));
    // Said also to someone who has left the page by then.
    let _ = app.update(Msg::Shelf);
    let _ = app.update(Msg::Exported(result));
    let why = "Not exported · NeoFlash cannot write in this folder. Choose another folder.";
    assert_eq!(app.said.as_deref(), Some(why));
    assert!(inside(&out).is_empty());
}
#[test]
fn the_file_is_made_away_from_the_window() {
    let desk = Desk::new();
    let (mut app, _, out) = writing(&desk);
    let to = out.join("a.docx");
    drop(app.export_to(Kind::Word, |_, _| None));
    assert!(!app.exporting);
    // The work is handed over, and nothing is written until it is run.
    drop(app.export_to(Kind::Word, |_, _| Some(to.clone())));
    assert!(app.exporting && !to.exists());
    // Nothing else is started meanwhile.
    assert!(begin(&mut app, Kind::Epub, &out.join("a.epub")).is_none());
    assert_eq!(Kind::Epub.window(), ("Export as EPUB", "EPUB book"));
    assert_eq!(Kind::Word.window(), ("Export as Word", "Word document"));
}
#[test]
fn the_thread_brings_the_file_back() {
    use std::{future::Future, task};
    let desk = Desk::new();
    let (mut app, _, out) = writing(&desk);
    let job = begin(&mut app, Kind::Word, &out.join("a.docx")).unwrap();
    let mut made = std::pin::pin!(away(job));
    let mut waits = task::Context::from_waker(task::Waker::noop());
    let file = loop {
        match made.as_mut().poll(&mut waits) {
            task::Poll::Ready(file) => break file,
            task::Poll::Pending => std::thread::yield_now(),
        }
    };
    assert_eq!(file, Ok(out.join("a.docx")));
}
#[test]
fn a_book_that_cannot_be_read_is_not_exported() {
    let desk = Desk::new();
    let (mut app, library, out) = writing(&desk);
    fs::write(library.join("book-salt/book.json"), "not a book").unwrap();
    assert!(begin(&mut app, Kind::Word, &out.join("a.docx")).is_none());
    let why = app.refused.unwrap();
    assert!(why.starts_with("Not exported · "), "{why}");
    assert!(!app.exporting && inside(&out).is_empty());
}
#[cfg(windows)]
#[test]
fn a_file_open_elsewhere_is_said_so() {
    use std::os::windows::fs::OpenOptionsExt;
    let desk = Desk::new();
    let (mut app, _, out) = writing(&desk);
    let to = out.join("The-Seawall.docx");
    fs::write(&to, "old").unwrap();
    // As Word holds it: others may read, and no more.
    let held = fs::OpenOptions::new().read(true).share_mode(1).open(&to);
    let job = begin(&mut app, Kind::Word, &to).unwrap();
    assert_eq!(
        job.run().unwrap_err(),
        "Not exported · Close The-Seawall.docx in the other program and try again."
    );
    drop(held);
    assert_eq!(fs::read(&to).unwrap(), b"old");
}
#[test]
fn a_library_is_never_overwritten() {
    let desk = Desk::new();
    let (mut app, library, out) = writing(&desk);
    // Another library, which this window does not know.
    let other = out.join("Elsewhere");
    fs::create_dir(&other).unwrap();
    fs::write(other.join("library.json"), "{}").unwrap();
    let book = library.join("book-salt/book.json");
    let before = fs::read(&book).unwrap();
    for to in [
        book.clone(),
        library.join("book-salt/chapters/a.epub"),
        library.join("a.epub"),
        other.join("a.epub"),
    ] {
        assert!(begin(&mut app, Kind::Epub, &to).is_none(), "{to:?}");
        assert_eq!(
            app.refused.as_deref(),
            Some("Not exported · That folder is inside a library. Choose another folder."),
            "{to:?}"
        );
        assert!(!app.exporting);
    }
    assert_eq!(fs::read(&book).unwrap(), before);
}
// NeoFlash's own folder holds its library, and is where exports go first.
#[test]
fn the_folder_beside_a_library_is_not_in_it() {
    let desk = Desk::new();
    let (mut app, library, _) = writing(&desk);
    let beside = library.parent().unwrap().join("a.epub");
    let job = begin(&mut app, Kind::Epub, &beside).expect("refused");
    finish(&mut app, job);
    assert!(beside.is_file() && app.refused.is_none());
}
#[test]
fn names_keep_malayalam() {
    assert_eq!(name("കടൽ The Seawall"), "കടൽ-The-Seawall");
    // A chillu made with a joiner, and a vowel sign with a virama.
    assert_eq!(name("അവന്\u{200d} വന്നു"), "അവന്\u{200d}-വന്നു");
    assert_eq!(
        name("  Salt & Cedar: 2 -- \"Again\"? "),
        "Salt-Cedar-2-Again"
    );
    assert_eq!(name("a/b\\c.d"), "abcd");
    assert_eq!(name("?!… — \u{200d}"), "Untitled");
    assert_eq!(name(""), "Untitled");
    assert_eq!(name(&"മ".repeat(200)).chars().count(), 80);
}
#[test]
fn the_window_is_given_a_name_and_a_folder() {
    let desk = Desk::new();
    let (mut app, _, out) = writing(&desk);
    let home = desk.root.path().join("home");
    app.own_home = Some(home.clone());
    let mut asked = None;
    let mut ask = |app: &mut App, to: Option<PathBuf>| {
        let job = app.begin_export(Kind::Word, |dir, name| {
            asked = Some((dir.to_owned(), name.to_owned()));
            to
        });
        (asked.take().unwrap(), job)
    };
    // A name without the right ending gets it.
    let (first, job) = ask(&mut app, Some(out.join("draft")));
    assert_eq!(first, (home.clone(), "Salt-and-Cedar.docx".into()));
    assert!(home.is_dir());
    finish(&mut app, job.unwrap());
    assert_eq!(inside(&out), ["draft.docx"]);
    // The next time the window opens where the last export went, also after a restart.
    let (next, _) = ask(&mut app, None);
    assert_eq!(next.0, out);
    drop(app);
    let mut app = desk.launch();
    let id = app.library.copies().next().unwrap().0;
    read(&mut app, id, "book-salt");
    assert_eq!(ask(&mut app, None).0.0, out);
    // A file that the window could not have asked about is not replaced.
    fs::write(out.join("notes.epub"), "old").unwrap();
    assert!(begin(&mut app, Kind::Epub, &out.join("notes")).is_none());
    assert_eq!(
        app.refused.as_deref(),
        Some("Not exported · notes.epub is already there. Choose it in the window to replace it.")
    );
}
#[test]
fn leaving_the_window_changes_nothing() {
    let desk = Desk::new();
    let (mut app, _, out) = writing(&desk);
    assert!(app.begin_export(Kind::Epub, |_, _| None).is_none());
    assert!(!app.exporting && app.said.is_none() && app.refused.is_none());
    assert!(inside(&out).is_empty());
}
#[test]
fn an_empty_book_says_so() {
    let desk = Desk::new();
    let (mut app, id, library) = imported(&desk);
    put(
        &library,
        "book-none/book.json",
        r#"{"id":"book-none","title":"None","chapterOrder":[]}"#,
    );
    read(&mut app, id, "book-none");
    let to = desk.root.path().join("none.docx");
    let job = begin(&mut app, Kind::Word, &to).unwrap();
    finish(&mut app, job);
    assert_eq!(
        app.refused.as_deref(),
        Some("Not exported · There’s nothing in this book to export yet.")
    );
    assert!(!to.exists());
}
#[test]
fn closing_waits_for_the_export() {
    let desk = Desk::new();
    let (mut app, _, out) = writing(&desk);
    let job = begin(&mut app, Kind::Word, &out.join("a.docx")).unwrap();
    let _ = app.update(Msg::Close);
    assert!(app.closing);
    finish(&mut app, job);
    assert!(out.join("a.docx").is_file() && !app.exporting);
}
#[test]
fn the_menu_has_export_only_in_a_book() {
    let desk = Desk::new();
    let (mut app, _, out) = writing(&desk);
    let file = |app: &App| -> Vec<&str> {
        app.items(menu::Menu::File)
            .into_iter()
            .map(|item| item.label)
            .collect()
    };
    let both = ["&Export as EPUB…", "Export as &Word…"];
    let has = |app: &App| both.map(|label| file(app).contains(&label));
    let all = file(&app);
    let at = all.iter().position(|label| *label == both[0]).unwrap();
    assert_eq!(all[at + 1..at + 3], ["Export as &Word…", "&Goals…"]);
    // One export at a time.
    let job = begin(&mut app, Kind::Word, &out.join("a.docx")).unwrap();
    assert_eq!(has(&app), [false, false]);
    finish(&mut app, job);
    assert_eq!(has(&app), [true, true]);
    let _ = app.update(Msg::Notes(notes_page::Act::Open));
    assert_eq!(has(&app), [false, false]);
    let _ = app.update(Msg::Shelf);
    assert_eq!(has(&app), [false, false]);
    open(&mut app, &desk.file("one.txt", "text"));
    assert_eq!(has(&app), [false, false]);
}
