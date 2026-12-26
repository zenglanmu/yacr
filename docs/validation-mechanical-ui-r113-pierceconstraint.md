# Round 113 — `GEOMCONSTRAINT PIERCE` (`.ymodel` minor 89)

Lane: `pierceconstraint` (worktree `r113-pierceconstraint`, branch
`solidworks/r113-pierceconstraint`, base main `c0351595c`).

This document is an honest **NOT RUN** record. Only source, tests and this
document were edited in this lane; every verification command below is for the
main controller to run.

## What changed

### Row shape (`crates/cad-domain/src/constraint.rs`)

- `ConstraintKind::Pierce`, token `"pierce"`, arity 2 (`[point, curve]`), no
  value and no `fixed` array.
- `ConstraintTable::validate` rules:
  - exactly 2 distinct, non-zero entity ids (`constraint.arity:` /
    `constraint.duplicate_entity:`);
  - a `value` is refused by the existing non-dimensional rule
    (`constraint.value: ... is not dimensional`);
  - a non-empty `fixed` array is refused by the existing non-FIX rule
    (`constraint.fixed: row ... (pierce) is not a FIX row ...`).
- JSON round-trip tests pin `kind = "pierce"`, `entities` of length 2, no
  `value` key and no `fixed` key. The domain does not know entity types, so the
  POINT/curve agreement is enforced by the application layer (`PIERCE`
  command), `relation_constraints`, and the connector importer.

### Solver (`crates/cad-constraint`)

New primitives in `solve/constraint.rs` (finite-difference Jacobian, unchanged
LM loop):

- `Constraint::PointOnLine { point, a, b }` — one residual
  `cross(u, p - a)` where `u = normalize(b - a)`, i.e. the signed distance of
  the point from the infinite line `a -> b` (positive on the left of `a -> b`);
  scale is `u` (unit direction, same as `Tangent`/`Symmetric`). A zero-length
  line (`|b - a| <= 1e-12`) returns the crate's existing
  `SolveError::Degenerate { a, b }` through `direction()`.
- `Constraint::PointOnCircle { point, center, radius }` — one residual
  `|p - c| - r`; the center is a point variable and the radius is a solver
  radius variable. `r` is **not** validated here: a zero/negative radius still
  produces the same residual, and the caller refuses an invalid final radius
  on write-back. `radius` out of range returns
  `SolveError::RadiusIndexOutOfRange`.
- `crates/cad-constraint/src/tests.rs`:
  - point `(8,3)` vs line `(0,0)-(10,0)` → solved point is on the solved
    infinite line (`cross` residual ≈ 0) and the point really moved;
  - point `(10,0)` vs circle center `(0,0)` radius `5` → solved
    `|p - c| == r`; with the center pinned, the correction moves the
    point/radius (asserts a non-trivial move and `r > 0`);
  - zero radius `|p - c| - 0` still converges to `|p - c| == r` (no solve
    error);
  - degenerate line → `SolveError::Degenerate`;
  - pinned off-line point + `PointOnLine` → `Conflict`/`NotConverged` with
    residual > 1e-6.

### Application layer (`crates/cad-app/src/constraint`)

