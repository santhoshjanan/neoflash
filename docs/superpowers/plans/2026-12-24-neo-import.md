# N2 · Separate Working Copies of NEO Libraries: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Status** Approved by the writer, with its three choices, on 24 December 2026. Built as 0.6.0. The writer has not reviewed the build. Task 6 Step 3 is open for the folder window. See [the N2 results](../../design/review.md#n2-native-results--24-december-2026).

**Goal:** Import… makes a complete, separate copy of a NEO library, lists its shelves on the Bookshelf, and opens its books for reading. The original is never written to.

**Architecture:** `src/neo.rs` reads NEO's files and never writes. `src/import.rs` copies a folder byte for byte into a hidden staging folder, verifies it, then renames it into place. The Bookshelf list stores only the copy's folder. Shelf names, order and titles are read from the copy itself, so nothing is converted.

**Tech Stack:** Rust 2024, Iced 0.14, rfd 0.15, tempfile 3, and one new dependency, `serde_json` 1.

**Spec:** [B3 and the N2 direction](../specs/2026-12-23-neoflash-design.md), the approved [`#import` screen](../../design/walkthrough.md), and [NEO at d01b351](../../discovery.md).

## Choices for the writer

1. **Imported books open for reading only in N2. Recommended.** NEO chapters contain italics, footnotes and other formatting that today's plain-text page would erase on save. Editing them comes with chapters in N3. The alternative is to hold N2 back until N3 can edit safely.
2. **Where copies go.** `NeoFlash\NEO Library` in the writer's home folder, using the original folder's name. Change… picks another place. This avoids Documents, which is often synced by OneDrive.
3. **New labels.** Change…, Making a copy…, Reading only, and the messages quoted in the tasks. Import…, Make a copy, Retry, Working copy, Locate… and File not found are already approved.

## What the writer will see

1. Import… sits beside Open… on the Bookshelf. It asks for the NEO library folder.
2. The approved dialog shows Original and Working copy with both locations, then Cancel, Change… and Make a copy.
3. While copying, the dialog shows "Making a copy…" and Cancel. The window stays responsive.
4. NEO's shelves appear below Works in Progress, in NEO's order, each marked "Working copy · NEO Library". The first imported book has the focus.
5. A failure says "The copy could not be finished. Nothing was added to your Bookshelf and your original library was not changed.", gives the reason, and offers Retry.
6. An imported book opens as one page: each chapter's name, then its text. "Reading only" replaces the save state. Formatting is kept in the files but not shown yet.

## Global Constraints

- Never write, lock, rename or create anything inside the original folder. Open its files for reading only.
- Never write inside a working copy in N2. NEO's own repairs (restoring `.bak`, rebuilding `book.json`) are done in memory only.
- Copy every regular file unchanged, including unknown files, `.bak`, `.tmp`, snapshots and covers. Preserve modified times.
- A missing, unreadable or cloud-only file is never treated as empty text.
- Synthetic libraries only. Never open, list or copy a real NEO library while building or testing. No network requests while NeoFlash runs.
- `reference/neo` stays pinned and unchanged. Retain the MIT attribution for anything reused.
- Only the window that can save the Bookshelf can import.
- `./check.ps1` passes, with 85% of lines overall and 95% each for document, editor, library, recovery, neo and import.
- Version 0.6.0. Preserve all N1 behavior.

## Review Focus

- **NEO is open and saving during the copy:** the copy fails, names the cause and leaves nothing behind. Task 2.
- **The wrong folder is chosen** (Documents, one book, an empty folder): it is refused before anything is copied. Task 1.
- **OneDrive or iCloud has not downloaded some files:** the copy is refused, with what to do. Task 2.
- **The same library is imported twice:** the second goes to "NEO Library 2" and the first is untouched. Task 2.
- **`library.json` or `book.json` is damaged:** the books are still found, as NEO finds them, and the damaged file is copied as it is. Tasks 1 and 2.

## Files

