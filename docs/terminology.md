# NeoFlash terminology

Use this register for interface copy, design reviews, help and tests. Hugh’s terms remain searchable in the [parity register](parity.md) and source fixtures. Approval applies only to the rows marked settled. The [design](superpowers/specs/2026-12-23-neoflash-design.md) defines behavior.

| Hugh’s NEO | NeoFlash | Decision and meaning |
|---|---|---|
| NEO | NeoFlash | Settled product name. Retain NEO in attribution and compatibility references. |
| Pantser | Explorer | Settled. Begin on a blank manuscript page. Keep `writingStyle = "pantser"`. |
| Plotter | Architect | Settled. Begin in Outline. Keep `writingStyle = "plotter"`. |
| Blank Page / Outline First in Options | Explorer: blank page / Architect: outline first | Settled with T4. Explanatory labels for the same two choices. Retain “New books open to”. |
| Body typeface | English and Indic | Settled separate font and size controls. “Indic” replaces the prototype’s “Malayalam” selector. Malayalam remains a language name for keyboards, testing and dictionaries. |
| Your name | Author name | Proposed setup copy. Retain Pen name and Anonymous. |
| ← Shelf | ← Bookshelf | Proposed navigation to the whole collection. A shelf remains one named group. |
| + Shelf / + tile | New shelf / New book | Proposed explicit action labels and accessible names. |
| NEO application menu | NeoFlash | Platform convention on macOS. Keep File on Windows. |

## Retained vocabulary

