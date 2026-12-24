# How we will know NeoFlash works

Proposed acceptance policy for the [parity register](parity.md). The Windows prototype currently uses check.ps1 for automated coverage. See the [README](../README.md) for current scope.

## What the maintainer should see

Provide one command, `cargo xtask check`, once the workspace exists. It should print a plain-language summary and write a local HTML report. Include the feature ID, what the writer did, expected result, actual result, smallest reproducible input, operating system and a link to evidence. Use synthetic manuscripts. Never upload a real draft. Show skipped and manual checks separately from passes.

Example failure message

> M01 failed on Windows. Enter confirmed “കേരളം” and also created a paragraph. Expected one paragraph. Found two. Undo restored the previous text.

Keep ordinary tests available through `cargo test --workspace`. Document setup and exact rerun commands in the repository when tooling lands. Put a failing regression case in place before fixing each reproducible bug.

## Proposed merge and release gates

| When | Check | Required result |
|---|---|---|
| Every change | Formatting, Clippy, unit and integration tests on Windows, Linux and macOS | All required jobs pass. Identify target-specific skips explicitly. |
| Every change | [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) line reports for owned Rust code on a fixed CI platform | At least 85% overall and 95% separately for document operations, undo and storage. Report each component independently. |
| Every change | Required behavioral cases for shipped features | No failures or silent skips, even above the coverage threshold. New behavior includes a named case. |
| Nightly | Randomized editing, file corruption, forced termination, large books and native screenshot comparisons | Preserve failing seed and minimal fixture. Review image changes before accepting new baselines. |
| Before a beta | Real keyboards, exports, recovery and NEO round trips on claimed platforms | Record pass, fail or untested for every applicable combination. Block release on data loss, broken input or missing required evidence. |

Separate product logic from platform bindings so it runs headlessly. Report platform-specific gaps. Exclude generated and third-party code only, with a published exclusion list. Keep UI code visible. Record uncovered branches in critical paths even when line coverage passes. Do not treat a percentage as evidence that the text looks right.

## First automated cases

| ID | Exercise | Expected outcome |
|---|---|---|
| M01 | Replay start, successive preedits, commit and Enter, then undo and redo. Repeat with cancel, focus loss and save during composition. | No duplicate insert or structural Enter. Cancel preserves prior content. Preedit never reaches disk. One committed edit undoes cleanly. |
| M02 | Mix English and Malayalam, resize, select, paste and move across a wrapped line. Test direct replacement of surrounding text too. | No invalid UTF-8 offsets, detached marks or lost joiners. Caret and hit tests agree at valid stops. |
| E01 | Type one, two and three Enters outside composition. Undo each operation. | Match NEO paragraph, scene and chapter rules. Restore text, order and selection. |
| E06 | Generate valid edit sequences against a simple independent reference model. Undo all, then redo all. | Initial and final document states match exactly, including spans and chapter IDs. |
| S01 | Inject errors at create, write, flush and rename. Kill a child process mid-save and reopen. Test permission denied, disk full and cloud-only files. | Recover the complete old or new version. Never truncate or report a failed save as saved. Keep unsaved edits available for retry. |
| S02 | Two readers open A. First saves B. Second tries saving C. Repeat for formatting-only changes and deletion. | Neither version silently disappears. Check recoverability after restart. |
| L05 | Open a disposable NEO library, edit one chapter, reopen in NEO and reverse the direction. Include unknown fields and unsupported markup. | Unchanged files remain byte-identical. Preserve IDs, order, text, styles, notes and unknown data. Refuse unsafe writes. |
| M03 | Export mixed text to PDF, EPUB and DOCX. Inspect text and rendered pages independently. | No missing glyphs, clipped marks, split conjuncts or reordered words. Check embedded fonts and text extraction where applicable. |

## Windows field checks

NeoFlash 0.2.0 passed the normal restart check. The tester confirmed that all text present before closing the window returned on reopening. This report covers text restoration only. Cursor placement and uninterrupted Malayalam Phonetic composition during autosave still need separate hands-on checks.

## Malayalam review sheet

Windows Phonetic field report — basic typing, rendering, Backspace and cursor placement felt usable to the first tester. The candidate list for `shwaasochaasam` did not show the intended word among the visible choices. To isolate this, compare the same keystrokes in Notepad and NeoFlash with the same keyboard and preceding text. Record candidate differences separately from what appears after confirmation.

The automated case `malayalam_commit_in_a_sentence_survives_undo_redo_and_reopen` starts at the committed word. It inserts ശ്വാസോച്ഛ്വാസം before a period, checks the word count, undoes and redoes the insertion, then checks the saved bytes and reopened text.

Use the same fixture for paste and typing. Include English controls, punctuation, styled text, chapter openings, narrow wrapping and line endings.

| Case | Text |
|---|---|
| Vowel signs | കെ കേ കൈ കൊ കോ കൗ |
| Clusters | ക്ഷ ജ്ഞ ന്ത ന്ദ സ്ത്ര സ്വാതന്ത്ര്യം |
| Atomic chillus | ൺ ൻ ർ ൽ ൾ ൿ |
| Legacy encoding | Compare U+0D7B with U+0D28 U+0D4D U+200D. Preserve both input sequences exactly on save. |
| Mixed prose | “നീ എവിടെയാണ്?” she asked. ഞാൻ ഒരു English novel വായിച്ചു. |

1. On Windows repeat with Malayalam Phonetic, Keyman and KeyMagic. Record keyboard layout and version, build, font, scale and OS. Include a direct English keyboard control.
2. Confirm candidates appear near the caret where supported. Commit, cancel, switch languages, backspace, select, undo, redo, save and reopen. Compare with a trusted native editor using the same keyboard. Record natural deletion behavior per layout before freezing expectations.
3. Check with a fixed Malayalam font, then fallback, at 100% and 150% scaling. Capture approved samples per renderer and font version. Have a fluent reader review disputed glyphs and line breaks. Never regenerate expected images automatically after a failure.
4. Benchmark a release build on a named machine with empty, 100k and 500k word synthetic books. Record package size, cold start, idle memory, CPU and typing latency. Report results separately from correctness.

