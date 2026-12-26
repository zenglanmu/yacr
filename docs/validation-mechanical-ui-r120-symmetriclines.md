# Round 120 — `GEOMCONSTRAINT SYMMETRIC` over two LINEs about an axis LINE (`.ymodel` minor 92)

Lane: `symmetriclines` (worktree `r120-symmetriclines`, branch
`solidworks/r120-symmetriclines`, base main `7da9d5e4c`).

This document is an honest **NOT RUN** record. Only source, tests and this
document were edited in this lane; every verification command below is for the
main controller to run. No `cargo test`/`cargo build`/`cargo check`/`npm test`/
`npm run build`/`npx tsc`/screenshot command was executed here.

## What changed

### Application layer (`crates/cad-app/src/constraint`)

- `midpoint_symmetric.rs` (`apply_symmetric_constraint`):
  - `SYMMETRIC` still accepts exactly two POINTs and one LINE (axis); the
    existing normalization `[point1, point2, line]` and point-order/idempotency
    rules are unchanged.
  - New form: three selected entities that are **all LINE** (whole top-level
    model-space rows; the same selection rules as before — construction/hidden
    markers are allowed, foreign document / block member / sub-element /
    non-model-space / other geometry are refused by the existing codes).
    Normalization is `[line1, line2, axis]` in **selection order**: the first
    selected LINE is line1, the second is line2 (the mirrored pair) and the
    third is the axis. The stored row is `ConstraintRelation { kind:
    Symmetric, entities: [line1, line2, axis], value: None, fixed: [] }`.
  - Any other 3-entity combination (two LINEs + POINT, POINT + LINE + LINE,
    LINEs + CIRCLE, …) and any other entity count stays
    `constraint.symmetric_entities`. Empty selection stays
    `constraint.selection_required`. Messages now name both forms:
    `SYMMETRIC needs two POINT entities and one LINE, or two LINE entities and
    one axis LINE`.
  - Idempotency reuses the existing rule generalized over both forms: an
    existing `symmetric` row with the same third entity (axis) and the same two
    mirrored entities in either order is the same relation; no second row is
    added and the stored order is kept.
  - Repeated selection references are de-duplicated by
    `selection_point_line_entities` as before; if fewer than three distinct
    entity rows remain, the arity check refuses with
    `constraint.symmetric_entities`. The domain validator
    (`ConstraintTable::validate`) still rejects a persisted row that names the
    same entity twice.
  - Viewer mode is refused by the existing command permission gate
    (`PermissionDenied`, zero writes).

### Solver mapping (`crates/cad-app/src/constraint/selection_lines.rs`)

- `relation_constraints` SYMMETRIC arm:
  - if the relation has three entities and all three are LINE slots in the
    solve set, it emits **two** existing solver primitives, no new solver
    variant:
    - `SymmetricAboutLine { p1: line1.start, p2: line2.start, a: axis.start,
      b: axis.end }`
    - `SymmetricAboutLine { p1: line1.end, p2: line2.end, a: axis.start,
      b: axis.end }`
    so pairing is start-to-start and end-to-end;
  - otherwise it runs the existing two-POINTs/one-LINE path unchanged.
  - A relation whose shape is neither (including a hand-edited row naming a
    non-POINT/non-LINE) returns `constraint.symmetric_entities` with the
    updated two-form message.
- Solver variables / axis participation: `solve_relations` collects the union
  of every relation's entity ids and `build_model` puts **two point variables
  for every LINE**, including the axis LINE. Therefore the axis LINE is a
  solver variable like the two mirrored LINEs; when nothing pins it, the
  least-norm projection may move all three lines (line1, line2 and axis) and
  only the reflection equations are guaranteed. An axis / line pinned by
  `FIX` (FixedPoint constraints) or driving coordinates makes the mirrored
  line land on the exact mirror points. The tests cover both cases.
- No new `Constraint` variant was needed; the existing
  `Constraint::SymmetricAboutLine` residual (`cross(u, mid - a)` and
  `dot(u, p2 - p1)` with unit axis direction, zero-length axis →
  `SolveError::Degenerate`) is reused. Write-back still rewrites every LINE in
  the solve model (`solve_relations`), so both endpoints of line2 are written
  back; a pre-existing axis/line is rewritten too if the solver moved it.
