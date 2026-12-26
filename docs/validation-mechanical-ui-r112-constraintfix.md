# Round 112 — `GEOMCONSTRAINT FIX` (`.ymodel` minor 88)

Lane: `constraintfix` (worktree `r112-constraintfix`, branch `solidworks/r112-constraintfix`, base main `ac48d9674`).

This document is an honest **NOT RUN** record. Only source, tests and this
document were edited in this lane; every verification command below is for the
main controller to run.

## What changed

### Row shape (`crates/cad-domain/src/constraint.rs`)

- `ConstraintKind::Fix`, token `"fix"`, arity 1 (one whole entity).
- `ConstraintRow` gains an additive field:

  ```rust
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub fixed: Vec<f64>,
  ```

  A legacy JSON row without `fixed` decodes to an empty array. Non-`fix` rows
  omit the key (unchanged JSON).
- `ConstraintTable::validate` rules:
  - `fix` rows: exactly 1 entity; `fixed` length must be one of `2` (POINT),
    `3` (CIRCLE/ARC) or `4` (LINE) and every value must be finite; otherwise
    `constraint.fixed: ...`. The domain has no entity type, so the
    entity-type ↔ length agreement (LINE=4, POINT=2, CIRCLE/ARC=3) is enforced
    in the application layer (`relation_constraints`) and in the FIX command.
  - every non-`fix` row with a non-empty `fixed` is refused with
    `constraint.fixed: ...`.
  - every kind's existing `value` rules still apply; `fix` with a `value` hits
    the existing non-dimensional refusal with the `constraint.value:` prefix.
- `to_json`/`from_json` round-trip tests include the `fixed` array; a `fix` row
  without `fixed` fails validation with `constraint.fixed:`.

### Solver (`crates/cad-constraint`)

- New `Constraint::FixedPoint { point, x, y }` with residuals
  `p.x - x`, `p.y - y` (finite targets required; non-finite →
  `SolveError::InvalidCoordinate`). Jacobian stays finite-difference.
- Application mapping of a `FIX` relation:
  - LINE → two `FixedPoint` (start `[x1,y1]`, end `[x2,y2]`)
  - POINT → one `FixedPoint`
  - CIRCLE/ARC → one `FixedPoint` at the center + existing
    `Constraint::Radius { radius, value }` for the radius.
- `needs_two` unchanged; `FIX` is exactly one entity.

### Application layer (`crates/cad-app/src/constraint`)

- `SketchConstraint::Fix` (`token()` = `"FIX"`).
- `ConstraintRelation` gains `pub fixed: Vec<f64>` (empty for all other kinds);
  every existing construction site was updated with `fixed: Vec::new()`.
- New `fix.rs` — `apply_fix_constraint`:
  - Selection: exactly one whole top-level row of this document in model space
    that is a LINE, POINT, CIRCLE or ARC.
  - Empty selection → `constraint.selection_required`.
  - Wrong entity count or non-fixable geometry (e.g. TEXT) →
    `constraint.fix_one_entity: FIX fixes exactly one LINE, POINT, CIRCLE or ARC`
    (with the entity count / geometry name in the detail).
  - Foreign document → `constraint.foreign_document`; block member or
    sub-element → `constraint.not_addressable`; missing entity →
    `constraint.selection_changed`; non-model space →
    `constraint.not_model_space`.
  - Construction markers and hidden state do not block FIX (same rule as
    CONCENTRIC / TANGENT / MIDPOINT / SYMMETRIC).
  - Target values are read from the current geometry; a non-positive or
    non-finite CIRCLE/ARC radius is refused (`constraint.degenerate_radius`),
    non-finite coordinates with `constraint.fixed`.
  - One FIX per entity: an existing `fix` relation for the same entity is
    removed and replaced (re-FIX after a geometry move stores the new targets;
    repeating FIX is idempotent).
  - Solves the whole relation set through `solve_relations` → one transaction /
    one undo step (geometry write then relation-list commit). A conflicting set
    is refused with `constraint.conflict` and writes neither geometry nor the
    relation list.
- `relation_constraints` maps `fix` using the stored `fixed` array, checking the
  entity-type ↔ length agreement (LINE 4 / POINT 2 / CIRCLE/ARC 3, finite,
  radius > 0) with `constraint.fixed`.
- `relations_to_table` / `relations_from_table` carry `fixed` both ways.
- `DELCONSTRAINT` deletes the `fix` relation through the existing selection
  path (no geometry change, no history entry); the snapshot then has no
  constraint table.

