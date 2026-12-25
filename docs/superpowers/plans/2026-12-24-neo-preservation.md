# N6 · Snapshots, Darlings and Notes: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. Commit on `main`, one tested commit for each task.

**Status** Written on 24 December 2026, after the writer said "Go ahead with the next set". The writer approved it on the same day, with its seven recommended choices and the new labels: "Approved. Go AFK." Builds 1 and 2 are built as 0.14.0 and 0.15.0. The steps of Build 3 are approved, and Tasks 56 to 60 are built.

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

A version number here marks a build. Neither is released until the writer asks. All three builds have their full steps below. The steps of a build are written when it starts, as for N4 and N5, and are shown to the writer first.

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

**Status** Steps written on 24 December 2026, after Build 1. **Approved** by the writer on 25 December 2026, with the four recommended choices. Tasks 51 to 55 are built, as 0.15.0. The writer has not tried it yet. The plan of N6 as a whole, with choices 2, 5, 6 and 7 above, is approved.

**What the writer gets** Select a passage and press Ctrl+Shift+D. It leaves the page and waits in Darlings, which opens from View. From there it goes back to its old place, or to a place the writer chooses. A chapter that has writing can be removed from the list, and its words wait in Darlings too.

**Already approved with T3 and N6** A passage is safe in Darlings before it leaves the page. Only one exact match of the wording around it is a certain place, and everything else asks. Delete forever asks first. Undo works for all of it. Dragging to a tab is left out, because there are no tabs.

### Choices for the writer

1. **A list on the left and the chosen Darling on a page. Recommended.** It is the same screen as Snapshots, with the same keys, and a whole removed chapter has room. The mockup shows every Darling in full, one below the other, which is long to go through by keys.
2. **"Where should this go?" shows the passage in the page itself. Recommended.** Choose a chapter on the left. The passage stands in it, underlined and shaded, and Up and Down move it from paragraph to paragraph. Enter is Place here, and Escape is Cancel. The mockup has two drop-down lists and a small preview.
3. **The Outline lines and notes page of a removed chapter become Darlings of their own. Recommended.** NEO does this with the notes page, and drops the Outline lines. The question says what goes along. The alternative keeps refusing to remove a chapter that has them.
4. **A removed chapter comes back as a chapter only with Ctrl+Z or from Snapshots. Recommended.** From Darlings, its words go into a chapter that exists, as in NEO. The alternative adds "As a new chapter" to the places.

New labels: **Darlings** in View, "Remove this chapter?", "Its words go to Darlings.", "Its Outline lines go to Darlings.", "Its notes go to Darlings.", **Remove**, "Chapter removed. Its words are in Darlings. Ctrl+Z brings it back.", "This chapter has flags from NEO and cannot be removed yet.", and "Darlings cannot be read." The others are the walkthrough's or NEO's own words: Move to Darlings, Restore, Delete forever, "Delete this Darling forever?", Where should this go?, Place here, "Moved to Darlings. Ctrl+Z brings it back.", "Select a passage first, then press Ctrl+Shift+D.", "Darlings could not be saved, so the passage stayed on your page.", "The chapter could not be saved, so the passage stayed in Darlings.", "Deleted. Ctrl+Z brings it back." and "From 2 · The Storm · Dec 24 · 14 words".

### Constraints for this build

