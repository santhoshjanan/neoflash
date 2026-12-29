# Shelves and Completed: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. Commit on `main`, one tested commit for each task. The writer starts each task.

**Status** Written and approved on 29 December 2026. Tasks 75 to 79 are built, as 0.18.0, which the writer approved on 29 December 2026.

**Goal:** The Bookshelf shows one set of shelves, with Works in Progress and Completed, and the writer can move books and arrange shelves.

**Architecture:** A new `src/shelves.rs` holds every rule about shelves as plain functions over the library overviews, a small local file and the JSON of `library.json`. `src/shelf.rs` keeps the screen and the keys and asks `shelves` what to show and write. No new crate and no new Iced feature.

**Tech Stack:** Rust 2024, Iced 0.14, `serde_json`.

**Spec:** [Shelves and Completed](../specs/2026-12-29-neo-shelves-design.md), approved on 29 December 2026. NEO at [d01b351](../../discovery.md): `app/shelf.js` 17–38, 166–188, 265–445 and 1600–1630.

## Global Constraints

- Version **0.18.0**. Sticky notes move to 0.19.0 and EPUB and Word to 0.20.0. Task numbers 66–74 stay as they are.
- Labels, exactly: `Works in Progress`, `Completed`, `New shelf`, `Mark as completed`, `Move to…`, `Return to Works in Progress`, `Rename shelf`, `Move shelf up`, `Move shelf down`, `Delete shelf`.
- The original NEO library is never written. Only a marked working copy or My Library, and NeoFlash's own settings folder.
- `library.json` is read again just before each change, written whole with `own::write`, and keeps every unknown key and its order.
- The `bookshelf` list file keeps its format.
- Every action works by keys. A failed write leaves the book listed exactly once and says why.
- Each Rust change starts with a failing test. Before asking the writer to try: `./check.ps1`, Ubuntu tests and Clippy, `cargo build --release --locked`.

## Review Focus

1. NEO, or another program, changes `library.json` while the Bookshelf is open. A move keeps what it wrote.
2. One book listed on two shelves, as a sync tool can leave it. It shows once, and a move removes both listings.
3. A second window, which cannot change the Bookshelf list. It offers no move and writes nothing.
4. A long or Malayalam shelf name. It wraps, keeps whole letters, and typing it with an input method is not cut short by Enter.
5. A library with no `shelves` list, or a shelf with no `bookIds`. Nothing is lost and a move still works.

---

### Task 75: One combined set, shown

**Files:** Create `src/shelves.rs`, `src/shelves_tests.rs`. Change `src/neo.rs`, `src/own.rs`, `src/shelf.rs`, `src/main.rs`, their tests.

