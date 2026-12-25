# Round 99 — mechanical UI drawing BOM panel actions (lane `bompanel`)

Branch: `solidworks/r99-bompanel` (worktree
`/home/zenglanmu/sources/rust/yacr-worktrees/r99-bompanel`, based on main
`8a1bf172d`).

## Scope

The Drawing BOM tray panel now exposes three already-existing typed commands
through the existing `invoke('cad_command', { command })` funnel:

- **CSV export** — `BOMEXPORT <path.csv>`.
- **Cross-sheet roll-up** — `BOMROLLUP`.
- **Derived columns** — `BOMDERIVED ADD <KEY> <HEADER> <SOURCE>` and
  `BOMDERIVED DELETE <KEY>`.

No Rust/backend, IPC catalog, storage, `.ymodel` table, format minor or command
id changed. The host commands and their grammars already existed
(`crates/cad-ui-core/src/session/bom_export.rs`,
`crates/cad-ui-core/src/session/drawing_arguments/rollback_argument.rs`,
`crates/cad-app/src/app_drawing_bom_derived.rs`); this slice is only the UI
entry point plus local argument-shape checks and paired i18n copy.

## Helper builders (`apps/desktop-ui/src/domains/drawing/bom.ts`)

- `bomExportCommand(path)` returns `BOMEXPORT <path.csv>` or `null`. The whole
  trimmed path is kept (including spaces and typed case); an empty path, a
  control character (`\u0000-\u001f`, `\u007f-\u009f`), or a missing `.csv`
  suffix (case-insensitive) returns `null`. Mirrors the `BOMEXPORT` argument
  parse in `argument-commands.ts`; the host owns the write and its refusals.
- `bomDerivedAddCommand(key, header, source)` returns
  `BOMDERIVED ADD <KEY> <HEADER> <SOURCE>` or `null`. Key and source are
  trimmed and upper-cased, must match `/^[A-Z][A-Z0-9_]{0,15}$/`, and cannot be
  the built-in `ITEM`/`PART`/`QTY` keys. The header is trimmed, must be
  non-empty (`1..=24` characters) and control-character free; internal spaces
  are kept as the middle tokens, matching the host parser where the last token
  is the source. The host still checks that the source names a defined extra
  column, that the key is free and the 4-column derived cap.
- `bomDerivedDeleteCommand(key)` returns `BOMDERIVED DELETE <KEY>` or `null`
  under the same key grammar.
- `bomRollupCommand()` is retained and returns `BOMROLLUP`.

## Panel behaviour (`apps/desktop-ui/src/domains/drawing/BomPanel.tsx`)

- **Export**: one CSV-path input and one Export button. The destination is
  validated locally with `bomExportCommand(exportPath)`; an invalid path sets
  the panel's existing `error` state (`drawing.bom_panel.export_invalid`) and
  never dispatches. A valid path is sent through `run()` and the single
  `cad_command` funnel; the input is cleared only after the host accepts. No
  export result, byte count or file content is fabricated — the host status
  line is authoritative. The controls are disabled when `bom === null` (no
  active-sheet BOM / no document). Export remains available on a read-only
  roll-up table because the host supports exporting it.
- **Roll-up**: the Roll up BOM button uses `bomRollupCommand()`. Because
  `BOMROLLUP` writes onto the **empty** active sheet and the host refuses
  `drawing.bom_exists` otherwise, the button is enabled only when
  `bom === null` and `activeSpaceOf(shell.status).kind === 'paper'` (document
  present, active space is a paper sheet). With no document/model space or an
  existing BOM (ordinary or roll-up), the button is disabled and its
  `title` explains why (`drawing.bom_panel.rollup_needs_sheet` /
  `drawing.bom_panel.rollup_needs_empty`). Host refusals such as
  `drawing.bom_rollup_*` are shown verbatim through the same `role="alert"`
  error state.
- **Derived columns**:
  - Every `bom.derivedColumns` entry is listed read-only with its key, header
    and source plus a Delete button calling
    `bomDerivedDeleteCommand(column.key)`. Each row's derived cell renders the
    host-reported `row.derived?.[column.key] ?? ''`; the panel never recomputes
    or guesses a value.
  - The add row has key, header and source inputs and an Add derived column
    button calling `bomDerivedAddCommand(key, header, source)`. Invalid local
    input sets `drawing.bom_panel.derived_invalid` and does not dispatch; on
    host acceptance the three inputs are cleared.
  - In the read-only roll-up state (`bom.rollup === true`) the derived delete
    and add controls are disabled, matching the existing roll-up row-control
    strategy; the existing roll-up hint remains visible.
