# Mechanical UI copy cleanup — round 20, copy lane 11

Date: 2026-12-25
Branch: `solidworks/r20-copy11` (based on `main`, worktree
`yacr-worktrees/sw26-r20-copy11`)

## Scope

This lane cleans the last two user-visible values that named implementation or
verification details. No TSX, Rust, command routing, saves or other behaviour
changed.

Scanned both catalogs with the lane's development-term pattern
(`acadrust|SOLID record|SOLID 记录|ADR`, case-insensitive). Before the change,
`zh-CN` matched only the two target keys; `en` matched the two target keys plus
five `Quadrant` keys, where the case-insensitive `ADR` substring inside the
ordinary word `Quadrant` is a regex false positive. After the change, neither
catalog contains a real target hit.

The two rewritten values are now:

- `draw.kind.solid.hint`
  - zh-CN: `输入 SOLID <x,y> <x,y> <x,y> [<x,y>]：用 3 或 4 个点创建实心三角形或四边形，保存为两个三角形的网格。不会只画未填充轮廓；DXF 导出写成多面网格（polyface mesh）。`
  - en: `Type SOLID <x,y> <x,y> <x,y> [<x,y>]: creates a filled triangle or quadrilateral from 3 or 4 points, stored as a two-triangle mesh. The outline is never drawn as an unfilled line; DXF export writes a polyface mesh.`
  - Pins the real limits: SOLID takes 3 or 4 corner points, stores a
    two-triangle mesh, never draws an unfilled outline, and DXF export writes a
    polyface mesh. The internal `SOLID record` implementation note is gone.
- `open.notice.detail.dwg`
  - zh-CN: `DWG 的二进制格式未公开；读写由内置组件实现。`
  - en: `The DWG binary format is not published; reading and writing are handled internally.`
  - Keeps the real boundary (the binary format is unpublished; read/write is
    internal) without naming the parser crate or claiming third-party reader
    verification.

The five `Quadrant` keys (`command.log.snap.quadrant`, `snap.kind.quadrant`,
`drafting_settings.osnap.quadrant`, `drafting_settings.qp.quadrant`,
`drafting_settings.sc.quadrant`) and the four `drafting_settings.qp.quadrant.*`
corner labels were not touched. Note that the English SOLID hint still contains
the ordinary word `quadrilateral`, which also carries the case-insensitive
`ADR` substring; that is not development wording.

No keys were added or removed by this lane; both catalogs keep identical key
sets and placeholder sets, and neither target key takes a placeholder. The
key-set assertion is dynamic (locale parity plus target-key presence), so
legitimate keys added by other lanes do not require touching this test.

## Files

- `crates/cad-ui-core/i18n/zh-CN.json` (2 values)
- `crates/cad-ui-core/i18n/en.json` (2 values)
- `apps/desktop-ui/test/ui-copy-clean-batch11.test.ts` (new contract test: the
  target values are free of development wording in both locales; zh/en key-set
  parity and target-key presence (no hardcoded total), full placeholder parity,
  empty target placeholders; the exact `Quadrant` key list and values; SOLID/DWG
  semantic keywords and capability/limit boundaries; out-of-scope neighbouring
  DGN notice unchanged)
- `docs/validation-mechanical-ui-r20-copy11.md` (this file)

Existing test references were grepped: `format-provenance-notice.test.ts`
resolves `open.notice.detail.dwg` from the catalogs
(`en['open.notice.detail.dwg']` / `zh['open.notice.detail.dwg']`) rather than
hardcoding the old sentence, and no UI or Rust test asserted the old SOLID hint
text, so no existing assertions needed changing.

## Validation

Tests and builds: **NOT RUN**. The lane brief forbade running test/build
commands and system screenshot tools. No runtime UI evidence is claimed.

Static checks performed:

- Both JSON catalogs parse; key sets are identical. The test asserts locale
  parity and the presence of both target keys rather than a fixed total.
  Follow-up (merge fix): the initial draft pinned the lane worktree's 10595
  keys; after merging into `main` (10598 keys from concurrent lanes) that
  assertion was changed to the dynamic form.
- All placeholder sets match between locales for all keys; the two target keys
  have no placeholders in either locale.
- Case-insensitive scan of both catalogs with
  `acadrust|SOLID record|SOLID 记录|ADR` leaves only the expected ordinary-word
  false positives (`Quadrant` in five English keys and `quadrilateral` in the
  SOLID hint); zero real target hits remain in either locale.
- The nine `*quadrant*` keys and their values are unchanged in both catalogs.
- `python3 scripts/check-i18n.py` → `i18n OK: 10595 keys, 2 catalogs,
  keys/placeholders consistent, Rust + React static key references resolve, no
  hardcoded CJK in non-test Rust UI code or React TS/TSX source` (exit 0; the
  10595 count is the lane worktree at scan time, not pinned by the test).
- `git diff --check` (exit 0) and `git status --porcelain` reviewed before the
  explicit-path commit; only the catalog values, the new test and this document
  are modified.
