# N3 · Chapters, Quiet Studio and Resume: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Status** Approved with its five choices, 24 December 2026. Part 1 is built as 0.7.0 and approved. Part 2 is approved with its five choices and built as 0.8.0, which is approved. Part 3 is approved and being built, from Task 14.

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

Parts 1 and 2 are detailed below. Part 3 has agreed cases and first failing tests. Its steps are written when it starts, because they depend on what the parts before it teach. Anything that changes a case comes back to the writer.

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

**Status** Approved with its five choices built as 0.8.0 and approved, 24 December 2026. See [the results](../../design/review.md#n3-part-2-native-results--24-december-2026).

**Changed while building** `arrange` returns `Arranged`, not `Saved`. `changed_elsewhere` became `catch_up`. The history has `next` and `moved` instead of `put_back`. Tasks 10 and 11 were committed together, and the seeded undo test came with Task 12, because it needs adding, moving and titles. Keeping both versions does not clear the undo history. After a drop the list stays where it is.

**Goal:** Add, move, name, split and join chapters in an imported book, and undo any of it.

**Approach:** Every change to the book is one step: which chapters change, and how the list changes. The list is changed by small edits that name chapters by ID, made to a fresh copy of `book.json`, so changes from another program stay. Typing uses the same steps, so there is one undo history. The page still shows one chapter at a time, in the native text editor.

### Choices for the writer

1. **A chapter with a title is never removed or joined by Backspace. Recommended.** NeoFlash says "Clear the title first". NEO drops the title, and after a restart nothing can bring it back. The approved Outline already refuses such an entry.
2. **An empty entry can be removed from the list. Recommended.** With the entry focused in the list, Backspace or Delete removes it if it has no words, title or notes. Contents counts as empty, because it is built from the other chapters. Without this, a Contents page added by mistake could not be taken out later. A chapter with writing cannot be deleted before N6, where Darlings can keep its words.
3. **NeoFlash does not delete chapter files. Recommended.** A removed or joined chapter leaves the list, and its file stays in the copy's `chapters` folder. NEO does not show it. NEO deletes the file. Keeping it makes undo and a crash safer. The cost: if `book.json` and its spare are ever both lost, NEO rebuilds the list from the files, and removed chapters come back. Cleaning up is decided with N6.
4. **Holding Enter down only makes new paragraphs. Recommended.** A section break needs a second separate press, and a new chapter a third. In NEO a held key can create chapters.
5. **New labels.** "Add after 1 · The Ferry", "Add at the start", Title (the faint word where a title goes), "Clear the title first", "This chapter has notes and cannot be joined yet", "This entry is not empty" and "Not changed · " with the reason. The eleven kinds and their order are already approved.

### What the writer will see in Part 2

1. A faint + stands between entries in the chapter list. Choosing it shows the eleven kinds in place of the list, under "Add after …", with Cancel. The new entry opens, ready to write. A second Contents is unavailable.
2. Drag an entry to move it, or focus it and press Alt+Up or Alt+Down. Numbers follow. Moving a part moves only the part's own page, as in NEO.
3. The title above the page can be typed in for chapters, unnumbered chapters, prologues and epilogues, as in NEO. Enter goes to the page.
4. In the story, Enter makes a paragraph, a second Enter turns it into `***`, and a third starts a new chapter with everything below. This also works in the middle of a sentence. On other pages Enter is only a new line.
5. Backspace at the very start joins a chapter to the one above, or removes an empty one. Only story joins story.
6. Ctrl+Z takes back typing, moves, titles, splits and joins in the order they were made, and opens the chapter it changes. The history lasts while the book is open.
7. A new copyright page starts with "Copyright © 2026 Name" and "All rights reserved.", as in NEO.

### Rules for every change

- Order of writing: files that gain words, then `book.json`, then files that lose words. A crash can leave the same words in two chapters, but never in none.
- If `book.json` cannot be written, nothing changes on the page or in the list, and the status says "Not changed · " with the reason. If only the last file fails, the page shows Not saved with Retry, and recovery holds the words.
- Files changed by another program follow Part 1's rule: both versions are kept.
- If another program changed a chapter in the history, or the order, the undo history is cleared, as NEO does (`app/saving.js` 1555).
- A chapter that leaves the list is added to `removedChapters`, once, and at most the last 400 are kept. One that returns is taken out again (`app/saving.js` 542).
- Before the first change of order or kind, NEO 1's `prologue` and `epilogue` fields become `chapterKinds`, as NEO does (`app/core.js` 167). Otherwise moving a chapter would change what they are.
- A chapter "has notes" if its ID has anything in `chapterNotes`, `sectionNotes`, `stickies.json` or `darlings.json`, or a `notes-<id>.html` with words. If one of these files cannot be read, treat it as having notes.
- When a chapter splits, its notes stay with the upper chapter, as in NEO.
- A script, an unmarked copy or a damaged list allows none of this.

### Review Focus for Part 2

- **The writer presses Enter to confirm a Malayalam word:** it is never counted as an Enter. Task 11.
- **NEO renames or adds a chapter in the same copy while the writer moves one:** both changes remain. Task 9.
- **Undo after opening several chapters:** it opens the right chapter and never touches another. Task 10.
- **The disk refuses `book.json` in the middle of a split:** the page still holds every word in one chapter. Tasks 9 and 11.
- **A drag ends outside the list, or Escape is pressed:** nothing moves. Task 12.

| File | Responsibility |
|---|---|
| Modify `src/markup.rs` and tests | Splitting, joining, section breaks, a new chapter's first line |
| Modify `src/chapters.rs`, `src/neo.rs` and tests | Changing the list, order of writing, notes check |
| Create `src/history.rs`, `src/history_tests.rs` | One undo history for a book |
| Modify `src/editor.rs`, `src/studio.rs` and tests | Steps from typing, Enter, Backspace, titles |
| Modify `src/main.rs`, `src/shelf.rs` and tests | +, the list of kinds, dragging, keys |
| Modify `check.ps1`, `tools/check-neo-copy.js`, `Cargo.toml`, `Cargo.lock` | 95% for `history`, acceptance, version |

### Task 8: Split and join text

**Files:** Modify `src/markup.rs`, `src/markup_tests.rs`.

**Interfaces:**
- Consumes: `Chapter`, `Place`, `Protected`.
- Produces:

```rust
pub enum Enter { Nothing, Line, Plain, Break, Split }
impl Chapter {
    pub fn enter(&self, at: Place, run: usize) -> Enter;             // run: separate presses in a row, this one included
    pub fn make_break(&self, at: Place) -> Option<(Chapter, Place)>; // the caret stays with the words after the break
    pub fn make_plain(&self, at: Place) -> Option<Chapter>;          // an empty line of poetry becomes prose
    pub fn split(&self, at: Place) -> Option<(Chapter, Chapter)>;    // also takes away the break above the caret
    pub fn joined(&self, below: &Chapter) -> Option<(Chapter, usize)>; // and the line where `below` now starts
    pub fn alignment(&self) -> Option<&'static str>;                 // None without prose, "" for left
    pub fn blank(alignment: &str) -> Chapter;
    pub fn is_empty(&self) -> bool;                                  // hidden notes, † and ⚑ count as content
}
```

**Rules for `enter`, from `app/typing.js` 1001:** On a `***` line, `Nothing`. In a poetry or flush paragraph, `Plain` if it is empty, else `Line`. In a paragraph with words, only when the caret is at its start and `run` is 2 or more: `Split` if the paragraph above is a break, else `Break`. In an empty paragraph with one above it, `Split` under a break, else `Break`. Otherwise `Line`.

**Rules for the results:** An empty paragraph above the caret becomes the break and loses its `style` and class. Otherwise a new break goes in. At a split, empty lines on both sides of the seam go, but each chapter keeps at least one line. An upper chapter with nothing left is `<p><br></p>`. Hidden notes move with the line after them. Joining puts the two files' text one after the other without changing either. `alignment` follows `app/vim.js` 345: the most common of left, center, right and justify, a tie goes to the later paragraph, and breaks, hidden notes, poetry, flush, `litrpg` and empty lines do not count.

- [x] **Step 1: Write the failing tests.**

| Test | Asserts |
|---|---|
| `one_two_and_three_enters_match_neo` | From `<p>One two</p>` with the caret after "One ": after three presses, `<p>One </p>` and `<p>two</p>`. The same at the end of a chapter, in a justified paragraph and inside `<i>`. |
| `enter_on_a_break_or_in_poetry_follows_neo` | `Nothing` on `***`. An empty poetry line becomes `<p><br></p>`. Poetry never makes a break. |
| `a_split_keeps_untouched_paragraphs_exactly` | Entities, `litrpg`, a comment, a footnote and a hidden note below the caret have the same bytes in the lower chapter. |
| `a_split_leaves_no_empty_lines_at_the_seam` | Three empty lines around the caret. Splitting at the very start leaves `<p><br></p>` above. |
| `joining_undoes_a_split` | For each fixture without empty lines at the seam, `joined` after `split` equals the text before the break was made. |
| `a_new_chapter_is_aligned_like_the_story` | Justified, a tie, poetry only, and no prose. |
| `hidden_notes_and_marks_are_not_empty` | `is_empty` for a ghost, †, ⚑, spaces, U+00A0 and `<p><br></p>`. |
| `malayalam_splits_only_between_whole_letters` | A split at every caret stop of the review sheet. Both halves joined give the same code points. |

- [x] **Step 2: Run them.** `cargo test --release --locked markup::`. Expected: the new tests fail.
- [x] **Step 3: Implement.** Extend `any_edit_keeps_text_and_file_in_step` with splits and joins. Expected: all pass.
- [x] **Step 4: Commit** "Split and join chapter text".

### Task 9: Change the chapter list safely

**Files:** Modify `src/chapters.rs`, `src/chapters_tests.rs`, `src/neo.rs`, `src/neo_tests.rs`.

**Interfaces:**
- Consumes: `Book`, `Saved`, `write`, `list`, `new_id`.
- Produces:

```rust
pub enum ListEdit {
    Insert { id: String, after: Option<String>, kind: &'static str, title: String }, // kind as stored, "chapter" for none
    Remove { id: String },
    Move { id: String, after: Option<String> },
    Title { id: String, title: String },
}
pub struct Change { pub files: Vec<(String, String)>, pub edits: Vec<ListEdit> } // files: ID and the whole new html
pub enum Obstacle { Title, Notes, Words, Last }
impl Book {
    pub fn fresh_id(&self) -> String;
    pub fn arrange(&mut self, change: &Change) -> io::Result<Saved>;
    pub fn may_remove(&self, id: &str) -> Result<(), Obstacle>;
    pub fn may_join(&self, id: &str) -> Result<(), Obstacle>;   // this one into the one above
    pub fn changed_elsewhere(&self) -> bool;                    // chapterOrder differs from the last read
    pub fn copyright(&self) -> String;                          // author of the book, else the library, else Anonymous
}
pub const KINDS: [(&str, &str); 11];                            // stored key and label, in NEO's order, in src/neo.rs
```

**Rules:** `arrange` checks the mark, the path and `is_here` once for every file it will touch, before writing anything. A file gains words if it is new to the list or if its new text holds every word of the old one. `book.json` is read again just before the edits are made, and its old bytes become `book.json.bak`. An `after` that no longer exists means the end of the story: after the last chapter, else before an epilogue and the pages at the back (`app/nav.js` 237). `Remove` also takes the ID out of `chapterKinds` and `chapterTitles`, and never removes the last entry. An empty title takes the ID out of `chapterTitles`. A chapter file that this call created is removed again if `book.json` then fails, but only while it holds exactly what was written.

- [x] **Step 1: Write the failing tests.**

| Test | Asserts |
|---|---|
| `a_new_entry_goes_exactly_where_it_was_asked` | All eleven kinds, at the start, between two entries and at the end. The file exists before `book.json` lists it (seen through the watcher). |
| `moving_a_chapter_rewrites_no_chapter` | Bytes and times of every chapter file. Numbers follow, also with `restartNumbering`. |
| `a_title_changes_only_its_own_field` | All other bytes of the parsed list are equal, including `12345678901234567890` and field order. Clearing removes the key. |
| `a_removed_chapter_is_named_and_its_file_stays` | `removedChapters` with an existing entry, 400 entries, and a chapter that returns. |
| `changes_made_elsewhere_stay` | NEO adds, renames and moves chapters between the read and `arrange`. All of it remains. A missing `after`. |
| `old_prologue_and_epilogue_fields_become_kinds` | Moving the first chapter of a NEO 1 book keeps every kind. |
| `an_interrupted_split_or_join_loses_no_words` | Fail at every write of a split, a join, an addition and their undo. On reopening, every word is in a listed chapter. |
| `a_refused_list_changes_nothing` | A read-only `book.json`: same names, bytes and times, and no extra file. |
| `notes_of_every_kind_stop_a_join` | One case for each place where notes live, and an unreadable `stickies.json`. |

- [x] **Step 2: Run them.** `cargo test --release --locked chapters::`. Expected: the new tests fail.
- [x] **Step 3: Implement.** Expected: all pass, then `./check.ps1` passes.
- [x] **Step 4: Commit** "Change the chapter list safely".

### Task 10: One undo history for a book

**Files:** Create `src/history.rs`, `src/history_tests.rs`. Modify `src/editor.rs`, `src/studio.rs` and tests, `check.ps1`.

**Interfaces:**
- Consumes: `Chapter`, `ListEdit`, `Change`.
- Produces:

```rust
pub struct Caret { pub id: String, pub line: usize, pub column: usize }
pub struct Step {
    pub chapters: Vec<(String, Option<Chapter>, Option<Chapter>)>, // before and after. None: not in the book
    pub edits: Vec<ListEdit>, pub back: Vec<ListEdit>,
    pub from: Caret, pub to: Caret,
}
pub struct History { /* done and undone */ }
impl History {
    pub fn add(&mut self, step: Step);           // clears what was undone
    pub fn merge(&mut self, step: Step);         // into the step before: the two Enters of a section break
    pub fn undo(&mut self) -> Option<Step>;      // turned round, ready to apply
    pub fn redo(&mut self) -> Option<Step>;
    pub fn put_back(&mut self, step: Step);      // when it could not be saved
    pub fn clear(&mut self);
}
```

`Editor::take_step(&mut self) -> Option<(Chapter, Cursor)>` hands over what was there before the last edit. Text files keep today's undo inside `Editor`, unchanged.

**Rules:** Each edit that is one undo step today stays one. The history keeps up to 1,000 steps and 8 MB of text, counting only paragraphs that a step does not share with its neighbour. Undoing a step of typing only changes the page, and autosave follows. Undoing a step with list edits first saves the chapter on the page, then calls `arrange`. If that fails, nothing moves and the step stays where it was. Undo and Redo open the step's chapter and place the caret.

- [x] **Step 1: Write the failing tests.** `undo_all_then_redo_all_returns_both_states` (500 seeded edits, splits, joins, moves, additions and titles against a plain `Vec<(String, String)>`, with files, list and page compared at both ends, and the seed printed on failure), `undo_opens_the_chapter_it_changes`, `an_undo_that_cannot_be_saved_changes_nothing`, `a_new_edit_ends_redo`, `changes_elsewhere_clear_the_history`, `the_history_stays_within_its_limits`, `text_files_keep_their_own_undo`.
- [x] **Step 2: Run them.** `cargo test --release --locked history::`. Expected: FAIL.
- [x] **Step 3: Implement.** Add `history` to the 95% rule. Expected: all pass, then `./check.ps1` passes.
- [x] **Step 4: Commit** "Undo typing and structure together".

### Task 11: Enter and Backspace on the page

**Files:** Modify `src/studio.rs`, `src/studio_tests.rs`, `src/main.rs`.

**Interfaces:**
- Consumes: Tasks 8 to 10.
- Produces: `Msg::{EnterReleased, Composing(bool)}`, `App::enter(&mut self)`, `App::backspace_at_start(&mut self) -> bool`.

**Rules:** A press counts in the run only if Enter was released after the press before it. Any other key, click, paste, undo or chapter change ends the run. While the keyboard is composing, and for the Enter that ends a composition, no press counts and no structure changes. `Composing` comes from Iced's input method events: opened with text, changed, committed or closed. A split saves through `arrange` at once and opens the new chapter with the caret at its start. Backspace with nothing selected at the first place of the chapter: an empty chapter is removed and the caret goes to the end of the one above, or to the start of the next if it was first. If the one above is empty, that one goes. Two story chapters join. A page never joins, and nothing happens under Contents. Delete at the end of a chapter does nothing, as in NEO.

- [x] **Step 1: Write the failing tests.** `three_enters_make_a_chapter_and_undo_takes_them_back` (one undo for the split, one for the break with its two Enters), `a_held_enter_only_makes_paragraphs`, `enter_that_confirms_a_word_is_never_counted`, `pages_outside_the_story_only_get_new_lines`, `backspace_at_the_start_joins_without_losing_notes`, `a_titled_or_noted_chapter_is_not_joined_and_says_why`, `an_empty_chapter_goes_and_the_caret_finds_its_place`, `a_split_that_cannot_be_saved_leaves_the_page_as_it_was`.
- [x] **Step 2: Run them.** `cargo test --release --locked studio::`. Expected: the new tests fail.
- [x] **Step 3: Implement.** Expected: all pass.
- [x] **Step 4: Commit** "Start and join chapters while writing".

### Task 12: Add, move and name chapters

**Files:** Modify `src/studio.rs`, `src/shelf.rs`, `src/main.rs` and tests.

**Interfaces:**
- Produces: `Msg::{AddAt(Option<String>), Add(&'static str), AddCancel, Grab(String), Over(String, bool), Drop, DragCancel, MoveUp, MoveDown, RemoveEntry, Title(String), TitleDone}`. `Over` carries whether the pointer is in the lower half of the entry.

**Rules:**

- In the list, the arrow keys go from entry to entry. Tab and Shift+Tab also stop at each +. Enter on a + shows the kinds, the arrow keys choose, Enter adds and Escape cancels. The focus and scrolling follow the new or moved entry.
- A drag starts after the pointer has moved 5 pixels, so a click still opens the chapter. A line shows where the entry will go. Near the top or bottom edge the list scrolls. Escape, or letting go outside the list, cancels.
- The chapter on the page stays on the page when another one moves.
- The title field uses the chosen Indic or English font. Its text is one undo step for each visit. It is saved on Enter, on leaving the field and after the usual pause. If it cannot be saved, the field keeps it with Not saved and Retry, and closing asks before discarding it, because recovery holds chapter text only.
- Every control works by keyboard, and all of it fits at 780 × 480.

- [x] **Step 1: Write the failing tests.** `every_kind_can_be_added_from_the_keyboard`, `a_second_contents_is_unavailable`, `a_new_copyright_page_names_the_author`, `dragging_moves_only_where_the_line_shows`, `a_cancelled_drag_changes_nothing`, `alt_up_and_down_move_and_undo`, `a_title_is_typed_saved_cleared_and_undone`, `an_unsaved_title_is_not_lost_on_closing`, `only_an_empty_entry_can_be_removed_from_the_list`, `a_book_that_cannot_be_written_offers_none_of_this`. Extend `every_screen_draws`.
- [x] **Step 2: Run them.** Expected: the new tests fail.
- [x] **Step 3: Implement.** Expected: all pass, then `./check.ps1` passes.
- [x] **Step 4: Commit** "Add, move and name chapters".

### Task 13: Accept Part 2

- [x] **Step 1: Check with NEO's own code.** Add `--arranged` to `tools/check-neo-copy.js`: files not named as changed are identical, NEO reads every listed chapter exactly as saved, and its names and numbers equal those in NeoFlash. Then let NEO's `book:writeMeta` rename and move chapters, and open the book in NeoFlash.
- [x] **Step 2: Build** 0.8.0 with `cargo build --release --locked`.
- [x] **Step 3: Try the real app** with disposable data: every kind, a real mouse drag, Alt+Up and Alt+Down, titles in both scripts, the three Enters at the end and in the middle of a sentence, joining, refusals, undo across several chapters and a restart, a read-only `book.json`, ending the process during a split, the smallest window, and the 40-chapter book. Record the time for a move and a split.
- [x] **Step 4: Compare hashes** of the synthetic original. Expected: identical.
- [x] **Step 5: Record** evidence, labels, parity rows E01, E05 and E06, and the checkpoint. Name every gap, including a real Malayalam keyboard, which matters most for Enter.
- [x] **Step 6: Commit**, then ask the writer to try it.

## Part 3 · Quiet studio and resume (0.9.0)

**Status** Approved with its six recommended choices on 24 December 2026. Tasks 14 to 18 are built. Tasks 19 to 21 are not.

**Goal:** Reopen where the writer stopped, and keep the controls out of the way while they write, without moving the text.

**Approach:** NeoFlash keeps each place and the two view settings in its own folder. A menu bar drawn by NeoFlash replaces the row of buttons. Anything that opens over the page (a menu, the chapter list) is drawn on top of it, so the text does not move. No new dependency, no HTML.

### Choices for the writer

1. **NeoFlash draws its own menu bar. Recommended.** It can hide while typing without moving the text, works from the keyboard and adds no library. The alternative is the Windows menu bar through a new library. It looks more like other Windows programs, but hiding it would shift the page.
2. **The menus replace the row of buttons. Recommended.** Only "← Bookshelf" stays beside them. This follows the approved walkthrough.
3. **The chapter list starts closed. Recommended.** It opens from the left edge, with F6 or View → Chapters, and Keep open pins it. This is the approved design, but it changes what you see today. The alternative is to start with it pinned.
4. **Every book and text file keeps its own place. Recommended.** Starting NeoFlash opens the most recent one, even if you closed it from the Bookshelf. The alternative is to remember only the last one.
5. **NeoFlash does not write your place into NEO's files. Recommended.** It already reads NEO's saved place the first time you open an imported book. The design says to keep local resume outside shared files.
6. **New labels:** Exit, Cut, Copy, Paste, Select all, Chapters, Minimize, Maximize or restore, Keyboard shortcuts, About NeoFlash, Done, Larger and Smaller. Already approved: File, Edit, Format, View, Window, Help, Typography…, Keep open, Keep chapters open, Page: Paper and Page: Night.

### What the writer will see in Part 3

1. NeoFlash opens the last manuscript at its caret. An unsaved draft still comes first. If the file or book has gone, it offers Locate… and Close, which leaves the Bookshelf.
2. File, Edit, Format, View, Window and Help. A menu lists only commands that work at that moment.
3. Format → Typography… holds the English and Indic fonts and sizes. The font row above the page goes.
4. View → Page: Night gives a charcoal page. It is remembered.
5. Typing hides everything except the save state and word count. Moving the pointer, F6 or Escape brings it back. A failed save stays visible with Retry and Save as….

### Rules for Part 3

- Places and view settings are written only in NeoFlash's own folder, never in a library or beside a text file.
- A damaged or missing places file means the Bookshelf, without an error. Nothing is created to fill a gap.
- While the keyboard is composing a word, Escape, F10 and Alt belong to it.
- Alt menu keys never respond to AltGr (Ctrl+Alt).
- Release size and memory are measured against 0.8.0 (4,827,648 bytes, about 24 MB at start) and reported.
- `./check.ps1` passes, with 95% of lines also required in `session`, `theme` and `menu`.

### Review Focus for Part 3

- **The file was shortened by another program since the last visit:** the caret lands on the nearest whole letter, and nothing is written. Task 14.
- **The saved place is far down a long chapter:** the caret's line is on screen after reopening. Task 15.
- **The writer types Malayalam with composition:** hiding controls starts only when words are committed, and Escape still cancels the word. Task 20.
- **Cut over a footnote:** refused whole, and the clipboard is left as it was. Task 17.
- **A menu or the unpinned list opens while the writer is in the middle of a long page:** the text does not move or scroll. Tasks 17 and 19.

| File | Responsibility |
|---|---|
| Create `src/session.rs`, `src/session_tests.rs` | Places: keep, read, clamp |
| Create `src/theme.rs`, `src/theme_tests.rs` | Paper and Night colours, view settings |
| Create `src/menu.rs`, `src/menu_tests.rs` | The menus, their commands and keys |
| Modify `src/main.rs`, `src/shelf.rs`, `src/studio.rs` and tests | Resume, views, dialogs, list, quiet |
| Modify `check.ps1`, `Cargo.toml`, `Cargo.lock` | Coverage list, version |

Every task follows the same cycle: write the named tests, run `cargo test --release --locked <name>` and see them fail for the stated reason, implement, run again, run `./check.ps1`, commit.

### Task 14: Return to the last place

**Files:** Create `src/session.rs`, `src/session_tests.rs`. Modify `src/main.rs`, `src/shelf.rs`, `src/studio.rs` and tests.

**Produces:**

```rust
pub enum Spot {
    Text { path: PathBuf, line: usize, column: usize },
    Chapter { copy: PathBuf, folder: String, id: String, line: usize, column: usize },
}
pub fn read(dir: &Path) -> Vec<Spot>;                       // newest first; damaged or absent: empty
pub fn keep(dir: &Path, spot: Spot) -> io::Result<()>;      // moves it to the front, at most 100
pub fn nearest(text: &str, line: usize, column: usize) -> (usize, usize); // a whole-letter boundary
impl App { fn remember(&mut self); fn return_to(&mut self, spot: Spot); }
```

The file is `places.nf`, written with `recovery::replace`, with paths escaped by `library::escape`. A place is kept when a book or file is opened, when the chapter changes, at each save checkpoint, on going to the Bookshelf, when the window loses focus and on closing.

- [x] `the_last_place_is_kept_outside_the_library`: after writing in a copy and closing, `places.nf` is in NeoFlash's folder and every file in the copy and original is as the save left it. A damaged `places.nf` gives the Bookshelf.
- [x] `recovery_then_last_place_then_bookshelf`: three starts, with a draft, with only a place, with neither. Each opens the expected screen, chapter, line and column.
- [x] `a_stale_place_moves_to_the_nearest_safe_one`: a line past the end, a column inside `ക്ഷ`, and a removed chapter (which gives the book's own start).
- [x] `a_missing_last_book_is_never_created`: a moved text file and a moved copy each ask with Locate…, and no file or folder appears. A book removed from the Bookshelf is not reopened.
- [x] `each_book_returns_to_its_own_place`: write in two books, restart, open each from the Bookshelf.

**Built** 24 December 2026. 222 tests pass, with 98% of `session.rs` lines covered. Also added: `losing_focus_keeps_the_place`, and `a_chapter_opens_again_at_its_caret`. The places file is read with `read_places`. Five older tests expected the Bookshelf after a restart and now expect the last manuscript. **Not yet checked in the real app.**

### Task 15: Show the caret on return

**Files:** Modify `src/main.rs`, `src/studio.rs` and tests.

- [x] `the_returned_caret_is_on_screen`: a 300-line chapter, place at line 250, laid out at 780 × 480. The caret's line is inside the page's bounds. First find out whether `Content::move_to` already scrolls. If not, send `text_editor::Action::Scroll` once after the first layout.
- [x] Repeat with 36 px Malayalam lines that wrap, and for a text file.

**Built** 24 December 2026. The library scrolls to the caret when a page is first laid out, but fonts are applied later, while drawing. With 16 px English and 36 px Malayalam the caret ended up 59 px below a 200 px page. `Content::move_to` scrolls only when the caret changes, and `Action::Scroll` cannot say how far, so after the second frame of a new page `nudge` moves the caret away and back. Tests: `the_returned_caret_is_on_screen` and `a_new_page_shows_its_caret_once_it_is_drawn` in `src/session_tests.rs`. 224 tests pass.

**Real app** Release build, made-up chapter of 150 paragraphs, 36 px Malayalam, saved place at paragraph 101: it opened with that paragraph and the caret on screen. Closing it wrote the same place back. The second start was not seen, because computer control stopped when the app came to the front.

### Task 16: Paper and Night

**Files:** Create `src/theme.rs`, `src/theme_tests.rs`. Modify `src/main.rs`, `src/studio.rs`, `src/shelf.rs`.

**Produces:** `pub struct Palette { page, desk, bar, list, now, ink, soft, faint, accent, rule, selection: Color }`, `pub fn palette(night: bool) -> Palette`, `pub fn contrast(a: Color, b: Color) -> f32`, `pub struct Prefs { pub night: bool, pub pinned: bool }` with `read(dir)` and `save(dir, prefs)` in `view.cfg`. Night colours come from the walkthrough: page `#262725`, ink `#ece6d9`, soft `#b0aa9c`, accent `#d3ae73`, rule `#4a4a45`, desk `#1b1c1b`. The Bookshelf, already dark, does not change.

- [x] `night_keeps_text_readable_and_still`: in both palettes, ink on page, ink on selection, soft on bar and list, and accent on page are at least 4.5 to 1. The page's bounds are equal in both.
- [x] `the_page_colour_is_remembered`: set Night, restart. A damaged `view.cfg` gives Paper.
- [x] Replace the colour constants in the page, list, title field and question dialogs.

**Built** 24 December 2026. 227 tests pass, with all lines of `theme.rs` covered. Also added `night_colours_the_page_and_leaves_the_bookshelf`. A question over the page takes the page colours, and one over the Bookshelf stays dark. **Nothing on screen switches to Night yet.** Task 17 adds it to the View menu and removes the `allow(dead_code)` on `Msg::Night`.

**Real app** Release build with `view.cfg` set to Night and a made-up chapter: page, chapter list, font controls and status bar were dark and readable. Question dialogs, the title field with focus and the adding list were not looked at.

### Task 17: Menus

**Files:** Create `src/menu.rs`, `src/menu_tests.rs`. Modify `src/main.rs`, `src/shelf.rs`.

**Produces:** `pub enum Menu { File, Edit, Format, View, Window, Help }`, `pub struct Item { label: &'static str, keys: &'static str, msg: Msg, checked: bool }`, `impl App { pub fn items(&self, menu: Menu) -> Vec<Item> }`.

| Menu | Commands |
|---|---|
| File | New (Ctrl+N), Open… (Ctrl+O), Save (Ctrl+S), Save as… (text files, or after a failed save), ← Bookshelf, Exit |
| Edit | Undo, Redo, Cut, Copy, Paste, Select all |
| Format | Bold and Italic (writing in a book), Typography… (Task 18) |
| View | Chapters and Keep chapters open (in a book, Task 19), Page: Paper, Page: Night |
| Window | Minimize, Maximize or restore |
| Help | Keyboard shortcuts, About NeoFlash (version, credit to Hugh Howey and NEO) |

Keys: F10 or Alt+F, E, O, V, W, H opens a menu. Arrows move, Enter runs, Escape returns to the page. F6 goes page, chapter list, menu bar.

- [x] `every_menu_command_works_or_is_absent`: for a new draft, a text file, a writable book and a read-only book, every listed item changes something or produces its task, by click and by keyboard. No item is listed that cannot run.
- [x] `cut_copy_and_paste_follow_the_typing_rules`: paste of markup stays plain text, cut over a footnote is refused and copies nothing, one Undo reverses each.
- [x] `alt_gr_and_composition_never_open_a_menu`.
- [x] `an_open_menu_does_not_move_the_text`.
- [x] Remove the button row. Keep "← Bookshelf". Update the existing tests that press those buttons.

**Built** 24 December 2026. 232 tests pass. Also added `the_menus_work_from_the_keyboard_and_the_pointer`. Until Task 18, Format holds **Hide fonts** or **Fonts** where Typography… will go. Chapters and Keep chapters open wait for Task 19. F6 reaches ← Bookshelf and the menu titles. Three older tests were updated for the removed buttons. `menu.rs` has 92.9% of its lines covered; Task 21 requires 95%.

**Real app** Release build of 4,885,504 bytes (0.8.0 was 4,827,648) with a made-up book: the menu bar showed correctly. Menus could not be opened in it without taking over the screen, so open menus were checked in images drawn off-screen by the app's own renderer. **Opening a menu by mouse and keyboard in the real window, and Minimize and Maximize, have not been tried.**

### Change after Task 18: native menus

On 24 December 2026 the writer used the drawn menu bar, disliked it and asked for native menus. This replaces choice 1 and the drawing and key handling of Task 17.

- Windows draws the menu bar, through `muda` 0.22 (`src/native_menu.rs`). `src/menu.rs` still decides what each menu lists. Every title and command has a mnemonic, and shortcuts are shown beside the commands. NeoFlash still handles the shortcut keys itself.
- The row above the page is gone, with **← Bookshelf**, which is under File. The Bookshelf now has File, Window and Help. A question leaves File › Exit and Window.
- Windows answers F10, Alt and Alt with a letter by itself. The first build also asked Windows to open the menu for Alt with a letter, on a wrong reading of the layer under Iced. The writer found that File then opened again over every dialog, and Enter left the program. The request is gone, with the `windows-sys` dependency. Do not add it back.
- F6 moves between the page, the chapter list and the remaining buttons. It no longer reaches the menus: Alt or F10 does.
- **Task 20** must keep a blank strip of the menu bar's height when it hides the bar, so the text does not move. Not tested.

235 tests pass. `native_menu.rs` needs a window, so no test runs it. The release build is 5,025,792 bytes (0.8.0 was 4,827,648). **Real app** with a made-up book: the menus showed, commands chosen through Windows' menu worked, the lists followed the screen, and Night gave a dark menu bar. Then, with real keys and mouse: the mouse, F10, Alt+F with the arrows to About, and Alt+O then T opened what they should, with no menu left over. Menu commands driven through Windows had not shown the fault: check menus with real keys. After switching Night on or off, the title bar kept its old shade while the window was in the background.

### Task 18: Typography…

**Files:** Modify `src/main.rs`, `src/shelf.rs`, `src/menu.rs` and tests.

A question dialog, `Ask::Typography`, made of buttons so that every choice works from the keyboard: four English fonts, two Indic fonts, Smaller and Larger for each size, and Done. Changes apply at once and are saved as today. Iced's drop-down lists are not used, because they cannot be worked from the keyboard.

- [x] `fonts_change_from_the_format_menu`: the same choices and sizes as 0.8.0, by keyboard alone. Caret, selection, undo and text are unchanged. Escape closes and keeps the change.
- [x] Remove the font row, Fonts and Hide fonts.

**Built** 24 December 2026. 233 tests pass. The dialog opens on the English font in use, marks the fonts in use, and keeps **Smaller** and **Larger** in place at the ends, where they change nothing. **Real app** Not opened there. The dialog was drawn off-screen by the app's own renderer at 780 × 480, in Paper and Night.

### Task 19: A chapter list that stays out of the way

**Files:** Modify `src/main.rs`, `src/studio.rs`, `src/shelf.rs` and tests.

The list shows while pinned, or while opened by the pointer at the left edge, F6 or View → Chapters. It also stays during a drag or while a kind is being chosen. Choosing a chapter, typing, Escape or leaving it closes an unpinned list.

- [x] `the_list_opens_from_the_edge_and_the_keyboard`, with the text's bounds unchanged while unpinned.
- [x] `a_pinned_list_stays_after_a_restart`, with Keep open at the head of the list.
- [x] All Part 2 list tests pass pinned and unpinned: add, drag, Alt+Up and Down, remove. One test, `the_list_is_arranged_the_same_pinned_or_not`, covers these four under both.

Built on 24 December 2026. A list that is not kept open lies over the left margin and the edge of the page, and can cover the first words of a line while it is open. View has **Chapters** (Alt+V, C) and **Keep chapters open** (Alt+V, O). Arrow keys pass over Keep open, and Tab stops on it. 238 tests pass. The release build is 5,035,520 bytes. **Real app** with a made-up book: F6, arrows and Enter, Alt+V then C, Escape, the pointer at the left edge and away again, and Keep chapters open all behaved. Dragging and adding in an unpinned list were tested only by the tests.

### Task 20: Quiet writing

**Files:** Modify `src/main.rs`, `src/studio.rs`, `src/shelf.rs` and tests.

A committed edit on the page or in the title sets quiet. Pointer movement (followed only while quiet), F6, Escape, F10 or any question ends it. Hidden controls leave empty space of the same size.

- [x] `typing_hides_controls_without_moving_the_text`: the page's bounds are identical before and after, pinned and unpinned, Paper and Night, at 780 × 480 and 1050 × 780. Save state and word count are drawn.
- [x] `a_failed_save_stays_in_view_while_quiet`: Not saved, Retry and Save as… are drawn and run.
- [x] `composing_does_not_hide_controls_or_lose_escape`.

Built on 24 December 2026. The writer chose to hide the menu bar too. Alt, F10, F6, Escape, the pointer, a question, another window and the Bookshelf bring the controls back. A blank strip as tall as the bar stands in for it; `src/native_menu.rs` measures the bar through `windows-sys` and hides it with `muda`. Alt brings the bar back before its letter arrives, so Windows still opens the menu by itself: NeoFlash never asks Windows to open one. 242 tests pass; `chapters::tests::cloud_only_and_linked_chapters_are_refused` failed once because Windows did not make its junction, and passed on the next run. The release build is 5,040,640 bytes. **Real app** with a made-up book: typing hid the menu bar, the kept-open list and the bar's other words; the text did not move; the pointer, Alt alone, Alt+F and F10 brought them back. Night hid them too, but its empty list area was lighter than the desk. It now takes the desk colour, which has **not been seen** in the real app. Not tried: a failed save, a real Malayalam keyboard, a maximized window.

### Task 21: Accept and record 0.9.0

- [x] Set version 0.9.0, add `session|theme|menu` to the 95% list in `check.ps1`, run it, then `cargo build --release --locked`.
- [x] Try the real app with disposable data: restart and resume, menus by mouse and keyboard, Typography…, Night, pinned and unpinned list, quiet typing, failed save. Measure size and memory.
- [x] Record results and gaps in the review, then terminology, parity, `README.md` and the checkpoint. The writer tries 0.9.0. Do not release or push without being asked.

Done on 24 December 2026. Results and gaps are in [the N3 Part 3 results](../../design/review.md#n3-part-3-native-results--24-december-2026). The writer approved 0.9.0 on 24 December 2026.

Needs a person: Enter and Escape with a real Malayalam keyboard, a physical mouse at the left edge, 150% scaling and a screen reader.

## Not in N3

Outline, setup and Options (N4). Goals and daily counts (N5). Notes, Darlings, Snapshots, and deleting a chapter that has writing (N6). Changing the kind of an existing entry, and restarting numbers at each part, were not in the approved walkthrough and need a short review. Also not included: new books inside a copy, editing footnotes, drawing poetry, alignment, underline or drop caps, smart quotes, find and replace, scripts, and sending changes back to the original.
