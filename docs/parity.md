# Feature parity register

[Task 64 review and issue register](review-register.md)

[Baseline and review procedure](discovery.md) · [Evidence requirements](testing.md)

[Delivery process](superpowers/README.md) · [Desktop acceptance cases](superpowers/specs/2026-12-23-neoflash-design.md) · [Terminology](terminology.md)

L01 includes B1–B2 for Bookshelf and automatic text links. L04 includes B3 for separate working copies. V01 expands into O1–O4 for Options and V06 into G1–G8 for Goals. B2 and the copy-only import policy are NeoFlash decisions.

The State column shows what has been built. M rows are NeoFlash enhancements. A03 tracks mobile separately. This is a feature-family inventory. Expand each row into individual cases when porting. Source names refer to app/*.js except main.js at the repository root. Test names are leads in scripts/ with .test.js or .e2e.js omitted. A related test may cover only part of a row. No row is verified by upstream tests alone.

| ID | Source | Writer-visible acceptance check | Related upstream tests | State |
|---|---|---|---|---|
|L01|shelf|Create, rename and reorder shelves and books, reopen and check order, cover and goal progress|firstrun load|Partial. Linked files, imported shelves, coloured title covers and book goal bars work. [R24](review-register.md#bookshelf-queue-after-task-64) queues custom shelves and manual completion.|
|L02|shelf|Duplicate, reshelve, assign pen names, bind a shelf into parts and preserve originals|tabs|Pending. [R24](review-register.md#bookshelf-queue-after-task-64) covers moving books by drag, menu and keyboard. Completed books remain editable and can return to Works in Progress. Other L02 cases stay open.|
|L03|shelf, saving, art.js (root)|Generate and reroll covers, change title and author, keep optional painted covers opt-in.|cover-text|Pending artwork. [R23, R25 and R26](review-register.md#bookshelf-queue-after-task-64) queue Classic offline designs, Custom images and optional Painted covers respectively.|
|L04|main|Select, merge and move libraries, handle blocked folders and unavailable cloud files|library-folder library-move library-blocked folder-probe icloud icloud-download|Partial. [N2](design/review.md#n2-native-results--24-december-2026): choose, copy and locate a library on Windows, and refuse files that are only in the cloud. Merging, moving and downloading are not built.|
|L05|main|Recover missing metadata and orphan chapters, keep deleted words recoverable|filesystem chapter-recovery|Partial. [N2](design/review.md#n2-native-results--24-december-2026): lost metadata is worked out while reading, and nothing is repaired on disk. Orphan chapters are copied but not shown. [N3 Part 1](design/review.md#n3-part-1-native-results--24-december-2026): chapters edited in either program open in the other. [N3 Part 2](design/review.md#n3-part-2-native-results--24-december-2026): so do arranged books.|
|E01|typing|One, two and three Enters create paragraph, section and chapter. Check undo and IME confirmation|typing-rules caret|Partial. [N3 Part 2](design/review.md#n3-part-2-native-results--24-december-2026): one, two and three Enters, and their undo, in story chapters on Windows. A real input method is not tested.|
|E02|typing-rules|Check smart quotes, dashes, ellipses, capitalization and Markdown emphasis while typing and pasting|quotes incoming-quotes dashes emphasis|Pending|
|E03|paragraphs|Preserve poetry, flush lines, nonbreaking marks, fonts, emphasis and alignment through whole-book edits|book-align carried-align format-menu non-breaking-marks typing-style spans|Partial. [N3 Part 1](design/review.md#n3-part-1-native-results--24-december-2026): poetry, alignment, bold and italic survive edits within one chapter on Windows. Whole-book edits are not built.|
|E04|typing-rules|Open chapters with punctuation and drop caps, verify caret placement and selection|dropcap break-words|Pending|
|E05|nav|Reorder and renumber chapters, mark prologue and epilogue, navigate without losing position|nav-scroll|Partial. [N3 Part 2](design/review.md#n3-part-2-native-results--24-december-2026): add, move and renumber on Windows, with names and numbers equal to NEO's. Changing a kind and restarting numbers are not built.|
|E06|undo|Undo and redo across structural edits, paste and selection replacement|undo|Partial. [N3 Part 2](design/review.md#n3-part-2-native-results--24-december-2026): one history for typing, titles and chapter changes on Windows, for one session.|
|E07|find|Find, replace and navigate matches across chapters without persisting highlights|find|Pending|
|E08|vim|Check modal navigation, insert mode, command shortcuts and alternate keyboard layouts|key-letter|Pending|
|E09|litrpg|Create, edit and export fixed-width LitRPG boxes preserving spaces|litrpg|Pending|
|E10|screenplay|Create scripts, tab between elements, paste, import Fountain and Final Draft and export scripts|screenplay screenplay-paste new-script script-keys|Pending|
|N01|tabs|Move a passage to Darlings and restore it to its original location|darlings-drag|Partial. [0.15.0](design/review.md#n6-build-2-native-results--25-december-2026): moving with Ctrl+Shift+D, restoring, choosing a place, deleting and removing a chapter, compared with NEO's own code. Dragging is left out, because there are no tabs.|
|N02|footnotes|Insert and renumber footnotes, resolve placeholders and review sticky notes|footnotes|Partial. Tasks 61–64 add numbering, editing and rich paste. [R01 tests](../src/jotter_tests.rs#L264) cover numbered note bodies in text copies and recovery after restart. See review R02–R03 and R14–R15. Interoperability and sticky notes remain open.|
|N03|tabs|Switch book and chapter notes, resize panes, preserve concurrent edits|notes notes-conflict tabs panes|Partial. [0.16.0](design/review.md#n6-build-3-native-results--25-december-2026): pages for the book and each chapter, both versions kept, and notes that go along with their chapter, compared with NEO's own code. Panes have a fixed size, and there are no tabs.|
|N04|cards|Paste outline lists, create loose cards, reorder scenes, undo and check ghost paragraphs|outline-paste tabs|Partial. 0.11.0: Outline as lines, with chapters, sections, undo and gray lines. No cards and no pasted lists.|
|V01|options|Toggle each optional feature, restart and restore previous choices|features options|Partial. 0.10.0: File → Options holds “New books open to”, and 0.13.0 adds Count. Chapter notes pages and Footnotes have switches in src/options.rs. Remaining groups and conditional controls await verification. See R22.|
|V02|editor|Check themes, fonts, zoom, page widths, two-page mode, fullscreen and window restoration|pages zoom-rules fullscreen-keys window-size|Partial. [N3 Part 3](design/review.md#n3-part-3-native-results--24-december-2026): Paper and Night, font choices, controls that hide while typing and a return to the last place. Zoom, page widths, two pages, full screen and window restoration are not built.|
|V03|spellcheck|Typewriter scrolling and sentence or paragraph focus follow the caret|typewriter|Pending|
|V04|spellcheck|Run on-demand spellcheck, change dictionary and retain custom words|spellcheck custom-dictionary danish|Pending|
|V05|undo|Read selection aloud, stop and look up selected words|look-up|Pending|
|V06|saving, spellcheck, core|Check words, characters, goals, sprints, daily totals and paste rules across midnight|words char-count daily-words|Partial. [0.12.0](design/review.md#n5-build-1-native-results--24-december-2026): words, today, both goals, the end of a day and paste rules. [0.13.0](design/review.md#n5-build-2-native-results--24-december-2026): characters, sprints, the 30-day chart and table, and goal bars. Midnight was tested in code only.|
|S01|saving|Autosave changed chapters only, retry failed writes and survive interrupted replacement|blocked-write double-save power-loss|Partial. [N3 Part 1](design/review.md#n3-part-1-native-results--24-december-2026) covers edited chapters, retry and forced stops. R01 covers text copies from recovered [chapters](../src/jotter_tests.rs#L277) and [Notes](../src/notes_page_tests.rs#L148) while a book is unavailable. Power loss was not tested.|
|S02|saving|Edit from two devices, retain conflicting versions and recover stale sync copies|twodevices chapter-recovery|Partial. [N3 Part 1](design/review.md#n3-part-1-native-results--24-december-2026): both versions are kept when another program changes the open chapter. Two devices and sync copies were not tested.|
|S03|saving|Create, compare, restore, prune and delete snapshots without losing the current draft|snapshots snapshot-order snapshot-thinning snapshot-comparison snapshot-delete|Partial. [0.14.0](design/review.md#n6-build-1-native-results--24-december-2026): taking, comparing and restoring, read both ways with NEO's own code. Deleting and the 30-day clean-up are not built.|
|S04|main|Restore from daily ZIP and verify retention and unreadable-file handling|filesystem|Pending|
|X01|find|Import DOCX, Markdown and text, detect chapters and breaks, insert chapters in an existing book|import import-chapters|Pending|
|X02|print|Export and reopen EPUB, Word, HTML, Markdown and plain text, compare structure and notes|footnotes manuscript|Pending|
|X03|print|Check manuscript and paperback PDF, trim sizes, margins, bookmarks, pagination and embedded fonts|print trims manuscript|Pending|
|X04|main|Prepare timestamped PDF email draft and check fingerprint without sending|email-draft|Pending|
|A01|menu|Exercise translated menus, keyboard reference, accessibility, first run and release notes|whats-new window-icon|Partial. [N3 Part 3](design/review.md#n3-part-3-native-results--24-december-2026): a native menu bar, a keyboard reference and About on Windows. Translated menus, a screen reader, first run and release notes are not done.|
|A02|main|Check installer, portable and AppImage update behavior in disposable environments|updater-appimage updater-portable|Pending|
|A03|core|Track mobile Pocket behavior separately for later scope review|pocket pocket-page pocket-keyboard-room|Pending|
|M01|typing|Confirm or cancel Malayalam composition, edit surrounding text and undo exactly once|—|Pending|
|M02|editor|Verify fallback, conjuncts, chillus, mixed-script wrapping, selection and hit testing|—|Pending|
|M03|print|Compare Malayalam after save, reopen and export, including chapter openings|—|Pending|

For each verified case link the Rust test, manual evidence where needed, platform, NeoFlash revision and upstream revision. Record deliberate improvements with the original behavior and reason for the difference. Reopen affected cases when upstream changes.
