# Round 123 — `GEOMCONSTRAINT MIDPOINT` on a POINT and an ARC (`.ymodel` minor 95)

Lane: `midpointarc` (worktree `r123-midpointarc`, branch
`solidworks/r123-midpointarc`, base `dc49335f6`, which includes round 122).

This document is an honest **NOT RUN** record. Only source, tests, i18n strings
and this document were edited in this lane; every verification command below
is for the main controller to run. No `cargo test`/`cargo build`/`cargo check`/
`npm test`/`npm run build`/`npx tsc`/screenshot command was executed here.
(`rustfmt --edition 2021` was run on the edited Rust files only; no compiler,
linker or test was invoked.)

## What changed

### Solver (`crates/cad-constraint`)

- `solve/constraint.rs`: new variant

  ```rust
  MidpointArc {
      point: usize,
      center: usize,
      radius: usize,
      e: [f64; 2],
  }
  ```

  - `point`/`center` are point variable indices, `radius` is a radius variable
    index (the same conventions as `PointOnCircle`/`Tangent`), and `e` is the
    **constant** unit direction from the arc center to the mid-sweep point in
    the solver plane.
  - Residuals (2 rows):

    ```text
    p.x - (center.x + radius * e[0])
    p.y - (center.y + radius * e[1])
    ```

    i.e. `p - (center + r * e)`. The center and radius are solver variables, so
    a free arc may move and resize; the arc's start/sweep angles are not solver
    variables and are preserved by the write-back.
  - Guards/errors: missing point indices use the existing
    `SolveError::IndexOutOfRange`, a missing radius index uses
    `SolveError::RadiusIndexOutOfRange`; a non-finite `e` returns the new
    `SolveError::InvalidMidpointArc`. Degenerate arcs are rejected by the
    application mapping layer before the constraint is built.
  - `lib.rs`: registered the new `midpoint_arc_tests` module and updated the
    crate-level supported-relations list.
- New `midpoint_arc_tests.rs` (4 tests):
  1. Center `(10, 10)`, `r = 5`, arc `start = 0`, `sweep = pi` (CCW): the
     mid angle is `pi/2`, `e = (cos(pi/2), sin(pi/2)) = (0, 1)`, arc midpoint
     `(10, 15)`. With the center pinned with `FixedPoint` and the radius pinned
     with `Radius`, the solved POINT lands exactly on `(10, 15)`.
  2. Rotated/reversed sweep: `start = pi/2`, `sweep = -pi/2`: mid angle
     `pi/4`, `e = (cos 45°, sin 45°)`; the POINT lands at
     `center + r * e`.
  3. Free center/radius: the least-squares solution reaches residual ≈ 0 and
     satisfies `p = center + r * e` with the solved variables.
  4. A non-finite `e` returns `SolveError::InvalidMidpointArc`.

### Arc angle convention used by the application

`SemanticGeometry::Arc` stores `center: Point3`, `normal: Point3`,
`radius: f64`, `start: f64` and `sweep: f64` (the persisted arc angles are in
radians). The solver's 2D plane is model XY. The direction is computed as

```text
theta0 = start
delta  = sweep
angle  = theta0 + delta / 2
e      = (cos(angle), sin(angle))
```

This matches the existing arc tessellation convention
(`center + radius * (cos(t), sin(t))` for the XY/+Z plane, preserving the sign
of `sweep` for clockwise/reflected arcs) and the existing 2D constraint
mapping, which reads only `center.x/center.y` and `radius` from a CIRCLE/ARC
and keeps the plane normal opaque (`build_model` in
`cad-app/src/constraint/selection_lines.rs`).

**Plane/normal boundary:** like the existing `Tangent` and `PointOnCircle`
mapping for CIRCLE/ARC, this lane does **not** validate or transform by the
arc's `normal`. The stored center/radius are used in model XY and the angles
use the same world-XY convention as the arc tessellation for a `+Z` normal;
an arc in a tilted or `-Z` plane is therefore treated as the corresponding
2D support with the same limitation the other 2D constraints already have.
This is documented rather than silently changed for only one constraint.

