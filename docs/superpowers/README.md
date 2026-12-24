# NeoFlash delivery process

**Current checkpoint · 24 December 2026** Review the [design](specs/2026-12-23-neoflash-design.md) and [plan](plans/2026-12-23-neoflash.md). T1, the launch and Bookshelf walkthrough, is built and approved. T2, the studio, chapters and Outline, is also built and approved. T3, Notes, Darlings and Snapshots, is also built and approved. T4, Options, is also built and approved. T5, Goals, is also built and approved. The T6 review of the whole walkthrough is recorded and answered. N1, the first native Bookshelf, is built as 0.5.0 and approved. [N2](plans/2026-12-24-neo-import.md), separate working copies of NEO libraries, is built as 0.6.0 and approved. [N3](plans/2026-12-24-neo-chapters.md), chapters, quiet studio and resume, is approved with its five choices. Part 1, writing in imported books, is built as 0.7.0 and approved. Part 2, arranging chapters, is built as 0.8.0 and approved. Part 3 is approved. Tasks 14 to 20 are built: returning to the last place, showing its caret, the Night colours, a native Windows menu bar, the Typography… dialog, a chapter list that starts closed, and quiet writing. Task 21 accepted and recorded 0.9.0. Part 3 is built as 0.9.0 and approved. The [prototype plan](plans/2026-12-23-prototype.md) remains historical.

### Start here

Any agent can continue from this page. No chat history is needed.

