# Mechanical real-command target

**Baseline (2026-12-20):** 108 distinct real commands are surfaced by the
mechanical ribbon, menu and heads-up toolbar (`test/mechanical-entrypoints.test.ts`).
The 2026-12-14 baseline was 107; the shared File utilities panel gained the
existing `DWGPROPS` entry on 2026-12-18, so the baseline moved by one shared
command and no new mechanical tranche is counted here. The `mechanical.menu.slot`
row now opens the real Sketch Slot panel (`SHELL_ACTIONS.slot`) instead of
being pending; `SLOT` is dispatched by that panel and is not a direct
ribbon/menu command item, so this entry-point count is unchanged.

**Target:** add **100 new real commands**, reaching 208 distinct real commands.

## What counts

A new command counts only when all of these are true:

1. it has real backend behavior (a new `CommandId`, or a new persisted mate kind
   with a real solver branch), not an alias, a named refusal, or a read-only
   report that merely restates existing data;
2. it is reachable from a real UI entry point or an admitted typed selector;
3. it has contract tests for success, refusal, and persistence/undo where
   applicable;
4. no pending placeholder is converted into a button without the behavior.

## Progress

| Tranche | Delivered | New command IDs | New mate kinds | Evidence |
|---|---|---|---|---|
| 1 (2026-12-14) | `BOMCLEAR`, `BOMRENUMBER`, `MATE PERPENDICULAR`, `MATE LOCK` | 2 | 2 | `cad-app` BOM/assembly tests, `drawing-domain.test.ts`, `assembly-mates-panel.test.ts` |
| 2 (2026-12-14) | `BOMINSERT`, `BOMCOPY`, `BOMMOVEUP`, `BOMMOVEDOWN`, `BOMSORT` | 5 | 0 | `crates/cad-app/src/tests/drawing/bom/insert_copy_move_sort.rs`, BOM panel tests |
| 3 (2026-12-14) | `BALLOON`, `DATUMFEATURE`, `GEOMTOL`, `SURFACEFINISH`, `HOLECALLOUT` | 5 | 0 | `crates/cad-app/src/tests/drawing/symbols.rs`, `drawing-symbols-panel.test.ts`, typed argument contracts |
| 4 (2026-12-14) | `REPLACECOMPONENT` | 1 | 0 | `crates/cad-app/src/tests/assembly.rs`, `replace-component-panel.test.ts`, typed argument contract |
| 5a (2026-12-14) | `SLOT`; `MIRROR3D`/`ROTATE3D` converted from named refusals to real world-plane/world-axis transforms | 1 (plus 2 real converted capabilities) | 0 | `crates/cad-app/src/tests/drawing/{slot,mirror3d,rotate3d}.rs`, `slot-panel.test.ts`, `transform3d-panel.test.ts`, `cad-domain` transform unit tests |
| 5b (2026-12-14) | `FEATUREDELETE`, `FEATUREREORDER` | 2 | 0 | `crates/cad-app/src/tests/drawing/extrude_profile/{feature_delete,feature_reorder}.rs`, `feature-ops-panel.test.ts`, typed argument contracts |
| 5c (2026-12-14) | `WELDCUTLIST`, `SHEETLIST`, `MATLIST` | 3 | 0 | `crates/cad-app/src/tests/drawing/weldcutlist.rs`, `drawing-tables-panel.test.ts`, typed argument contracts |
| 5d (2026-12-14) | `BOMEXPORT` | 1 | 0 | `crates/cad-ui-core/src/session/tests/tests_commands/bom_export.rs`, typed argument contract |

**Cumulative new command IDs:** 20 / 100.

The two mate kinds are real solver/persistence capabilities but share the
existing `MATE` command name, so they are not counted as new command IDs. If the
target is interpreted as new *capabilities*, tranche 1–4 is 15 / 100. Tranche 5a
adds `SLOT` plus two converted named refusals, 5b adds two feature-history
commands, 5c adds three paper tables and 5d adds the BOM CSV export, so the
capability count is 24 / 100 while the new-ID count is 20 / 100; this ledger
reports both numbers rather than inflating one.

## Candidate areas for the remaining 80 command IDs

These are real capability areas, not yet committed names; each tranche must pass
the counting rules above before it is listed as delivered.

- Sketch: hole, rib, draft, sketch patterns, construction geometry.
- Part features: surface features, body operations (delete/move face) and
  history feature pattern/mirror.
- Assembly: tangent/concentric mates, component patterns, mirror components,
  interference volume.
- Drawing: projected/auxiliary/rotated views, view alignment, view scale,
  view break/crop, annotation sets, revision tables, sheet formats.
- BOM: per-source quantities.
- Weldment: profile trim, cut-list file export, weld symbol library.
- Evaluation: exact boolean interference volume (current `INTERFERENCECHECK`
  is AABB screening only) and curvature reports; exact `Body3d` mass properties
  and `DRAFTCHECK` are already real commands.
- Configurations: per-configuration feature suppression, description editing.
