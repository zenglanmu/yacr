# Mechanical configuration / View Palette validation (2026-12-14)

Scope:

- ConfigurationManager create/rename/delete through the existing `-PARAMETERS`
  family (`CONFIGNEW` / `CONFIGRENAME` / `CONFIGDELETE`) and the `PARAM` payload.
- Drawing View Palette tray panel (standard views via `DRAWVIEW`, imported source
  views via `VIEW RESTORE` / `VIEWSOURCE`).
- FeatureManager feature-row shortcut menu (edit feature, suppress/unsuppress,
  rollback/roll forward) and double-click prefill.
- Drawing sheet management (rename/copy/delete via `LAYOUT`, `NEWSHEET`) and the
  empty-BOM `DRAWBOM` entry.
- Assembly mate panel: six implemented mate types (coincident/parallel/
  perpendicular/distance/angle/lock) plus explicit pending kinds.
- Tranches 1–4 of the +100 real-command target: `BOMCLEAR`, `BOMRENUMBER`,
  `BOMINSERT`, `BOMCOPY`, `BOMMOVEUP`, `BOMMOVEDOWN`, `BOMSORT`, `MATE
  PERPENDICULAR`, `MATE LOCK`, `BALLOON`, `DATUMFEATURE`, `GEOMTOL`,
  `SURFACEFINISH`, `HOLECALLOUT`, `REPLACECOMPONENT` (see
  `docs/mechanical-command-target.md`).

Evidence boundary: Linux host, Rust + React contract tests only. No GUI run,
GPU/pixel check, or non-Linux carrier was exercised.

## Commands and results

| Command | Exit | Evidence |
|---|---|---|
| `cd apps/desktop-ui && npm test` | 0 | `tsc --noEmit` clean; 2487 tests passed, 0 failed; `npm run build` also exits 0 |
| `cargo test -p cad-domain -p cad-db -p cad-ui-core -p cad-app --locked` | 0 | all crate/doc tests passed |
| `cargo clippy -p cad-domain -p cad-db -p cad-ui-core -p cad-app --all-targets --locked -- -D warnings` | 0 | no warnings |
| `cargo fmt --all -- --check` | 0 | clean |
| `python3 scripts/check-i18n.py` | 0 | 4453 keys per catalog, references resolve, no hardcoded CJK in source |
| `python3 scripts/check-file-size.py` | 0 | 5404 files, all ≤1000 lines |
| `python3 scripts/check-file-naming.py` | 0 | no `part<digits>` segments |
| `python3 scripts/check-architecture.py` | 0 | 41 packages, boundaries intact |

Focused tests added by the change:

- `apps/desktop-ui/test/view-palette.test.ts`
- `apps/desktop-ui/test/feature-tree-menu.test.ts`
- `apps/desktop-ui/test/parameters.test.ts` (configuration builders and typed
  `-PARAMETERS` shape)
- `apps/desktop-ui/test/sheet-actions.test.ts` (sheet command builders and name
  validation)
- `apps/desktop-ui/test/assembly-mates-panel.test.ts` (implemented mate order and
  pending kinds)
- `apps/desktop-ui/test/mechanical-entrypoints.test.ts` (≥100 distinct real
  commands, mechanical-domain admission, known action/view tokens)
- `crates/cad-app/src/tests/drawing/bom/clear_renumber.rs` (BOMCLEAR/BOMRENUMBER
  success, no-op, and refusal cases)
- `crates/cad-app/tests/assembly_roundtrip/assembly_roundtrip_perpendicular_and_lock_mates.rs`
  (perpendicular/lock solve and persistence)
- `crates/cad-app/src/tests/drawing/bom/insert_copy_move_sort.rs` (BOM row
  insert/copy/move/sort and refusals)
- `crates/cad-app/src/tests/drawing/symbols.rs` (balloon/datum/tolerance/
  surface-finish/hole-callout geometry, refusals, one-step undo)
- `apps/desktop-ui/test/drawing-symbols-panel.test.ts` (symbol command builders
  and tray panel)
- `crates/cad-app/src/tests/assembly.rs` and
  `apps/desktop-ui/test/replace-component-panel.test.ts` (`REPLACECOMPONENT`
  transform/attribute preservation, refusals, no-op and undo)
- `crates/cad-domain/src/param/config/tests.rs` (rename/no-op/refusals)
- `crates/cad-db/src/tests/param_config.rs` (table validation, budget, revision,
  `TableKind::Configurations` scope)
- `crates/cad-ui-core/src/session/tests/tests_param/` (grammar)
- `crates/cad-app/src/tests/drawing/param/param_configuration_table_edits_round_trip.rs`

## Behaviour notes

- Configuration table edits are one revision and one `ChangeSet` scoped to
  `TableKind::Configurations`; they do **not** enter the undo journal because no
  configuration-table history patch type exists. The panel says so.
- Deleting the active configuration is refused (`param.config_active`); deleting
  a configuration another row names as parent is refused
  (`param.config_has_children`). Unknown names/parents, cycles and duplicates are
  explicit `param.*` refusals.
- The View Palette inserts through existing `DRAWVIEW` spellings; there is no
  drag-placement model, so the host's fixed layout decides the position. Source
  views are opened, not placed.
- The FeatureManager shortcut menu exposes only commands this build owns; there
  is no "delete feature" row. "Edit feature" only prefills the existing edit
  strip; the Rebuild button still sends `FEATUREEDIT`.
- Sheet rename/copy/delete use the existing typed `LAYOUT` grammar; names with
  whitespace, quotes or control characters are rejected in the panel before IPC.
  Deleting the last sheet is the host's `layout.last_layout` refusal.
- The mate panel renders the six implemented commands; tangent and concentric
  are pending text, not buttons. `MATE LOCK` keeps the current transform and
  refuses face/edge sub-elements by name.
- The BOM row/sort commands are real table edits followed by the existing paper
  rebuild; the session row edit is not itself an undo patch, matching BOMSET.
- The drawing symbols are static paper entities on layer 0, draw_order 810, one
  transaction/undo step. They are not associative and have no leader arrow or
  symbol library; the diagnostics say so.
- The entrypoint audit counts **distinct commands**, not rows: at the time of
  this run the ribbon + menu + heads-up surface has 224 usable rows, 128 unique
  dispatch tokens and 107 distinct real commands. The test enforces a floor of
  100 and rejects any surfaced command owned exclusively by BIM/concept.

## NOT RUN

- Full `cargo test --workspace --locked`.
- Real GUI interaction, screenshots/goldens, GPU/pixel/performance.
- Windows/macOS/Android/Web carriers.
