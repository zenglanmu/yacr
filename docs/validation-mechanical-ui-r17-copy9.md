# Mechanical UI copy cleanup — round 17, copy lane 9

Date: 2026-12-25
Branch: `solidworks/r17-copy9` (based on `main`, worktree
`yacr-worktrees/sw26-r17-copy9`)

## Scope

This lane rewrites user-visible development wording only. No TSX, Rust,
command routing, saves or other behaviour changed.

Scanned both catalogs for values containing development terms
(`尚未实现|未实现|未建模|未接线|宿主|pending|not implemented|not modeled|
not modelled|host|ADR|本构建|this build|具名拒绝`), excluding the lane-owned
`draw.kind.*` and `ribbon.*` keys and the prefixes already cleaned in earlier
batches (references, PDF options, multiline styles, block attributes, UCS
manager, layers, properties, drawing, selection filters and layout).

Total: **118 keys** in each catalog (236 replaced values). The first scan
matched 113 keys; five keys whose English value used capitalised `This build`
(`dialog.about.update_unsupported`, `startup.unsupported_backend.detail`,
`bim.viewbar.scale.pending`, `bim.pending.addins`, `domain.fallback_body`) were
added by the case-insensitive rescan and treated consistently.

The new copy keeps the real behaviours and limits:

- BIM keeps the live wall/opening/floor/roof/room/family commands, the
  Schedules panel and BIMEXPORT, while listing railings, non-rectangular
  openings, MEP, steel, precast, family type switching, links, worksharing,
  phases and other missing tools as unavailable; view scale/detail/crop,
  schedules, static paper tables, export paths and add-in manifests keep
  their state boundaries;
- measurement keeps the one-closed-object current-selection rule and the
  explicit VOLUME refusal;
- mechanical/assembly pending copy keeps the missing 3D feature, drawing,
  configuration, tangent/concentric mate and wider mate-type boundaries
  (`mechanical.pending.more_mates` also states the six mate kinds the tray
  actually offers);
- command menu, open notices, tool-parameter hints, visual-style gallery,
  point style, data extraction, linetype loading, table-cell format, alias
  editor, drawing properties, text-edit, diagnostics/performance/runtime
  notices and domain fallbacks keep their real read/write and unavailable
  boundaries in user language.

No keys were added or removed; placeholder sets are unchanged. Out-of-scope
`draw.kind.*`, `ribbon.*` and earlier cleaned prefixes were not touched.

## Files

- `crates/cad-ui-core/i18n/zh-CN.json` (118 values)
- `crates/cad-ui-core/i18n/en.json` (118 values)
- `apps/desktop-ui/test/ui-copy-clean-batch9.test.ts` (new contract test: the
  118 keys, bilingual no-development-wording check, key-set/placeholder
  parity, semantic keyword checks for BIM/measurement/mechanical pending and
  the other areas, plus out-of-scope sample copy unchanged)
- `apps/desktop-ui/test/domain-pending-copy.test.ts` (exact `bim.pending.kernel`
  assertions aligned with the new copy; live-command and missing-tool
  boundaries kept)
- `apps/desktop-ui/test/linetype-load-dialog.test.ts` (four exact English
  prefix assertions aligned with the new .lin boundary copy)
- `apps/desktop-ui/test/measure-extra.test.ts` (VOLUME refusal assertion
  aligned with the new "no 3D solid/volume" wording)

## Validation

Tests and builds: **NOT RUN**. The lane brief forbade running test/build
commands and system screenshot tools. No runtime UI evidence is claimed.

Static checks performed:

- Both JSON catalogs parse; key sets remain identical (10591 keys).
- `git diff --numstat` shows exactly 118 replaced lines in each JSON catalog,
  the three aligned test assertions, the new test file and this document.
- Case-insensitive static regex scan over all non-excluded keys found zero
  remaining development terms from the assigned list in either locale.
- All 118 target keys exist in both catalogs; the ten placeholder-bearing keys
  keep their exact placeholder sets (`{accepted}`, `{refused}`,
  `{unrecognized}`, `{name}`, `{reason}`, `{path}`, `{format}`, `{mode}`,
  `{type}`, `{style}`, `{oldAlias}`, `{newAlias}`, `{target}`).
- Static mirror of the new test's 130 regex assertions: 0 failures; exact
  out-of-scope sample values (`ribbon.panel_pending`, `properties.row.name`,
  `status.pick_unwired`, `draw.kind.ptype.hint`) match.
- No TSX or Rust files changed.

Minimal verification command for the coordinator:

```bash
(cd apps/desktop-ui && node --test \
  test/ui-copy-clean-batch9.test.ts \
  test/domain-pending-copy.test.ts \
  test/linetype-load-dialog.test.ts \
  test/measure-extra.test.ts \
  test/area-object-layerp.test.ts \
  test/bimtable-paper.test.ts \
  test/bim-schedule-export.test.ts \
  test/data-extraction.test.ts \
  test/point-style.test.ts \
  test/alias-editor.test.ts \
  test/drawing-properties.test.ts \
  test/table-cell-format-dialog.test.ts \
  test/bim-domain.test.ts \
  test/commandline-menu.test.ts \
  test/ribbon-visual-styles-gallery.test.ts)
python3 scripts/check-i18n.py
```

## Unverified points

- Node tests, TypeScript type stripping, and `scripts/check-i18n.py` were not
  run in this lane.
- Runtime UI rendering of the rewritten copy and any cross-platform UI evidence
  are NOT VERIFIED.
