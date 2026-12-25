# N6 · Snapshots, Darlings and Notes: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. Commit on `main`, one tested commit for each task.

**Status** Written on 24 December 2026, after the writer said "Go ahead with the next set". The writer approved it on the same day, with its seven recommended choices and the new labels: "Approved. Go AFK." Build 1 is being built task by task.

**Goal:** A writer can go back to any earlier version of a book, set a passage aside without losing it, and keep notes beside the story.

**Architecture:** `src/snapshots.rs` reads and writes NEO's snapshot folders as plain functions on a book's folder. A restore is one ordinary step in the book's undo history, made with the existing `Book::arrange`, after a safety snapshot. Darlings and Notes follow in builds of their own, in `src/darlings.rs` and `src/notes.rs`, in NEO's own files.

**Tech Stack:** Rust 2024, Iced 0.14, `serde_json`. No new crate. Local time comes from `windows-sys` (feature `Win32_System_Time`, already downloaded) and `libc`.

**Spec:** W4–W6 in the approved [T3 design](../../design/review.md#t3-approved-design--23-december-2026) and [T3 choices](../../design/walkthrough.md#choices-made-while-building-t3). The mockup is `docs/design/studio.js`. NEO at [d01b351](../../discovery.md): `app/saving.js` lines 626–935 and 1118–1306, `app/tabs.js` lines 128–345, `app/cards.js` lines 2725–2900, `app/nav.js` lines 480–840, `main.js` lines 1361–1482, `scripts/snapshots.test.js` and `scripts/snapshot-order.test.js`.

## Three builds

| Build | Version | Adds |
|---|---|---|
| 1. Snapshots | 0.14.0 | Ctrl+S takes a snapshot, one is taken before the first change of a day, the list, an earlier version on the page, and restoring a chapter or the book |
| 2. Darlings | 0.15.0 | Move to Darlings, Restore, Delete forever, and removing a chapter that has writing |
| 3. Notes | 0.16.0 | The book's notes, a page for each chapter, and the switch in Options |

A version number here marks a build. Neither is released until the writer asks. Build 1 has its full steps below. The steps of Builds 2 and 3 are written when each starts, as for N4 and N5, and are shown to the writer first.

## Choices for the writer (all approved as recommended)

1. **Snapshots first. Recommended.** They protect everything after them: a chapter can only be removed in Build 2 once an earlier version can be brought back. The alternative starts with Notes, which is simpler and used more often.
2. **No tabs at the foot of the window. Recommended.** The approved mockup has Manuscript, Notes, Outline and Darlings as tabs. NeoFlash has since moved to native menus, and Outline opens from View. Snapshots…, Darlings and Notes open from View in the same way, and Escape goes back to the page. The alternative adds the row of tabs, which stays in view while reading and hides while typing.
3. **An earlier version opens one chapter at a time. Recommended.** The list names every chapter and says whether it differs. The mockup lays the whole book out as one long page, which is slow and heavy in a long novel.
4. **NeoFlash never deletes a snapshot. Recommended.** NEO removes its own after 30 days and keeps those the writer took. T3 left this open. A snapshot holds only the chapters that changed, so they stay small. If NEO opens the book, it still tidies up by its own rule.
5. **Files of chapters that leave the book stay in the folder. Recommended.** This was put off to N6. NEO deletes them. Keeping them makes undo and a crash safer, as now.
6. **Removing a chapter with writing asks first, and its words and notes page go to Darlings. Recommended for Build 2.** NEO does the same without asking.
7. **Text files have no snapshots, Darlings or notes. Recommended.** There is no folder to keep them in. Ctrl+S in a text file still only saves, as approved with T3.

New labels in Build 1: **Snapshots…** in View, **Earlier version**, "Snapshot taken, 10:14 PM: the whole book.", "Snapshot taken, 10:14 PM: 2 chapters changed.", "Saved. Nothing has changed since your last snapshot.", and "This version cannot be read." The others are the walkthrough's own words: Save and take snapshot, Snapshots, Today, Yesterday, Earlier, Taken by you, Start of the day, Before a restore, The whole book, Same as now, Differs from now, No longer in the book, Restore This Chapter, Restore Whole Book.

## Global Constraints

- Never write an original NEO library. Only marked copies and NeoFlash's own library are written. A book that is Reading only shows its snapshots and takes none.
- Keep NEO's names and shapes, so that both programs read each other's snapshots. A snapshot's files are written once and never changed. `snapshot.json` is written last. A folder without it is not a snapshot.
- Text is never replaced, moved or deleted before a copy of it is safely on disk.
- A snapshot that cannot be taken never stops a save. It always stops a restore.
- Restored words are not new words: today, the sprint and the daily goal do not go up.
- Opening a book or looking at snapshots writes nothing.
- Every action has a keyboard route, on Windows and on Linux. System windows come only from `src/dialog.rs`.
- No new crate. Compare size with 5,544,960 bytes, and memory with 26 MB.
- Add `snapshots` to the 95% list in `check.ps1`.

## Review Focus

1. A chapter that cannot be read must never be recorded as an empty one. Restoring that snapshot would wipe it.
2. The computer's clock goes back an hour, or two snapshots fall in one second. The order must stay the order in which they were taken.
3. Another program changes the book between the safety snapshot and the restore. Both versions must survive.
4. NeoFlash is stopped halfway through a whole-book restore. Every chapter must hold its old or its new text, and the safety snapshot must be complete.
5. A long novel: Ctrl+S must not make the writer wait, and the first key of the day must not either.

## Build 1 · Snapshots (0.14.0)

### Task 46: Read and take snapshots

**Files** Create `src/snapshots.rs`, `src/snapshots_tests.rs`. Extend `src/clock.rs`, `src/chapters.rs`, `Cargo.toml`, `check.ps1`.

**Consumes** `import::is_marked`, `recovery::replace`, `progress::count`, `neo::inside`.

**Produces**

- `pub enum Kind { Kept, Day, Restore }`, stored as `k`, `d` and `r`. Any other letter is read and shown without a reason.
- `pub struct Snapshot { pub name: String, pub at: i64, pub kind: Option<Kind>, pub changed: usize, pub words: usize, files: BTreeSet<String> }`, with `at` in milliseconds UTC
- `pub fn list(book: &Path) -> io::Result<Vec<Snapshot>>`, oldest first. No folder gives an empty list.
- `pub struct Version { pub order: Vec<String>, pub titles: Map, pub kinds: Map, pub summaries: Map, pub texts: BTreeMap<String, String> }`
- `pub fn read(book: &Path, all: &[Snapshot], at: usize) -> io::Result<Version>`
- `pub enum Taken { New(Snapshot), Same(Snapshot) }` and `pub fn take(book: &Path, now: &Version, title: &str, kind: Kind, wall: i64) -> io::Result<Taken>`
- `pub fn print(text: &str) -> String`: NEO's `textHash`
- `Book::version(&self) -> io::Result<Version>`: the book as its files are now
- `clock::moment() -> i64` and `clock::local(at: i64) -> (i64, u8, u8)`: day, hour and minute on the writer's clock

**Rules**

- A folder is `snapshots/20261224T121405Z-k-3-84210-x7q2`: time in UTC, kind, chapters changed, words, four random letters or digits. It holds `<chapter id>.html` for each chapter that changed.
- `snapshot.json` has `v` (1), `at` (ISO time with milliseconds), `kind`, `title`, `chapterOrder`, `chapterTitles`, `chapterKinds`, `hashes`, `words`, `changed` and `total`, as in NEO. NeoFlash adds `chapterNotes`, the Outline summaries, as approved with T3. NEO ignores it.
- `print` works on UTF-16 units, with wrapping 32-bit multiplication, and ends with `:` and the number of units.
- A chapter's text in a snapshot is in the newest folder at or before it that holds the file. If none does, reading fails and names the chapter.
- The new time is the clock's, or one millisecond after the last snapshot if that is later. Folders of the same second are put in order by `at` in `snapshot.json`.
- A chapter is left out when its `print` is the one in the last snapshot and some folder holds it. With nothing changed and the same order, titles and kinds, no snapshot is taken, except that `Kept` after another kind is.
- If any listed chapter cannot be read, nothing is taken.
- What another program left unfinished is not touched. What NeoFlash left unfinished is removed when `take` fails, if it can be.

- [x] Failing tests:
  - `prints_are_the_same_as_neos`: `""` is `wvjl67o803:0`, `"a"` is `262p94epp1d:1`, `<p>The ferry</p>` is `w5fcjbgs8x:16`, `<p>മഴ പെയ്തു</p>` is `23bobboo70w:16` and `<p>😀</p>` is `37o1n9iuxq:9`. These come from running NEO's own code.
  - `a_name_carries_what_the_list_shows`: 2026-12-24 12:14:05.678 UTC, kept, 3 chapters, 84,210 words and `x7q2` give the name above, and it is read back.
  - `only_chapters_that_changed_are_written`: two snapshots with one edit between them. The second folder has one chapter, and both read back exactly.
  - `an_unchanged_book_takes_no_second_snapshot`: and one by the writer after one of the day is taken.
  - `a_clock_that_goes_back_keeps_the_order`, `two_in_one_second_keep_the_order`.
  - `a_folder_without_its_list_is_not_a_snapshot`.
  - `an_unreadable_chapter_stops_the_snapshot`: no folder is left.
  - `a_failed_write_leaves_the_book_and_older_snapshots_alone`: fail at every write in turn.
  - `a_missing_text_is_an_error_not_an_empty_chapter`.
  - `reading_only_books_take_none`.
- [x] Implement. Run `./check.ps1` and the Ubuntu tests, tick, commit.

**Result, 24 December 2026.** `src/snapshots.rs` reads and takes NEO's snapshot folders. 450 tests pass on Windows and 440 on Ubuntu. With four rules broken on purpose (the print, the time after the last snapshot, the check for `snapshot.json`, and the removal of an unfinished folder), six tests failed.

Three small differences from the plan. `take` also has `Taken::Empty`, for an automatic snapshot of a book without a word. `Snapshot::at` has whole seconds when it is read from a folder's name, unless two share a second. A chapter whose earlier file is gone is written again in the next snapshot, even if it did not change.

### Task 47: Ctrl+S and the start of a day

**Files** Extend `src/studio.rs`, `src/main.rs`, `src/chapters.rs`, `src/menu.rs` and tests.

**Rules**

- In a book, Ctrl+S saves the chapter. If that works, it takes a `Kept` snapshot. The footer says which of the messages applies, for 6 seconds, in place of the counter, as a finished sprint does.
- If the save fails: no snapshot, and the failure is shown as now. If only the snapshot fails: "Saved. The snapshot could not be taken."
- File → Save reads **Save and take snapshot** in a book, and **Save** in a text file.
- Before NeoFlash first writes to a book on a calendar day, it takes a `Day` snapshot of what is on disk, unless the book has one from that day. Typing, arranging, titles and the Outline all count. Goals and daily counts do not.
- If the `Day` snapshot fails, the save goes on, nothing is said, and it is tried again at the next save.
- An empty new book takes no `Day` snapshot.

- [x] Failing tests: `ctrl_s_saves_then_takes_a_snapshot`, `ctrl_s_with_a_failed_save_takes_none`, `ctrl_s_without_a_change_says_so`, `a_failed_snapshot_is_said_and_the_words_are_saved`, `the_first_change_of_a_day_keeps_how_the_day_began` (its text is the one before the change), `the_second_change_takes_no_other`, `midnight_begins_a_new_day`, `a_text_file_only_saves`, `the_menu_names_what_save_does`.
- [x] Implement.
- [x] Measure Ctrl+S and the first save of a day on a made-up book of 60 chapters and 100,000 words. If either takes more than 100 ms, move the writing off the window's thread with `Task::perform` and keep the order of snapshots. Record the figures.
- [x] Run the checks on both systems, tick, commit.

**Result, 24 December 2026.** Ctrl+S takes a snapshot, and the first change of a day keeps how the day began. 463 tests pass on Windows and 453 on Ubuntu. Ten failed with the two new functions switched off.

Measured on Windows with 60 chapters and 106,800 words, in the window's thread:

| Snapshots already there | First save of a day | Later save | Ctrl+S |
|---|---|---|---|
| None | 78 ms | 5 ms | 16 ms |
| 400 | 25 ms | 7 ms | 20 ms |
| 1,500 | 21 ms | 5 ms | 19 ms |

At first Ctrl+S opened every snapshot's folder and took 334 ms with 1,500 of them. So `snapshot.json` now also has `holders`, which names the folder that has each chapter's words. NEO ignores it. Where it is missing or no longer true, the folders are looked through as before. Everything stays below 100 ms, so nothing was moved off the window's thread.

As in NEO, a day that already has a snapshot of any kind gets no `Day` snapshot. Ctrl+S on the title page takes one too. If only the title or the order changed, it says "no chapters changed".

### Task 48: The list and an earlier version

**Files** Create `src/versions.rs`, `src/versions_tests.rs`. Extend `src/main.rs`, `src/studio.rs`, `src/menu.rs`.

**Produces**

- `pub enum Gone { Nothing, All, Words(Vec<usize>) }` and `pub fn gone(old: &[String], now: &[String]) -> Vec<Gone>`: NEO's `wordsGone`
- `pub fn when(at: i64, now: i64) -> String`: "today at 10:14 PM", "yesterday at 9:40 PM", "Dec 18 at 8:12 AM"
- `Msg::Snapshots`, `Msg::Version(String)`, `Msg::VersionChapter(String)`

**Rules**

- View → Snapshots… opens the list on the right, with the newest one chosen. It is grouped under Today, Yesterday and Earlier. Each row has the time, the reason, and "The whole book", "2 chapters changed" or "No chapters changed". With none, it says "Press Ctrl+S to save and take a snapshot."
- The page shows "Your book, yesterday at 9:40 PM", then "2 chapters differ from now. Read only.", then the chapters with their names as they were, each marked Same as now, Differs from now or No longer in the book. The first one that differs is open.
- The open chapter is drawn as a page. Words that the book no longer has are underlined and shaded, and a line says so. Words are never marked by colour alone.
- Up and Down move in the list, Tab goes to the chapters and then to the buttons, Enter opens. Escape goes back to the manuscript, at the caret that was left.
- Nothing can be typed. Copy works. The words shown do not change the count, today or a sprint.
- A version that cannot be read says "This version cannot be read." with the reason, and the list stays.
- Below 900 wide, the list takes the place of the chapters' list on the left. At 780 × 480 everything can be reached by keys.

- [x] Failing tests:
  - `gone_words_are_those_neo_marks`: old "The ferry left at six.", "Meera turned the blue envelope over.", "Gone line here." and "", now "The  ferry left at six." and "Meera turned the envelope over twice.", gives nothing, words 3 and 5, all, and nothing. From NEO's own code.
  - `times_are_said_as_the_writer_reads_them`: with midnight, noon and a change to summer time.
  - `the_list_is_grouped_and_newest_first`, `an_empty_list_says_how_to_begin`.
  - `the_first_chapter_that_differs_is_open`, `a_chapter_that_left_the_book_is_named`.
  - `keys_reach_everything_and_escape_returns_to_the_caret`.
  - `looking_writes_nothing`: the folder's hashes before and after.
  - `an_unreadable_version_keeps_the_list`.
- [x] Implement. Look at it by keys on Windows at 1050 × 780 and 780 × 480, in Paper and in Night, with Malayalam in the text.
- [x] Run the checks on both systems, tick, commit.

**Result, 24 December 2026.** View, Snapshots… lists the snapshots and shows the book as it was. 483 tests pass on Windows and 473 on Ubuntu. Six failed with four rules broken on purpose. The expected gone words come from running NEO's own `wordsGone`. Looked at by keys on Windows at 1050 by 780 and 780 by 480, in Paper and Night, with English and Malayalam.

- Up and Down in the list show a snapshot at once. Tab goes on to the chapters, then to the buttons. Page Up, Page Down and Space scroll the old page. Escape returns to the manuscript at the same place.
- Words that are gone are underlined and shaded, and a line at the top says what that means. Words that now stand in another chapter are not marked.
- Below 900 wide, both lists share the left side.
- **Differs from NEO:** the old page is drawn, not an editor, because the editor cannot underline. So a part of it cannot be selected with the keys or the mouse. Edit, Copy (Ctrl+C) copies the whole open chapter.
- An unreadable version keeps the list usable. An unreadable `snapshots` folder has its own message, "The snapshots cannot be read."
- Looking also showed an older fault on the writing page, repaired in a commit of its own: since 0.11.0 the separate size for Malayalam and the other Indic scripts was not used there.

### Task 49: Restore a chapter or the book

**Files** Extend `src/versions.rs`, `src/chapters.rs` (`ListEdit::Kind { id: String, kind: String }`, with `apply` and `inverse`), `src/arrange.rs`, `src/shelf.rs` (`Ask::Restore { name: String, chapter: Option<String>, failed: Option<String> }`).

**Produces** `pub fn plan(now: &Version, old: &Version, chapter: Option<&str>) -> Plan`, with `chapters` and `edits` for one `Step`, and `changing`, `returning` and `leaving` as names for the question.

**Rules**

- Both restores ask first: "Restore this chapter?" or "Restore the whole book?". The question lists what goes back, what returns to the book and what leaves it because it was added later. It then says that Notes, Outline summaries and Darlings stay as they are, and that a snapshot of the book as it is now is taken first. The buttons are Cancel, which has the focus, and Restore.
- Restore saves the page, takes a `Restore` snapshot, then makes one step. If the snapshot fails: "The safety snapshot could not be taken. Nothing was changed.", and Restore becomes Retry.
- One chapter gets its text and its old title. If it had left the book, it goes back after the nearest chapter before it that is still there, with its kind and its summary.
- The whole book gets its old order, titles, kinds and texts. Chapters added since leave the list, and their files stay.
- Chapters that are the same as now are not written.
- If a chapter that has to change is damaged or not supported, nothing is restored and the reason is given.
- Afterwards the restored chapter is on the page, and "Restored from yesterday at 9:40 PM. Ctrl+Z undoes it." is said. Ctrl+Z gives back the exact book. Undo never removes a snapshot.
- Restore Whole Book is not offered when nothing differs.

- [x] Failing tests:
  - `one_chapter_goes_back_with_its_title`, `a_chapter_that_left_returns_to_its_place`, `the_whole_book_goes_back`: compared with the files, character for character, with Malayalam, footnotes and hidden lines.
  - `undo_gives_back_the_exact_book`, and Redo restores it again.
  - `a_failed_safety_snapshot_changes_nothing_and_can_be_retried`.
  - `a_restore_stopped_at_any_write_loses_nothing`: stop at every write in turn and open the book again.
  - `another_programs_change_is_kept_beside_the_restored_one`.
  - `restored_words_are_not_todays`: also during a sprint.
  - `notes_summaries_and_darlings_stay`: the three files are unchanged.
  - `the_question_names_what_changes`, `cancel_changes_nothing`.
  - `a_damaged_chapter_stops_the_restore`.
- [x] Implement.
- [x] Run the checks on both systems, tick, commit.

**Result, 24 December 2026.** Restore This Chapter and Restore Whole Book work, and one Ctrl+Z takes either back. 504 tests pass on Windows and 494 on Ubuntu. Six failed with five rules broken on purpose. One test stops a whole-book restore at every write, once as a failed write and once as a crash. The book can be opened each time, and the safety snapshot has every word. Done by keys on Windows at 1050 by 780 and 780 by 480.

- The code is in `src/restore.rs`. `plan` compares two versions, and the same function gives the changes for Undo.
- If several chapters lose words in one step, they are now all written before the list and all go back when one fails. Before, only one failed chapter could be shown.
- Testing found a fault in Undo: a step that gave several chapters other words, without a change to the list, was taken back in the first chapter only. Repaired.
- A chapter that returns may find an older file of its own that no list names. Its words are set aside as `chapters/<id>.html.<random>.bak`. NEO overwrites that file.
- When only the order changed, the view says "Every chapter is the same as now, in another order", and only Restore Whole Book is offered.
- The words of a Contents page are built, so they are never compared or restored.
- If the safety snapshot fails, the message also gives the reason.

### Task 50: Accept and record 0.14.0

- [x] Extend `tools/check-neo-copy.js`. NEO's own code lists and reads the snapshots that NeoFlash took, and NeoFlash reads some that NEO took. Compare every chapter's text.
- [x] Set the version to 0.14.0. Run `./check.ps1`, the Ubuntu tests and Clippy, and rebuild.
- [x] By keys in the real program, with a made-up book: write, Ctrl+S, change two chapters, look at the earlier version, restore one, undo, restore the book, close and open again. Make the snapshots folder read-only and try a restore.
- [x] Record results, size and memory in [review](../../design/review.md). Update parity (S03), terminology, README, the keyboard list and the [handoff notes](../README.md). Commit. Ask the writer to try it.

**Result, 24 December 2026.** 0.14.0 is built, checked and [recorded](../../design/review.md#n6-build-1-native-results--24-december-2026). NEO's own code and NeoFlash put together the same versions of a book, with snapshots taken by both programs. The walk by keys passed, with a snapshots folder that refused writing.

- `tools/check-neo-copy.js --snapshots` works on a duplicate and prints what NEO put together. The ignored test `versions_match_what_neo_put_together` compares it with NeoFlash.
- A restore takes no new safety snapshot when the last one already holds the book exactly.

## Build 2 · Darlings (0.15.0)

Tasks 51 to 54, with steps to be written when it starts: `darlings.json` in NEO's shape (`id`, `html`, `text`, `chapterId`, `chapterLabel`, `anchorPrefix`, `anchorSuffix`, `date`); Move to Darlings (Ctrl+Shift+D and Edit), saved there before it leaves the page; the page of Darlings with Restore, "Where should this go?" and Delete forever; and removing a chapter that has writing.

Already approved: only one exact match of the wording around a passage is a certain place. Everything else asks. A selection across chapters is refused. Dragging has no tab to drop on under choice 2, so the keyboard and the menu are the ways in.

## Build 3 · Notes (0.16.0)

Tasks 55 to 57, with steps to be written when it starts: `notes.html` and `notes-<chapter id>.html`, each with its own caret, undo and recovery; the list of pages with the chapter's summary above its notes; and **Chapter notes pages** in Options, off at first as in NEO. A page that has notes always stays within reach. When another program changed a page, both versions are kept, as NEO's `.bak` does. A chapter with notes can then be joined, and its notes go along.

## Not in N6

Deleting single snapshots, daily ZIP backups (S04), sticky notes and placeholders beside Notes, inserting or editing footnotes (N02), notes from two devices beyond keeping both versions, and snapshots of text files.
