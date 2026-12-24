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
- Notes and Darlings are shown but unavailable until T3.
- The menus are drawn in the page. The Rust app will use its own native controls.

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
