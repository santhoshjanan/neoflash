# N5 · Goals, Today, Sprints and the Chart: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. Commit on `main`, one tested commit for each task.

**Status** Written on 24 December 2026. Approved by the writer on the same day, with its five recommended choices and the new labels.

**Goal:** A writer sees how much they wrote today, sets a daily goal and a book goal, runs a sprint, and looks back over 30 days.

**Architecture:** `src/progress.rs` holds the rules as plain functions of numbers, and `src/clock.rs` reads the local date and hour. The studio tells them about each change to the story, and the undo history remembers what each step earned. Figures are kept in `book.json` and `library.json` under NEO's own keys. `src/goals.rs` holds the window.

**Tech Stack:** Rust 2024, Iced 0.14, `serde_json`. No new crate is compiled. The local time comes from `windows-sys` (feature `Win32_System_SystemInformation`) and, on Linux and macOS, `libc`, which is already in `Cargo.lock`.

**Spec:** [G1–G8](../specs/2026-12-23-neoflash-design.md#goals--v06), the approved [T5 design](../../design/review.md#t5-approved-design--23-december-2026) and [T5 choices](../../design/walkthrough.md#choices-made-while-building-t5), and [NEO at d01b351](../../discovery.md): `app/saving.js` lines 64–275, `app/core.js` lines 602–655, `app/spellcheck.js` from line 723, `scripts/daily-words.test.js`.

## Two builds

| Build | Version | Adds |
|---|---|---|
| 1. Today and goals | 0.12.0 | NEO's word count, today's words, the Today counter, daily and book goals |
| 2. Sprints and history | 0.13.0 | The 30-day charts and table, sprints, counting characters, goal bars on the Bookshelf |

A version number here marks a build. Neither is released until the writer asks.

## Choices for the writer (all approved as recommended)

1. **Count words as NEO does. Recommended.** A word is anything between spaces that has a letter or digit, so "well-known" is one word. NeoFlash counts it as two today. Totals of existing books will change a little, once. The alternative keeps our count, and then the two programs disagree about the same book.
2. **One daily goal and one day end for all books. Recommended.** They are kept in NeoFlash's own library and apply to imported books too. A daily goal already set inside an imported library is left there and not used. The alternative gives each library its own, as separate NEO libraries have.
3. **Books only. Recommended.** Text files have nowhere to keep goals or days, so they show only their word count, as now. In a text file, Goals… shows Daily goal and Day ends at.
4. **Words recovered after a crash count for the day you get them back. Recommended.** They are your own words and were not counted yet. The alternative leaves them out of today.
5. **Goal bars on the Bookshelf come in Build 2. Recommended.** T5 left them for later, and the delivery row for N5 asks for them. A book with a goal shows a thin bar on its cover.

New labels, approved: **Goals…**, **Earlier** and **Later** (for Day ends at), and "midnight", "3 am", "noon", "3 pm" as NEO writes them. All others were approved with T5.

## Global Constraints

- Never write an original NEO library. Only marked copies and NeoFlash's own library are written.
- Keep NEO's keys and shapes: `dailyCounts` is `{"2026-12-24": {"start": 100, "end": 139}}`; `wordGoal` and `wordCount` are numbers in `book.json`; `dailyGoal`, `dayEndsAt` (0–23) and `countUnit` (`words` or `chars`) are in `library.json`. Unknown keys and past days are written back unchanged.
- Credit for a day is `max(0, end − start)`. A corrupt entry counts as none and is left as it is until that day is written again.
- Large pastes are 100 words or 400 characters.
- Opening, reading or looking at Goals writes nothing to a book.
- A tally that cannot be written never stops a chapter from being saved. It goes with the next save.
- Every action has a keyboard route, on Windows and on Linux. Nothing is an HTML page.
- Program size and memory are compared with 5,235,200 bytes and about 26 MB, and reported.
- Add `progress`, `clock` and `goals` to the 95% list in `check.ps1` when each file is made.

## Review Focus

1. Words that only come back (undo, redo, cut and paste, moving, splitting or joining chapters) must never raise today above what it was.
2. A session that runs past the day's end must leave yesterday's number alone, also when yesterday's typing is undone today.
3. Another program may change the book meanwhile. Its words change the total, not today.
4. A failed save of the tally or a goal must keep the words, the chapter and what was typed in the window.
5. Typing in a long chapter must stay as quick as it is now.

## Build 1 · Today and goals (0.12.0)

### Task 34: Count as NEO does

**Files** Create `src/progress.rs`, `src/progress_tests.rs`. Use it in `src/chapters.rs`, `src/editor.rs` and `src/markup.rs` in place of `unicode_words().count()`.

**Produces** `pub enum Unit { Words, Characters }` and `pub fn count(text: &str, unit: Unit) -> usize`.

**Rules** Words are `split_whitespace` pieces that hold a letter or a digit. NEO splits Thai, Lao, Khmer, Burmese and similar scripts with a dictionary; keep `unicode_words` for a text with those, and record that it is not the same. Characters are Unicode scalars without whitespace, combining marks, U+200B–U+200D, U+2060, U+FEFF and U+00AD. Combining marks need general category M: check what `unicode-segmentation`, `unicode-script` or cosmic-text already bring before adding a table.

- [x] Failing tests: `words_are_counted_as_neo_counts_them` ("well-known" 1, "« oui »" 1, "end — start" 2, "ക്ഷ ജ്ഞ" 2, "" 0), `characters_leave_out_marks_and_spaces` (മലയാളം is 4, an emoji is 1, "é" as two scalars is 1), `a_paragraph_end_parts_two_words`.
- [x] Implement. Fix older tests only where the new rule explains the number. Run `./check.ps1`, commit.

Built on 24 December 2026. The expected numbers come from running NEO's own `wordsOf` and `countChars`. Four of six tests failed first; the other two guard what must stay. No older test had to change. 330 tests pass on Windows and 323 in Ubuntu, with Clippy clean on both. `neoflash.exe` is 5,232,128 bytes, 3,072 fewer than before. No crate in the Windows build knows combining marks, so `tools/make-marks.js` writes them to `src/marks.rs` (Unicode 17.0). Characters are counted correctly but not offered yet: `Unit::Characters` waits for Task 43. Thai, Lao, Burmese and Khmer keep the earlier rule, so their totals still differ from NEO's.

### Task 35: The writing day

**Files** Create `src/clock.rs`, `src/clock_tests.rs`. Add the dependencies in `Cargo.toml`. Move `date` from `src/own.rs`.

**Produces** `pub struct Now { pub day: i64, pub hour: u8 }`, with days counted from 1970-01-01 in local time; `pub fn now() -> Now`; `pub fn writing_day(now: Now, ends: u8) -> i64`; `pub fn name(day: i64) -> String`; `pub fn day(name: &str) -> Option<i64>`.

**Rules** An hour before `ends` belongs to the day before. Work on day numbers, never on seconds, so daylight saving cannot skip or repeat a day. `App` gets a `clock: fn() -> Now` field, so tests give their own time.

- [x] Failing tests: `a_day_ends_at_the_chosen_hour` (ends 3: 02:59 is the day before, 03:00 is the day), `the_year_turns` (1 January at 01:00 with ends 3 is 31 December), `names_go_both_ways`, `a_wrong_name_is_no_day` ("2026-02-30", "x").
- [x] Implement, run `./check.ps1`, run the tests in Ubuntu, commit.

Built on 24 December 2026. Five tests failed first, then 335 pass on Windows and 328 in Ubuntu. The clock is read from the system on both. `libc` is now named in `Cargo.toml` for Linux and macOS; it was already compiled there, so nothing new is downloaded. The `clock` field of `App` comes with Task 37, which is the first to need it. macOS uses the same code as Linux but has not been tried.

### Task 36: What a day earns

**Files** `src/progress.rs` and its tests. Numbers only.

**Produces**

```rust
pub struct Day { pub start: i64, pub end: i64 }
pub enum Change {
    Typed,
    Pasted(usize),   // the paste's own count
    Returned(i64),   // credit that an undo, redo or matching paste gives back
    Elsewhere,       // from disk, another program or a move
}
// The day after the story went from `before` to `after`, and the credit gained or lost.
pub fn turn(day: Option<Day>, before: usize, after: usize, change: Change, unit: Unit) -> (Day, i64);
```

**Rules** Credit never goes below zero, and the returned number is what really changed after that floor. A missing day starts at `before`. If `day.end` is not `before`, the start moves first, without credit. `Pasted(n)` below the limit is `Typed`; at or above it, credit stays.

- [x] Failing tests: `typing_after_a_cut_counts_in_full` (100, +5, −9, +2 gives 2 today and 98), `a_large_paste_earns_nothing` (99 earns 99, 100 earns 0; characters 399 and 400), `what_returns_gives_back_only_what_it_took`, `words_from_elsewhere_move_the_start`, `a_corrupt_day_counts_as_none`.
- [x] Implement, run `./check.ps1`, commit.

Built on 24 December 2026. `typing_after_a_cut_counts_in_full` first passed against the stub, so it was made to type once more and then seen failing. 340 tests pass on Windows and 333 in Ubuntu. `Day` also reads and writes NEO's own form.

### Task 37: Today, in the studio

**Files** `src/progress.rs`, `src/history.rs`, `src/studio.rs`, `src/arrange.rs`, `src/main.rs`, `src/menu.rs` and tests.

**Consumes** `turn`, `writing_day`, `count`. **Produces** `App::today(&self) -> usize` and `history::Step.credit: Vec<(i64, i64)>`, a writing day and what the step earned on it.

**Rules**

- Compare `App::words()` before and after each finished change, once for each change. A split, join or move changes nothing in the total, so it earns nothing.
- Undo and redo use `Returned` with the step's credit for the current writing day only. Credit earned on another day stays there. Merged steps add up their credit by day.
- Cut remembers the text (letters and digits, lower case), the book, the day and the credit it lost. A paste of the same text in the same book on the same day gives that back, once.
- Opening a book, "Both versions kept" and a chapter changed by another program use `Elsewhere`. A recovered draft uses `Typed` (choice 4).

- [x] Failing tests: `undo_and_redo_return_today_to_what_it_was`, `cutting_old_words_and_undoing_earns_nothing`, `a_moved_passage_earns_nothing`, `the_same_words_pasted_twice_count_once_as_new`, `splitting_and_joining_leave_today_alone`, `undo_after_the_day_ends_leaves_yesterday_alone`, `another_programs_words_are_not_mine`, `a_recovered_draft_counts_today`.
- [x] Implement, run `./check.ps1`, commit.

Built on 24 December 2026, in `src/today.rs`, which is not in the plan's file list. The first eleven tests failed first. 353 tests pass on Windows and 346 in Ubuntu. Three things are decided more exactly than above:

- An arranging step (split, join, move, add, remove) earns nothing, even when a split in the middle of a word changes the count by one. A step that is typed keeps what it earned, by writing day.
- Ctrl+X now goes through the same command as Edit → Cut, on any keyboard layout, so a cut is told apart from Delete. A test found that Ctrl with a letter took another path at first.
- Undo forgets the last cut, because its words may be on the page again. Pasting them then counts as typing.

Nothing shows the number yet (Task 39), and it is forgotten when the book closes (Task 38).

### Task 38: Keep the days

**Files** `src/chapters.rs`, `src/studio.rs` and tests.

**Produces** `Book::keep_day(&mut self, day: &str, tally: Day, total: usize) -> io::Result<()>` and `Book::days(&self) -> BTreeMap<i64, Day>`.

**Rules** After a chapter is saved, read `book.json` again, change only that day and `wordCount`, and write it the way `write_list` does. If the file now holds a larger credit for that day, keep the larger one; never add the two. Nothing is written when nothing changed.

- [x] Failing tests: `a_day_survives_a_restart`, `only_that_day_and_the_count_change` (compare every other key), `the_larger_tally_wins`, `a_failed_tally_keeps_the_chapter_saved_and_is_tried_again`, `reading_a_book_writes_nothing`.
- [x] Implement, run `./check.ps1`, read a book with NEO's own code (`tools/check-neo-copy.js`), commit.

Built on 24 December 2026. Six new tests failed first. 360 tests pass on Windows and 353 in Ubuntu. `keep_day` returns the day as it is kept, so that a larger number from another program shows at once. It tells its own earlier numbers from another program's, because a writer who cuts must be able to go down again. Days are also written on leaving the book, if an earlier try failed. A failed try is not announced, since the chapter itself is saved.

Saving a chapter now also changes `book.json` and `book.json.bak`. `tools/check-neo-copy.js --changed` accepts that only for `dailyCounts` and `wordCount`; it was seen refusing a changed goal and a changed order.

### Task 39: The Today counter and Goals

**Files** Create `src/goals.rs`, `src/goals_tests.rs`. Extend `src/menu.rs` (File → Goals…, `Ctrl+,`, and the shortcut list), `src/main.rs`, `src/shelf.rs`, `src/front.rs` (`field`).

**Produces** `Ask::Goals { … }`, `Msg::Goals`, and `pub fn target(text: &str) -> Result<u64, ()>`.

**Rules**

- The counter reads "39 today", or "39 / 500 today" with a daily goal. It hides while typing. It is a control that F6 reaches.
- With a book: "{title} — progress", total, today and percent of book goal ("—" without one, at most 100%), Daily goal, Book goal, Day ends at, Done. Without one: only Daily goal, Day ends at, Done.
- A target is a whole number; commas are accepted; blank or 0 is no goal. Anything else shows "Enter a whole number, or leave it blank." beside the field, and the last valid goal stays.
- Valid changes are saved at once. Done, Escape and a click outside keep them. A failed save shows "Goals not saved" with Retry, and the message stays in the studio until a Retry works.
- Tab and Shift+Tab go round. Earlier and Later change Day ends at. Past days are never rewritten.

- [x] Failing tests: `goals_open_from_the_menu_the_key_and_the_counter`, `without_a_book_only_the_daily_goal_shows`, `a_wrong_target_is_said_and_not_kept` (−5, 1.5, "abc", then "80,000"), `percent_stops_at_a_hundred`, `changing_the_day_end_rewrites_no_day`, `a_goal_that_cannot_be_saved_offers_retry`, `the_counter_hides_while_typing_without_moving_the_text`.
- [x] Implement, run `./check.ps1`, commit.

Built on 24 December 2026. Fifteen tests; ten of the first twelve failed first, and the other two only guard against writing. 375 tests pass on Windows and 368 in Ubuntu. Tried by keys in the running Windows app with a disposable home: the message beside a wrong goal, both goals, the day's end, the counter hiding while typing, F6, and a restart. The `Ctrl+,` key and a failed save are covered by tests only.

`target` returns an `Option`, since the only error is "not a goal". Goals takes up to eight digits. The counter takes the accent colour once the daily goal is reached. Only a setting the writer changed is written. A failed save also shows on the Bookshelf with Retry, and is tried again on leaving or changing the book. A goal typed wrongly and closed says "Daily goal stays 250." or "Book goal is still off." in the footer.

### Task 40: Accept and record 0.12.0

- [x] Set the version. Run `./check.ps1`, and the tests and Clippy in Ubuntu.
- [x] By keys, with a disposable home: write, undo, cut and paste, set both goals, restart, and read the library with NEO's own code.
- [x] Time typing in a chapter of 20,000 words against the build before. Record size and memory.
- [x] Record the results in [review](../../design/review.md), and update parity, README and the [handoff notes](../README.md). Commit. Ask the writer to try it.

Built on 24 December 2026. 375 tests pass on Windows and 368 in Ubuntu, and Clippy reports nothing on either. Results are in [review](../../design/review.md#n5-build-1-native-results--24-december-2026). The writer has not tried it. Tasks 41–45 have cases but no steps yet; write the steps once the writer accepts this build.

## Build 2 · Sprints and history (0.13.0)

Steps are written when Build 1 is accepted. The cases and first failing tests are these.

| Task | Cases | First failing tests |
|---|---|---|
| 41 · Charts and table | G2. Two charts over the same 30 writing days: Each day as bars, and the total as a line, each with its own scale, and dashed lines for goals. Arrow keys move by day, and a line of text says the date, words and total. Show as a table. Missing days are zero and carry the total. | `thirty_days_end_today`, `the_first_day_of_39_words`, `an_empty_history_stays_flat`, `arrows_move_by_day_and_say_it` |
| 42 · Sprint | G7. Target 500, at least 50. "12 / 500 sprint" stays visible while typing. Ends by hand with amount and minutes, once at the target, or on leaving the book, and says so. Uses the same rules as today, with its own floor at zero. | `a_sprint_of_49_is_refused`, `a_large_paste_does_not_finish_a_sprint`, `a_sprint_finishes_once`, `leaving_the_book_ends_the_sprint_and_says_so` |
| 43 · Words or characters | G8. Count in Options. Asks first when there is a goal, past days or a sprint. Recounts today. Days in the other unit show in the table, not in the chart. NEO does not store a day's unit, so decide where NeoFlash keeps it before building. | `changing_count_asks_first`, `cancel_keeps_words`, `today_is_recounted_without_credit` |
| 44 · Goal bars | G3, L01. A thin bar on a cover with a goal, full at 100%. | `a_cover_shows_its_goal`, `a_book_without_a_goal_has_no_bar` |
| 45 · Accept and record 0.13.0 | As Task 40 | |

## Not in N5

Restoring Darlings and snapshots (N6; they will use `Returned` and `Elsewhere`), counts merged from two devices beyond Task 38, page counts, statistics by chapter, and cover art. The writer's Goals image is not in the repository, so the comparison with it stays open.

Needs a person: a real Malayalam keyboard while the counter updates, a real clipboard from another program, a daylight saving change on a running computer, 150% scaling and a screen reader.
