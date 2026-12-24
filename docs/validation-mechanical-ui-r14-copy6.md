# Mechanical UI copy cleanup — round 14, copy lane 6

Date: 2026-12-25
Branch: `solidworks/r14-copy6` (based on `main`, worktree
`yacr-worktrees/sw26-r14-copy6`)

## Scope

This lane rewrites user-visible development wording only. No TSX, Rust,
command routing or behaviour changed.

- `draw.kind.*.hint` on mechanical chrome: the five named surfaces
  (`chamferedge`, `filletedge`, `massprop`, `status`, `vports`) plus
  `draw.kind.shell.hint`, which the same scan found in the mechanical ribbon
  (`具名拒绝` / `载体` / `first slice` wording).
- The 18 `ribbon.*` values that still contained development wording:
  `ribbon.panel_pending`,
  `ribbon.parametric.{autoconstrain,collinear,fix,tangent,smooth,symmetric,dimensional,convert}.pending`,
  `ribbon.share.shared_views.pending`, and the eight
  `ribbon.dimension.pending.*` keys.

Unchanged: all `draw.kind.*` labels, all other `draw.kind.*.hint` values,
`ribbon.use_large_buttons_text`, `layers.*`, `properties.*`, `drawing.*`,
`selection_filter.*`, `layout.*`. The `ribbon.move_tab_*` keys named in the
brief do not exist on this branch and were not added.

## Files

- `crates/cad-ui-core/i18n/zh-CN.json` (24 values)
- `crates/cad-ui-core/i18n/en.json` (24 values)
- `apps/desktop-ui/test/domain-pending-copy.test.ts` (massprop boundary
  assertions aligned with the new user-facing wording)
- `apps/desktop-ui/test/ui-copy-clean-batch6.test.ts` (new contract test for
  the 24 target keys: no development wording, identical key set, matching
  placeholders and preserved semantics)

## Wording result

- Removed internal references such as `内核`, `载体`, `注入模型器`, `宿主`,
  `本构建`, `具名拒绝`, `named refusal`, `this build`, `not implemented`,
  `not wired`, ADR references and diagnostic-name lists from the target
  strings.
- Kept the real limits explicit: curved chamfer/fillet bodies are unsupported,
  only planar edges / one edge per run are accepted, no preview is drawn,
  fillet radius must be greater than 0, shell only supports an axis-aligned
  box, mass properties still lack volume/mass/density for planar regions and
  Add/Subtract or `.mpr` output, STATUS does not report memory/time/limits,
  and named/standard viewport configurations are unavailable.
- Added the real command-line path where one exists (value-taking dimension
  edits: `DIMTEDIT MOVE`, `DIMTEDIT ANGLE`, `DIMEDIT ROTATE`), and described
  the options that are now live (`DIMTEDIT LEFT/RIGHT/CENTER/HOME`,
  `DIMEDIT HOME`) instead of claiming an outdated grammar gap.
- Kept `MASSPROP`, `STATUS`, `Body3d`, `chamferDistanceA/B`, `filletRadius`,
  `GEOMCONSTRAINT`, `DIMCONSTRAINT`, `DCCONVERT`, `DIMTEDIT`, `DIMEDIT`,
  `Shared Views`, `rows x columns` and the undo/transaction promises in place.

## Validation

Tests and builds: **NOT RUN**. The lane brief forbade running test/build
commands and system screenshot tools. No runtime UI evidence is claimed.

Static checks performed:

- Both JSON catalogs parse; both have 10587 keys with identical key sets.
- `git diff` shows exactly 24 changed values per catalog, no added/removed
  keys and no key-order change.
- A static string scan over the 24 target keys found no development wording
  and confirmed the semantic keywords used by the new contract test.

Minimal verification command for the coordinator:

```bash
(cd apps/desktop-ui && node --test \
  test/ui-copy-clean-batch6.test.ts \
  test/domain-pending-copy.test.ts \
  test/measure-extra.test.ts \
  test/inquiry-commands.test.ts \
  test/contextual-dimension.test.ts \
  test/ribbon-parametric-panels.test.ts \
  test/ribbon-dim-style.test.ts \
  test/mechanical-domain.test.ts \
  test/ui-copy-clean-batch5.test.ts)
```

## Out-of-scope leftovers observed (not changed)

Same-scan hits outside this lane's key scope remain in the catalogs for a
later lane, e.g. `tool.prompt.chamferedge.pick_edge` (`内核的最近边种子`),
`mechanical.item.interference.hint` (`载体已注入实体内核` / `具名候选`), and
shared-chrome hints such as `draw.kind.boundary.hint`, `draw.kind.list.hint`,
`draw.kind.mview.hint`. No assertion about those keys was weakened.
