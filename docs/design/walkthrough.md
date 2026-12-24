# NeoFlash walkthrough

Review pages with fictional data. They never read or write a file, and their file pickers list sample paths. They show intended behavior only. No native parity is claimed.

Serve the workspace root, then open the links from `http://127.0.0.1:8791/docs/design/walkthrough.md` or paste a route after `index.html`. Some previews open `index.html` from disk without its scripts, which leaves the page blank.

```powershell
python -m http.server 8791 --bind 127.0.0.1
```

## T1 · Launch and Bookshelf

| Route | Case | Try this | Expected |
|---|---|---|---|
| [`#recovery`](index.html#recovery) | R1. Unsaved draft, missing last book and incomplete setup together | Choose Bookshelf, then Save as… | The draft opens first. Leaving asks for a save. Setup follows, then the Bookshelf with the missing book still in place. |
| [`#missing`](index.html#missing) | R2. Last book missing | Locate `scan.txt`, then the Backup copy. Reload and choose Bookshelf. | The unreadable file changes nothing. The valid file opens. The Bookshelf keeps the missing cover. |
| [`#returning`](index.html#returning) | R2. Last book available | Type | The page opens at the saved position. |
| [no route](index.html) | R3. New library | Skip, or choose Architect and continue. Use Back. | An empty new book opens on the page or in Outline. Back keeps entries. |
| [`#setup-retry`](index.html#setup-retry) | R3. Settings cannot be saved | Finish setup, then Retry | The first attempt fails and keeps every answer. |
| [`#shelf`](index.html#shelf) | B1–B2. Populated Bookshelf | Open… the same file twice, then the other `മഴ.txt` | One entry per file. Same-titled books show their folder. |
| [`#links`](index.html#links) | B1–B2. Linked, same-titled, long-titled and missing books | Open Harbour Notes | Locate… or Remove from Bookshelf. |
| [`#import`](index.html#import) | B3. Copy fails once | Make a copy, then Retry | A failure adds nothing. Retry adds a separate shelf. |
| [`#empty`](index.html#empty) | B1. Empty Bookshelf | New book | Works in Progress shows even without books. |

Evidence: [wide](t1-links.png), [compact](t1-links-compact.png), [recovery](t1-recovery.png), [missing book](t1-missing.png), [import](t1-import.png) and the [results](review.md#t1-walkthrough-results--23-december-2026).

## T2 · Studio, chapters and Outline

| Route | Case | Try this | Expected |
|---|---|---|---|
| [`#manuscript`](studio.html#manuscript) | W1. Resting studio | Type, then move the pointer or press F6 | Controls hide and return. The text does not move. |
| [`#chapters`](studio.html#chapters) | W2. Chapter list, kept open | Use a + button, drag a chapter, press Alt+Down, then Ctrl+Z | Eleven kinds, with Contents unavailable. Undo restores order and text. |
| [`#outline`](studio.html#outline) | W3. Outline | Enter, Tab, Shift+Tab, and Backspace on an empty and a written entry | Structure changes with no writing lost. The written entry stays. |
| [`#save-error`](studio.html#save-error) | W1. Save fails while controls are hidden | Retry twice, or Save as… | The first Retry also fails. The second succeeds. |
| [`#night`](studio.html#night) | W1. Night page | View → Page: Paper | The page changes and the text stays put. |
| [`#quiet`](studio.html#quiet), [`#night-quiet`](studio.html#night-quiet) | W1. Controls hidden | Move the pointer | Controls return. |

Evidence: [Night resting](t2-night.png), [Night hidden](t2-night-quiet.png), [chapters, compact](t2-chapters-compact.png), [Outline](t2-outline.png), [failed save](t2-save-error.png) and the [results](review.md#t2-walkthrough-results--23-december-2026).

### Choices made while building T2

These fill gaps in the approved description. The writer approved them on 23 December 2026.

- When a section becomes a chapter, the sections after it follow, even if they have writing. NEO leaves written ones behind.
- Backspace also refuses to remove an entry that has a title but no writing.
- Malayalam in the interface, such as the chapter list, uses Nirmala UI. Pages keep the chosen Indic font.

Labels approved on 23 December 2026: Keep open, Not saved, Page: Paper, Page: Night, Keep chapters open, Move chapter up and Move chapter down.

### Not covered by T2

- Changing the kind of an existing chapter, deleting a chapter, and restarting numbers at each part. NEO supports all three.
- Notes and Darlings, added in T3.
- The menus are drawn in the page. The Rust app will use its own native controls.

## T3 · Notes, Darlings and Snapshots

| Route | Case | Try this | Expected |
|---|---|---|---|
| [`#notes`](studio.html#notes) | W4. Chapter and book notes | Type, switch pages, come back, press Ctrl+Z | Text and caret are kept. Undo affects this page only. |
| [`#manuscript`](studio.html#manuscript) | W5. Set a passage aside | Select a paragraph and press Ctrl+Shift+D, or drag it to Darlings. Then Restore. | It leaves the page and returns to the same place. |
| [`#darlings`](studio.html#darlings), [`#darlings-empty`](studio.html#darlings-empty) | W5. Darlings, with and without passages | Delete forever | It asks first. Ctrl+Z brings the passage back. |
| [`#darling-error`](studio.html#darling-error) | W5. Darlings cannot be saved | Ctrl+Shift+D twice | The first try leaves the page unchanged. The second works. |
| [`#origin-gone`](studio.html#origin-gone) | W5. Original place gone, or its wording repeated | Restore the second and third Darlings | It asks where, and shows the place first. |
| [`#snapshots`](studio.html#snapshots) | W6. Snapshot list | Choose one, then Restore This Chapter. Press Ctrl+S after a change. | The question names what will change. Ctrl+S adds a snapshot. |
| [`#restore-error`](studio.html#restore-error) | W6. Safety snapshot fails | Restore Whole Book, Restore, then Retry | The failure changes nothing. Retry restores. Ctrl+Z reverses it. |

[`#origin-gone-ask`](studio.html#origin-gone-ask) and [`#restore-error-ask`](studio.html#restore-error-ask) open directly on the questions.

Evidence: [notes](t3-notes.png), [Darlings](t3-darlings.png), [empty Darlings](t3-darlings-empty.png), [choosing a place](t3-origin-gone.png), [snapshot, compact](t3-snapshot.png), [snapshot, wide](t3-snapshots-wide.png), [failed safety snapshot](t3-restore-failed.png) and the [results](review.md#t3-walkthrough-results--23-december-2026).

### Choices made while building T3

These fill gaps in the approved description. The writer approved them on 23 December 2026.

- Restoring one chapter also brings back its old title. NEO keeps the current title.
- Restoring one chapter keeps sections added to it later. Restoring the whole book removes their writing and keeps only their titles and summaries. The safety snapshot holds the writing.
- Notes stay reachable when their chapter becomes a section or leaves the book.
- Snapshots also store Outline summaries. They are used only when a chapter returns to the book, so its summary returns too.

Labels approved on 23 December 2026: Move to Darlings, Where should this go?, Place here, Save and take snapshot, No longer in the book, Now a section and Notes list.

### Not covered by T3

- Deleting snapshots, the 30-day cleanup, daily ZIP backups, notes edited on two devices, placeholders beside Notes, and where snapshots of linked text files are kept.
- Turning chapter notes on or off belongs to T4.

## T4 · Options

| Route | Case | Try this | Expected |
|---|---|---|---|
| [`#manuscript`](studio.html#manuscript) | O1. Open from the studio | File → Options…, then Escape | The caret returns to the same place. |
| [`#options-fresh`](studio.html#options-fresh) | O1. New library | Turn all on, then Turn all off | Nothing is on at first. Turn all on leaves Vim off. |
| [`#options-legacy`](studio.html#options-legacy) | O4. Older library | Scroll the list | Its features stay on. |
| [`#options-notes`](studio.html#options-notes) | O1. Existing notes, a goal and a sprint | Turn off Chapter notes pages. Change Count, then Cancel. | Chapters with notes stay in the list. Cancel keeps words. |
| [`#options-error`](studio.html#options-error) | O1. Settings cannot be saved | Change anything, Done, then Retry twice | "Options not saved" stays until the second Retry. |
| [`#options-mac`](studio.html#options-mac) | O2–O3. Rows that appear only in some cases | Add… both sample dictionaries. Change Interface size. | The bad file changes nothing. The page text keeps its size. |

[`#options-notes-ask`](studio.html#options-notes-ask) and [`#options-error-ask`](studio.html#options-error-ask) open directly on the question and the failure.

Chapter notes pages, Focus mode, More exports, Count and Interface size have visible effects here. The other switches only remember their setting.

Evidence: [features](t4-options.png), [features, wide](t4-options-wide.png), [end of the window](t4-options-end.png), [end, wide](t4-options-end-wide.png), [changing Count](t4-count.png), [not saved](t4-not-saved.png) and the [results](review.md#t4-walkthrough-results--23-december-2026).

### Choices made while building T4

These fill gaps in the approved description. The writer approved them on 23 December 2026.

- Changing Count ends a running sprint. The question says so first.
- With Chapter notes pages off, Notes opens on the book's page when the current chapter has no notes.

Labels approved on 23 December 2026: Explorer: blank page, Architect: outline first, Count characters instead?, Count words instead?, Add a dictionary, Options not saved, and "Turning this on sends nothing" under Painted covers.

### Not covered by T4

- What most features do once on, a shortcut for Options, opening Options from the Bookshelf, and real migration of older libraries.

## T5 · Goals

| Route | Case | Try this | Expected |
|---|---|---|---|
| [`#goals`](studio.html#goals) | G1–G3. A month of writing | Point at a day, or press Tab and the arrow keys. Open the table. | The line under the chart shows that day. |
| [`#goals-39`](studio.html#goals-39) | G2. First day, no goals | Set Book goal to 30 | 39 total, 39 today, then 100%. |
| [`#goals-empty`](studio.html#goals-empty) | G2. New book | Read the chart | It stays flat. |
| [`#goals-over`](studio.html#goals-over) | G3. Past the book goal | Read the percent | 100%, with the real total. |
| [`#goals-sprint`](studio.html#goals-sprint) | G7. Sprint running | Type, then click the counter and End sprint. Or go to the Bookshelf. | The counter stays visible while you type. Ending says how much and how long. |
| [`#goals-characters`](studio.html#goals-characters) | G8. Counting characters | Compare with `#goals` | Every figure is in characters. |
| [`#goals-error`](studio.html#goals-error) | G3. Goals cannot be saved | Change a goal, Done, then Retry twice | "Goals not saved" stays until the second Retry. |
| [`index.html#goals-library`](index.html#goals-library) | G1. No book open | Close it, then press Ctrl+, | Only Daily goal and Day ends at. |

[`#goals-ask`](studio.html#goals-ask) opens on an entry that is not accepted. [`#options-notes-ask`](studio.html#options-notes-ask) shows the Count question with a sprint running.

Evidence: [progress](t5-goals.png), [wide](t5-goals-wide.png), [first day](t5-goals-first-day.png), [entry not accepted](t5-goals-entry.png), [sprint](t5-goals-sprint.png), [characters](t5-goals-characters.png), [no book](t5-goals-library.png) and the [results](review.md#t5-walkthrough-results--24-december-2026).

### Choices made while building T5

These fill gaps in the approved description. The writer approved them on 24 December 2026.

- The chart is two charts over the same 30 days, one for each day and one for the total, so each has its own readable scale.
- Changing Count recounts today in the new unit. Earlier days keep their numbers and appear in the table, but not in the chart, because words and characters cannot share a scale.
- Words cut before the day ends and pasted back after it do not count as new.
- Closing with an entry that was not accepted keeps the last valid goal and says so.

Labels approved on 24 December 2026: Each day, Show as a table, Written, Goals not saved, "Enter a whole number, or leave it blank." and "Choose a target of at least 50."

### Not covered by T5

- Counts merged from two devices and goal bars on the Bookshelf. The Bookshelf has no menus in this walkthrough, so only Ctrl+, opens Goals there. The app will have File → Goals… too.
- A goal set on the Bookshelf page does not carry over to the studio page, except in the T6 session.

## T6 · Whole journey and verdicts

| Route | Case | Try this | Expected |
|---|---|---|---|
| [`index.html#new-writer`](index.html#new-writer) | R3, W1, W3. A new writer's first book | Choose Explorer or Architect, write, press Ctrl+S, then go to the Bookshelf | The book opens on the page or in Outline. The Bookshelf shows it with its word count. |
| [`index.html#my-shelf`](index.html#my-shelf) | B1. The Bookshelf after that session | Press Enter on the book | It opens where writing stopped. |
| [`index.html#return`](index.html#return) | R2. Opening NeoFlash again | Open it after the session above | Text, notes, Darlings, snapshots, goals, fonts and caret are back. |

These three share one sample book, kept in this browser tab only. Without a book, the last two show setup.

### Verdict for each route

Expected results are in the tables above. "Approved" means the writer approved the screen behavior. Every native parity row stays pending.

| Routes | Cases | Parity | Verdict | Date | Evidence |
|---|---|---|---|---|---|
| `#recovery` | R1 | S01–02 | Approved | 23 December 2026 | [T1](review.md#t1-walkthrough-results--23-december-2026) |
| `#missing`, `#returning` | R2 | L01, L04 | Approved | 23 December 2026 | T1 |
| `index.html` without a route, `#setup-retry` | R3 | A01, M02 | Approved | 23 December 2026 | T1 |
| `#shelf`, `#links`, `#empty` | B1–B2 | L01, S01 | Approved | 23 December 2026 | T1 |
| `#import` | B3 | L04–05, S02 | Approved | 23 December 2026 | T1 |
| `#manuscript`, `#save-error`, `#night`, `#quiet`, `#night-quiet` | W1 | V02–03, S01 | Approved, with Format → Typography… to be added in N3. | 23 December 2026 | [T2](review.md#t2-walkthrough-results--23-december-2026) |
| `#chapters` | W2 | E05–06 | Approved | 23 December 2026 | T2 |
| `#outline` | W3 | N04 | Approved, caret fixed in T6 | 23 December 2026 | T2, [T6](review.md#t6-review-results--24-december-2026) |
| `#notes` | W4 | N03 | Approved | 23 December 2026 | [T3](review.md#t3-walkthrough-results--23-december-2026) |
| `#darlings`, `#darlings-empty`, `#darling-error`, `#origin-gone`, `#origin-gone-ask` | W5 | N01 | Approved | 23 December 2026 | T3 |
| `#snapshots`, `#restore-error`, `#restore-error-ask` | W6 | S03 | Approved | 23 December 2026 | T3 |
| `#options-fresh`, `#options-legacy`, `#options-notes`, `#options-notes-ask`, `#options-error`, `#options-error-ask`, `#options-mac` | O1–O4 | V01 | Approved | 23 December 2026 | [T4](review.md#t4-walkthrough-results--23-december-2026) |
| `#goals`, `#goals-39`, `#goals-empty`, `#goals-over`, `#goals-sprint`, `#goals-characters`, `#goals-error`, `#goals-ask`, `#goals-library` | G1–G8 | V06 | Approved. Comparison with the writer's image is open. | 24 December 2026 | [T5](review.md#t5-walkthrough-results--24-december-2026) |
| `#new-writer`, `#my-shelf`, `#return` | R2–R3, B1 | L01, A01 | Not separately approved. Shown in the T6 report. | 24 December 2026 | T6 |
| No route | C1–C5 Painted covers | L03 | Deferred to its own review | 24 December 2026 | None |

### Outstanding choices

The writer agreed to 1, 2 and 3 on 24 December 2026. The Goals image is still open.

1. **Fonts from the studio.** The studio menus have text size but no fonts, so a writer cannot change them after setup. Agreed: Format → Typography…, with the same English and Indic choices as setup. NEO has Format → Body Font. Needed by N3, not N1.
2. **Chapter numbers.** The first screens say "Chapter One" and the studio says "Chapter 1". Agreed: "Chapter 1" everywhere, as in NEO.
3. **N1, the first native Bookshelf.** Agreed and built. See [the behavior to agree](../superpowers/specs/2026-12-23-neoflash-design.md#n1-behavior-to-agree).
4. **Goals image.** Compare it once the writer supplies it.

## Choices made while building T1

These fill gaps in the approved description. The writer approved them on 23 December 2026.

- Leaving a recovered draft offers Save as… or Keep writing. There is no Discard on this screen.
- When setup was postponed by a recovery, its last button reads Finish setup and leads to the Bookshelf instead of a new book.
- Same-titled books show the nearest folder name, or a longer path when those match too.

## Labels approved on 23 December 2026

Open…, Import…, Locate…, Remove from Bookshelf, Make a copy, Finish setup, Untitled, Recovered draft, File not found, Linked text file and Working copy.

## Not covered by T1

- Conflicting or unreadable recovery files, and a second running copy of NeoFlash (R1).
- A Bookshelf catalogue that cannot be saved (N1).
- Painted covers C1–C5. They remain a proposal with their own review.
- Night and Paper variants, 150% system scaling, and real Malayalam input.
