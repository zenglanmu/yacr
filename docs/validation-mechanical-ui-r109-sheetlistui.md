# Round 109 — mechanical UI sheet format selection (lane `sheetlistui`)

Branch: `solidworks/r109-sheetlistui` (worktree
`/home/zenglanmu/sources/rust/yacr-worktrees/r109-sheetlistui`, based on main
`78897c341`).

## Scope

The Drawing tray panel's sheet list now offers a paper-format choice for the
**new sheet** action. The panel sends the already-defined host line
`NEWSHEET [A4|A3|A2|A1|A0]` through the existing
`invoke('cad_command', { command })` funnel; the Rust-side typed argument
(`NEWSHEET <format>`, case-insensitive on the host; bare `NEWSHEET` stays A4)
is implemented by the parallel `sheetformat` lane in the same round. This lane
changes only frontend source, frontend tests, paired i18n copy, minimal CSS and
this document.

No Rust source, command catalog, argument-command table, ribbon row, help
entry, IPC channel, storage, `.ymodel` table or format minor changed.

## Helper API (`apps/desktop-ui/src/domains/drawing/sheet-actions.ts`)

- `export type SheetFormat = 'A4' | 'A3' | 'A2' | 'A1' | 'A0'`.
- `export const SHEET_FORMATS: readonly SheetFormat[] = ['A4', 'A3', 'A2', 'A1', 'A0']`
  — paper-size order (A4 first, A0 last); labels are the format itself (the
  option text/value is the language-neutral `'A4'`…`'A0'` literal).
- `export const DEFAULT_SHEET_FORMAT: SheetFormat = 'A4'`.
- `export function isSheetFormat(value: unknown): value is SheetFormat` —
  runtime guard for `<select>` values: only the exact uppercase canonical
  strings are accepted (`'a4'`, `'A5'`, `' A4'`, non-strings are rejected).
- `export function sheetFormatCommand(format: string): string | null` — runtime
  validated line builder: `'A4'` → `'NEWSHEET'` (legacy bare form); `'A3'`/
  `'A2'`/`'A1'`/`'A0'` → `'NEWSHEET <format>'`; anything else → `null`.
- `export function newSheetCommand(format: SheetFormat = DEFAULT_SHEET_FORMAT): string`
  — legacy call site preserved: `newSheetCommand()` and `newSheetCommand('A4')`
  both return `'NEWSHEET'`; other formats return `'NEWSHEET <format>'`. A
  runtime value outside `SHEET_FORMATS` (only reachable through a cast) falls
  back to the default `'NEWSHEET'` instead of being forwarded. Return type is
  widened from the literal `'NEWSHEET'` to `string`; the runtime literal
  assertion for the old bare call is kept.

## Panel behaviour (`apps/desktop-ui/src/domains/drawing/SheetList.tsx`)

- New local state `format` (`useState<SheetFormat>(DEFAULT_SHEET_FORMAT)`,
  initial value `'A4'`). It is view state for the **next** new sheet only.
- The sheet toolbar (`sw-tree__toolbar`, beside the existing count and `+`
  button) renders `<select className="drawing-sheets__format"
  aria-label={t('drawing.sheets.format')} value={format}>` whose options are
  generated from `SHEET_FORMATS` (`<option value={option}>{option}</option>`,
  untranslated `'A4'`…`'A0'`). `onChange` reads
  `event.currentTarget.value` and only commits it through `isSheetFormat`
  before calling `setFormat`; an unexpected value leaves the current selection
  unchanged.
- The existing `+` button keeps its `drawing.sheets.new` title and aria-label;
  its handler is `create = async () => { if (await run(newSheetCommand(format)))
  setEdit(null); }`. So A4 (the default) still sends the bare `'NEWSHEET'`, and
  A3/A2/A1/A0 send `'NEWSHEET A3'` etc. through the same single `run()` →
  `invoke('cad_command', ...)` path. No new error key is introduced; the
  select can only produce values from `SHEET_FORMATS`, so the `string | null`
  path of `run()` is not used for formats (it remains for layout-name
  validation).
- Row actions (switch via `SPACE #<id>`, rename, copy, delete with confirm)
  and their error/host-refusal handling are unchanged. The existing rows are
  re-read from `cad_status.layouts[]`; no format is shown for existing sheets
  and selecting a format never rewrites an existing sheet.
- Empty and hint copy (`drawing.sheets.empty`, `drawing.sheets.hint`) now name
  the format choice; the empty copy keeps the “先选图纸格式，再新建图纸” order.
- No new IPC channel, storage, optimistic patch or second command funnel:
  `invoke('cad_command', ...)` remains the panel's only `invoke` call.
- Presentation-only CSS in `apps/desktop-ui/src/style.css`: a compact
  `.drawing-sheets__format` select rule (field border/background, 20 px height,
  11 px font, focus outline) pushed to the right of the toolbar; the `+` button
  keeps a small gap instead of its former auto left margin.

