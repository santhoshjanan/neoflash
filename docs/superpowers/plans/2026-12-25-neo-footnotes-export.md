# N7 · Footnotes, sticky notes and export: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. Commit on `main`, one tested commit for each task.

**Status** Written on 25 December 2026, after the writer said "Plan these well: such as footnotes, sticky notes or exporting to EPUB or Word." **Approved** by the writer on the same day ("Approve, start Task 61"), with the nine recommended choices, the new labels and the full steps of all three builds. Tasks 61 to 65 are built, as 0.17.0, and Tasks 66 to 69 as 0.21.0; the writer approved both on 29 December 2026. Tasks 70 to 74 are built as 0.22.0, approved on 29 December 2026. The writer starts each task.

**Goal:** A writer can add footnotes, leave a "come back to this" note at any place in the story, and turn the finished book into an EPUB or a Word file.

**Architecture:** Footnotes and flags stay the marks that NEO writes in a chapter's own file. `src/markup.rs` already keeps those marks whole. It now also reads, numbers, adds and removes them. Both kinds are typed in one small box at the foot of the window. Export is separate from the editor: `src/manuscript.rs` turns a book's files into plain sections and paragraphs, and `src/epub.rs` and `src/word.rs` write those into a ZIP file made by `src/zip.rs`.

**Tech Stack:** Rust 2024, Iced 0.14, `serde_json`. No new crate. `tools/check-export.py` uses only Python's standard library and is never part of the program.

**Spec:** Rows N02, X02 and M03 of [parity](../../parity.md), the Footnotes switch in O1 and the export rule in the [design](../specs/2026-12-23-neoflash-design.md). NEO at [d01b351](../../discovery.md): `app/footnotes.js`; `app/typing.js` lines 655–705 and 815–905; `app/export.js` lines 1–215; `app/print.js` lines 810–880, 1036–1525 and 1776–1858; `main.js` lines 1700–1720 and 1812–1858; `scripts/footnotes.e2e.js`.

## Three builds

| Build | Version | Adds |
|---|---|---|
| 1. Footnotes | 0.17.0 | Ctrl+Shift+N, numbers on the page, changing and removing a footnote, and footnotes that survive cut and paste |
| 2. Sticky notes | 0.21.0 | Ctrl+Shift+X, View → Sticky notes, Go to and Resolve, and joining or removing a chapter that has flags |
| 3. Export | 0.22.0 | Export as EPUB… and Export as Word… in File |

A version number here marks a build. None is released until the writer asks. The full steps of all three builds are below, so one approval can cover them all.

## What it is like to use

**A footnote** Press Ctrl+Shift+N in a sentence. A small raised number appears there, and a box opens at the foot of the window. Type the note and press Enter. The caret is back in the sentence, just past the number. With the caret beside a number, the same keys open that note again. In the box, Page Up and Page Down go to the footnote before or after it in the chapter.

```
 The ferry left at dusk.³ Nobody waved.
 ────────────────────────────────────────────────────────────
 Footnote 3   Tally clerks recorded weight in stone.▏
                                             Enter to go back
```

**A sticky note** Press Ctrl+Shift+X. A ⚑ appears, and the same box asks "What needs doing here?". Enter goes back to the page, just past the flag. Shift+Enter adds a line. View → Sticky notes lists every open note in the book. There Enter goes to the place, and Delete resolves the note, which also takes the flag off the page.

**Export** File → Export as EPUB… or Export as Word… opens the usual save window. The status line then says "Exported: The-Seawall.epub".

## Choices for the writer

1. **Footnotes, then sticky notes, then export. Recommended.** The exports have to carry footnotes and leave flags out, so they come out right the first time. The alternative puts export first, if you need a file for readers soon. Footnotes that are already in a NEO book would be exported either way.
2. **Raised numbers on the page, one series through the whole book. Recommended.** NEO and both exports number that way. The numbers are never saved. The alternative keeps today's † on the page.
3. **The words are typed in a box at the foot of the window. Recommended.** NEO puts the box under the sentence and lists a chapter's footnotes under its last line. NeoFlash's page is one native text field, and nothing can stand between its lines. The page stays in view, and Page Up and Page Down take the place of the list. The alternative is a page of its own for footnotes, like Notes, which takes you away from the sentence.
4. **Footnotes has a switch in Options, off at first. Recommended.** NEO and your approved Options design have it. A footnote that is already in a book always shows and can always be changed. Sticky notes and export need no switch, as in NEO. The alternative has Ctrl+Shift+N on from the start.
5. **A deleted footnote always sends its words to Darlings. Recommended.** NEO does this when you delete the number itself. When you delete a passage that has one in it, NEO relies on Ctrl+Z alone. The alternative follows NEO exactly.
6. **A resolved or deleted sticky note is gone, except for Ctrl+Z. Recommended.** NEO does the same. Such a note is a reminder and not part of the story. The alternative sends its words to Darlings too.
7. **The EPUB's cover is your own picture, or there is none. Recommended.** NEO draws a cover when a book has no picture. The approved design says that NeoFlash never puts generated art into an export without asking. Most stores take the cover as a separate file. The alternative makes a plain cover from the title and your name.
8. **A book with Malayalam carries the Rachana font inside its EPUB. Recommended.** Many reading apps have no good Malayalam font. It adds 0.3 MB, only to those books, and its licence allows this. A reader can still choose another font. The alternative leaves it to the reading app. In Word, the file names your two fonts and does not carry them.
9. **The files are not compressed. Recommended.** An EPUB or Word file is a ZIP file, and a ZIP file may hold its parts as they are. Our own writer for that is about 100 lines. A novel then takes about 0.8 MB, where a compressed one takes 0.3 MB. The alternative adds a compression library to the program.

New labels: **Footnotes** in Options with NEO's "Numbered notes at the foot of the page.", **Footnote** in Edit, "Footnote 3", "Enter to go back", "Footnote removed. Its words are in Darlings. Ctrl+Z brings it back.", "A footnote goes into the story. Click into a line of it first.", **Sticky note** in Edit, **Sticky notes** in View, "What needs doing here?", "Sticky note removed. Ctrl+Z brings it back.", "No sticky notes", "Not on a page", **Go to**, **Resolve**, "Sticky notes cannot be read.", **Export as EPUB…** and **Export as Word…** in File, "Exported: " with the filename, "Not exported · " with the reason, and "There’s nothing in this book to export yet." In the messages with several footnotes, "Footnote" becomes "2 footnotes" and "Its" becomes "Their".

The stored names stay NEO's: `fn`, `data-note`, `ph-mark`, `data-sid`, `stickies.json`, `features.footnotes`, `uuid` and `coverImage`.

## Global Constraints

