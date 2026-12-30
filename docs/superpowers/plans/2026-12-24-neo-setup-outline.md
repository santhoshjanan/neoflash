# N4 · Start a Book, Setup, Options and Outline: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Status** Approved with its six recommended choices, 24 December 2026. No code is written yet.

**Goal:** A writer can start a book in NeoFlash, the way NEO does it, and plan it in Outline before or while writing.

**Architecture:** NeoFlash gets a library of its own, in NEO's format, so the chapter code built in N3 writes new books unchanged. `src/library.rs` lists it like any copy. New files `src/setup.rs`, `src/options.rs` and `src/outline.rs` hold the screens and what they save. Settings NeoFlash does not know are kept as they are.

**Tech Stack:** Rust 2024, Iced 0.14, cosmic-text, `serde_json`. No new dependency.

**Spec:** [R3, W3 and Options O1–O4](../specs/2026-12-23-neoflash-design.md#writer-journey), the approved [T2 and T4 walkthroughs](../../design/walkthrough.md#verdict-for-each-route), and [NEO at d01b351](../../discovery.md).

## Why N4 starts with New book

NeoFlash cannot yet make a book. **New** makes a plain text draft, and chapters exist only in imported books. Setup ends by opening a new book, and Architect starts that book in Outline. Both need a way to make one first. The approved delivery row did not include this, so it is part of this plan.

## Two builds

| Build | Version | Adds |
|---|---|---|
| 1. Start a book | 0.10.0 | NeoFlash's own library, New book, first-run setup and a small Options window |
| 2. Outline | 0.11.0 | Outline with chapter and section summaries, and their gray lines on the page |

Build 1 is detailed below. Build 2 has its cases and first failing tests. Its steps are written when it starts.

## Choices for the writer (all approved as recommended)

1. **New books go into a library of NeoFlash's own. Recommended.** It is `NeoFlash\My Library` in your home folder, in NEO's format, so NEO can open it. The alternative is to add books to an imported copy, which mixes new writing with a copy you may want to import again.
2. **New book makes a book, not a text draft. Recommended.** This covers New book on the Bookshelf, File → New and Ctrl+N. Text files still open with Open… and save as before. The alternative keeps New as a text draft and adds a second command, New book.
3. **Replaced by [Task 32](#task-32-setup-and-new-books-as-neo-does-them): setup now appears at first start.** Setup appears the first time you make a book. Recommended. Your name, pen name, Explorer or Architect, then fonts. Skip is always there. It does not appear at start for someone who only opens files or imported books. The approved walkthrough showed it at first launch, which is the alternative.
4. **Drop caps are left out of setup. Recommended.** The walkthrough previewed them, but NeoFlash does not draw them yet.
5. **Options shows only what works. Recommended.** NEO has twelve optional features, and NeoFlash has none of them yet. Options starts with "New books open to". Each switch appears when its feature is built. Stored switches are kept untouched.
6. **Outline summaries show on the page as gray lines, as in NEO. Recommended.** Typing over one makes it your prose. The alternative shows them only in Outline, which is simpler but loses NEO's way of writing from an outline.

## Global Constraints

- Imported copies and NeoFlash's own library are written. An original NEO library never is.
- Every file is written whole to a temporary file and then renamed. A failed step leaves what was there.
- Keys NeoFlash does not know in `library.json` and `book.json` are written back unchanged.
- Labels already approved: Explorer, Architect, "Explorer: blank page", "Architect: outline first", "Options not saved", Outline, Retry. Any other new label comes to the writer.
- Every action has a keyboard route. Menus are the Windows menu bar.
- Program size and memory are measured against 0.9.0 (5,040,640 bytes, about 24 MB at start) and reported.
- `check.ps1` holds `library`, `setup`, `options` and `outline` code to 95% of lines.

## Review Focus

1. A recovered draft must open before setup does.
2. A half-made book must not appear on the Bookshelf, or be left where NEO would list it.
3. The `NeoFlash\My Library` folder may already exist with other things in it. Nothing there is replaced.
4. A title or name in Malayalam must give a safe folder name and survive a restart.
5. Controlled folder access or a read-only folder must give a message and keep every answer typed.

## Build 1 · Start a book (0.10.0)

### Task 22: NeoFlash's own library

**Files** Create `src/own.rs` and `src/own_tests.rs`. Extend `src/library.rs`.

**Produces** `pub fn ensure(home: &Path) -> Result<PathBuf, String>`: the library folder, made if absent, with `library.json` as NEO seeds it (`authorName`, `penNames`, `firstRunDone`, `pageTheme`, one shelf `shelf-1` "Works in Progress") and the `neoflash-copy.txt` mark.

- [x] Failing tests: `a_missing_library_is_made_in_neo_shape`, `an_existing_library_is_left_byte_for_byte`, `a_folder_that_is_not_a_library_is_refused`, `a_failed_start_leaves_nothing_listed`.
- [x] Implement, run `./check.ps1`, commit.

Built on 24 December 2026 as `src/own.rs`. All five tests were seen failing, then 250 tests passed, and `own` is held to 95% of lines. `src/library.rs` needed no change, because `add_copy` already lists a marked folder. An existing `My Library` is used only if it has NeoFlash's mark and a readable `library.json`; anything else there, an empty folder included, is refused and left alone. Nothing calls it until Task 23, so there is nothing to try in the app. Two messages are new and await the writer: "… is not a NeoFlash library. Nothing was changed." and "NeoFlash could not make its library · …". The shelf would call this library "Working copy · My Library", which Task 23 has to settle. NEO's own code has not read a new library yet; Task 27 does that.

### Task 23: New book

**Files** Extend `src/own.rs`, `src/shelf.rs`, `src/main.rs`, `src/menu.rs`.

**Consumes** `own::ensure`. **Produces** `pub fn new_book(library: &Path, author: &str) -> Result<String, String>` returning the book's id, in the form `book-<time>-<five letters or digits>`.

**Rules** The folder gets what NEO's `book:create` writes (`book.json`, `notes.html`, `outline.html`, `darlings.json`, `stickies.json`, `chapters/`) and one empty chapter. It is built under a temporary name, renamed, and only then listed in `library.json`.

- [x] Failing tests: `a_new_book_reads_as_a_neo_book_with_one_empty_chapter`, `new_book_opens_on_its_first_chapter`, `a_failed_write_lists_no_book`, `two_new_books_never_share_a_folder`, `ctrl_n_asks_about_unsaved_work_first`.
- [x] Implement, run `./check.ps1`, commit.

Decided while building, as the writer asked on 2026-12-24 to continue without approvals:

- The Bookshelf calls NeoFlash’s own library "My Library".
- A new book is named "Untitled".
- New makes a text draft only when NeoFlash cannot find the home folder.
- New messages: "… is not a NeoFlash library. Nothing was changed.", "NeoFlash could not make its library · …" and "NeoFlash could not make the book · …".

### Task 24: The book's title and author

**Files** Extend `src/chapters.rs`, `src/studio.rs`, `src/shelf.rs`.

**Rules** NEO puts title, subtitle and author on a title page above the first chapter. The new book shows "Untitled" on the Bookshelf until it is named. Where the title is typed, and its label, is shown to the writer as a drawing before this task starts.

- [x] Failing tests: `a_title_is_saved_to_book_json_and_shown_on_the_bookshelf`, `a_malayalam_title_survives_a_restart`, `unknown_keys_in_book_json_are_kept`.
- [x] Implement, run `./check.ps1`, commit.

Decided while building, in place of the drawing, as the writer asked on 2026-12-24 to continue without approvals:

- File → "Title and author…" opens a small window over the page with two fields, "Title" and "Author", and "Cancel" and "Done". NEO's inline title page and the subtitle are not made. Task 32 replaced this window with the title page.
- It works for every book that can be written, imported copies too.
- An empty field is stored as NEO's default, "Untitled" or "Anonymous".
- A book that cannot be made is now reported under "The book was not made", not "This book can’t be opened".

### Task 25: First-run setup

**Files** Create `src/setup.rs` and `src/setup_tests.rs`. Extend `src/main.rs`.

**Produces** `pub fn finish(library: &Path, answers: &Answers) -> Result<(), String>`, writing `authorName`, `penNames`, `writingStyle` (`pantser` or `plotter`) and `firstRunDone` in one write. Fonts go to `typography.cfg`.

**Rules** R3. Skip uses Anonymous and Explorer. Back keeps answers. Enter and Escape are left to the input method while it composes. In Build 1 an Architect's book opens on the page; Outline arrives in Build 2.

- [x] Failing tests: `skip_uses_anonymous_and_explorer`, `back_keeps_every_answer`, `a_failed_save_keeps_the_answers_and_retry_succeeds`, `a_recovered_draft_opens_before_setup`, `setup_does_not_return_once_finished`.
- [x] Implement, run `./check.ps1`, commit.

Decided while building, as the writer asked on 2026-12-24 to continue without approvals:

- Setup is a two-step window over the current screen, with the approved walkthrough's words. The drop cap choice is left out (choice 4).
- A pen name goes on title pages, as the walkthrough says. NEO puts the author name first.
- Escape leaves setup without making a book. What was typed stays until NeoFlash closes. Since Task 32 setup never makes a book, and the next start asks again after Escape.
- A failed save says "Your choices could not be saved. They are still here." with the reason, and the button reads "Retry".
- `setup.rs` is held to 95% of lines. The drawing is in `setup_view.rs`, which is not, like the other screens' drawing.

### Task 26: Options

**Files** Create `src/options.rs` and `src/options_tests.rs`. Extend `src/menu.rs`.

**Rules** File → Options…. One setting, "New books open to". Each change saves at once. A failed save shows "Options not saved" and Retry. Done and Escape return the focus to where it was.

- [x] Failing tests: `the_writing_style_is_saved_and_no_book_moves`, `stored_features_and_unknown_keys_are_kept`, `a_failed_save_offers_retry`, `escape_returns_the_caret`.
- [x] Implement, run `./check.ps1`, commit.

Decided while building: File → "Options…" is offered on the page and the Bookshelf. The setting has no visible effect until Outline exists (Build 2). The current choice is marked with a dot.

### Task 27: Accept and record 0.10.0

- [x] Set the version, run `./check.ps1`, build.
- [x] Try the real app with disposable data, by keyboard: setup, New book, title, chapters, restart, a failed save, Options. Open the new library with NEO's own code through a new `--created <library>` mode of `tools/check-neo-copy.js`. Measure size and memory.
- [x] Record results and gaps, parity, terminology, `README.md` and the checkpoint. The writer tries 0.10.0. Do not release or push without being asked.

[Results](../../design/review.md#n4-build-1-native-results--24-december-2026). The writer has not yet tried 0.10.0.

## Build 2 · Outline (0.11.0)

**Cases** W3, from NEO's `renderOutline`. A line for each story chapter, with its part above it, and lettered section lines under it. Enter adds a chapter, Tab makes a section or adds one, Shift+Tab makes it a chapter again, Backspace removes an empty line only. Each is one undo step. Summaries are `chapterNotes` and `sectionNotes` in `book.json`. A section also puts a gray line on the page, with `***` between sections; removing its summary removes the gray line, and never removes written prose. Outline notes are never counted as words. An Architect's new book opens in Outline.

**First failing tests** `summaries_written_by_neo_are_listed`, `a_new_section_adds_a_gray_line_to_the_page`, `removing_an_empty_section_never_removes_prose`, `ghost_lines_are_not_counted`, `outline_changes_undo_as_one_step`, `a_composing_enter_adds_no_chapter`.

### Build 2 steps (written 2026-12-24, when it started)

The writer asked to continue without approvals, so these were not reviewed before building. Cards, and pasting a whole list into Outline, are not in this build.

#### Task 28: Gray lines on the page

**Files** `src/markup.rs`, `src/typography.rs`, `src/chapters.rs`, the word count.

**Rules** A `<p class="ghost">` paragraph is a visible gray line. Any edit of it makes it prose: typed words take its place whole, as NEO writes over it, and `data-sec-id` stays. It is never counted as words, and does not stop a chapter from being removed. An unchanged chapter is written back byte for byte.

- [x] Failing tests: `a_gray_line_is_shown_and_saved_unchanged`, `typing_on_a_gray_line_makes_it_prose`, `ghost_lines_are_not_counted`.
- [x] Implement, run `./check.ps1`, commit.

Decided while building: a new line beside a gray line does not write on it, so only typed letters replace the note. Deleting letters keeps the rest as prose. Bold and italic for a selection pass over gray lines.

#### Task 29: Outline changes in the book

**Files** `src/chapters.rs`, new `src/ghosts.rs`.

**Rules** Summaries are `chapterNotes[chapterId]` and `sectionNotes[chapterId]` of `{id, text}`, edited through the same history as chapter changes. A section with words has a gray line on the page, with `***` between sections, placed and removed as NEO's `syncGhosts` does. Written prose is never removed.

- [x] Failing tests: `summaries_written_by_neo_are_listed`, `a_new_section_adds_a_gray_line_to_the_page`, `removing_an_empty_section_never_removes_prose`, `outline_changes_undo_as_one_step`.
- [x] Implement, run `./check.ps1`, commit.

Decided while building: the gray line code is `src/ghosts.rs` and the operations `src/outline.rs`. Only an empty chapter line becomes a section, and its own sections go with it. A chapter with sections under it is not removed by Backspace. Operations from Task 30's list were tested here too.

#### Task 30: The Outline window

**Files** New `src/outline.rs` and `src/outline_view.rs`, `src/menu.rs`, `src/main.rs`.

**Rules** View, then Outline, and Escape to return. One line per story chapter, its part above it and lettered sections below. Enter adds a chapter. Tab adds a section, or makes an empty chapter line a section of the chapter above. Shift+Tab makes a section a chapter. Backspace removes an empty line only. Up and Down move. A line's words are saved when the line is left, and on the autosave timer. An Architect's new book opens in Outline.

- [x] Failing tests: `enter_adds_a_chapter_below`, `tab_adds_a_section_and_shift_tab_makes_it_a_chapter`, `backspace_removes_only_an_empty_line`, `a_composing_enter_adds_no_chapter`, `an_architects_new_book_opens_in_outline`.
- [x] Implement, run `./check.ps1`, commit.

Decided while building: Outline is a window over the page, showing nine lines around the one being written. The menu letter is O&utline, because Keep chapters open has O. Enter always adds below, since the field does not tell where the caret is. Backspace removes a line only on a press after the one that emptied it. Ctrl+Z and Ctrl+Y work inside the window.

#### Task 31: Accept and record 0.11.0

- [x] Set the version, run `./check.ps1`, build, try the app by keys, read the library with NEO's own code, record.

[Results](../../design/review.md#n4-build-2-native-results--24-december-2026). The writer has not yet tried 0.11.0.

### Task 32: Setup and new books as NEO does them

The writer, on 24 December 2026: "When I click new in the window, it starts with user setup. Is that intentional? When I start a new book, I dont see the title page of the book - it starts from Chapter 1. For both scenarios, follow what Neo does."

This replaces choice 3 and the title window of Task 24.

**Files** `src/front.rs` takes the place of `src/details.rs`. Changes in `src/setup.rs`, `src/own.rs`, `src/chapters.rs`, `src/arrange.rs`, `src/outline.rs`, `src/studio.rs`, `src/shelf.rs`, `src/menu.rs` and `src/main.rs`.

**Rules, from NEO** `app/shelf.js`, `app/editor.js`, `app/tabs.js` and `app/typing-rules.js` at d01b351:

- Setup is asked once, when the program opens, and ends on the Bookshelf without making a book. New never asks it.
- A new book has no chapters. It opens on its title page, with the caret in the title. Subtitle and author are below.
- Enter in any of the three goes to the first chapter of the story, and makes one if there is none. Enter that belongs to the input method does not.
- An Architect's new book opens in Outline, which starts with one chapter.
- A lone chapter has no heading, and is listed by the book's title. "Chapter 1" shows once there is a second chapter or a part. **Changed by the writer on 29 December 2026:** a lone chapter has a heading like any other, and Enter goes through the title page field by field. See [the results](../../design/review.md#usability-on-a-mac--29-december-2026).

- [x] Failing tests in `src/front_tests.rs` and `src/setup_tests.rs`, among them `a_new_book_opens_on_its_title_page_without_chapters`, `enter_starts_the_story_and_a_lone_chapter_has_no_heading`, `the_first_start_asks_who_is_writing` and `new_never_asks_who_is_writing`.
- [x] Implement, run `./check.ps1`, try by keys, commit.

Decided while building:

- NeoFlash shows one chapter at a time, so the title page is a page of its own. It is the first line of the chapter list, and View has "Title page". NEO scrolls up to it.
- Every book that can be written has one, imported copies too. Tab and the arrow keys go between the fields. Escape goes back to the chapter.
- "Skip setup" and Escape stay in setup, so that nobody is held there. NEO has neither. Skip saves the defaults. After Escape the next start asks again.
- A recovered draft still opens before setup. A window without recovery storage, and a folder that is not a NeoFlash library, do not ask.
- An empty author is stored as "Anonymous". NEO stores it empty and shows "Anonymous".
- Undo does not take away the first chapter of a book.

[Results](../../design/review.md#n4-task-32-native-results--24-december-2026).

### Task 33: A menu bar on Linux

The writer built NeoFlash on Linux and found no menu. The native bar is made only on Windows. Linux has no menu bar that a window made by Iced can use: `muda` needs a GTK window there. Offered a drawn bar for Linux only, the writer answered on 24 December 2026: "Build it for Linux".

**Files** `src/menu_bar.rs` and its tests. Changes in `src/main.rs`, `src/menu.rs`, `src/shelf.rs` and `src/front.rs`.

- `src/menu.rs` still decides what each menu lists. `App::drawn` says whether NeoFlash draws the bar. It is set at the start from `menu_bar::NEEDED`, which is true on Linux and the BSDs only. Windows keeps its own bar, and tests turn either on.
- Alt and a letter, or F10, opens a menu. The arrow keys, Tab, Home and End move. Enter, Space or the underlined letter chooses. Escape, F10 or a click beside it closes.
- The letters go by the place of the key, so they work on a Malayalam layout. They are never typed on the page or in a field.
- A key that chooses must be let go before it can press anything else, and a held key chooses nothing. The input method keeps its keys.
- The bar hides while typing and leaves its room empty, so the text stays where it is.
- No dependency was added.

- [x] Failing tests in `src/menu_bar_tests.rs`, implement, run `./check.ps1`, run the tests and Clippy on Linux, look at drawn frames, commit.
- [x] Try it by keys in a real Linux window. The writer did, on 24 December 2026.

[Results](../../design/review.md#n4-task-33-native-results--24-december-2026).

## Not in N4

Outline cards, chapter notes pages, pen names on shelves, renaming shelves, covers, spellcheck, interface size and language, counting characters (N5), Markdown emphasis, non-breaking marks and drop caps. Making the twelve optional features.

Needs a person: Enter in setup and Outline with a real Malayalam keyboard, 150% scaling and a screen reader.
