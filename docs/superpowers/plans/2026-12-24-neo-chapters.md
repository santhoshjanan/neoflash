# N3 · Chapters, Quiet Studio and Resume: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Status** Approved with its five choices, 24 December 2026. Part 1 is built as 0.7.0 and waits for the writer. Parts 2 and 3 start after the writer has tried the build before them.

**Goal:** Write in imported books chapter by chapter, arrange chapters, and return to the same place, without losing anything NEO stored.

**Architecture:** `src/markup.rs` turns one NEO chapter into lines of text with their styles and back. Paragraphs that were not edited are written back byte for byte. `src/chapters.rs` reads and saves a book inside a marked working copy. The page is still Iced's native text editor over cosmic-text. No HTML is displayed or loaded into the app: it is only the format NEO's files use.

**Tech Stack:** Rust 2024, Iced 0.14, cosmic-text, tempfile 3, `serde_json` 1 with its `arbitrary_precision` feature added. No new dependency.

**Spec:** [R1–R2, W1–W2 and Safety](../specs/2026-12-23-neoflash-design.md), the [approved T2 design](../../design/review.md#t2-approved-design--23-december-2026), and [NEO at d01b351](../../discovery.md).

## Three builds

N3 is too large for one safe step. Each part is a working build that the writer tries before the next begins.

| Part | Build | Adds |
|---|---|---|
| 1. Write in imported books | 0.7.0 | Editing, saving and recovery, with a chapter list to move between chapters |
| 2. Arrange chapters | 0.8.0 | Adding, moving, titles, section breaks, splitting and joining, all with undo |
| 3. Quiet studio and resume | 0.9.0 | Menus, hidden controls while typing, Night, Typography…, reopening at the last place |

Part 1 is detailed below. Parts 2 and 3 have agreed cases and first failing tests. Their steps are written when they start, because they depend on what Part 1 teaches. Anything that changes a case comes back to the writer.

**Outline is not in N3.** The question that led to this plan called it "chapters and Outline". The approved sequence puts Outline in N4, with setup and Options. This plan keeps that sequence.

## Choices for the writer (all approved)

1. **One chapter on the page at a time. Recommended.** The approved studio shows the whole book as one long page. Iced's text editor handles one text at a time, and stacking one per chapter needs custom scrolling and lays out the whole book at once. Its speed on a long novel has not been measured. The alternative is to build and measure the long page first, before any editing ships.
2. **Copies made with 0.6.0 stay Reading only. Recommended.** They carry no mark, so NeoFlash cannot tell them from an original. Importing the library again gives a copy that can be written in. Nothing is lost, because 0.6.0 could not change books. The alternative is to ask "Is this a copy?" once, where a wrong answer would let NeoFlash write to an original.
3. **Footnotes and placeholder flags are shown but protected. Recommended.** They appear as † and ⚑. The words around them can be edited, but an edit that would remove one is refused, because Darlings, where NEO keeps a deleted footnote, comes in N6. A paragraph with formatting NeoFlash does not know can be read but not changed.
4. **If another program changed the same chapter, keep both.** The other version becomes the next chapter, titled "The Ferry (other version)". This follows NEO.
5. **New labels.** "(other version)", "Import this library again to write in it", "This part cannot be changed yet", Bold and Italic. Not saved, Chapters, Retry, Save as… and Reading only are already approved.

## What the writer will see in Part 1

1. An imported book opens at the place saved in NEO, or its first chapter. The chapter list is on the left, with names, opening words and the current chapter marked.
2. Typing works as in a text file. Bold and italic show on the page. Ctrl+B and Ctrl+I change them.
3. Changes save by themselves after a pause, and with Ctrl+S. Snapshots come in N6, so Ctrl+S only saves for now.
4. Malayalam inside italics keeps its chosen font and stays upright, because Rachana has no italic. The italic itself is kept in the file.
5. Underline, strikethrough, poetry, alignment and drop caps are kept in the file but not drawn yet. Outline notes hidden inside chapters are kept and not shown.
6. After a crash, the unsaved chapter reopens first.

## Global Constraints

- Write only inside a folder that carries NeoFlash's mark. Never write to an original, and never add a mark to an existing folder.
- An unedited chapter file is never rewritten. In an edited chapter, unedited paragraphs keep their exact bytes.
- Keep unknown fields, unknown files, IDs, field order and numbers in `book.json` exactly.
- Never treat a missing, unreadable, non-UTF-8 or cloud-only file as empty text.
- Recovery is written before the book. The chapter file is written before `book.json`.
- Linked text files keep every N1 behavior, including plain Ctrl+S.
- Preserve joiners, chillus and their legacy forms exactly. Uncommitted keyboard composition never reaches a file.
- Synthetic libraries only. No network requests while NeoFlash runs.
- `./check.ps1` passes, with 85% of lines overall and 95% each for document, editor, library, recovery, neo, import, markup and chapters.

## Review Focus

- **NEO is open on the same copy while the writer types:** both versions of the chapter survive, and typing continues. Task 3.
- **Locate… points a copy at the original library:** it opens for reading and nothing is written. Task 2.
- **A paste contains line breaks, `<b>` or `&`, or replaces a selection that includes a footnote:** pasted markup stays plain text, and the footnote edit is refused whole. Tasks 1 and 4.
- **Malayalam in bold or italic text:** font, caret and conjuncts are unchanged. Task 4.
- **The computer stops between saving a chapter and its list, or before either:** reopening finds a complete old or new version, and no words are lost. Tasks 3, 5 and 6.

---

## Part 1 · Write in imported books (0.7.0)

| File | Responsibility |
|---|---|
| Create `src/markup.rs`, `src/markup_tests.rs` | One chapter: file to lines, edits, lines to file |
| Create `src/chapters.rs`, `src/chapters_tests.rs` | A book on disk: open, save, conflicts, whether it may be written |
| Modify `src/import.rs`, `src/neo.rs` and tests | The mark. Share NEO's names, kinds and tag reading |
| Modify `src/editor.rs`, `src/typography.rs` and tests | Edits that carry styles, undo, drawing bold and italic |
| Modify `src/recovery.rs` and tests | A draft that remembers its book and chapter |
| Modify `src/main.rs`, `src/shelf.rs` and tests | Chapter list, page, status, saving |
| Modify `tools/check-neo-copy.js`, `check.ps1`, `Cargo.toml`, `Cargo.lock` | Acceptance, coverage, version |

### Task 1: Chapter text without loss

**Files:** Create `src/markup.rs`, `src/markup_tests.rs`. Modify `src/neo.rs` (share `next_tag` and `decode`), `src/main.rs` (module only), `check.ps1`.

**Interfaces:**
- Consumes: `neo::next_tag`, `neo::decode`.
- Produces:

```rust
#[derive(Clone, Copy, PartialEq, Eq)] pub enum Style { Bold, Italic }
#[derive(Clone, PartialEq)] pub struct Chapter { /* lines and what follows them */ }
pub struct Shown { pub range: Range<usize>, pub bold: bool, pub italic: bool }
impl Chapter {
    pub fn parse(html: &str) -> Option<Chapter>;    // None: read only
    pub fn html(&self) -> String;
    pub fn text(&self) -> String;                   // lines joined with '\n', as the editor holds it
    pub fn styles(&self, line: usize) -> Vec<Shown>;
    pub fn place(&self, paragraph: usize, utf16: usize) -> (usize, usize); // NEO's caret, moved to the nearest safe place
    // Places are (line, byte). Err leaves the chapter unchanged. Ok is the range that really went,
    // because a section break goes whole. The editor removes the same range.
    pub fn replace(&mut self, from: (usize, usize), to: (usize, usize), text: &str) -> Result<(Place, Place), Protected>;
    pub fn toggle(&mut self, from: (usize, usize), to: (usize, usize), style: Style) -> Result<(), Protected>;
}
pub struct Protected;
```

**Rules:**

- `parse` returns `None` unless `html()` on the untouched result equals the input exactly.
- Each top-level `<p>` is a line and keeps its source. `<br>` inside a paragraph starts another line of the same paragraph. `<p><br></p>` is one empty line.
- `b`, `strong`, `i`, `em`, `u`, `s`, `strike`, `sub` and `sup` without attributes are styles and keep their tag names. An `i` inside an `i` is upright, as in NEO (`styles.css` 933).
- `span.fn` shows as † and `span.ph-mark` as ⚑. Each keeps its source and cannot be partly or wholly replaced.
- `p.ghost` and anything between paragraphs are hidden. They stay with the line after them, and move to the next line or the end of the chapter if that line goes.
- `p.scene-break` shows `***`. It can only be removed whole: by a range that covers it, or by one that joins it to the line before or after, which is what Backspace and Delete at its edge produce.
- A paragraph may be edited when its class is absent, `poetry` or `flush`, and everything inside is listed above. Any other paragraph is protected. Its opening tag, with alignment and unknown attributes, is kept.
- A new paragraph after `poetry` or `flush` is plain. After any other it copies the `style` attribute only, never an ID or `data-` attribute.
- Changed paragraphs write `&`, `<`, `>` and U+00A0 as `&amp;`, `&lt;`, `&gt;` and `&nbsp;`, as the browser does. Other characters are written as they are. Spaces need nothing else, because NEO shows them as typed (`styles.css` 917).

- [x] **Step 1: Write the failing tests.**

| Test | Asserts |
|---|---|
| `an_untouched_chapter_is_written_back_exactly` | For every fixture, `parse(x).unwrap().html() == x`: NEO's normal output, entities such as `&#39;` and `&quot;`, footnotes with `data-note="a > b"`, ghosts, poetry with `<br>`, alignment, `litrpg`, comments, text outside paragraphs, CRLF, an empty file. |
| `editing_one_paragraph_leaves_the_others_byte_for_byte` | Change the second of three. The first and third keep their source, including odd entities. |
| `styles_survive_typing_inside_beside_and_across_them` | Typing inside `<i>` stays italic. Typing at its end stays italic, and at its start does not. Deleting across `<b>a</b><i>b</i>` leaves both correct. |
| `pasted_markup_is_only_text` | Pasting `<b>x</b> & y\r\nz` gives two lines and `&lt;b&gt;x&lt;/b&gt; &amp; y`. |
| `footnotes_and_flags_cannot_be_lost` | Replacing a range that includes either is `Protected`, and the chapter is equal to its earlier clone. Typing on either side works. |
| `hidden_notes_outlive_the_lines_around_them` | Delete the line after a ghost, then the last line. The ghost's source is still in the file each time. |
| `a_section_break_goes_whole` | Backspace after `***` removes the break. Typing in it is `Protected`. |
| `unknown_formatting_is_read_only_where_it_stands` | A `litrpg` paragraph and one with `<font>` are protected. Their neighbours can be edited. |
| `paragraphs_split_and_join_as_in_neo` | Enter in a justified, a poetry and an italic paragraph. Joining keeps the upper paragraph's tag. |
| `neos_caret_is_found_among_hidden_notes` | `place` counts every `<p>`, ghosts included, and UTF-16 units, as NEO does (`app/undo.js` 15). Malayalam, an emoji, and values out of range. |
| `malayalam_code_points_are_unchanged` | The whole [Malayalam review sheet](../../testing.md#malayalam-review-sheet), both chillu forms, through an edit and back. |
| `any_edit_keeps_text_and_file_in_step` | 2,000 seeded random edits against a plain `String` model. After each, `text()` matches, and `parse(html())` gives the same text and styles. Print the seed on failure. |

- [x] **Step 2: Run them.** `cargo test --release --locked markup::`. Expected: FAIL on the assertions.
- [x] **Step 3: Implement `src/markup.rs`** until they pass.
- [x] **Step 4: Add `markup` and `chapters` to the 95% rule.** Run `./check.ps1`. Expected: Passed.
- Words outside any paragraph show as a protected line, so nothing a writer wrote is hidden without a sign.

- [x] **Step 5: Commit** "Edit NEO chapters without losing formatting".

### Task 2: Tell a copy from an original

**Files:** Modify `src/import.rs`, `src/import_tests.rs`, `tools/check-neo-copy.js`.

**Interfaces:**
- Produces: `pub const MARK: &str = "neoflash-copy.txt"`, `import::is_marked(dir: &Path) -> bool`, `import::is_here(path: &Path) -> io::Result<()>` (an error for links and files that are only in the cloud).

**Rules:** `copy` writes the mark into the hidden staging folder after every file has been compared, and before the folder gets its name. Its first line is exactly `NeoFlash working copy 1`, followed by a sentence saying what it is and that deleting it makes the copy Reading only. `is_marked` needs that first line in a regular file. NEO ignores such a file: it looks only for `library.json` and `book-` folders (`main.js` 549, 797). If the source already has a mark, the copy keeps that one. A different file with this name in the source fails the import with "This library already has a file named neoflash-copy.txt."

- [x] **Step 1: Write the failing tests.** `a_finished_copy_is_marked_and_the_original_is_not`, `a_failed_or_cancelled_copy_leaves_no_mark`, `a_copy_of_a_copy_is_marked`, `another_file_with_the_marks_name_is_never_replaced`, `an_unmarked_library_is_not_a_copy`, `a_linked_mark_does_not_count`.
- [x] **Step 2: Run them.** `cargo test --release --locked import::`. Expected: the new tests fail.
- [x] **Step 3: Implement.** Let `tools/check-neo-copy.js` accept the mark as the only extra file. Expected: all pass.
- [x] **Step 4: Commit** "Mark working copies".

### Task 3: Save a chapter safely

**Files:** Create `src/chapters.rs`, `src/chapters_tests.rs`. Modify `src/neo.rs`, `Cargo.toml`.

**Interfaces:**
- Consumes: `markup::Chapter`, `import::{is_marked, is_here, held}`, `recovery::replace`, and `neo`'s headings, kinds and `inside`.
- Produces:

```rust
pub struct Entry { pub id: String, pub name: String, pub title: String, pub opening: String, pub story: bool, pub words: usize }
pub enum Reason { Unmarked, Script, DamagedList, Unreadable, Unsupported, Contents }
pub struct Book { pub title: String, pub entries: Vec<Entry>, /* folder, book.json as read, each file as read */ }
pub enum Saved { Done, KeptBoth { other: String } }
impl Book {
    pub fn open(copy: &Path, folder: &str) -> io::Result<Book>;
    pub fn start(&self) -> Option<(String, usize, usize)>;      // entry, paragraph and UTF-16 offset for Chapter::place
    pub fn expect(&mut self, id: &str, html: &str);             // what a recovered draft was based on
    pub fn chapter(&mut self, id: &str) -> Result<Chapter, (Reason, String)>;  // String is its text for reading
    pub fn save(&mut self, id: &str, html: &str) -> io::Result<Saved>;
}
```

**Order of work in `save`:**

1. If `html` equals what was last read or written, do nothing.
2. Check the mark, that the path stays inside the copy, and `is_here`.
3. Read the file. If it already equals `html`, it is saved. If it differs from what was last read and has words, keep it first: write it under a new `ch-` ID, then insert that ID after this one in `book.json` with its title and "(other version)". A retry uses the same ID, and a version already kept in the book is not kept twice.
4. Write `html` to a temporary file beside the chapter, sync it, and rename it into place, retrying while Windows holds the file. Reuse `import::held` and `recovery::replace`.

`book.json` is read again just before it is changed. Only the needed fields change. The previous file becomes `book.json.bak`, as in NEO (`main.js` 1016). If it cannot be read, or came from a spare, the book is Reading only. N3 Part 1 writes `book.json` in no other case, so NEO's word counts, daily counts and last position are left alone.

- [x] **Step 1: Write the failing tests.**

| Test | Asserts |
|---|---|
| `saving_changes_one_file_only` | Compare names, bytes and times of the whole copy before and after. Only that chapter differs. |
| `an_unchanged_chapter_is_not_written` | The modified time stays. |
| `a_book_that_may_not_be_written_says_why` | One case for each `Reason`. `save` fails and nothing changes on disk. |
| `a_chapter_changed_elsewhere_keeps_both_versions` | Both texts exist, the other is next in order, its title ends "(other version)", and saving again adds nothing. |
| `a_deleted_chapter_file_is_written_again` | The missing file returns with the writer's text. |
| `a_list_changed_elsewhere_is_not_overwritten` | A chapter that NEO added to `book.json` meanwhile is still listed after a conflict save. |
| `unknown_fields_order_and_numbers_are_kept` | `12345678901234567890`, `0.1`, `1e21`, unknown objects and field order are unchanged. |
| `an_interrupted_save_leaves_a_whole_version` | Fail at create, write, sync, rename and each `book.json` step. Reopen: old or new, never partial, and both conflict texts exist after a retry. |
| `cloud_only_and_linked_chapters_are_refused` | Uses the plain-value decision from N2. |
| `the_book_opens_where_neo_left_it` | `lastPosition` with a Malayalam and an emoji offset, one that is out of range, and one for a missing chapter. |

- [x] **Step 2: Run them.** `cargo test --release --locked chapters::`. Expected: FAIL.
- [x] **Step 3: Implement.** Enable `arbitrary_precision`. Expected: all pass, then `./check.ps1` passes.
- [x] **Step 4: Commit** "Save chapters inside working copies".

### Task 4: Edit styled text

**Files:** Modify `src/editor.rs`, `src/editor_tests.rs`, `src/typography.rs`, `src/typography_tests.rs`.

**Interfaces:**
- Consumes: `markup::Chapter`.
- Produces: `Editor::styled(chapter: Chapter) -> Self`, `Editor::chapter(&self) -> Option<&Chapter>`, `Editor::toggle(&mut self, Style) -> bool`. `Editor::apply` returns `bool`, false when the edit was refused. `Editor::new(&str)` is unchanged for text files.

**Rules:** Work out the replaced range and the inserted text from the selection and the action, not by comparing texts, so a repeated letter keeps the right style. Apply it to the chapter first. If that is refused, the editor does not change. Undo restores text, styles and caret together, within today's limits. Highlighting combines styles with the Indic font. Indic runs always use the regular, upright face, because cosmic-text drops a family that has no matching style (`attrs.rs` 323). A chosen English font without an italic also stays upright. With nothing selected, Ctrl+B or Ctrl+I applies to the next words typed.

- [x] **Step 1: Write the failing tests.** `typing_pasting_and_deleting_keep_page_and_chapter_equal`, `a_refused_edit_changes_nothing_and_adds_no_undo_step`, `undo_and_redo_restore_styles_and_caret`, `toggling_a_style_undoes_in_one_step`, `deleting_one_of_two_same_letters_keeps_the_right_style`, `a_malayalam_commit_inside_italics_is_one_edit`, `indic_runs_keep_their_font_in_bold_and_italic` (inspect the shaped glyphs' font), `the_caret_is_right_after_a_style_changes_the_wrap`. The existing editor and typography tests stay unchanged.
- [x] **Step 2: Run them.** `cargo test --release --locked editor::` and `typography::`. Expected: the new tests fail.
- [x] **Step 3: Implement.** Expected: all pass, then `./check.ps1` passes.
- [x] **Step 4: Commit** "Show and edit bold and italic".

### Task 5: Recover a chapter

**Files:** Modify `src/recovery.rs`, `src/recovery_tests.rs`, `src/library.rs` (share its path escaping).

**Interfaces:**
- Produces: `enum Draft { Text { text, line, column }, Chapter { copy: PathBuf, folder: String, id: String, before: String, html: String, line: usize, column: usize } }`. `Recovery::read` returns `Option<Draft>` and `Recovery::write` takes `&Draft`.

**Rules:** Text drafts keep the `NF1` format exactly. Chapter drafts use `NF2`, with the length of every part checked on reading. 0.6.0 reports an `NF2` file as incomplete and leaves it alone. `before` is what the file held when last read, so Task 3's rule for changed files still applies after a restart. Opening the draft at start belongs to Task 6.

- [x] **Step 1: Write the failing tests.** `a_chapter_draft_returns_exactly` (Malayalam folder and text), `a_cut_or_changed_chapter_draft_is_refused_and_kept`, `text_drafts_keep_their_exact_format`.
- [x] **Step 2: Run them.** Expected: the new tests fail.
- [x] **Step 3: Implement.** Expected: all pass.
- [x] **Step 4: Commit** "Recover unsaved chapters".

### Task 6: Chapters on the page

**Files:** Create `src/studio.rs`, `src/studio_tests.rs`. Modify `src/main.rs`, `src/shelf.rs`, `src/shelf_tests.rs`. `neo::read_book` and `neo::headings` go, because a book is no longer read as one text.

**Interfaces:**
- Consumes: everything above.
- Produces: `App.book: Option<OpenBook>`, replacing `reading`, with the copy, `chapters::Book`, the current entry and each visited chapter's `Editor`. `Msg::{OpenChapter(String), Style(Style)}`.

**Behavior:**

- The chapter name and title stand above the page. The list shows "1 · The Ferry" and its opening words, in the approved form. Malayalam in the list uses Nirmala UI. In the smallest window the list and the page both stay usable.
- F6 and Shift+F6 move between the page, the list and the controls. In the list, the arrow keys move and Enter opens. Escape returns to the page.
- Autosave uses today's timing: 2 seconds after the last change, at most 10. Recovery is written first. Ctrl+S saves at once. Changing chapter, leaving and closing save first. If that fails, the chapter stays on the page with Not saved, Retry and Save as…. Save as… writes the chapter's words to a text file and says "Without formatting".
- On start, a chapter draft opens its book and chapter with the recovered text unsaved. If the file already equals the draft, the draft is cleared and the Bookshelf opens. If the copy or book is missing, the text still opens as Recovered draft, with Save as… and Retry.
- Contents shows "Built from your chapters" and cannot be typed in.
- A refused edit shows "This part cannot be changed yet" until the next edit.
- A book that cannot be written shows Reading only and why. An unmarked copy says "Import this library again to write in it."
- The word count is the whole story: Chapter, Unnumbered Chapter, Prologue and Epilogue. It leaves out names, titles, † and ⚑.
- Undo belongs to one chapter in Part 1 and is kept while the book is open. Part 2 joins it with moves.

- [x] **Step 1: Write the failing tests.** `an_imported_book_can_be_written_and_reopened`, `changing_chapter_saves_first_and_keeps_undo`, `a_failed_save_keeps_the_chapter_on_the_page`, `closing_with_an_unsaved_chapter_recovers_it`, `a_draft_that_reached_the_book_is_not_offered_again`, `a_draft_older_than_the_file_keeps_both`, `a_draft_without_its_book_can_still_be_saved`, `an_unmarked_copy_is_read_only_and_says_why`, `both_versions_are_listed_after_a_conflict`, `the_chapter_list_works_from_the_keyboard`, `the_story_count_leaves_out_other_pages`, `text_files_still_behave_as_before`. Extend `every_screen_draws`.
- [x] **Step 2: Run them.** Expected: the new tests fail.
- [x] **Step 3: Implement.** Expected: all pass, then `./check.ps1` passes.
- [x] **Step 4: Commit** "Write in imported books".

### Task 7: Accept Part 1

- [x] **Step 1: Check with NEO's own code.** Extend `tools/check-neo-copy.js` with `--changed <book>/<chapter>`: every other file is identical, and NEO's reader returns the edited words. Then change a chapter through NEO's `chapter:write` and open it in NeoFlash (L05, both directions).
- [x] **Step 2: Check the format with a browser.** Load saved synthetic chapters into an editable page in the built-in browser. Reading its `innerHTML` back must give the same text, styles and footnotes. This is a test page only.
- [x] **Step 3: Build** 0.7.0 with `cargo build --release --locked`.
- [x] **Step 4: Try the real app** with disposable data: edit mixed English and Malayalam, change chapters, bold and italic, a footnote, a file changed by another program, a read-only file, end the process while typing, the smallest window, the keyboard. Open a synthetic 100,000-word book with one 20,000-word chapter. Record opening time, typing delay and memory.
- [x] **Step 5: Compare hashes** of the synthetic original. Expected: identical.
- [x] **Step 6: Record** evidence, labels, parity rows and the checkpoint. Name every gap, including real Malayalam keyboards and the Windows folder window.
- [x] **Step 7: Commit**, then ask the writer to try it.

---

## Part 2 · Arrange chapters (0.8.0)

Files: extend `src/chapters.rs`, `src/markup.rs`, `src/main.rs`. Create `src/history.rs` for one undo history across the book.

| Case | First failing test | Accepted when |
|---|---|---|
| W2 Add | `a_new_entry_goes_exactly_where_it_was_asked` | + between entries, by mouse or keyboard, offers the eleven kinds in order. A second Contents is unavailable. Its file is written before `book.json` lists it. |
| W2, E05 Move | `moving_a_chapter_renumbers_and_undoes` | Drag, Alt+Up, Alt+Down and the approved commands. Restarted numbering is respected. No chapter file is rewritten. |
| Titles | `a_title_changes_only_its_own_field` | Titles can be typed above the page. Clearing one is allowed. |
| E01 Enter | `one_two_and_three_enters_match_neo` | New paragraph, `***`, new chapter, in story chapters only. Enter that confirms a composition does none of these. |
| Joining | `backspace_at_the_start_joins_without_losing_notes` | An empty entry is removed. Two story chapters join. If the lower one has notes, Darlings or flags in other files, joining is refused until N6 can move them. |
| E06 Undo | `undo_all_then_redo_all_returns_both_states` | One history for typing and structure. Undo opens the chapter it changes. Checked against a simple model with seeded edits. |
| Safety | `an_interrupted_split_or_join_loses_no_words` | Fail at every write. On reopening, every word is in a listed chapter or in recovery. |

Removed entries are added to `removedChapters`, as NEO expects (`app/saving.js` 542), and their files are kept until undo can no longer need them.

## Part 3 · Quiet studio and resume (0.9.0)

Files: create `src/session.rs`, `src/studio.rs` and tests. Extend `src/main.rs`, `src/typography.rs`.

| Case | First failing test | Accepted when |
|---|---|---|
| R1–R2 Resume | `recovery_then_last_place_then_bookshelf` | A draft comes first. Otherwise the last text file or chapter opens at its caret. A stale place moves to the nearest safe one. |
| R2 Missing | `a_missing_last_book_is_never_created` | It offers Locate… and Bookshelf. |
| Session file | `the_last_place_is_kept_outside_the_library` | Stored in NeoFlash's own folder. A damaged file means the Bookshelf, not an error. |
| W1 Quiet | `typing_hides_controls_without_moving_the_text` | Pointer, F6 or Escape brings them back. Save state and count stay. The text moves 0 pixels, measured. |
| W1 Failed save | `a_failed_save_stays_in_view_while_quiet` | Not saved, Retry and Save as… remain usable. |
| W1 Menus | `every_menu_command_works_or_is_absent` | File, Edit, Format, View, Window and Help, by mouse and keyboard, with working commands only. |
| Typography… | `fonts_change_from_the_format_menu` | The same English and Indic choices. The row of font controls above the page goes away. |
| Night | `night_keeps_text_readable_and_still` | Contrast at least 4.5 to 1 for page, selection and controls. |
| Keep open | `a_pinned_list_stays_after_a_restart` | The list opens from the left edge, by keyboard, or stays open. |

## Not in N3

Outline, setup and Options (N4). Goals and daily counts (N5). Notes, Darlings, Snapshots, and deleting a chapter that has writing (N6). Changing the kind of an existing entry, and restarting numbers at each part, were not in the approved walkthrough and need a short review. Also not included: new books inside a copy, editing footnotes, drawing poetry, alignment, underline or drop caps, smart quotes, find and replace, scripts, and sending changes back to the original.
