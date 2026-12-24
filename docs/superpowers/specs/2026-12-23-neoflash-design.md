# NeoFlash desktop design · 23 December 2026

**Screen behavior reviewed.** The writer approved R1–R3, B1–B3, W1–W6, O1–O4 and G1–G8 as walkthroughs. [Verdicts](../../design/walkthrough.md#verdict-for-each-route) list what is open. The approved direction comes from [PRODUCT](../../../PRODUCT.md) and the writer decisions below. The first milestone and data ownership decisions below are settled. Painted covers remain open. The [plan](../plans/2026-12-23-neoflash.md) starts with visual walkthroughs. No application changes are implied by this document.

## Scope and evidence

Follow Hugh Howey’s [NEO 2.0.3 at d01b351](https://github.com/hughhowey/neo/tree/d01b3518900133ae846f9881454ce9a62e55ba16) for desktop behavior. Paths below are relative to `reference/neo`. [Parity](../../parity.md) tracks the full backlog. The supplied Night screenshots establish layout and entry points for chapters, Outline, Darlings, Shelf and Goals. Options was inspected in `app/options.js` and `app/core.js`. The [visual review](../../design/review.md) and HTML are design aids only.

**Today** 0.8.0 opens on a Bookshelf of linked text files and imported NEO working copies. It writes in the chapters of imported books, and adds, moves, names, splits and joins them. It edits local UTF-8 text, and supports undo, recovery and independent fonts. Windows Phonetic typing, recovery and font reflow have had hands-on checks. Full library compatibility, setup, regular saved-book resume, Goals and Options remain unverified targets.

**Settled** Native Rust, Iced and cosmic-text. Windows first, macOS and Linux later. No embedded browser or required service. Keep the approved warm paper, charcoal, restrained gold and readable bilingual typography. Keep the page, quiet save state and count during typing. Recover first, otherwise resume the last manuscript with quick access to the bookshelf. Use [Explorer, Architect and Indic](../../terminology.md).

**Proposed boundary** Finish screen review before native UI work. Then deliver independent increments. A safe reader for a copied NEO library precedes any write support. Preserve the existing text-file path. Defer mobile, network integrations and other parity families to their own reviews. Do not expose commands with no working destination.

## Writer journey

| ID | Action and expected result | Source and parity |
|---|---|---|
| R1 | Launch with a valid unsaved draft. Open it before any setup or resume. If recovery conflicts, retain both versions. If unreadable, preserve the file and offer recovery help before writing another draft. A second instance cannot claim the recovery slot. | NeoFlash recovery, S01–02 |
| R2 | Otherwise reopen the last accessible manuscript and its logical position. Clamp stale positions to a safe boundary. If missing or inaccessible, explain and offer Locate or Bookshelf. Never silently recreate it. A returning writer with no last book sees the shelf. | NeoFlash decision, L01, L04 |
| R3 | With a fresh library and no resumable work, offer author and optional pen name, Explorer or Architect, then a live bilingual font, size and drop-cap preview. Back retains edits. Skip uses Anonymous, Explorer and existing typography or defaults. Persist completion per library only on successful save. Retry retains inputs. Start opens a new book in the chosen view. On upgrade defer setup until recovered work is safe. Changed with the [N4 plan](../plans/2026-12-24-neo-setup-outline.md) on 24 December 2026: setup appears the first time the writer makes a book, not at launch, and leaves out drop caps until they are drawn. | `app/shelf.js`, A01, M02 |
| B1 | Bookshelf shows author, Import, New shelf and Works in Progress with New book even when empty. Show covers with readable titles and bylines on a quiet shelf rail. Propose search, last-opened ribbon and goal bars. Click or Enter opens by stable ID. Drag and keyboard commands reorder. Restart preserves order. Missing books retain their place. | `app/shelf.js`, L01–03, X01 |
| B2 | Automatically list successfully opened .txt files on the Bookshelf. Same path twice gives one entry. Same title in two directories gives two distinguishable entries. Cancelled or failed opens add nothing. Restart retains links. | NeoFlash decision, L01, S01 |
| B3 | Import a NEO library into a separate working copy. Check source bytes and file inventory after import, editing and recovery. No write, lock file or migration in the original. | NeoFlash decision, L04–05, S02 |
| W1 | Resting studio has native File, Edit, Format, View, Window and Help menus, a Bookshelf route, Manuscript, Notes, Outline and Darlings, and progress and zoom. Typing hides secondary controls. Pointer movement or keyboard navigation reveals them without shifting text. A failed save or conflict stays actionable. Quiet typing is independent of optional Focus mode. | `main.js`, V02–03, S01 |
| W2 | Reveal or pin the left chapter list with title, preview and current selection. Insert at the selected boundary using the ordered kinds below. Reorder, undo and reopen with text and selection intact. A second Contents is unavailable. | `app/core.js`, `app/nav.js`, E05–06 |
| W3 | Outline shows numbered summaries. Enter creates a chapter, Tab makes a section or adds one beneath a section, Shift+Tab promotes, Backspace removes an empty entry only. Protect manuscript content, update navigation and undo as one edit. Architect starts here for new ordinary books only. | `app/tabs.js`, `app/editor.js`, N04 |
| W4 | Notes opens book notes with optional chapter pages. Switch chapters and return without losing edits or caret. Notes and outline prompts never enter story totals. | `app/tabs.js`, N03 |
| W5 | Darlings explains how to move a selection out of the story. Offer drag and a keyboard command. Persist passage and origin before removal. Restore to the original anchor or ask for a new destination if missing. Failed moves preserve the text. | `app/tabs.js`, N01 |
| W6 | The right Snapshots panel groups dated entries, identifies scope and daily start, and supports preview before restore. Take a safety snapshot first. If that fails, abort the replacement. Keep Darlings distinct from historical versions. | `app/saving.js`, S03 |

Use the chapter names in [terminology](../../terminology.md). Only Chapter consumes a number. Part can restart numbering. Story counts include Chapter, Unnumbered Chapter, Prologue and Epilogue. Contents is derived. Copyright uses author metadata. Preserve the other kinds on round trip.

## Goals · V06

Reference the supplied 39-word example, `main.js`, `app/spellcheck.js` (openStats and statsChartSvg), `app/saving.js` and `app/shelf.js`. Keep Goals separate from Options.

| Case | Acceptance |
|---|---|
| G1 Entry | File → Goals… (Ctrl+, on Windows) and the resting Today counter open the same dialog. With a book, show “{title} — progress”, total, today and percent of book goal. With no book, show only Daily goal, Day ends at and Done. |
| G2 History | Show 30 writing days through today, daily bars and, in a second chart, a total line, with labels, legend and an accessible text equivalent. Missing days have zero new writing and carry the prior total, seeded from the first known start. An empty history stays flat. Test 39 total, 39 today, — of book goal. |
| G3 Targets | Daily goal and Day ends at belong to the library. Each book has its own target and daily history. Blank or zero disables a goal. 500 and 80,000 words or 2,000 and 100,000 characters are hints. Round percent and cap at 100, including shelf fill. Keep the true total. Done, Escape and outside click retain valid changes. Reject negative or invalid inputs inline and preserve edits on write failure. |
| G4 Days | Use local calendar dates, midnight by default and any whole hour 0–23. At a 03:00 boundary, 02:59 belongs to yesterday and 03:00 to today. Seed each day from the pre-edit total. Preserve existing dated entries when the boundary changes. Test a year boundary and daylight saving. |
| G5 Credit | Per book and day, credit = max(0, end − start). Start at 100, type 5, cut 9, type 2 gives 2 today and 98 total. Loading, import and sync adjust the baseline without earning credit. Approved with T5: words that only come back never earn credit. Undo and redo return today to its earlier value, restoring a Darling gives back only what moving it took, and restoring a snapshot leaves today alone. Merge the larger valid daily tally, never sum duplicates. Ignore corrupt numeric entries safely. |
| G6 Paste | Exclude pastes of at least 100 words or 400 characters from today and sprint progress while updating the manuscript total. Test both sides, undo and redo. A matching same-book, same-day cut and paste restores only lost credit. After the day ends, the same words pasted back earn nothing. |
| G7 Sprint | With a book, offer a target in the selected unit, initially 500, UI minimum 50. Start from current total and track elapsed time. Show progress in the count area. Rebase after cuts below start. End manually with amount and elapsed minutes or finish once at target with quiet feedback. Clear on book change. No timer deadline or persistent session. |
| G8 Units | Options controls words or characters. Recount story, refresh visible counters and clear pending cut/paste state without crediting the conversion. Approved with T5: recount today in the new unit, and show days counted in the other unit in the table but not in the chart. Preserve stored targets and past entries as numbers per NEO. Proposed safeguard before switching during a sprint or with existing history is to explain the unit change and allow cancellation. End an active sprint on confirmation. |

Use `scripts/words.e2e.js`, `char-count.test.js` and `daily-words.test.js` as fixture leads. Character totals count Unicode scalars excluding whitespace, combining marks and the invisible characters listed in `app/core.js countChars`. For example മലയാളം contributes four base letters. Editing boundaries still follow shaped text. Never use the counting algorithm to move the caret.

## Options · V01

Open one scrollable dialog from File → Options… on Windows or the app menu on macOS. Reopening focuses the same dialog. Keep Done visible, cycle Tab in both directions, and return focus to the caller. Apply each change immediately and persist it. Done and Escape close with changes kept. Let the IME consume composition keys first. If saving fails, show the pending change and offer Retry. No silent success.

**O1 · Features** Start new libraries with optional groups off. Show one checkbox and a short explanation per supported group. Turn all on changes to Turn all off when all visible groups are on. Update menus, context actions, shortcuts and tabs together. Disabling creation preserves existing content and access to it. Enabling a service never transmits a manuscript. These are the twelve desktop groups in `app/core.js FEATURES`.

| Stored key | NEO control | Parity |
|---|---|---|
| cards | Outline cards | N04 |
| notesPages | Chapter notes pages | N03 |
| poetry | Poetry paragraphs | E03 |
| footnotes | Footnotes | N02 |
| formatting | Alignment and other fonts | E03 |
| penNames | Pen names and bound shelves | L02 |
| covers | Painted covers | L03 |
| pages | Page views | V02 |
| focus | Focus mode | V03 |
| readAloud | Read aloud and Look Up | V05 |
| vim | Vim keys | E08 |
| exports | More exports | X01–02 |

**O2 · Writing** Markdown emphasis, Non-breaking marks, macOS press-and-hold accents when supported, New books open to, Count and, with More exports enabled, Chapter titles only. Preserve `markdownOff` inversion. Changing writing style never moves an existing book. Keep bilingual typography available regardless of formatting. Propose keeping the optional setup pen name as metadata while advanced shelf tools remain gated.

**O3 · Language and size** Separate interface language (when multiple are available), spellcheck language, custom dictionary Add… and Show folder when populated, and desktop interface size with smaller, percent, larger and Reset. UI scale is independent of both manuscript sizes. A cancelled dictionary picker leaves the previous choice. Default to words except Japanese and Chinese UI locales. Explicit count choice survives locale changes. See G8.

**O4 · Compatibility** Follow `app/options.js setupFeatures, usedMoreFeatures, setFeature`. Preserve explicit feature maps and unknown keys. For legacy libraries honor `moreFeatures` or infer prior use from existing settings and book metadata when absent on a completed library. Preserve explicit Vim opt-in under the legacy master switch. Check old simple defaults including Markdown off, marks off and UI scale 100%. Test migration twice on copies. Leave unsupported settings untouched. Never store secrets in library files.

## Painted covers · L03 · proposal for review

The pinned NEO implementation in `app/shelf.js`, `app/saving.js` and `art.js` can trigger at 1,000 words or 2,000 characters when configured. OpenAI turns a story excerpt into a brief, then paints text-free art. NEO overlays type locally and keeps generated paintings on the shelf. This proposal changes the trigger and makes manuscript use optional.

| Case | Writer experience and acceptance |
|---|---|
| C1 Offline | Every book starts with a local typographic cover. Respect supplied artwork. Opening, importing, enabling Features, crossing a word threshold and editing a title make zero API calls. |
| C2 Brief | With Painted covers enabled, choose Cover Art… on a managed book. Write a visual description directly for one image request. Optionally select a passage, inspect exactly what will be shared and request an editable brief separately. Never attach other text or metadata automatically. |
| C3 Consent | Show provider, model, outgoing text and possible cost before each paid action, including another variation. Start with a writer-supplied OpenAI key kept in the OS credential store. Keep keys and submitted text out of logs and credentials out of libraries and backups. No automatic paid retries. |
| C4 Preview | Request illustration with space for type. Render title and byline locally with the English and Indic fonts. Compare shelf thumbnail and full size. Test മലയാളം and a bilingual byline. Changing type, crop or author needs no regeneration. Use, discard or revert without losing the prior cover. |
| C5 Failure | Keep writing during generation. On cancellation, late response, offline error or failed image save, preserve the current cover. Explain that a submitted request may still incur a charge. Reopen accepted artwork offline from the working copy. |

Start with shelf use. Review export of the composed front cover to an image, EPUB or PDF separately, including dimensions, image quality and disclosure requirements. Never silently insert generated artwork into a manuscript or export.

## Safety and review

- Keep library data, book metadata, local session state and transient composition separate. Store local resume and script typography outside shared NEO files. Retain IDs, field names, unknown data and original text. Validate copied fixtures in both readers before enabling writes. Unsupported data stays read-only. Detect external changes, retain both versions and test interrupted writes.
- In every editing surface, confirm and cancel Malayalam composition, test English mixed with conjuncts and chillus, and switch Nirmala UI to Rachana across a wrap. Preserve caret, selection, undo, text and candidate location. Keep a Malayalam opening cluster intact under a drop cap. Verify missing fonts, keyboard access, high DPI, short windows and non-color error cues.
- Measure release size, idle memory and startup on named hardware with a large manuscript. Compare with the prior build. Track results separately from targets. Record tested OS, keyboard and font. Windows Phonetic evidence cannot certify Keyman, KeyMagic, macOS or Linux.
- A screen passes review when its normal, empty, failure and recovery paths are accounted for, screenshots match the approved direction and each change from upstream is recorded. Only tested native behavior earns parity credit.

## Release boundaries after builder review

**Writer decisions, 23 December 2026** After the walkthroughs, build the working Bookshelf and library model first. Automatically add opened text files. Import NEO libraries as separate working copies and leave originals untouched.

**First native slice (built in 0.5.0)** Start with a persistent local catalogue and a working shelf for text files. Show Open, New and a route back to the editor. A new unsaved document remains protected by recovery. Add a link on successful Open or first Save. Save As creates a separate link while keeping the original. Use the file stem for display and expose the location for disambiguation. A link stores identity, path and shelf metadata locally. Save writes through the existing guarded text path. Removing a link never deletes the file. Locate repairs a missing link by explicit selection. A catalogue error must leave the document usable and offer Retry. No directory scanning.

### N1 behavior to agree

Agreed by the writer on 24 December 2026. It restates the slice above as the writer would meet it.

- NeoFlash opens a recovered draft first. Otherwise it opens on the Bookshelf. Returning straight to the last page comes with N3.
- Opening a text file, or saving a new one, adds it to Works in Progress. The same file is never listed twice. Same-titled files show their folder.
- An unsaved new book is not listed until its first save. It stays protected by recovery.
- Save As adds the new file and keeps the old one.
- A missing file keeps its place and offers Locate… or Remove from Bookshelf. Removing never deletes the file.
- Leaving a page with unsaved changes asks first.
- If the list itself cannot be saved, writing continues and Retry is offered. A damaged list is never overwritten.
- Covers are plain, with title and location. Import, New shelf, search, goals and cover art do not appear yet.

**Next** Add managed book storage and explicit NEO import into a fresh destination outside the source tree. Stage, validate and publish a complete copy before listing it. Leave failed copies out of the active shelf. Unsupported content stays read-only. No sync back to Hugh’s library. A separate review would be required for in-place editing. Distinguish linked text and managed books visually. Initially keep structural editing, per-book progress history and snapshots exclusive to managed books. Plain text retains Ctrl+S for Save. Managed books use Ctrl+S to save and take a snapshot, as approved with T3 on 23 December 2026. Surface the command for the active type.

**Later** Add normal saved-book resume and quiet writing, setup once both starting destinations work, then remaining tabs, Options groups and progress. Until setup and resume ship, recover drafts first and otherwise land on the shelf. Prototype all groups during review. Ship each optional feature with working controls and tests.

The builder chooses Rust internals, mockup layout details within the approved style and fixture tooling. Changes to release scope, data ownership, shortcuts or visible names go back through review.
