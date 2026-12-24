# NeoFlash discovery

The target is a fully native Rust desktop application matching [NEO 2.0.3](https://github.com/hughhowey/neo/tree/d01b3518900133ae846f9881454ce9a62e55ba16), then tracking upstream changes. Windows comes first for English and Malayalam. macOS and Linux remain desktop targets. This is a source audit and a proposal for evaluation. No runtime compatibility has been established.

Start with the [parity register](parity.md) to see what a writer should be able to do. The [test strategy](testing.md) explains how to check it and what should prevent a release.

## What carries over

- NEO builds a chapter as editable HTML. Follow `app/editor.js` → `app/typing.js` and `app/typing-rules.js` → `app/undo.js` and `app/saving.js`. The renderer calls through `preload.js` into Electron handlers in `main.js`. Keep the visible behavior. Replace the browser selection, layout and disk bridge.
- In the library, `library.json` stores library state including options. Each book has `book.json`, `chapters/<id>.html`, `notes.html`, `outline.html` and `darlings.json` (main.js around 1086). Preserve IDs and metadata order. A plain UTF-8 editing demo alone cannot demonstrate NEO compatibility.
- The save path includes delayed saves, comparison with expected disk contents, conflict copies, durable replacement, local recovery copies, snapshots and daily backups. Inspect `persistChapter`, `keepOtherDeviceVersion`, `writeFileDurable`, `chapter:write` and `keepLastWords` before designing storage. A cloud placeholder or unreadable chapter must never be treated as an empty chapter.
- Typography is used outside the editor. Check shelf covers, cards, word goals, footnotes and exports independently. NEO uses browser print layout and Paged.js. Native pagination and font embedding deserve a separate feasibility check.
- The baseline has 12 optional feature groups in `app/core.js`. Preserve disabled settings and existing formatted content. Keep optional network actions such as painted covers separate from offline writing.

## Malayalam findings

NEO already tracks composition in [typing.js](https://github.com/hughhowey/neo/blob/d01b3518900133ae846f9881454ce9a62e55ba16/app/typing.js#L148-L172). Its [capOf](https://github.com/hughhowey/neo/blob/d01b3518900133ae846f9881454ce9a62e55ba16/app/typing-rules.js#L150-L161) uses grapheme segmentation when available. Neither finding rules out rendering faults. The source audit found no explicit Malayalam case in the JavaScript tests. Reproduce using typed and pasted copies of the same phrase, first with a known Malayalam font, then fallback, with drop caps on and off. Compare underlying text, displayed text and exported output to localize the fault.

## Native candidates

| Candidate | Why try it | What could rule it out |
|---|---|---|
| Iced custom editor with cosmic-text | [Iced IME events](https://docs.iced.rs/iced/advanced/input_method/enum.Event.html) and [cosmic-text](https://docs.rs/cosmic-text/latest/cosmic_text/) provide a path to native input, shaped layout and font fallback. First choice to prototype. | Inconsistent hit testing, candidate positioning or rich spans during composition. Test the native renderer's size and idle memory. |
| winit with Parley | [winit composition events](https://docs.rs/winit/latest/winit/event/enum.Ime.html) and [Parley editing operations](https://docs.rs/parley/latest/parley/editing/struct.PlainEditorDriver.html) give finer control over layout and selection. | More window, accessibility and UI work. Validate Windows input integration separately from shaping. |

Neither API guarantees that a specific keyboard works. Test both composition events and direct edits to surrounding text. If both fail with the same input method, inspect Windows text services integration before changing the shaper. Keep committed text and undo history independent of either toolkit. Translate platform offsets at the adapter boundary. Keep transient composition out of saved text.

## Tracking Hugh's changes

The local shallow clone is in `reference/neo`. To recreate it, clone https://github.com/hughhowey/neo.git there and check out the full commit linked above. Keep it separate from NeoFlash source. Retain upstream MIT attribution for any reused code or fixtures.

Suggested weekly review from the workspace root, plus a review before releases. These commands leave the reference working tree pinned.

```powershell
git -C reference/neo fetch origin main
git -C reference/neo log --oneline d01b3518900133ae846f9881454ce9a62e55ba16..origin/main
git -C reference/neo diff --stat d01b3518900133ae846f9881454ce9a62e55ba16 origin/main
```

Review changed tests, menus, storage, translations, release notes and defaults even when the release notes omit a change. Record each behavior change with the upstream SHA, parity ID, expected result and regression case. Track bug fixes separately from new features. Advance the reviewed SHA and local checkout together only after triage. Keep pending work open until verified. No recurring job is installed.