| File | Responsibility |
|---|---|
| Create `src/neo.rs`, `src/neo_tests.rs` | Recognise a NEO library. Read shelves, titles, chapter names and text. |
| Create `src/import.rs`, `src/import_tests.rs` | Check locations. Copy, verify, publish, cancel. |
| Modify `src/library.rs`, `src/library_tests.rs` | Remember working copies in the Bookshelf list. |
| Modify `src/shelf.rs`, `src/shelf_tests.rs` | Import dialog, imported shelves, missing copies. |
| Modify `src/main.rs`, `src/main_tests.rs` | Messages, the background copy, the reading page. |
| Create `tools/check-neo-copy.js` | Read a copied fixture with NEO's own storage code. |
| Modify `Cargo.toml`, `Cargo.lock`, `check.ps1` | Dependency, version, coverage rule. |

---

### Task 1: Read a NEO library

**Files:** Create `src/neo.rs`, `src/neo_tests.rs`. Modify `Cargo.toml`, `Cargo.lock`, `check.ps1`, `src/main.rs` (module only).

**Interfaces:**
- Consumes: nothing.
- Produces:

```rust
pub struct Shelf { pub name: String, pub books: Vec<Entry> }
pub struct Entry { pub folder: String, pub title: String }
pub struct Overview { pub shelves: Vec<Shelf>, pub unshelved: usize, pub missing: usize }
pub struct Reading { pub title: String, pub text: String, pub unreadable: Vec<String> }
pub fn recognise(dir: &Path) -> io::Result<()>;
pub fn overview(dir: &Path) -> io::Result<Overview>;
pub fn read_book(dir: &Path, folder: &str) -> io::Result<Reading>;
```

**Rules from NEO**, with sources in `reference/neo`:

