# R23: Classic Covers Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. The writer starts each task.

**Status** Written and approved on 29 December 2026. Tasks 80 to 82 are built. Task 83 is not started.

**Goal:** Every book on the Bookshelf has its own offline picture, in one of eight styles of our own, and can be given a new one.

**Architecture:** `src/covers.rs` turns a seed into opaque pixels, with no knowledge of books or the interface. The Bookshelf asks for the pictures it lacks, paints them on a worker thread and caches them by seed. The seed is the book's folder or path until New cover saves another one.

**Tech Stack:** Rust, Iced 0.14 with `image-without-codecs`, serde_json, Node for the NEO check.

**Spec:** [docs/superpowers/specs/2026-12-29-neo-covers-design.md](../specs/2026-12-29-neo-covers-design.md). The look is set by [the sketch](../../design/cover-styles.html).

## Global Constraints

- Eight styles, in this order: Monsoon, Backwater, Kolam, Palm, Lamp, Hills, Galaxy, Weave. No art, fonts or layouts from NEO. Style names are never shown.
- White-toned words reach a contrast of at least 4.5 to 1 on every picture.
- A book of a working copy keeps a new seed in its `book.json` as `neoflashCover`. `coverSeed`, `coverImage`, `coverMode`, `coverArt` and picture files are never changed.
- A linked file's seed is kept in NeoFlash's shelf note. Text files are never touched.
- A library for reading only is never written, and does not offer New cover.
- With 100 books at 100% scale: under 20 MB more memory, under 1 second to paint them all, and under 300 KB more than 0.18.0's 6,396,928 bytes.
- Version 0.19.0. Sticky notes move to 0.20.0 and EPUB and Word to 0.21.0. Task numbers 66–74 stay.
- Test on made-up files only. Rust changes start with a failing test. `./check.ps1` passes, with 95% line coverage for `covers.rs`.

## Review Focus

- Two books with one title: different pictures (Task 81).
- The page saves `book.json` after New cover: the new seed stays (Task 82).
- A chapter or book brought back from a snapshot: the chosen cover stays (Task 82).
- The window moves to a screen with another scale: pictures are painted again, sharp (Task 81).
- A long Malayalam title and a long author on one book: neither pushes the goal bar off (Task 83, by eye).

## Rulings in this plan

- The sketch fades its dark bands into the art. A fade cannot promise the contrast, so each block of words sits on a translucent plate (`black`, alpha 0.65) as wide as the cover. The painter draws no bands.
- **A fault found while planning:** Locate… on a moved linked file loses its shelf, so a completed file returns to Works in Progress. Task 82 repairs it, since the cover has to travel the same way.
- New cover is not offered for a bound shelf or a missing file, as neither can show or keep the change.

---

### Task 80: The painter

**Files:** Create `src/covers.rs`, `src/covers/brush.rs`, `src/covers/styles.rs`, `src/covers_tests.rs`. Modify `src/main.rs` (`mod covers;`), `check.ps1` (add `covers|brush|styles` to the 95% list).

**Interfaces — Produces:**

```rust
pub enum Style { Monsoon, Backwater, Kolam, Palm, Lamp, Hills, Galaxy, Weave } // Clone, Copy, Debug, PartialEq, Eq
pub fn style(seed: &str) -> Style;                               // ORDER[fnv1a32(seed) % 8]
pub fn paint(seed: &str, width: u32, height: u32) -> Vec<u8>;    // opaque RGBA, width * height * 4
```

