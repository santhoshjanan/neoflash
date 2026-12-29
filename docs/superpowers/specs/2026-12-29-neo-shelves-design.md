# Shelves and Completed: design

**Status** Written on 29 December 2026 for [R24](../../review-register.md#bookshelf-queue-after-task-64). **Approved** by the writer on 29 December 2026, with its labels.

## What and why

The writer chose the Bookshelf work after approving 0.17.0, and then "One combined set" of shelves. Finished books should get out of the way of the ones being written (our reading, not the writer's words).

Today the Bookshelf shows a shelf of linked text files named Works in Progress, followed by every shelf of every library. Two or more shelves can carry the same name, and no book can be moved.

## Approaches

| Way | Gains | Costs |
|---|---|---|
| **One combined set** (chosen) | One Works in Progress and one Completed. The shelf stays short | NeoFlash has to match shelves across libraries and remember their order |
| A separate section for each library | Close to today, and close to each library's own list | Each section gets its own Completed, and names repeat |

## Shelves

- The Bookshelf shows one set. **Works in Progress** and **Completed** are always there, even when empty. The writer's own shelves come with them.
- Shelves with exactly the same name, from any library or pen name, are shown as one. Books are listed library by library, each in that library's order, with linked text files first.
- When more than one library is open, a cover names its library in small type.
- Works in Progress and Completed cannot be renamed or deleted. Every shelf can be moved up or down.
- A shelf that NEO has bound into one book stays as its own shelf. Its name and books cannot be changed here.
- A library whose first shelf was named in another language keeps that name, as a shelf of its own.
- **New shelf** and **Rename shelf** refuse an empty name and a name already in use.
- **New book** always puts the book on Works in Progress, wherever that shelf stands.

## Actions

| On | Actions |
|---|---|
| A book or text file on Works in Progress or a shelf of yours | **Mark as completed**, **Move to…** |
| One on Completed | **Return to Works in Progress**, **Move to…** |
| A shelf of yours | **Rename shelf**, **Move shelf up**, **Move shelf down**, **Delete shelf** |
| Works in Progress, Completed | **Move shelf up**, **Move shelf down** |
| The header | **New shelf** |

- **Keys** With a book or a shelf name focused, Shift+F10 or the Menu key opens its actions. Right-click opens the same. A line under a focused item says so. Tab reaches shelf names as well as books.
- **Drag** A book can be dragged to another shelf, and a shelf by its name.
- **Move to…** lists every shelf but the one the book is on, and ends with New shelf.
- **Delete shelf** asks first. Its books go to Works in Progress. Nothing is removed from disk.
- Only the writer moves a book. Reaching or changing a goal never does.
- There is no undo key on the Bookshelf. Moving the book back does the same.

## Storage

- **A book in a library** is moved in that library's own `library.json`, in NEO's format, so NEO shows the same shelf. If the library has no shelf of that name for the book's pen name, one is added. Everything else in the file is kept.
- **A linked text file** has its shelf remembered in a new small file of NeoFlash's, beside the Bookshelf list. The list itself keeps its format, so older versions still read it.
- The same new file holds the order of the combined shelves and any shelf of yours that has no books.
- Renaming or deleting a shelf changes each library that has it.
- Books never move between libraries. Nothing inside a book changes: its text, cover, history and place stay.
- The original NEO library is never touched. Only the working copy and My Library are written.

## When something goes wrong

- One move writes one file, replaced whole. After a failure or a power cut the book is on the old shelf or the new one, and listed once.
- A rename or delete that reaches only some libraries says which were not changed. Both names show until it is done again.
- A library that cannot be written, such as one for Reading only, keeps its shelves as they are. Its actions say why.
- A damaged shelf file of NeoFlash's is left alone. Linked files show on Works in Progress and the Bookshelf says so.
- A missing linked file keeps its shelf and can still be moved.

## Not in this step

Classic covers (R23), cover pictures (R25), painted covers (R26), pen names, binding a shelf, anthologies, moving books between libraries, and changing the order of books within a shelf.

## Left to the builder

Module and file names, the new file's layout, spacing and the look of the small library name, all following the current Bookshelf.

## New labels for approval

Completed, New shelf, Mark as completed, Move to…, Return to Works in Progress, Rename shelf, Move shelf up, Move shelf down, Delete shelf.

## Acceptance

On copies of made-up libraries, by keys in the built program:

- Complete a book that is below its goal, edit it while completed, return it and restart. Its cover, history, place and linked path stay the same.
- A library that already has a Completed shelf, two books with the same title, a missing linked file, and a write that is stopped half way.
- NEO's own code reads each changed `library.json` and finds every book on one shelf.