- Never write an original NEO library. Only marked copies and NeoFlash's own library are written. A book that is Reading only shows its footnotes and flags, takes no new ones, and can be exported.
- A mark that is not touched keeps its exact bytes. A new one has NEO's exact form: `<span class="fn" data-note="…" contenteditable="false">` with U+200B inside, and `<span class="ph-mark" data-sid="…" contenteditable="false">⚑</span>`.
- Opening, reading and numbering write nothing and are no change to undo.
- Marks are never counted as words or characters, never searched as text, and never leave NeoFlash as a stray ⚑, † or raised number in another program.
- Text is never replaced, moved or deleted before a copy of it is safely on disk. What gains words is written first.
- Words that only move or come back are not new words for today, the sprint or the daily goal. A footnote's own words are not counted at all, as in NEO.
- An export only reads the book. The one exception is `uuid`, which NEO also writes once. An export that fails leaves an older file of the same name as it was.
- Every action has a keyboard route, on Windows, Linux and macOS. System windows come only from `src/dialog.rs`.
- NeoFlash never displays HTML. The EPUB's pages are only written.
- No new crate. Compare size with 6,135,296 bytes, and memory with 28 MB at the start and 30 MB after a walk through every screen.
- Use only made-up books in tests and checks.

## Review Focus

1. Ctrl+Shift+N opens a new book today, and Ctrl+Shift+X is not guarded either. A slip must never throw the page away or cut a passage. Pinned in Tasks 63 and 67.
2. A tenth footnote makes the number wider, and one added in Chapter 1 moves every later number. The caret, undo and the saved place must not slip, and no later chapter may count as changed. Pinned in Task 62.
3. NeoFlash is stopped while a note is being typed. The words must be there at the next start. Pinned in Task 63.
4. A passage with a footnote is cut, something else is copied in another program, and the passage is pasted. The old passage must not come back in place of the new words. Pinned in Task 64.
5. A long bilingual novel with odd NEO formatting is exported while the old file is open in Word. No word may go missing without being named, and the old file must stay whole. Pinned in Tasks 70 and 73.

## Files

| File | What it is for |
|---|---|
| `src/markup.rs`, new `src/footnote.rs` in it, as `ghosts.rs` is | Marks in a chapter: read, number, add, change, take out |
| New `src/jotter.rs` | The box at the foot of the window, for footnotes and sticky notes |
| New `src/carried.rs` | What was cut or copied in NeoFlash, with its styles and marks |
| New `src/sidecar.rs` | The list files beside a book, taken out of `src/darlings.rs` |
| New `src/stickies.rs` | `stickies.json`, and pairing its notes with flags |
| New `src/stickies_page.rs` | The Sticky notes screen |
| New `src/manuscript.rs` | A book as sections, paragraphs and runs, for any export |
| New `src/zip.rs`, `src/epub.rs`, `src/word.rs` | The files themselves |
| New `src/export.rs` | The commands, the save window and the messages |
| New `tools/check-export.py` | Reads an exported file again, without our code |

Each has a `_tests.rs` file beside it. All new ones except `jotter`, `stickies_page` and `export` go on the 95% list in `check.ps1` and in the README's copy of it.

## Build 1 · Footnotes (0.17.0)

### Task 61: Read footnotes, and count without marks

**Files** Create `src/footnote.rs`, `src/footnote_tests.rs`. Extend `src/markup.rs`, `src/passage.rs`, `src/chapters.rs`, `check.ps1`.

**Consumes** `Piece::mark`, `neo::next_tag`, `neo::decode`, `progress::count`.

**Produces**

- `pub enum Mark { Note(String), Flag(String) }`: a footnote's words, or a flag's `data-sid`, both decoded
- `Chapter::marks(&self) -> Vec<(Place, Mark)>`, in reading order. The place is just before the mark.
- `Chapter::mark_at(&self, at: Place) -> Option<(Place, Mark)>`: the mark that ends or starts at this place. The one before the caret wins.
- `Chapter::said(&self) -> String`: the text without marks. It is used for counting and for everything that leaves the page as plain words.

**Rules**

- A `span` counts as a mark only as it does now, by its class. A missing `data-note` or `data-sid` is an empty string.
- `counted`, `Passage::text`, `chapters::shown`, a new Darling's `text` and the chapter list's first words all use `said`.
- `is_empty` stays as it is: a chapter with only a mark is not empty.

- [x] Failing tests:
  - `a_footnote_is_read_with_its_words`: `data-note="A &quot;quoted&quot; &amp; note"` gives `A "quoted" & note`, also with the attributes in the other order, as Chromium writes them.
  - `marks_are_no_words_and_no_characters`: `<p>The[mark] scale ⚑ rose</p>` with a real footnote and flag has 3 words and 12 characters. Today the characters are 14.
  - `the_mark_beside_the_caret_is_found`: before, after, between two marks, and not two letters away.
  - `plain_words_have_no_marks`: a Darling's `text` and a copied Malayalam sentence with a footnote in the middle of it.
- [x] Implement.
- [x] Break two rules on purpose and see the tests fail. Run the checks on both systems, tick, commit.

**Built** on 25 December 2026. Two things differ from the text above, both to keep words safe or lists clear:

- `chapters::shown` still has the marks, because earlier versions are compared with it, and a version that differs only by a footnote must count as different. The new `chapters::said` leaves them out, and Darlings use it.
- A chapter, or a Darling, with nothing but a mark shows that mark as its first words in the list. Without this a chapter with only a footnote was called “Empty”. `Chapter::opening` and `Darling::opening` do it.

Copy and Cut on the page still put `†` and `⚑` on the clipboard. That is part of Task 64.

**Checked** 644 tests on Windows and 634 on Ubuntu pass, with 94.38% line coverage and 100% of `footnote.rs`. Eleven rules were broken on purpose, and each time a test failed. Not looked at in the running program: the only change to see is in the lists of chapters and Darlings and in counts of characters.

### Task 62: Numbers on the page

**Files** Extend `src/footnote.rs`, `src/markup.rs`, `src/editor.rs`, `src/typography.rs`, `src/studio.rs`, `src/chapters.rs`, `src/history.rs`, `src/session.rs`, `src/versions.rs`, `src/darlings_view.rs`.

**Consumes** Task 61.

**Produces**

- `pub fn raised(n: usize) -> String`: the digits `⁰¹²³⁴⁵⁶⁷⁸⁹`
- `Chapter::numbered(&self, first: usize, places: &mut [Place]) -> Chapter`: every footnote's shown text is its number from `first`. The places move so that they stay beside the same letters.
- `Book::footnotes_before(&self, id: &str) -> usize`, from the texts in memory
- `Editor::steady(&mut self)`: puts the caret, and each end of a selection, outside a number. It goes on in the direction it was moving, or to the nearer side after a click.
- `Shown::mark: bool`: the page draws a mark in the accent colour, in one font for all digits