### Application layer (`crates/cad-app/src/constraint`)

- `midpoint_symmetric.rs` (`apply_midpoint_constraint`):
  - `MIDPOINT` now accepts exactly one POINT and exactly one **LINE or ARC**,
    in either selection order. The persisted relation row is still normalized
    point-first `[point_id, curve_id]`, has no value, and is idempotent for
    the same pair (`relations.contains(&relation)`).
  - A CIRCLE target is refused (a circle has no midpoint); `LINE + ARC`,
    `ARC + ARC`, `two POINTs`, wrong counts and non-POINT/LINE/ARC rows are
    refused with `constraint.midpoint_entities`. The messages now say
    "MIDPOINT needs one POINT and one LINE or ARC" (the empty-selection
    message keeps `constraint.selection_required` and names the same rule).
  - For an ARC target, the new shared helper `arc_midpoint_direction` is run
    before staging the relation: it refuses a non-ARC, a non-finite/non-positive
    radius, a non-finite `start`/`sweep`, and a zero-sweep arc
    (`sweep.abs() <= 1e-12`) with `constraint.midpoint_entities`. A full-turn
    ARC still has a stored start/sweep, so its mid-sweep angle
    `start + sweep / 2` is defined; only CIRCLE and degenerate ARC rows are
    refused. The same checks repeat in `relation_constraints` for loaded rows.
  - The existing selection checks are unchanged: whole top-level model-space
    rows of this document only (`constraint.foreign_document`,
    `constraint.not_addressable`, `constraint.selection_changed`,
    `constraint.not_model_space`), and Viewer mode is refused before any write
    (`constraint.conflict` leaves both geometry and relations untouched).
- `selection_lines.rs` (`relation_constraints` MIDPOINT arm):
  - Finds the POINT slot and either the LINE slot or an ARC slot among the
    `radials` (an ARC is accepted only when its geometry is
    `SemanticGeometry::Arc`; a CIRCLE slot does not match, so a legacy/imported
    `[point, circle]` row is refused with `constraint.midpoint_entities`).
  - LINE form emits the existing `Constraint::Midpoint { point, a, b }`
    unchanged. ARC form computes `e = arc_midpoint_direction(arc)` from the
    radial's entity and emits
    `Constraint::MidpointArc { point: point.point, center: radial.center,
    radius: radial.radius, e }`.
  - `build_model` already gives every ARC a center point index and a radius
    index (`SelectedRadial`), and the solve write-back already writes both
    radial center and radius while preserving `start`/`sweep`; the POINT is
    written through the existing `point_entities` path. Thus one relation =
    one transaction/undo step, and a conflict returns before publishing either
    geometry or the relation set.
  - `loaded_constraint_residual`/`solve_imported_relations` use the same
    mapping, so reopening a saved midpoint-on-ARC row re-solves to residual ≈ 0.
- `constraint.rs`: re-exported `arc_midpoint_direction` and updated the module
  summary. `sketch_constraint.rs`: `Midpoint` documentation now describes
  `[point, curve]` with LINE or ARC and notes that a CIRCLE has no midpoint.

### `.ymodel` minor 95

- `crates/cad-domain/src/constraint.rs`: module and `ConstraintKind::Midpoint`
  docs now describe the ARC form (row `[point, curve]`, no value) and the
  minor-95 tier. No enum/validator change: arity 2, distinct ids and no value
  were already the rule; the snapshot predicate decides 87 vs 95.
- `crates/cad-domain/src/ymodel/mod.rs`: `FORMAT_MINOR` 94 → **95**, with the
  tier rationale (only `midpoint` rows naming an ARC raise the stamp; a
  LINE midpoint keeps 87).