- `SketchConstraint::Pierce` (`token()` = `"PIERCE"`), added to `needs_two`
  (it never reaches the line-only value path because it has its own apply
  function; the other kinds' semantics/messages are unchanged).
- New `pierce.rs` — `apply_pierce_constraint`:
  - Empty selection → `constraint.selection_required`
    (`PIERCE needs two selected entities (one POINT and one LINE, CIRCLE or ARC)`).
  - Resolve selection refs:
    - foreign document → `constraint.foreign_document`;
    - block member or sub-element → `constraint.not_addressable`;
    - missing entity → `constraint.selection_changed`;
    - non-model space → `constraint.not_model_space`;
    - non-POINT/LINE/CIRCLE/ARC geometry → `constraint.pierce_entities` with
      the geometry name;
    - duplicate entity refs are de-duplicated.
    Construction markers and hidden state do not block the relation (same rule
    as TANGENT/MIDPOINT/SYMMETRIC/FIX).
  - Count mismatch (non-empty selection of 1 or 3+ whole entities) →
    `constraint.pierce_entities` (the kind-specific code used by
    MIDPOINT/SYMMETRIC/TANGENT, with the entity count in the detail).
  - After the count check, exactly one POINT and one LINE/CIRCLE/ARC is
    required; otherwise `constraint.pierce_entities: PIERCE needs one POINT and
    one LINE, CIRCLE or ARC`.
  - Row normalization: `entities = [point, curve]` regardless of selection
    order. Repeating the same pair is idempotent (`contains` check).
  - Solves the whole relation set through `solve_relations` → one transaction /
    one undo step (geometry write then relation-list commit). A conflicting set
    is refused with `constraint.conflict` and writes neither geometry, the
    relation list, nor an undo record.
- `relation_constraints`:
  - POINT + LINE → `Constraint::PointOnLine { point, a: line.start, b: line.end }`
    (the infinite line through the LINE endpoints);
  - POINT + CIRCLE/ARC → `Constraint::PointOnCircle { point, center, radius }`
    (the supporting circle; the arc sweep is not clamped);
  - the POINT id is found by geometry in `point_entities`, the LINE by
    `lines`, and the CIRCLE/ARC by `radials`, so either persisted entity order
    resolves; a pair without exactly one point and one line/radial is
    `constraint.pierce_entities`.
- Write-back: `solve_relations` already loops over `model.lines`,
  `model.point_entities` and `model.radials` and updates
  `SemanticGeometry::Point`, `Line`, `Circle`/`Arc` in one staged transaction;
  no write-back branch was missing. The new app test asserts the POINT entity
  is in the solved model (`solved 1 point(s)`) and that its stored position
  changed to lie on the solved line. `solve_imported_relations` has the same
  point write-back, and `loaded_constraint_residual` re-solves through
  `build_model` + `relation_constraints`.
- `relations_to_table` / `relations_from_table` carry `pierce` both ways.
- `apply_sketch_constraint` dispatches `Pierce` and the missing-kind message
  lists `PIERCE`.
- `DELCONSTRAINT` drops a pierce relation through the existing selection path
  (no geometry change, no history entry); after deletion a `DIMCONSTRAINT
  COORDYPOINT` moves the point off the line again.
- A `FIX`-pinned off-line point plus `PIERCE` on that point/line is refused
  with `constraint.conflict` and zero writes once the line is also `FIX`-pinned
  (with a free line the solver could move the line through the pinned point;
  the test pins both entities so the set is genuinely inconsistent).

### `.ymodel` minor 89

- `crates/cad-domain/src/ymodel/mod.rs`: `FORMAT_MINOR` 88 → 89, with the
  tier rationale: a pre-89 reader refuses the unknown `pierce` kind token
  instead of silently dropping the relation.
- `crates/cad-db/src/snapshot/pierce_constraint_tier.rs` (new sibling module,
  registered in `snapshot/mod.rs`, so `bytes_equal.rs` stays under the
  1000-line gate): `DocumentSnapshot::has_pierce_constraint()` (any constraint
  row with `"kind": "pierce"`).
- `crates/cad-store-zip/src/minor/format_minor_plain.rs`:
  `FORMAT_MINOR_PIERCE_CONSTRAINT = 89`; chain assert
  `FIX (88) + 1 == PIERCE (89)`; `document_minor` checks
  `has_pierce_constraint()` first → 89, then `fix` → 88,
  midpoint/symmetric → 87, tangent → 86.
- `crates/cad-store-zip/src/read/max_entry_bytes.rs`: a lower-minor archive
  carrying a `pierce` row is refused with `unsupported_minor` (before the fix
  gate).
- `crates/cad-store-zip/src/minor.rs`: doc table row and top-tier test updated
  (`PIERCE == FORMAT_MINOR`, fix = pierce − 1, midpoint/symmetric = fix − 1,
  tangent = midpoint − 1).
- Existing tests asserting the format constant were synchronized to 89
  (`constraint_more_minor.rs`, `tangent_constraint_minor.rs`,
  `fix_constraint_minor.rs` global `FORMAT_MINOR` assert, and the
  `archive_two_writes...` manifest assertion); the per-tier expectations for
  fix (88), tangent (86), midpoint/symmetric (87), ordinary constraint rows
  (33) and plain documents (4) are unchanged.
- New `crates/cad-store-zip/tests/pierce_constraint_minor.rs` pins:
  - pierce rows write at 89 and round-trip (value/fixed keys absent);
  - fix rows stay 88;
  - midpoint/symmetric stay 87;
  - tangent stays 86;
  - ordinary constraint table stays 33;
  - plain document stays 4;
  - a minor-88 archive containing a pierce row is refused
    `unsupported_minor`;
  - a minor-88 archive without pierce rows still opens.

### Connector (`crates/cad-connector-acadrust`)

- `acadrust 0.6.9` has `ACPOINTCURVECONSTRAINT` in its plain-geometrical
  DXF/DWG reader lists (`is_dxf_plain_geometrical_constraint` in
  `io/dxf/reader/section_reader/associative.rs` and the DWG reader list). This
  is the point-on-curve source class, the closest explicit match for PIERCE;
  there is no literal `pierce` class in the upstream constraint vocabulary.
- Import (`constraints.rs`): `ACPOINTCURVECONSTRAINT` → `ConstraintKind::Pierce`;
  exactly one resolved POINT and one resolved LINE/CIRCLE (ARC arrives as
  `Geometry::Circle`), normalized point-first; any other shape (two points,
  two curves, a point node attached to a line endpoint, etc.) stays counted as
  unresolved (`import.constraint.node_unresolved`), never guessed.
- Export (`export/constraints/write_constraints.rs`):
  `ConstraintKind::Pierce` → class `ACPOINTCURVECONSTRAINT`, `Geometrical`
  node data; one POINT entity becomes a point node, the LINE/CIRCLE/ARC
  becomes a geometry node; geometry mismatch drops the row with
  `export.constraint.geometry_mismatch`. Rows naming missing entities still
  drop with `export.constraint.entity_missing`.
- Round-trip fixture (`tests_export_constraints.rs`): added PIERCE rows for a
  POINT + LINE and a POINT + CIRCLE; the existing DXF and DWG canonical
  export→import comparisons now include them.

### Grammar / UI / glyph / i18n

- `crates/cad-ui-core/src/session/constraint_arguments.rs`:
  `"PIERCE" => SketchConstraint::Pierce`; the unknown-kind message lists
  PIERCE. No alias beyond PIERCE. `GEOMCONSTRAINT PIERCE 2` remains an
  unknown-kind refusal (the whole argument is the kind).
- Frontend `commands/argument-constraint-grammar.ts`: adds `'PIERCE'`;
  `constraint-argument.test.ts` admits PIERCE/Pierce/pierce and refuses
  `PIERCE 2`.
- `components/ConstraintGlyphs.tsx`: `PIERCE` glyph `'P'` (letters T/M/S/F/H/V/
  X/Y/R were taken; P is free) and label `constraint.kind.pierce`.
- `ribbon/parametric-panels.ts`: there was no PIERCE pending item in this
  panel, so a real `GEOMCONSTRAINT PIERCE` button (`dot` icon) was added after
  SYMMETRIC; no `ribbon.parametric.pierce.pending` key exists or was removed.
  `ribbon-parametric-panels.test.ts` updates the exact live-command list,
  adds `GEOMCONSTRAINT PIERCE` to the admission set, and adds
  `constraint.kind.pierce` to the referenced-key list.
  (`apps/desktop-ui/test/ui-copy-clean-batch6.test.ts` keeps its 21 pending
  keys; it had no pierce entry.)
- `crates/cad-ui-core/src/session/snapshot/glyphs.rs`: `constraintGlyphs`
  projects a PIERCE badge at the POINT entity's location (found by geometry
  among the relation's entities, so an unordered legacy row still anchors on
  the POINT); no value label.