- Load / import re-solve uses the same mapping through
  `loaded_constraint_residual` / `solve_imported_relations`.

### `.ymodel` minor 92

- `crates/cad-domain/src/ymodel/mod.rs`: `FORMAT_MINOR` 91 → **92**, with the
  tier rationale (three-LINE `symmetric` takes 92; the two-POINT form keeps
  87).
- `crates/cad-domain/src/constraint.rs`: module/enum docs describe both
  `symmetric` row shapes; the domain table still checks only arity 3, distinct
  entity ids, no value and no fixed array (the tier is decided from the
  snapshot's element geometry).
- `crates/cad-db/src/snapshot/symmetric_lines_tier.rs` (new sibling module,
  registered in `snapshot/mod.rs` so other snapshot files stay under the
  1000-line gate): `DocumentSnapshot::has_symmetric_lines_constraint()`.
  - Predicate: any `tables/constraints.json` row with `kind == "symmetric"`
    whose `entities` array has exactly three ids and every id matches an
    element shard whose `payload.geometry.class == "cad:Line"`. Constraint
    rows store `EntityId.0`, the same value as `ElementSnapshot::id`. No
    shard / no matching LINE element → false, so the two-POINT form keeps its
    lower tier.
- `crates/cad-store-zip/src/minor/format_minor_plain.rs`:
  - `FORMAT_MINOR_SYMMETRIC_LINES = 92`, chain assert
    `PIERCE_ELLIPSE (91) + 1 == SYMMETRIC_LINES (92)`;
  - `document_minor` checks `has_symmetric_lines_constraint()` **first** →
    92, then pierce-on-ellipse → 91, tangent side → 90, pierce → 89, fix → 88,
    midpoint/symmetric → 87, tangent → 86, … (unchanged below).
- `crates/cad-store-zip/src/read/max_entry_bytes.rs`: a lower-minor archive
  (`minor < 92`) that carries a three-LINE symmetric row is refused with
  `unsupported_minor` before the pierce-ellipse/tangent-side/pierce/fix gates
  (reason: a pre-92 reader maps `symmetric` only as two POINTs and one LINE
  and would refuse/mis-solve the row).
- `crates/cad-store-zip/src/minor.rs`: doc table row added
  (`symmetric` over two LINEs and an axis LINE → 92), top-tier unit test pins
  `SYMMETRIC_LINES == FORMAT_MINOR` and
  `PIERCE_ELLIPSE == SYMMETRIC_LINES − 1`, constant re-exported.
- Existing `FORMAT_MINOR` assertions synchronized 91 → 92:
  `cad-store-zip/tests/{pierce_ellipse_minor.rs, tangent_constraint_minor.rs,
  fix_constraint_minor.rs, tangent_side_minor.rs, constraint_more_minor.rs,
  pierce_constraint_minor.rs}` and
  `cad-store-zip/tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs`
  (assertion + changelog sentence). Per-tier expectations (pierce ellipse 91,
  tangent side 90, pierce 89, fix 88, midpoint/symmetric 87, tangent 86,
  ordinary rows 33, plain 4) are unchanged.
- New `crates/cad-store-zip/tests/symmetric_lines_minor.rs`:
  three-LINE symmetric → 92 (round-trip + rewrite keeps 92; the two-POINT row
  in the same table is preserved); two-POINT symmetric → 87; pierce on
  ELLIPSE → 91; tangent side → 90; pierce → 89; fix → 88; tangent → 86;
  ordinary constraint table → 33; ordinary document (with LINE/POINT/
  CIRCLE/ELLIPSE entities but no constraint rows) → 4; minor 91/90/87 archives
  carrying a three-LINE symmetric row → `unsupported_minor`; a minor-91
  archive with only the two-POINT symmetric row still opens.

### Connector (`crates/cad-connector-acadrust`)

Decision: **real mapping**, not a named drop. acadrust 0.6.9's
`AssocConstraintNodeData::Geometrical` (`ACSYMMETRICCONSTRAINT`) connects to
geometry nodes; `geometry_entities` already resolves `Line` geometry nodes
(via `AssocConstraintNodeData::Line` / `BoundedLine` and their geometry
dependencies), and the exporter already writes `ACCONSTRAINEDLINE` geometry
nodes for LINE entities. A symmetric constraint node can therefore reference
the three LINE geometry nodes.

- Import (`constraints.rs`): the `ACMIDPOINTCONSTRAINT` /
  `ACSYMMETRICCONSTRAINT` block now accepts `symmetric` with either exactly two
  `Point` nodes + one `Line` node, or exactly three entities all `Line`
  (`ids.len() == 3`); any other shape (e.g. two LINEs + POINT, two LINEs +
  CIRCLE) stays `unresolved` (`import.constraint.node_unresolved`). For the
  three-LINE form the row is the three LINE ids in source order
  (`[line1, line2, axis]`); the two-POINT form keeps its existing
  `[point1, point2, line]` normalization and point order.
- Export (`export/constraints/write_constraints.rs`): `three_lines` is now an
  accepted `Symmetric` shape (`two_points_one_line || three_lines`). All three
  are emitted as `ACCONSTRAINEDLINE` geometry nodes in row order (no point
  nodes); a shape mismatch still drops the row by name with
  `export.constraint.geometry_mismatch` and marks the report non-`Complete`.
- Tests (`tests_export_constraints.rs`):
  - new `symmetric_lines_round_trip_through_dxf_and_dwg`: one row
    `Symmetric { entities: [1, 2, 3] }` over the fixture's three LINEs is
    exported and re-imported through the real acadrust writer/reader for both
    DXF and DWG, and the imported rows equal the supplied row (order
    preserved, no `geometry_mismatch`);
  - new `a_symmetric_with_two_lines_and_a_point_is_dropped_by_name`:
    `entities: [1, 2, 6]` (two LINEs + one POINT) is dropped with
    `export.constraint.geometry_mismatch` and the report is not `Complete`;
  - the existing shared fixture's two-POINT symbol row `[6, 7, 1]` remains in
    the DXF/DWG equality tests.

### i18n / frontend

No command syntax, payload, glyph, panel or UI component changed
(`GEOMCONSTRAINT SYM` and `ConstraintGlyphs` are untouched).

- `crates/cad-ui-core/i18n/{zh-CN,en}.json`:
  `draw.kind.geomconstraint.hint` and `ribbon.parametric.geometric.hint` now
  also describe two LINEs mirrored about a third LINE:
  - zh draw: `…或对两条 LINE 关于第三条 LINE（对称轴）添加对称关系…`;
  - en draw: `…or to two selected LINEs mirrored about a third selected LINE
    (the axis of symmetry)…`;
  - zh ribbon: `…或选中两条 LINE 和一条对称轴 LINE（按选择顺序第三条为对称轴）…`;
  - en ribbon: `…or two selected LINEs and one axis LINE (the third selected
    LINE)…`.
- `apps/desktop-ui/test/mechanical-copy-clean.test.ts`: a new assertion test
  pins those four phrases (the existing PIERCE hint assertions are unchanged).

## Tests added / updated

- Solver: `crates/cad-constraint/src/symmetric_lines_tests.rs` (new, registered
  in `cad-constraint/src/lib.rs`):
  - two `SymmetricAboutLine` pairs solved together with a free axis (line1
    x=2 endpoints (2,4)/(2,8), axis x=5 vertical, line2 initial
    (12,6)/(12,10)): residual ≈ 0, solved line2 endpoints are the exact
    reflection of line1 about the solved axis, and line2 actually moved; no
    claim is made about line1/axis staying put in this free case;
  - FixedPoint on line1 endpoints and axis endpoints: line2 lands on exact
    mirror points (8,4)/(8,8), pinned endpoints do not drift;
  - zero-length axis → `SolveError::Degenerate { a: 4, b: 5 }`.
- Application: `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_symmetric_lines.rs`
  (new; registered in `constraint_roundtrip.rs`):
  - LINE+LINE+LINE in selection order `[first, second, axis]` → one relation
    `[first, second, axis]`, no value, residual/mirror relation holds for both
    endpoints, line2 moved, one undo transaction; snapshot row
    `kind=symmetric`, `entities=[first, second, axis]`, no value/fixed;
    snapshot install/reopen keeps the relation and the mirror relation;
    undo restores all three lines;
  - line1 + axis FIXed → line2 endpoints ≈ (8,4)/(8,8) mirror points, fixed
    lines/axis stay at their targets;
  - reversed mirrored-pair selection order is preserved and a repeat in the
    other order is idempotent (one relation, stored order kept);
  - refusals: empty (`constraint.selection_required`); two lines; two lines +
    circle; two lines + POINT; POINT + two lines; four entities; two lines +
    two points; duplicate reference leaving two distinct entities → all
    `constraint.symmetric_entities`; foreign document →
    `constraint.foreign_document`; sub-element → `constraint.not_addressable`;
    no relation/undo written;
  - conflict: three FIXed lines in non-mirror positions + SYMMETRIC →
    `constraint.conflict`, relations/geometry/undo unchanged;
  - Viewer mode → `PermissionDenied`, no relation/geometry written;
  - `DELCONSTRAINT` on one line removes the relation, geometry unchanged, no
    constraint table written.
- Existing two-POINT symmetric tests in
  `constraint_roundtrip_more.rs` are untouched and remain the regression
  coverage for the legacy form.
- Minor: see the new `symmetric_lines_minor.rs` list above.
- Connector: see the two new tests in `tests_export_constraints.rs` above.
- Frontend: new hint assertion test in `mechanical-copy-clean.test.ts`.

## Boundaries

- Only two SYMMETRIC row shapes are accepted: two POINTs + one LINE, or two
  LINEs + one axis LINE. Pairing for LINEs is fixed start-to-start /
  end-to-end; there is no nearest-endpoint or swapped pairing.
- For the three-LINE form the third selected entity is the axis (selection
  order is semantic); the axis LINE is part of the solve set and can move
  unless pinned by FIX/coordinates. A zero-length axis remains
  `SolveError::Degenerate` (application solve reports
  `constraint.solve_invalid`); a non-zero but collinear/overlapping axis is
  allowed like the existing point-pair reflection.
- No new solver constraint variant and no new command/syntax/glyph. A
  hand-edited three-LINE `symmetric` row still requires the snapshot's element
  shards to classify the tier (an archive without shards keeps the two-POINT
  tier, matching the pierce-on-ellipse predicate contract).
- Connector normalization is source-order based for all three LINE geometry
  nodes; other shapes are not guessed and stay unresolved/dropped by name.
- Existing `.ymodel` versions below 92 that contain a three-LINE symmetric row
  are refused by the read gate rather than silently dropping/mis-solving it.
- No GUI/GPU/pixel or real-DXF-vendor evidence is claimed; all tests are
  contract/synthetic tests and are **NOT RUN** in this lane.

## Main controller verification commands (all NOT RUN here)

```bash
cargo test -p cad-constraint symmetric_lines_tests --locked
cargo test -p cad-app --test constraint_roundtrip symmetric_lines --locked
cargo test -p cad-store-zip --test symmetric_lines_minor --locked
cargo test -p cad-store-zip --test pierce_ellipse_minor --locked
cargo test -p cad-store-zip --test constraint_more_minor --locked
cargo test -p cad-store-zip --test pierce_constraint_minor --locked
cargo test -p cad-store-zip --test fix_constraint_minor --locked
cargo test -p cad-store-zip --test tangent_constraint_minor --locked
cargo test -p cad-store-zip --test tangent_side_minor --locked
cargo test -p cad-store-zip --test archive --locked
cargo test -p cad-connector-acadrust symmetric_lines --locked
cargo test -p cad-connector-acadrust a_symmetric_with_two_lines_and_a_point_is_dropped_by_name --locked
cargo test -p cad-domain --lib constraint --locked
(cd apps/desktop-ui && node --test test/mechanical-copy-clean.test.ts)
cargo fmt --all -- --check
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

All of the above are **NOT RUN** in this lane.
