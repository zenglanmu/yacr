# R119 — Drawing sheet format in `cad_status` + tray highlight

## Scope

- Additive `cad_status.sheetFormat` (current active paper sheet's standard A4..A0
  format, derived from the authoritative drawn frame).
- Drawing tray "图纸格式" row highlights the active format and shows the current
  format sentence from the host status.
- No new Rust command name, IPC channel or storage. `SHEETFORMAT
  <A4|A3|A2|A1|A0>` remains the only format-changing command.

## `cad_status.sheetFormat` contract

- Rust field: `CadStatus.sheet_format: Option<String>`,
  `#[serde(skip_serializing_if = "Option::is_none")]` in a
  `#[serde(rename_all = "camelCase")]` struct, so the wire key is
  `sheetFormat` and is **omitted** when absent (old status shape stays
  byte-identical apart from this additive key).
- Projection (`crates/cad-ui-core/src/session/snapshot/sheet_format.rs`):
  - no document → `None`;
  - active space `CadActiveSpace::Model` → `None`;
  - active space `CadActiveSpace::Paper { id }` →
    `cad_app::current_sheet_format(drawing, LayoutId(id))`;
  - the drawing's standard frame is recognized from the four border LINE rows
    `MAKEDRAWING`/`NEWSHEET`/`SHEETFORMAT` write on layer 0 in that layout's
    paper space (A4..A0 order); no standard frame → `None` (never a default
    guess);
  - otherwise `SheetFormat::token()` (`"A4"`, `"A3"`, `"A2"`, `"A1"`, `"A0"`).
- Carried through `assemble_status` (`sheet_format` parameter next to
  `document_kind`) into the real `CadStatus` produced by `CadSession::snapshot`;
  `unsupported_status` sets `sheet_format: None`.
- `SheetFormat::token()` already existed; reused. `current_sheet_format` is now
  `pub` and re-exported as `cad_app::current_sheet_format` for the shared status
  projection (one authoritative recognition, no duplicate frame matching).

## Drawing tray UI rules

- `DrawingSheetsBody` reads `shell.status?.sheetFormat ?? null`; it never
  guesses or locally optimistically updates the current format.
- Matching `SHEETFORMAT` button gets class
  `drawing-sheet-format__button is-active` and `aria-pressed={true}`; other
  buttons are not pressed. Existing click funnel
  (`run(\`SHEETFORMAT ${option}\`)`), disabled rule (`activeSheet === null`) and
  single `invoke('cad_command')` funnel are unchanged.
- When the host reports a format, a `drawing-sheet-format__current` span after
  the buttons renders `drawing.sheet.format_current` with `{format}`.
- Older hosts omitting `sheetFormat` (or `null`): no button is pressed, no
  `is-active` class, and no current-format span is rendered.
- Unknown token (e.g. `A9`): tolerated by the status validator; matches no
  button (no highlight), and the current sentence renders the host token
  verbatim.

## i18n

- New paired keys:
  - `zh-CN.json`: `"drawing.sheet.format_current": "当前：{format}"`
  - `en.json`: `"drawing.sheet.format_current": "Current: {format}"`
- No other i18n key was added or renamed. TS/TSX contains no hard-coded CJK.

## Test sync

- `crates/cad-ui-core/src/session/tests/tests_commands/status_projection/sheet_format_projection.rs`
  (new, registered in `status_projection.rs`):
  - default `MAKEDRAWING` A4 sheet → `Some("A4")`, wire
    `"sheetFormat":"A4"`;
  - `SHEETFORMAT A3` → `Some("A3")` and `SHEETFORMAT A4` → `Some("A4")`;
  - no document → `None` and serialized status has no `sheetFormat` key;
  - model space active → `None` and no `sheetFormat` key;
  - paper layout with no standard frame → `None` and no `sheetFormat` key.
- Existing direct `assemble_status` test call sites updated with the new
  `sheet_format` argument (`None`); `shell/tests.rs` `CadStatus` literal updated
  with `sheet_format: None`.
- Frontend `test/sheet-format-tray.test.ts` updated: template-literal
  `is-active` class, `aria-pressed`, `currentFormat` read from
  `shell.status?.sheetFormat`, conditional current-format span, catalog values,
  active/current CSS selectors. Existing `invoke('cad_command')` count (2), no
  `fetch`/`localStorage`, no CJK, and `SheetList.tsx` ≤ 1000 lines assertions
  stay.
- Frontend `test/cad.test.ts` updated: `sheetFormat` string/unknown/null
  accepted, non-string values rejected with `CAD_STATUS_INVALID` (same rule as
  `documentKind`).

## Main-control verification commands (all NOT RUN in this lane)

```bash
cargo test -p cad-ui-core sheet_format_projection --locked
cargo test -p cad-ui-core document_kind_projection --locked
cargo test -p cad-ui-core --locked
cargo test -p cad-host --locked
cargo test -p cad-app sheet_format --locked
(cd apps/desktop-ui && node --test test/sheet-format-tray.test.ts)
(cd apps/desktop-ui && node --test test/cad.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

Status: **NOT RUN** (this lane only edited source, tests and documentation; no
`cargo test`/`cargo build`/`cargo check`/`npm test`/`npm run build`/`npx tsc`/
screenshot commands were executed).

## Real-host probe expectation

- Start a session with a document and run `MAKEDRAWING`: `cad_status.sheetFormat`
  is `"A4"` and the A4 button in the Drawing tray is active/highlighted with the
  "当前：A4"/"Current: A4" sentence.
- Click the A3 tray button (`SHEETFORMAT A3`): after the status refresh
  `cad_status.sheetFormat` is `"A3"`, the A3 button is active and the sentence
  updates; A4 is no longer pressed.
- Switch to model space or a layout without a standard frame: `sheetFormat` is
  omitted and no button is highlighted (probe is synthetic/host evidence only;
  not GPU/pixel/real-product acceptance).
