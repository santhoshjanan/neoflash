# R25: Custom Cover Pictures Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task, in this session. Steps use checkbox (`- [ ]`) syntax for tracking. The writer starts each task.

**Status** Written on 29 December 2026. **Approved** by the writer. Task 84 is built.

**Goal:** A book's own cover picture shows on the Bookshelf, and the writer can set, replace, hide and remove it, with NEO showing the same picture.

**Architecture:** `src/pictures.rs` turns a picture file into cover-sized opaque pixels, or says why not; it knows nothing of books. The Bookshelf loads them on a worker thread into the same cache as painted covers. `src/own.rs` makes the changes to a book's folder.

**Tech Stack:** Rust, Iced 0.14, the `image` crate with `png`, `jpeg` and `webp` only, serde_json, Node for the NEO check.

**Spec:** [docs/superpowers/specs/2026-12-29-neo-custom-covers-design.md](../specs/2026-12-29-neo-custom-covers-design.md).

## Global Constraints

- PNG, JPEG and WebP, told by their contents as well as their names. A file over 30 MB, or over 40 million pixels, is refused before it is unpacked.
- NEO's storage: `cover-<milliseconds>.png`, `.jpg` or `.webp` in the book's folder; `coverImage` and `coverMode` (`image` or `abstract`) in `book.json`, with `book.json.bak` written first. The writer's chosen file is never changed.
- A library for reading only shows pictures and is never written.
- Over a picture there is no title or author. The library name, goal bar and focus border stay.
- Under 900 KB more program than 0.19.0's 6,646,784 bytes (raised from 700 KB after Task 84). With 100 books that each have a 1600 × 2400 JPEG: under 10 MB more memory than the same books painted, and all shown within 3 seconds with the Bookshelf usable.
- Name each new package and its size, and get the writer's yes before downloading.
- Version 0.20.0. Sticky notes move to 0.21.0 and EPUB and Word to 0.22.0.
- Test on made-up files only. Rust changes start with a failing test. `./check.ps1` passes, with 95% line coverage for `pictures.rs`.

## Review Focus

- A photo from a phone, turned by its EXIF mark: it stands upright, as in NEO (Task 84).
- A picture that is only in the cloud: it is not downloaded, and the painted cover shows (Task 84).
- A `coverImage` such as `..\x.png` or an absolute path: ignored (Task 84).
- Another program removes or replaces the picture while NeoFlash is open: no crash; the next visit to the Bookshelf shows what is there (Task 84).
- The writer chooses the book's current picture file as the new one: it survives (Task 85).

## Rulings in this plan

- A linked text file has only one cover choice, so its actions keep **New cover** and get no **Cover…** list.
- A see-through picture is laid on the dark ground NEO uses, `#1d1d1d`.
- A picture that fails to load is not tried again until its name changes or NeoFlash restarts.

---

### Task 84: Show a book's picture, and measure

**Files:** Create `src/pictures.rs`, `src/pictures_tests.rs`. Modify `Cargo.toml`, `Cargo.lock`, `src/neo.rs`, `src/shelf_covers.rs`, `src/shelf.rs`, `src/main.rs`, `check.ps1` (add `pictures` to the 95% list). Test in `src/neo_tests.rs`, `src/shelf_tests.rs`.

**Interfaces — Produces:**

```rust
// pictures.rs
pub enum Refused { Missing, Cloud, TooLarge, NotAPicture }   // Display gives the sentence for the writer
pub fn check(path: &Path) -> Result<(), Refused>;            // size, pixels and type, without unpacking
pub fn read(path: &Path, width: u32, height: u32) -> Result<Vec<u8>, Refused>; // opaque RGBA, filled and centre-cropped
// neo.rs, added to Entry
pub picture: Option<String>,  // the file name to show
pub hidden: bool,             // it has a picture that is not shown
```

- `picture` follows NEO's `coverMode`: a `coverImage` that matches `cover-<digits>.(png|jpg|webp)` is shown unless `coverMode` is `abstract`, or is `painted` with a finished painting (then `hidden`).
- The cache key of a picture is `"\0"` followed by its full path, which no seed can be. `Msg::Painted` with no pixels marks the key as failed, and the painted cover is asked for instead.
- Cloud files are told as `import.rs` tells them.

