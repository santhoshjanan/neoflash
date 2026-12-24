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

## Choices made while building T1

These fill gaps in the approved description. The writer approved them on 23 December 2026.

- Leaving a recovered draft offers Save as… or Keep writing. There is no Discard on this screen.
- When setup was postponed by a recovery, its last button reads Finish setup and leads to the Bookshelf instead of a new book.
- Same-titled books show the nearest folder name, or a longer path when those match too.

## Labels approved on 23 December 2026

Open…, Import…, Locate…, Remove from Bookshelf, Make a copy, Finish setup, Untitled, Recovered draft, File not found, Linked text file and Working copy.

## Not covered

- Conflicting or unreadable recovery files, and a second running copy of NeoFlash (R1).
- A Bookshelf catalogue that cannot be saved (N1).
- Painted covers C1–C5. They remain a proposal with their own review.
- Night and Paper variants, 150% system scaling, and real Malayalam input.
