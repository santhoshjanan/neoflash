# NeoFlash visual review · proposal

The first view of 0.4.0 gives a new writer a row of file operations, a second row of settings, an empty sheet and a sample shortcut. The question of where to begin is left to the writer. The same rows take over 100 logical pixels away from every subsequent session.

## What to keep

Keep the readable manuscript width, independent script sizes, file safety checks and visible feedback when a draft needs attention. Preserve NEO's two-step introduction and its distinction between starting on a blank page and starting with an outline.

## What to change

- Offer optional author and pen names with explicit fallback and title-page behavior. Explain Explorer and Architect through the destination each opens. Never show a working-looking outline choice in a production build until it can open an outline.
- Use a live page preview for both fonts, both sizes and drop caps. A sample belongs here because the writer is choosing how their page should read. Keep it out of their manuscript.
- Return most of the window to the sheet. Give typography a single entry point. Keep file operations in the native menu and retain keyboard shortcuts. Use NEO's bottom navigation and edge panels as the eventual destinations.
- Save completion only after the library settings are safely written. On failure, keep inputs and show Retry. Respect existing preferences. Put recovery ahead of setup on upgrade. Never hide a failed save or conflict while the writer types.
- Test a short window, 150% scaling, keyboard-only access, a mixed English/Malayalam paragraph, a Malayalam opening cluster, missing fonts and an active IME. Keep errors readable without relying on color.

This is a design review. The mockups use illustrative book data and do not write to a library. Native Rust remains the product implementation.

## T1 review evidence · 23 December 2026

Mockup only, before any T1 edits. Checked in the desktop app's built-in browser at 780 × 600 with fictional data, served from loopback. No native behavior was tested.

**Failing route check (R1–R3)** Recovery plus missing last book plus incomplete setup should open the recovered draft. `index.html` has no such state. `#recovery`, `#missing`, `#returning`, `#setup-retry` and `#import` all fall through to Welcome. Only Welcome, `#looks`, `#studio`, `#shelf` and `#empty` (plus the `#compact` and `#focus` variants) have destinations.

| Case | Result |
|---|---|
| Back keeps the author name | Pass |
| Architect opens Outline | Partial. It opens the sample book The Last Ferry instead of a new book. |
| Book covers are focusable buttons, Malayalam title opens its own book | Pass. Activated by script, not by a physical keyboard. |
| Return from a book to its cover | Fail. Focus drops to the page body. |
| Two books titled മഴക്കാലം open different records | Pass. Nothing on the cover or in the accessible name shows which file is which. |
| Long Malayalam title on a compact cover | Fail. The first line is cut off at the top at the 12 px minimum. |
| Automatic text links, Locate, Import and failed import | Absent from the Bookshelf. |

Open `index.html` over a local server when reviewing in the built-in browser. Its `file://` preview did not load `shelf.js`, which leaves the Bookshelf blank.

## T1 walkthrough results · 23 December 2026

Mockup only, after the T1 edits. Same browser, 780 × 600, with cover layout also checked at 1120 × 800 and 520 × 600. Every failure in the table above now passes. Routes are listed in [the walkthrough](walkthrough.md).

| Case | Result |
|---|---|
| Recovery plus missing last book plus incomplete setup | Pass. Draft first, then save, setup and Bookshelf. |
| Missing last book: unreadable file, Locate, Bookshelf, Remove | Pass |
| Setup save fails once, then Retry | Pass. The author name and Architect choice survive. |
| Skip and Architect on a new library | Pass. Both open an empty Untitled book. |
| Same file opened twice, same title in two folders, unreadable file, Cancel | Pass. One entry per file, folders shown, nothing added on failure. |
| Import fails once, then Retry | Pass. No books added by the failure, two added by the retry. |
| Long Malayalam title | Pass at all three sizes. The title stays inside the cover and above the byline. |
| Keyboard: Enter opens and returns, Shift+F10 menu, Escape, Tab | Pass with key presses sent by the browser tool. Focus returns to the same book. |

Not tested: 150% system scaling, a screen reader, a physical keyboard, Malayalam input and native behavior.

## T2 review evidence · 23 December 2026

Mockup only, before any T2 edits. Built-in browser at 780 × 600. NEO behavior was read from the pinned source, not run.

**Failing check (W1–W3)** A writer should be able to add a chapter from the keyboard. The studio has no chapter list, insertion menu or application menus, so there is no path by keyboard or mouse. `#manuscript`, `#chapters`, `#outline` and `#save-error` all fall through to the Bookshelf.

Expected insertion order: Copyright, Dedication, Epigraph, Contents, Prologue, Part, Chapter, Unnumbered Chapter, Epilogue, Acknowledgments, About the Author.

| Case | Result |
|---|---|
| Typing hides the header and tabs without moving the page | Pass |
| Save state and word count stay visible while typing | Pass |
| Keyboard focus reveals the controls | Partial. The header returns but the bottom tabs stay hidden. |
| Outline can be edited | Fail. It is fixed text with no link to the chapters. |
| Night page | Absent. The page is always Paper. |
| Failed save | Absent |

**NEO findings that affect the design**

- The + buttons between chapters are skipped by the Tab key (`app/nav.js` renderNav). The chapter menu changes an existing entry but does not insert one.
- Tab on a chapter in Outline moves its writing into the chapter above as a section. The title names the section only when there is no summary, otherwise it is dropped (`app/cards.js` joinChapter). Undo restores both.
- Backspace removes an empty Outline line only when its chapter has no words (`app/tabs.js` outlineLine).
- Only Enter checks for active text composition in Outline. Tab and Backspace do not.
- F6 moves between the page, chapters, notes and bottom bar (`app/startup.js`).

## T2 approved design · 23 December 2026

- **Page.** Paper stays the default. View → Page offers Night, a charcoal page with light text.
- **Quiet writing.** Typing hides everything except save state and word count. Moving the pointer, F6 or Escape brings all controls back. The text never moves.
- **Failed save.** "Not saved" with Retry and Save as… stays visible even when controls are hidden.
- **Chapter list.** Opens from the left edge or by keyboard. Shows title, opening words and the current chapter. Keep open pins it.
- **Adding.** A + between entries opens the eleven kinds in the order above. It is reachable by keyboard. A second Contents is unavailable.
- **Reordering.** Drag, or Alt+Up and Alt+Down. Undo restores order, text and selection.
- **Outline.** Shares its chapters and selection with the list. Enter adds a chapter, Tab makes or adds a section, Shift+Tab promotes it, Backspace removes an empty entry only.
- **Protected writing.** Tab moves a chapter's text into the chapter above and always keeps its title, even when it also has a summary. An entry whose chapter has text cannot be removed with Backspace.
- **Malayalam input.** While composing, Enter, Tab, Shift+Tab and Backspace belong to the keyboard and never change the outline.
- **Menus.** File, Edit, Format, View, Window and Help list only commands that work in the walkthrough.

## T2 walkthrough results · 23 December 2026