## i18n keys (`crates/cad-ui-core/i18n/{zh-CN,en}.json`, paired)

| key | zh-CN | en |
|---|---|---|
| `drawing.sheets.format` (new) | `图纸格式` | `Sheet format` |
| `drawing.sheets.empty` (updated) | `没有图纸；先选图纸格式，再用“新建图纸”创建。` | `No sheets; pick a sheet format, then use "New sheet".` |
| `drawing.sheets.hint` (updated) | `点图纸切换到该图纸；用行操作可重命名、复制或删除图纸。新建图纸时可选择格式 A4/A3/A2/A1/A0。标题栏文字与视图/注释编辑不可用。` | `Click a sheet to switch to it; use the row actions to rename, copy or delete it. Pick a sheet format (A4/A3/A2/A1/A0) when creating a new sheet. Title-block text and view/annotation editing are not available.` |

The hint keeps the phrases asserted by `test/ui-copy-clean-batch4.test.ts`
(`标题栏文字` / `视图\/注释编辑` and `Title-block text` /
`view\/annotation editing`). Format labels `A4`…`A0` are language-neutral
literals and are not translated.

## Tests

- `apps/desktop-ui/test/sheet-actions.test.ts` (extended):
  - `newSheetCommand()` and `newSheetCommand('A4')` → `'NEWSHEET'`;
    `A3`/`A2`/`A1`/`A0` → `'NEWSHEET <format>'`; same table for
    `sheetFormatCommand`.
  - `SHEET_FORMATS` order, `DEFAULT_SHEET_FORMAT`, `isSheetFormat` /
    `sheetFormatCommand` accept/reject cases, and the runtime fallback of
    `newSheetCommand` for cast-in strays.
  - Source contract for `SheetList.tsx`: `format` state initialized from
    `DEFAULT_SHEET_FORMAT`, `<select>` with
    `aria-label={t('drawing.sheets.format')}`, options from `SHEET_FORMATS`,
    `newSheetCommand(format)` call (and no bare `newSheetCommand()`), a single
    `invoke(` call, no `fetch`/`localStorage`/`sessionStorage`, no hard-coded
    CJK, ≤ 1000 lines.
  - Paired catalog assertions for `drawing.sheets.format`/`empty`/`hint`.
- Existing assertions unaffected; `test/i18n.test.ts` and
  `test/ui-copy-clean-batch4.test.ts` cover catalog key-set equality and the
  retained hint phrases.

## Boundaries / risks

- Format selection affects only the next `+` dispatch; it is not persisted and
  not tied to the active or existing sheets. Existing sheets do not display a
  format in this panel.
- The UI only produces canonical uppercase tokens. Host case-insensitivity
  (`NEWSHEET a3`) is not exercised by the panel.
- Host acceptance/refusal and actual new-sheet dimensions depend on the
  parallel `sheetformat` lane's Rust change; this lane was not compiled or
  run against it. If the host rejects a suffixed `NEWSHEET`, the existing
  `run()` error path (`role="alert"` / `cad_status.error`) surfaces the
  sentence verbatim.
- No document-present gating was added: the `+` button and `<select>` behave
  like the previous `+` when no document exists (the host refuses).
- Styling is a minimal addition to the existing shared `style.css`; visual
  layout was not rendered or screenshot-verified.

## Validation commands (main controller)

All commands below are **NOT RUN** by this sub-agent.

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r109-sheetlistui

# Targeted frontend suite
(cd apps/desktop-ui && node --test \
  test/sheet-actions.test.ts \
  test/i18n.test.ts \
  test/ui-copy-clean-batch4.test.ts \
  test/drawing-domain.test.ts)

# Full frontend type check + tests + production build
(cd apps/desktop-ui && npm test && npm run build)

# Static gates
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

No Rust source changed in this lane; the combined round still needs the
`sheetformat` lane's Rust tests and the full round validation.

## Evidence boundary (all NOT RUN)

- NOT RUN: any `cargo test` / `cargo build` / `cargo check` / `cargo clippy` /
  `cargo fmt --check`.
- NOT RUN: `npm test`, `npm run build`, `npx tsc`, any `node --test` suite.
- NOT RUN: any browser/desktop UI render, screenshot, DOM, GPU or pixel check.
- NOT VERIFIED: that the edited TSX/TS/tests compile and pass; no build or test
  command was executed.
- NOT VERIFIED: live host IPC acceptance/refusal of `NEWSHEET <format>` from the
  panel; depends on the parallel Rust lane and no UI run was performed.
- Only local non-build check performed by this sub-agent: `python3` parsed both
  i18n JSON catalogs, confirmed the updated values and equal key sets
  (10943 keys each), and `wc -l` confirmed the touched files are within the
  1000-line limit (`SheetList.tsx` 348, `sheet-actions.ts` 100,
  `sheet-actions.test.ts` 164).