- `crates/cad-db/src/snapshot/midpoint_arc_tier.rs` (new sibling module,
  registered in `snapshot/mod.rs` so existing files stay under the 1000-line
  gate): `DocumentSnapshot::has_midpoint_arc_constraint()`.
  - Predicate: any `tables/constraints.json` row with `kind == "midpoint"`
    whose `entities` array has an id matching an element shard whose
    `payload.geometry.class == "cad:Arc"`. Constraint rows store
    `EntityId.0`, the same value as `ElementSnapshot::id`; either row slot is
    caught because every listed id is matched. No shards or no ARC element
    means false, so a point-on-LINE midpoint keeps minor 87.
- `crates/cad-store-zip/src/minor/format_minor_plain.rs`:
  - `FORMAT_MINOR_MIDPOINT_ARC = 95`; chain assert
    `FORMAT_MINOR_TANGENT_ELLIPSE (94) + 1 == FORMAT_MINOR_MIDPOINT_ARC (95)`.
  - `document_minor` checks `has_midpoint_arc_constraint()` **first** → 95,
    then `has_tangent_ellipse_constraint()` → 94, symmetric-radials → 93,
    symmetric-lines → 92, pierce-ellipse → 91, tangent side → 90, pierce →
    89, fix → 88, midpoint/symmetric → 87, tangent → 86, and the existing
    lower chain.
- `crates/cad-store-zip/src/read/midpoint_arc_gate.rs` (new module so
  `read/max_entry_bytes.rs` stays under the 1000-line gate) called from
  `parse` right **before** the tangent-ellipse gate: a lower-minor archive
  (`minor < 95`) carrying a midpoint-on-ARC row is refused with
  `unsupported_minor`. Each gate remains independent so a lower-tier row never
  masks a higher one.
- `crates/cad-store-zip/src/minor.rs`: doc table row
  (`midpoint` on an ARC → 95), constant re-exported, and the top-tier unit test
  pins `FORMAT_MINOR_MIDPOINT_ARC == FORMAT_MINOR` and
  `FORMAT_MINOR_TANGENT_ELLIPSE == FORMAT_MINOR_MIDPOINT_ARC - 1`.
- Existing `FORMAT_MINOR` assertions synchronized 94 → 95 (tier-specific
  expected manifest values remain unchanged), including
  `cad-store-zip/tests/{pierce_ellipse_minor.rs, tangent_constraint_minor.rs,
  symmetric_lines_minor.rs, fix_constraint_minor.rs, tangent_side_minor.rs,
  constraint_more_minor.rs, tangent_ellipse_minor.rs, pierce_constraint_minor.rs,
  symmetric_radials_minor.rs}` and the archive description in
  `archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs`.
- New `crates/cad-store-zip/tests/midpoint_arc_minor.rs`:
  midpoint-on-ARC → minor 95 and round-trips; an ARC in either slot triggers
  95; midpoint-on-LINE stays 87; tangent-on-ELLIPSE stays 94; the lower
  symmetric/pierce/tangent/fix tiers keep their own minors; ordinary rows
  keep 33 and an ordinary document keeps 4; lower-minor archives carrying a
  midpoint-on-ARC row are refused with `unsupported_minor`; a minor-94 archive
  without the new row still opens.

### Connector (`crates/cad-connector-acadrust`)

- `constraints.rs`: the private import `Geometry` enum gains a distinct
  `Arc` variant; `geometry_dependency` now maps
  `AssocConstraintNodeData::Circle` → `Geometry::Circle` and
  `AssocConstraintNodeData::Arc` → `Geometry::Arc` instead of collapsing both
  into `Circle`. Existing radial constraints accept either through
  `Geometry::is_radial()` (RADIUS/DIAMETER, CONCENTRIC, TANGENT, SYMMETRIC,
  PIERCE, FIX), so ARC behavior for those is preserved.
  - `ACMIDPOINTCONSTRAINT` accepts one POINT plus one LINE **or one ARC**
    (a CIRCLE node stays unresolved/refused, matching the application rule)
    and normalizes to `[point, line-or-arc]`.
  - `fixed_values` accepts the new `(Geometry::Arc, EntityType::Arc)` pair
    (the old Circle-node-to-Arc-entity arm is kept for compatibility).