**Rules**

- The shown text of a mark is not part of the file. `html` does not change, `Para::source` stays, and two chapters that differ only in their numbers are the same chapter. `checked` compares the text without numbers.
- A chapter is numbered when it is opened, after each step that adds or takes a footnote, and after a change of the chapter list. Other chapters are not opened for it.
- A step in the history keeps the numbers of its own time. When it is undone, its chapter and caret are numbered again first.
- An earlier version and a Darling are numbered from 1.

- [x] Failing tests:
  - `numbers_run_through_the_book`: two in Chapter 1 and one in Chapter 2, also when Chapter 2 is moved up.
  - `numbering_changes_no_file`: opening and leaving a chapter that starts at 12 writes nothing, adds no step, and shows no unsaved mark.
  - `the_caret_never_stands_in_a_number`: Left, Right, Up, Down, a click and a selection with Shift, at `¹²`.
  - `the_tenth_footnote_moves_no_caret`: 9 footnotes, a tenth before the caret, undo and redo. The caret stays between the same letters.
  - `a_place_is_found_again`: `places.nf` from today's version still leads to the same letter when the number has two digits.
- [x] Implement.
- [x] By keys: numbers 1 to 12 in an English and a Malayalam sentence, on Paper and on Night, at three font sizes. If a font lacks some digits, use the font of the menus for all of them. Then break three rules on purpose, run the checks, tick, commit.

**Built** on 25 December 2026. The design differs from the text above in one way, to keep words safe: only the page shows numbers. The chapter in memory, its history, the recovery draft, `places.nf` and the files keep `†`, so a place saved by an older version still fits.

- `Chapter::numbered(first)` gives the page and a `Numbers`, which turns a place in the chapter into a place on the page and back. There is no `places` argument, and `src/history.rs` did not change.
- `Editor::steady` gets the place the caret came from, and whether the mouse was used. After a click exactly in the middle, the caret goes after the number.
- `src/main.rs` numbers the page again after each message, and does nothing when the number of footnotes before the chapter is the same.
- Footnotes in lines that cannot be changed count too, as in NEO.
- Footnotes and flags have the accent colour. In a gray outline note they stay gray. Nirmala UI has only `¹²³`, so with it all digits come from Segoe UI.
- Words copied from an earlier version leave the numbers out. The first words of a Notes page in the list have no numbers either.
- `vendor/iced_graphics` looks up the letter size by the exact type of a highlight, which now holds an `Ink` colour. With any other type every letter gets the English size. A test caught this.

Copy and Cut on the page now put the numbers on the clipboard. That is part of Task 64.

**Checked** 656 tests on Windows and 646 on Ubuntu pass, with 94.44% line coverage. Ten rules were broken on purpose, and each time a test failed. Looked at in the running program with Georgia and Nirmala UI: 1 to 12 in an English and a Malayalam sentence, on Paper and on Night, at 16, 22, 28 and 36, with nothing written to the files. By keys, Left and Right step over `¹²` at once, words typed on both sides land beside the mark in the file, and undo and save give the same bytes back.

### Task 63: Write, change and remove a footnote

**Files** Create `src/jotter.rs`, `src/jotter_tests.rs`. Extend `src/footnote.rs`, `src/main.rs`, `src/menu.rs`, `src/options.rs`, `src/studio.rs`, `src/aside.rs`, `src/recovery.rs`.

**Consumes** Tasks 61 and 62, `history::Step`, `darlings::Edit::Add`, `chapters::write`.

**Produces**

- `Chapter::add_mark(&self, at: Place, mark: &Mark) -> Result<(Chapter, Place), Protected>`: the place is just past it
- `Chapter::set_note(&self, at: Place, words: &str) -> Option<Chapter>`: only the value of `data-note` changes
- `Chapter::without_mark(&self, at: Place) -> Option<Chapter>`
- `Chapter::marks_in(&self, a: Place, b: Place) -> Vec<Mark>`
- `pub struct Jotter { pub at: Place, pub what: Mark, pub page: Editor, before: Chapter, new: bool }` as `App::jotter: Option<Jotter>`
- `Msg::Footnote`, `Msg::Jot(Action)`, `Msg::JotDone`, `Msg::JotTurn(bool)`
- `App::footnotes: bool`, read and written as `features.footnotes`

**Rules**

- The menu item is `&Footnote`, with Ctrl+Shift+N, after Paste. With Shift, `n` is `Msg::Footnote` and never `Msg::New`. With the switch off, the keys do nothing, and Edit does not list Footnote. A number under the caret still opens.
- A selection is kept. The mark goes to its end, as in NEO. A gray line, a section break, a part that NeoFlash cannot change, a title and a page of Notes take no footnote. The message says where one goes.
- A new line, a tab or several of them in a footnote become one space. Its ends are trimmed when the box closes.
- Each change in the box is put into the chapter at once, so that saving and recovery need nothing new. All of it is one step in the history. A new footnote that is left empty leaves no step at all.
- The box closes with Enter or Escape, when the page is clicked, and before anything that leaves the page. It does not close when another window comes to the front. Enter that belongs to a Malayalam composition does not close it.
- In the box, Ctrl+Z undoes only what was typed there. Page Up and Page Down keep what was typed and go to the next footnote of the chapter.
- When Backspace, Delete, typing or pasting takes marks from the page, their words go to Darlings first. This is one step with the change on the page. The entry has NEO's label `Footnote`, the chapter's id and `<p>words</p>`. If Darlings cannot be saved, the page stays as it is and says why. An empty footnote just goes.
- `Msg::Cut` and Move to Darlings take footnotes along, and add no entry for them.

- [x] Failing tests:
  - `the_keys_open_no_new_book`: Ctrl+Shift+N with the switch on, off, and in a text file. The page and its unsaved words stay.
  - `a_footnote_has_the_form_of_neo`: the exact bytes, with `&`, `<`, `>`, `"` and a no-break space.
  - `an_open_note_is_changed_in_place`: other attributes and their order stay.
  - `an_empty_note_leaves_nothing`: a new one and an old one that is emptied.
  - `one_undo_takes_a_whole_footnote`, and redo brings it back with its number.
  - `what_is_typed_in_the_box_is_recovered`: stop after a change, start again.
  - `deleted_footnotes_go_to_darlings`: Backspace, Delete, a selection with two, and one undo that takes both out of Darlings again.
  - `darlings_that_cannot_be_saved_keep_the_footnote`.
  - `a_footnote_is_not_counted_today`: 40 words in a note change neither the total nor today.
  - `enter_ends_a_composition_first`.
