# R25: the writer's own cover pictures

**Status** Written on 29 December 2026 for [R25](../../review-register.md#bookshelf-queue-after-task-64). The writer chose approach A ("Yes, use approach A"). **Approved** by the writer on 29 December 2026. The [plan](../plans/2026-12-29-neo-custom-covers.md) follows.

## Intent

A book that has a picture in NEO shows that picture on NeoFlash's Bookshelf. The writer can set, replace and remove it. Today NeoFlash paints its own cover and ignores the picture.

## Approaches

| Way | Trade-off | Choice |
|---|---|---|
| Rust picture readers for PNG, JPEG and WebP | New packages; a bigger program | **Picked** |
| Windows' own readers | Windows only; WebP may depend on the computer | Not picked |
| PNG only | No JPEG | Not picked |

## What the writer sees

- A book with a picture shows it, filling the cover and trimmed at the edges. As in NEO, no title or author is written over it. The library name, the goal bar and the focus border still show. The book's title is still what keys and tooltips say.
- A book's actions gain **Cover…**, as NEO gathers these choices. It offers, as they apply:
  - **Set cover art…** or **Replace cover art…**
  - **New cover**, which moves here from the first list
  - **Show your cover art**, when the picture is hidden
  - **Remove cover art**, which asks first
- **New cover** on a book that shows a picture hides the picture and shows a painted cover. The picture is kept, and **Show your cover art** brings it back.
- A picture that is missing, damaged or too large shows the painted cover instead. When the writer chooses such a file, NeoFlash says why and changes nothing.

## What is kept, and where

As NEO does it, so that both programs show the same picture:

- **Set and replace** copy the chosen file into the book's folder as `cover-<time>.png`, `.jpg` or `.webp`, then set `coverImage` and `coverMode: "image"` in `book.json`. Older `cover-<number>.*` files are removed only after the list is saved. `book.json.bak` is written first.
- **Remove** clears `coverImage`, saves the list, then deletes the `cover-<number>.*` files. It deletes the copy in the book's folder, never the file the writer chose.
- **Hiding** sets `coverMode: "abstract"`. **Show your cover art** sets `"image"`.
- R23 never changed these settings. R25 changes them only for the actions above.
- A library that is for reading only shows pictures and offers no changes.

## Limits and safety

- Types: PNG, JPEG and WebP, told by their contents as well as their names.
- A file over 30 MB, or over 40 million pixels, is refused before it is unpacked.
- A picture is shrunk to the size the screen shows, away from the typing thread. Only the small copy stays in memory.
- A picture name in `book.json` that points outside the book's folder is ignored.

## Weight and speed

The first task measures, before anything is built on it, and stops if a limit is missed:

- under 900 KB more program than 0.19.0's 6,646,784 bytes (700 KB at first; the writer raised it on 29 December 2026, after Task 84 measured 873 KB, to keep all three types);
- with 100 books that all have a 1600 × 2400 JPEG: under 10 MB more memory on the Bookshelf than the same 100 painted, and all pictures shown within 3 seconds, with the Bookshelf usable meanwhile.

The new packages are named, with their sizes, and the writer is asked before they are downloaded.

## Not in this work

- Dragging a picture onto a book.
- Pictures for linked text files. NEO has none.
- **Save cover as image…**, NEO's painted covers and AI covers ([R26](../../review-register.md#bookshelf-queue-after-task-64)).
- A cache of small copies on disk. It is added only if the 3 seconds are missed.

## Version

0.20.0. Sticky notes move to 0.21.0 and EPUB and Word to 0.22.0. Task numbers 66–74 stay; R25's tasks start at 84.

## Left to the plan

How the files are divided, the reader library's settings, the exact wording of refusals, and the tests. NEO's own code must read a book after each change and keep what NeoFlash wrote.
