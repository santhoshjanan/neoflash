use super::*;
use crate::neo::tests::{listing, neo_library, put};
use tempfile::tempdir;

fn run(source: &Path, destination: &Path) -> io::Result<()> {
    copy(source, destination, &AtomicBool::new(false))
}
// The copy without NeoFlash's own mark.
pub fn copied(dir: &Path) -> crate::neo::tests::Listing {
    let mut all = listing(dir);
    assert!(all.remove(Path::new(MARK)).is_some(), "no mark");
    all
}
fn entries(dir: &Path) -> Vec<String> {
    let all = fs::read_dir(dir).unwrap();
    all.map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect()
}
#[cfg(windows)]
pub fn junction(link: &Path, target: &Path) {
    let done = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .args([link, target])
        .output()
        .unwrap();
    assert!(done.status.success());
}

#[test]
fn a_copy_is_complete_and_the_original_is_untouched() {
    let root = tempdir().unwrap();
    let source = neo_library(root.path());
    put(&source, "book-salt/book.json.tmp", "half");
    put(&source, "book-salt/chapters/മഴ.html", "<p>മഴ</p>");
    let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_500_000_000);
    let file = File::options()
        .write(true)
        .open(source.join("notes from me.dat"))
        .unwrap();
    file.set_modified(old).unwrap();
    drop(file);
    let before = listing(&source);
    assert!(before[Path::new("book-sea/chapters")].is_none());
    let to = root.path().join("copies/deep/NEO Library");
    run(&source, &to).unwrap();
    assert!(copied(&to) == before);
    assert!(listing(&source) == before);
    assert_eq!(entries(to.parent().unwrap()), ["NEO Library"]);
}
#[test]
fn a_damaged_library_is_copied_as_it_is() {
    let root = tempdir().unwrap();
    let source = neo_library(root.path());
    put(&source, "library.json", [b'{', 0, 255]);
    let to = root.path().join("copy");
    run(&source, &to).unwrap();
    assert_eq!(fs::read(to.join("library.json")).unwrap(), [b'{', 0, 255]);
}
#[test]
fn a_copy_never_overlaps_the_original() {
    let root = tempdir().unwrap();
    let source = neo_library(root.path());
    let before = listing(root.path());
    let mut wrong = vec![
        source.clone(),
        source.join("copy"),
        source.join("book-salt/deep/copy"),
        source.join("book-salt/../copy"),
        root.path().to_owned(),
    ];
    if cfg!(windows) {
        wrong.push(root.path().join("neo LIBRARY/copy"));
    }
    for to in wrong {
        let error = run(&source, &to).unwrap_err().to_string();
        assert_eq!(
            error, "Choose a place outside the original library.",
            "{to:?}"
        );
    }
    assert!(listing(root.path()) == before);
    #[cfg(windows)]
    {
        let link = root.path().join("link");
        junction(&link, &source);
        assert!(run(&source, &link.join("copy")).is_err());
        assert!(run(&link, &source.join("copy")).is_err());
        assert!(listing(&source) == listing(&link) && !source.join("copy").exists());
    }
}
#[test]
fn an_existing_folder_is_never_replaced() {
    let root = tempdir().unwrap();
    let source = neo_library(root.path());
    let parent = root.path().join("copies");
    assert_eq!(proposal(&source, &parent), parent.join("NEO Library"));
    put(&parent, "NEO Library/mine.txt", "mine");
    put(&parent, "NEO Library 2", "a file");
    assert_eq!(proposal(&source, &parent), parent.join("NEO Library 3"));
    assert!(run(&source, &parent.join("NEO Library")).is_err());

    let to = parent.join("late");
    let error = copy_with(&source, &to, &AtomicBool::new(false), &mut |stage| {
        if stage == Stage::Verified {
            put(&to, "mine.txt", "mine");
        }
        Ok(())
    });
    assert!(error.unwrap_err().to_string().contains("already"));
    assert_eq!(entries(&to), ["mine.txt"]);
    assert_eq!(entries(&parent).len(), 3);
}
#[test]
fn a_failure_at_any_stage_leaves_nothing_behind() {
    let root = tempdir().unwrap();
    let source = neo_library(root.path());
    let before = listing(&source);
    let parent = root.path().join("copies");
    let to = parent.join("NEO Library");
    for fail in [
        Stage::Listed,
        Stage::Copied,
        Stage::Compared,
        Stage::Verified,
    ] {
        let error = copy_with(&source, &to, &AtomicBool::new(false), &mut |stage| {
            if stage == fail {
                Err(io::Error::other("disk full"))
            } else {
                Ok(())
            }
        });
        assert_eq!(error.unwrap_err().to_string(), "disk full", "{fail:?}");
        assert!(!parent.exists() || entries(&parent).is_empty(), "{fail:?}");
        assert!(listing(&source) == before);
    }
    run(&source, &to).unwrap();
    assert!(copied(&to) == before);
}
#[test]
fn a_library_that_changes_while_copying_is_refused() {
    let root = tempdir().unwrap();
    let source = neo_library(root.path());
    let parent = root.path().join("copies");
    type Change = fn(&Path);
    let changes: [Change; 4] = [
        |dir| drop(put(dir, "book-salt/chapters/c1.html", "<p>More words.</p>")),
        |dir| drop(put(dir, "book-new/book.json", "{}")),
        |dir| fs::remove_file(dir.join("library.json")).unwrap(),
        |dir| fs::remove_dir_all(dir.join("book-sea")).unwrap(),
    ];
    for change in changes {
        fs::remove_dir_all(&source).unwrap();
        neo_library(root.path());
        let mut changed = false;
        let error = copy_with(
            &source,
            &parent.join("copy"),
            &AtomicBool::new(false),
            &mut |stage| {
                if stage == Stage::Copied && !changed {
                    changed = true;
                    change(&source);
                }
                Ok(())
            },
        );
        assert_eq!(
            error.unwrap_err().to_string(),
            "The library changed while it was being copied. Close NEO, then Retry."
        );
        assert!(entries(&parent).is_empty());
    }
    // Same size and time, different words: found by comparing every byte.
    fs::remove_dir_all(&source).unwrap();
    neo_library(root.path());
    let file = source.join("book-rain/chapters/c1.html");
    let error = copy_with(
        &source,
        &parent.join("copy"),
        &AtomicBool::new(false),
        &mut |stage| {
            if stage == Stage::Compared {
                let time = fs::metadata(&file)?.modified()?;
                let mut data = fs::read(&file)?;
                data.reverse();
                fs::write(&file, data)?;
                File::options()
                    .write(true)
                    .open(&file)?
                    .set_modified(time)?;
            }
            Ok(())
        },
    );
    assert!(error.unwrap_err().to_string().contains("changed while"));
    assert!(entries(&parent).is_empty());
}
#[test]
fn cloud_only_files_are_never_copied_as_empty() {
    for (name, windows, mac) in [
        ("a", 0x1000, 0),
        ("a", 0x4_0000, 0),
        ("a", 0x40_0020, 0),
        ("a", 0, 0x4000_0000),
        (".book.json.icloud", 0, 0),
    ] {
        assert!(away(name, windows, mac), "{name} {windows:x} {mac:x}");
    }
    assert!(!away("book.json", 0x20, 0) && !away("notes.icloud.html", 0x8_0020, 0x40));

    let root = tempdir().unwrap();
    let source = neo_library(root.path());
    put(&source, "book-salt/.book.json.icloud", "stand-in");
    let error = run(&source, &root.path().join("copy")).unwrap_err();
    assert_eq!(
        error.to_string(),
        "Some files are not on this computer yet. Make the folder available offline, then Retry."
    );
    assert!(!root.path().join("copy").exists());
}
#[cfg(windows)]
#[test]
fn links_are_refused_not_followed() {
    let root = tempdir().unwrap();
    let source = neo_library(root.path());
    let other = root.path().join("other");
    put(&other, "private.txt", "private");
    junction(&source.join("book-link"), &other);
    let error = run(&source, &root.path().join("copy")).unwrap_err();
    assert!(error.to_string().contains("book-link"));
    assert!(!root.path().join("copy").exists());
    assert_eq!(entries(&other), ["private.txt"]);
}
#[test]
fn cancel_stops_and_cleans_up() {
    let root = tempdir().unwrap();
    let source = neo_library(root.path());
    let parent = root.path().join("copies");
    for (stop, copied) in [
        (Stage::Copied, 1),
        (Stage::Compared, 13),
        (Stage::Verified, 13),
    ] {
        let cancel = AtomicBool::new(false);
        let mut files = 0;
        let error = copy_with(&source, &parent.join("copy"), &cancel, &mut |stage| {
            files += usize::from(stage == Stage::Copied);
            if stage == stop {
                cancel.store(true, Ordering::Relaxed);
            }
            Ok(())
        })
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::Interrupted, "{stop:?}");
        assert!(files >= copied && (stop != Stage::Copied || files == 1));
        assert!(entries(&parent).is_empty());
    }
}
#[test]
fn a_file_that_cannot_be_read_is_named() {
    let root = tempdir().unwrap();
    let source = neo_library(root.path());
    assert!(run(&root.path().join("nowhere"), &root.path().join("copy")).is_err());
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        let held = File::options()
            .read(true)
            .share_mode(0)
            .open(source.join("book-salt/cover-1.png"))
            .unwrap();
        let error = run(&source, &root.path().join("copy")).unwrap_err();
        assert!(error.to_string().contains("cover-1.png"), "{error}");
        drop(held);
    }
    run(&source, &root.path().join("copy")).unwrap();
}
#[test]
fn copies_go_to_the_home_folder() {
    let path = |p: &str| Some(PathBuf::from(p));
    assert_eq!(
        place(path("a"), path("b")).unwrap(),
        Path::new("a").join("NeoFlash")
    );
    assert_eq!(
        place(None, path("b")).unwrap(),
        Path::new("b").join("NeoFlash")
    );
    assert!(place(None, None).is_err());
}
#[test]
fn a_file_held_for_a_moment_is_tried_again() {
    let tries = std::cell::Cell::new(0);
    let step = |kind, until| {
        tries.set(0);
        held(|| {
            tries.set(tries.get() + 1);
            if tries.get() < until {
                Err(io::Error::from(kind))
            } else {
                Ok(())
            }
        })
    };
    assert_eq!(
        step(io::ErrorKind::PermissionDenied, 3).is_ok(),
        cfg!(windows)
    );
    assert!(step(io::ErrorKind::StorageFull, 3).is_err() && tries.get() == 1);
    assert!(step(io::ErrorKind::PermissionDenied, 99).is_err() && tries.get() < 10);
    assert!(home().unwrap().ends_with("NeoFlash"));
}
#[test]
fn a_finished_copy_is_marked_and_the_original_is_not() {
    let root = tempdir().unwrap();
    let source = neo_library(root.path());
    let to = root.path().join("copy");
    run(&source, &to).unwrap();
    assert!(is_marked(&to) && !is_marked(&source));
    let text = fs::read_to_string(to.join(MARK)).unwrap();
    assert!(text.starts_with("NeoFlash working copy 1\n") && text.contains("Reading only"));
    crate::neo::recognise(&to).unwrap();
}
#[test]
fn a_failed_or_cancelled_copy_leaves_no_mark() {
    let root = tempdir().unwrap();
    let source = neo_library(root.path());
    let to = root.path().join("copies/copy");
    fs::create_dir(to.parent().unwrap()).unwrap();
    let cancel = AtomicBool::new(false);
    let error = copy_with(&source, &to, &cancel, &mut |stage| {
        let staging = &entries(to.parent().unwrap())[..];
        let marked = |name: &String| is_marked(&to.parent().unwrap().join(name));
        assert_eq!(staging.iter().any(marked), stage == Stage::Verified);
        cancel.store(stage == Stage::Verified, Ordering::Relaxed);
        Ok(())
    });
    assert_eq!(error.unwrap_err().kind(), io::ErrorKind::Interrupted);
    assert!(entries(to.parent().unwrap()).is_empty() && !is_marked(&source));
}
#[test]
fn a_copy_of_a_copy_is_marked() {
    let root = tempdir().unwrap();
    let source = neo_library(root.path());
    let (one, two) = (root.path().join("one"), root.path().join("two"));
    run(&source, &one).unwrap();
    let before = listing(&one);
    run(&one, &two).unwrap();
    assert!(is_marked(&two) && listing(&two) == before && listing(&one) == before);
}
#[test]
fn another_file_with_the_marks_name_is_never_replaced() {
    let root = tempdir().unwrap();
    let source = neo_library(root.path());
    let name = if cfg!(windows) {
        "NeoFlash-Copy.txt"
    } else {
        MARK
    };
    put(&source, name, "my own notes");
    let to = root.path().join("copy");
    let error = run(&source, &to).unwrap_err();
    assert_eq!(
        error.to_string(),
        "This library already has a file named neoflash-copy.txt."
    );
    assert!(!to.exists() && !is_marked(&source));
    assert_eq!(fs::read(source.join(name)).unwrap(), b"my own notes");
}
#[test]
fn an_unmarked_library_is_not_a_copy() {
    let root = tempdir().unwrap();
    let source = neo_library(root.path());
    assert!(!is_marked(&source) && !is_marked(&root.path().join("nowhere")));
    for wrong in [
        "",
        "NeoFlash working copy 12\n",
        " NeoFlash working copy 1\n",
    ] {
        put(&source, MARK, wrong);
        assert!(!is_marked(&source), "{wrong}");
    }
    put(&source, MARK, "NeoFlash working copy 1");
    assert!(is_marked(&source));
    fs::remove_file(source.join(MARK)).unwrap();
    fs::create_dir(source.join(MARK)).unwrap();
    assert!(!is_marked(&source));
}
#[cfg(windows)]
#[test]
fn a_linked_mark_does_not_count() {
    let root = tempdir().unwrap();
    let source = neo_library(root.path());
    let other = root.path().join("other");
    put(&other, MARK, "NeoFlash working copy 1\n");
    junction(&source.join(MARK), &other);
    assert!(!is_marked(&source));
    let error = is_here(&source.join(MARK)).unwrap_err().to_string();
    assert!(error.contains("link"), "{error}");
    is_here(&other.join(MARK)).unwrap();
    let gone = is_here(&other.join("none")).unwrap_err();
    assert_eq!(gone.kind(), io::ErrorKind::NotFound);
}