- [x] Implement.
- [x] By keys in the real program: add three, change one, turn through them, remove one, undo, close and open. Try it in a window of 780 by 480 and with the chapter list kept open.
- [x] Break four rules on purpose and see the tests fail. Run the checks on both systems, tick, commit.

**Built** on 25 December 2026. It differs from the text above in these ways:

- **Cut** also puts the words of a footnote into Darlings, with the same message. Until Task 64 the clipboard cannot carry a footnote, and its words would be lost. Task 64 must change this, together with the test `cut_words_leave_no_footnote_behind`. Move to Darlings takes footnotes along, as planned.
- `Chapter::without_note`, `notes` and `notes_lost` replace `without_mark` and `marks_in`. `Jotter` has no `what`: the number and the words are read from the chapter.
- `src/recovery.rs` did not change, because each change in the box is already in the chapter.
- Most of the code was written before its tests, which the process does not allow. To prove the tests, 18 rules were broken on purpose, and each break makes a test fail. Two of them passed at first, for sprints and for old words pasted over a footnote, and got their own tests. A 19th break changes nothing for the writer: without the save check in `keep_shed`, `move_passage` still keeps the footnote with the same message.
- Footnotes keep out of sprints as they keep out of the words of today.

Trying it in the program found three faults that no test had shown. Each has a test now:

- After the box closed, the old selection was still there, and the next key replaced the number. The editor in `vendor/iced_graphics` kept a selection when the caret was moved without one.
- Options listed Footnotes twice.
- On a page scrolled by a part of a line, the last line could keep a plain look, so its number was black after the box closed. The same editor counted too few lines to colour. This fault is older than footnotes and could also leave bold, italic and Indic letters of that line in the wrong face.

**Checked** 686 tests on Windows and 676 on Ubuntu pass, with 94.52% line coverage. The program is 6,220,800 bytes, and was 6,167,552. By keys in the running program: turned on in Options, three footnotes added, one changed, turned through with Page Up and Page Down, one removed with Backspace and brought back with Ctrl+Z, closed and opened. The files had NEO's form each time, and the count of words did not move. Looked at on Paper with the chapter list kept open, and on Night at 780 by 480 with a long footnote in Malayalam. Not tried: typing Malayalam into the box with a real keyboard, a screen reader, and the box on Linux and macOS by sight.

### Task 64: Cut, copy and paste keep footnotes and styles

**Files** Create `src/carried.rs`, `src/carried_tests.rs`. Extend `src/passage.rs`, `src/menu.rs`, `src/main.rs`, `src/editor.rs`.

**Consumes** `Chapter::cut`, `Chapter::put`, `Chapter::said`, `App::note_cut`.

**Produces**

- `Chapter::copied(&self, a: Place, b: Place) -> Option<Passage>`
- `pub struct Carried { words: String, passage: Passage }` and `App::carried: Option<Carried>`
- `Carried::matches(&self, pasted: &str) -> bool`, after `document::canonical` on both
- `Chapter::paste(&self, a: Place, b: Place, passage: &Passage) -> Result<(Chapter, Place), Protected>`

**Rules**

- The clipboard gets plain words without marks, as other programs need. NeoFlash keeps the styled passage beside it until something else is cut or copied, or the program ends.
- When what is pasted is exactly those words, the styled passage goes in, also in another chapter or another book. Anything else goes in as plain words, as now.
- A pasted passage joins the line it is put into, as plain words do now. It does not become paragraphs of its own.
- A passage that cannot go in as it is goes in as plain words, and its footnotes go to Darlings with the message for removed footnotes.
- Ctrl+C and Ctrl+X in the editor widget go through `Msg::Copy` and `Msg::Cut`, so the keys and the menu do the same.
- Pages of Notes keep their styles in the same way. Footnotes and flags are left out there. A text file takes plain words.

- [x] Failing tests:
  - `a_footnote_travels_with_its_sentence`: in the same line, another chapter and another book.
  - `bold_and_italic_come_along`.
  - `the_clipboard_has_only_words`: `The scale`, with no number.
  - `newer_words_win`: copy, change the clipboard outside, paste.
  - `a_passage_pastes_into_the_middle_of_a_line` with one paragraph and with three.
  - `what_moved_is_not_new_today`: cut and paste a passage of 50 words with a footnote.
  - `a_text_file_gets_plain_words`.
- [x] Implement.
- [x] Break three rules on purpose, run the checks on both systems, tick, commit.

**Built.** Clipboard commands share the editor's keyboard route. NeoFlash carries styles and footnotes in memory and writes plain words to the system clipboard. A note-only cut uses the existing Darlings safeguard because there are no words to put on the clipboard. Notes preserves imported footnotes at the source and strips marks from pasted story text. Replacing a footnote keeps the old note in Darlings. The first paste of a cut passage gets move credit, and a second paste follows the normal counting rules.

Windows `./check.ps1` passed 698 tests with 94.56% line coverage. Ubuntu passed 688 tests and Clippy. On both systems, reintroducing three clipboard defects in a temporary copy failed the expected tests. The Windows release-profile executable was rebuilt. The real-window keyboard and Malayalam IME walkthrough remains in Task 65.

### Task 65: Accept and record 0.17.0

- [x] Extend `tools/check-neo-copy.js` with `--footnotes <library> <book> <new folder>`. NEO's own code reads the marks that NeoFlash wrote with the same words and numbers. NeoFlash reads those that NEO wrote.
- [x] Set the version to 0.17.0. Run `./check.ps1`, the Ubuntu tests and Clippy, and rebuild.
- [x] By keys in the real program, with a made-up bilingual book: everything in Tasks 62 to 64 in one go, a restart in the middle of a note, a snapshot and a restore with footnotes, a chapter with footnotes moved and removed, and a Reading only book.
- [x] Record results, size and memory in [review](../../design/review.md). Update parity, terminology, README, the keyboard list and the [handoff notes](../README.md). Commit. Ask the writer to try it.

