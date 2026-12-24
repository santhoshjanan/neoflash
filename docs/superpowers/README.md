# NeoFlash delivery process

**Current checkpoint · 23 December 2026** Review the [design](specs/2026-12-23-neoflash-design.md) and [plan](plans/2026-12-23-neoflash.md). Next is T1, the launch and Bookshelf walkthrough. The first native milestone is N1, the working Bookshelf and library model. The [prototype plan](plans/2026-12-23-prototype.md) remains historical.

### Handoff for the next session

- **State** The 0.4.0 Rust prototype remains unchanged. The last recorded Windows check passed 38 tests with 88.21% line coverage. This is historical evidence. Recheck after changes.
- **Review first** The writer approved the visual direction and library decisions below. The full spec and walkthroughs still need review. The design and plan above include proposed Painted covers cases C1–C5. No API integration or paid requests have been approved.
- **T1 progress** Reviewed the mockup and recorded the failing route check in [the T1 evidence](../design/review.md#t1-review-evidence--23-december-2026). Changed only `docs/design/review.md`, the active plan and this file. Mockup and Rust code are unchanged. Native checks were not run because no code changed.
- **Pending decision** The writer has not yet approved the T1 screen behavior or the full spec. Painted covers C1–C5 also remain a proposal.
- **Next action** Get approval of the T1 design, then build its missing review states, starting with recovery, missing files and automatic text links. Fix the lost return focus and clipped long Malayalam titles in the same pass. Keep N1 for after the visual walkthroughs.
- **Workspace** [Shared agent instructions](../../AGENTS.md) and [Claude entry point](../../CLAUDE.md) point here. At handoff the workspace root had no Git repository. The nested reference has its own history. Check local edits before starting.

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