The [global constraints](#global-constraints) hold, with these.

- `darlings.json` keeps NEO's shape: a list, newest first, of `id`, `html`, `text`, `chapterId`, `chapterLabel`, `anchorPrefix`, `anchorSuffix` and `date`. Fields and entries that NeoFlash does not know stay as they are, in their order.
- NeoFlash adds one field, `neoflash`, which NEO keeps and ignores: `{"joins": [bool, bool], "gap": n, "taken": {"2026-12-24": n}}`. `joins` says whether the first and last lines were parts of a paragraph. `gap` counts the empty paragraphs between the words before and the cut. `taken` is what the move took from a day. Without the field, NEO's own rules for Restore apply.
- The file is read again before every change, and only the one entry is added or taken out. Another program's Darlings are never lost.
- Adding to Darlings comes before the book is written, and taking out comes after. After a crash the words may be in both places, never in neither.
- Compare size with 5,758,976 bytes, and memory with 28 MB. Add `darlings` to the 95% list in `check.ps1`.

### Review focus

1. A passage from the middle of one paragraph to the middle of another, with italics and Malayalam, must return character for character, also after closing and opening the book.
2. NEO counts 60 UTF-16 units, so it can cut an emoji in half and write half of it. `serde_json` refuses such a file. It has to be read all the same, without the half.
3. The wording before and after appears twice. NEO takes the first. NeoFlash has to ask.
4. Undo a move after NEO changed `darlings.json` or the chapter. No version may be lost.
5. A restored Darling must not count as new words, and must give back what the move took on the same day.

### Task 51: The file, and a passage out and in

**Files** Create `src/darlings.rs`, `src/darlings_tests.rs`. Extend `src/markup.rs`, `src/markup_tests.rs`, `src/main.rs` (`mod darlings`), `check.ps1`.

**Consumes** `chapters::{write, id}`, `import::is_here`, `markup::Chapter`.

**Produces**

- `pub struct Passage { pub html: String, pub text: String, pub joins: [bool; 2], pub gap: usize }` in `markup.rs`
- `Chapter::cut(&self, a: Place, b: Place) -> Result<(Chapter, Passage, Place), Protected>`: the rest, the passage, and where it was
- `Chapter::put(&self, at: Place, passage: &Passage) -> Result<(Chapter, Place, Place), Protected>`: with the start and end of what came in
- `Chapter::around(&self, at: Place) -> (String, String)`: NEO's prefix and suffix, at most 60 UTF-16 units, never half a character
- `Chapter::finds(&self, words: &str) -> Vec<usize>` and `Chapter::spot(&self, offset: usize, gap: usize) -> Place`, both counted in NEO's plain text, which has no mark between paragraphs
- `pub struct Darling(Value)` with `id()`, `html()`, `text()`, `chapter() -> Option<&str>`, `label()`, `date()`, and `Darling::new(passage: &Passage, chapter: Option<&str>, label: &str, around: Option<(String, String)>, at: i64) -> Self`
- `pub enum Edit { Add { at: usize, darling: Darling }, Drop { id: String } }`
- `pub fn list(book: &Path) -> io::Result<Vec<Darling>>` and `pub fn change(book: &Path, edits: &[Edit]) -> io::Result<Vec<Edit>>`, which answers with the edits that undo it
- `pub enum Home { Sure(Place), Unsure { why: &'static str, at: Vec<Place> } }` and `pub fn home(chapter: Option<&Chapter>, darling: &Darling) -> Home`

**Rules**

- Whole paragraphs keep their exact source, also with footnotes and marks that NeoFlash does not know. Part of such a paragraph is refused, as when typing.
- A whole paragraph takes its line along. The last paragraph of a chapter leaves an empty one.
- `home`: exactly one match of prefix and suffix together is `Sure`. With both empty, an empty chapter is `Sure` at its start. The reasons are the walkthrough's: "Its chapter is no longer in the book.", "Its chapter has new writing.", "The wording around it appears more than once." and "The wording around it has changed."
- No file is an empty list. A file that is not a list is an error, and is never written over.

- [x] Failing tests:
  - `a_passage_returns_character_for_character`: for every pair of places in a chapter with English, Malayalam, italics, a section break, empty paragraphs, a gray line and a footnote, `put` after `cut` gives the same `html()`, or `cut` is refused.
  - `half_an_emoji_at_the_edge_is_left_out`: `"anchorPrefix":"\ude00 left"` is read as " left", and the other entries are unchanged after a write.
  - `only_one_exact_match_is_certain`, with each of the four reasons.
  - `what_neo_wrote_keeps_its_fields_and_order`, `a_list_that_cannot_be_read_is_not_written_over`.
  - `another_programs_darling_survives_a_change`: one is added to the file between `list` and `change`.
- [x] Implement.
- [x] Break three rules on purpose and see the tests fail. Run the checks on both systems, tick, commit.

**Built** on 25 December 2026. Nothing on the screen changes yet.

- The passage code is in its own file, `src/passage.rs`, and not in `src/markup.rs`.
- `change` also takes the watcher that `snapshots::take` has, so that Task 52 can stop at every write.
- `gap` counts lines down from the last words before the passage, and 0 is the same line. Counting only empty paragraphs could not tell the end of one paragraph from the start of the next, or place a passage between lines of verse.
- `neoflash` has one more field, `line`: the passage ended the chapter and left an empty line. A return uses that line up, and words written on it since stay a paragraph of their own.
- Whole paragraphs take the hidden notes and spaces above them along, so that they come back exactly.
- When `darlings.json` is gone, `darlings.json.tmp` or `.bak` is read, as in NEO.
- A Darling that NEO made from inside a paragraph has no paragraph of its own. Task 53 has to give it one when the writer chooses a place between two paragraphs.

**Checked** The test cuts between every two places of a chapter with all of the kinds above, and says exactly which cuts may be refused. Four rules were broken on purpose, and tests failed each time: more than one match, half an emoji, a list that cannot be read, and the empty line. `check.ps1` passes with 521 tests and 93.72% of lines, and Ubuntu with 511. Clippy reports nothing on both.

### Task 52: Move to Darlings

**Files** Extend `src/darlings.rs`, `src/history.rs`, `src/arrange.rs`, `src/menu.rs`, `src/main.rs`, `src/today.rs`.

**Produces** `Step { …, darlings: Vec<darlings::Edit>, darlings_back: Vec<darlings::Edit> }`, which `turned` swaps, and `Msg::Darling(darlings::Act)` with `Act::Move`.

**Rules**

- Ctrl+Shift+D, or Edit → Move to Darlings, on Windows and in the bar on Linux. Without a selection that has words: "Select a passage first, then press Ctrl+Shift+D." In a text file and in a book for reading only, the menu line is off.
- The page is saved first. Then one step: the passage goes into `darlings.json`, then the chapter is written without it. If the first fails, nothing changes and the message says so. If the second fails, the passage is taken out of Darlings again.
- The caret stays where the passage was. "Moved to Darlings. Ctrl+Z brings it back." is said.
- Undo writes the chapter first, then takes the passage out of Darlings. Redo does it all again with the same `id`.
- Moving counts as deleting. What it takes from today is noted in `taken`, and undo gives it back, as now.

- [x] Failing tests:
  - `a_passage_is_in_darlings_before_it_leaves_the_page`: stop at every write in turn, as a failure and as a crash. The words are always in the chapter or in Darlings.
  - `undo_and_redo_move_it_back_and_forth`: both files, character for character.
  - `darlings_that_cannot_be_saved_leave_the_page_alone`.
  - `undo_after_neo_changed_the_list_keeps_both`.
  - `nothing_selected_says_what_to_do`, also for a gray line, a title and the title page.
  - `today_goes_down_and_comes_back`, also during a sprint.
- [x] Implement. Try it by keys in the built program with a passage of two half paragraphs.
- [x] Run the checks on both systems, tick, commit.

**Built** on 25 December 2026. Darlings can be filled, but there is no page to look at them yet: until Task 53, Ctrl+Z is the way back in NeoFlash. NEO shows them.

- The code is in its own file, `src/aside.rs`. A move is one step in the undo history of the book, next to typing, and is never joined with another step.
- The line in the Edit menu is there only while words are selected on a page that can be changed. That is how the other commands of the menu work.
- Two messages are new: "The chapter could not be saved, so the passage stayed on your page." and "The passage is back. Darlings could not be saved, so it is there too."
- The message about a move goes away when the move is undone.
- `took` notes in `neoflash.taken` what the move took from the writing day, such as `{"2026-12-25": 3}`. It is absent when the move took nothing. Task 53 gives it back.
- A selection of gray lines, section breaks or spaces only has no words, so it asks for a passage. Part of a gray line together with other words is refused, as when typing.
- Keys with Ctrl are now read by their place on the keyboard when it writes Malayalam. Before, only some of them were.
- `chapters::fault` lets a test stop the whole program at any step of writing a file.

**Checked** Moving, undoing and redoing were stopped at every step of writing, as an error and as a crash. This found one real fault, now repaired: when the computer reports an error although the chapter is already written, the passage was taken out of Darlings as well. A drive on a network can do that. Six rules were broken on purpose. Five were caught, and the sixth was a second guard that did nothing, so it was removed. In the built program, by keys, a passage from the middle of one paragraph to the middle of another, with Malayalam, went and came back character for character, also from the Edit menu, and a chapter that could not be saved kept it. `check.ps1` passes with 532 tests and 93.77% of lines, and Ubuntu with 522. Clippy reports nothing on both. `neoflash.exe` has 5,831,168 bytes, 72,192 more than 0.14.0, and uses 27 MB. The command on a Mac, and with a real Malayalam keyboard, was not tried by hand.

### Task 53: The Darlings page, Restore and Delete forever

**Files** Create `src/darlings_view.rs`. Extend `src/darlings.rs`, `src/main.rs` (`Screen::Darlings`), `src/shelf.rs` (`Ask::Forever { id: String }`), `src/menu.rs`.

**Consumes** The layout and the drawn page of `src/versions_view.rs`. Move what both screens need into functions there, and do not copy it.

**Rules**

- View → Darlings opens the newest. Each row has the first words, then "From 2 · The Storm · Dec 24 · 14 words", or characters if those are counted. Empty, the page says "When a passage you love no longer fits, select it and press Ctrl+Shift+D. It leaves the page and waits here."
- Up and Down choose, Tab goes to Restore, Delete forever and Close, and Escape returns to the caret that was left. Ctrl+C copies the whole Darling. The Delete key is Delete forever, which asks, with Cancel in focus.
- Restore puts a passage with a certain place straight back, opens its chapter and selects it. "Restored to 2 · The Storm. Ctrl+Z undoes it." is said.
- Otherwise "Where should this go?" opens with the reason below it, as in choice 2. It starts at the first matching wording, or at the end of its old chapter, or of the last chapter. Chapters that cannot be written are not offered.
- The chapter is saved with the passage before Darlings lets it go. If that fails, the passage stays in Darlings and the message says so.
- Restored words are not new. They give back what `taken` has for the writing day that is still going, and nothing for an earlier day.
- A book for reading only shows its Darlings, without Restore and Delete forever.

- [x] Failing tests:
  - `a_certain_place_is_used_without_asking`, `an_uncertain_place_asks_and_shows_the_passage_there`, `cancel_leaves_it_in_darlings`.
  - `a_passage_lands_once`: stop at every write in turn. It is never in neither place.
  - `delete_forever_asks_and_undo_returns_it_to_its_row`.
  - `a_darling_from_neo_goes_where_neo_would_put_it`: whole paragraphs after the paragraph of the cut, words at the cut.
  - `restored_words_give_back_only_what_moving_took`: on the same day, and on the next.
  - `keys_reach_everything_and_escape_returns_to_the_caret`, `looking_writes_nothing`.
  - `a_list_that_cannot_be_read_says_so`.
- [x] Implement. Look at it by keys on Windows at 1050 × 780 and 780 × 480, in Paper and in Night, with Malayalam, and with a Darling of 20,000 words.
- [x] Run the checks on both systems, tick, commit.

**Built** on 25 December 2026. View → Darlings shows them, puts them back and deletes them.

- What the page does is in `src/darlings_page.rs`, and how it is drawn in `src/darlings_view.rs`. The head, the rows, the page and its words come from `src/versions_view.rs`, which both screens now use.
- "Where should this go?" begins with the keys on the page, which has a ring then. Tab goes to the chapters, and then to Place here and Cancel. Enter is Place here from the page and from the chapters.
- A passage gets a paragraph of its own at every place that is offered, except at a matching wording inside a line. A place where the file would be read back as other lines is passed over.
- If the chapter changes in another program while the question is open, nothing is written. The question shows the chapter again and says "Its chapter has new writing."
- Ctrl+Z and Ctrl+Y on the Darlings page only undo and redo a deletion. Typing is never undone while the page is out of sight.
- `neoflash.unit` notes what `neoflash.taken` counts. A sprint that is still running gets its words back too.
- Every message about Ctrl+Z on the page goes away when Darlings opens.
- New messages: "It is back in Darlings.", "This Darling is no longer there.", "Its chapter can only be read here.", "Its place is in a part that cannot be changed yet.", "No chapter can take this passage.", "This Darling holds something that NeoFlash cannot write without losing it.", "Darlings could not be saved. Nothing was changed." and "The book changed in another program, or it cannot be saved."

**Checked** Restoring, and undoing that, were stopped at every step of writing, as an error and as a crash. The passage was always in the chapter or in Darlings. Ten rules were broken on purpose. Six were caught at once, three needed a new test, and one was tried with the text of the code as it is now. All ten are caught. In the built program, by keys, at 1050 × 780 and 780 × 480, in Paper and in Night: a certain place, a passage with Malayalam and bold in another chapter, and deleting, each with its undo, and the chapter was then the same character for character. This found three faults, now repaired: Tab did not go where the page said, nothing showed that the page had the keys, and a message about Ctrl+Z was shown where it was not true. A Darling of 20,000 words opens in 6 ms and moves from place to place in 2 ms. `check.ps1` passes with 556 tests and 93.77% of lines, and Ubuntu with 546. Clippy reports nothing on both. The first run on Ubuntu had the known fault of a test, "Recovery is busy". `neoflash.exe` has 5,934,592 bytes, 175,616 more than 0.14.0. It uses 28 MB, 63 MB while a Darling of 20,000 words is shown, and 31 MB after that. The page on Linux and on a Mac was not looked at.

### Task 54: Remove a chapter that has writing

**Files** Extend `src/chapters.rs` (`may_remove`, `has_marks`), `src/arrange.rs`, `src/shelf.rs` (`Ask::Remove { id: String }`), `src/darlings.rs`.

**Rules**

- Delete or Backspace on an entry in the chapter list, as now. An empty entry goes without a question, as now. One with words, a title, Outline lines or notes asks "Remove this chapter?", names it with its number of words, and says what goes to Darlings. Cancel has the focus.
- Its words become a Darling with NEO's label, "deleted Chapter 2" or the name of the page, and no `chapterId`. Outline lines become one labelled "outline for Chapter 2", and the notes page "notes for Chapter 2". They are saved there before the list changes.
- As NEO does, `text` holds the first 2,000 characters and `html` all of it. The number of words is counted from `html`.
- One Ctrl+Z puts the chapter back in its place with its title, kind, words and Outline lines, and takes the Darlings out. The chapter's own files are never deleted, by approved choice 5.
- The last chapter stays. A chapter with flags from NEO, or one that is damaged, stays with the reason.
- Darlings that came from a chapter no longer stop it from being joined or removed. Their place is gone afterwards, so Restore asks.
- Removing words takes from today what deleting them by hand would.

- [x] Failing tests:
  - `a_chapter_with_writing_asks_and_goes_to_darlings`, `cancel_keeps_the_chapter`, `an_empty_one_still_goes_without_asking`.
  - `outline_lines_and_notes_go_along`, `one_undo_brings_all_of_it_back`: every file, character for character.
  - `a_removal_stopped_at_any_write_loses_nothing`.
  - `the_last_a_damaged_and_a_flagged_chapter_stay`.
  - `darlings_from_a_chapter_do_not_stop_a_join`.
- [x] Implement. Try it by keys.
- [x] Run the checks on both systems, tick, commit.

**Built** on 25 December 2026. Delete in the chapter list removes a chapter that has writing, after a question.

- The question, the Darlings and the undo are in `src/removal.rs`. `src/arrange.rs` asks it from the list. Backspace on the page and in the Outline still takes only what is empty.
- A page that is not a chapter, such as a Dedication, asks "Remove this page?" and is called by its name. The words of a Contents page are built from the other chapters, so only its notes go along.
- Everything is read again after the answer. What another program wrote meanwhile goes along, and flags or a damaged chapter stop it.
- In Darlings a removed chapter says "Deleted Chapter 2", without "From", because it did not come out of a chapter that is still there.
- The three Darlings of one chapter are dated one millisecond apart. NEO names a Darling by its time, and two with the same name would count as one.
- NEO drops Outline lines and deletes the chapter's file. NeoFlash keeps both.
- New messages, besides the approved ones: "Remove this page?", "Dedication removed. …" with the page's own name, "The notes of this chapter cannot be read, so it stays.", "Not changed · The list of chapters is damaged." and "The chapter is back. Darlings could not be saved, so its words are there too."

**Checked** Removing, and undoing that, were stopped at every step of writing: as one error, as two in a row and as a crash. The writing was always in the book or in Darlings. Fourteen rules were broken on purpose. Twelve were caught at once, one needed a new test, and one showed a fault, below. Faults found and repaired before the commit: three Darlings made in one moment could have had the same name, and one would then have been lost; a list that could not be read counted as one that has the chapter; an error after Darlings was written left copies there; and with a damaged list the writing was copied to Darlings although nothing was removed. In the built program, by keys, at 1050 × 780 in Night: Cancel, removing from another page, the three Darlings, undo and redo. Every file was then the same, except that two fields of `book.json` had changed places. The menu was chosen by a message to the window, because another program was in front. `check.ps1` passes with 573 tests and 93.85% of lines, and Ubuntu with 563. Clippy reports nothing on both. A test for linked folders failed once in one run, because Windows' own `mklink` failed, and passed in every run after that. `neoflash.exe` has 5,967,360 bytes. The question on Linux and on a Mac was not looked at.

### Task 55: Accept and record 0.15.0

- [x] Extend `tools/check-neo-copy.js` with `--darlings <library> <book> <new folder>`. NEO's own `mergeSidecar` keeps what NeoFlash wrote, with its field. NEO's `findDarlingPosition` finds the same place for every Darling that NeoFlash calls certain, and NeoFlash reads one that NEO wrote.
- [x] Set the version to 0.15.0. Run `./check.ps1`, the Ubuntu tests and Clippy, and rebuild.
- [x] By keys in the real program, with a made-up book: move part of a paragraph and two whole ones, close, open, restore each, undo, change the wording and restore again, delete one forever and undo, remove a chapter, undo. Close `darlings.json` to writing and try a move.
- [x] Record results, size and memory in [review](../../design/review.md). Update parity, terminology, README, the keyboard list and the [handoff notes](../README.md). Commit. Ask the writer to try it.

**Accepted** on 25 December 2026, for the writer to try. Results are in [review](../../design/review.md#n6-build-2-native-results--25-december-2026). The Keyboard shortcuts window also names Delete in the chapter list.

## Build 3 · Notes (0.16.0)

**Status** Steps written on 25 December 2026, after the writer said "Write the Notes steps". **Approved** on the same day, with the three recommended choices and the new labels: "Approve, start Task 56". Tasks 56 to 60 are built.

**What the writer gets** View, then Notes, opens a page beside the story for anything worth remembering. The book has one page. With **Chapter notes pages** on in Options, each chapter has one too. Each page keeps its own caret and undo, and notes never count as story words.

**Already approved with T3, T4 and N6** Notes opens on the page of the chapter being written, or on the book's page if that chapter has none and the option is off. The chapter's Outline summary stands above its notes. The option is off at first. A page with notes on it stays in the list with the option off, and when its chapter becomes another kind of page. Escape goes back to the story. There are no tabs.

### Choices for the writer

1. **A list on the left and the page on the right. Recommended.** It is the same screen as Darlings and Snapshots, with the same keys, except that the page can be written on. The alternative puts notes beside the story in one window. That narrows the page, and the keyboard then has two places to write.
2. **A chapter that leaves the book takes its notes to Darlings, also when Restore Whole Book takes it out. Recommended.** Removing a chapter does this already. Today a whole-book restore leaves the notes of a newer chapter in a file that nothing opens. The question before a restore would say so. This changes the approved line "Notes, Outline summaries and Darlings stay as they are.", and replaces the T3 choice to list such pages as "No longer in the book". The alternative lists them. But NEO keeps the files of joined and removed chapters too, so notes that are already in Darlings or on another page would show twice.
3. **One switch for every book. Recommended.** Chapter notes pages is kept in NeoFlash's own library, as Count is. A NEO library that was imported keeps its own setting unchanged for NEO. The alternative follows each imported library, so the same menu would act differently from book to book.

New labels: **Notes** in View, "Notes for the whole book", "Its notes go to Darlings: 7 · The Storm", "Notes not saved · " with the reason, "This page also changed in another program. That version is kept beside it as notes.html.bak.", "These notes cannot be read." and "This chapter has Outline lines or flags and cannot be joined yet." The others are the walkthrough's or NEO's own words: The Book, Notes list, "No notes yet", "Notes for this chapter", Outline, and Chapter notes pages with "A notes page for each chapter, beside the book’s own."

### Constraints for this build

The [global constraints](#global-constraints) hold, with these.

- The files are NEO's: `notes.html` and `notes-<chapter id>.html` in the book's folder. An empty chapter page has no file until something is written. Opening or reading a page writes nothing.
- The story's editor is never used for notes. `App::editor`, `OpenBook::current` and `save_chapter` always mean the story, so notes cannot be saved into a chapter or counted.
- A page that cannot be read is shown as "These notes cannot be read." It is never shown as empty and never written.
- Only one thing is unsaved at a time. The story is saved before Notes opens, and a page is saved before another opens. If that fails, the screen stays where it is and says why.
- When another program changed the page, its words are kept as `notes.html.bak`, or `.bak2`, `.bak3` when that name holds other words. Then the page is written, as in NEO. NeoFlash makes no other `.bak` beside a notes page.
- No new crate. Compare size with 5,967,360 bytes, and memory with 28 MB. Add `notes` to the 95% list in `check.ps1`.

### Review focus

1. Notes and story must not mix: type in Notes, let the timer save, press Ctrl+Z, and close. The chapter's file and today's count stay the same to the byte.
2. NEO lets a page begin with words that are in no paragraph. NeoFlash shows such words now but does not let them be changed. They must be editable, and unchanged if they are not touched.
3. NeoFlash is stopped while notes are unsaved. The next start must bring them back to the same page and caret, and not into the story.
4. A NEO page with a pasted picture, a list or a link: what NeoFlash does not know stays as it is, and the rest can be written.
5. A novel of 100 chapters with notes: opening Notes must not make the writer wait. The list may fill in after the page.

### Task 56: The files, and what NEO writes in them

**Files** Create `src/notes.rs`, `src/notes_tests.rs`. Extend `src/markup.rs`, `src/markup_tests.rs`, `src/chapters.rs`, `src/main.rs` (`mod notes`), `check.ps1`.

**Consumes** `Book::ready`, `import::is_here`, `neo::inside`, `chapters::{write, Watch}`, `markup::Chapter`.

**Produces**

- `pub enum Page { Book, Chapter(String) }` with `file(&self) -> String`
- `Book::notes(&self, page: &Page) -> io::Result<String>`: `""` when there is no file
- `pub enum Kept { Done, Beside(String) }` and `Book::keep_notes(&self, page: &Page, html: &str, expected: &str, at: Watch<'_>) -> io::Result<Kept>`
- `Chapter::of_notes(html: &str) -> Option<Chapter>`: as `parse`, and loose words can be edited
- `Book::notes_page` as now, on top of `notes`

**Rules**

- Loose words made only of text, `b`, `strong`, `i`, `em` and `br` are read as a paragraph. They get a `<p>` only when that paragraph is changed. Chapters are read as before.
- `keep_notes` reads the file again first. If it holds `expected` or `html`, or has no words and no picture, nothing is kept beside. A name that already holds the same words is used again.
- The kept version is written before the page. Any failure leaves the page as it was.

- [x] Failing tests:
  - `words_outside_a_paragraph_can_be_changed`: `Ask Appu<p>Tide</p>` is written back exactly when untouched. With "!" after "Appu" it is `<p>Ask Appu!</p><p>Tide</p>`. `Chapter::parse` of the same still protects the line.
  - `what_is_not_known_stays`: a page with an `<img>`, a `<ul>` and a link, with one other paragraph changed.
  - `both_versions_are_kept_as_in_neo`: `.bak`, then `.bak2` for other words, and no third file on a retry.
  - `a_page_that_cannot_be_read_is_not_an_empty_one`: bytes that are not UTF-8, and a file that is only in the cloud.
  - `a_failed_write_changes_nothing`: fail at every write in turn.
  - `a_page_outside_the_book_is_refused`: a chapter called `../x`.
- [x] Implement.
- [x] Break three rules on purpose and see the tests fail. Run the checks on both systems, tick, commit.

**Built** on 25 December 2026. Nothing on the screen changes yet.

- `keep_notes` takes no watcher. The tests of the whole program stop inside `chapters::write`, and those of `notes::write` give their own.
- Loose words may also have the other styles and marks that a paragraph may have. Spaces around them stay where they are.
- When the paragraph between two loose lines goes, both get a `<p>`. Otherwise NEO would show them as one line.
- A page that iCloud has replaced with a stand-in is an error, and not an empty page. So is a page of a book whose folder is gone.
- A blank page that has no file still gets none.
- Flags and gray lines on another program's page count as words when it is decided what to keep beside.
- A read-only page is named: "notes.html is read-only."

**Checked** 587 tests pass on Windows, with 93.88% of lines, and 577 in Ubuntu. Of 13 rules broken on purpose, 11 were caught at once. One needed a stronger test. One showed that a change was not needed, and it was taken out.

### Task 57: Write on the book's page

**Files** Create `src/notes_page.rs`, `src/notes_page_tests.rs`. Extend `src/main.rs`, `src/shelf.rs` (`Screen::Notes`), `src/menu.rs`, `src/recovery.rs`, `src/studio.rs`, `src/session.rs`.

**Consumes** Task 56, `history::History`.

**Produces**

- `pub struct Desk { page: Page, editor: Editor, saved: String, history: History, why: Option<String>, failed: Option<String>, visited: BTreeMap<Page, (Editor, History)> }`, kept as `App::notes: Option<Desk>`
- `pub enum Act { Open, Turn(Page), Leave, Retry, Travel(bool) }` and `Msg::Notes(Act)`
- `App::pen(&mut self) -> &mut Editor`: the notes page on `Screen::Notes`, otherwise the story. Typing, cut, copy, paste, select all, bold, italic, the input method and the caret go through it.
- `App::save_notes(&mut self) -> bool`
- `Draft::Notes { copy, folder, page, before, html, line, column }`, written with the header `NF3`

**Rules**

- Notes is in View for a book, and not for a text file or while a question is open. Its letter is E ("Not&es"), because N is Page: Night. A book that is Reading only shows its notes and takes no typing.
- The page has the story's typography and Night or Paper colours. Enter makes a paragraph. It never makes a section break or a chapter.
- Undo is limited as in the story, to 1,000 steps and 8 MB for each page. Undo in the story does not touch notes.
- Recovery and the file are written at the same times as for a chapter. Ctrl+S saves the page and takes a snapshot of the story, as in NEO.
- A page that nothing was typed on takes what another program wrote when the window gets the keyboard back.
- Move to Darlings, the Outline and the sprint commands are not offered here. A running sprint goes on.
- The next start opens on the story, unless a draft of notes was recovered.

- [x] Failing tests:
  - `notes_never_reach_the_story`: Review Focus 1, with the hash of every chapter, the word count, today and the sprint.
  - `an_interrupted_page_returns_to_notes`: with the caret after a Malayalam word. A draft in `NF1` and `NF2` is still read.
  - `each_page_has_its_own_undo`, `enter_three_times_is_three_paragraphs`.
  - `notes_that_cannot_be_saved_stay_open`: Escape and closing a page say why, and Retry works.
  - `an_unsaved_story_keeps_notes_closed`.
  - `a_page_changed_elsewhere_is_taken_or_kept_beside`.
  - `the_menu_offers_only_what_works_in_notes`, `a_text_file_has_no_notes`.
- [x] Implement.
- [x] Look at it by keys: Alt+V and E, type, undo, Escape, close and open, in Night and Paper, at 780 by 480 and 1050 by 780.
- [x] Break three rules on purpose. Run the checks on both systems, tick, commit.

**Built** on 25 December 2026. View, then Notes (Alt+V, E), opens the book's page. The list and the chapter pages come with Task 58.

- `Msg::Undo` and `Msg::Redo` do in Notes what they do in the story, so there is no `Act::Travel`. `Act::Turn` is there for Task 58 and is only used by tests now. Remove its `expect(dead_code)` then.
- `App::sheet` is `pen` for reading, and `App::may_write` says whether typing changes the page that is shown. `App::in_notes` handles what is different while notes are shown.
- Notes opens on the page that was last shown. Task 58 changes this to the page of the chapter being written.
- New, Open and Bookshelf work from Notes. Notes that cannot be saved are only given up after the same question as in the story, and never for the Bookshelf. Goals, Options and Import are not offered there.
- The program closes with unsaved notes when the recovery copy holds them, as for a chapter. The next start brings them back.
- Notes of a book that cannot be found wait on the page of the story. Retry looks for the book again and puts them back.
- The line below the title says the state, a failure, or the snapshot that was taken. It is one line, so the page does not move while one types. The menu bar hides there as in the story.
- When another program's version was kept beside the page, that is said until the page is left.
- F6 goes to Close, and to Retry when something failed. On a page that cannot be read the keys go there at once.
- Words cut from notes and pasted into the story count as pasted.
- The message handler now takes its question as `&mut dyn FnMut`. Otherwise it would be in the program twice, which cost 17 KB.

**Checked** 607 tests pass on Windows, with 94.12% of lines, and 597 in Ubuntu. Of 17 rules broken on purpose, 16 were caught at once and one after its test looked in the right place. The program was used by keys on a disposable library, in Night and Paper, at 780 by 480 and 1050 by 780. This included a page that could not be saved, a sudden stop, and a page changed by another program. It is 6,034,944 bytes and uses 28 MB, compared with 5,967,360 bytes and 28 MB for 0.15.0. In Ubuntu only the tests were run, and nothing was tried on macOS. A real Malayalam keyboard still needs a person.

### Task 58: The list, and a page for each chapter

**Files** Create `src/notes_view.rs`. Extend `src/notes_page.rs`, `src/options.rs`, `src/options_tests.rs`, `src/own.rs`, `src/menu.rs`.

**Consumes** Tasks 56 and 57, `App::write_setting`.

**Produces**

- `pub struct Row { page: Page, label: String, first: String, words: usize, here: bool }` and `App::notes_rows(&self) -> Vec<Row>`
- `App::chapter_notes: bool`, read from and written to `features.notesPages` in NeoFlash's own `library.json`. `write_setting` now only writes text at the top level, so it takes a path and a `Value`.

**Rules**

- The Book is first, then the chapters in the book's order. A row has its name, its first line or "No notes yet", and its words. The chapter being written has a mark that is also spoken in words.
- With the option off, only pages with notes are listed, and the page that is open. Any entry in the book with notes is listed, whatever its kind.
- F6 moves between the list and the page. In the list, Up and Down move, and Enter or Space opens. Escape goes to the story, with its caret where it was. The Edit menu acts on the page.
- A chapter's page has its name, "‹ The Book" above it, and "Outline" with its summary below it when there is one.
- The page shows first. The other files are read after it, a few at a time, and only what the list shows is kept in memory.
- Chapter notes pages is a line in Options, saved at once. Every other setting in `features` stays as it is. Turning it off changes and hides no notes.

- [x] Failing tests:
  - `notes_open_on_the_chapter_being_written`: with the option on, off with notes, and off without.
  - `turning_the_option_off_hides_no_notes`, `other_features_are_kept`, `an_option_that_cannot_be_saved_says_so`.
  - `switching_pages_keeps_text_caret_and_undo`.
  - `an_unreadable_page_is_listed_and_says_so`.
  - `the_list_goes_by_the_books_order`: with a Dedication that has notes, a lone chapter and a chapter without a title.
  - `keys_reach_every_row`.
- [x] Implement.
- [x] Look at it by keys, with the option off and on. Measure the time to open Notes, and the memory, with 100 chapters that have notes.
- [x] Break three rules on purpose. Run the checks on both systems, tick, commit.

**Built** on 25 December 2026. Notes has its list on the left, and Options has "Chapter notes pages".

- Notes opens on the page of the chapter being written when it has one, and otherwise on The Book. This replaces the page that was last shown.
- The rows go by the entries of the book. A page whose chapter has left the book is not listed, and its file stays.
- `peek` reads one page for the list and keeps its first line, up to 80 characters, and its number of words. Eight files are read at a time in a thread. The list is read again when the window gets the focus back. What was read before a page was changed here is not used.
- F6 goes to the row of the open page and back. On a page that cannot be read, F6 goes between the list and the buttons. Tab goes from the list to the buttons. Home and End go to the first and the last row. The list ends at its ends.
- "Notes list" in View does what F6 does from the page (`Act::List`), so the key can be found in a menu.
- The mark of the chapter being written is "• ", and its row says "The chapter you’re writing" on a third line. A page with only a picture shows "…".
- A long summary scrolls below the chapter's name.
- When Chapter notes pages cannot be saved, it stays as it was, the dialog says why, and Retry tries the same again. A `features` that is not a group of settings is not written over.
- `old_row` now takes whether that row has the keys, and draws the rows of Notes too. Snapshots and Darlings look as before.

**Checked** 620 tests pass on Windows, with 94.22% of lines, and 610 in Ubuntu. In Ubuntu one test failed once with "Recovery is busy", the known fault of the tests, and passed when all of them were run again. Of 16 rules broken on purpose, 15 were caught at once and one after its test looked sooner. The program was used by keys on a disposable library, with the option off and on, in Night and Paper, at 780 by 480 and 1050 by 780. An option or a page that cannot be saved was only tried in tests this time.

With 100 chapters of 800 words of notes each, the page is there in 8 ms the first time and in under 1 ms after that. The list is full in 75 ms, and later in 15 ms. This is the time of the program's own work in a release test, without drawing on the screen. Memory went from 32.5 MB with the book open to 39.4 MB with Notes open, and 40.9 MB after going through the list. The program is 6,094,336 bytes, compared with 6,034,944 bytes after Task 57, and started with 28 MB on a small book. Nothing was looked at in Ubuntu or tried on macOS, and no screen reader was used.

### Task 59: Notes go along when chapters join or leave

**Files** Extend `src/arrange.rs`, `src/outline.rs`, `src/restore.rs`, `src/chapters.rs`, `src/history.rs`, `src/removal.rs`, and their tests.

**Consumes** `Book::notes`, `Book::keep_notes`, `darlings::Edit`.

**Produces**

- `Step::notes: Vec<(Page, String, String)>`: before and after, turned by undo
- `Book::may_join` and `Book::may_fold` no longer stop at a notes page. `Book::may_remove` still does, so that the question is asked. `Obstacle::Notes` has the new message.

**Rules**

- Joining a chapter to the one above, or making it a section, puts its notes at the end of the other's, as in NEO. Its own file stays, so undo gives the chapter back with its notes.
- The notes above are written first, then the story. If the story fails, the notes go back.
- Undo takes the added notes out only if the page still ends with them. Otherwise it leaves them, so that newer words are never lost.
- A whole-book restore puts the notes of each leaving chapter into Darlings before the book changes. Undo takes those Darlings out again. Without choice 2 this rule is left out.
- An empty chapter with notes asks before it is removed, as one with writing does.
- An open page whose chapter leaves is saved first.

- [x] Failing tests:
  - `joined_chapters_keep_both_notes`, by Backspace and in the Outline, with undo and redo.
  - `undo_keeps_notes_written_since`.
  - `a_restore_loses_no_notes`: a newer chapter with notes leaves, and undo brings back everything as it was.
  - `a_failure_at_any_write_leaves_the_notes_somewhere`: join, section and restore, failing at every write in turn.
  - `outline_lines_and_flags_still_stop_a_join`, with the new message.
- [x] Implement.
- [x] Break three rules on purpose. Look at each by keys. Run the checks on both systems, tick, commit.

**Built** on 25 December 2026. The rules are in `src/carry.rs`, and every step that adds or takes out a chapter goes through `App::settle_notes` and `App::carry_out` there.

- `Obstacle::Page` is new. It is what `may_remove` gives for a chapter that has a page of notes, so that this can be told from Outline lines and flags, which still stop a join.
- Backspace in an empty chapter with notes puts it into the chapter above, with its notes and without a question, as NEO does. Only when no chapter is above does it ask, and its notes then go to Darlings. After that question the keys are back on the page.
- Backspace on such a line in the Outline does not remove the chapter. It says "This chapter has notes. Remove it in the chapter list."
- Notes are read again when a step is undone or made again, because they have an undo of their own. Notes written in between go along too, and notes that are there already are not put there twice.
- When undo takes away a chapter that got notes after it was added, those notes go to Darlings.
- NEO can leave words outside any paragraph. An empty line is put between two pages where such words would run into each other.
- Notes that cannot be read stop the step, and the message names the chapter.
- If the other page cannot be saved while a join is undone, the chapter comes back, the notes stay on both pages, and a message says so.
- Undoing the first notes on a page leaves an empty file, which counts as no notes.
- "Restored from …. Ctrl+Z undoes it." stayed on the screen after the next step, when Ctrl+Z undid something else. It now goes away with that step.

**Checked** 633 tests pass on Windows, with 94.34% of lines, and 623 in Ubuntu. All 14 rules broken on purpose were caught. The program was used by keys on a small book in a disposable library, in Night, at 1050 by 600 and 780 by 480, and the files were read after each step: joining by Backspace with undo, redo and undo, a chapter that becomes a section, the Outline's refusal, a whole-book restore with a newer chapter that has notes and its undo, an empty chapter with notes that joins the one above, and one that is first in the book, with Cancel, Remove and undo. Files that cannot be read or saved, and notes written between undo and redo, were only tried in tests. The program is 6,135,296 bytes, compared with 6,094,336 bytes after Task 58. Nothing was looked at in Ubuntu or tried on macOS, and no screen reader was used.

### Task 60: Accept 0.16.0

**Files** `Cargo.toml`, `Cargo.lock`, `tools/check-neo-copy.js`, `README.md`, `docs/design/review.md`, `docs/parity.md`, `docs/terminology.md`, `docs/superpowers/README.md`, this plan.

- [x] Add `--notes <library> <book> <new folder>` to `tools/check-neo-copy.js`. On a duplicate, NEO's own code reads the pages that NeoFlash wrote, writes one, meets a page that changed, and joins two. NeoFlash then reads what NEO wrote. Change one word and see the comparison fail.
- [x] In a made-up book, by keys: write on both kinds of page with Malayalam and italics, close and open, turn the option off, join and undo, restore the whole book and undo, make a page read-only, and stop NeoFlash while typing.
- [x] Record results, size and memory in [review](../../design/review.md). Update parity, terminology, README, the keyboard list and the handoff notes. Run the checks on both systems. Commit. Ask the writer to try it.

**Accepted** on 25 December 2026, and approved by the writer on the same day. Results are in [review](../../design/review.md#n6-build-3-native-results--25-december-2026). The Keyboard shortcuts window also names F6 in Notes.

## Not in N6

Deleting single snapshots, daily ZIP backups (S04), sticky notes and placeholders beside Notes, inserting or editing footnotes (N02), notes from two devices beyond keeping both versions, and snapshots of text files.