**Built.** [Results](../../design/review.md#n7-build-1-native-results--29-december-2026). The walkthrough found that on Windows every paste of a copied passage was taken for text from another program, so bold and footnotes were lost. It is fixed, with a test. The keyboard list now names Ctrl+Shift+V.

## Build 2 · Sticky notes (0.21.0)

### Task 66: Read and write `stickies.json`

**Files** Create `src/sidecar.rs`, `src/stickies.rs` and their tests. Change `src/darlings.rs`. Extend `src/history.rs`, `src/carry.rs`, `src/chapters.rs`.

**Consumes** `darlings::{all, change, make, mended}`, `chapters::{write, id, Watch}`, `Chapter::marks`.

**Produces**

- `sidecar::read(book: &Path, name: &str, unread: &str) -> io::Result<Vec<Value>>` and `sidecar::write(book: &Path, name: &str, all: &[Value], at: Watch<'_>) -> io::Result<()>`. Darlings use them with the same behavior as now.
- `pub struct Sticky(Value)` with `id`, `chapter`, `text` and `resolved`. Fields that NeoFlash does not know stay.
- `pub enum Edit { Put { at: usize, sticky: Sticky }, Drop { id: String } }`. `Put` replaces the note with the same id.
- `stickies::list(book)`, `stickies::change(book, edits, at) -> io::Result<Vec<Edit>>`, as for Darlings
- `stickies::pair(all: &[Sticky], pages: &[(String, Vec<String>)], fresh: &mut dyn FnMut() -> String) -> Paired`: NEO's `reconcileMarks`. `Paired` has the edits, and the flags that need another id.
- `Step::stickies` and `Step::stickies_back`, turned and applied as Darlings are

**Rules**

- A new note is `{"id":"s-…","chapterId":"…","text":"","resolved":false}` at the end of the list, with `chapters::id`.
- Pairing gives a copied flag an id and a copy of the words of its own, corrects the chapter of a flag that moved, and gives a flag without a note an empty one. A note without a flag stays. Pairing is written with the next change, never when a book is only opened.
- A file that cannot be read is never written over. Its message is "Sticky notes cannot be read."

- [x] Failing tests:
  - `darlings_read_and_write_as_before`: the existing tests pass unchanged on the shared code.
  - `a_list_from_neo_is_read`, with a field that NeoFlash does not know, and a resolved entry.
  - `a_copied_flag_gets_its_own_note`, `a_moved_flag_belongs_to_its_new_chapter`, `a_flag_without_a_note_gets_an_empty_one`.
  - `opening_a_book_writes_no_list`.
  - `a_damaged_list_is_kept`, `a_failed_write_changes_nothing` at every write in turn.
- [x] Implement.
- [x] Break three rules on purpose, run the checks on both systems, tick, commit.

**Built on 29 December 2026.** On Windows 818 tests passed, 9 ignored; Ubuntu passed 805. Three rules were broken on purpose (a copied flag sharing a note, a moved flag keeping its chapter, a removed note staying), and a test failed each time. The program is 7,559,168 bytes, 17,920 more than 0.20.0. Nothing on screen uses it yet.

- Ruling: a change to the list that cannot be made stops the whole step, with "Not changed" and the reason. What the step puts into the list is written before the page, and what it removes afterwards.

### Task 67: Leave a flag and write its note

**Files** Extend `src/jotter.rs`, `src/footnote.rs`, `src/main.rs`, `src/menu.rs`, `src/studio.rs`, `src/recovery.rs`.

**Consumes** Tasks 63 and 66.

**Produces** `Msg::Sticky`, and `Jotter` for `Mark::Flag`. `Chapter::without_flag(&self, at: Place) -> Option<Chapter>`, which also tidies the spaces.

**Rules**

- The menu item is `Sticky &note`, with Ctrl+Shift+X, after Footnote. With Shift, `x` is `Msg::Sticky` and never cuts. The flag and one space after it go in at the caret, or at the end of a selection.
- The note belongs to the list file and not to the chapter. The chapter with the flag is saved first, then the note. While the box is open, the note is saved with the same timer as the page, and at once when the box closes.
- Words in the box that are not saved yet are in the recovery draft, with the id of their flag.
- Enter goes to just past the flag and its space. Shift+Enter adds a line. An empty note keeps its flag, as in NEO.
- Backspace and Delete at a flag, and any change that takes a flag from the page, drop its note in the same step, with the message. `Msg::Cut` and Move to Darlings leave the note in the list.
- Removing a flag between two spaces leaves one. A no-break space that NEO put beside it becomes a plain one.

- [x] Failing tests:
  - `the_keys_cut_nothing`: Ctrl+Shift+X with a selection.
  - `a_flag_has_the_form_of_neo`, with the space after it.
  - `the_note_is_saved_beside_the_book`, with two lines and Malayalam.
  - `one_undo_takes_flag_and_note`, and redo brings both back with the words.
  - `backspace_on_a_flag_drops_its_note`, `a_cut_flag_keeps_its_note`.
  - `a_note_is_recovered`: stop while typing in the box.
  - `a_list_that_cannot_be_saved_says_so`: the words stay in the box, and Retry works.
- [x] Implement. Try it by keys, break three rules on purpose, run the checks, tick, commit.

**Built on 29 December 2026.** On Windows 837 tests passed, 9 ignored; Ubuntu passed 824. Three rules were broken on purpose (a cut flag dropping its note, spaces not tidied, unsaved words left out of the recovery copy), and a test failed each time. The program is 7,605,760 bytes, 46,592 more than after Task 66.

Tried in the Windows program with made-up books, by keys posted to its window: a flag and two lines, deleted and undone, reopened, Malayalam characters, a read-only list, and restarts after the program was stopped. That found three faults, each repaired with a failing test first: the recovered box closed as the window opened, its caret was at the start, and Retry could not pass the box. Once, after such a restart, the menu bar stayed unpainted until the window was redrawn; it did not happen again. Not tried: a Malayalam keyboard's composition, a real keyboard, 150% scale, a screen reader, macOS.

- Ruling: Ctrl+Shift+X beside a flag, or just past its space, opens that note, as for footnotes.
- Ruling: only a new flag is a step of the book's undo. Changes to the words of a note are undone in the box.
- Ruling: a list that cannot be read is left alone. Its flags can still be deleted.
- Ruling: a box whose words cannot be saved stays open, and other commands wait, except closing the window, Save, Save as and Retry.
- Left for later: a flag pasted twice, or into another book, has no note of its own until pairing is used.

### Task 68: The Sticky notes screen, and chapters with flags

**Files** Create `src/stickies_page.rs`, `src/stickies_page_tests.rs`. Extend `src/shelf.rs` (`Screen::Stickies`), `src/menu.rs`, `src/studio.rs`, `src/carry.rs`, `src/removal.rs`, `src/chapters.rs`, `src/arrange.rs`, `src/outline.rs`, `src/restore.rs`.

**Consumes** Tasks 66 and 67.

**Produces** `stickies_page::Act { Open, Leave, Pick(usize), GoTo, Resolve, Travel(bool) }` and `Msg::Stickies(Act)`.

**Rules**

- The menu item is `Stick&y notes`, after Notes in View.
- The screen lists the open notes in the order of the book. Each row has the chapter's name, the note's words and the words around its flag. Notes without a flag come last, under "Not on a page". They can only be resolved.
- Up and Down choose, Enter or Go to opens the chapter with the box on that note, and Delete or Resolve takes flag and note away. Ctrl+Z works there, as in Darlings. Escape goes back to the page and its caret.
- The chapter list shows ⚑ after a chapter that has a flag on its page.
- Flags no longer stop a chapter from being joined, folded or removed. `has_flags` goes, with its messages. A joined chapter's notes get the id of the chapter above in the same step. The notes of a removed chapter wait under "Not on a page" and find their flags again when it comes back.
- A restored version may have a flag whose note is gone. It gets an empty one with the next change.

- [ ] Failing tests:
  - `notes_are_listed_in_the_order_of_the_book`, `a_note_without_a_flag_can_only_be_resolved`.
  - `go_to_opens_the_right_flag`: two flags in one line, in another chapter.
  - `resolve_and_undo_from_the_list`, in a chapter that is not open.
  - `joining_takes_the_flags_along`, `removing_and_undoing_pairs_them_again`: compare both files to the byte after undo.
  - `a_restore_with_an_old_flag_loses_nothing`.
  - `an_empty_list_says_so`, `an_unreadable_list_says_so`.
- [x] Implement. By keys, with 40 notes in 12 chapters and a window of 780 by 480. Break four rules on purpose, run the checks, tick, commit.

**Built** on 2026-12-29. Rulings:

- A flag and its note are matched by the flag's id, not by `chapterId`. A flag without a note is listed with no words.
- Resolve removes the flag in a chapter that need not be open. When `stickies.json` cannot be written, the flag goes and the note stays under “Not on a page”, with the reason shown, as for Backspace on the page.
- A flag inside a paragraph that NeoFlash does not know is not read. Its note is listed under its chapter with Go to and no Resolve. Found by a test: it was listed as loose, and Resolve dropped its words while the flag stayed.
- Undo and redo move notes between chapters and keep the words that they have now.
- A step that moves no notes no longer needs `stickies.json` to be readable. Before this, a damaged list stopped Move to Darlings.
- On the list, only steps that change flags and notes alone can be undone.
- `outline.rs` needed no change: folding goes through the same join.

Tried by keys with 40 made-up notes in 12 chapters at 780 by 480: the list to its last row, Go to, Resolve with undo and redo, a join with undo and redo (files checked), and ⚑ in the chapter list. Removal and restore are covered by tests only. Four rules broken on purpose were each caught. Checks passed on Windows (858 tests) and Ubuntu (845). The release build is 7,657,472 bytes, 51,712 more than Task 67's. One Windows test that makes a folder junction failed once in two of the runs and passed when run again; it is not part of this task.

### Task 69: Accept and record 0.21.0

- [x] Extend `tools/check-neo-copy.js` with `--stickies <library> <book> <new folder>`. NEO's `mergeSidecar` and `reconcileMarks` find nothing to correct in what NeoFlash wrote, and NeoFlash reads a list that NEO wrote.
- [x] Set the version to 0.21.0. Run all checks and rebuild. By keys: leave three flags, write, restart, go to each, resolve one, undo, join and remove a chapter with a flag, undo both, and close `stickies.json` to writing.
- [x] Record everything as in Task 65. Commit. Ask the writer to try it.

Done on 29 December 2026, with [results](../../design/review.md#task-69-acceptance-of-0210--29-december-2026). The check against NEO needed the pairing that Task 67 had left for later, so it was built first, test first: a pasted flag whose id the book already has gets its own id and a copy of the words, a pasted flag without a note gets an empty one, a note’s chapter follows its flag when a chapter is written, and a restored flag that now sits in another chapter gets its own note. `stickies::pair` stays unused.

## Build 3 · Export (0.22.0)

### Task 70: The book as sections and paragraphs

**Files** Create `src/manuscript.rs`, `src/manuscript_tests.rs`. Extend `src/chapters.rs`, `src/main.rs`.

**Consumes** `Book::version`, `neo::{chapters, decode, next_tag}`, `Book::lone`.

**Produces**

```rust
pub struct Manuscript {
    pub title: String, pub subtitle: String, pub author: String,
    pub language: String, pub uuid: String,
    pub cover: Option<(Vec<u8>, &'static str)>, // the picture, and png, jpg or webp
    pub sections: Vec<Section>, pub contents: bool,
}
pub struct Section {
    pub kind: &'static str, // as in neo::KINDS
    pub heading: String, pub own: String, // the writer's own title, at the end of the heading
    pub in_part: bool, pub front: bool, pub paras: Vec<Para>,
}
pub enum Set { Prose, Flush, Poetry, Box, Break, Blank }
pub struct Para { pub set: Set, pub align: Align, pub runs: Vec<Run>, pub language: Option<&'static str> }
pub enum Align { Natural, Center, Right }
pub enum Run { Text { words: String, bold: bool, italic: bool, under: bool, strike: bool }, Line, Note(String) }
```

- `manuscript::paras(html: &str, story: bool) -> Vec<Para>`
- `Book::keep_uuid(&mut self) -> String`: the book's `uuid`, written once
- `Book::manuscript(&self, uuid: String) -> Result<Manuscript, String>`: it only reads, and the error is what the writer reads

**Rules** These are NEO's, from `parasFromHtml` and `exportChapters`.

- It reads the file and not the editor's model, because the editor protects formatting that an export has to understand. Words outside a paragraph, in a table, a list or an unknown tag become paragraphs. No word is ever dropped.
- Flags, gray outline lines and the section breaks that NEO planted for them are left out. Empty lines in the story become one blank line, and none at the top or the end of a chapter. On other pages they are left out.
- An italic inside an italic is upright. No-break spaces beside another space or at the edge of a paragraph become plain ones, and all others stay. Characters that XML forbids are left out.
- A book with one chapter has no heading. A heading is "Chapter 7 — Holston", with an en dash in German, Dutch, Polish, Romanian, French, Italian and Hungarian. `exportCustomChapterTitles` in the book's library gives the title alone. A part's first line is its title. An empty front or back page is left out. The Contents entry marks the place of the contents.
- The language is the library's `spellLanguage`. Without one, it is the language of the script that has most of the letters, such as `ml` for Malayalam and `hi` for Devanagari, and `en` for Latin letters. A paragraph that is mostly in another script has a language of its own.
- A chapter that cannot be read stops the export: "Chapter 3 cannot be read." with the reason. No cover is used when its name is not NEO's `cover-<number>` with `png`, `jpg` or `webp`, or when the picture is not what its name says.
- A book without `uuid` gets one, written to `book.json` before the file is made. When the book may not be written, the number is made from its folder's name and its first chapter's id, so it is the same each time.

- [x] Failing tests:
  - `no_words_are_lost`: a chapter with a `div`, a table, a list, loose text, `<br>`, an unknown tag and a damaged end. All its words come out in order.
  - `flags_and_gray_lines_stay_home`, `blank_lines_come_out_as_on_the_page`.
  - `emphasis_in_emphasis_is_upright`, `no_break_spaces_of_the_writer_stay`.
  - `headings_are_neos`: numbered, titled, unnumbered, prologue, parts with restarted numbers, one chapter, and titles only.
  - `front_pages_come_first`, with and without Contents.
  - `the_language_follows_the_letters`: English, Malayalam, an English book with one Malayalam paragraph, and `spellLanguage`.
  - `an_unreadable_chapter_stops_the_export`.
  - `the_number_of_a_book_stays`: two exports, and a Reading only book, whose folder is unchanged to the byte.
- [x] Implement.
- [x] Break four rules on purpose, run the checks on both systems, tick, commit.

Done on 29 December 2026. `src/manuscript.rs` has the structures and rules above; `Book::export_source` and `Book::keep_uuid` are in `src/chapters.rs`. Nothing calls them yet, so the program on screen is unchanged and its size is the same 7,675,904 bytes. Checks passed on Windows (873 tests, 94.49% of lines) and Ubuntu (860). Four broken rules were each caught: upright italic, gray section breaks, blank lines at the end, and signed lines under a part's heading.

Where it differs from NEO, so that no word is lost: a block such as a table cell or a list item ends the paragraph, where NEO can run two of them together; an empty line that holds only a footnote is kept, where NEO drops it. A part's title is in `own`, to be shown under its heading. A picture hidden by New cover is still the cover in an export, as in NEO. Named HTML characters other than the four NEO writes, such as `&mdash;` in a file mended by hand, stay as written.

### Task 71: Write an EPUB

**Files** Create `src/zip.rs`, `src/epub.rs`, their tests, and `tools/check-export.py`.

**Consumes** Task 70, the Rachana font already in the program.

**Produces** `zip::pack(parts: &[(String, Cow<'_, [u8]>)]) -> io::Result<Vec<u8>>` and `epub::pack(book: &Manuscript, modified: &str) -> io::Result<Vec<u8>>`

**Rules**

- The ZIP file is stored, with CRC-32, UTF-8 names and a fixed date of 1 January 1980. `mimetype` comes first, without extra fields. More than 65,535 parts or 4 GB is an error.
- The parts, their names, the reading order, the style sheet and the footnotes are those of `buildEpubEntries` and `chapterXhtml` in NEO, with these differences:
  - Without a cover there is no cover page and no mention of one.
  - Each page and `content.opf` has the book's `xml:lang`, and a paragraph with a language of its own has that.
  - With Malayalam in the book, `fonts/Rachana-Regular.ttf` and its licence are inside. Only paragraphs with `lang="ml"` name it.
  - A LitRPG box uses the reader's own fixed-width font.
- A footnote is a link that a reading app shows in place, and its words stand at the end of the chapter with a link back. Numbers run through the book.

- [x] Failing tests:
  - `a_zip_is_read_by_others`: known CRC-32 values, sizes and offsets, a Malayalam name, an empty part.
  - `the_type_comes_first_and_as_it_is`: bytes 30 to 58 of the file are `mimetypeapplication/epub+zip`.
  - `every_part_is_listed_once`: the manifest, the reading order and the contents name the same chapters.
  - `footnotes_lead_there_and_back`, across two chapters.
  - `special_letters_are_safe`: `&`, `<`, `"`, an emoji and a forbidden control character in the title, a heading, a note and the text.
  - `only_a_malayalam_book_has_the_font`, `no_cover_leaves_no_trace`.
- [x] Implement.
- [x] Write `tools/check-export.py <file> <book folder>`: it opens the file with Python's `zipfile`, reads every part as XML, follows every link, and compares the words with those in the chapter files, by code that shares nothing with ours. See it fail on a file with one word changed and one link broken.
- [x] Look at a chapter, a footnote, a part page and Malayalam in the browser pane, as a check only. Break three rules on purpose, run the checks, tick, commit.

Done on 29 December 2026. `src/zip.rs`, `src/epub.rs` and `tools/check-export.py` are built; no command calls them until Task 73, so the program is unchanged at 7,675,904 bytes. Checks passed on Windows (883 tests, 94.59% of lines) and Ubuntu (870). A made-up bilingual book with a cover, a part, front pages, three footnotes, a flag, a gray line, a LitRPG box and a table made a file of 686,704 bytes. `check-export.py` found the same 75 words and 3 footnotes as the chapter files, and saw both a changed word and a broken link in a damaged copy. The chapter, footnote, part page, contents, title page and Malayalam were looked at in the browser pane, where the Malayalam took the font inside the file. Three broken rules were each caught: the CRC, the place of `mimetype`, and the font only in a Malayalam book. No EPUB validator, store or reading app has been tried.

One addition to the rules: a heading or title-page line that is mostly in Malayalam also says `lang="ml"`, so that it too has the font. A line that is mostly in Latin letters, with a Malayalam word in it, uses the reader’s own font.

### Task 72: Write a Word file

**Files** Create `src/word.rs`, `src/word_tests.rs`. Extend `tools/check-export.py`, `Cargo.toml` (feature `Win32_Globalization` of `windows-sys`, already downloaded).

**Consumes** Task 70, `zip::pack`, `App::font`, `App::indic`.

**Produces** `word::pack(book: &Manuscript, font: &str, indic: &str, paper: Paper) -> io::Result<Vec<u8>>` and `pub enum Paper { Letter, A4 }` with `Paper::here() -> Paper`

**Rules**

- The parts and the styles are those of `docxEntriesOf` in NEO: Title, Subtitle, Author, Heading 1 to 3, Body Text, Body Text No Indent, Poetry, Scene Break, Emphasis, Strong and real Word footnotes. An editor can restyle the book, and Word's navigation pane shows its chapters.
- Word sets Malayalam with a second set of properties, which NEO leaves out. Each run and style therefore also has `w:cs` with the Indic font, `w:szCs`, `w:bCs`, `w:iCs` and `w:lang` with `w:bidi`. Without them, bold Malayalam is not bold in Word.
- The paper is Letter where the computer's region uses it, and A4 elsewhere and when it is unknown.
- A cover is not part of a Word file, as in NEO.

- [x] Failing tests:
  - `properties_are_in_the_order_word_wants`: compare whole runs and paragraphs as text.
  - `footnotes_are_words_own`: the numbers 1 to n, the two separators, and no footnote part in a book without any.
  - `bold_malayalam_is_bold`, `each_script_has_its_font`.
  - `a_chapter_starts_a_page`, also the only one, which has no heading.
  - `a_box_is_one_box`: three LitRPG lines, with their spaces.
- [x] Implement.
- [x] Extend `tools/check-export.py` for `.docx`. Then let Word, which is on this computer, open the file without showing it, count paragraphs and footnotes, read the styles, and close without saving. Use an own Word process and end only that one.
- [x] Break three rules on purpose, run the checks, tick, commit.

Done on 29 December 2026. `src/word.rs` is built and `check-export.py` reads Word files; no command calls the writer until Task 73, so the program is unchanged at 7,675,904 bytes. Checks passed on Windows (891 tests, 94.70% of lines) and Ubuntu (878). The made-up bilingual book, with bold and italic Malayalam, made a file of 15,054 bytes. `check-export.py` found the same 79 words and 3 footnotes as the chapter files, and saw a changed word and a footnote mark that leads nowhere in a damaged copy. Word on this computer opened the file read-only without showing it: 39 paragraphs, 3 footnotes, the named styles, A4 paper, and the Malayalam in Rachana, bold and italic where marked. Its 9 pages were saved as a PDF and looked at. Three broken rules were each caught: the bold of Malayalam, the footnote part of a book without footnotes, and the one box.

The contents list, the spacing of a box and the XML escaping moved from `epub.rs` to `manuscript.rs`, which both writers use. A Word file names its fonts and does not carry them, so a computer without Rachana shows Malayalam in another font. On macOS and Linux the paper is read from `LC_ALL`, `LC_PAPER` or `LANG`, and is A4 without them; this is not tried on macOS. Word’s `Quit` failed from PowerShell without `[ref]`, and the hidden Word that the check had started was ended by its process id.

### Task 73: Export from the File menu

**Files** Create `src/export.rs`, `src/export_tests.rs`. Extend `src/main.rs`, `src/menu.rs`, `src/dialog.rs`, `src/shelf.rs`.

**Consumes** Tasks 70 to 72, `recovery::replace`.

**Produces** `pub enum Kind { Epub, Word }`, `Msg::Export(Kind)`, `Msg::Exported(Kind, Result<PathBuf, String>)`, `export::name(title: &str) -> String`

**Rules**

- The menu items are `&Export as EPUB…` and `Export as &Word…`, before Goals. Both commands are in File when a book is open on its page. A text file and the Bookshelf do not have them.
- An open box is closed and the page saved first. If that fails, nothing is exported, and the page says why.
- The suggested name is the title with letters of every script, digits and `-` for spaces: `കടൽ-The-Seawall.epub`. The window opens in the folder of the last export on this computer, and the first time in `NeoFlash` in the home folder, because Windows blocks NeoFlash in Documents on some computers. A name without the right ending gets it.
- The file is made in another thread, so that the page can be written on. A second export waits until the first is done. It is written beside the old one and then takes its place. The filename must not be inside any known library folder.
- When Windows refuses because the file is open in Word, the message is "Not exported · Close The-Seawall.docx in the other program and try again."
- Leaving the save window changes nothing and says nothing. A book number that was not saved does not stop the export.

- [x] Failing tests:
  - `the_newest_words_are_exported`: type, then export without waiting.
  - `a_failed_export_keeps_the_old_file`: at every write in turn.
  - `a_library_is_never_overwritten`: `book.json` and a chapter's folder as the target.
  - `names_keep_malayalam`, and a title of only punctuation gives `Untitled`.
  - `leaving_the_window_changes_nothing`, `an_empty_book_says_so`.
  - `the_menu_has_export_only_in_a_book`.
- [x] Implement.
- [x] By keys in the real program: both exports of a bilingual book with footnotes and flags, again over the old files, and with the file open in Word. Measure a book of 100 chapters and 300,000 words: the page must take keys all the time, and the file should be ready within 3 seconds.
- [x] Break three rules on purpose, run the checks on both systems, tick, commit.

Done on 29 December 2026. **Export as EPUB…** and **Export as Word…** are in File while a book is open on its page. Checks passed on Windows (907 tests, 94.67% of lines) and Ubuntu (893). The program is 7,907,328 bytes, 231,424 more than before, with one copy of the Rachana font shared by the screen and the EPUB. Three broken rules were each caught: saving the page first, keeping out of libraries, and finishing an export before the window closes.

In the real program on Windows, with a made-up library: both commands by Alt, F and E or W; the suggested name `മഴ-The-Seawall` in the `NeoFlash` folder; a word typed just before is in the Word file; and `check-export.py` matched both files. With the Word file held by Word, the page said to close it and the file stayed as it was. A book of 100 chapters and 300,000 words was ready as EPUB in 177 ms and as Word in 243 ms, the window always answered within 54 ms, and memory went from 80 to at most 90 MB. That run found one fault that the tests had missed: the `NeoFlash` folder itself was refused as inside a library. It has a test now.

Not tried: the windows of Linux and macOS, a network drive, and Controlled folder access refusing the save.

Different from the text above: `Msg::Exported` carries the result only. The system window is asked for in `dialog.rs`. A target counts as inside a library when a folder above it holds `library.json` or `book.json`, or it is in a library that NeoFlash knows. A name without the right ending that would then replace a file is refused, because the window did not ask about that file. While an export runs, the two commands are not listed, and closing the window waits for it. A reason for failing stays on the page until the next change.

### Task 74: Accept and record 0.22.0

- [x] Set the version to 0.22.0. Run `./check.ps1`, the Ubuntu tests and Clippy, and rebuild.
- [x] Run `tools/check-export.py` on both files of three made-up books: a bilingual novel with parts, front pages and footnotes; one short story without chapters; and a copy with damaged and unknown formatting.
- [x] Compare the Malayalam chapter openings, conjuncts and chillus in both files with the page, for row M03.
- [x] Record results, size and memory in [review](../../design/review.md). Update parity, terminology, README and the [handoff notes](../README.md). Say that no EPUB store or reading device has been tried. Commit. Ask the writer to open both files in the programs they use.

Done on 29 December 2026 as 0.22.0, [with results](../../design/review.md#task-74-acceptance-of-0220--29-december-2026). The story without chapters is a book with one chapter and no front pages. The status line said “Exported · file” after Task 73 and now says “Exported: file”, as approved.

## Not in this plan

PDF, the KDP paperback, NEO's Manuscript Format, plain text, Markdown and web pages, Chapter titles only in Options, exporting one chapter or a shelf, making a cover, importing Word files, and email. They can use `src/manuscript.rs` later. Also left out are clicking a number to open it, a list of footnotes under the chapter, and sticky notes beside Notes.

NEO opens a footnote with a click. In NeoFlash a click only places the caret beside the number, and Ctrl+Shift+N opens it.