- i18n (`zh-CN.json` / `en.json`, paired):
  - new `constraint.kind.pierce` = `"穿透"` / `"Pierce"`;
  - `draw.kind.geomconstraint.hint` and `ribbon.parametric.geometric.hint`
    describe PIERCE (one POINT + one LINE/CIRCLE/ARC).
- Note on the mechanical domain ribbon: `apps/desktop-ui/src/domains/mechanical/ribbon.ts`
  still has `mechanical.pierce` as a pending row with
  `mechanical.pending.constraint`. That file and its fixtures/tests are outside
  this lane's allowed file allowlist (this lane was scoped to
  `ribbon/parametric-panels.ts` and its tests); it was not edited. See Risks.

## Tests added/updated

- `crates/cad-domain/src/constraint.rs`: pierce JSON round-trip (no
  value/fixed), value refused, arity counts, non-fix `fixed` refused, duplicate
  entity refused.
- `crates/cad-constraint/src/tests.rs`: point-on-line, point-on-circle
  (split correction and pinned center), zero radius is a residual not an error,
  degenerate line error, fixed off-line point conflict.
- `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_pierce.rs`
  (new, registered in `constraint_roundtrip.rs`):
  - POINT + LINE with curve selected first: normalized row `[point, line]`,
    token/kind/value/fixed, `constraint.applied` diagnostic reports
    `solved 1 point(s)`, solved point lies on the solved line and moved, one
    undo step, repeat idempotent, snapshot row `kind="pierce"` with 2 entities
    and no value/fixed, reopen installs and residual ≈ 0, undo restores the
    original line and point.
  - POINT + CIRCLE: `|p - c| == radius`, positive radius, non-trivial
    point/center/radius move.
  - POINT + ARC: `|p - c| == radius`, arc span preserved.
  - Refusals: empty selection (`constraint.selection_required`), 1 entity,
    3 entities, two LINEs, two POINTs, POINT + ELLIPSE (all
    `constraint.pierce_entities`), foreign document
    (`constraint.foreign_document`), sub-element
    (`constraint.not_addressable`); no relation/undo writes.
  - Viewer mode: `PermissionDenied`, no writes.
  - FIX off-line POINT + FIX LINE + PIERCE: `constraint.conflict`, relation
    list, geometry and undo depth unchanged.
  - `DELCONSTRAINT`: relation removed, geometry/undo unchanged, no constraint
    table in snapshot, then `COORDYPOINT` moves the point to y = 7.