- `brush.rs`: the random steps (mulberry32 seeded by FNV-1a 32 of the seed's UTF-8 bytes), `hsl`, and soft-edged drawing on a 208 × 300 design surface scaled to the asked size: vertical gradient, radial glow, disc, line, filled polygon, ring, grain.
- `styles.rs`: one function for each style, taking the brush and the random steps, after the sketch.

- [x] Write the failing tests:
  - `the_seed_hash_is_fnv1a`: `style("") == Style::Hills` and `style("a") == Style::Lamp`.
  - `a_seed_always_paints_the_same_picture`: two calls with `"book-rain"` are equal; `"book-rain2"` differs.
  - `every_style_is_met_and_paints`: seeds `book-0` to `book-199` meet all eight styles; for one seed of each, the length is right at (142, 204), (284, 408) and (1, 1), every fourth byte is 255, and the pixels are not all one colour.
  - `a_bigger_picture_is_the_same_picture`: for one seed of each style, (284, 408) averaged in 2 × 2 blocks differs from (142, 204) by less than 16 of 255 on average.
- [x] Run `cargo test --locked covers`. Expected: it fails because `covers` does not exist.
- [x] Write `brush.rs`, `styles.rs` and `covers.rs`. Run the tests again. Expected: pass.
- [x] Add an ignored test `write_cover_sheet` that saves 24 pictures as one PPM file under `target/`, look at it beside the sketch, and repair what does not match.
- [x] Add an ignored test `a_hundred_covers_paint_in_time` (release): 100 calls at (142, 204) take under 1 second. Run it and record the time.
- [x] `./check.ps1`. Commit: `Paint covers of our own`.

**Built on 29 December 2026.** 100 covers painted in 63 ms. On Windows 766 tests passed, 9 ignored, with every line of the three new files covered; Ubuntu passed 753. Twenty-four pictures were compared with the sketch by eye.

- Ruling: until Task 81 nothing on screen paints, so `mod covers` is allowed to be unused. Task 81 removes that line.
- Added a test for a shape lying off the cover, which first failed with a crash in the brush.

### Task 81: Pictures on the Bookshelf

**Files:** Modify `Cargo.toml`, `Cargo.lock`, `src/neo.rs`, `src/shelf.rs`, `src/main.rs`. Test in `src/neo_tests.rs`, `src/shelf_tests.rs`. New module `src/shelf_covers.rs` (child of `shelf.rs`, as `shelf_drag.rs` is).

**Interfaces — Consumes:** `covers::paint`. **Produces:**

```rust
// neo::Entry gains
pub author: String,            // book.json "author", trimmed; empty when there is none
pub cover: Option<String>,     // book.json "neoflashCover"

const ART: (f32, f32) = (142., 204.);
App.covers: HashMap<String, Option<iced::widget::image::Handle>>   // by seed; None while painting
App.scale: f32                                                     // 1.0 until told
fn seed(&self, item: &Item) -> Option<String>;   // Book: entry.cover or folder. File: its path. Gone or missing: None
fn wanted_covers(&mut self) -> Vec<String>;      // shown, not cached; marks them as being painted
Msg::Painted(String, f32, Vec<u8>)               // seed, scale, pixels
Msg::Scaled(f32)
```

- The picture's size in pixels is `ART` times the scale, rounded.
- `update` asks `wanted_covers` while the Bookshelf shows, and starts one `Task::perform` for each seed on the thread pool. The scale comes from `window::scale_factor` at start and from `window::Event::Rescaled`.
- A tile with art: the button has padding 3 and holds `stack![image, words]`, so the gold border still shows. Words from the top: title, author; at the foot: File not found, the place, the goal bar. Each block is on the plate. Until the picture is ready, today's cloth colour shows. Missing files stay grey, and New book is unchanged.

- [x] Ask the writer before downloading: run `cargo info image@0.25` and `cargo info kamadak-exif@0.6`, then name every crate `cargo fetch` will add. The vendored `iced_graphics` asks for both.
- [x] Turn on `image-without-codecs` in `Cargo.toml`, fetch, build. Expected: it builds with no new warnings.
- [x] Write the failing tests:
  - `a_book_tells_its_author_and_its_cover`: an entry has `"Ann Writer"` and `Some("book-a:1")`; a book without them has `""` and `None`.
  - `covers_are_asked_for_once`: on a shelf with two books of one title, `wanted_covers()` returns both folders, different; a second call returns nothing.
  - `a_painted_cover_is_kept_and_an_old_scale_is_not`: `Msg::Painted` at the current scale stores a handle; at another scale it stores nothing and the seed is asked for again.
  - `a_new_scale_paints_again`: after `Msg::Scaled(1.5)` the seeds are wanted again, and the size asked is (213, 306).
  - `a_missing_file_has_no_picture`: `seed` returns `None`.
  - `words_stay_readable_on_any_art`: the contrast of `CREAM` on white under the plate is at least 4.5.
- [x] Run them. Expected: fail on the missing fields and functions. Implement. Expected: pass.
- [x] Run the built program with a made-up library: covers, focus, hover, drag, a missing file, at the usual size and 780 × 480. Look at screenshots.
- [x] `./check.ps1`. Commit: `Show each book's own cover`.

**Built on 29 December 2026.** On Windows 772 tests passed, 9 ignored; Ubuntu passed 759. `neoflash.exe` is 6,622,720 bytes, 225,792 more than 0.18.0. With made-up English and Malayalam books, by keys: covers, bylines, plates, two books with one title, a missing file, the gold focus border, the usual size and 780 × 480.

- The writer approved six packages. The build fetched all 30 that the lock file gained, which the writer then approved. Ubuntu also fetched `parking_lot`, `parking_lot_core`, `lock_api` and `scopeguard`, listed in the lock file before. No graphics-card package was built.
- Not checked: hover, a click and a drag on a pictured cover with the mouse, and another screen scale in the program.
- A long author name is cut after two lines.
- The foot of the Lamp style lay near the goal bar's place and could look like one. The writer asked for the lamp to be raised, and it was, with a test that first failed.

### Task 82: New cover

**Files:** Modify `src/own.rs`, `src/shelves.rs`, `src/shelf.rs`, `src/main.rs`, `README.md`. Test in `src/own_tests.rs`, `src/shelves_tests.rs`, `src/shelf_tests.rs`.

**Interfaces — Consumes:** `App::seed`, `neo::Entry::cover`. **Produces:**

```rust
pub fn next_seed(current: &str) -> String;   // in covers.rs: "x" -> "x:1", "x:1" -> "x:2", "C:\a.txt" -> "C:\a.txt:1"
pub fn set_cover(library: &Path, folder: &str, seed: &str) -> io::Result<()>;   // own.rs
pub covers: Vec<(PathBuf, String)>,           // shelves::Kept, saved as "covers": {path: seed}
pub fn relink(&mut self, old: &Path, new: &Path);   // Kept: moves the shelf place and the seed
Msg::NewCover
```

- `set_cover` refuses a folder name that is not plain, a damaged or read-only `book.json`, and writes `book.json.bak` before the new file, as saving a chapter does.
- **New cover** sits above Cancel in a book's actions. After it, the question closes, the focus stays on the book and the picture is asked for.
- `locate` calls `relink` for a linked file, and first notes the old path as the seed when none was kept.

- [x] Write the failing tests:
  - `the_next_seed_counts_up`: the three cases above.
  - `a_new_cover_changes_one_key`: `book.json` with `coverSeed`, `coverImage`, `coverMode` and an unknown key keeps all of them; `book.json.bak` holds the old bytes.
  - `a_damaged_or_read_only_book_is_left_alone`: an error, and the bytes are unchanged.
  - `the_note_keeps_covers_and_old_notes_still_load`.
  - `new_cover_is_offered_where_it_can_be_kept`: listed for a working copy's book and a linked file; not for a reading-only library, a bound shelf or a missing file.
  - `a_new_cover_survives_restart_move_and_typing`: New cover, Mark as completed, open the book, type, save, restart: the seed is the same.
  - `a_cover_survives_a_snapshot_restore`: New cover, restore an older book snapshot: the seed is the same.
  - `locate_keeps_the_shelf_and_the_cover`: a completed linked file is moved and located: still on Completed, same seed.
  - `a_cover_that_cannot_be_saved_says_so`: the question shows `Cover not changed. …`, and the seed is the old one.
- [x] Run them. Expected: fail. Implement. Expected: pass.
- [x] Add New cover to the Bookshelf part of the README.
- [x] `./check.ps1`. Commit: `Give a book a new cover`.

**Built on 29 December 2026.** On Windows 782 tests passed, 9 ignored; Ubuntu passed 769. `neoflash.exe` is 6,646,784 bytes, 249,856 more than 0.18.0. In the built program, New cover changed a linked file's cover at once, kept the focus and stayed after a restart.

- The Locate fault was real in 0.18.0: with the repair off, its test found a completed file back on Works in Progress.
- An older test that lists the actions now expects New cover.

### Task 83: Accept and record 0.19.0

**Files:** Modify `tools/check-neo-copy.js`, `Cargo.toml`, `Cargo.lock`, `docs/design/review.md`, `docs/parity.md`, `docs/terminology.md`, `docs/review-register.md`, `docs/superpowers/README.md`, `docs/superpowers/plans/2026-12-25-neo-footnotes-export.md`.

- [x] Add `--covers <library> <new folder>`: in a duplicate, NEO's own code reads each book that has `neoflashCover`, writes it back with `book:writeMeta`, and the key and every `cover…` setting are unchanged. Prove it fails on a made-up book where they differ.
- [x] Set the version to 0.19.0. Run `./check.ps1`, the Ubuntu tests and Clippy, and rebuild.
- [x] With 100 made-up books, record: program size, memory with 0.18.0 and with 0.19.0 on the Bookshelf, and paint time. Report a missed budget before going on.
- [x] By keys in the built program, with made-up English and Malayalam books: New cover, restart, move, Locate…, a reading-only library, long titles and authors with a goal bar, 780 × 480. 150% needs the writer's display setting: ask, or record it as not checked.
- [x] Run `--covers` and `--shelves` on the changed libraries.
- [x] Record results. Update parity (L03), terminology (New cover), the register (R23), the version numbers of sticky notes and EPUB, and the handoff. Commit. Ask the writer to try it.

**Stopped on 29 December 2026: the memory budget is missed.** The writer decides before the walkthrough goes on.

- `--covers` is added. On a made-up library it passed a good book, and failed when the key was dropped before NEO wrote.
- Version 0.19.0: Windows 782 passed, 9 ignored; Ubuntu 769 passed.
- Program: 6,646,784 bytes, 249,856 more than 0.18.0. Within 300 KB.
- Painting 100 covers took 48 ms; within 1 s.
- Memory with 100 books, 100% scale, three runs each: working set 25.4 MB in 0.18.0 and 48.4 to 48.6 MB in 0.19.0, about 23 MB more. **Over the 20 MB budget.**
- Cause: the 100 pictures are 11.6 MB, and `iced_tiny_skia` keeps a converted copy of each (`raster.rs`).

**Done on 29 December 2026.** The writer accepted 23 MB ("Accept 23 MB"). The walkthrough, NEO's checks and the documents are recorded in [the review](../../design/review.md#task-83-acceptance-of-0190--29-december-2026). 150% was not checked.