- **Completed** is the shelf of finished books, always shown. It is NeoFlash's own; NEO has no shelf of that name.
- Keep Works in Progress, Import, Manuscript, Notes, Outline, Darlings and Snapshots. A Darling is a passage deliberately set aside. A snapshot is a historical version.
- Keep Goals, Daily goal, Book goal, Day ends at, Sprint, Start sprint, End sprint and Today. “Progress” is the book dialog heading. Count chooses Words or Characters in Options.
- Keep Options, Features, Writing, Language and size and the [twelve feature labels](superpowers/specs/2026-12-23-neoflash-design.md#options--v01). Focus mode dims surrounding prose. Hiding controls while typing is separate.
- Preserve the insertion order and storage mapping from `app/core.js CHAPTER_KINDS`.

| Display | Key |
|---|---|
| Copyright | copyright |
| Dedication | dedication |
| Epigraph | epigraph |
| Contents | contents |
| Prologue | prologue |
| Part | part |
| Chapter | chapter |
| Unnumbered Chapter | unnumbered |
| Epilogue | epilogue |
| Acknowledgments | acknowledgments |
| About the Author | about |

## NeoFlash additions

Approved on 23 December 2026: Open…, Import…, Locate…, Remove from Bookshelf, Make a copy, Finish setup, Untitled, Recovered draft, File not found, Linked text file and Working copy. **Linked text file** identifies a Bookshelf entry that saves to the original text path. **Working copy** identifies an imported NEO library that saves separately. **Remove from Bookshelf** removes a link only. These labels have no upstream storage mapping.

Approved with the N2 plan on 24 December 2026: Change…, Making a copy… and Reading only.

Approved with N2 on 24 December 2026: “Could not read Chapter 1 and 2 more” after Reading only, and “Removing the working copy never deletes its folder.”

Approved with the N3 plan on 24 December 2026: “(other version)” after a chapter title, “Import this library again to write in it”, “This part cannot be changed yet”, Bold and Italic.

Approved with 0.7.0 on 24 December 2026: “Saved · Both versions kept”, “Text file saved without formatting”, “This chapter’s file is read-only.”, “The book’s chapter list is read-only.”, “Reading only · This book has no chapters yet.”, Empty, “Scripts cannot be changed yet.”, “The list of chapters is damaged.”, “This chapter could not be read.”, “This chapter cannot be changed yet.” and “Built from your chapters.”

Approved with the N3 Part 2 plan on 24 December 2026: “Add after 1 · The Ferry”, “Add at the start”, Title, “Clear the title first”, “This chapter has notes and cannot be joined yet” (replaced in 0.16.0), “This entry is not empty” and “Not changed · ” with the reason.

Approved with the N3 Part 3 plan on 24 December 2026: Exit, Cut, Copy, Paste, Select all, Chapters, Minimize, Maximize or restore, Keyboard shortcuts, About NeoFlash, Done, Larger and Smaller.

Approved with 0.8.0 on 24 December 2026: “Another program changed this chapter.” and “A book keeps at least one entry.”

Approved with T2 on 23 December 2026: Keep open, Not saved, Page: Paper, Page: Night, Keep chapters open, Move chapter up and Move chapter down.

Approved with T3 on 23 December 2026: Move to Darlings, Where should this go?, Place here, Save and take snapshot, No longer in the book, Now a section and Notes list.

Approved with T4 on 23 December 2026: Explorer: blank page, Architect: outline first, Count characters instead?, Count words instead?, Add a dictionary, Options not saved, and “Turning this on sends nothing” under Painted covers.

Approved with T5 on 24 December 2026: Each day, Show as a table, Written, Goals not saved, “Enter a whole number, or leave it blank.” and “Choose a target of at least 50.”

Approved with T6 on 24 December 2026: Typography… in the Format menu, and “Chapter 1” rather than “Chapter One”.

Approved with N1 on 24 December 2026: Save your changes first?, Save this draft first?, Your changes are saved, Keep writing, Bookshelf not saved, Retry, “This window cannot save the Bookshelf” and “Removing the book never deletes the file.”

Approved with the R24 design, built in 0.18.0 and approved with it on 29 December 2026: New shelf, Rename shelf, Move shelf up, Move shelf down, Delete shelf, Mark as completed, Return to Works in Progress and Move to…. NeoFlash’s Delete shelf sends the books to Works in Progress.

Approved with the R23 design, built in 0.19.0: **New cover**. It gives the book or text file its next painted cover.

Approved with the R25 design, built in 0.20.0: **Cover…**, **Set cover art…** (**Replace cover art…** when the book has one), **Show your cover art** and **Remove cover art**. Removing asks “Deletes the image from the book folder. Your own file is not touched.” On a book with a picture, **New cover** hides it and keeps the file.

Introduced with R01 on 29 December 2026, pending walkthrough. “Save text copy…” keeps the recovered draft available for Retry. “Discard draft…” asks for confirmation before removing the recovery copy and leaving for the Bookshelf.

Introduced with R03 on 29 December 2026, tried by keys in the 0.17.0 walkthrough. The writer approved 0.17.0, which has it, on 29 December 2026. It is also in the keyboard list. “Paste as plain text” (Ctrl+Shift+V, Command+Shift+V on macOS) inserts the words without styles or footnotes. Edit offers this choice while a rich copy is available.

Added in 0.10.0 while the writer was away, not yet approved: My Library, Title and author…, Title, Author, The book was not made, and the messages that a library or book could not be made. The setup words are the walkthrough’s.

Added after 0.11.0 to follow NEO, not yet approved: Title page. Subtitle (optional) is NEO's own. Title and author… is no longer used.

Added in 0.11.0 while the writer was away, not yet approved: Outline, Close, What this chapter is about, What happens here, the Outline hint, The first line has to be a chapter, and Only an empty chapter can become a section.

Added in 0.12.0 with the approved N5 plan: Goals…, Daily goal, Book goal, Day ends at, Today, Earlier, Later, midnight, noon, 3 am, 3 pm and Goals not saved. “total words”, “today” and “of book goal” are from the approved Goals design, and so are “Daily goal stays 250.” and “Book goal is still off.”

Added in 0.13.0 with the approved plan of N5 Build 2: Written over the last 30 days, Hide the table, and the messages that a sprint finished or ended. Total, Sprint, Start sprint, End sprint, Count, Words, Characters, “Count characters instead?” and “Count words instead?” are the walkthrough’s words.

Added to 0.13.0 with the repair of Save As, not yet approved: “A file with this name is already there. Choose Save As and a new filename.” and “NeoFlash cannot write in this folder. Choose Save As and another folder.”, which also names Controlled folder access.

Added in 0.14.0 with the approved N6 plan: Snapshots…, Earlier version, Today, Yesterday, Taken by you, Start of the day, Before a restore, The whole book, Same as now, Differs from now, Restore This Chapter, Restore Whole Book and “This version cannot be read.”

Added in 0.15.0 with the approved N6 plan: Darlings in View, Remove, “Remove this chapter?”, “Its words go to Darlings.”, “Its Outline lines go to Darlings.”, “Its notes go to Darlings.”, “Chapter removed. Its words are in Darlings. Ctrl+Z brings it back.” and “This chapter has flags from NEO and cannot be removed yet.” Added while building and not yet approved: “Remove this page?”, “Deleted Chapter 2”, “Outline for Chapter 2” and “Notes for Chapter 2” in the list, “Move a chapter in the list, or remove it”, and the other messages listed under Tasks 53 and 54 of the [plan](superpowers/plans/2026-12-24-neo-preservation.md#task-53-the-darlings-page-restore-and-delete-forever).

Added in 0.16.0: the labels of Notes are approved in the [plan](superpowers/plans/2026-12-24-neo-preservation.md#build-3--notes-0160). Approved with 0.16.0 on 25 December 2026: “The chapter you’re writing” in the Notes list. “Notes list” is also an item in View. Also approved with it: “This chapter has notes. Remove it in the chapter list.” in the Outline, “Other notes, Outline summaries and Darlings stay as they are.” in the restore question, “Not changed · Chapter 1: These notes cannot be read.” with the name of the chapter, and “The chapter is back. Its notes are still on the other page too, because that page could not be saved.” “F6, in Notes” with “Go between the list and the page” in Keyboard shortcuts is approved too.

Added after 0.16.0 with the approved N7 plan: **Footnotes** in Options, **Footnote** in Edit, “Footnote 3” and “Enter to go back” at the box, and the messages in the [plan](superpowers/plans/2026-12-25-neo-footnotes-export.md).

Added with Task 67, from the same plan: **Sticky note** in Edit (Ctrl+Shift+X) and at the box, “What needs doing here?” in an empty box, “Enter to go back”, “Sticky note removed. Ctrl+Z brings it back.” Added while building and not yet approved: “2 sticky notes removed. Ctrl+Z brings them back.”, “A sticky note goes into the story. Click into a line of it first.” and “Leave a sticky note, or open the one beside the caret” in Keyboard shortcuts.

Added with Task 68, from the same plan: **Sticky notes** in View and at the head of its screen, **Go to**, **Resolve**, **Close** and “Not on a page”. Added while building and not yet approved: “Enter goes to the flag. Delete resolves the note.”, “No sticky notes. Press Ctrl+Shift+X on the page to leave one.”, “It is back.” after an undo there, “In a paragraph that NeoFlash cannot change.” under such a note, and “This chapter has Outline lines and cannot be joined yet.” in place of the message that also named flags. “This chapter has flags from NEO and cannot be removed yet.” is gone. Task 69 added no labels.

Added with Task 73, from the same plan: **Export as EPUB…** and **Export as Word…** in File, “Exported: ” with the filename, “Not exported · ” with the reason, and “There’s nothing in this book to export yet.” Added while building and not yet approved, each after “Not exported · ”: “NeoFlash cannot write in this folder. Choose another folder.”, “That folder is inside a library. Choose another folder.”, “(filename) is already there. Choose it in the window to replace it.”, “Close (filename) in the other program and try again.” (in the plan) and “The export stopped unexpectedly.”

## Compatibility rule

Translate labels at the presentation boundary. Preserve `authorName`, `penNames`, `fonts`, `features`, `countUnit` (`words` or `chars`), `dailyGoal`, `dayEndsAt`, `wordGoal` and `dailyCounts`. Keep unknown values round-trippable. Never rewrite a writer’s prose, titles, names or shelf names to match UI vocabulary. Verify both directions against `index.html`, `app/shelf.js`, `app/options.js`, `app/core.js` and `app/editor.js` when updating the reference.
