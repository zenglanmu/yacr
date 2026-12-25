# Round 100 — mechanical UI Drawing Symbols panel weld-symbol section (lane `weldsymbolui`)

Branch: `solidworks/r100-weldsymbolui` (worktree
`/home/zenglanmu/sources/rust/yacr-worktrees/r100-weldsymbolui`, based on main
`be62a7439`).

## Scope

The Drawing Symbols tray panel now exposes the already-existing
`WELDSYMBOL <kind> <length> <angle>` command over the single selected weld
bead, through the same `invoke('cad_command', { command })` funnel as the five
paper symbols. No Rust/backend, IPC catalog, storage, `.ymodel` table, format
minor or command id changed. No ribbon row was added, and the frontend command
vocabulary/argument tables are untouched.

## Six weld-symbol kinds

`WELD_SYMBOL_KINDS = ['FILLET', 'SQUARE', 'V', 'BEVEL', 'U', 'J']` in
`apps/desktop-ui/src/domains/drawing/symbols.ts` mirrors
`WeldSymbol::KINDS` in `crates/cad-app/src/app_weldment/weldment_member.rs`
(same order and spelling). The helper normalises the input case to upper case,
matching the host's `kind.to_ascii_uppercase()`.

The same helper is re-exported from `apps/desktop-ui/src/domains/mechanical/weldment.ts`
so the existing FeatureManager weld-symbol strip and the Drawing Symbols panel
share one builder and one kind list (no duplicate list to drift).

## Command construction (`weldSymbolCommand`)

- `kind`: trimmed and upper-cased; must be one of the six kinds above, else
  `null`.
- `length`: plain decimal string or finite number, `0 < length <= 1000`; hex and
  exponent spellings are rejected, and values are normalised through `Number`
  before interpolation (same style as the panel's `coordinate` helper).
- `angle`: plain decimal string or finite number, `0 <= angle <= 90`.
- Output: `WELDSYMBOL <KIND> <length> <angle>` (e.g. `WELDSYMBOL FILLET 40 45`).
  A non-number or out-of-range value returns `null` before any IPC.

## Panel behaviour (`SymbolsPanel.tsx`)

- New weld section at the end of the panel: a `<select>` over the six kinds
  driven by `WELD_SYMBOL_KINDS` (option labels are the uppercase tokens), a
  length input prefilled with `40` and an angle input prefilled with `45`, and
  an i18n button `drawing.symbols.weld`.
- Local validation calls `weldSymbolCommand(weldKind, weldLength, weldAngle)`;
  a `null` result shows `drawing.symbols.weld_invalid` in the existing
  `role="alert"` error line and does not dispatch.
- Accepted lines go through the existing `run()` / single `invoke('cad_command')`
  funnel; a host refusal (for example `weldment.symbol_selection`,
  `weldment.weld_member`, `weldment.symbol_exists`,
  `weldment.symbol_kind`, `weldment.symbol_length`, `weldment.symbol_angle`,
  `drawing.sheet_missing`) is shown verbatim by `refusalText`.
- The weld button keeps the panel's existing `disabled={!canInsert}` semantics
  (paper sheet active). `WELDSYMBOL` needs no paper coordinates; it needs
  exactly one selected weld bead and a drawing sheet. The dedicated
  `drawing.symbols.weld_hint` says so, so the paper-coordinate invalid copy is
  not used for this section.
- The global `drawing.symbols.hint` now reads that weld symbols offer six kinds
  and that the remaining symbols are static paper annotations with no general
  symbol library; the existing SURFACEFINISH/HOLECALLOUT sentences stay.
- New paired i18n keys (both `crates/cad-ui-core/i18n/zh-CN.json` and `en.json`,
  identical key sets): `drawing.symbols.weld_title`, `.weld_hint`, `.weld_kind`,
  `.weld_length`, `.weld_angle`, `.weld`, `.weld_invalid`.

## Tests updated

`apps/desktop-ui/test/drawing-symbols-panel.test.ts`:

- pins `WELD_SYMBOL_KINDS` value/order;
- pins `weldSymbolCommand` for all six kinds, case normalisation, decimal
  normalisation, boundaries (`length=1000`, `angle=0/90`) and `null` for an
  invalid kind, length (`<=0`, `>1000`, non-number, hex/exponent) and angle
  (`<0`, `>90`, non-number, exponent);
- panel source checks: six-kind list drives the `<select>`, `weldSymbolCommand`
  is called, `weld_invalid` is passed for the weld section, one
  `invoke('cad_command')` funnel, `role="alert"`, no `localStorage` /
  `@tauri-apps`, no new ribbon row;
- i18n catalog checks: new keys exist in both languages, the
  `drawing.symbols.*` key sets are identical and pinned to the 20-key list, the
  hint no longer says there is no symbol library.

`mechanical-domain.test.ts` still imports `weldSymbolCommand` from the
mechanical `weldment.ts`; that module now re-exports the drawing helper, so its
existing assertions exercise the same builder.

## Backend reference (read-only, unchanged)

- Argument grammar: `crates/cad-ui-core/src/session/drawing_arguments/rollback_argument.rs`
  (`weldsymbol_argument`, takes `<kind> <length> <angle>`).
- Host command: `crates/cad-app/src/app_weldment/end_trim.rs` (`weld_symbol`;
  requires exactly one selected weld bead, no duplicate symbol per bead, a
  drawing sheet; prints the paper text and reports
  `weldment.symbol_created`).
- Kind list and bounds: `WeldSymbol::KINDS` / `WeldSymbol::validate` in
  `crates/cad-app/src/app_weldment/weldment_member.rs`.

## Validation status

All commands below were **NOT RUN** in this lane (edits only; no
`cargo test`/`cargo build`/`cargo check`/`npm test`/`npm run build`/`npx tsc` or
screenshot command was executed, per the lane constraint). The lead runs them:

```bash
cd apps/desktop-ui && node --test test/drawing-symbols-panel.test.ts
cd apps/desktop-ui && node --test test/mechanical-domain.test.ts test/mechanical-manager-chrome.test.ts test/domain-pending-copy.test.ts
cd apps/desktop-ui && npm test
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
git diff --check
```

NOT RUN — no result claimed for any of them.