- `export/constraints/write_constraints.rs`: a POINT+ARC `midpoint` row is
  writable (`one_point_one_arc`, writes the existing
  `AssocConstraintNodeData::Arc` geometry node); POINT+CIRCLE remains a named
  `export.constraint.geometry_mismatch` drop.
- `tests_export_constraints.rs`: new test
  `midpoint_on_an_arc_round_trips_and_circle_is_dropped_by_name` — POINT+ARC
  `ACMIDPOINTCONSTRAINT` round-trips through both DXF and DWG, and POINT+CIRCLE
  is dropped by name. Existing POINT+LINE connector tests are unchanged.

### i18n / front-end hints

- `crates/cad-ui-core/i18n/{zh-CN,en}.json` (paired):
  - `draw.kind.geomconstraint.hint` now says
    "对一个 POINT 和一个 LINE 或 ARC 添加中点关系" /
    "MIDPOINT to one selected POINT and one LINE or ARC".
  - `ribbon.parametric.geometric.hint` now says
    "MIDPOINT（中点）需要选中一个 POINT 和一条 LINE 或 ARC" /
    "MIDPOINT needs one selected POINT and one LINE or ARC".
  - Both JSON catalogs still parse and have identical key sets (only values
    changed).
- `apps/desktop-ui/test/mechanical-copy-clean.test.ts`: new test
  `midpoint copy names a line or an arc` asserts all four new hint phrases.
  `ConstraintGlyphs` and the command token `MIDPOINT`/`MID` are unchanged.

## Scheduled controller verification (NOT RUN)

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r123-midpointarc

cargo test -p cad-constraint midpoint_arc_tests --locked
cargo test -p cad-domain constraint --locked
cargo test -p cad-db snapshot --locked

cargo test -p cad-store-zip --test midpoint_arc_minor --locked
cargo test -p cad-store-zip --test tangent_ellipse_minor --locked
cargo test -p cad-store-zip --test constraint_more_minor --locked
cargo test -p cad-store-zip --test pierce_ellipse_minor --locked
cargo test -p cad-store-zip --test tangent_constraint_minor --locked
cargo test -p cad-store-zip --test symmetric_lines_minor --locked
cargo test -p cad-store-zip --test symmetric_radials_minor --locked
cargo test -p cad-store-zip --test fix_constraint_minor --locked
cargo test -p cad-store-zip --test tangent_side_minor --locked
cargo test -p cad-store-zip --test pierce_constraint_minor --locked
cargo test -p cad-store-zip --test archive --locked

cargo test -p cad-app --test constraint_roundtrip --locked
cargo test -p cad-connector-acadrust --locked

(cd apps/desktop-ui && node --test test/mechanical-copy-clean.test.ts test/constraint-argument.test.ts)

cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
python3 scripts/check-architecture.py
```

All of the above are **NOT RUN** in this lane. The branch tip commit is recorded
by the main controller when integrating the lane.

## Explicit boundaries (NOT overclaimed)

- Only 2D XY-plane behavior is modeled; consistent with the existing
  CIRCLE/ARC constraints, the arc `normal` is not validated or transformed.
- A CIRCLE has no midpoint and is refused; an ARC midpoint uses the arc's own
  `start`/`sweep` (`start + sweep / 2`), and the sweep itself is not a solver
  variable or constrained.
- A full-turn ARC keeps its stored `start`/`sweep`; its mid-sweep angle is
  defined. A zero-sweep ARC, a non-finite start/sweep, or an invalid radius is
  refused with `constraint.midpoint_entities`.
- No new dependency, no Cargo patch, no changes to main repository
  `/home/zenglanmu/sources/rust/yacr`.
