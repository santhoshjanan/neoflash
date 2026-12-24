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