- [x] Ask the writer before downloading `zune-jpeg`, `zune-core`, `image-webp` and whatever else the lock file adds: give each name, version, size and crates.io as the source.
- [x] Write the failing tests:
  - `a_picture_fills_the_cover`: a made 400 × 100 PNG with a red middle third gives 142 × 204 × 4 bytes, all red and opaque.
  - `png_jpeg_and_webp_are_read`, from three tiny made files; `the_contents_decide_the_type`: a PNG named `.jpg` is read, text named `.png` is `NotAPicture`.
  - `large_files_are_refused_unread`: 30 MB and one byte, and a header claiming 8000 × 6000, give `TooLarge`.
  - `a_turned_photo_stands_upright`: EXIF orientation 6 is applied.
  - `a_missing_or_cloud_file_says_which`.
  - `neo_chooses_the_picture`: each `coverMode` case above, and `..\x.png`, `C:\x.png` and `art-1.png` give none.
  - `a_pictured_book_shows_no_title`, `a_broken_picture_falls_back_to_paint`.
- [x] Run `cargo test --locked pictures`. Expected: fails, as there is no `pictures`.
- [x] Add `image = { version = "0.25", default-features = false, features = ["png", "jpeg", "webp"] }`, write the code, and run all tests. Expected: pass.
- [x] Measure the three limits with a release build, three runs each, on 100 made-up books with a 1600 × 2400 JPEG against the same books without. Also record the peak memory while they load. **If a limit is missed, stop and tell the writer before Task 85.**
- [x] `./check.ps1` and Ubuntu. Commit: `Show a book's own cover picture`.

**Built on 29 December 2026, and stopped: one limit is missed.** The writer then chose to keep all three types ("Keep all three") and the limit is 900 KB.

- On Windows 793 tests passed, 9 ignored; Ubuntu passed 780. 13 packages were downloaded with the writer's yes: 4 new, and 9 more that only Ubuntu lacked.
- **Program size: 873,472 bytes over 0.19.0, limit 700 KB. Missed.** By format, built without the others: all three 873,472; PNG and JPEG 624,640; JPEG only 474,624; PNG only 229,888.
- Memory with 100 pictures, 100% scale: 49.4 to 49.9 MB against 49.1 to 49.2 MB painted. Within 10 MB. While loading it peaks at 121 to 128 MB for about 1.5 s.
- Time to show 100 pictures of 841 KB each: 1.4 to 1.5 s, within 3 s. It was first 5.3 s: the interface library runs a batch of tasks on one thread. Up to four threads now read and paint.
- `pictures::check` is unused until Task 86 and is allowed to be.

### Task 85: Set, replace, hide and remove

**Files:** Modify `src/own.rs`. Test in `src/own_tests.rs`, `src/restore_tests.rs`.

**Interfaces — Produces:**

```rust
pub fn set_art(library: &Path, folder: &str, source: &Path, millis: u128) -> io::Result<()>;
pub fn show_art(library: &Path, folder: &str, shown: bool) -> io::Result<()>;
pub fn remove_art(library: &Path, folder: &str) -> io::Result<()>;
```

All three, and `set_cover`, change `book.json` through one private `change_meta`, which keeps its checks and its `.bak`.

- [x] Write the failing tests:
  - `setting_copies_then_lists_then_tidies`: one `cover-<millis>.jpg` for a `.jpeg` source, `coverImage` and `coverMode: "image"`, other keys unchanged, older `cover-<n>.*` gone, `art-1.png` and `cover-notes.txt` kept, source unchanged.
  - `the_current_picture_can_be_chosen_again`.
  - `a_refused_or_failed_set_changes_nothing`: not a picture, too large, damaged or read-only `book.json` — same files as before, no half copy.
  - `removing_saves_the_list_before_deleting`: `coverImage` is null and `cover-<n>.*` are gone; with a read-only list nothing is deleted.
  - `hiding_keeps_the_picture`.
  - `a_picture_survives_a_restore`.
- [x] Run them. Expected: fail, as the functions do not exist.
- [x] Write the three functions. Run all tests. Expected: pass.
- [x] `./check.ps1`. Commit: `Keep a book's cover picture as NEO does`.