- A library has `library.json`, a spare of it, or a folder starting `book-` (`main.js` 543).
- JSON is read from the file, then `.tmp`, then `.bak` (`main.js` 998). Without any `library.json`, every `book-` folder with a `chapters` folder goes on one shelf, Works in Progress (`main.js` 1061).
- Shelves are `shelves[].name` and `shelves[].bookIds`. A book ID is its folder name. IDs that are empty, `.`, `..` or contain `/`, `\` or NUL are refused (`main.js` 775).
- Without a readable `book.json`, chapters are the `.html` files sorted by name and the title is Untitled (`main.js` 1028). NEO also looks the title up in `_catalog.txt`. N2 does not.
- Chapter names follow `chapterKind`, `kindCount` and `chapterName`, including `restartNumbering` and the older `prologue` and `epilogue` fields (`app/core.js` 61–103). A title follows the name: "Chapter 2 — The Ferry".

**Text rules:** Each `<p>` is a line, and `<br>` breaks one. Other tags are dropped and their text kept. Attribute values may contain `>`. Decode `&amp;`, `&lt;`, `&gt;`, `&quot;`, `&nbsp;` and numeric entities, and leave unknown ones as written. Leave out `p.ghost` (outline notes) and `.ph-mark` (placeholder flags), as NEO's export does (`app/export.js` 68). Keep joiners and chillus exactly.

- [x] **Step 1: Add the dependency.** `serde_json = { version = "1", features = ["preserve_order"] }`. The version already cached on this machine is 1.0.154, so try `cargo add --offline` first. If a download is needed, ask the writer.
- [x] **Step 2: Write the failing tests.** Build fixtures in a temporary folder with a `neo_library(root) -> PathBuf` helper shared by later tasks: two shelves, a Malayalam title, `മഴ` in a chapter, italics, a footnote with `data-note="a > b"`, a `ghost`, a prologue, a part with `restartNumbering`, an unknown JSON field, an unknown file, a snapshot and a cover.

| Test | Asserts |
|---|---|
| `a_library_keeps_its_shelves_order_and_titles` | Shelf names and book order match `library.json`, including the Malayalam title. |
| `books_missing_or_off_the_shelves_are_counted` | An ID without a folder gives `missing == 1` and no entry. A folder on no shelf gives `unshelved == 1`. |
| `only_a_library_folder_is_recognised` | An empty folder, one book folder and the library's parent are refused with "This is not a NEO library. Choose the folder that contains library.json." |
| `damaged_lists_fall_back_as_neo_does` | A broken `library.json` with a good `.bak` gives the `.bak` shelves. With no spare, all books are on Works in Progress. A broken `book.json` gives its chapters in name order. |
| `chapters_are_named_and_numbered_as_in_neo` | Prologue, Part I, Chapter 1, Chapter 2 — The Ferry, Part II, Chapter 1. Parts use Roman numerals (`app/shelf.js` 571). |
| `text_is_read_without_markup_or_hidden_notes` | `<p>One &amp; <i>two</i><span class="fn" data-note="a > b"></span></p><p class="ghost">x</p><p>മഴ</p>` gives `One & two\nമഴ`. ZWJ, ZWNJ and `ൻ` keep their code points. |
| `an_unreadable_chapter_is_named_not_blank` | A missing or non-UTF-8 chapter is in `unreadable`, and the text says "This chapter could not be read." |
| `a_book_name_cannot_leave_the_library` | `..`, `a/b` and `a\b` are errors. |
| `reading_changes_nothing` | Names, bytes and modified times are identical after every call above. |

- [x] **Step 3: Run them.** `cargo test --release --locked neo::`. Expected: they fail because the functions return nothing useful yet, not because of typing mistakes.
- [x] **Step 4: Implement `src/neo.rs`** until they pass. Use a small hand-written tag scanner for display text. It never produces text that is saved.
- [x] **Step 5: Extend the 95% rule** in `check.ps1` to `import` and `neo`. Run `./check.ps1`. Expected: Passed.
- [x] **Step 6: Commit** "Read NEO libraries without changing them".

### Task 2: Copy, verify and publish

**Files:** Create `src/import.rs`, `src/import_tests.rs`. Modify `src/main.rs` (module only).

**Interfaces:**
- Consumes: `neo::recognise`, the `neo_library` fixture.
- Produces:

```rust
pub fn home() -> io::Result<PathBuf>;                           // %USERPROFILE%, or HOME elsewhere, then NeoFlash
pub fn proposal(source: &Path, parent: &Path) -> PathBuf;       // first free "Name", "Name 2", …
pub fn check(source: &Path, destination: &Path) -> io::Result<()>;
pub fn copy(source: &Path, destination: &Path, cancel: &AtomicBool) -> io::Result<()>;
```

**Order of work in `copy`:**

1. `check`. Compare canonical paths, so junctions, letter case and `..` cannot hide nesting. For a destination that does not exist yet, canonicalize its nearest existing parent.
2. List the source: relative path, kind, size and modified time. Refuse links and cloud-only files.
3. Create `.neoflash-import-…` beside the destination with `tempfile`. Copy each file, set its modified time and sync it. Look at `cancel` between files.
4. List the source again. Any difference is an error.
5. Read every source file and its copy again and compare bytes. Then `neo::recognise` the copy.
6. Refuse if the destination now exists. Rename the staging folder to it, retrying for about a second on Windows while antivirus holds it.

Any error or cancellation removes the staging folder. If NeoFlash is killed mid-copy, the staging folder stays. It is never listed and never deleted automatically.

- [x] **Step 1: Write the failing tests.** Give a private `copy_with` a callback at each stage, so tests can change files or fail at that point.

| Test | Asserts |
|---|---|
| `a_copy_is_complete_and_the_original_is_untouched` | Every file matches in bytes and modified time, including unknown files, `.bak`, `.tmp` and empty folders. The original's listing is identical. |
| `a_damaged_library_is_copied_as_it_is` | A broken `library.json` has the same bytes in the copy. |
| `a_copy_never_overlaps_the_original` | Same folder, inside it, around it, different letter case and through a junction are refused: "Choose a place outside the original library." Nothing is created. |
| `an_existing_folder_is_never_replaced` | `proposal` gives `NEO Library 2`. A folder that appears before the rename makes the copy fail, and its contents are unchanged. |
| `a_failure_at_any_stage_leaves_nothing_behind` | Fail at each stage. The destination and staging folder are gone and the original is unchanged. Retry then succeeds. |
| `a_library_that_changes_while_copying_is_refused` | Change, add or remove a source file after it was copied. Message: "The library changed while it was being copied. Close NEO, then Retry." |
| `cloud_only_files_are_never_copied_as_empty` | Windows attributes `0x1000`, `0x40000` and `0x400000`, the macOS flag `0x40000000`, and `.name.icloud` files are refused: "Some files are not on this computer yet. Make the folder available offline, then Retry." Test the decision with plain values. |
| `links_are_refused_not_followed` | A junction inside the library is an error. |
| `cancel_stops_and_cleans_up` | Setting `cancel` midway gives `ErrorKind::Interrupted` and leaves nothing. |

- [x] **Step 2: Run them.** `cargo test --release --locked import::`. Expected: FAIL on the assertions.
- [x] **Step 3: Implement `src/import.rs`** until they pass.
- [x] **Step 4: Run `./check.ps1`.** Expected: Passed.
- [x] **Step 5: Commit** "Copy a NEO library safely".

### Task 3: Remember working copies

**Files:** Modify `src/library.rs`, `src/library_tests.rs`.

**Interfaces:**
- Produces: `Library::add_copy(&mut self, dir: &Path) -> io::Result<BookId>`, `Library::copies(&self) -> impl Iterator<Item = (BookId, &Path)>`. `path`, `remove` and `rebind` accept a copy's ID too. IDs share one sequence and are never reused.

**Format:** With no copies the list stays `NFB1`, so 0.5.0 can still read it. With copies it is `NFB2 <next> <books> <copies>`, then book lines, then copy lines, escaped as today. Both are read. NeoFlash 0.5.0 treats `NFB2` as damaged and leaves it unchanged.

- [x] **Step 1: Write the failing tests.** `copies_survive_a_restart_beside_linked_files`, `a_list_without_copies_is_still_the_old_format` (exact bytes), `a_wrong_copy_count_is_damaged_and_left_alone`, `retry_combines_copies_from_both_lists`, `the_same_copy_is_listed_once`.
- [x] **Step 2: Run them.** `cargo test --release --locked library::`. Expected: the new tests fail and the 11 existing ones pass.
- [x] **Step 3: Implement.** Expected: all pass.
- [x] **Step 4: Commit** "List working copies on the Bookshelf".

### Task 4: Import from the Bookshelf

**Files:** Modify `src/shelf.rs`, `src/shelf_tests.rs`, `src/main.rs`.

**Interfaces:**
- Consumes: everything produced by Tasks 1 to 3.
- Produces: `Ask::Import { source: PathBuf, destination: PathBuf, state: Import }` with `enum Import { Ready, Copying, Failed(String) }`. `Msg::{Import, ImportPlace, ImportStart, ImportCancel, Imported(Result<(), String>)}`. `App.copies: Vec<(BookId, Option<Overview>)>`, refreshed in `enter_shelf`, where `None` means the folder cannot be read. `Msg::OpenCopied(BookId, String)`.

**Behavior:**

- Import… follows Open… in the keyboard order. The focus starts on Make a copy, or Retry after a failure.
- The copy runs on its own thread and reports through `Task::perform`, like the autosave timer. While copying, Cancel is the only choice and Escape means Cancel.
- Closing the window while copying cancels, waits for the clean-up, then closes.
- The copy is listed only after it is published. If the list cannot be saved, the N1 "Bookshelf not saved" message and Retry apply. Retry never copies again.
- With `unshelved` or `missing` above zero, a line under the imported shelves says so: "2 books are not on a shelf in NEO. They were copied too." and "1 book was already missing from the original."
- A copy whose folder is gone shows one File not found tile with its name, and offers Locate… and Remove from Bookshelf. Locate accepts only a NEO library folder. Removing never deletes the folder.

- [x] **Step 1: Write the failing tests.** `import_lists_every_shelf_in_order_after_the_linked_files`, `a_failed_import_lists_nothing_and_retry_succeeds`, `cancelling_an_import_changes_nothing`, `closing_while_copying_waits_for_the_clean_up`, `a_window_that_cannot_save_the_list_cannot_import`, `a_published_copy_survives_a_list_that_cannot_be_saved`, `a_missing_copy_can_be_located_or_removed_without_deleting`, `the_import_dialog_works_from_the_keyboard`. Extend `every_screen_draws` with all three import states. Run the copy directly in tests, and send `Imported` by hand.
- [x] **Step 2: Run them.** `cargo test --release --locked shelf::`. Expected: the new tests fail.
- [x] **Step 3: Implement.** Expected: all pass. Then `./check.ps1`. Expected: Passed.
- [x] **Step 4: Commit** "Import NEO libraries from the Bookshelf".

### Task 5: Read an imported book

**Files:** Modify `src/main.rs`, `src/main_tests.rs`, `src/shelf.rs`, `src/shelf_tests.rs`.

**Interfaces:**
- Consumes: `neo::read_book`, `Msg::OpenCopied`.
- Produces: `App.reading: Option<(BookId, String)>`, the copy and book folder on the page.

**Behavior:** Selecting, copying text, scrolling and font choices work. Typing, pasting, cutting, undo, Save and Save as do nothing, and their controls are not offered. No recovery draft is written. Opening a text file or New leaves reading. The Bookshelf then has the focus on the book just read. A book with unreadable chapters opens and names them.

- [x] **Step 1: Write the failing tests.** `an_imported_book_opens_for_reading_and_cannot_be_changed` (send every edit, save and undo message, then compare the copy's bytes, the text and the settings folder, which must have no `draft.nf`), `text_from_an_imported_book_can_be_selected`, `leaving_an_imported_book_returns_to_it_on_the_shelf`, `a_new_page_after_reading_can_be_edited_and_saved`.
- [x] **Step 2: Run them.** Expected: the new tests fail.
- [x] **Step 3: Implement.** Expected: all pass. Then `./check.ps1`. Expected: Passed.
- [x] **Step 4: Commit** "Open imported books for reading".

### Task 6: Accept the slice

**Files:** Create `tools/check-neo-copy.js`. Modify `Cargo.toml`, `Cargo.lock`, `README.md` and the process documents.

- [x] **Step 1: Check with NEO's own code.** `node tools/check-neo-copy.js <original> <copy>` compares both folders by hash. It then makes disposable duplicates of each, loads `reference/neo/main.js` with Electron replaced, as `scripts/filesystem.test.js` does, and compares the results of `library:read`, `library:listBooks`, `book:readMeta`, `chapter:read` and `snapshot:list`. NEO's code may repair files as it reads, so it never runs on the original or the copy itself. Expected: "Same in NEO".
- [x] **Step 2: Build** 0.6.0 with `cargo build --release --locked`.
- [ ] **Step 3: Try the real app** with a synthetic library and `LOCALAPPDATA` and `USERPROFILE` set to disposable folders. Import, restart, read a mixed English and Malayalam book, fail and retry, cancel a large copy, import twice, move the copy and Locate it. Check the smallest window and the keyboard.
- [x] **Step 4: Compare hashes** of the synthetic original from before Step 3 with now. Expected: identical.
- [x] **Step 5: Record** the evidence in `docs/design/review.md`, the labels in `docs/terminology.md`, and the checkpoint. Mark L04 and L05 Partial for the cases verified. Update `README.md`.
- [x] **Step 6: Commit**, then ask the writer to try it. They choose whether to import their own library.

## Not in N2

Editing imported books, showing formatting, notes, outline, Darlings, snapshots or covers, editing or merging shelves, bound shelves as one book, removing a copy that is still there, recovering chapter files that no book lists, updating a copy from the original, and sending changes back to NEO. B3 stays partial until imported books can be edited and recovered.
