# NeoFlash delivery process

**Current checkpoint · 23 December 2026** Review the [design](specs/2026-12-23-neoflash-design.md) and [plan](plans/2026-12-23-neoflash.md). T1, the launch and Bookshelf walkthrough, is built and approved. T2, the studio, chapters and Outline, is also built and approved. T3, Notes, Darlings and Snapshots, is also built and approved. T4, Options, is also built and approved. T5, Goals, has been reviewed and its design awaits approval. The first native milestone is N1, the working Bookshelf and library model. The [prototype plan](plans/2026-12-23-prototype.md) remains historical.

### Handoff for the next session

- **State** The 0.4.0 Rust prototype remains unchanged. The last recorded Windows check passed 38 tests with 88.21% line coverage. This is historical evidence. Recheck after changes.
- **Review first** The writer approved the visual direction and library decisions below. The writer approved the T1, T2, T3 and T4 screen behavior on 23 December 2026. The rest of the spec still needs review. The design and plan above include proposed Painted covers cases C1–C5. No API integration or paid requests have been approved.
- **T1 progress** Built the approved states in `docs/design/launch.js`, `index.html`, `shelf.js` and `shelf.css`. Routes and expected results are in [the walkthrough](../design/walkthrough.md), and checks are in [the T1 results](../design/review.md#t1-walkthrough-results--23-december-2026). Rust code is unchanged.
- **T2 progress** Built `docs/design/studio.html`, `studio.css` and `studio.js`. Checks are in [the T2 results](../design/review.md#t2-walkthrough-results--23-december-2026). Rust code is unchanged, so native checks were not rerun.
- **T3 progress** Extended the same three studio files with Notes, Darlings and Snapshots. Checks are in [the T3 results](../design/review.md#t3-walkthrough-results--23-december-2026). Rust code is unchanged, so native checks were not rerun.
- **T4 progress** Built `docs/design/options.js` and `dialogs.css`, opened from `studio.html`. Checks are in [the T4 results](../design/review.md#t4-walkthrough-results--23-december-2026). Rust code is unchanged, so native checks were not rerun.
- **Pending decisions** The [T5 proposed design](../design/review.md#t5-proposed-design--awaiting-approval). Painted covers C1–C5, the last open T1 step, is held for a separate review. The rest of the spec is not approved.
- **Next action** After the writer approves the T5 design, build `docs/design/goals.js` as the plan describes. Only the first T5 step, the missing case, is done. Keep N1 for after the visual walkthroughs.
- **Repository** The workspace root is now its own Git repository on `master`, with no remote. `target/` and `reference/` are ignored. Recreate the pinned NEO checkout from [discovery](../discovery.md). The nested reference keeps its own history.
- **Environment** PowerShell 7 was not installed on this machine. `check.ps1` passed under Windows PowerShell 5.1 on a fresh clone of the baseline commit, with 38 tests and 88.21% line coverage.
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
