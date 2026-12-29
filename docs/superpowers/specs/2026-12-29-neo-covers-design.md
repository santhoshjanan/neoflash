# R23: Classic covers of our own

**Status** Written on 29 December 2026 for [R23](../../review-register.md#bookshelf-queue-after-task-64). The writer chose the approach and kept all eight styles. **Approved** by the writer on 29 December 2026. The [plan](../plans/2026-12-29-neo-covers.md) follows.

## Intent

Every book on the Bookshelf gets its own picture, painted on this computer, so books are told apart at a glance. Today each has one of five flat colours and its title.

## Approaches

| Way | Trade-off | Choice |
|---|---|---|
| Paint each cover ourselves, from the book's identity, as NEO does | The most code, and picture support in the interface library | **Picked** |
| Vector drawing | No soft light or grain; another drawing component | Not picked |
| Stripes and blocks over today's colours | Very light; covers look alike | Not picked |

The writer then asked for artwork of our own, not NEO's. So NEO's method is followed and none of its art is used. A book looks different in the two programs.

## The covers

- **Eight styles:** Monsoon, Backwater, Kolam, Palm, Lamp, Hills, Galaxy and Weave. The [sketch](../../design/cover-styles.html) sets the look of each. The program paints them in Rust, so fine detail may differ.
- **One book, one cover.** A seed picks the style, colours and shapes. The same seed always paints the same picture, on every system.
- **Grain**, and a darker band behind the title and the foot. White words must reach a contrast of 4.5 to 1 on every style, whatever the seed.
- **Words**, from the top: title, then the author where the book has one. At the foot: File not found, the library or folder name where it is shown today, and the goal bar. Titles keep today's lettering: Georgia, or Rachana for Malayalam and other Indic titles. The names of the styles are not shown.
- **A missing file** stays plain grey. The New book tile does not change. Focus keeps its gold border.

## New cover

- **New cover** joins the actions on a book (Shift+F10, Apps key or right click). It takes the next cover at once, and the focus stays on the book. It can be taken again and again. There is no step back.
- A library that is for reading only does not offer it, as with moving books.

## What is kept, and where

- **A book of a working copy:** the seed is the book's own id until New cover is chosen. Then it is saved in that book's `book.json` as `neoflashCover`. NEO's `coverSeed`, `coverImage`, `coverMode`, `coverArt` and picture files are never changed, so NEO's cover stays as it was.
- **A linked text file:** the seed is its path until New cover is chosen or the file is found again with Locate…. It is then kept in NeoFlash's own shelf note. The text file is not touched.
- So a cover stays through a new title, a move between shelves, a restart and Locate….
- A failed save keeps the old cover and says so.

## Weight and speed

- Pictures are painted at the size the screen shows, away from the typing thread. The plain colour shows until a picture is ready.
- Turning on pictures in the interface library adds the `image` crate, without its file formats, and `kamadak-exif`, which the interface library asks for beside it.
- **Budget**, measured with 100 books at 100% scale: under 20 MB more memory, under 1 second to paint all covers, and under 300 KB more program. A miss is reported before acceptance.

## Not in this work

- NEO's art, fonts and title layouts.
- A writer's own pictures (R25). Until then, a book with a picture in NEO shows our cover here, and its picture stays in the book folder.
- AI covers. The writer wants them later; they are [R26](../../review-register.md#bookshelf-queue-after-task-64).

## Version

0.19.0. Sticky notes move to 0.20.0 and EPUB and Word to 0.21.0. Task numbers 66–74 stay.

## Left to the plan

How the painter is divided into files, the random number steps, the exact colours and sizes, the cache, and the tests. NEO's own code must still read a book after New cover, with its cover settings unchanged.