**Interfaces:**
- `neo::Shelf` gains `author: Option<String>` (the shelf's `authorId`) and `bound: bool` (`binding.bound` is true).
- Produces, in `shelves`:
  - `pub const PROGRESS: &str = "Works in Progress"; pub const DONE: &str = "Completed";`
  - `pub enum Item { File(BookId), Book(BookId, String), Gone(BookId) }`
  - `pub struct Combined { pub name: String, pub bound: bool, pub items: Vec<Item> }`
  - `pub struct Kept { pub order: Vec<String>, pub own: Vec<String>, pub files: Vec<(PathBuf, String)> }`
  - `pub fn combine(kept: &Kept, files: &[(BookId, PathBuf)], copies: &[(BookId, Option<neo::Overview>)]) -> Vec<Combined>`
  - `pub fn load(dir: &Path) -> io::Result<Kept>`, `pub fn save(dir: &Path, kept: &Kept) -> io::Result<()>`. The file is `shelves`, as JSON `{"order":[],"own":[],"files":{"<path>":"<shelf>"}}`, replaced with `recovery::replace`.
- `App` gains `kept: shelves::Kept`, and a `Msg::ShelfName(String)` control before each shelf's books.

**Rules**
- Shelves with the same trimmed name are one. A bound shelf is never joined with another.
- Order: names in `kept.order` first, then Works in Progress, Completed, `kept.own`, then library shelves as met. Works in Progress and Completed are always there.
- A shelf is shown if a library has it, it is in `kept.own`, or it is one of the two defaults.
- In a shelf: linked files first, then each library in turn. A book met twice is shown where it was met first.
- New book is the last tile of Works in Progress.

- [x] **Step 1: Failing tests** in `shelves_tests.rs`:
  - `shelves_of_one_name_are_one`: two libraries each with `Works in Progress` and `Completed`, and one linked file, give two shelves. Items are the file, then library one's, then library two's.
  - `defaults_stand_without_any_book`: `combine` of nothing gives `["Works in Progress", "Completed"]`.
  - `a_bound_shelf_stands_alone`: a bound shelf named `Completed` is a second entry with `bound: true`.
  - `a_book_listed_twice_shows_once`.
  - `the_kept_file_places_files_and_orders_shelves`, including a kept name that nothing has and `own` lacks, which is not shown.
  - `a_damaged_kept_file_is_an_error_and_stays` (bytes unchanged).
- [x] **Step 2** `cargo test --locked shelves` fails to build. Implement. It passes.
- [x] **Step 3: Failing tests** on the app and on new books:
  - `the_bookshelf_shows_each_name_once` (in `shelf_tests.rs`): `labels(&app)` holds `Works in Progress` once and `Completed` once, with New book after the books of Works in Progress.
  - `a_new_book_goes_to_works_in_progress` (in `own_tests.rs`): with `Completed` as the first shelf of `library.json`, the new ID is on `Works in Progress`. With no such shelf, one is added.
  - A damaged `shelves` file shows the linked files on Works in Progress and a line on the Bookshelf.
- [x] **Step 4** Implement the view: one `shelf_label` and `rack` for each `Combined`; the shelf's name is a button; a cover names its library in 11 px type when more than one library is open. `own::shelve` looks for the shelf by name. Update the keyboard test that counts controls.
- [x] **Step 5** Run the checks, commit `Show one set of shelves`.

**Built on 29 December 2026** with these rulings. `neo::Shelf` gained only `bound`: nothing reads a shelf's pen name yet, so Task 76 adds `author` if it needs it. `shelves::save` waits for Task 76, the first task that writes the file. The field is `App.shelved`, because `App.kept` is already the remembered place. A new book goes on the Works in Progress of the first pen name, or one that names none, and never on a bound shelf.

### Task 76: Move books

**Files:** Change `src/shelves.rs`, `src/shelf.rs`, `src/main.rs`, `src/menu.rs` (key list), tests.

**Interfaces:**
- Consumes `Item`, `Combined`, `Kept`, `own::read`, `own::write`, `import::is_marked`.
- Produces `pub fn move_in(library: &mut serde_json::Value, folder: &str, to: &str) -> bool` (false when the folder is on no shelf and in no book list).
- `Ask::Actions { item: Item, moving: bool, failed: Option<String> }`; `Msg::Actions(Item)`, `Msg::MoveTo(String)`.

**Rules**
- The target shelf is an unbound shelf of that name with the same `authorId` as the shelf the book leaves. Without one, `{"id":"shelf-…","name":to,"bookIds":[]}` is added, with that `authorId` if there was one.
- A linked file changes only `kept.files`. Moving it to Works in Progress removes its entry.
- Refused, with the reason in the dialog: a library that is not marked or whose list is read-only, a bound shelf, a second window.

- [x] **Step 1: Failing tests**
  - `a_move_keeps_everything_else`: unknown keys, key order and other shelves are unchanged, and the folder is on the target once.
  - `a_move_makes_the_shelf_for_the_same_pen_name`.
  - `a_move_takes_every_listing`; `a_list_without_shelves_can_take_a_move`.
  - App, by keys: Shift+F10 on a book, Enter on `Mark as completed`; the book is on Completed after a restart, and its `book.json` and chapters are byte for byte the same.
  - `what_another_program_wrote_is_kept`: add a shelf to `library.json` after the Bookshelf is drawn, then move.
  - Read-only `library.json`: the dialog says why, and both files are unchanged.
  - A second window offers no action.
- [x] **Step 2** Implement. The Menu key (`Named::ContextMenu`), Shift+F10 and a right-click (`mouse_area::on_right_press`) open the dialog. The caption under a focused book ends with `Shift+F10 for actions`. F10 alone still opens the menu bar: test on Windows with the native bar and on the drawn bar. On Completed the first choice is `Return to Works in Progress`. `Move to…` lists every other unbound shelf, then `New shelf` (added in Task 77).
- [x] **Step 3** Add `("Shift+F10", "Actions for a book or a shelf")` to `menu::KEYS`, with its test.
- [x] **Step 4** Run the checks, commit `Move books between shelves`.

**Built on 29 December 2026** with these rulings.

- A shelf that names no pen name is the first pen name’s, as for a new book.
- A book that another program took off its shelf is not listed again. The dialog says so.
- `Msg::MoveList` opens the list of shelves, which stands in a column.
- Where nothing can be moved, the dialog opens with the reason and only Close.
- Windows also opened its menu bar when the F10 of Shift+F10 was let go, so the next Enter went to the menu. NeoFlash now holds that one request back, using two more `windows-sys` features and no new crate. Shift+F10 on the page no longer opens the menu bar either.
- Buttons and dialog lines with Malayalam words now use Rachana. The default font parted the letters of a shelf name.

### Task 77: Make, rename, reorder and delete shelves

**Files:** Change `src/shelves.rs`, `src/shelf.rs`, `src/main.rs`, tests.

**Interfaces:**
- Produces `pub fn rename_in(library: &mut Value, from: &str, to: &str) -> bool`, `pub fn delete_in(library: &mut Value, name: &str) -> bool`, `pub fn check_name(all: &[Combined], name: &str) -> Result<String, &'static str>` (trimmed; errors `A shelf needs a name` and `There is already a shelf with that name`).
- `Ask::ShelfName { from: Option<String>, typed: String, then: Option<Item>, failed: Option<String> }`, `Ask::ShelfActions(String)`, `Ask::DeleteShelf(String)`.

**Rules**
- New shelf goes to `kept.own` and `kept.order`. No library is written until a book moves there.
- Rename and delete write each library that has the name, one by one. After a failure the dialog names the libraries not changed, and doing it again finishes the work.
- Delete moves each library's books to its Works in Progress, and linked files too. Works in Progress, Completed and bound shelves cannot be renamed or deleted.

- [x] **Step 1: Failing tests**
  - `a_name_in_use_or_empty_is_refused`.
  - `rename_changes_every_library`; with the second read-only, the first changes, the message names the second, and a second try completes.
  - `delete_sends_books_to_works_in_progress`; files and folders on disk are unchanged.
  - `shelf_order_survives_a_restart`.
  - App, by keys: New shelf in the header, type a Malayalam name, Enter; Enter while the input method is composing does not close the box.
  - `Move to…`, then `New shelf`, makes the shelf and moves the book.
- [x] **Step 2** Implement. Add `New shelf` to the header. Enter or Shift+F10 on a shelf name opens `ShelfActions`. Delete asks: `Delete the shelf “{name}”?` with `Its books go to Works in Progress. Nothing is removed from disk.`
- [x] **Step 3** Run the checks, commit `Arrange the shelves`.

**Built on 29 December 2026** with these rulings.

- `ShelfActions` and `DeleteShelf` also carry why something failed. `New shelf` joins the `Move to…` list here.
- A rename that does not reach every library is remembered in the shelves file (`renaming`), so the same rename may be done again, also after a restart. Both names show side by side until then.
- A library whose folder is away, or whose list cannot be read, shows no shelves and is left out of a rename or delete. Its old shelf shows again when it returns.
- A second window offers no shelf action. An unreadable shelves file stops every shelf change and is left as it is.

### Task 78: Drag books and shelves

**Files:** Change `src/shelf.rs`, `src/main.rs`, tests.

**Interfaces:**
- Consumes the move and order rules above.
- `Msg::ShelfDrag(Dragged)`, `Msg::ShelfOver(String)`, `Msg::ShelfDrop`, with `enum Dragged { Book(Item), Shelf(String) }`.

- [x] **Step 1: Failing tests** by messages: a book dropped on another shelf moves; dropped on its own shelf, on a bound shelf or outside, nothing is written; a press without movement still opens the book; a shelf dropped on another takes its place; Escape ends a drag.
- [x] **Step 2** Implement with `mouse_area` on covers, names and shelves, as the chapter list's drag does (`Msg::Drag`, `Msg::Drop`). Mark the shelf under the pointer with the focus colour.
- [x] **Step 3** Run the checks, commit `Drag books between shelves`.

**Built on 29 December 2026** with these rulings.

- A cover's button takes the press, so `mouse_area` cannot start the drag. `Msg::ShelfPoint(Dragged, bool)` says what is under the pointer, in place of `ShelfDrag`, and the press, movement and release are the chapter list's `Msg::Pressed`, `Msg::Drag` and `Msg::Drop`.
- `ShelfOver` carries the shelf's place, not its name, since a bound shelf may share one.
- The code is in `src/shelf_drag.rs`.
- The Bookshelf does not scroll by itself at its edges during a drag.

### Task 79: Accept and record 0.18.0

- [x] Extend `tools/check-neo-copy.js` with `--shelves <library> <new folder>`: NEO's own code reads the changed `library.json`, lists each shelf with its books, and every book folder is on exactly one. Prove it fails for a book listed twice.
- [x] Set the version to 0.18.0. Run `./check.ps1`, the Ubuntu tests and Clippy, and rebuild.
- [x] By keys in the built program, with made-up English and Malayalam libraries: complete a book below its goal, edit it there, return it and restart; an existing Completed shelf; two books with one title; a missing linked file; a library for Reading only; new, rename, reorder and delete a shelf; 780 by 480 and 150 % scaling. A drag needs the real mouse: ask first.
- [x] Record results, size and memory in [review](../../design/review.md). Update parity (L01, L02), terminology, README, the keyboard list, the [review register](../../review-register.md) (R24) and the [handoff notes](../README.md). Commit. Ask the writer to try it.

**Built on 29 December 2026** with these rulings.

- `--shelves` also refuses a shelf without an id, a name or a book list, and two shelves with one id, since NEO's window code would fail on them.
- Ubuntu's "Recovery is busy" failures were found and fixed here: a program being started holds a copy of the lock file for a moment. Recovery now unlocks when it is closed.
- 150% scaling was not checked: it needs the writer's display setting changed. A drag was tried with the mouse in Task 78.