- All actions reuse the existing `run()`, `error` (`role="alert"`), `nonce`
  refresh and command-log effect. No second error state or command funnel is
  introduced; `invoke('cad_command', ...)` remains the only invoke call in the
  panel. Empty/no-document states and existing row/template/column controls are
  preserved.
- No new Chinese/CJK literal in TS/TSX; all new copy is in
  `crates/cad-ui-core/i18n/{zh-CN,en}.json` with matching keys and
  placeholders. The only new CSS rule is scoped to the existing
  `.drawing-bom-panel__row .drawing-bom-panel__path` selector in
  `apps/desktop-ui/src/style.css`.

## Files changed

- `apps/desktop-ui/src/domains/drawing/bom.ts`
  — `bomExportCommand`, `bomDerivedAddCommand`, `bomDerivedDeleteCommand`;
  retained `bomRollupCommand`; header comment noting these are UI entry points
  for existing typed commands.
- `apps/desktop-ui/src/domains/drawing/BomPanel.tsx`
  — export input/button, roll-up button with paper/empty-sheet gating and
  titles, derived column list/add/delete UI, `row.derived` display retained.
- `apps/desktop-ui/src/style.css`
  — `.drawing-bom-panel__path` width/flex rule nested under the existing BOM
  row selector.
- `crates/cad-ui-core/i18n/{en,zh-CN}.json`
  — paired keys `drawing.bom_panel.{rollup,rollup_needs_empty,
  rollup_needs_sheet,export,export_path,export_placeholder,export_invalid,
  derived_title,derived_empty,derived_delete,derived_key,derived_header,
  derived_source,derived_add,derived_invalid}`.
- `apps/desktop-ui/test/drawing-bom-panel-actions.test.ts` (new)
  — helper grammar cases for export/derived/delete/roll-up, panel source
  assertions (single invoke funnel, source gating, `row.derived`, no
  localStorage/@tauri-apps, no new command literals), paired i18n keys, file
  line ceiling and CSS placement.
- `docs/validation-mechanical-ui-r99-bompanel.md` (this file).

No Rust source, desktop shell, command catalog, tray/ribbon wiring, test
fixtures or existing test assertions required changes.

## Boundaries / risks

- Derived cells are display-only; their values come from the host's
  `cad_status.drawingBom.rows[].derived`, not from a UI formula. A host without
  a derived value shows the empty string.
- Roll-up tables are read-only in the panel: row edits and derived management
  are disabled. The host remains the authority and would refuse edits with
  `drawing.bom_rollup` if reached by another route.
- `BOMEXPORT` writes through the host named-file channel and may be refused on
  captures without a writable filesystem (`unsupported-runtime: bom-export`);
  the panel does not intercept or mask those errors.
- The local derived header length check uses JavaScript string length (the same
  convention as `bomColumnAddCommand`), while the host enforces a 24-byte UTF-8
  header; a multi-byte header may pass locally and still be refused verbatim by
  the host.
- Roll-up button placement intentionally follows the agreed host-semantics
  resolution: it lives in the panel with `bom === null` and paper-space gating,
  not disabled on every `bom === null` (which would make a successful
  `BOMROLLUP` unreachable from the panel).

## Validation commands (main controller)

All commands below are **NOT RUN** by this sub-agent.

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r99-bompanel

# Targeted frontend suites
(cd apps/desktop-ui && node --test \
  test/drawing-bom-panel-actions.test.ts \
  test/drawing-domain.test.ts \
  test/drawing-tables-panel.test.ts \
  test/ui-copy-clean-batch4.test.ts)

# Full frontend type check + tests + production build
(cd apps/desktop-ui && npm test && npm run build)

# Static gates
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

No Rust source changed, so no new Rust test is required; existing
`cad-ui-core`/`cad-app` BOM tests remain the backend contract.

## Evidence boundary (all NOT RUN)

- NOT RUN: any `cargo test` / `cargo build` / `cargo check` / `cargo clippy` /
  `cargo fmt --check`.
- NOT RUN: `npm test`, `npm run build`, `npx tsc`, any `node --test` suite.
- NOT RUN: any browser/desktop UI render, screenshot, DOM, GPU or pixel check.
- NOT VERIFIED: that the panel and new test compile/pass; no build or test
  command was executed.
- NOT VERIFIED: live host IPC acceptance or refusal text for a real panel
  dispatch; no UI run was performed.
- Only local non-build check performed by this sub-agent: `python3` parsed both
  i18n JSON catalogs and compared the `drawing.bom_panel.*` key sets (all keys
  used by the panel exist in both; no missing/mismatched keys).
