# Mechanical UI copy cleanup — round 15, copy lane 7

Date: 2026-12-25
Branch: `solidworks/r15-copy7` (based on `main`, worktree
`yacr-worktrees/sw26-r15-copy7`)

## Scope

This lane rewrites user-visible development wording only. No TSX, Rust,
command routing, saves or other behaviour changed.

- The 173 `draw.kind.*.hint` values whose zh-CN value was exactly
  `具名拒绝：本构建无对应模型或 API（稳定原因串见覆盖清单）。`.
  Each now uses the short user sentence:
  - zh-CN: `此功能在当前版本中不可用。`
  - en: `This feature is not available in this version.`
- No keys were added or removed; `.label` values and all other hints,
  prefixes and placeholder sets are unchanged. This includes the nine
  neighbouring Wave 17-24 hints that already carried specific boundaries
  (`COUNTFIELD`, `CONVERTOLDMATERIALS`, `MATBROWSERCLOSE`, `MATEDITORCLOSE`,
  `MATERIALASSIGN`, `MATERIALATTACH`, `MATERIALMAP`, `MATERIALSCLOSE`,
  `MIGRATEMATERIALS`), which were deliberately left alone.

## Files

- `crates/cad-ui-core/i18n/zh-CN.json` (173 values)
- `crates/cad-ui-core/i18n/en.json` (173 values)
- `apps/desktop-ui/test/ui-copy-clean-batch7.test.ts` (new contract test:
  the 173 keys, bilingual user sentence, no development wording, key set and
  placeholder parity, unchanged out-of-scope hint/label samples)
- `apps/desktop-ui/test/extended-wave17.test.ts` (wave 17-24 hint assertion split
  into the shared user sentence for the 173 and specific `.unsupported:`
  boundaries for the nine unchanged hints; admission/document-scope checks kept)
- `apps/desktop-ui/test/design-center.test.ts` (BLOCKICON hint assertion aligned;
  refusal catalog and document scope assertions kept)
- `apps/desktop-ui/test/pdf-options.test.ts` (EXPORTDWF/EXPORTDWFX use the shared
  unavailable sentence; 3DDWF/DWFFORMAT keep their specific export limits; the
  "never claims a DWF plotter" assertion is kept for all four)
- `apps/desktop-ui/test/ui-copy-clean-batch5.test.ts` (NEWSHEETSET hint exact
  assertion aligned; label and other hint assertions unchanged)

## Validation

Tests and builds: **NOT RUN**. The lane brief forbade running test/build
commands and system screenshot tools. No runtime UI evidence is claimed.

Static checks performed:

- Both JSON catalogs parse; both have 10589 keys with identical key sets.
- Exactly 173 `draw.kind.*.hint` values in each catalog equal the new user
  sentence; no `draw.kind.*.hint` in zh-CN retains the old generic refusal text.
- `git diff --numstat` shows exactly 173 replaced lines in each JSON catalog, no
  other JSON values changed.
- Static regex scan over the 173 keys found none of the development terms
  (`具名拒绝`, `未建模`, `未实现`, `not implemented`, `this build`, `host`, `ADR`,
  `.unsupported:`, etc.).
- The new test's explicit 173-key list matches the current catalog selection.

Minimal verification command for the coordinator:

```bash
(cd apps/desktop-ui && node --test \
  test/ui-copy-clean-batch7.test.ts \
  test/ui-copy-clean-batch5.test.ts \
  test/extended-wave17.test.ts \
  test/design-center.test.ts \
  test/pdf-options.test.ts \
  test/materials-browser.test.ts \
  test/fields-hints.test.ts \
  test/extended-wave15.test.ts \
  test/extended-wave16.test.ts)
python3 scripts/check-i18n.py
```

## Unverified points

- Node test execution, TypeScript type stripping and test parity checks above
  were not run in this lane.
- `python3 scripts/check-i18n.py` was not run; only the JSON parse/key-set/
  placeholder invariants were checked statically.
- Runtime UI rendering of the new hint sentence, and any cross-platform UI
  evidence, are NOT VERIFIED.