**Built on 29 December 2026.** On Windows 800 tests passed, 9 ignored; Ubuntu passed 787. The program is 876,032 bytes over 0.19.0, within 900 KB. Nothing on screen uses these yet.

- Ruling: `pictures::check` now returns the ending for the picture's type, so the copy is named by its contents. A PNG named `.jpg` is kept as `.png`, which NEO reads correctly.
- A copy never takes a name that is in use, and is removed again if the list cannot be saved.
- Older pictures that cannot be deleted are left as spare files.

### Task 86: The Cover… list

**Files:** Modify `src/shelf.rs`, `src/shelf_covers.rs`, `src/main.rs`, `README.md`. Test in `src/shelf_tests.rs`.

**Interfaces — Consumes:** `pictures::check`, `Entry::picture`, `Entry::hidden`, `set_art`, `show_art`, `remove_art`.

- `Ask::Actions { moving: bool }` becomes `list: Choices { Book, Moves, Cover }`.
- `Msg::CoverList`, `Msg::SetArt`, `Msg::ShowArt`, `Msg::RemoveArt`, `Msg::RemoveArtSure`. The file is chosen through a passed closure, as `locate` does, with the filter `Images`: png, jpg, jpeg, webp.
- A book's first list: **Mark as completed** (or **Return to Works in Progress**), **Move to…**, **Cover…**, **Cancel**.
- The cover list: **Set cover art…** or **Replace cover art…**, **New cover**, **Show your cover art** when hidden, **Remove cover art** when there is a picture, **Cancel**.
- **New cover** on a shown picture saves the next seed and hides the picture.
- **Remove cover art** asks: “Deletes the image from the book folder. Your own file is not touched.” with **Remove cover art** and **Cancel**, Cancel first in focus.
- A failure says “Cover not changed.” and the reason, and the focus returns to the book after success.

- [x] Write the failing tests: `a_book_offers_its_cover_choices` (none, shown, hidden; reading-only and bound offer nothing; a text file keeps New cover), `choosing_a_picture_shows_it_after_restart`, `a_cancelled_or_refused_choice_changes_nothing`, `new_cover_hides_and_show_brings_back`, `removing_asks_first`. Update the older tests that list the actions.
- [x] Run them. Expected: fail.
- [x] Build it, update README, and run all tests. Expected: pass.
- [x] `./check.ps1`. Commit: `Set and remove a book's cover picture`.

**Built on 29 December 2026.** On Windows 805 tests passed, 9 ignored; Ubuntu passed 792. In the program, by keys and with a made-up picture: set, New cover, Show your cover art, Cancel and Remove worked, the copy left the book folder and the writer's file stayed. The program is 894,464 bytes over 0.19.0, close to the 900 KB limit.

### Task 87: Accept and record 0.20.0

**Files:** Modify `tools/check-neo-copy.js`, `Cargo.toml`, `Cargo.lock`, `docs/design/review.md`, `docs/parity.md`, `docs/terminology.md`, `docs/review-register.md`, `docs/superpowers/README.md`, `docs/superpowers/plans/2026-12-25-neo-footnotes-export.md`.

- [x] Extend `--covers`: it also takes books with `coverImage`, checks that `coverImage` and `coverMode` stay as they were through NEO's read and write, and that NEO's `cover:read` returns the picture. Prove it fails when the file is gone.
- [x] Set the version to 0.20.0. Run `./check.ps1`, the Ubuntu tests and Clippy, rebuild, and repeat the three measurements.
- [x] By keys in the built program, with made-up books: set each type, replace, New cover, show, remove, cancel, a refused file, a reading-only library, restart, 780 × 480. 150% needs the writer's display setting: ask, or record it as not checked.
- [x] Run `--covers` and `--shelves` on the changed libraries.
- [x] Record results. Update parity (L03, X02), terminology (the four new labels), the register (R25), the later version numbers and the handoff. Commit. Ask the writer to try it.

**Done on 29 December 2026,** with results in the design review. 150% scaling is recorded as not checked. Parity X02 is about export, which R25 does not change, so its row is left as it was. The writer has been asked to try 0.20.0.
