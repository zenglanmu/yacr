# Mechanical UI copy cleanup — round 16, copy lane 8

Date: 2026-12-25
Branch: `solidworks/r16-copy8` (based on `main`, worktree
`yacr-worktrees/sw26-r16-copy8`)

## Scope

This lane rewrites user-visible development wording only. No TSX, Rust,
command routing, saves or other behaviour changed.

Scanned the five assigned prefixes for values containing development terms
(`尚未实现|未实现|未建模|未接线|宿主|pending|not implemented|not modeled|not modelled|host|ADR|本构建|this build|具名拒绝`):

- `references.*`: 23 keys
- `pdf_options.*`: 13 keys
- `ml_style.*`: 11 keys
- `block_attribute.*`: 11 keys
- `ucs_manager.*`: 10 keys

Total: **68 keys** in each catalog (136 replaced values). The zh-CN scan found
63 keys; five more `references.*.refusal.*` keys had `host` only in their
English value, and both locales were aligned for them.

The new copy keeps the real behaviours and limits:

- reference Detach cascade, Reload/Change Path rollback and resolve-first
  semantics, Unload hidden instances, local refusal reasons and undo;
- PDF Options: only Include layer information is editable; the other rows are
  fixed/read-only or unavailable, and the writer has no viewer launch, quality,
  hyperlink or bookmark paths;
- MLSTYLE keeps the bounded table (16 styles) and `MLSTYLE SET`; description,
  caps, fill, joints, element tables, rename/delete and style-library load/save
  are unavailable;
- block-attribute manager/editor keep real writes (`BATTMAN APPLY`, `ATTSYNC`,
  layer/color/linetype/lineweight) and name unavailable controls;
- UCS manager keeps immediate Set Current/Save/Delete, the six presets at
  depth 0, the real icon `On` switch (`UCSICON ON/OFF`) and read-only limits.

No keys were added or removed; placeholder sets are unchanged. Out-of-scope
`draw.kind.*`, `ribbon.*`, `layers.*`, `properties.*`, `drawing.*`,
`selection_filter.*`, `layout.*` and `mechanical.*` values were not touched.

## Files

- `crates/cad-ui-core/i18n/zh-CN.json` (68 values)
- `crates/cad-ui-core/i18n/en.json` (68 values)
- `apps/desktop-ui/test/ui-copy-clean-batch8.test.ts` (new contract test: the
  68 keys, bilingual no-development-wording check, key-set/placeholder parity,
  and semantic keyword checks for each of the five areas)
- `apps/desktop-ui/test/pdf-options.test.ts` (two exact
  `error.not_saved`/`error.not_reported` assertions aligned with the new copy;
  old semantic/read-only assertions kept)

## Validation

Tests and builds: **NOT RUN**. The lane brief forbade running test/build
commands and system screenshot tools. No runtime UI evidence is claimed.

Static checks performed:

- Both JSON catalogs parse; key sets remain identical (10590 keys).
- `git diff --numstat` shows exactly 68 replaced lines in each JSON catalog and
  only the two pinned PDF Options assertions plus the new test file.
- Static regex scan over the five prefixes found no remaining development
  terms from the assigned list in either locale.
- All 68 target keys exist in both catalogs; placeholder sets match each other
  and the pre-change sets (`{name}`, `{reason}`).
- Static mirror of the new test's 261 semantic regex assertions: 0 failures.

Minimal verification command for the coordinator:

```bash
(cd apps/desktop-ui && node --test \
  test/ui-copy-clean-batch8.test.ts \
  test/pdf-options.test.ts \
  test/references.test.ts \
  test/xref-change-path.test.ts \
  test/xref-reload.test.ts \
  test/multiline-style.test.ts \
  test/multiline-style-layout.test.ts \
  test/block-attribute-dialogs.test.ts \
  test/block-attribute-edit.test.ts \
  test/ucs-manager.test.ts \
  test/ucs-dialog.test.ts)
python3 scripts/check-i18n.py
```

## Unverified points

- Node tests, TypeScript type stripping, and `scripts/check-i18n.py` were not
  run in this lane.
- Runtime UI rendering of the rewritten copy and any cross-platform UI evidence
  are NOT VERIFIED.