Mockup only. Built-in browser at 780 × 600, with captures from headless Edge at 780 × 600 and 1120 × 800. Routes are listed in [the walkthrough](walkthrough.md#t2--studio-chapters-and-outline).

| Case | Result |
|---|---|
| Add a chapter using only the keyboard | Pass with key presses sent by the browser tool: F6, Tab, Enter, arrows, Enter |
| Eleven kinds in order, second Contents unavailable | Pass |
| Typing hides controls, save state and count stay | Pass. The text moved 0 pixels, with and without a pinned chapter list. |
| F6 and Escape bring all controls back | Pass |
| Failed save while controls are hidden, failed Retry, second Retry, Save as | Pass. Typed text is kept throughout. |
| Reorder by drag and Alt+Down, then undo | Pass. Order, text and selection return. Drag used synthetic events. |
| Outline Enter, Tab, Shift+Tab and empty Backspace, then undo | Pass. Titles, summaries and writing are unchanged by joining and promoting. |
| Backspace on an entry that still has a title or writing | Pass. Refused with a message. |
| Composition plus Enter, Tab, Shift+Tab and Backspace | Pass in simulation. No structural edit. |
| Same chapter selected in the list, page and Outline | Pass |
| Paste, then undo | Pass |

Not tested: a real input method, a physical keyboard or mouse drag, 150% system scaling, a screen reader and native behavior. Actual Malayalam input testing remains outstanding for the Rust build.

## T3 review evidence · 23 December 2026

Mockup only, before any T3 edits. Built-in browser at 780 × 600. NEO behavior was read from the pinned source, not run.

**Failing check (W5–W6)** Two restores must never lose text: a Darling whose original chapter is gone, and a snapshot restore whose safety snapshot fails. Neither can be tried. `#notes`, `#darlings`, `#snapshots`, `#origin-gone` and `#restore-error` all fall through to Manuscript.

| Case | Result |
|---|---|
| Notes and Darlings tabs | Shown but unavailable |
| Ctrl+Shift+D with a passage selected | Nothing happens |
| A menu command for Darlings or Snapshots | Absent |
| Ctrl+S | Saves. NEO uses it to take a snapshot. |

**NEO findings that affect the design**

- A cut passage is written to Darlings before the shorter chapter is saved. If Darlings cannot be saved, the cut is undone (`app/tabs.js` moveSelectionToDarlings).
- Only the chapter where the selection starts is then saved. The touch route refuses a selection across chapters. The keyboard route does not check.
- Restore looks for the 60 characters before and after the cut, then either half alone, and takes the first match. Repeated wording can put a passage in the wrong place (findDarlingPosition).
- When the place is gone, the passage goes to the end of its chapter, or of the last chapter in the book, without asking (`app/cards.js` restoreDarling).
- Delete forever has no confirmation. Undo brings the passage back.
- Restoring a snapshot takes a safety snapshot first and stops if that fails. It does not ask first (`app/saving.js` restoreSnapshot).
- Snapshots hold chapter text, order, titles and kinds. They leave out Notes, Outline summaries and Darlings (takeSnapshotNow).
- Restoring one chapter that is still in the book brings back its text but keeps its current title.
- NEO's automatic snapshots go after 30 days. Ones the writer takes stay until deleted.
- Chapter notes are off by default. A page that already has notes stays reachable (`app/nav.js` notesPageOk).

## T3 approved design · 23 December 2026

**Notes (W4)**

- Opens on the notes for the chapter being written, or the book's notes. A list on the left switches pages and marks the current chapter.
- Each page keeps its own unsaved edits, caret and undo. Notes never count toward the story's words.
- The chapter's Outline summary shows above its notes.
- The walkthrough shows chapter notes switched on. The option itself belongs to T4.

**Darlings (W5)**

- Select a passage, then drag it to the Darlings tab, press Ctrl+Shift+D or choose Edit → Move to Darlings.
- The passage is saved in Darlings before it leaves the page. If that fails, the page does not change.
- A selection across two chapters is refused with a message.
- Each Darling shows its text, the chapter it came from, the date and its word count.
- Restore puts it back only when its place is certain. If the place is gone, or the wording there now appears more than once, NeoFlash asks for a chapter and shows where the passage will go. Cancel leaves it in Darlings.
- Delete forever asks first. Undo still works.

**Snapshots (W6)**

- A panel on the right of the Darlings tab, titled Snapshots. View → Snapshots opens it directly.
- Entries are grouped as Today, Yesterday and Earlier. Each says why it was taken, and whether it holds the first full copy or how many chapters changed.
- Choosing one shows the book as it was, read-only, with wording that has since gone marked by more than color.
- Restore This Chapter and Restore Whole Book ask first. The question names what will change, which newer chapters would leave the book, and that Notes, Outline summaries and Darlings stay as they are.
- A safety snapshot is taken first. If it fails, nothing changes and the current text stays on screen with Retry.
- Undo reverses a restore.
- Ctrl+S saves, then takes a snapshot if anything changed.

**Differences from NEO** Asking where a Darling should go, refusing selections across chapters, confirming Delete forever and both restores, and Ctrl+S saving as well as taking a snapshot.

**Left for later** Deleting snapshots, the 30-day cleanup, daily ZIP backups, notes edited on two devices, the side panel of placeholders beside Notes, and where snapshots of linked text files are kept.

## T3 walkthrough results · 23 December 2026

Mockup only. Built-in browser at 780 × 600, with captures from headless Edge at 780 × 600 and 1120 × 800. Routes are listed in [the walkthrough](walkthrough.md#t3--notes-darlings-and-snapshots).

| Case | Result |
|---|---|
| Switch notes pages with unsaved typing, then undo | Pass. Each page keeps its text, caret and undo. Story undo leaves notes alone. |
| Notes and the word count | Pass. The count does not change. |
| Move two paragraphs, one in Malayalam, to Darlings and back | Pass. The chapter returns character for character. |
| Move part of a sentence, and a whole chapter's text | Pass, same check |
| Darlings cannot be saved | Pass. The page does not change. |
| Selection across chapters, in a title, or empty | Pass. Refused with a message. |
| Original chapter gone, or wording repeated | Pass. Asks for a place and previews it. Cancel keeps the Darling. The passage lands once. |
| Chapter cannot be saved during a restore | Pass. The passage stays in Darlings only. |
| Delete forever, then undo | Pass. Asks first. |
| Safety snapshot fails, then Retry | Pass. Nothing changes on failure and the current wording stays visible. |
| Restore the whole book, undo, then restore from the safety snapshot | Pass. Both return the exact book. Notes, summaries and Darlings are kept. |
| Restore one chapter after sections were moved or joined | Pass after a fix. No writing or entry is lost or duplicated. |
| Ctrl+S with a failed save, a change, and no change | Pass. No snapshot, one snapshot, no snapshot. |
| T2 checks: insert, reorder, Outline keys, undo, failed save, 0 px movement | Pass |

Found and fixed while rehearsing: restoring one chapter emptied a chapter that had since been joined into it, and the question did not mention sections that would move.

Not tested: dragging with a real mouse (the drop was simulated), a real input method, 150% system scaling, a screen reader and native behavior. Snapshots and saving are simulated in the page.

## T4 review evidence · 23 December 2026

Mockup only, before any T4 edits. Built-in browser at 780 × 600. NEO behavior was read from the pinned source, not run.

**Failing check (O1)** Turning off Chapter notes pages must not hide notes a writer already has. This cannot be tried. The File menu has no Options item, `options.html` does not exist, and Notes always lists every chapter.

| Case | Result |
|---|---|
| The twelve feature groups in `app/core.js` | None present. Chapter notes always behave as if on. |
| Writing settings | Absent |
| Language and size settings | Absent. Format → Larger text changes the page text only. |
| Failed settings save | Absent |

**NEO findings that affect the design**

- Features are off in a new library. A feature that is off hides its menu items, keys and right-click choices, but anything a book already holds still shows (`app/core.js` FEATURES).
- Each change applies at once and is saved with the library. If that save fails, NEO shows nothing (`app/options.js`, `app/core.js` writeLibrary).
- Turn all on includes Vim keys, which change how the keyboard types.
- Chapter titles only appears when More exports is on, but not until Options is opened again.
- Changing Count recounts everything at once without asking. Goals and past days keep their old numbers (`app/core.js` countUnitChanged).
- A dictionary that will not load leaves the previous language in place. A cancelled picker changes nothing (`app/spellcheck.js` changeSpellLanguage).
- Vim keys, Non-breaking marks and Interface size are remembered per device. The feature list follows the library (`app/core.js` DEVICE_LOOK).
- On an older library, Show More Features decides whether every feature starts on or off. Vim stays off unless the writer had chosen it (setupFeatures).
- Ctrl+, opens Goals. Options has no shortcut (`main.js`).

## T4 approved design · 23 December 2026

**The window (O1–O4)**

- File → Options… opens one scrolling window with Features, Writing, and Language and size. Done stays visible at the bottom.
- Each change applies and saves at once. Done and Escape both close and keep changes. While Malayalam is being composed, Escape belongs to the keyboard.
- Tab stays inside the window. Closing returns to where you were writing.
- If a change cannot be saved, it stays in effect and the window says "Not saved" with Retry. The message stays in the studio if the window is closed.

**Features (O1)**

- The twelve groups each have a checkbox and one line of explanation. All start off in a new library.
- Turn all on leaves Vim keys alone, because they change how typing works. Vim is turned on by itself. Turn all off includes it.
- Turning a feature off hides ways to add more. Anything already in a book stays visible and editable. With Chapter notes pages off, chapters that have notes stay in the Notes list.
- Painted covers explains that turning it on sends nothing. The rest of that feature stays in its own review.
- The walkthrough shows all twelve. The Rust app will show a group only once it works.

**Writing (O2)**

- Markdown emphasis, Non-breaking marks, New books open to, and Count. Press and hold for accents appears only on a Mac.
- New books open to offers "Explorer: blank page" and "Architect: outline first". Existing books do not change.
- Changing Count between words and characters asks first when there is a goal, past progress or a running sprint. It explains that those numbers stay as they are. Cancel keeps the old unit.
- Chapter titles only appears as soon as More exports is turned on.

**Language and size (O3)**

- Interface language appears only when there is more than one to choose.
- Spellcheck language, with Add… for a dictionary. Cancelling keeps the previous choice. Show folder appears once a dictionary has been added.
- Interface size has smaller, larger and Reset. It never changes the English or Indic text size on the page.

**Older libraries (O4)**

- An imported library keeps the features it was using. Settings NeoFlash does not know are left untouched. Only the working copy is changed.

**Differences from NEO** Turn all on skips Vim, changing Count can ask first, Chapter titles only appears at once, and a failed save is shown.

**Left for later** What each feature does once it is on, Goals (T5), Painted covers C1–C5, and real migration of older libraries.

## T4 walkthrough results · 23 December 2026

Mockup only. Built-in browser at 780 × 600, with captures from headless Edge at 780 × 600 and 1120 × 800. Routes are listed in [the walkthrough](walkthrough.md#t4--options).

| Case | Result |
|---|---|
| New library | Pass. Twelve features listed, none on. |
| Turn all on, Vim by itself, Turn all off | Pass. Vim is skipped by the first and included in the last. |
| Older library | Pass with sample settings. Its features stay on and Vim stays off. |
| Turn off Chapter notes pages with notes present | Pass. Chapters with notes stay listed and the open page stays open. No notes change. |
| Focus mode in the View menu | Pass. It appears and disappears with its feature. |
| Chapter titles only | Pass. Appears as soon as More exports is on. |
| Count with a goal, past days and a sprint | Pass. Asks first. Cancel keeps words. With no history it changes at once. |
| Characters in മലയാളം | Pass. Four. |
| Settings cannot be saved, window closed, two Retries | Pass. The change stays in effect. The message stays visible in the studio, also while controls are hidden. |
| Dictionary cancelled, unreadable, then added | Pass. The language changes only for the last. Show folder then appears. |
| Interface size 90% to 150%, Reset | Pass. The window, menus and panels fit at 780 × 600. The page text size does not change. |
| Mac-only and multiple-language rows | Pass. Shown only in the sample that has them. |
| Keyboard: open from File, Tab and Shift+Tab, Space, Escape | Pass with key presses sent by the browser tool. Focus stays inside and returns to the same place in the text. |
| T2 and T3 checks after the shared changes | Pass |

Not tested: Escape during real Malayalam composition, interface sizes above 150%, Windows display scaling, a screen reader, a physical keyboard and native behavior. Saving is simulated.

## T5 review evidence · 23 December 2026

Mockup only, before any T5 edits. Built-in browser. NEO behavior was read from the pinned source, not run.

**Failing check (G1–G2)** A book with 39 words, all written today and with no book goal, should show 39 total, 39 today, — of book goal and a 30-day chart. It cannot be opened. The File menu has no Goals item, Ctrl+, does nothing, there is no Today counter, and neither `goals.html` nor `goals.js` exists.

Expected chart for that case: 30 days ending today, 29 at zero and one bar of 39, with the total line at 0 until today.

Expected without a book: Daily goal, Day ends at and Done only. No totals, chart, book goal or sprint.

**NEO findings that affect the design**

- Today counts what was added minus what was cut, and never goes below zero. Start at 100, type 5, cut 9, type 2 gives 2 today and 98 total (`app/saving.js` nextDayCount). Checked by running the same rule.
- Words that come back can count as new. Cut 100 old words and undo, and the same rule gives 100 today. Restoring a Darling or a snapshot has no protection against this either (`app/cards.js` restoreDarling, `app/saving.js` restoreSnapshot).
- A paste of 100 words, or 400 characters, does not count toward today or a sprint. Cutting and pasting the same words back on the same day does not change the tally (pastedDayCount).
- The chart's bars and total line use different scales, with no numbers on either. Its only text equivalent is a title (`app/spellcheck.js` statsChartSvg).
- Goals accepts a negative number or a sprint below 50 without a message (openStats).
- Done, Escape and a click outside all keep changes. A failed save shows nothing.
- A sprint has no time limit. It ends by hand or once at its target, and is dropped without a message when another book opens.
- Ctrl+, and the counter at the bottom open the same window (`main.js`).

## T5 approved design · 23 December 2026

**Opening Goals (G1)**

- File → Goals…, Ctrl+, or the Today counter at the bottom open the same window.
- The counter reads "39 today", or "39 / 500 today" with a daily goal. It hides while typing, like the other controls. The save state and total stay.
- From the Bookshelf, with no book open, it shows only Daily goal and Day ends at.

**Progress (G2)**

- Three figures: total, today and percent of the book goal, or — with no goal.
- A chart of the last 30 writing days. Bars show each day, a line shows the total, and dashed lines show either goal.
- Pointing at a day, or moving along the chart with the arrow keys, shows its date, words that day and total. A table of the same numbers can be opened below the chart.

**Targets (G3)**

- Daily goal applies to every book. Book goal belongs to this book. Blank or zero means no goal.
- Percent stops at 100. The real total always shows.
- Negative numbers and other invalid entries show a message beside the field and are not saved. Valid changes save at once. Done, Escape and a click outside keep them.
- A failed save says "Not saved" with Retry, as in Options.

**What counts as today (G4–G6)**

- A day ends at midnight, or at any whole hour. Changing the hour never rewrites past days.
- Cutting lowers today's count, never below zero.
- Words that only come back do not count as new. Undo returns today's count to what it was. Restoring a Darling gives back only what moving it took away. Restoring a snapshot leaves today's count alone.
- Pastes of 100 words or 400 characters add to the total but not to today or a sprint. A cut and paste of the same words on the same day changes nothing.

**Sprint (G7)**

- Choose a target of 50 or more and press Start sprint. The counter shows "12 / 500 sprint" and stays visible while typing.
- There is no time limit. It finishes once at the target with a quiet message, or when End sprint is pressed, which shows the amount and minutes.
- Leaving the book ends the sprint and says so.

**Words or characters (G8)**

- Follows the Count setting in Options, including the question approved in T4.

**Differences from NEO** Returned words never count as new, the chart has readable numbers, invalid entries and failed saves are shown, and leaving a book says that its sprint ended.

**Left for later** Counts merged from two devices, goal bars on the Bookshelf, and the real arithmetic, which needs Rust tests.

## T5 walkthrough results · 24 December 2026

Mockup only. Built-in browser at 780 × 600, with captures from headless Edge at 780 × 600 and 1120 × 800. Routes are listed in [the walkthrough](walkthrough.md#t5--goals). The arithmetic is illustrative until Rust tests pass.

| Case | Result |
|---|---|
| 39 words, all today, no book goal | Pass. 39 total, 39 today, —, 30 days with one bar, and a total line at zero until today. |
| Book goal of 30 with 39 words | Pass. 100%, and the total stays 39. |
| -5, 1.5, blank and 80,000 as a goal | Pass. The first two show a message and keep the last valid goal. Blank turns it off. The comma is accepted. |
| Type 12, cut 9, undo, redo | Pass. Today reads 12, 4, 12, 4. The cut split one word, so one part stayed. |
| Cut more than today holds, then paste it back | Pass. Today stops at 0, then returns to 12. A second paste of the same words counts as new. |
| Paste 99 words, then 100 | Pass. 99 count. 100 change only the total, also after undo and redo. |
| Move to Darlings and restore, restore a snapshot | Pass. Today returns to what it was. A snapshot leaves it alone. |
| Day ends at 3 am | Pass. 2:59 belongs to the day before and 3:00 to the new day, also across the new year. |
| Cut before 3 am, paste after | Pass. The new day stays at 0 and the old day keeps its number. |
| Undo across midnight during a sprint | Pass with key presses sent by the browser tool. Only the new day's word is removed. |
| Sprint of 49, then 50 | Pass. 49 shows a message. 50 starts. A 100-word paste does not finish it, and the 50th word does, once. |
| End a sprint, or leave the book | Pass. The amount and minutes are shown, on the Bookshelf after leaving. |
| Change Count during a sprint | Pass. The question lists today, the goal, past days and the sprint. Confirming ends the sprint. |
| Goals cannot be saved, two Retries | Pass. The change stays in effect and the message stays in the studio until the second Retry. |
| No book open | Pass. Only Daily goal, Day ends at and Done. |
| Keyboard | Pass with key presses sent by the browser tool. Ctrl+, opens, Tab reaches every control and wraps, arrows move by day, Escape returns to the same place. |
| Click outside | Pass. The valid change is kept. |
| 150% interface size at 780 × 600 | Pass after a fix. The footer tightens, and the counts give way while a save has failed. |
| T2, T3 and T4 checks after the shared changes | Pass for the main cases, not every earlier check. |

Found and fixed while rehearsing: Options read old sprint and save values, and the counter pushed Darlings onto a second line at 150%.

Not tested: the real clipboard and drag and drop (cuts were sent as edit events), daylight saving, real Malayalam input, Windows display scaling, a screen reader, a physical keyboard and native behavior. The Goals image the writer supplied is not in the repository, so the comparison with it is still open. Saving is simulated.

## T6 review results · 24 December 2026

Mockup only. Built-in browser at 780 × 600. Text and keys were sent by the browser tool. Some buttons and starting caret positions were set by script.

**Found** Setup and the studio were separate pages with separate sample books, so no session could run from start to return. `journey.js` now joins them for `#new-writer`, `#my-shelf` and `#return`.

| Check | Result |
|---|---|
| Local links and heading anchors in all Markdown files | Pass. 153 links before this entry, none broken. |
| 41 walkthrough routes and the 3 new ones | Pass. Each opened its state. Every file came from this computer. |
| Explorer: setup, 9 words, Ctrl+S, Bookshelf, reopen, one more word, open NeoFlash again | Pass. 10 words and 10 today, one snapshot, English at the chosen 24 px, and the caret in place. |
| Architect: setup, two chapters and a section in Outline | Pass. Summaries leave the story at 0 words. |
| Architect: 9 words, Ctrl+S, 3 words to Darlings, a book note, goals of 20 and 100, Bookshelf, return | Pass. 6 words, "6 / 100" on the Bookshelf, "6 / 20 today" on return. The note, snapshot and Darling were kept. |
| Restore that Darling after returning | Pass. The text matches and today is 9 again. |
| Rename the book on the Bookshelf (title set by script), then return | Pass. The studio shows the new name. |
| Caret in the middle of a line, then return | Pass in Manuscript. Failed in Outline, then passed after the fix below. |

**Fixed** In Outline and chapter titles, the caret went to the start of the line after changing views, returning or a redraw. This was in the T2 mockup and its checks missed it. Reproduced on `#outline` (position 34 became 0), then passed there, in a chapter title, after undo and in the Architect session.

**Differences between screens** Fonts cannot be changed from the studio, and chapter numbers are written two ways. Both are in [the outstanding choices](walkthrough.md#outstanding-choices).

Not tested: closing a real app, real files, the real clipboard, daylight saving, real Malayalam input, Windows display scaling, a screen reader, a physical keyboard and native behavior. The sample book lives in one browser tab. After the caret fix, all 31 studio routes reopened in their expected state and a Darling was moved and restored again. The other earlier T2–T5 checks were not repeated. No Rust code changed, so native checks were not rerun.

## N1 native results · 24 December 2026

The real app, not a mockup. Approved by the writer on 24 December 2026. NeoFlash 0.5.0 release build on Windows 11, one monitor at its normal scaling. Built with `cargo build --release --locked`: 4,184,576 bytes, SHA-256 `8549C092E26B3AEE1EDCF4D2EC91ED945395E8E824FA2714758636A6A8B85D84`. Settings and files were disposable. Text and keys were sent by a tool, and file names were pasted into the real Windows file dialogs.

**Automated** `./check.ps1` passed 65 tests. Lines: 88.15% overall, document 100%, editor 95.60%, library 98.87%, recovery 100%, shelf 84.21%, main 81.61%. New tests were seen failing first, except the one for opening a recovered draft first, which already passed.

| Check in the app (B2, R1) | Result |
|---|---|
| First start with nothing saved | Pass. An empty Bookshelf with New book. |
| Open two files both named `മഴ.txt` with different text | Pass. Two books, each with its folder. |
| Open a book with Enter held for 1.5 seconds | Pass. No blank lines were typed into it. |
| Edit one, go to the Bookshelf, choose Save | Pass. Only that file changed on disk. |
| Close, start again, open both | Pass. The second one was opened with Locate, as below. |
| Move a file outside NeoFlash, then Locate… | Pass. It kept its place, showed File not found, then opened from the new location. |
| Write a new book, go to the Bookshelf, Save as… | Pass. It was listed after the save, with a long Malayalam name. |
| Remove a missing book | Pass. The list entry went and the moved file stayed. |
| Damage the list while NeoFlash runs, then open and save another file | Pass. The file saved, "Bookshelf not saved" and Retry appeared, and the damaged list was left alone. |
| Put the good list back and choose Retry | Pass. The new book was added once and the removed one stayed removed. |
| Second NeoFlash window | Pass. It shows the list and says it cannot save it. |
| Smallest window | Pass. The shelf scrolls and the questions fit. |

**Found and fixed**

- Autosave could finish while "Save your changes first?" was open, so the question was out of date. It now says the changes are saved and offers Bookshelf. Tested, not seen on screen.
- A long Malayalam title was broken in the middle of a word and its last word was cut off. Titles now shrink, and break only between words or whole letters. Seen failing and then correct on screen.

**Choices made while building**

- The question on leaving a page offers Keep writing or Save. It has no Discard. New still offers to discard.
- Only missing books can be removed from the Bookshelf.

Not tested: real Malayalam keyboard composition, 150% scaling, a screen reader, a physical keyboard, a full disk, macOS and Linux. The tool found no named controls inside the window, so a screen reader probably cannot read the Bookshelf yet. Recovered drafts, unreadable files and Save As beside an existing book were checked by automated tests only.

## N2 native results · 24 December 2026

The real app. Approved by the writer on 24 December 2026. NeoFlash 0.6.0 release build on Windows 11, one monitor at its normal scaling. Built with `cargo build --release --locked`: 4,375,040 bytes, SHA-256 `E0D73E669238E72B5279240073F52FC78B9B75388C28B256AB14A89F8E991C91`. The libraries were made up and written by NEO's own storage code at d01b351, with English and Malayalam text. No real NEO library was opened.

**Automated** `./check.ps1` passed 107 tests. Lines: 89.44% overall, document 100%, editor 95.60%, import 99.45%, library 99.10%, neo 97.42%, recovery 100%, shelf 82.94%, main 81.87%. New tests were seen failing first, except four guards that passed from the start: reading changes nothing, a damaged list count is refused, a second window cannot import, and a held file is tried again.

**How it was tried** The test tool is not allowed to choose a folder in the Windows folder window. So these cases ran in three ways: **window** is the real app window, **dialog** is the real window in a throwaway build that started with the import dialog open, and **code** is the app's own import code run by a temporary test. Neither the throwaway build nor the temporary test was kept.

| Check (B3) | How | Result |
|---|---|---|
| Something blocks the copy's place, then Retry | code | Pass. The reason is shown, nothing is listed, and Retry then succeeds. |
| Import the same library twice | code | Pass. The second became NEO Library 2 and the first did not change. |
| Three copies compared with their originals | tool | Pass. 56, 56 and 206 files and folders are identical. |
| The same copies read with NEO's own code | tool | Pass. "Same in NEO: 5 books, 9 chapters" for each. A changed letter in a test copy was caught. |
| Retry, then Cancel during a 3 GB copy | dialog | Pass. The window kept responding and nothing was left behind. |
| Cancel at 0.3, 1.5 and 3 seconds | code | Pass. Cleaned up within 0.2 seconds each time. |
| Close the window during a copy | dialog | Pass. NeoFlash closed within a second and left nothing behind. |
| Let the 3 GB copy finish | dialog | Pass. Its shelves were listed and its first book was in view with the focus. It took 6 seconds in code. |
| Start again | window | Pass. All shelves returned in NEO's order, with the notes about unshelved and missing books. |
| Read a mixed English and Malayalam book | window | Pass. Typing, Enter, Delete, cut and Ctrl+S changed nothing. |
| Rename a copy's folder | window | Pass. File not found, with Locate…, Remove from Bookshelf and Close. |
| Smallest window | dialog | Pass. The longest message and all buttons fit. |
| Keyboard | window | Pass with key presses sent by the tool. |
| Both originals, before and after everything | tool | Pass. 238 files with the same bytes and times. |

**Found and fixed**

- A chapter beginning with a Malayalam letter stopped the reader. Found by a test.
- Opening a question moved the Bookshelf back to the top, and with several shelves the keyboard's place could be out of view. The shelf now keeps its place and scrolls only as far as needed. Seen wrong and then right on screen.
- Very long folder names could have pushed the import dialog's buttons out of the smallest window. The text now scrolls inside the dialog.

**Choices made while building**

- A folder that is not a NEO library is refused with only Close, because Retry could not help.
- If Cancel comes just after a copy is finished, the copy is listed, not hidden.
- Save as, Save, Undo and Redo are not shown while reading.
- `serde_json` is the one new direct dependency. Adding it offline also moved `indexmap` from 2.15.0 to 2.14.2.

**Known limits**

- If NeoFlash or Windows stops during a copy, a hidden `.neoflash-import-…` folder can remain beside the copies. It is safe to delete.
- The word count while reading includes the chapter names.
- Two copies of the same library look alike except for the name beside each shelf.

Not tested: choosing the library, Change… and Locate… by hand in the Windows folder window, a real NEO library, real OneDrive or iCloud files, a full disk, network drives, 150% scaling, a screen reader, a physical keyboard, macOS and Linux.

## N3 Part 1 native results · 24 December 2026

The real app. Approved by the writer on 24 December 2026. NeoFlash 0.7.0 release build on Windows 11, one monitor at its normal scaling. Built with `cargo build --release --locked`: 4,577,792 bytes, SHA-256 `9ED25FA178A38DCB2DB42B07DD8B3F3AC1FEA40AA153C74C3520F89CE78C924C`. The library was made up, with English and Malayalam text: a small book with footnotes, hidden text and a damaged chapter, and a book of 95,383 words with one chapter of about 20,000. No real NEO library was opened.

**Automated** `./check.ps1` passed 167 tests. Lines: 92.36% overall, chapters 98.62%, document 100%, editor 97.26%, import 99.56%, library 99.10%, markup 99.35%, neo 98.28%, recovery 97.46%, typography 100%, studio 91.47%, shelf 83.39%, main 81.72%.

New tests were seen failing first, with one exception. The tests for writing in the window (Task 6) were written together with its code, so they first failed only because the code did not compile. To make up for that, eight rules were broken on purpose, one at a time. At least one test caught each.

**How it was tried** **window** is the real app window with key presses and clicks sent by the test tool. **code** is a temporary test that was not kept. **tool** is a script. The working copy was made by the app's own import code, not through the Windows folder window.

| Check (W1–W2, L05, S01–S02) | How | Result |
|---|---|---|
| Open a book | window | Pass. It opened at NEO's saved chapter and place. |
| Type mixed English, Malayalam, `&` and `<b>` | window | Pass. Saved as text, and the hidden paragraph, footnote, poetry and alignment stayed. |
| Bold and italic, by selection and for the next words | window | Pass. Undo took the bold away again. |
| Delete a footnote mark | window | Pass. Refused with "This part cannot be changed yet". The comma beside it could be deleted. |
| A damaged chapter | window | Pass. Shown for reading only, and typing changed nothing. |
| Another program changes the open chapter | window | Pass. Both versions are kept, and the other one is the next chapter. |
| A read-only file | window | Pass. Not saved, the chapter stayed open, with Retry and Save as…. |
| End the process with unsaved words, start again | window | Pass. The words, chapter and caret came back, and then saved. |
| Change chapters, F6, Shift+F6, arrows and Enter | window | Pass. The chosen chapter scrolls into view. |
| Smallest window | window | Pass after the repair below. |
| Network connections while running | tool | None seen in one check. |
| Edited copy read with NEO's own code | tool | Pass. All 50 chapters read exactly as saved, including the kept version. |
| Only the edited files differ from the original | tool | Pass. The edited chapters, the new one, `book.json` with its backup, and the mark. |
| NEO saves a chapter, NeoFlash opens it | tool, code | Pass, with its italics. |
| Saved chapters in an editable browser page | tool | Pass. Same bytes, words and footnotes. A test page only: NeoFlash does not display HTML. |
| The original library afterwards | tool | Pass. All 52 files identical to a freshly made one. |

**Long book** Measured by a temporary test, without drawing: opening the book 21 ms, opening the 20,000-word chapter 108 ms, typing 1.5 ms on average and 2.6 ms at worst, undo 104 ms. In the window NeoFlash used 77 MB with that chapter open. The delay on screen was not measured.

**Found and fixed**

- Half-visible lines were drawn past the top and bottom of the page, and pieces of them stayed after a jump. The cause is in the drawing library, so the repair is in `vendor/iced_graphics`. Seen wrong and then right on screen.
- "Not saved" was followed by a path too long to fit, which hid the reason. It now says "This chapter’s file is read-only."

**Choices made while building**

- Words outside any paragraph are shown but protected. Deleting part of a section break removes all of it.
- Bold or Italic with nothing selected applies to the next words. Nothing on screen shows that it is on.
- The other version is kept only if it has words and is not already in the book.
- A chapter that cannot be saved keeps you on it. Closing the window still works once recovery holds the words.
- Save as… in a book writes a plain text file without formatting. The button appears after a failed save, and Ctrl+Shift+S always works.
- The chapter list is always shown. Hiding it belongs to Part 3.

**Known limits**

- A selection cannot yet be moved between chapters, and chapters cannot be added, moved or renamed. That is Part 2.
- Undo on a 20,000-word chapter takes about a tenth of a second.
- The Bookshelf cannot be reached while a chapter cannot be saved. New can discard it.
- The list has no Home or End key.

Not tested: Import…, Change… and Locate… by hand in the Windows folder window, a real NEO library, real Malayalam keyboard composition, a physical keyboard, real cloud files, a full disk, network drives, 150% scaling, a screen reader, macOS and Linux.

## N3 Part 2 native results · 24 December 2026

The real app. Approved by the writer on 24 December 2026. NeoFlash 0.8.0 release build on Windows 11, one monitor at its normal scaling. Built with `cargo build --release --locked`: 4,827,648 bytes, SHA-256 `D09180EAA3C16702388FF1E94774D249728100C72B717C1030CBF6EDFBE27D73`. The library was the same made-up one as in Part 1. No real NEO library was opened.

**Automated** 213 tests pass, and one more runs only for acceptance. Clippy reports nothing. Lines: 92.80% overall, arrange 93.75%, chapters 98.43%, document 100%, editor 97.20%, history 100%, import 99.56%, library 99.10%, markup 99.22%, neo 98.57%, recovery 97.46%, typography 100%, studio 89.59%, shelf 83.04%, main 82.78%. One test makes 500 random edits, splits, joins, moves, additions and titles, then undoes and redoes all of them.

New tests were seen failing first, with one exception: the tests for the undo history itself were written together with its code.

**How it was tried** **window** is the real app window with key presses, clicks and a mouse drag sent by the test tool. **code** is a temporary test that was not kept. **tool** is a script. The working copy was prepared by a script, not by Import….

| Check (E01, E05, E06, L05, W2) | How | Result |
|---|---|---|
| Add all eleven kinds from the keyboard | window | Pass. Contents was unavailable in the book that had one, and was added to the other. The copyright page named the author and year. |
| Titles in English and Malayalam | window | Pass. Saved after a pause. Enter went to the page and added no line. |
| Drag with the mouse, near and far | window | Pass after the repair below. The line shows the place, and the list scrolls at its edges. |
| Let go outside the list | window | Pass. Nothing changed. |
| Alt+Up and Alt+Down | window | Pass. The focus follows the entry, and the page stays. |
| Three Enters at the end and inside a sentence | window | Pass. No `***` is left behind. |
| Backspace at the start joins | window | Pass. One undo splits the chapters again. |
| Join a chapter with a title | window | Pass. Refused with "Clear the title first". |
| Remove entries from the list | window | Pass. Empty ones went. Others were refused with the reason. |
| Undo everything, then redo everything | window | Pass. All chapter files were byte for byte as before, with the same order and titles. `book.json` gained only NEO's own list of removed chapters. |
| Close and start again | window | Pass. Everything was there. Undo starts empty. |
| A read-only `book.json` | window | Pass. Split and move were refused with "Not changed · The book’s chapter list is read-only." Every word stayed on the page. |
| End the process during a split | window, tool | Pass. It ended after the new file was written and before the list was. The old chapter still had every word. NeoFlash and NEO both ignored the extra file. |
| Smallest window, 780 × 480 | window | Pass. All kinds can be reached. |
| Arranged copy read with NEO's own code | tool | Pass. Every listed chapter read exactly as saved. Every name and number equals NeoFlash's. |
| NEO renames and moves chapters, NeoFlash opens the book | tool, window | Pass. |
| The original library afterwards | tool | Pass. All 52 files identical to a freshly made one. |

**Long book** Measured by a temporary test, without drawing, in the book of 95,383 words, 15 times each. Moving an entry: 7 ms, 8 ms at worst. Splitting the 20,000-word chapter: 114 ms, 148 ms at worst. Joining it again: 122 ms, 140 ms at worst.

**Found and fixed** After a drop far down the list, the list jumped back to the chapter on the page. It now stays where the entry was dropped. Seen wrong and then right on screen.

**Choices made while building**

- Enter after a `***` that ends the chapter adds a line, so writing can go on below it. In NEO it does nothing.
- A story chapter is never joined to a page such as About the Author. Backspace does nothing there and gives no reason.
- Splitting in front of a space keeps that space at the start of the new chapter.
- If `book.json` cannot be saved, a typed title stays in its field with Not saved and Retry.
- Two messages are new: "Another program changed this chapter." and "A book keeps at least one entry."

**Known limits**

- Undo goes back one typed letter at a time.
- An app ended during a split can leave a chapter file that is not in the list. Nothing removes it.
- A selection cannot be moved between chapters. The kind of an entry cannot be changed. Chapters with writing cannot be deleted before N6.
- The list has no Home or End key, and cannot be hidden before Part 3.

Not tested by hand: Enter while a real Malayalam keyboard is composing a word, which matters most for the three Enters. Also a held Enter key and Escape during a drag, which the test tool cannot send and only automated tests cover. Import…, Change… and Locate… in the Windows folder window, a real NEO library, a physical keyboard and mouse, real cloud files, a full disk, network drives, 150% scaling, a screen reader, macOS and Linux.

## N3 Part 3 native results · 24 December 2026

The real app. Approved by the writer on 24 December 2026. NeoFlash 0.9.0 release build on Windows 11, one monitor. Built with `cargo build --release --locked`: 5,040,640 bytes, SHA-256 `F14534D14C0B19A218E4170E1D102695C114F2F5595AD2A142EF23EB9269CDEC`. The library was a made-up one. No real NEO library was opened.

**Size and memory** The program is 212,992 bytes larger than 0.8.0 (4,827,648). 0.8.0 was rebuilt from its tag and both were started three times with an empty profile, read after 8 seconds. Working set: 0.8.0 21.9 to 24.5 MB, 0.9.0 23.9 to 24.4 MB. Private memory: 8.6 MB and 9.4 MB. With the made-up 96,000-word book 0.9.0 used 32 MB just after opening it, and 41 MB after the checks below.

**Automated** 245 tests pass, and one more runs only for acceptance. Clippy reports nothing. Lines: 91.38% overall, arrange 93.75%, chapters 98.43%, document 100%, editor 97.20%, history 100%, import 99.56%, library 99.10%, markup 99.22%, menu 95.48%, neo 98.57%, recovery 97.46%, session 98.56%, theme 100%, typography 100%, studio 85.19%, shelf 83.69%, main 82.85%, native_menu 0% (it needs a window). `check.ps1` now holds menu, session and theme to 95%. The three tests added for that cover code that already worked, so they were not seen failing. `chapters::tests::cloud_only_and_linked_chapters_are_refused` sometimes fails when Windows does not make its junction.

**How it was tried** The real app window, with real key presses, mouse clicks and drags sent by the test tool.

| Check | Result |
|---|---|
| Move the caret by hand, exit, start again | Pass. The same chapter opened with the caret where it was left. |
| Exit with Alt+F then X | Pass. |
| Menus by keyboard: File, Format, View and Help | Pass. No menu was left open afterwards. |
| Menus by mouse: View, then Page: Night | Pass. |
| Typography… by keyboard: a size up and down again, then Escape | Pass. The size is saved. |
| Night and Paper | Pass. While typing in Night, the blank list area matches the desk. |
| Chapter list kept open, and opened from the left edge | Pass. |
| In the list that was not kept open: drag a chapter, add one with +, then Ctrl+Z twice | Pass. The order was as before. |
| Quiet typing | Pass. The menu bar, the list and the bar's other words hid, and the text did not move. |
| Read-only chapter file while typing | Pass. "Not saved · This chapter’s file is read-only.", Retry and Save as… stayed in view. |
| Exit while that save was failing, then start again | Pass. The words were in recovery and came back as "Recovered draft" with the caret. After the file was made writable, Ctrl+S saved them. |
| About | Pass. Version 0.9.0. |
| Bookshelf from the File menu | Pass. |
| The copy read with NEO's own code afterwards | Pass. Both edited chapters read, and names and numbers agree. |

**Seen and not changed**

- On the Bookshelf the title bar and menu bar are light above the dark shelves, even when Night is chosen. They follow the page only.
- Exit while a save is failing closes without asking. The words are kept in recovery.
- Once, just after the first start, Down and End did not move the caret. A permission prompt had been on screen. It did not happen on two later tries.

**Not tried by hand** Retry, Minimize, Maximize and a maximized window, Keyboard shortcuts, the Edit menu, Open…, Save as…, Import…, Change… and Locate… in the Windows folder window, flicker as the menu bar hides and shows, a real Malayalam keyboard, a physical keyboard and mouse, a real NEO library, 150% scaling, a screen reader, macOS and Linux.

## N4 Build 1 native results · 24 December 2026

Start a book, first-run setup, title and author, and Options, built as 0.10.0. Built while the writer was away, who asked for no approval stops. The writer has not tried it.

**Size and memory** The program is 5,108,736 bytes, 68,096 more than 0.9.0 (5,040,640). Working set a few seconds after starting with an empty profile: 23.4 to 24.3 MB. Reopening on a small book: 27.2 MB.

**Automated** 282 tests pass, and one more runs only for acceptance. Clippy reports nothing. Lines: 91.40% overall. `check.ps1` now also holds setup and options to 95%.

**How it was tried** The real app window with a disposable home folder. Keys were posted to that window only, and pictures were taken of it. No physical keyboard or mouse was used.

| Check | Result |
|---|---|
| New book on an empty Bookshelf | Pass. Setup opened. |
| Type a name, Tab to Continue, Enter, Enter | Pass. The book opened on Chapter 1 with the caret. |
| File, then Title and author… | Pass. The title is in `book.json` and in the bottom bar. |
| Three Enters, then type | Pass. Chapter 2 was made and saved. |
| Close and start again | Pass. The same chapter opened. |
| File, then Options…, with the library list read-only | Pass. “Options not saved” and Retry. Retry saved once the file could be written. |
| Help, then About | Pass. Version 0.10.0. |
| The new library read with NEO's own code | Pass. `check-neo-copy.js --created`: NEO lists the book, names Chapter 1 and Chapter 2, reads both as saved and changes nothing. |

**Found by trying it, and fixed** The Explorer and Architect labels were black on the dark Bookshelf. The Indic size buttons on the second step were out of sight, so the two sample lines are now side by side.

**Seen and not changed** Once, a thin line showed near the foot of the page behind Options. It did not show on the next try. The text fields in setup are light on the dark Bookshelf.

**Not tried by hand** A failed save during setup, a failed New book, Skip, Escape in setup, Ctrl+N, a Malayalam title or name, a real Malayalam keyboard, the mouse, a window smaller than the default, 150% scaling, a screen reader, opening the library in the NEO app itself, macOS and Linux.

## N4 Build 2 native results · 24 December 2026

Outline, built as 0.11.0 while the writer was away. The writer has not tried it.

**Size and memory** The program is 5,192,704 bytes. 0.10.0 was 5,108,736. Working set with a small book: 25.9 to 27.2 MB.

**Automated** 306 tests pass, and one more runs only for acceptance. Clippy reports nothing. `check.ps1` now also holds ghosts and outline to 95%.

**How it was tried** The real app window with the disposable library from Build 1. Keys were posted to that window only.

| Check | Result |
|---|---|
| View, then Outline | Pass. It opened on the chapter on the page. |
| Tab on a chapter with writing | Pass. Refused, with the reason. |
| Enter, then Tab, twice, with words | Pass. Two sections, each a gray line under `***`, not counted. |
| Type on a gray line | Pass. It became the writer’s own words and was counted. |
| Empty a section’s line and press Backspace again | Pass. Its gray line and `***` left. The written words stayed. |
| Close and start again | Pass. |
| The library read with NEO’s own code | Pass. Three chapters, and nothing changed on reading. |
| A new book for an Architect | Pass. It opened in Outline. |
| Help, then About | Pass. Version 0.11.0. |

**Seen and not changed** A thin light line sometimes shows near the foot of the page behind a window such as Outline or Options. It looks like a drawing fault, and its cause was not found.

**Not tried by hand** Shift+Tab, Ctrl+Z and Ctrl+Y in Outline (keys with modifiers cannot be posted to a window; the tests cover them), the mouse, a long outline, a Malayalam summary, a real Malayalam keyboard, Night, a smaller window, 150% scaling, a screen reader, opening the book in the NEO app itself.

**Differences from NEO** Outline is a window over the page, not a tab. It shows nine lines around the one being written. Enter always adds below. There are no cards, and a pasted list is not split into lines.

## N4 Task 32 native results · 24 December 2026

Setup at first start, and a new book that opens on its title page, as the writer asked. Built after 0.11.0 and not released. The writer has not tried it.

**Build** `neoflash.exe` is 5,201,408 bytes and used about 27 MB just after starting.

**Automated** 311 tests pass, and one more runs only for acceptance. Clippy reports nothing. Lines: 92.15% overall.

**By keys, in the built program with an empty home folder**

| Step | Result |
|---|---|
| First start | Pass. Setup opened over the Bookshelf, with the caret in Author name. |
| A name, Continue, Start writing | Pass. The Bookshelf showed, with New book focused and no book listed. |
| Enter on New book | Pass. The title page opened, with the caret in the title and the author filled in. Setup was not asked. |
| Title with a letter put in before the last one, Tab, subtitle | Pass. The letter went where the caret was. |
| Enter, then words | Pass. The first chapter opened without a heading. |
| View, then Title page, F6, Escape, Enter | Pass. The title page was marked first in the list, and Enter went back to the start of the story. |
| Stop and start again | Pass. Setup did not return, and the chapter opened. |
| NEO's own code reading the library | Pass. It read the title, author and one chapter, and changed nothing. |

**Fixed on the way** Each letter typed in a setup field gave the field the keyboard again, which moves its caret to the end.

**Not tried by hand** Skip and Escape in setup, an Architect's first book, a failed save on the title page, a Malayalam title, a real Malayalam keyboard, the mouse, Night, 150% scaling, a screen reader, opening the library in the NEO app itself, macOS and Linux.

## N4 Task 33 native results · 24 December 2026

A menu bar that NeoFlash draws on Linux, as the writer asked. Built after 0.11.0 and not released. The writer tried it on Linux on 24 December 2026.

**Build** `neoflash.exe` is 5,235,200 bytes. The Linux program, built in Ubuntu 26.04, is 10,677,952 bytes. No dependency was added.

**Automated** On Windows 324 tests pass, and one more runs only for acceptance. Lines: 92.03% overall and 88.58% in `menu_bar.rs`. On Ubuntu 317 tests pass; the others are for Windows only. Clippy reports nothing on either.

**Looked at** Frames drawn in Ubuntu by the program's own renderer: File on the Bookshelf, View on the page, typing, Help in Night, and File over About. The bar hid while typing and the text stayed in place.

**By keys on Windows** Help, then About, opened from the native menu bar of the built program. No second bar was drawn.

**Fixed on the way** Every menu opened at the left edge instead of under its title. The frames showed it, and `each_menu_opens_under_its_title` now tests it.

**By the writer, on their Linux computer** The desktop was not noted.

| Step | Result |
|---|---|
| Alt+F, the arrow keys, Enter on a command | Pass |
| F10 | Pass |
| Alt+F while typing | Pass. No letter was typed. |
| Open… and Import… | Pass. The desktop's file window opened. |
| First start with an empty home folder | Pass. Setup opened. |
| New book | Pass. The title page opened. |

**Reported, and not a fault in this build** Setup and the title page were missing on Linux at first. With an empty home folder the same source showed setup. The likely causes are a program built before Task 32, and a library where setup was already marked as done. All these builds call themselves 0.11.0, so the version does not tell them apart.

**Not tried by hand** Other Linux desktops, a Malayalam keyboard on Linux, and a screen reader. macOS had no menu bar yet; it has [one now](#menu-bar-on-macos--24-december-2026).

## N5 Build 1 native results · 24 December 2026

Words written today, a daily goal, a book goal and the end of a day, built as 0.12.0 while the writer was away, and approved by the writer on 24 December 2026. Not released.

**Build** `neoflash.exe` is 5,302,784 bytes, 67,584 more than before N5. SHA-256 `66FC85D964BAAEE3E925E9C8F195AB7CE56314CFE2A9E088F209A385EE431AFD`. The Linux program is 10,735,936 bytes. With a small book open the Windows program uses 26 MB, as before. No dependency was added.

**Automated** On Windows 375 tests pass, and one more runs only for acceptance. Lines: 92.42% overall and 95.90% in `goals.rs`. In Ubuntu 368 tests pass. Clippy reports nothing on either.

**Long chapter** Measured by a temporary test, without drawing, in a chapter of 20,000 words: 400 keys, three runs each, against the source from before N5. Typing takes 1.4 ms a key in both, 2.7 ms at worst before and 2.6 ms now. Saving takes about 19 ms instead of 14, because the day is written too. Undo of a typed letter takes 7 to 10 ms in both.

**By keys on Windows** The built program, with an empty home folder. Keys were posted to its window.

| Step | Result |
|---|---|
| Setup, New book, title, then four words | Pass. "4 today". |
| Undo of the last letter | Pass. |
| Select all, Cut | Pass. "0 today". |
| Paste, and Paste again | Pass. "4 today", then "7 today": the two pastes met in one word. |
| Undo | Pass. "4 today". |
| File, then Goals…, a wrong goal | Pass. The message showed beside the field and the last goal stayed. |
| Both goals, and Later three times | Pass. "3 am". |
| Typing past the goal | Pass. The counter hid, then came back as "13 / 12 today" in the accent colour. |
| F6 to the counter, Enter, Escape | Pass. |
| Stop and start again | Pass. "4 / 500 today", and both goals were in the files. |
| NEO's own code reading the library | Pass. It read the book and changed nothing. |

**Fixed on the way** Changing only the day's end also wrote a daily goal of 0 into the library.

**Not tried by hand** `Ctrl+,` and `Ctrl+X` as keys, a failed save of a goal, a click outside the window, midnight passing while NeoFlash is open, a daylight saving change, Night, a real Malayalam keyboard while the counter changes, 150% scaling, a screen reader, opening the library in the NEO app itself, macOS, and the running program on Linux.

## N5 Build 2 native results · 24 December 2026

The 30-day chart and table, sprints, counting words or characters, and goal bars on the Bookshelf, built as 0.13.0. The writer has not tried it yet. Not released.

**Build** `neoflash.exe` is 5,387,776 bytes, 84,992 more than 0.12.0. SHA-256 `EEAF9AEDADF51C425F2C1B9B505ACBAB4212E57FFB08B716BB8412A9EC996EEB`. The Linux program is 10,802,880 bytes. With a book of 10,900 words open, the Windows program uses 47 MB, and 0.12.0 uses 47 to 50 MB with the same book. On the Bookshelf at start it uses 24 to 25 MB. No dependency was added.

**Automated** On Windows 427 tests pass, and one more runs only for acceptance. Lines: 93.30% overall. In Ubuntu 420 tests pass. Clippy reports nothing on either. One Ubuntu run during Task 44 failed in one test that opens the recovery folder again; the 12 runs after it and the final run passed.

**Long chapter** Measured by a temporary test, without drawing, in a chapter of about 21,000 English and Malayalam words: 400 keys, three runs each, in turn with 0.12.0. Typing takes 1.7 ms a key in both, and at worst 2.8 ms in both.

**By keys on Windows** The built program, with a disposable home folder and a month of made-up days. Keys were posted to its window.

| Step | Result |
|---|---|
| Two words, then Goals…, and two days back | Pass. "41 today", and "410 words · 10,516 total · Tue, Dec 22". |
| Show as a table, and one row down | Pass. Yesterday was marked in the table and the chart. |
| A sprint of 50, started with Enter | Pass. "5 / 50 sprint" stayed visible while typing. |
| Its end | Pass. "Sprint finished: 50 words in less than a minute." |
| A second sprint, left for the Bookshelf | Pass. "Your sprint in road ended: 2 words in less than a minute." The bar was at 73%. |
| Options, Characters, then Cancel | Pass. Words stayed chosen. |
| Characters again, and accepted, then two more words | Pass. 98 words today became 391 characters, then 400. |
| Stop and start again | Pass. The book opened at its place, with "400 / 500 today" and 43,555 characters. |
| The Bookshelf | Pass. "100% of book goal", because 15,000 is now a goal in characters. |
| NEO's own code reading the library | Pass. It read the book, changed nothing, and kept 21 days, one with its unit. |
| Night at 780 × 480: chart, sprint and Bookshelf | Pass. The sprint row scrolled into view. |

**Known limits** In a window of 780 × 480 the Bookshelf opens scrolled to the book, so the message about a sprint that ended by leaving is out of view. Undo and redo of a step from before a change of Count can leave today a little different.

**Not tried by hand** The running program on Linux, macOS, midnight during a sprint, a failed save of Count, a real Malayalam keyboard, 150% scaling, a screen reader, and opening the library in the NEO app itself.

## Faults reported in 0.13.0 · 24 December 2026

The writer removed the `NeoFlash` books folder to see setup again. NeoFlash opened on a blank page instead. Leaving it asked to save the draft, Save As went behind the window, and NeoFlash could not be closed. All of it was repeated in the built program before the repair.

| Fault | Cause | Repair |
|---|---|---|
| A blank page in place of setup | Recovery comes before setup, and a page of one space from a removed book counted as unsaved work. Before Task 42, a new book made after a blank one could write such a draft. It then came back at every start. | A page without a word that belongs to no book and no file is not kept, not recovered and not asked about. A draft with words is still recovered, and setup follows once it is saved. |
| Save As behind NeoFlash, its message out of reach, and no way to close | None of the system windows had an owner. NeoFlash does not answer while one is open. | `src/dialog.rs` makes them all and gives them NeoFlash's window as owner, so they stay in front of it. |
| "Choose a new filename" when the folder was the problem | One text for every failed save. | The message now says whether the name is taken or the folder cannot be written in. |

**Build** `neoflash.exe` is 5,393,408 bytes. SHA-256 `7A837AE2F27EE224DEA16E2A8201A36A29C4FA0A6ADAC568D6D031DF1577DD93`. It is still 0.13.0, and replaces the one above. Afterwards the writer had Try bilingual sample removed, which makes the program 5,391,360 bytes, with 432 and 423 tests as before.

**Automated** On Windows 432 tests pass, with 93.27% of lines. In Ubuntu 423 pass, and Clippy reports nothing on either. In Ubuntu 2 of 40 repeated runs failed with "Recovery is busy", and none of 40 without the one test that starts a second process, so this is a fault of the tests.

**In the built program** With a blank draft of a removed book, setup came first. With a draft of words, Save As belonged to NeoFlash. Saving in Documents, which Windows protects here, showed Windows' message in front of Save As, and nothing was written. After OK another folder could be chosen, the words were saved, setup followed, and NeoFlash closed.

**Known limits** In a protected folder, Windows' own message says only "File not found. Check the file name and try again." On Linux the owner is not set, and this was not tried there.

## Icon · 24 December 2026

NeoFlash had no icon of its own. The writer asked for one inspired by NEO's nautilus but grander, such as a galaxy in the shape of the shell.

**Design** A shell that grows three times wider with each turn, made of light: a burning gold core, then rose, violet and blue, with chambers of star dust. The last chamber is open, and its wall goes off into stars. NEO's icon is a gold line drawing of a cut shell on dark green. Nothing of it was copied. `tools/make-icon.py` draws ours from mathematics alone.

**Sizes** 256, 64, 48, 40, 32, 24, 20 and 16 pixels are each drawn on their own. The small ones have fewer chambers, heavier walls and no loose stars.

**In the program** `build.rs` writes the icon as a Windows resource and hands it to the linker, so no library was added. The window takes its two icons from the program file, in the sizes for its display. On Linux the window is given 64 pixels.

**Build** `neoflash.exe` is 5,544,960 bytes, 153,600 more than before. Nearly all of that is the 256-pixel picture. SHA-256 `3BD7193CADF5BC497586E6D418FABD40BCAD71B50FB80B1F9E651269DF5097B1`. It is still 0.13.0, and replaces the one above.

**Checks** On Windows 435 tests pass, with 93.22% of lines. In Ubuntu 425 pass. Windows took every size from the built program, and the title bar showed the icon.

**Known limits** The taskbar and Alt+Tab were not looked at. On Linux the icon was not looked at either, and Wayland takes it only from an installed desktop file, which NeoFlash does not have yet. macOS had no icon; it has [one now](#an-app-for-macos--29-december-2026).

## N6 Build 1 native results · 24 December 2026

Snapshots, built as 0.14.0 from Tasks 46 to 50 of the [plan](../superpowers/plans/2026-12-24-neo-preservation.md). The writer has not tried it yet. Not released.

**What it does** Ctrl+S saves and takes a snapshot of the book. The first change of a day keeps the book as the day found it. View, then Snapshots…, shows each version beside the list of its chapters, marks the words that are gone, and restores one chapter or the whole book. A safety snapshot comes first, and one Ctrl+Z takes the restore back. The files are NEO's own, in the book's `snapshots` folder.

**Automated** On Windows 504 tests pass, with 93.44% of lines. In Ubuntu 494 pass, and Clippy reports nothing on either.

**With NEO's own code** `node tools/check-neo-copy.js --snapshots <library> <book> <new folder>` works on a duplicate. It was run twice. In the middle of the walk NEO's code saw which chapters had changed since NeoFlash's snapshot, and took two of its own within one second, which made six versions. After the walk it found nothing changed since NeoFlash's last snapshot and took one, which made nine: five from NeoFlash, one from NEO and three made by hand in NEO's shape. Each time NeoFlash read the same versions as NEO, with the same order, titles, kinds and text in every chapter. With one letter changed in NEO's answer, the comparison failed as it should. NEO's word count needs a browser page, so the numbers of words were not compared.

**By keys in the built program** The book was made up, at 1050 by 780.

| Step | Result |
|---|---|
| Write, then File, Save and take snapshot | "Snapshot taken, 8:35 PM: 2 chapters changed." |
| Change two chapters and open Snapshots… | Those two say Differs from now, the others Same as now |
| Restore This Chapter, then Undo | Only that chapter went back, and Undo returned the newer words |
| Restore Whole Book with the snapshots folder closed to writing | "The safety snapshot could not be taken. Nothing was changed." with the reason. No file changed. |
| Open the folder and choose Retry | The safety snapshot was taken, one chapter left the book and one returned |
| Close NeoFlash and open it again | The restored book at the same place |

**Build** `neoflash.exe` is 5,758,976 bytes, 214,016 more than with the icon. SHA-256 `E76C5CCAC7F214BE9245FC906C0EE64ECC045E4DD396A175022985BEDD645BFF`. Memory was 28 MB after the start and 29 MB after the walk.

**Repaired on the way** The size chosen for Malayalam and other Indic scripts had no effect on the writing page from 0.11.0 to 0.13.0. The page used the English size for both. Undo of a step that changed several chapters took back only the first.

**Known limits**

- Ctrl+S was sent through the menu here, because posted keys cannot hold Ctrl. The key itself is tested in code.
- An earlier version cannot be selected with the mouse. Copy takes the whole chapter that is shown.
- Snapshots cannot be deleted in NeoFlash. NEO still removes its own automatic ones after 30 days when it opens the book.
- No screen reader was used, and Snapshots was not looked at on Linux.
- In Ubuntu 5 of 20 repeated runs failed with "Recovery is busy", and none of 40 without the one test that starts a second process. It is a fault of the tests.

## Menu bar on macOS · 24 December 2026

**Reported** The writer found no menus on a Mac. The drawn bar is for Linux, and the native one was compiled for Windows only, so macOS had neither.

**Built** macOS shows the same commands in its own menu bar, through `muda`, which Windows already uses. About, Options and Quit are in the NeoFlash menu. The bar stays in view while typing. The Keyboard shortcuts window names Command and Option.

**Shortcuts** macOS gives a shortcut to the menu before the window sees it. The menu therefore has them only while the page would take them: not while a field, a chapter name or a button has the keyboard, and not while a word is being put together.

**Repaired on the way** Option with F, E, O, V, W or H was kept for menus that a Mac does not have, so those letters, such as ø, could not be typed on the page.

**Automated** On macOS 499 tests pass, and three more run only for measurement or acceptance. Clippy and the format check report nothing.

**In the built program** Its live menu was read with a debugger, in an empty home folder. Setup, the Bookshelf and a new book each offered their own commands. New, Page: Night and Quit were chosen from the menu, and Command+Q as a key closed the program.

**Checked later** On 25 December 2026 `check.ps1` passed on Windows with this change: 507 tests, 93.47% of lines. The Ubuntu tests passed with Task 51 of N6 on top.

**Not checked** Not tried by hand: typing, Option letters, a Malayalam keyboard, and Quit from the Dock. Letters sent by the debugger did not reach the page, and did not before this change either.

## N6 Build 2 native results · 25 December 2026

Darlings, built as 0.15.0 from Tasks 51 to 55 of the [plan](../superpowers/plans/2026-12-24-neo-preservation.md#build-2--darlings-0150). The writer has not tried it yet. Not released.

**What it does** Ctrl+Shift+D moves the selected passage to Darlings. View, then Darlings, shows them, puts one back where it was or where the writer chooses, and deletes one after a question. Delete in the chapter list removes a chapter that has writing, and its words, Outline lines and notes go to Darlings. Ctrl+Z takes back each of these. The file is NEO's own `darlings.json`.

**Automated** On Windows 573 tests pass, with 93.85% of lines. In Ubuntu 563 pass, and Clippy reports nothing on either.

**With NEO's own code** `node tools/check-neo-copy.js --darlings <library> <book> <new folder>` works on a duplicate. NEO's code read five Darlings, two of them written by NeoFlash, took in one from another device, added one and wrote the list. Every field of the five stayed the same, with NeoFlash's own. For both Darlings that NeoFlash calls certain, NEO finds the same place. NeoFlash reads the two that were added in NEO's shape, one with half an emoji. With one number changed in NEO's answer, the comparison failed as it should. NEO's code for making a Darling from a selection needs a browser page, so it was read and not run.

**By keys in the built program** The book was made up, at 1050 by 780 in Night.

| Step | Result |
|---|---|
| Move ". Meera reache", which begins and ends inside words, then two whole paragraphs with Malayalam | Both left the page and are in the file. Today went from 2 to 0 |
| Close NeoFlash, open it, choose Delete forever, then Ctrl+Z | It asked first with Cancel ready. The Darling left and came back to its place |
| Restore both | The chapter was the same as before both moves, character for character |
| Ctrl+Z twice | Both were in Darlings again |
| Change the wording beside one, then Restore | "Where should this go?", with the passage at the matching half. Enter placed it, and Ctrl+Z took that back |
| Remove the open chapter, then Ctrl+Z | The next chapter came to the page. Undo brought the chapter back as it was |
| Close `darlings.json` to writing and move a passage | "Darlings could not be saved, so the passage stayed on your page." The chapter's file did not change |

**Build** `neoflash.exe` is 5,967,360 bytes, 208,384 more than 0.14.0. SHA-256 `345DDD4A1D4540C193E3F343296C64B40C72DF78C50D95DA79EEF369A3E18632`. Memory was 28 MB after the start and 29 MB after the walk. With a Darling of 20,000 words shown it was 63 MB, and 31 MB after that.

**Repaired on the way** Each has its cause in the [plan](../superpowers/plans/2026-12-24-neo-preservation.md#task-54-remove-a-chapter-that-has-writing). The most serious was found before it was committed: the three Darlings of one removed chapter could have had the same name, and one would have been lost.

**Known limits**

- A removed chapter comes back as a chapter only with Ctrl+Z or from Snapshots, as approved. NeoFlash does not delete its file.
- A chapter with flags from NEO stays, and says so. Notes come with Build 3.
- The menu was chosen by a message to the window, because another program was in front.
- Darlings was not looked at on Linux or on a Mac, and no screen reader was used.

## N6 Build 3 native results · 25 December 2026

Notes, built as 0.16.0 from Tasks 56 to 60 of the [plan](../superpowers/plans/2026-12-24-neo-preservation.md#build-3--notes-0160). Approved by the writer on 25 December 2026. Not released.

**What it does** View, then Notes, opens a page beside the story. The Book has one page, and with Chapter notes pages on in Options each chapter has one. The list on the left shows them all. Notes never count as story words. When a chapter joins another one, its notes go along, and when it leaves the book they go to Darlings. The files are NEO's own.

**Automated** On Windows 633 tests pass, with 94.34% of lines. In Ubuntu 623 pass, and Clippy reports nothing on either.

**With NEO's own code** `node tools/check-neo-copy.js --notes <library> <book> <new folder>` works on a duplicate. NEO's code read the five pages that NeoFlash had saved, wrote one, met a page that had changed, and joined the notes of two chapters. NeoFlash then read every page that NEO left, found the same lines in it, joined the same two pages to the same text, and kept the same words in the same `notes.html.bak`. With one word changed in NEO's answer the comparison failed, for the joined page and for the lines. NEO's way of finding the lines of a page needs a browser, so the tool does that part itself.

**By keys in the built program** The book was made up, in Night, at 1050 by 600 and 1050 by 780. The keyboard list was looked at in 780 by 480.

| Step | Result |
|---|---|
| Write on the page of the book and of three chapters, with italics | Each went into its own file. The story's files did not change |
| Close, open, write around Malayalam and make it italic | Everything was there, and the rest of the page was kept |
| Turn Chapter notes pages off | The pages with notes stayed. A new chapter without notes was not listed |
| Join Chapter 2 to Chapter 1, then Ctrl+Z | Its notes went to the end of Chapter 1's. Undo gave both pages back as they were |
| Restore the whole book, with a newer chapter that has notes, then Ctrl+Z | The question said so. The notes went to Darlings, and undo brought the chapter and its notes back |
| Write on a read-only page and press Escape | "Notes not saved · notes-k2.html is read-only." The page stayed open, and saved by itself when the file could be written again |
| Stop NeoFlash with notes that could not be saved | The next start opened that page with the words and the caret where they were |
| Stop NeoFlash 0.4 seconds after the last letter | The last two words were lost. Notes are saved 2 seconds after a pause and at least every 10 seconds, as chapters are |

**Build** `neoflash.exe` is 6,135,296 bytes, 167,936 more than 0.15.0. SHA-256 `9DDA8E5D513BB2A4B346BC32EDBECBB0D3FB2E02E8416EF5C56B1C3F2D68694C`. Memory was 28 MB after the start and 30 MB after the walk. With 100 chapters of notes it was 39 MB with Notes open, measured with [Task 58](../superpowers/plans/2026-12-24-neo-preservation.md#task-58-the-list-and-a-page-for-each-chapter).

**Known limits**

- Malayalam was put in the file by a script and then edited by keys. Typing it with a real Malayalam keyboard needs a person.
- Sticky notes and placeholders beside Notes, and resizing the list, are not built.
- The menus were chosen by a message to the window, so that nothing went to the program in front.
- Notes was not looked at on Linux or on a Mac, and no screen reader was used.


## N7 Build 1 native results · 29 December 2026

Footnotes, built as 0.17.0 from Tasks 61 to 65 of the [plan](../superpowers/plans/2026-12-25-neo-footnotes-export.md). Approved by the writer on 29 December 2026. Not released.

**What it does** Ctrl+Shift+N adds a footnote, or opens the one beside the caret, in a box under the page. Numbers run through the book. Removing a footnote puts its words in Darlings. A copied or cut passage keeps its footnotes, bold and italics, and Ctrl+Shift+V pastes the words alone. File, then Options, has Footnotes.

**Automated** On Windows 714 tests pass, with 94.49% of lines. In Ubuntu 702 pass, and Clippy reports nothing on either.

**With NEO's own code** `node tools/check-neo-copy.js --footnotes <library> <book> <new folder>` works on a duplicate. On the library left by the walkthrough, NEO's code read all four footnotes that NeoFlash had saved, with their numbers, found each in the exact form its export looks for, and wrote two more. NeoFlash read all six with the same words and numbers. On made-up libraries the tool failed for a mark NEO would lose, and the comparison failed for one altered number. The two marks written for NEO copy the order a browser gives them, because the tool has no browser.

**By keys in the built program** The book was made up, in English and Malayalam, with a dedication and two chapters.

| Step | Result |
|---|---|
| Add footnotes in Chapter 1, then in Chapter 2, then before both | Numbers followed the order of the book |
| Copy a sentence with bold and a footnote to another chapter, then cut and paste it | **Fault found on Windows, fixed.** The bold and the footnote were lost. After the fix both came along, the numbers were counted again, and the clipboard held the words only |
| Stop the program while typing in the box, and close the window while typing in it | The words were in the chapter both times |
| Backspace over a number, then Ctrl+Z | The footnote went to Darlings and came back |
| Ctrl+Shift+V | The words arrived without the footnotes |
| Take a snapshot, remove a footnote, restore the chapter | The footnote was back. Its copy stayed in Darlings, as the question says |
| Move a chapter with footnotes up, remove it, then Ctrl+Z | Numbers were counted again. The removed chapter went to Darlings with its footnotes, and Ctrl+Z brought it back |
| Open a library for reading only | The number was shown. Nothing could be added or changed, and every file stayed the same |
| Turn Footnotes off, close and open | It stayed off |

**The fault** Windows adds its own forms of a copied text when the clipboard closes, and raises the clipboard's number as it does. NeoFlash noted the number before closing, so every paste looked like text from another program. The number is now read after closing. The automated tests gave one fixed number, so they could not see it.

**Seen and left** The Snapshots view numbers each chapter's footnotes from 1, while the book numbers them through. A book for reading only shows the number but cannot open the note (R14).

**Size and memory** The program is 6,263,808 bytes. A test run used 26 to 28 MB.

**Not checked** Malayalam typing in the box with an input method, the mouse, the wheel, macOS, and Linux by hand. R01 to R03 still need a person.

## Task 75: one set of shelves · 29 December 2026

The Bookshelf shows one set of shelves made from every library and the linked text files. Works in Progress and Completed are always there. A shelf’s name can be focused; its actions come with Tasks 76 and 77, so nothing can be moved yet.

- `check.ps1` on Windows: 725 tests passed, 7 ignored, 94.47% line coverage. Ubuntu: 713 passed, 8 ignored. Clippy was clean on both, and the release build for Windows succeeded.
- By keys in the built program, with two made-up libraries and one text file: each name showed once, covers named their library, a long Malayalam shelf name and book title kept whole letters, and the small window wrapped the covers. New book went on Works in Progress in My Library and the other library was unchanged.
- Not checked: a screen reader, live Malayalam input, the mouse, and macOS.

## Task 76: moving books · 29 December 2026

Shift+F10, the Menu key or a right-click on a book or text file offers Mark as completed (on Completed, Return to Works in Progress) and Move to….

- `check.ps1` on Windows: 744 tests passed, 7 ignored, 94.40% line coverage. Ubuntu: 731 passed, 8 ignored. Clippy was clean on both, and the release build for Windows succeeded.
- By keys in the built program, on made-up libraries: a book was completed, offered Return, and moved to a long Malayalam shelf. Its own files were byte for byte unchanged. A text file was completed; the file and the Bookshelf list were unchanged.
- Found and fixed: after Shift+F10 the Windows menu bar also had the keys, and two presses of Enter closed the program. F10 alone still opens the menu.
- The keys were posted to the program’s window, not typed on a keyboard. Not checked: a real keyboard, the right mouse button, NEO reading the changed list (Task 79), a screen reader, live Malayalam input and macOS.

## Task 77: shelves of your own · 29 December 2026

New shelf is in the Bookshelf header and at the end of Move to…. Enter or Shift+F10 on a shelf’s name offers Rename shelf, Move shelf up, Move shelf down and Delete shelf; Works in Progress and Completed offer only the two moves.

- `check.ps1` on Windows: 755 tests passed, 7 ignored, 94.45% line coverage. Ubuntu: 742 passed, 8 ignored. Clippy was clean on both, and the release build for Windows succeeded.
- By keys in the built program, on made-up libraries: a shelf was made, a book moved to it, the shelf moved up and renamed, the order kept after a restart, and the shelf deleted. The book returned to Works in Progress and its files were byte for byte unchanged. Move to… → New shelf made a shelf and moved the book.
- A rename stopped by a read-only library, and finished by doing it again, is covered by a test, not tried by hand.
- Found and fixed: the name box was white in the dark dialog.
- Malayalam was typed into the name box with posted characters. Not checked: live Malayalam input, a real keyboard, the right mouse button, a screen reader and macOS.

## Task 78: dragging books and shelves · 29 December 2026

A cover can be dragged to another shelf, and a shelf by its name to another’s place. The shelf that would take it is outlined.

- `check.ps1` on Windows: 760 tests passed, 7 ignored, 94.42% line coverage. Ubuntu: 747 passed, 8 ignored, on a second run; the first had the known “Recovery is busy” failure in one unrelated test. Clippy was clean on both, and the release build for Windows succeeded.
- With the mouse in the built program, on made-up libraries: a book was dragged to Completed and the Completed shelf to the top. Both were written. A drag ending on the same cover opened nothing, a click still opened the book, and Escape cancelled a drag.
- Not checked: the wheel during a drag, a touchpad, a touch screen and macOS. There is no scrolling at the edges, so a far shelf needs the wheel or Move to….

## Task 79: acceptance of 0.18.0 · 29 December 2026

One combined set of shelves, built as 0.18.0 from Tasks 75 to 79. Approved by the writer on 29 December 2026. Not released.

- `check.ps1` on Windows: 761 tests passed, 7 ignored, 94.42% line coverage. Ubuntu: 748 passed, 8 ignored. Clippy was clean on both, and the release build for Windows succeeded. `neoflash.exe` is 6,396,928 bytes and used 24 to 28 MB of memory on the Bookshelf and the page.
- NEO’s own code (`tools/check-neo-copy.js --shelves`) read the two libraries changed in the walkthrough: every book on exactly one shelf, the new and renamed shelf among them, and nothing changed on reading. It refuses a book listed twice, a book on no shelf and a shelf without an id.
- By keys in the built program, at 780 × 480 and the usual size, with made-up English and Malayalam books: a book below its goal was completed, edited there, returned and still there after a restart; there was already a Completed shelf; two books had one title; a missing linked file showed File not found; a library for reading only said why its book stays; a shelf was made, renamed, moved and deleted.
- Found and fixed: tests on Ubuntu failed now and then with “Recovery is busy”. With one test that starts a second program, 4 of 30 runs failed; without it none. A program being started holds a copy of the lock file for a moment, so Recovery now unlocks when closed. After the fix, 0 of 30 runs failed.
- The keys were posted to the program’s window. Not checked: 150% display scaling, a screen reader, live Malayalam input, a real keyboard and macOS.

## Task 83: acceptance of 0.19.0 · 29 December 2026

Classic covers (R23), built as 0.19.0 from Tasks 80 to 83. Approved by the writer on 29 December 2026. Not released.

- `check.ps1` on Windows: 782 tests passed, 9 ignored, 94.31% line coverage. Ubuntu: 769 passed. Clippy was clean on both, and the release build for Windows succeeded.
- `neoflash.exe` is 6,646,784 bytes, 249,856 more than 0.18.0 (limit 300 KB). 100 covers painted in 48 ms (limit 1 s).
- Memory with 100 made-up books at 100% scale: 25.4 MB in 0.18.0 and 48.5 MB in 0.19.0, about 23 MB more. The budget was 20 MB; the writer accepted 23 MB on 29 December 2026. It grows by about 2.3 MB for every 10 books, because `iced_tiny_skia` keeps its own copy of each picture.
- By keys in the built program, at the usual size and 780 × 480, with made-up English and Malayalam books: New cover on a text file, a book with a long author and a goal bar, and a Malayalam book; the new cover stayed after a restart. A completed text file was renamed on disk and found with Locate…, and kept its shelf and cover. A missing file offered no New cover, and a library for reading only offered nothing to change.
- NEO’s own code (`tools/check-neo-copy.js`) read and wrote back the two books with a chosen cover and kept every cover setting (`--covers`), and found every book of that library on exactly one shelf, unchanged on reading (`--shelves`).
- Not checked: 150% scaling, a screen reader, live Malayalam input, macOS, and hover, click or drag with the real mouse on a pictured cover.

## Task 87: acceptance of 0.20.0 · 29 December 2026

Custom cover pictures (R25), built as 0.20.0 from Tasks 84 to 87. Approved by the writer on 29 December 2026. Not released.

- `check.ps1` on Windows: 805 tests passed, 9 ignored, 94.30% line coverage (`pictures.rs` 96.77%). Ubuntu: 792 passed. Clippy was clean on both, and the release build for Windows succeeded.
- `neoflash.exe` is 7,541,248 bytes, 894,464 more than 0.19.0 (limit 900 KB, so little room is left).
- With 100 made-up books at 100% scale, three runs each: working memory 49.0 to 49.2 MB with painted covers and 49.3 to 49.9 MB with pictures of 1600 by 2400 (limit 10 MB more). All pictures were shown in 1.4 seconds (limit 3 s). While they load, memory peaks at about 126 MB.
- By keys in the built program, with made-up books: a PNG, a JPEG and a WebP were set and replaced; a cancelled file picker changed nothing; a text file named `.png` was refused with the reason; New cover hid the picture; it was still hidden after a restart, and Show your cover art brought it back; Remove cover art asked with Cancel first, and removing it deleted only the copy in the book folder. The Cover… list and the question fit at 780 by 480. A book in a library for reading only showed its picture and offered no change.
- NEO’s own code (`tools/check-neo-copy.js`) read and wrote back the book with a picture, kept every cover setting and read the same picture (`--covers`), and fails when the picture file is gone. `--shelves` passed and changed nothing.
- Not checked: 150% scaling, a screen reader, live Malayalam input, a real keyboard, the real mouse and macOS.

## Task 69: acceptance of 0.21.0 · 29 December 2026

Sticky notes (N02), built as 0.21.0 from Tasks 66 to 69. Approved by the writer on 29 December 2026. Not released.

- `check.ps1` on Windows: 862 tests passed, 10 ignored, 94.42% line coverage. Ubuntu: 849 passed, 11 ignored. Clippy was clean on both, and the release build for Windows succeeded.
- `neoflash.exe` is 7,675,904 bytes, 18,432 more than after Task 68. It used 27 to 28 MB of memory with a made-up book of three chapters.
- By keys in the built program, with a made-up English and Malayalam book: three flags were left and written, and were there after a restart; Go to reached each one with its words; a note was resolved and brought back; a chapter with a flag was joined and undone, and removed and undone; a flag cut from one chapter was pasted twice into another, and undo and redo took and returned the copy and its note; with `stickies.json` read-only the line read “Not saved · stickies.json is read-only.”, and saving again after it was opened kept the note.
- NEO’s own code (`tools/check-neo-copy.js --stickies`) paired the five flags NeoFlash wrote with their notes and found nothing to correct. It then added a note of its own, with its flag, and one from another device; NeoFlash read the same list, showed NEO’s two lines and Malayalam, and listed the note without a flag under “Not on a page”.
- Found and fixed before the check: a flag cut and pasted into another chapter left the old chapter in its note; pasted twice, two flags shared one id; a flag pasted after its note was gone had none.
- Not checked: 150% scaling, a screen reader, live Malayalam input, a real keyboard, the real mouse and macOS. Restoring from a snapshot is covered by tests only.

## Task 74: acceptance of 0.22.0 · 29 December 2026

EPUB and Word export (X02), built as 0.22.0 from Tasks 70 to 74. Approved by the writer on 29 December 2026. Not released. **No EPUB store, EPUB validator or reading device has been tried.**

- `check.ps1` on Windows: 907 tests passed, 12 ignored, 94.67% line coverage. Ubuntu: 893 passed, 13 ignored. Clippy was clean on both, and the release build for Windows succeeded.
- `neoflash.exe` is 7,906,816 bytes, 230,912 more than 0.21.0. It used 25 MB of memory at the Bookshelf with three made-up books, and at most 90 MB while exporting a book of 300,000 words (measured in Task 73).
- Six files, by keys in the built program, from made-up books: a bilingual novel with a part, front pages, a cover and three footnotes; a story of one chapter; and a damaged chapter with unknown formatting, which the page shows as Reading only. `check-export.py` matched the four files of the first two books.
- In the damaged book, `&mdash;`, `&hellip;` and `&amp` without its semicolon are exported as typed, because the page shows them so; a browser would read them as —, … and &. NeoFlash leaves such a chapter Reading only, and NEO does not write these. With the three spelled as read, both files matched.
- M03: the chapter title, the conjuncts and the chillus are the same code points in both files as in the chapter, with three zero width joiners and one non-joiner. The EPUB, shown in the browser pane with the font inside it, forms them as the page does.
- **The Word file looks different on this computer.** Rachana is not installed for Windows: NeoFlash carries its own copy, and the Word file only names the font. Word drew the Malayalam in Kartika, where ന്റെ and സ്ത്രീ are written with a visible chandrakkala. The record of Task 72, “the Malayalam in Rachana”, was the font the file names and not the one drawn. Installing Rachana, or putting the font inside the Word file, would change this; neither was done.
- The chapter list draws Malayalam in another font than the page does, and shows ന്റെ the same way as Kartika. This was so before 0.22.0.
- Word opened all three Word files read-only without showing them: the novel has 9 pages and 3 footnotes.
- Not checked: the save windows of Linux and macOS, a network drive, Controlled folder access refusing a save, live Malayalam input, a real keyboard, the real mouse and macOS.

## Rachana inside the Word file · 29 December 2026

Asked for by the writer after approving 0.22.0. The version is not changed, and nothing is released.

- A Word file of a book with Malayalam, with Rachana chosen, carries the font, hidden the way Word hides the fonts it embeds. The font carries its own copyright and licence text. Other books, and Nirmala UI, carry no font.
- **A fault from Task 72 was found and repaired.** Malayalam was named only as a complex script font, and Word did not treat it as one, so it drew Kartika even where the file held Rachana, and would have done so where Rachana was installed. Indic words are now in runs of their own, marked as complex script; English in the same paragraph keeps its font. Task 72’s “the Malayalam in Rachana” and Task 74’s explanation, that the font was missing from the computer, were both incomplete.
- Word on this computer, without Rachana installed, opened the made-up novel read-only without showing it and saved a PDF: the Malayalam is drawn in the font from the file, with ന്റെ and സ്ത്രീ formed as on the page, bold and italic where marked, and the English in Georgia. The file is 321,862 bytes; before, the same book made about 16,000.
- `check.ps1` on Windows: 910 tests passed, 12 ignored, 94.68% line coverage. Ubuntu: 896 passed. `neoflash.exe` is 7,912,960 bytes.
- Not tried: Word on a Mac, Word for the web, LibreOffice and Google Docs, which may ignore an embedded font.

## An app for macOS · 29 December 2026

**Reported** On a Mac, NeoFlash opened a Terminal window and had no icon.

**Cause** Cargo builds a plain program file. Finder runs such a file in Terminal, and macOS takes an icon only from an app. Nothing made one.

**Built** `tools/make-mac-app.sh` builds the program and puts it in `target/release/NeoFlash.app` with its name, version, icon and the Rachana licence. `tools/make-icon.py` also writes `assets/icon.icns`, the same galaxy with the empty edge that Mac icons have. The other icon files came out byte for byte as before. The program itself and the version are not changed.

**Checks** On macOS 27.3, opened as Finder opens it: it is a foreground app started by the system, with no terminal. The window and the NeoFlash menu, with About, Options, Hide and Quit, are there. macOS draws the icon from the app. The program asks for macOS 11 or later.

**Released** The app was added to the 0.22.0 release as `neoflash-0.22.0-macos-arm64.zip`, 4,777,710 bytes, built from the tag. The program holds no private paths. The app was unzipped from it, its signature was intact, and it opened at the first setup. macOS refuses a downloaded copy until the writer allows it, as expected without an Apple certificate.

**Repaired on the way** The test of an empty Darlings page expected Ctrl on a Mac, where the page rightly says Cmd.

**Known limits** The app is for the processor it is built on. It is signed without an Apple certificate and is not notarized, so another Mac warns before it opens a downloaded copy. It was not tried on an older macOS or an Intel Mac. `check.ps1` was not run, because PowerShell is not on this Mac; the format check, Clippy and the tests were run on their own, without coverage.

## Usability on a Mac · 29 December 2026

**Reported** by the writer: the chapter list vanished while typing though it was kept open; the book's title stood where the chapter's name belongs; the chapter heading was sometimes missing; the name could be reached only with the mouse; and Enter on the title went past the subtitle and author to a page without a heading.

**Causes and repairs** All but the shortcuts were the same on Windows and Linux.

- Quiet writing hid the list without asking whether it is kept open. A list that is kept open now stays.
- NEO shows a lone chapter without a heading and lists it by the book's title, and NeoFlash copied that. **The writer's report replaces that rule.** The only chapter now has its number, its name line and its own label everywhere.
- An export dropped the name of a lone chapter. A name the writer gave is now kept. A lone chapter without a name is still exported without a heading.
- Enter on the title page started the story from any field. It now saves and goes to the next field, and from the author to the first chapter.
- A new, empty chapter starts at its name. Up and Down stop at the name between two pages, and Up, Down, Tab, Shift+Tab and Enter leave it. Left, Right, Page Up, Page Down and the wheel pass it by, as before.
- Save, Undo, New and Open did nothing in the name of a chapter. They work there now, and Save leaves the caret where it was.
- **Found by hand in the built app:** on a Mac, a shortcut also typed its letter in any field, so Cmd+S made “Rain” into “Rains”, and an unused one typed on the page. macOS gives the letter as text, and the fields typed it. One guard above every screen now removes it.
- Messages named Ctrl on a Mac. They now say Cmd.

**Checks** Each repair has a test that was seen failing first. On macOS 27.3: 904 tests passed, 12 ignored; the format check and Clippy were clean. By simulated keys and mouse in the built app, with a made-up book in a disposable folder: the title page field by field, naming the first and an added chapter, typing and deleting with the list kept open, the arrows and Tab in and out of the name, also after a click, and Cmd+S, Cmd+Z and an unused shortcut in the name, on the page and on the title page.

**Not checked** `check.ps1` and coverage, because PowerShell is not on this Mac; Windows and Linux; a real keyboard; and live Malayalam input in the name of a chapter.

**Released** as 0.22.1, for macOS only, on 29 December 2026, on the writer's instruction. All 904 tests passed again at that version. The app from the finished archive was opened with a new, empty folder: Cmd+S typed nothing in the title, and Enter led through the title page to the name of the first chapter.

## The caret in Malayalam fields · 1 January 2027

**Reported** by the writer, with the Mac's own Malayalam transliteration, in the name of a chapter: the caret stood inside the last word instead of after it, and the word being typed covered the end of the word before it.

**Cause** A field counts a letter and its signs as one. `grapheme_position` in iced_graphics counted each sign again, and added up glyphs instead of looking at the text, so it stopped too early, more so with every sign. The caret, the scrolling of a long line and the place of the input method all use it. It is the same on every system, in every field and in other Indic scripts. The page uses other code and was right.

**Repaired** in the vendored copy. The test failed first: in the writer's words the caret was at 287 of 339 pixels, as in the picture. It checks Malayalam, Hindi, mixed and English lines, a combining accent and an emoji.

**Checks** On macOS 27.3: 905 tests passed, 12 ignored; the format check and Clippy were clean. In the built app, with simulated input: the title, the subtitle and the name of a chapter in Malayalam, a click between two words and typing there, and the page.

**Not checked** The Mac's transliteration itself, Windows, Linux and `check.ps1`.

**Seen and left** The word being typed is shown in the system's font and a little lower than the Malayalam beside it, because Iced draws it. Rachana also stands high in the name field.

**Released** as 0.22.2, for macOS only, on 1 January 2027, on the writer's instruction and before the transliteration was tried. All 905 tests passed again at that version, and in the app from the finished archive the caret stood after the writer's words.
