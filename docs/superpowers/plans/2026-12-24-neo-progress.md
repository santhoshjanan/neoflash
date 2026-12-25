# N5 · Goals, Today, Sprints and the Chart: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. Commit on `main`, one tested commit for each task.

**Status** Written on 24 December 2026. Approved by the writer on the same day, with its five recommended choices and the new labels. Build 1 (Tasks 34–40) is built and approved. The steps of [Build 2](#build-2--sprints-and-history-0130) are approved too, and Tasks 41–45 are built as 0.13.0, which the writer has not yet tried.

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

Built on 24 December 2026. 375 tests pass on Windows and 368 in Ubuntu, and Clippy reports nothing on either. Results are in [review](../../design/review.md#n5-build-1-native-results--24-december-2026). The writer approved it on the same day.

## Build 2 · Sprints and history (0.13.0)

**Status** Written on 24 December 2026, after the writer approved 0.12.0. The writer approved it on the same day, with its five recommended choices and the new labels.

Behavior is approved already in [G2, G3, G7 and G8](../specs/2026-12-23-neoflash-design.md#goals--v06) and [T5](../../design/review.md#t5-approved-design--23-december-2026). The mockup is `docs/design/goals.js`, and `changeCount` in `docs/design/options.js`. NEO's rules are at d01b351: `app/spellcheck.js` lines 726–774 and 950–962, `app/saving.js` lines 138–266, `app/core.js` lines 602–655 and 749–765, `app/shelf.js` lines 1213–1221.

### Choices for the writer in Build 2 (all approved as recommended)

1. **Goals opens on the chart. Recommended.** The arrow keys then move by day at once. Tab goes to the table button, then to Daily goal, so setting a goal takes two Tabs more than in 0.12.0. On the Bookshelf, with no book, it still opens on Daily goal. The alternative keeps the start on Daily goal, and in a small window the chart is then scrolled out of view.
2. **The total is a line in steps, one step for each day. Recommended.** The chart is built from the plain boxes that Iced already draws. A sloping line, as in the mockup, needs a drawing library (`lyon_path`), which has to be downloaded and makes the program larger.
3. **Changing Count turns today into the other unit in proportion. Recommended.** With 10 of 40 words written today, and 200 characters in the story, today becomes 50 characters. It is exact when the whole story was written today, and close otherwise. The alternative counts both units at every key and keeps both in the book.
4. **A day's unit is noted on that day, in the book. Recommended.** NEO does not record it. NeoFlash adds `"unit": "chars"` or `"unit": "words"` to a day only where it differs from the library's own unit, so a writer who counts words sees no change in the file. NEO ignores the note and keeps it on past days. The alternative is a separate file, which is lost when the book is moved.
5. **Count is one setting for everything, kept in NeoFlash's own library. Recommended.** It also applies to imported books and text files, as the daily goal does. The setting inside an imported library is left alone, and is used only to read that library's older days. The alternative gives each library its own.

New labels: **Written over the last 30 days** (names the chart), **Hide the table**, "Sprint finished: 500 words in 22 min.", "Sprint ended: 12 words in 4 min.", "in less than a minute", and "Your sprint in {title} ended: 12 words in 4 min.". Already approved: Each day, Total, Show as a table, Written, "Choose a target of at least 50.", "Count characters instead?", "Count words instead?". The others below are the walkthrough's own words.

### Constraints added for Build 2

- No new crate. Compare size with 5,302,784 bytes, and memory with 26 MB.
- Looking at the chart or the table writes nothing. Opening a book writes nothing, also when its days are in the other unit.
- A sprint is never written to a file.
- Every new control has a keyboard route, on Windows and on Linux. In a window of 780 × 480 the focused control scrolls into view.
- Add `chart` and `sprint` to the 95% list in `check.ps1`.

### Review focus for Build 2

1. Undoing a step from before the sprint and doing it again must not earn sprint words.
2. Midnight during a sprint: today starts again from none, and the sprint goes on.
3. Undo after Count has changed must not add old-unit numbers to today.
4. An imported book with no days, or with days only from months ago, must not show its whole length as written today.
5. A goal smaller than the story, and a story of no words, must not break either scale.

### Task 41: The charts and the table

**Files** Create `src/chart.rs`, `src/chart_tests.rs`. Extend `src/goals.rs`, `src/shelf.rs` (`Ask::Goals`, `key`, the scroll area of a question, `Reveal`), `src/main.rs` (`Msg`).

**Consumes** `progress::Day { start, end }` and `credit()`, `clock::date(day)`, `Tally.days`, `goals::figure`.

**Produces**

- `pub struct Row { pub day: i64, pub wrote: u64, pub total: u64 }`
- `pub fn history(days: &BTreeMap<i64, Day>, today: i64, total: usize) -> Vec<Row>`: always 30, oldest first
- `pub fn top(most: u64) -> u64` (the top of a scale) and `pub fn short(number: u64) -> String`
- `pub fn name(day: i64, today: i64) -> String` and `pub fn sentence(row: &Row, today: i64) -> String`
- `Ask::Goals` gains `day: usize` (0–29, starts at 29) and `table: bool`. New `Msg::ChartDay(usize)` and `Msg::GoalTable`.

**Rules**

- The last row is today, and its total is the story's count now. A day without an entry has 0 written and carries the total before it. Before the first entry inside the 30 days the total is that entry's `start`. With no entry inside them, every row has the story's count now.
- `top` is the first of 1, 2, 2.5, 5 or 10 times a power of ten that is not below the number, and at least 10. The scale of Each day covers the daily goal, and that of Total covers the book goal.
- `short`: 9999 is "9,999", 12500 is "12.5K", 1200000 is "1.2M".
- Each chart has its title, 0 and its top value at the left, and a dashed line named "Goal 500" when there is a goal. A day with any words has a bar at least 2 high. Below both: the first day's name and Today. The chosen day is marked in both charts.
- Below the charts one line: "39 words · 1,240 total · Thu, Dec 24, today".
- The focus order is the chart, Show as a table, Daily goal, Book goal, Earlier, Later, Retry if shown, Done. On the chart, Left and Down go back a day, Right and Up go forward, Home and End go to either end, and Enter returns to today. They stop at the ends. Pointing at a day also chooses it, and leaving the chart returns to today.
- Show as a table opens rows of Day, Written and Total below the chart, today first, with the goals above them. With the focus on its button, Up and Down choose a day and scroll its row into view.
- With no book there is no chart and no table button.

- [x] Failing tests in `chart_tests.rs`:
  - `thirty_days_end_today`: for day 20,000, 30 rows from 19,971 to 20,000. `name` gives "Sep 5" for the first and "Today" for the last.
  - `the_first_day_of_39_words`: one entry `{start: 0, end: 39}` today gives 29 rows of (0, 0), then (39, 39). `top(39)` is 50.
  - `an_empty_history_stays_flat`: no entries and a story of 95,383 words gives 30 rows of (0, 95,383). A story of 0 gives (0, 0), and `top(0)` is 10.
  - `a_missing_day_carries_the_total`: 100–140 three days ago and 140–150 yesterday give (40, 140), (0, 140), (10, 150), and (0, 150) for today.
  - `an_old_entry_outside_the_month_is_not_todays_writing`: an entry 90 days ago of 0–500, and a story of 500, gives 30 rows of (0, 500).
  - `scales_and_short_numbers_are_round`: `top` of 330, 500, 5,001 and 80,000 is 500, 500, 10,000 and 100,000, and the `short` values above.
  - `a_day_is_said_in_words`: `sentence` for 1 word, 39 words and today.
- [x] Failing tests in `goals_tests.rs`:
  - `arrows_move_by_day_and_say_it`: Left from today shows yesterday's sentence, Home the first day's, and Left again stays there. Enter returns to today.
  - `goals_opens_on_the_chart_and_tab_reaches_every_control`: the order above, and `goal-daily` has the keyboard after two Tabs.
  - `the_table_has_thirty_rows_with_today_first`, then Hide the table.
  - `the_focused_control_is_in_view_in_a_small_window`: at 780 × 480, for every control.
  - `looking_at_the_chart_writes_nothing`: also with the table open.
- [x] Watch them fail. Build the figures first, then the view. Draw with `row`, `column`, `stack` and `container` only. Each day is one column wide, so a `mouse_area` on the column gives the pointer.
- [x] Look at it by keys on Windows at 1050 × 780 and 780 × 480, in Paper and in Night. Bars, the total and the goal lines must be told apart without colour.
- [x] Run `./check.ps1` and the Ubuntu tests, tick, update the handoff notes, commit.

**Result, 2026-12-24.** Windows passes 390 tests and Ubuntu 383, with Clippy clean on both. Line coverage is 92.97%, and 95.40% in `chart.rs`. The Windows program is 5,337,600 bytes, 34,816 more than 0.12.0. No library was added.

- Tried by posted keys on Windows with 30 days of made-up writing, at 1050 × 760 to 780 and at 780 × 480, in Paper and in Night: arrows by day, the table and its rows, and Tab through the controls. The pointer was tested in code only. The Goals window was not looked at on Ubuntu.
- The scroll test uses 780 × 460, which is less room than 780 × 480.
- A day in the future, from a clock that was wrong, is not shown.
- Opening or closing the table goes back to today.
- With a chart, the window is up to 640 high, or 668 with the table or a failed save. The rest scrolls, and Done stays in view.
- If the window is made smaller while a table row is chosen, that row can be out of view until the next key.

### Task 42: Sprints

**Files** Create `src/sprint.rs`, `src/sprint_tests.rs`. Extend `src/progress.rs`, `src/today.rs`, `src/history.rs`, `src/goals.rs`, `src/main.rs` and `src/shelf.rs`.

**Produces**

- `pub struct Sprint { pub id: u32, pub target: u64, pub written: i64, pub started: Instant }`, kept in `Tally.sprint: Option<Sprint>`
- `pub fn earned(before: usize, after: usize, change: Change, unit: Unit) -> i64` in `progress.rs`, taken out of `turn`, which uses it
- `Change::Returned { day: i64, sprint: i64 }` in place of `Returned(i64)`
- `Step.sprint: Option<(u32, i64)>`: the sprint and what the step earned in it. `turned` negates it, and `merge` adds it up when the sprint is the same.
- `App.instant: fn() -> Instant`, so that tests set the time, and `App.said: Option<String>` for the quiet messages
- `Msg::SprintStart`, `Msg::SprintEnd` and `Msg::Unsaid`

**Rules**

- With a book, a row below Day ends at has a field with 500 in it and **Start sprint**. Both come after Later in the focus order. Enter in the field starts it. The target takes the same entries as `goals::target`, and below 50 it says "Choose a target of at least 50." and stays open. Starting closes the window.
- While it runs, the row says "12 / 500 words · 4 min" with **End sprint**, which closes the window. The counter reads "12 / 500 sprint", and stays visible while typing.
- The sprint counts as today does, with its own floor at none: 5 typed, 9 cut and 2 typed gives 2. A paste of 100 words or more earns nothing. Words cut and pasted back in the same sprint return what the cut took from it.
- A step made outside this sprint neither gives nor takes sprint words when it is undone or done again.
- It ends once at the target, by End sprint, or on leaving the book: to the Bookshelf, another book, a new book, a text file or the sample. Opening another chapter does not end it. Closing NeoFlash ends it silently.
- Minutes are rounded, and "less than a minute" replaces 0 min. There is no time limit.
- The message stands in place of the counter for 6 seconds, also while typing, and under the heading on the Bookshelf. Another edit does not remove it early.

- [x] Failing tests:
  - `a_sprint_of_49_is_refused`: 49, 0, blank and "abc" are refused with the message, and 50 starts.
  - `the_counter_shows_the_sprint_while_typing`: the text is there and not transparent while `quiet`, and `page_bounds` does not change.
  - `a_sprint_counts_with_its_own_floor`: the 5, 9, 2 case.
  - `a_large_paste_does_not_finish_a_sprint`: target 50, and pastes of 99 and 100 words. The first finishes it, the second does not.
  - `a_sprint_finishes_once`: at 50, then more typing, then undo. One message, and no sprint comes back.
  - `undo_and_redo_from_before_the_sprint_leave_it_alone`
  - `a_moved_passage_leaves_the_sprint_alone`
  - `midnight_does_not_end_a_sprint`: today starts at none and the sprint keeps its words.
  - `leaving_the_book_ends_the_sprint_and_says_so`: for each way of leaving. Another chapter does not.
  - `the_message_goes_after_six_seconds`
- [x] Watch them fail. Build `earned` and its use in `turn` first, with every test of Build 1 still passing.
- [x] Use a sleeping timer for the message, as autosave does, so that nothing wakes the program when no message shows.
- [x] By keys: start with Enter, type, see the counter, finish at 50, start again and go to the Bookshelf.
- [x] Run the checks on both systems, tick, update the handoff notes, commit.

**Result, 2026-12-24.** Windows passes 406 tests and Ubuntu 399, with Clippy clean on both. Line coverage is 93.10%, and 97.20% in `sprint.rs`. The Windows program is 5,351,936 bytes, 49,152 more than 0.12.0. No library was added.

- Tried by posted keys on Windows at 1050 × 780, in Paper: 49 refused, 50 started with Enter, the count while typing, the finish at 50, a second sprint, and the Bookshelf. Both messages went away by themselves. The sprint row was not looked at on Ubuntu, in Night or in a small window; a test checks that its controls scroll into view.
- The field offers the last target used since NeoFlash was started, and 500 at first, as the mockup does. It is not saved.
- The message about leaving a book cuts a title after 28 letters. On a text file it stands in place of "Try bilingual sample" for its 6 seconds.
- On a Bookshelf so long that it opens scrolled down, the message under the heading can be out of view.
- With a chart, the window is now up to 684 high, or 712 with the table or a failed save.
- **Older bug found and fixed:** a new book made from the blank first chapter of another new book was stuck on its title page. Enter did nothing, and the status said "This chapter could not be read." The blank chapter stayed on the page, because it looked the same as a blank file. The test is `a_new_book_after_a_blank_one_can_be_begun` in `front_tests.rs`. The released versions 0.10.0 and 0.11.0 were not checked for it.

### Task 43: Words or characters

**Files** Extend `src/progress.rs`, `src/editor.rs`, `src/markup.rs`, `src/chapters.rs`, `src/today.rs`, `src/history.rs`, `src/chart.rs`, `src/goals.rs`, `src/options.rs`, `src/main.rs` and `src/shelf.rs`, with their tests, and `tools/check-neo-copy.js`.

**Produces**

- `App.unit: Unit`, read with the goals at start from `countUnit` in NeoFlash's own library. Anything but `chars` is words.
- `set_unit(unit)` on the editor and on `chapters::Book`, which count again. The places that say `Unit::Words` today use it.
- `Day` gains `pub unit: Unit`. `Day::read(value: &Value, plain: Unit)` and `Day::write(self, plain: Unit) -> Value`, where `plain` is the unit that a day without a note has: that of an imported library's own `countUnit`, and words in NeoFlash's own.
- `pub fn convert(credit: i64, from: usize, to: usize) -> i64`, rounded, and 0 when `from` is 0
- `Row` and `Step` gain `pub unit: Unit`
- `Ask::Count { to: Unit, back: Option<usize> }`, `Msg::Count(Unit)` and `Msg::CountSure`

**Rules**

- Options shows **Count** with Words and Characters, below New books open to. Nothing changes until the setting is saved. If that fails, "Options not saved" and Retry show, and the old unit stays.
- With a goal, words today, past days or a sprint it asks first: "Count characters instead?" It lists only what applies:
  - "Your story is recounted now. The writing does not change."
  - "Today’s 39 words become 180 characters."
  - "Your daily goal stays 500, now counted in characters." The same for the book goal.
  - "Past days keep the numbers they have, counted in words."
  - "Your running sprint ends."
- Its buttons are **Cancel**, which has the focus, and **Count characters**. Both return to Options. Escape is Cancel.
- After a change the last cut is forgotten, the sprint ends without a message, and today is converted. It is saved then, because the writer asked for the change. A book opened later with today in the other unit is converted in memory, and written with its next day.
- A step made in the other unit that earned something counts by the length that it changes now, with today's floor at none. One that earned nothing still earns nothing.
- A day in another unit never wins over ours in `keep_day`.
- Every label follows the unit: "words" or "characters" in the footer, the figures, the chart's line, the table and the sprint. Hints are 500 and 80,000, or 2,000 and 100,000. Large pastes are 100 words or 400 characters.
- The chart starts after the last day in the other unit, and says "Days up to Dec 20 were counted in words. The chart leaves them out. The table has them." The table names the unit of each day.

- [x] Failing tests:
  - `changing_count_asks_first`: each line appears only when it applies. With nothing to lose it changes at once.
  - `cancel_keeps_words`: Cancel and Escape write nothing.
  - `today_is_recounted_without_credit`: `convert(39, 39, 180)` is 180, `convert(10, 40, 200)` is 50, back again is 10, and `convert(5, 0, 0)` is 0. In the app, today changes and typing goes on from there.
  - `a_day_keeps_its_unit_in_the_book`: a day in characters has `"unit": "chars"`. A day in words is written exactly as in 0.12.0.
  - `days_of_an_imported_library_in_characters_are_read_as_such`
  - `undo_after_changing_count_adds_no_old_numbers`
  - `the_chart_leaves_out_days_in_the_other_unit`
  - `a_count_that_cannot_be_saved_keeps_words_and_offers_retry`
  - `a_malayalam_line_counts_characters_without_vowel_signs`, as NEO does
  - `every_label_follows_the_unit`
- [x] Watch them fail, then build. Remove the `expect(dead_code)` from `Unit::Characters`.
- [x] Extend `tools/check-neo-copy.js`: NEO's own code opens a book with noted days, writes today, and the notes on past days are still there. Run it on a made-up library.
- [x] Time typing in a chapter of 20,000 words in both units, against 1.4 ms a key now.
- [x] Run the checks on both systems, tick, update the handoff notes, commit.

**Result, 2026-12-24.** Windows passes 422 tests and Ubuntu 415, with Clippy clean on both. Line coverage is 93.28%, and 97.21% in `options.rs`. The Windows program is 5,378,560 bytes, 26,624 more than after Task 42. No library was added.

- Tried by posted keys on Windows. At 1050 × 780 in Paper: Options, the question, Escape, the change, typing on, the chart with its note, and the table with both units. At 780 × 480 in Night: the question and Options. It was not looked at on Ubuntu.
- NEO's own code took in the changed library with `node tools/check-neo-copy.js --days <library> <book>`, wrote a day of its own, and kept all 21 noted days, one of them with its unit.
- Typing in a chapter of about 21,000 English and Malayalam words takes 1.7 ms a key in words and 1.5 ms in characters. The 1.4 ms before was measured on other text, and 0.12.0 was not timed on this one. Characters first took 3.5 ms; letters below U+0300 now skip the search for marks.
- The unit is read before the last book opens. A test found that it was first read after it.
- The left-out days keep their empty place in the chart, so a first day in the new unit is a bar of the usual width.
- On the Bookshelf or in a text file, the question speaks only of the daily goal. The book left open is recounted too.
- After a change, the Sprint field offers 500 words or 2,000 characters. The smallest sprint is 50 in both.
- A change of Count in another NeoFlash window is taken over when Goals or Options opens. A sprint that is running here then ends without a word.
- An undone step from before the change counts by its length now. Undo and redo of such a step can therefore leave today a little higher or lower than the converted number.

### Task 44: Goal bars on the Bookshelf

**Files** Extend `src/neo.rs` (`Entry`), `src/shelf.rs` (`tile`, `location`) and their tests.

**Produces** `Entry` gains `pub words: u64` and `pub goal: u64`, read from `wordCount` and `wordGoal`. Anything that is not a whole number is 0.

**Rules**

- A book with a goal has a thin bar at the foot of its cover, filled to the percent that Goals shows. Full is 100%. A book without a goal, a linked text file and New book have none.
- The line under the shelf adds "· 50% of book goal" for the focused book, so that the bar is not the only sign of it.
- The numbers are those stored in the book, as in NEO. They are read when the Bookshelf is, and no chapter is opened for them. After a change of Count, a book that has not been written in since keeps its old count and percent.

- [x] Failing tests: `a_cover_shows_its_goal` (0, 40,000 and 120,000 of 80,000 give 0, 50 and 100), `a_book_without_a_goal_has_no_bar` (also a damaged `wordGoal`, −5 and "abc"), `the_bar_is_new_after_writing` (write, go to the Bookshelf), and `covers_keep_their_size_with_a_bar`.
- [x] Watch them fail, build, and look at it with a long title, a Malayalam title and "File not found".
- [x] Run the checks on both systems, tick, update the handoff notes, commit.

**Result, 2026-12-24.** Windows passes 427 tests and Ubuntu 420, with Clippy clean on both. Line coverage is 93.30%. The Windows program is 5,387,776 bytes, 9,216 more than after Task 43. No library was added.

- Tried by posted keys on Windows at 1050 × 780 and 780 × 480: covers at 0%, 50%, 72% and 100%, with a long title, a Malayalam title, no goal and "File not found". It was not looked at on Ubuntu.
- Saving a book goal now also stores the book's word count. Without it, a book that nothing had counted yet showed 0% until its next save. No day is added for it.
- A book with one word of 80,000 shows an empty bar and "0% of book goal", because the percent is rounded as in Goals.
- One Ubuntu run of 13 failed, in `idle_checkpoint_then_immediate_close_restores_latest_text_and_caret`, where the recovery folder is opened again. Its message was not kept. It is probably the known "Recovery is busy". The 12 runs after it passed.

### Task 45: Accept and record 0.13.0

- [x] Set the version. Run `./check.ps1`, and the tests and Clippy in Ubuntu.
- [x] By keys, with a disposable home: write on a book with a made-up month of days, walk the chart, open the table, run a sprint to its end and end one by leaving, change Count and Cancel, change it and go on writing, restart, see the bar on the Bookshelf, and read the library with NEO's own code.
- [x] Repeat the chart and the sprint in a window of 780 × 480, and in Night.
- [x] Time typing in a chapter of 20,000 words against 0.12.0. Record size and memory.
- [x] Record the results in [review](../../design/review.md), and update parity, terminology, README and the [handoff notes](../README.md). Commit. Ask the writer to try it.

**Result, 2026-12-24.** 0.13.0 is built and recorded in [the N5 Build 2 results](../../design/review.md#n5-build-2-native-results--24-december-2026). It waits for the writer to try it. It is not pushed and not released.

## Not in N5

Restoring Darlings and snapshots (N6; they will use `Returned` and `Elsewhere`), counts merged from two devices beyond Task 38, page counts, statistics by chapter, and cover art. The writer's Goals image is not in the repository, so the comparison with it stays open.

Needs a person: a real Malayalam keyboard while the counter updates, a real clipboard from another program, a daylight saving change on a running computer, 150% scaling and a screen reader.