### `.ymodel` minor 88

- `crates/cad-domain/src/ymodel/mod.rs`: `FORMAT_MINOR` 87 → 88, with the
  tier rationale: a pre-88 reader refuses the unknown `fix` kind token and the
  unknown `fixed` row key instead of dropping the locked target.
- `crates/cad-db/src/snapshot/bytes_equal.rs`:
  `DocumentSnapshot::has_fix_constraint()` (any constraint row with
  `"kind": "fix"`).
- `crates/cad-store-zip/src/minor/format_minor_plain.rs`:
  `FORMAT_MINOR_FIX_CONSTRAINT = 88`; chain assert
  `MIDPOINT_SYMMETRIC (87) + 1 == FIX (88)`; `document_minor` checks
  `has_fix_constraint()` first → 88, then midpoint/symmetric → 87, then
  tangent → 86.
- `crates/cad-store-zip/src/read/max_entry_bytes.rs`: lower-minor archive with
  a `fix` row is refused with `unsupported_minor`.
- `crates/cad-store-zip/src/minor.rs`: doc table row and top-tier test updated
  (`FORMAT_MINOR_FIX_CONSTRAINT == cad_domain::ymodel::FORMAT_MINOR`, midpoint =
  88 - 1, tangent = midpoint - 1).
- Existing tests asserting the format constant were synchronized to 88
  (`constraint_more_minor.rs`, `tangent_constraint_minor.rs`); the tier
  expectations for tangent (86), midpoint/symmetric (87), ordinary constraint
  rows (33) and plain documents (4) are unchanged.
- New `crates/cad-store-zip/tests/fix_constraint_minor.rs` pins: fix rows write
  and round-trip at 88 (including the `fixed` array), midpoint/symmetric stay
  87, tangent stays 86, ordinary constraints stay 33, a plain document stays 4,
  a minor-87 archive with a `fix` row is refused `unsupported_minor`, and a
  minor-87 archive without fix rows still opens.

### Connector (`crates/cad-connector-acadrust`)

- `acadrust 0.6.9` has `ACFIXEDCONSTRAINT` in its plain-geometrical DXF/DWG
  reader lists (`AssocConstraintNodeData::Geometrical`) and writes arbitrary
  node class names in both writers.
- Import (`constraints.rs`): `ACFIXEDCONSTRAINT` → `ConstraintKind::Fix`; one
  resolved whole geometry entity; the `fixed` array is rebuilt from the source
  entity geometry (LINE `[x1,y1,x2,y2]`, POINT `[x,y]`, CIRCLE/ARC
  `[cx,cy,r]`) and kept only when the resolved geometry kind matches the source
  entity type. Multiple or unmatched references stay counted as unresolved
  (`import.constraint.node_unresolved`), never guessed.
- Export (`export/constraints/write_constraints.rs`):
  `ConstraintKind::Fix` → class `ACFIXEDCONSTRAINT`, `Geometrical` node data;
  geometry node for LINE/CIRCLE/ARC and a point node for a fixed POINT entity;
  fixed rows whose `fixed` array does not match the entity shape are dropped
  with `export.constraint.fixed_mismatch`.
- Import fixture test updated: the existing `ACFIXEDCONSTRAINT` node now maps
  to a `fix` row (`entities` one entity, `fixed = [0,0,10,0]`) and no
  `import.constraint.node_unsupported` diagnostic remains for that fixture.
- Export → import tests (`tests_export_constraints.rs`) gained Fix rows for a
  LINE, a POINT and a CIRCLE; the canonical comparison now includes `fixed`.

### Grammar / UI / glyph / i18n

- `crates/cad-ui-core/src/session/constraint_arguments.rs`:
  `"FIX" | "FIXED" => SketchConstraint::Fix`; unknown-kind message lists FIX.
  `GEOMCONSTRAINT FIX 10` remains an unknown-kind refusal.
- Frontend `commands/argument-constraint-grammar.ts`: adds `FIX`, `FIXED`.
- `components/ConstraintGlyphs.tsx`: `FIX` glyph `'F'`, label
  `constraint.kind.fix` (already present in both catalogs).
- `ribbon/parametric-panels.ts`: the former pending FIX row is now the real
  `GEOMCONSTRAINT FIX` (`lock` icon) button.
- `crates/cad-ui-core/src/session/snapshot/glyphs.rs`: `constraintGlyphs`
  projects a FIX badge at the LINE midpoint, POINT location or CIRCLE/ARC
  center (no value label).