- Store: `pierce_constraint_minor.rs` (new) and the four existing
  `FORMAT_MINOR` assertions updated to 89.
- Connector: `tests_export_constraints.rs` PIERCE rows in the DXF and DWG
  canonical round-trip.
- Host import: `cad-app/src/host/tests/constraint_import.rs` gained
  `imported_pierce_rows_solve_the_point_onto_the_line` (publish via
  `solve_imported_relations`, the POINT write-back, normalized relation).
- UI-core: `tests_constraint_arguments.rs` (PIERCE accepted
  case-insensitively; `PIERCE 2`/`PIERCE X` refused as unknown kind).

## Main-controller verification commands (NOT RUN in this lane)

```bash
cargo test -p cad-domain constraint --locked
cargo test -p cad-constraint --locked
cargo test -p cad-app --test constraint_roundtrip --locked
cargo test -p cad-app constraint_import --locked
cargo test -p cad-store-zip --test pierce_constraint_minor --locked
cargo test -p cad-store-zip --test fix_constraint_minor --locked
cargo test -p cad-store-zip --test tangent_constraint_minor --locked
cargo test -p cad-store-zip --test constraint_more_minor --locked
cargo test -p cad-connector-acadrust --lib constraints --locked
cargo test -p cad-ui-core constraint_arguments --locked
(cd apps/desktop-ui && node --test test/constraint-argument.test.ts test/ribbon-parametric-panels.test.ts test/ui-copy-clean-batch6.test.ts)
cargo fmt --all -- --check
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## Evidence status

- All commands above: **NOT RUN**.
- Only source, test and this document were edited. No build/test/typecheck/
  screenshot command was executed in this lane.
- The connector mapping relies on `acadrust 0.6.9` parsing
  `ACPOINTCURVECONSTRAINT` as `AssocConstraintNodeData::Geometrical`; verified
  by reading the dependency source only. Real DXF/DWG runtime round-trip is
  **NOT RUN** and must be confirmed by the main controller.
- Solver semantics for ARC reuse the supporting circle (sweep not clamped),
  matching the existing TANGENT handling; a point projected onto the
  supporting circle can land outside the arc's sweep. This is documented in the
  row/command/solver docs and is a known boundary.
- `PointOnCircle` lets the LM projection move the point, center and radius;
  tests assert the invariant `|p - c| == r` rather than a specific split.

## Risks / follow-ups

- `apps/desktop-ui/src/domains/mechanical/ribbon.ts` still exposes
  `mechanical.pierce` as a pending row and `mechanical.pending.constraint`
  still says PIERCE is unavailable (with tests in
  `mechanical-copy-clean.test.ts`, `domain-pending-copy.test.ts`,
  `domain-round50-truth.test.ts`, `mechanical-help-center.test.ts` and the
  `mechanical-2024` fixture). Those files were outside this lane's allowlist.
  A follow-up round should turn that row into a real `GEOMCONSTRAINT PIERCE`
  button and update those pending sets/copy tests (the parametric panel's
  PIERCE button is live in this round).
- `ConstraintKind::Pierce` arity is entity-count only at the domain layer;
  importing a malformed table with `pierce` over two arbitrary ids is refused
  at the app relation/command layer rather than by `ConstraintTable::validate`.
  This matches the existing type-agnostic row design.
- `cad-constraint` tests file is 963 lines, below the 1000-line gate; any
  further additions should go into a new test module.
