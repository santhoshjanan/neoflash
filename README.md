# NeoFlash

<img src="assets/icon.png" width="128" alt="The NeoFlash icon: a galaxy in the shape of a nautilus shell">

**[Download NeoFlash 0.22.1](https://github.com/santhoshjanan/neoflash/releases/tag/v0.22.1)**, the latest release, for macOS · **[NeoFlash 0.22.0](https://github.com/santhoshjanan/neoflash/releases/tag/v0.22.0)** for Windows and Linux · [All releases](https://github.com/santhoshjanan/neoflash/releases)

[Delivery process](docs/superpowers/README.md) · [Desktop design](docs/superpowers/specs/2026-12-23-neoflash-design.md) · [Implementation plan](docs/superpowers/plans/2026-12-23-neoflash.md) · [Terminology](docs/terminology.md)

A native writing prototype for English and Malayalam, on Windows, macOS and Linux. Rust, Iced 0.14, cosmic-text and the tiny-skia software renderer. No embedded browser.

NeoFlash follows [NEO](https://github.com/hughhowey/neo), the distraction-free word processor for authors by novelist Hugh Howey. The way it works for a writer is his design. See [Thanks to Hugh Howey and NEO](#thanks-to-hugh-howey-and-neo).

![A chapter in English and Malayalam in NeoFlash on Windows](docs/preview.png)

## Why NeoFlash

> My personal reason is simple. Electron, NEO's platform, is bulky and as heavy as a black hole. I want something that is light as a feather!

That is about the platform, not about NEO, whose ideas are the reason NeoFlash exists. NEO starts from a simple idea: you are writing a book, so everything else should stay out of the way. NeoFlash keeps that idea and builds it again as a native program, with English and Malayalam as equals from the first day.

- **Light as a feather.** NeoFlash is written in Rust and has no browser inside. The whole Windows program is one file of less than 6 MB.
- **Every script deserves a good page.** A novelist may use English and Malayalam in one sentence. Each script has its own font and size, and typing Malayalam should feel as natural as typing English.
- **Your words are yours.** Manuscripts stay on your computer, in files that other programs can read. There is no account, and NeoFlash needs no network to work.
- **Nothing you wrote should be lost.** Work is saved as you write and recovered after a crash. Original NEO libraries are never changed. When NeoFlash cannot do something safely, it refuses and says why.
- **Follow NEO, and differ with a reason.** NEO's behavior is the starting point, and its changes are reviewed. Differences are deliberate and written down.

## Try it

Run `target\release\neoflash.exe` or build with `cargo run --locked --release`. Choose **New book** on the Bookshelf to start a book. Choose the English and Indic fonts independently in **Format**, then **Typography…**. Both sizes and font choices are saved locally in `%LOCALAPPDATA%\NeoFlash\typography.cfg` when recovery storage is available. They never change the manuscript.

On a Mac with Apple silicon, [download the app](https://github.com/santhoshjanan/neoflash/releases/tag/v0.22.1), or run `tools/make-mac-app.sh` to build it. The script makes `target/release/NeoFlash.app`, which opens as an app of its own, with its icon. Drag it to Applications to keep it. Do not open the plain `neoflash` file beside it: Finder runs a program file that is not in an app in Terminal. The app has no Apple certificate, so macOS blocks a downloaded copy the first time. Try to open it once, then choose **Open Anyway** in System Settings, under Privacy & Security.

## Shelves in 0.18.0

- One set of shelves for every library, with **Works in Progress** and **Completed**. Mark a book as completed, move it, or drag it; make, rename, reorder and delete shelves. How to use them is under the Bookshelf below.
- NEO reads the changed library, with each book on one shelf.

## EPUB and Word in 0.22.0

- With a book open on its page, File has **Export as EPUB…** and **Export as Word…** (Alt, F, then E or W).
- The file has the title page, the front pages, parts and chapters, and footnotes as real footnotes. Flags and Outline lines are left out. An EPUB has the cover.
- The window opens in the folder of the last export, and the first time in `NeoFlash` in your home folder. A file is never written inside a library.
- An EPUB or Word file of a book with Malayalam carries Rachana inside it, so it need not be installed. A Word file of such a book is about 300 KB larger. With Nirmala UI chosen instead, the Word file only names it.
- No EPUB store or reading device has been tried. Text files cannot be exported.

## Sticky notes in 0.21.0

- Ctrl+Shift+X leaves a flag at the caret and opens its note in a box under the page. Beside a flag it opens that note. Enter or Escape goes back, and Shift+Enter adds a line.
- Backspace over a flag removes it with its note, and Ctrl+Z brings both back. A cut flag keeps its note, and pasting puts it back. A copy leaves the flag where it is. A cut flag pasted twice gets a second note with the same words.
- Notes are in NEO's `stickies.json` beside the book. They are never counted as words.
- View, then **Sticky notes**, lists them in the order of the book, each with its chapter and the words around its flag. Enter goes to the flag, Delete resolves the note, Ctrl+Z brings it back and Escape returns to the page. A note whose flag is on no page is under “Not on a page”.
- The chapter list shows ⚑ after a chapter with a flag. Such a chapter can be joined, folded or removed like any other.

## Footnotes in 0.17.0

- Ctrl+Shift+N adds a footnote at the caret, or opens the one beside it, in a box under the page. Enter or Escape goes back.
- Numbers run through the book and are counted again when text or chapters move. Footnotes are not counted as words.
- Backspace over a number removes the footnote. Its words go to Darlings, and Ctrl+Z brings it back.
- A copied or cut passage keeps its footnotes, bold and italics inside NeoFlash. Other programs get the words alone. Ctrl+Shift+V pastes the words alone.
- File, then **Options…**, has **Footnotes**. Turning it off hides no footnote.
- Footnotes are in NEO's format, and each program reads the other's. Text files have no footnotes.

## Notes in 0.16.0

- View, then **Notes**, opens a page beside the story for anything worth remembering. Escape goes back to the story. Notes are saved by themselves and never count as story words.
- File, then **Options…**, has **Chapter notes pages**: a page for each chapter, beside the book's own. Turning it off hides no notes.
- F6 goes between the list and the page. The arrow keys move in the list, and Enter opens.
- When a chapter joins the one above, its notes go along. When it leaves the book, they go to Darlings. Ctrl+Z takes both back.
- Notes are in NEO's format, and each program reads the other's. If another program changed the same page, both versions are kept. Text files have no notes.

## Darlings in 0.15.0

- When a passage you love no longer fits, select it and press Ctrl+Shift+D. It leaves the page and waits in Darlings.
- View, then **Darlings**, shows them. **Restore** puts one back exactly where it was. If the wording there has changed, NeoFlash asks where it should go. **Delete forever** asks first.
- Delete in the chapter list now also removes a chapter that has writing, after a question. Its words, Outline lines and notes go to Darlings.
- Ctrl+Z takes back each of these. Darlings are in NEO's format, and each program reads the other's. Text files have no Darlings.

## Snapshots in 0.14.0

- Ctrl+S saves and takes a snapshot of the whole book. The first change of a day also keeps the book as the day found it.
- View, then **Snapshots…**, shows the book as it was. Words that are gone since are underlined. Arrow keys and Tab move, and Escape returns to the page.
- **Restore This Chapter** and **Restore Whole Book** ask first, and keep the book as it is now in a snapshot of its own. Ctrl+Z takes a restore back.
- Snapshots are in NEO's format, and each program reads the other's. NeoFlash never deletes one. Text files have no snapshots.

## Goals and sprints in 0.13.0

- **Goals…** opens on a chart of the last 30 days: what you wrote each day, and the total. The arrow keys move by day, and **Show as a table** gives the same as numbers.
- A sprint counts toward a target of its own, 500 words at first. Start it in **Goals…**. The footer shows it while you type and says when you reach the target. Leaving the book ends it.
- File, then **Options…**, has **Count**: words or characters. Characters are counted as NEO counts them, without spaces. Past days keep the unit they were counted in.
- A book with a goal has a thin bar on its cover that shows how far it is.

## Progress in 0.12.0

- The footer counts the words you write today. It hides while you type.
- File, then **Goals…** (Ctrl+,) sets a daily goal, a goal for the book and the hour that ends your day, for example 3 am. Goals can also be opened from the counter.
- Words are counted as NEO counts them. A paste of 100 words or more adds nothing to today, and undo takes back what it added. The days are kept in the book, where NEO reads them.

## After 0.11.0

These follow NEO, and replace the matching lines of 0.10.0 below.

- NeoFlash asks for your name, a pen name, Explorer or Architect, and fonts when it first opens. Then it shows the Bookshelf. **New book** never asks.
- A new book opens on its title page, with the title, subtitle and author. Enter goes from one to the next, then to the name of the first chapter, and then to its page. An Architect’s book opens in Outline first.
- View, then **Title page**, goes back to it. It is also the first line of the chapter list.
- Every chapter shows its number and a line for its name, also when it is the only one. Up and Down stop at the name, and Enter, Down or Tab goes on to the page.
- On Linux, NeoFlash draws its own menu bar, because Linux has none that every window can use. It has the same commands and keys as on Windows: Alt and a letter or F10, the arrow keys, Enter and Escape. Windows keeps its native menu bar.
- On macOS, the commands are in the menu bar at the top of the screen, with Command in place of Ctrl. About, Options and Quit are in the NeoFlash menu. This menu bar stays in view while you type.

## Outline in 0.11.0

- View, then **Outline**, gives a line for each chapter, with lettered section lines below it. Escape returns to the page.
- Enter adds a chapter. Tab adds a section below a section, or makes an empty chapter a section of the one above. Shift+Tab makes a section a chapter. Backspace removes an empty line. Ctrl+Z undoes.
- A section with words puts a gray line on the page, with `***` between sections. Type on it and it becomes your prose. Gray lines are never counted as words.
- An Architect’s new book opens in Outline.

## Start a book in 0.10.0

- **New book** (Bookshelf, File → New or Ctrl+N) makes a book with one chapter in `NeoFlash\My Library` in your home folder. It is in NEO’s format.
- The first time, NeoFlash asks for your name, a pen name, Explorer or Architect, and fonts. **Skip setup** is always there.
- File → **Title and author…** names the book.
- File → **Options…** chooses what new books open to.

## A quieter studio in 0.9.0

- NeoFlash opens where you left off, at the same book, chapter and caret.
- The window has a Windows menu bar. Press Alt or F10 to use it from the keyboard. Help lists the keys.
- The chapter list starts closed. Press F6 or take the pointer to the left edge. View, then Keep chapters open, keeps it there.
- While you type, the menu bar, the list and the other controls hide. Move the pointer or press Alt to bring them back. A save that fails stays in view.
- View holds Page: Paper and Page: Night, and Format holds Typography…. The text keeps the same size and place as the controls come and go.

## Arranging chapters in 0.8.0

- Press Enter once for a paragraph, twice for a section break and three times for a new chapter. Holding Enter only makes paragraphs.
- Backspace at the very start of a chapter joins it to the one above. A chapter with a title or Outline lines is not joined, and the status line says why. From 0.16.0 its notes go along.
- Choose the faint **+** between two chapters to add a chapter, part, prologue or other page there.
- Drag a chapter to move it, or focus it with F6 and press Alt+Up or Alt+Down. Backspace or Delete there removes an entry that is empty. From 0.15.0 it also removes one with writing, after a question.
- Type a chapter's title above the page.
- Undo and redo cover the whole book until you close it. NeoFlash never deletes a chapter's file.

## Writing in NEO books in 0.7.0

Import a library, then open a book. Its chapters are listed on the left, and one chapter is on the page at a time. Chapters save by themselves in NEO's format, so NEO can open the copy too.

- Ctrl+B and Ctrl+I make words bold or italic. Undo works while the book is open.
- Footnotes show as † and flags as ⚑. A paragraph with formatting that NeoFlash does not know is protected. Scripts and damaged chapters are for reading only.
- If another program changed the same chapter, both versions are kept. The other one becomes the next chapter, named "(other version)".
- Copies made with 0.6.0 stay reading only. Import the library again to write in it.
- F6 and Shift+F6 move between the page, the controls and the chapter list.

## NEO libraries in 0.6.0

**Import…** on the Bookshelf makes a complete, separate copy of a NEO library. NeoFlash only reads the original. Close NEO first: if anything changes during the copy, nothing is imported.

- Choose the folder that contains `library.json`. The copy goes to `NeoFlash` in your home folder, or where you choose with **Change…**. An existing folder is never replaced. A second import becomes "NEO Library 2".
- Every library shares one set of shelves. Works in Progress and Completed are always there, shelves of the same name are one, and your other NEO shelves follow in NEO's order. Notes are shown from 0.16.0. Covers are kept in the copy but not shown yet.
- With a book or text file focused, **Shift+F10**, the Menu key or a right-click offers **Mark as completed** and **Move to…**. A book moves in its own library’s list; nothing inside it changes.
- Each book and text file has a painted cover of its own. **New cover** gives it the next one; there is no way back to the one before. A book has it under **Cover…**, a text file in the menu itself. NeoFlash keeps the choice for itself.
- A book can show a picture of your own (PNG, JPEG or WebP, up to 30 MB). **Cover…** offers **Set cover art…** or **Replace cover art…**, **Remove cover art**, and **Show your cover art** after New cover has hidden it. The picture is copied into the book’s folder as NEO does it, so NEO shows it too. Your own file is not changed.
- **New shelf** is at the top of the Bookshelf. With a shelf’s name focused, **Enter**, **Shift+F10** or a right-click offers **Rename shelf**, **Move shelf up**, **Move shelf down** and **Delete shelf**. Deleting a shelf sends its books to Works in Progress and removes nothing from disk.
- With the mouse, drag a cover to another shelf, or a shelf by its name to another’s place. **Escape** cancels.
- Later changes in NEO do not reach the copy. Import again for a fresh one.
- Files that are still only in OneDrive or iCloud stop the import. Make the folder available offline first.
- Once a library is imported, NeoFlash 0.5.0 reports the Bookshelf list as damaged and leaves it alone.

`node tools/check-neo-copy.js <original> <copy>` compares both folders, then reads duplicates of them with NEO's own code from `reference/neo`. Add `--changed <book>/<chapter>` for each chapter you edited, and `--arranged <book>` for each book whose chapters you added, moved, named or removed. `--snapshots <library> <book> <new folder>` compares snapshots instead, on a duplicate, and `--darlings` with the same three compares Darlings.

## Bookshelf in 0.5.0

NeoFlash opens a recovered draft first, and otherwise the Bookshelf. Every text file you open or save is listed under Works in Progress. The files stay where they are, and Save writes to the original. Files with the same title show their folder.

- Arrow keys or Tab move, Enter opens and Escape cancels. On the page, F6 reaches the controls and **← Bookshelf** returns. Unsaved changes are asked about first.
- A file that was moved keeps its place and offers **Locate…** or **Remove from Bookshelf**. Removing never deletes the file. Only missing books can be removed in this version.
- The list is `%LOCALAPPDATA%\NeoFlash\bookshelf`. If it cannot be saved, keep writing and choose **Retry**. A damaged list is never overwritten. With two NeoFlash windows open, only the first can change it.

## Typography in 0.4.0

New profiles start at Georgia 22 and Rachana 28. Older profiles keep the previous shared size for both scripts until changed. Pick a size next to each font. Both scripts share a baseline and the larger setting determines line spacing throughout the draft. Compare the preview above with [Nirmala UI at the same size](docs/nirmala.png). Rachana appears smaller at equal sizes. The Indic choice applies to Malayalam, Tamil, Telugu, Kannada, Devanagari, Gujarati, Bengali, Gurmukhi, Odia and Sinhala clusters. Choose a font with the glyphs you need. Rachana is designed for Malayalam. Other scripts may use system fallback. Remaining text uses the English base font.

The executable embeds unmodified [Rachana Regular from Swathanthra Malayalam Computing](https://smc.org.in/fonts/rachana/) under the SIL Open Font License 1.1. Keep [the upstream license and attribution](assets/Rachana-License.txt) with distributed builds. The other typefaces use locally installed fonts.

Ctrl+N starts a book, Ctrl+O opens UTF-8 .txt, Ctrl+S saves, Ctrl+Shift+S saves a copy under a new name. Ctrl+Z undoes and Ctrl+Y redoes. Use copies of your work. Text files are plain text only. Keep independent backups. Mixed line endings are normalized on save. Save As refuses existing destinations. A disk check before replacement detects external edits but cannot lock out concurrent writers.

## Autosave and recovery in 0.2.0

- Opened .txt files are updated **in place** after two seconds without edits. Continuous typing triggers a checkpoint after ten seconds. The timer tracks committed edits, including undo and redo. Work since the last successful checkpoint can be lost in a crash.
- Untitled drafts stay on this device in `%LOCALAPPDATA%\NeoFlash\draft.nf`. This is unencrypted UTF-8 with a one-line header. Close the window to save the latest unsaved text and caret immediately. Relaunch to resume. Undo history, selection, scrolling and font choices are session-only. Saved files can be reopened with Ctrl+O.
- If the file changed externally, **Save as** to a new filename. When local recovery succeeds, closing and reopening restores your version as untitled. A failed local and file save keeps the window open. If the app reports **Manual save only**, another instance may hold the recovery lock or recovery storage may be unavailable. Save manually before closing.
- There is one recovery slot. Saving successfully or confirming discard and switching drafts clears it. If a damaged file prevents recovery, make a copy of draft.nf before attempting to retrieve the text after the first line.
- The interrupted-write tests use temporary files. The forced-termination test stops only its own test child process after a real timer checkpoint.

## Check the build

Run `./check.ps1` in Windows PowerShell 7 with Rust, rustfmt, Clippy and LLVM tools installed (`rustup component add rustfmt clippy llvm-tools-preview`). It checks formatting and lint, runs the release tests with LLVM instrumentation and writes [coverage](target/coverage/index.html). It enforces 85% overall line coverage and 95% each for document, library, recovery, removal, editor, export, history, neo, notes, notes_page, notes_view, import, manuscript, markup, passage, chapters, chart, clock, aside, darlings, darlings_page, epub, footnote, goals, menu, options, outline, own, progress, restore, session, setup, sidecar, snapshots, sprint, stickies, stickies_page, theme, today, versions, word, zip and carry code. Test files ending in _tests.rs and third-party dependencies are excluded. For tests alone run `cargo test --release --locked`.

The prototype uses bounded whole-text undo snapshots and recounts words after edits. A book of 95,000 words with one 20,000-word chapter was [measured](docs/design/review.md#n3-part-1-native-results--24-december-2026). A single text file of that length was not.

## Manual input checks

The first Windows Phonetic field test confirmed basic typing, cursor positioning and Backspace. Live composition during autosave still needs verification. The screenshot shows a made-up book that was not typed by hand. Tests replay committed text, not actual keyboard composition. Follow the [Malayalam review sheet](docs/testing.md) with Windows Malayalam Phonetic, Keyman and KeyMagic. Record each keyboard version, font and scale. Check confirmation with Enter, cancellation, candidate placement, backspace, cursor movement, undo and save/reopen. Compare output with a fluent reader. On Linux the menu bar, setup, new books and the file windows were tried by hand on one computer. Malayalam keyboards were not tried there. On macOS the menu bar was tried, and typing by hand was not.

See [discovery](docs/discovery.md) and [upstream parity](docs/parity.md) for the longer-term scope.

## Thanks to Hugh Howey and NEO

[NEO](https://github.com/hughhowey/neo) is made by Hugh Howey and shared under the [MIT License](https://github.com/hughhowey/neo/blob/d01b3518900133ae846f9881454ce9a62e55ba16/LICENSE), Copyright (c) 2026 Hugh Howey. The bookshelf, the chapter list, the three Enters and the book format that NeoFlash reads and writes all come from NEO 2.0.3. So do Darlings and the Outline.

NeoFlash is a separate program, written from scratch in Rust. NEO's source is not included here. A pinned copy is used only for reference and to check that NEO can read what NeoFlash saves, and the loading code in `tools/check-neo-copy.js` follows one of NEO's own tests. NeoFlash is an independent project, not an official version of NEO. Any faults in NeoFlash are its own, not Hugh's.

If you want the finished program, with all its features, [use NEO](https://github.com/hughhowey/neo/releases).