- i18n (`zh-CN.json` / `en.json`, paired): `draw.kind.geomconstraint.hint` and
  `ribbon.parametric.geometric.hint` describe FIX; the now-unused
  `ribbon.parametric.fix.pending` key was removed from both catalogs.
- Test sync: `constraint-argument.test.ts` (FIX/FIXED admitted, `FIX 10`
  refused), `ribbon-parametric-panels.test.ts` (FIX in the live command list
  and admission set), `ui-copy-clean-batch6.test.ts` (22 → 21 keys, FIX removed
  from the pending list).

## Tests added/updated

- `crates/cad-domain/src/constraint.rs`: FIX JSON round-trip with `fixed`,
  missing `fixed` refused, FIX value refused, non-FIX `fixed` refused, bad
  lengths/non-finite refused, arity/duplicate/zero-id rules.
- `crates/cad-constraint/src/tests.rs`: `FixedPoint` pins a point/line
  endpoints, fixed line vs conflicting direction, fixed point + Midpoint mix,
  non-finite target refused.
- `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_fix.rs`
  (new, registered in `constraint_roundtrip.rs`):
  - FIX LINE: relation kind/entities/fixed/value, geometry unchanged, one undo
    step, snapshot row `kind="fix"` with `fixed`, reopen installs the relation
    and the line stays at the fixed target, conflicting length drive refused
    with no writes.
  - FIX POINT: fixed `[x,y]`, conflicting coordinate drive refused.
  - FIX CIRCLE and ARC: `[cx,cy,r]` target, radius conflict refused, arc span
    preserved.
  - FIX LINE + MIDPOINT: point moves to the line midpoint, fixed line stays put.
  - Re-FIX after MOVE replaces the stored targets; repeat is idempotent.
  - `DELCONSTRAINT` drops the fix without moving geometry; a later length drive
    moves the line again.
  - Refusals: empty selection, two entities, non-fixable TEXT, foreign
    document, sub-element reference, Viewer mode (no writes).
  - Small table: missing `fixed` on a fix row, bad lengths, non-finite values,
    valued fix row, non-fix row carrying `fixed`.
- Host import: `cad-app/src/host/tests/constraint_import.rs` gained a Fix row
  test (`imported_fix_rows_install_with_their_fixed_targets`): the row is
  validated, solved by `solve_imported_relations` and installed with its
  `fixed` targets.
- Connector: `tests_constraints.rs` (fix import), `tests_export_constraints.rs`
  (LINE/POINT/CIRCLE fix export→import round-trip, fixed in canonical).
- Store: `fix_constraint_minor.rs` (new) and the two existing minor-assert
  updates.
- UI-core: `tests_constraint_arguments.rs` (FIX/FIXED accepted; `FIX 10`
  refused).

## Main-controller verification commands (NOT RUN in this lane)

```bash
cargo test -p cad-domain constraint --locked
cargo test -p cad-constraint --locked
cargo test -p cad-app --test constraint_roundtrip --locked
cargo test -p cad-app constraint_import --locked
cargo test -p cad-store-zip --test fix_constraint_minor --locked
cargo test -p cad-store-zip --test constraint_more_minor --locked
cargo test -p cad-store-zip --test tangent_constraint_minor --locked
cargo test -p cad-connector-acadrust --lib constraints --locked
cargo test -p cad-ui-core constraint_arguments --locked
cargo test -p cad-host --lib --locked
(cd apps/desktop-ui && node --test test/constraint-argument.test.ts test/ribbon-parametric-panels.test.ts test/ui-copy-clean-batch6.test.ts)
cargo fmt --all -- --check
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## Evidence status

- All commands above: **NOT RUN**.
- Only source, test and this document were edited. No build/test/typecheck/
  screenshot command was executed in this lane.
- The connector mapping depends on `acadrust 0.6.9` `ACFIXEDCONSTRAINT` being
  parsed as `AssocConstraintNodeData::Geometrical`; verified by reading the
  dependency source (`is_dxf_plain_geometrical_constraint` in
  `io/dxf/reader/section_reader/associative.rs` and the DWG reader list). Real
  DXF/DWG runtime round-trip remains to be run by the main controller.
- `cad-host`'s `src/tests/mechanical/body_entity.rs` received only the required
  `ConstraintRelation { fixed: Vec::new() }` field initializer because the
  struct gained a public field; no other cad-host code was touched.