| Work | Status | What to do |
|---|---|---|
| T1–T6, N1 (0.5.0), N2 (0.6.0), N3 Part 1 (0.7.0), N3 Part 2 (0.8.0), N3 Part 3 (0.9.0) | Built, approved, committed | Nothing. Do not rebuild or replan. |
| N3 Part 3, Tasks 14–21 (0.9.0) | [Detailed plan](plans/2026-12-24-neo-chapters.md#part-3--quiet-studio-and-resume-090) **approved**. Tasks 14–21 built, **approved** by the writer and committed | Released. Nothing to build. Do not redo Tasks 14 to 21. |
| Faults the writer reports in 0.9.0 | None reported yet | Reproduce each in a failing test, then fix it. |
| N4 · Start a book, setup, Options, Outline | [Plan](plans/2026-12-24-neo-setup-outline.md) **approved** with its six choices. Tasks 22–27 built as 0.10.0 and Tasks 28–31 as 0.11.0, both released, neither yet reported tried by the writer | The writer asked on 2026-12-24 to continue without approvals. Build one task at a time. Do not redo Tasks 22–31. |
| N4, Task 32 · Setup at first start, and the title page | [Built](plans/2026-12-24-neo-setup-outline.md#task-32-setup-and-new-books-as-neo-does-them) after 0.11.0, on the writer's instruction. Committed, not released | Do not bring back setup on New or the Title and author window. |
| N4, Task 33 · A menu bar on Linux | [Built](plans/2026-12-24-neo-setup-outline.md#task-33-a-menu-bar-on-linux) after 0.11.0, on the writer's instruction. Committed, not released. The writer tried it on Linux and it works | Nothing. Do not use the drawn bar on Windows. |
| N5, N6, Painted covers C1–C5 | Later | Do not start. |

- **Unticked steps that are not unfinished work** The steps under "Native test cycle for every row" in the [main plan](plans/2026-12-23-neoflash.md) are a template, so they stay unticked. The steps for C1–C5 and the Goals image, and Step 3 of the [N2 plan](plans/2026-12-24-neo-import.md), wait for the writer or for a person at the Windows folder window.
- **Old lines** The progress lines below are a history. "Rust code is unchanged" was true for that step only. The latest state is the table above and **State** below.
- **Known limits are not new faults** Read them in [the N3 Part 3 results](../design/review.md#n3-part-3-native-results--24-december-2026) and [the N3 Part 2 results](../design/review.md#n3-part-2-native-results--24-december-2026) before reporting or repairing something.

### Handoff for the next session

- **State** Tasks 32 and 33 are built after 0.11.0 and are not released. Task 33 draws a menu bar on Linux only. The version number is still 0.11.0. It asks setup at first start and opens a new book on its title page, as NEO does. 0.11.0 is built and released. It adds New book, first-run setup, title and author, Options and Outline. 0.9.0 is built, approved and released. It opens at the last place, has a native menu bar, Night, a chapter list that starts closed and controls that hide while typing, on top of what 0.8.0 does. Copies made with 0.6.0 stay Reading only. The last recorded Windows check passed 311 tests with 92.15% line coverage. Recheck after changes.
- **Review first** The writer approved the visual direction and library decisions below. The writer approved the T1 to T5 screen behavior, and the T5 labels and choices on 24 December 2026. The writer agreed to the N1 behavior, then approved the build and its labels, on 24 December 2026. The design and plan above include proposed Painted covers cases C1–C5. No API integration or paid requests have been approved.
- **T1 progress** Built the approved states in `docs/design/launch.js`, `index.html`, `shelf.js` and `shelf.css`. Routes and expected results are in [the walkthrough](../design/walkthrough.md), and checks are in [the T1 results](../design/review.md#t1-walkthrough-results--23-december-2026). Rust code is unchanged.
- **T2 progress** Built `docs/design/studio.html`, `studio.css` and `studio.js`. Checks are in [the T2 results](../design/review.md#t2-walkthrough-results--23-december-2026). Rust code is unchanged, so native checks were not rerun.
- **T3 progress** Extended the same three studio files with Notes, Darlings and Snapshots. Checks are in [the T3 results](../design/review.md#t3-walkthrough-results--23-december-2026). Rust code is unchanged, so native checks were not rerun.
- **T4 progress** Built `docs/design/options.js` and `dialogs.css`, opened from `studio.html`. Checks are in [the T4 results](../design/review.md#t4-walkthrough-results--23-december-2026). Rust code is unchanged, so native checks were not rerun.
- **T5 progress** Built `docs/design/goals.js`, opened from `studio.html` and `index.html`. Checks are in [the T5 results](../design/review.md#t5-walkthrough-results--24-december-2026). The comparison with the writer's Goals image is open because the image is not in the repository. Rust code is unchanged, so native checks were not rerun.
- **T6 progress** Joined setup, studio and Bookshelf in `docs/design/journey.js` and fixed the Outline caret. Checks are in [the T6 results](../design/review.md#t6-review-results--24-december-2026) and [the verdicts](../design/walkthrough.md#verdict-for-each-route).
- **N1 progress** Built `src/library.rs` and `src/shelf.rs` with their tests, and connected them in `src/main.rs`. Checks, choices and gaps are in [the N1 results](../design/review.md#n1-native-results--24-december-2026).
- **N2 progress** Built `src/neo.rs`, `src/import.rs` and `tools/check-neo-copy.js`, and extended `src/library.rs`, `src/shelf.rs` and `src/main.rs`. Checks, choices and gaps are in [the N2 results](../design/review.md#n2-native-results--24-december-2026).
- **N3 Part 3 progress** Task 14: built `src/session.rs` and its tests, and connected it in `src/main.rs`, `src/studio.rs` and `src/shelf.rs`. Places are in `places.nf` in NeoFlash's own folder. Task 21 set the version to 0.9.0.
- **N3 Part 3, Task 15** A new page is scrolled to its caret again after two frames (`nudge` in `src/session.rs`), because fonts applied while drawing move the lines.
- **N3 plan** Three builds: write in imported books (0.7.0, detailed tasks), arrange chapters (0.8.0), then quiet studio and resume (0.9.0). A mark added by Import tells a copy from an original, because Locate… accepts any NEO library folder. Outline stays in N4, as the approved sequence has it.
- **N3 Part 1 progress** Built `src/markup.rs`, `src/chapters.rs` and `src/studio.rs`, and extended the editor, recovery, typography, Bookshelf and `tools/check-neo-copy.js`. The vendored drawing library now clips half-visible lines. Checks, choices and gaps are in [the N3 Part 1 results](../design/review.md#n3-part-1-native-results--24-december-2026).
- **N3 Part 2 plan** Tasks 8 to 13 and five choices are in [the N3 plan](plans/2026-12-24-neo-chapters.md#part-2--arrange-chapters-080). NEO's own Backspace deletes titles, outline notes and files, so the plan refuses or keeps them instead.
- **N3 Part 2 progress** Built `src/arrange.rs` and `src/history.rs`, and extended `src/markup.rs`, `src/chapters.rs`, `src/studio.rs`, `src/shelf.rs` and `tools/check-neo-copy.js`. Checks, choices and gaps are in [the N3 Part 2 results](../design/review.md#n3-part-2-native-results--24-december-2026).
- **Pending decisions** The project has no licence file of its own, which the writer needs to choose before sharing the code. The Goals image comparison is in the [outstanding choices](../design/walkthrough.md#outstanding-choices). Painted covers C1–C5, the last open T1 step, is held for a separate review.
- **Next action** The writer has tried Task 33 on Linux, with setup and the title page of Task 32, and they work. Task 32 is not yet reported tried on Windows. The native menu for macOS is not started and needs a Mac. N5 has no plan yet. Release or push only when asked. Native menus replaced the drawn ones after Task 18; do not draw one on Windows. Only Linux has a drawn bar. Ask before using computer control. Enter with a real Malayalam keyboard needs a person. Choosing a library, Change… and Locate… through the Windows folder window still need a person.
- **Repository** The workspace root is its own Git repository on `main`, with the public remote `origin` at https://github.com/santhoshjanan/neoflash. Push or publish only when the writer asks. `target/` and `reference/` are ignored. Recreate the pinned NEO checkout from [discovery](../discovery.md). The nested reference keeps its own history.
- **Release** [NeoFlash 0.11.0](https://github.com/santhoshjanan/neoflash/releases/tag/v0.11.0) and [NeoFlash 0.10.0](https://github.com/santhoshjanan/neoflash/releases/tag/v0.10.0) were published as pre-releases on 24 December 2026, on the writer's instruction. Do not move the tags `v0.11.0` or `v0.10.0`, or publish them again. Both were built from their tags with private paths removed. All 282 tests passed from the 0.10.0 tag and 306 from the 0.11.0 tag. `neoflash.exe` SHA-256: 0.11.0 `fdabb175e0927f49ff284c85642672076290cf6d06f954b74e003e4be36b93e1`, 0.10.0 `749284febb9be44c4852f0749c01f330ed7fa2a2b4128e03d08b179581775600`. All ten downloads matched the signed files. The writer had not reported trying either.
- **Release** [NeoFlash 0.9.0](https://github.com/santhoshjanan/neoflash/releases/tag/v0.9.0) was published as a pre-release on 24 December 2026. Do not move the tag `v0.9.0` or publish it again. It was rebuilt from the tag with private paths removed, so its hash differs from the local build in the review: SHA-256 `d0e427400c09fa0a26a67cb83b6c7953be122982a503497171b565edde2ca221`. All five downloads matched the signed files.
- **Release** [NeoFlash 0.8.0](https://github.com/santhoshjanan/neoflash/releases/tag/v0.8.0) was published as a pre-release on 24 December 2026. Do not move the tag `v0.8.0` or publish it again. The published program was rebuilt from the tag with private paths removed (`--remap-path-prefix`), so its hash differs from the local build in the review: SHA-256 `f04f595599f653bdfb94ff949813aff36f322da7653ac2f024abe0711f460ca5`. The program and checksum list have GPG signatures. There is no Windows code-signing certificate, and the public key is not published.
- **Windows Defender** An earlier local build was quarantined as `Trojan:Win32/Bearfoos.B!ml`, probably a false alarm. Scans of 0.8.0 found no threats. Controlled folder access blocks NeoFlash in Documents. Do not turn protection off or add exclusions for the writer.
- **Environment** PowerShell 7 was not installed on this machine. `check.ps1` runs under Windows PowerShell 5.1. For hands-on checks start the app with `LOCALAPPDATA` set to a disposable folder, so the writer's own draft, settings and list are never touched. For imports set `USERPROFILE` too, because copies go to the home folder. Set both only for the test process. Cargo works offline here with `CARGO_NET_OFFLINE=true`.
- **Hands-on test data** The made-up library and helper scripts were temporary and are not in the repository. To repeat a check, write a small NEO library: `library.json`, and for each book `book.json` with `chapters/<id>.html`. Include Malayalam, a footnote, a hidden paragraph, a damaged chapter and one long book. Import it with **Import…**, or copy it and add `neoflash-copy.txt`, whose first line is `NeoFlash working copy 1`. Keep the original and compare its hashes afterwards.
- **Check with NEO's code** Run `node tools/check-neo-copy.js <original> <copy> --arranged <book>`, with `--changed <book>/<chapter>` for each edited chapter. Save its output as UTF-8, set `NEOFLASH_COPY` to the copy and `NEOFLASH_NAMES` to that file, then run `cargo test --release --locked names_match -- --ignored`. In a normal run this one test is ignored on purpose. NEO writes `_catalog.txt` when its own code saves a book, so leave that file out of the comparison.
- **Instructions** [Shared agent instructions](../../AGENTS.md) and [Claude entry point](../../CLAUDE.md) point here. Check local edits before starting.
## What governs a change

1. Read [product commitments](../../PRODUCT.md) and the dated writer decisions below. A later explicit writer decision supersedes an earlier proposal. Record the reason and update affected docs together.
2. Use the pinned [NEO reference](../discovery.md) for behavior the writer has not changed. Consult source and tests alongside screenshots. Resolve discrepancies in the design before implementing. Use the [terminology register](../terminology.md) for display labels and stored values.
3. Pick one [parity family](../parity.md) and a testable case. Write the expected writer action, result, failure path, exclusions and evidence needed. Keep deferred work visible. Discuss scope changes before adding them to the active step.
4. Use Superpowers brainstorming for changed behavior, review the design with a fresh builder and obtain writer approval. Use writing-plans for small tasks with files, interfaces, failing cases and commands. Use mockups for visual review. Record which screens were accepted.
5. Implement the approved slice with test-driven development. Reproduce bugs before fixing them. Run the [native checks](../testing.md) and hands-on cases, then review code and verify the result. Record the exact build, environment and remaining gaps. Keep a mockup, a passing unit test and a verified writer workflow distinct.

## Decision log

| Date | Scope | Decision | Reason |
|---|---|---|---|
| 2026-12-23 | R1–R3, W1 | Recovery, then resume, then setup or Bookshelf. Keep save state and count while typing. | Preserve work and remove interruptions. |
| 2026-12-23 | A01, M02 | Explorer, Architect and independent English and Indic typography. | Explain the starting action and support mixed writing. |
| 2026-12-23 | B1–B2 | Build the Bookshelf and library first after walkthroughs. Automatically list opened text files. | Writers can return to existing work immediately. |
| 2026-12-23 | B3 | Import NEO as a separate working copy. | The original library remains untouched. |
| 2026-12-23 | T1: R1–R3, B1–B3 | Approve the launch and Bookshelf screen behavior for the walkthrough. | Settle recovery, missing files, text links and import before native work. |
| 2026-12-23 | T1 labels and choices | Approve the eleven labels and three choices listed in the walkthrough. | Recovered work is saved before leaving, and same-titled files can be told apart. |
| 2026-12-23 | T2: W1–W3 | Approve the studio, chapter list and Outline behavior for the walkthrough. | Keep writing quiet and protect text through structural edits. |
| 2026-12-23 | T2 labels and choices | Approve the seven labels and three choices listed in the walkthrough. | Sections stay with their promoted chapter, titled entries are protected, and small Malayalam text stays readable. |
| 2026-12-23 | T3: W4–W6 | Approve Notes, Darlings and Snapshots for the walkthrough. Ask before uncertain restores, and let Ctrl+S save and take a snapshot. | Text is never moved, replaced or deleted without a way back. |
| 2026-12-23 | T3 labels and choices | Approve the seven labels and four choices listed in the walkthrough. Ctrl+S in library books saves and takes a snapshot, replacing the snapshot-only plan. Plain text files still only save. | Later work and notes survive a restore, and one key protects both the file and its history. |
| 2026-12-23 | T4: O1–O4 | Approve Options for the walkthrough. Turn all on skips Vim, changing Count can ask first, and failed saves are shown. | Settings never hide existing work or change typing by surprise. |
| 2026-12-23 | T4 labels and choices | Approve the labels and two choices listed in the walkthrough. | A changed count cannot leave a sprint in mixed units, and Notes never opens on a page that is switched off. |
| 2026-12-23 | T5: G1–G8 | Approve Goals for the walkthrough. Words that only come back never count as new, the chart has readable numbers, and rejected entries, failed saves and ended sprints are shown. | Today should measure new writing, and nothing should change without the writer knowing. |
| 2026-12-24 | T5 labels and choices | Approve the labels and four choices listed in the walkthrough. | Each chart keeps a readable scale, units are never mixed, and moved words are not counted as new. |
| 2026-12-24 | N1: B1–B2, R1 | Agree to the N1 behavior in the design and start the native build. | Writers can find and reopen their text files. |
| 2026-12-24 | W1, chapter labels | Add Format → Typography… in N3. Write "Chapter 1", not "Chapter One". | Fonts stay reachable after setup, and numbering follows NEO. |
| 2026-12-24 | N1 build and labels | Approve the native Bookshelf in 0.5.0 and the labels added with it. Plan N2 next. | The first native slice works on real files. |
| 2026-12-24 | N2 plan: B3 | Approve the N2 plan. Imported books are read only until N3, copies go to `NeoFlash` in the home folder, and Change…, Making a copy… and Reading only are added. | Today's plain-text page would erase formatting on save, and Documents is often synced. |
| 2026-12-24 | N2 build and messages | Approve 0.6.0 and the two messages added with it. Plan N3 next. | Imported books can be read, and originals stay untouched. |
| 2026-12-24 | N3 plan: R1–R2, W1–W2 | Approve the N3 plan and its five choices, and build Part 1 as 0.7.0: one chapter on the page, 0.6.0 copies stay Reading only, footnotes and flags are protected, both versions are kept when a file changed elsewhere, and the new labels. | Formatting and earlier copies stay safe while editing begins. |
| 2026-12-24 | N3 Part 1 build and messages | Approve 0.7.0 and the messages added with it. Plan Part 2 next. | Imported books can be written in, and NEO reads the result. |
| 2026-12-24 | N3 Part 2 plan: W2, E01, E05, E06 | Approve the Part 2 plan and its five choices, and build 0.8.0: titled entries are never removed or joined, empty entries can leave the list, chapter files are never deleted, a held Enter only makes paragraphs, and the new labels. | Chapters can be arranged without losing titles, notes or words. |
| 2026-12-24 | N3 Part 2 build and messages | Approve 0.8.0, with the two messages added with it. Do not start Part 3 (0.9.0) yet. | Chapters can be arranged, and the writer decides when the next build begins. |
| 2026-12-24 | N3 Part 3 start | Continue with 0.9.0. The hold is lifted for planning. | Detailed plan first, then review. |
| 2026-12-24 | N3 Part 3 build | Approve 0.9.0. | N3 is complete. Release and N4 wait to be asked for. |
| 2026-12-24 | Release 0.9.0 | Release v0.9.0. | Published as a pre-release, signed like 0.8.0. |
| 2026-12-24 | N4 Build 1 and after | Proceed. Do not wait for my approvals. | Choices made meanwhile are written in the N4 plan for the writer to check. No release or push. |
| 2026-12-24 | N4 plan | Approve the plan with its six choices. Setup appears when a book is first made, without drop caps, and Options shows only what works. | Two builds, 0.10.0 and 0.11.0. |
| 2026-12-24 | Part 3, menus | Use native Windows menus, not a drawn menu bar, with their mnemonics and shortcuts. "Not try. do native menu." | Replaces choice 1 of the plan. |
| 2026-12-24 | N3 Part 3 plan | Approve with the six recommended choices and start Task 14. | Build task by task. |
| 2026-12-24 | README, purpose | Credit Hugh Howey and NEO, and state why NeoFlash exists: Electron is bulky and heavy, and NeoFlash should be light as a feather. | Weigh size and memory in every later choice. |
| 2026-12-24 | N4, setup and new books | "For both scenarios, follow what Neo does." Setup is asked at first start, not by New. A new book opens on its title page without chapters. | Replaces choice 3 of the N4 plan and the Title and author window. |
| 2026-12-24 | Release 0.10.0 and 0.11.0 | Release v0.10.0 and v0.11.0 | Both published as pre-releases, signed like 0.9.0. |
| 2026-12-24 | N4, menus on Linux | "Build it for Linux": NeoFlash draws a menu bar on Linux only. Windows keeps its native menus. | Linux has no menu bar that an Iced window can use. |

## Upstream review

Weekly and before releases, use the [fetch and compare procedure](../discovery.md#tracking-hughs-changes). This is a manual cadence. Record even a review with no changes. For each difference classify bug fix, new feature, changed default or format change. Link a test, decide match, deliberate improvement or defer, and record the reason. Never automatically merge upstream code. Advance the baseline only after triage. Keep historical specs tied to their original revision.

| Review date | Compared revisions | Cases | Outcome |
|---|---|---|---|
| 2026-12-23 | Initial pinned d01b351 | V01, V06, A01, E05 | Audited local reference and writer screenshots. Native verification pending. |

## Reusable checkpoint record

Copy this block into the active plan or its linked review log. Link from the owning parity row once evidence exists.

- Build, date, OS, input method, fonts and scale
- Case ID, pinned SHA and source or writer decision
- Expected action and outcome, actual outcome and deliberate differences
- Automated command and result, manual steps and evidence link
- Review decision, unresolved risks and next single task

Use **Pending** before implementation, **Partial** for incomplete coverage, **Verified** only for recorded passing cases on the named platform and **Deferred** with a reason and revisit condition. Reopen a case when upstream behavior or a regression invalidates its evidence.
