# Native editor prototype implementation plan

**Goal** Validate English and Malayalam editing on Windows before choosing a permanent architecture.
**Architecture** Keep UTF-8 storage independent of the native editor. Use Iced 0.14 with software rendering and cosmic-text.
**Spec** [Discovery](../../discovery.md) and [testing](../../testing.md).

## Global constraints
No WebView, no real manuscripts in tests, no writes to the reference library. This experiment covers plain text.

## Review focus
Check invalid input, concurrent disk changes, accidental close, composition confirmation and cluster deletion.

### Task 1 — Storage
- [x] In src/document.rs test round trips, invalid UTF-8 and changed files. Run cargo test and confirm failures.
- [x] Implement Document::open and save with temporary replacement and conflict detection. Rerun tests.

### Task 2 — Editor
- [x] In src/main.rs test mixed typing, undo, cluster deletion and dirty state before implementing handlers.
- [x] Connect native text editor, font controls, file dialogs and close guard. Run cargo test and check the window with sample text, including IME confirmation if available.

### Task 3 — Evidence
- [x] Run formatting, Clippy, tests and release build. Record manual checks, sizes and remaining limitations in README.md.

