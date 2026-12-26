# Round 124 — `GEOMCONSTRAINT PIERCE` on an ARC uses the arc segment
# (`.ymodel` minor 96)

Lane: `piercearc` (worktree `r124-piercearc`, branch
`solidworks/r124-piercearc`, base `a92878c6a`, which includes round 123).

This document is an honest **NOT RUN** record. Only source, tests and this
document were edited in this lane; no `cargo test`/`cargo build`/`cargo check`/
`npm test`/`npm run build`/`npx tsc`/screenshot command was executed here.
`rustfmt --edition 2021` was run on the edited Rust files only (no compiler,
linker or test was invoked). Every verification command below is for the main
controller to run.

## Behavior change

Before this round, `PIERCE` on a `POINT` and an `ARC` was mapped to
`Constraint::PointOnCircle` over the ARC's **supporting circle**; the stored
`sweep` was not clamped, so a point could be placed anywhere on the full
circle, outside the visible arc. From minor **96** the ARC target is the
**arc segment**:

- The `POINT` projects radially onto the arc while its angle lies inside the
  stored signed sweep.
- Outside the sweep the `POINT` clamps to the nearer arc endpoint.
- A `CIRCLE` target still uses its supporting circle; an `ELLIPSE` target
  still uses its supporting XY ellipse (ellipse `start`/`sweep` are not
  clamped); a `LINE` target still uses the infinite line.

Old documents: the constraint row shape is unchanged (`kind == "pierce"`,
`entities == [point, arc]`, no `value`, no `fixed`), but an old minor-89/95
archive carrying a pierce-on-ARC row is **refused** by the new read gate with
`unsupported_minor` rather than silently re-solved under the new arc-segment
semantics or dropping the relation. New writes of any document carrying a
pierce-on-ARC row are stamped minor 96. A snapshot whose rows are rebuilt via
`relations_from_table` / `relation_constraints` now maps the ARC row to
`PointOnArc` (arc-segment semantics), never `PointOnCircle`.

## Solver (`crates/cad-constraint`)

- `solve/constraint.rs`: new variant

  ```rust
  PointOnArc {
      point: usize,
      center: usize,
      radius: usize,
      start: f64,
      sweep: f64,
  }
  ```

  - `point`/`center` are point variable indices and `radius` is a radius
    variable index (the same conventions as `PointOnCircle`/`Tangent`);
    `start` and `sweep` are the ARC entity's stored constants in radians
    (signed sweep; model XY, sine-up: the arc point at angle `t` is
    `center + radius * (cos t, sin t)`). The arc angles are not solver
    variables; the write-back preserves them.
  - Residuals: **2 rows**, `p - q`, where `q` is the nearest point of the arc
    segment:
    - `v = p - c`, `dist = |v|`.
    - `dist <= 1e-12` (the point is at the center): the radial direction is
      undefined, so `q = c + r * dir(start + sweep / 2)` (the arc's mid-sweep
      direction).
    - Otherwise `phi = atan2(v.y, v.x)`. `wrap(x)` reduces an angle to
      `[0, 2*pi)`. For `sweep >= 0`, the angle is inside when
      `wrap(phi - start) <= sweep`; for `sweep < 0`, when
      `wrap(start - phi) <= |sweep|`. Both endpoints are included (equality
      with the sweep bound is inside); `sweep = 2*pi` contains every angle and
      behaves like `PointOnCircle`.
      - Inside: `q = c + r * (v / dist)` (radial projection; the residual is
        the radial vector `(dist - r) * (v / dist)`, so the tangential
        component is zero).
      - Outside: `E0 = c + r * dir(start)` and
        `E1 = c + r * dir(start + sweep)`; `q` is whichever endpoint is
        nearer to `p` (ties keep `E0`).
  - Degenerate radius: a zero radius makes the arc collapse to its center;
    every branch then yields `q = c` and the residual is `p - c` (no special
    case; non-positive final radii are still refused by the application write
    back, as before). Index errors use the existing
    `IndexOutOfRange`/`RadiusIndexOutOfRange`. A non-finite `start`, `sweep`
    or radius value returns the new `SolveError::InvalidArc`.
  - `lib.rs`: registered `pierce_arc_tests` and updated the crate-level
    supported-constraint summary (point-on-arc-segment piercing).
- New `crates/cad-constraint/src/pierce_arc_tests.rs` (7 tests):
  1. Pinned center `(0,0)`, radius 5, upper semicircle `start = 0`,
     `sweep = pi`; point `(8,4)` (angle ~26.6 degrees, inside) projects
     radially to `(8,4) * 5 / sqrt(80)`, radius 5, angle still in `[0, pi]`.
  2. Same pinned arc; point `(-8,-4)` (~206.6 degrees, outside) clamps to the
     nearer endpoint `(-5,0)` (5 units away; the other endpoint `(5,0)` is
     ~13.6 away), not the supporting-circle point `(-4.472,-2.236)`.
  3. Reverse signed sweep `start = pi`, `sweep = -pi` (clockwise from
     `(-5,0)` through `(0,5)` to `(5,0)`; with the sine-up angle convention
     this is the upper half, the mirror of the first case, and the true lower
     half is `start = pi, sweep = +pi`). `(-8,4)` projects radially inside;
     `(8,-4)` clamps to endpoint `(5,0)`.
  4. Full turn `sweep = 2*pi` (`start = 0.7`) with point `(0,-8)` matches
     `PointOnCircle` at `(0,-5)`.
  5. Point `(2,2)` inside the upper semicircle projects OUT radially to
     `(5/sqrt(2), 5/sqrt(2))`.
  6. Free center/radius: residual reaches 0 and `p` equals the nearest arc
     point recomputed from the solved center/radius/start/sweep.
  7. Non-finite `start`/`sweep` and a non-finite radius return
     `SolveError::InvalidArc`.

## Arc angle extraction (shared with round 123)

- `crates/cad-app/src/constraint/midpoint_symmetric.rs`: extracted
  `arc_start_sweep(entity, code) -> CadResult<(f64, f64)>`, the one shared
  reader for `SemanticGeometry::Arc { start, sweep, .. }`. It refuses a
  non-ARC row and a non-finite `start`/`sweep` with the caller's code and
  deliberately does not reject a zero sweep (PIERCE treats it as the single
  point at `start`; MIDPOINT checks zero sweep separately). The pre-existing
  `arc_midpoint_direction` now calls this helper, so both MIDPOINT (minor 95)
  and PIERCE (minor 96) use the same angle convention and there is no second
  angle extraction.
- `crates/cad-app/src/constraint.rs`: re-exports `arc_start_sweep`.

## Application layer (`crates/cad-app/src/constraint`)

- `pierce.rs`: documentation now says the ARC target is the arc segment
  (sweep clamped, minor 96). Selection rules, `constraint.pierce_entities`
  messages, point-first row normalization `[point_id, curve_id]`, no-value row
  and idempotent duplicate handling are unchanged.
- `selection_lines.rs` (`relation_constraints` PIERCE arm):
  - Resolves the POINT slot and then exactly one of: LINE slot, CIRCLE slot
    (radial with `SemanticGeometry::Circle`), ARC slot (radial with
    `SemanticGeometry::Arc`) or ELLIPSE slot.
  - LINE → existing `PointOnLine`; CIRCLE → existing `PointOnCircle`;
    ELLIPSE → existing `PointOnEllipse`; **ARC → new
    `Constraint::PointOnArc { point, center, radius, start, sweep }`** with
    `(start, sweep)` from `arc_start_sweep(arc, "constraint.pierce_entities")`.
    An ARC with non-finite angles is refused with `constraint.pierce_entities`
    before any relation is committed; a non-positive/non-finite radius is still
    refused earlier by `build_model` (`constraint.degenerate_radius`).
  - `build_model` already creates the ARC center point index and radius
    variable (`SelectedRadial`), and the solve write-back already writes the
    radial center/radius while preserving `start`/`sweep`; the POINT uses the
    existing `point_entities` path. So a free ARC may move/resize its center and
    radius; a FIXed ARC pins them and only the POINT moves. One relation is one
    transaction / one undo step; a conflict returns `constraint.conflict`
    before publishing geometry or the relation list.
  - `loaded_constraint_residual` and `solve_imported_relations` use the same
    mapping, so reopening a saved pierce-on-ARC row rebuilds `PointOnArc` and
    validates residual ≈ 0.
- `sketch_constraint.rs`: `SketchConstraint::Pierce` documentation now names
  the arc-segment semantics and minor 96.
- `ellipse_support.rs`: comment updated to say the ELLIPSE keeps its
  supporting curve while PIERCE on an ARC clamps the sweep (so the old
  "exactly like an arc's supporting circle" analogy is gone).
- Test synchronization:
  - `constraint_roundtrip_pierce.rs`: the old
    `pierce_point_onto_arc_uses_the_supporting_circle_and_keeps_the_span` test
    is renamed to `pierce_point_onto_arc_uses_the_arc_segment_and_keeps_the_span`;
    it now also checks the solved POINT angle lies inside the solved arc's
    signed sweep (the old supporting-circle assertion was weaker) and keeps
    the span-preservation assertion.
  - New `constraint_roundtrip/constraint_roundtrip_pierce_arc.rs` (registered in
    `constraint_roundtrip.rs`, 8 tests): in-sweep point solves on the segment
    and persists/reopens with residual 0; outside-sweep point on a FIXed arc
    lands exactly on the nearest endpoint `(-5,0)` (comments name the old
    supporting-circle point `(-4.472,-2.236)`); inside point on a FIXed arc
    lands on `(5/sqrt(2), 5/sqrt(2))`; full-turn arc behaves like the circle;
    idempotent repeat; undo restores point and arc; FIXed point below the
    segment + FIXed arc conflicts with `constraint.conflict` and zero writes;
    DELCONSTRAINT drops the relation, leaves geometry untouched and frees the
    point for a coordinate drive. Rejection-code tests for wrong PIERCE
    selections stay in `constraint_roundtrip_pierce.rs` (unchanged codes).

## `.ymodel` minor 96

- `crates/cad-db/src/snapshot/pierce_arc_tier.rs` (new sibling module,
  registered in `snapshot/mod.rs` so other files stay under the 1000-line
  gate): `DocumentSnapshot::has_pierce_arc_constraint()`.
  - Predicate: any `tables/constraints.json` row with `kind == "pierce"` whose
    `entities` array contains an id matching an element shard with
    `payload.geometry.class == "cad:Arc"`. Constraint rows store `EntityId.0`
    (same value as `ElementSnapshot::id`); either row slot is caught because
    every listed id is matched. No shards/no ARC means false.
- `crates/cad-store-zip/src/minor/format_minor_plain.rs`:
  - `FORMAT_MINOR_PIERCE_ARC = 96`; chain assert
    `FORMAT_MINOR_MIDPOINT_ARC (95) + 1 == FORMAT_MINOR_PIERCE_ARC (96)`.
  - `document_minor` checks `has_pierce_arc_constraint()` **first** → 96, then
    midpoint-arc → 95, tangent-ellipse → 94, symmetric-radials → 93,
    symmetric-lines → 92, pierce-ellipse → 91, tangent side → 90, pierce → 89,
    fix → 88, midpoint/symmetric → 87, tangent → 86, and the existing lower
    chain. A pierce row on LINE/CIRCLE keeps 89, on ELLIPSE keeps 91, and a
    line midpoint keeps 87.
- `crates/cad-store-zip/src/read/pierce_arc_gate.rs` (new module so
  `read/max_entry_bytes.rs` stays under the 1000-line gate) called from `parse`
  right before the midpoint-arc gate: a lower-minor archive
  (`minor < 96`) carrying a pierce-on-ARC row is refused with
  `unsupported_minor` (rather than re-solving the old supporting-circle
  semantics or dropping the point-on-arc relation). Each gate remains
  independent so a lower-tier row never masks a higher one.
- `crates/cad-store-zip/src/minor.rs`: doc table row (`pierce` on an ARC →
  96), constant re-exported, and the top-tier test pins
  `FORMAT_MINOR_PIERCE_ARC == FORMAT_MINOR` and
  `FORMAT_MINOR_MIDPOINT_ARC == FORMAT_MINOR_PIERCE_ARC - 1`.
- `crates/cad-domain/src/ymodel/mod.rs`: `FORMAT_MINOR` 95 → **96** with the
  tier rationale; `cad-domain/src/constraint.rs` module and
  `ConstraintKind::Pierce` docs describe the arc-segment semantics, the 96
  tier and the unchanged CIRCLE/ELLIPSE semantics. No validator/arity change:
  the row shape is identical.
- Existing `FORMAT_MINOR` assertions synchronized 95 → 96 (tier-specific
  expected manifest values stay unchanged) in
  `cad-store-zip/tests/{constraint_more_minor.rs, fix_constraint_minor.rs,
  midpoint_arc_minor.rs, pierce_constraint_minor.rs, pierce_ellipse_minor.rs,
  symmetric_lines_minor.rs, symmetric_radials_minor.rs,
  tangent_constraint_minor.rs, tangent_ellipse_minor.rs,
  tangent_side_minor.rs}` and the top-tier description in
  `archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs`.
  `midpoint_arc_minor.rs`'s own 95-tier expectations are unchanged (only its
  `FORMAT_MINOR` assertion moved to 96).
- New `crates/cad-store-zip/tests/pierce_arc_minor.rs` (8 tests):
  pierce-on-ARC → minor 96 and round-trips; ARC in either row slot triggers
  96; lower tiers keep their own minors (midpoint-arc 95, tangent-ellipse 94,
  symmetric-radials 93, symmetric-lines 92, pierce-ellipse 91, tangent side 90,
  pierce LINE/CIRCLE 89, fix 88, midpoint/symmetric 87, tangent 86); ordinary
  rows keep 33 and an ordinary document keeps 4; lower-minor archives (95, 94,
  91, 89) carrying a pierce-on-ARC row are refused with `unsupported_minor`; a
  minor-95 archive without pierce-on-ARC (midpoint-arc row) still opens; a
  minor-89 archive with pierce-on-LINE/CIRCLE rows still opens.

## Connector (`crates/cad-connector-acadrust`)

- Round 123 already introduced the distinct `Geometry::Arc` variant in the
  private import enum and mapped `AssocConstraintNodeData::Arc` →
  `Geometry::Arc`; the PIERCE import branch already accepts
  `Geometry::Line | Circle | Arc | Ellipse` as the one curve (normalized
  point-first) and `write_constraints.rs` already writes a real
  `AssocConstraintNodeData::Arc` / `ACCONSTRAINEDARC` geometry node for a
  `SemanticGeometry::Arc` entity (and `Geometry::Circle`/`ACCONSTRAINEDCIRCLE`
  for a CIRCLE). So the ARC target is already a real ARC node ↔ ARC entity,
  not folded into a circle. This round adds the explicit regression evidence.
- New `crates/cad-connector-acadrust/src/tests_export_constraints_pierce_arc.rs`
  (registered in connector `lib.rs`): POINT + ARC PIERCE row round-trips
  through **DXF text and DWG**; the DXF text carries an `ACCONSTRAINEDARC`
  node and no `ACCONSTRAINEDCIRCLE` node; the imported row is point-first and
  names an imported POINT plus an imported `SemanticGeometry::Arc` whose
  center/radius/start/sweep match the fixture. Existing connector PIERCE
  LINE/CIRCLE/ELLIPSE tests are unchanged.

## i18n / front end

No front-end or i18n edit was needed: `grep` found only the existing
`constraint.kind.pierce` / `mechanical.item.pierce` labels (穿透/Pierce) and
`draw.kind.geomconstraint.hint` / `ribbon.parametric.geometric.hint` already
say “一个 POINT 放到一条 LINE、CIRCLE、ARC 或 ELLIPSE 上” / “PIERCE puts one
selected POINT on one selected LINE, CIRCLE, ARC or ELLIPSE” without claiming
the supporting circle or full circle. The skill/syntax/command lists already
accept PIERCE on ARC. Therefore no paired i18n edit and no
`mechanical-copy-clean.test.ts` change was made.

## Scheduled controller verification (NOT RUN)

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r124-piercearc

cargo test -p cad-constraint pierce_arc_tests --locked
cargo test -p cad-domain constraint --locked
cargo test -p cad-db snapshot --locked

cargo test -p cad-store-zip --test pierce_arc_minor --locked
cargo test -p cad-store-zip --test midpoint_arc_minor --locked
cargo test -p cad-store-zip --test tangent_ellipse_minor --locked
cargo test -p cad-store-zip --test symmetric_radials_minor --locked
cargo test -p cad-store-zip --test symmetric_lines_minor --locked
cargo test -p cad-store-zip --test pierce_ellipse_minor --locked
cargo test -p cad-store-zip --test tangent_side_minor --locked
cargo test -p cad-store-zip --test pierce_constraint_minor --locked
cargo test -p cad-store-zip --test fix_constraint_minor --locked
cargo test -p cad-store-zip --test constraint_more_minor --locked
cargo test -p cad-store-zip --test tangent_constraint_minor --locked
cargo test -p cad-store-zip --test archive --locked

cargo test -p cad-app --test constraint_roundtrip --locked
cargo test -p cad-app --lib constraint --locked
cargo test -p cad-connector-acadrust --locked

cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
python3 scripts/check-architecture.py
```

All of the above are **NOT RUN** in this lane. The branch tip commit is
recorded by the main controller when integrating the lane.

## Explicit boundaries (NOT overclaimed)

- Only 2D XY-plane behavior is modeled; consistent with the existing
  CIRCLE/ARC constraints, the arc `normal` is not validated or transformed and
  a tilted ARC uses the same model-XY `center/radius/start/sweep` reading as
  the other 2D constraints.
- The arc `start`/`sweep` are constants, not solver variables; PIERCE can move
  an arc's center and radius (unless FIXed) but never changes its span.
- The arc-segment nearest-point rule is a piecewise function: it is smooth
  inside the sweep and at the radial projection, but the endpoint/inside branch
  switches at the sweep boundary (the residual is continuous there, not
  differentiable). The bounded LM solver is a local projection from the
  supplied geometry; no global-convergence claim is made.
- A CIRCLE keeps supporting-circle semantics; an ELLIPSE keeps supporting
  XY-ellipse semantics (sweep not clamped); only ARC clamps to the segment.
  MIDPOINT on an ARC still uses its mid-sweep point (`start + sweep / 2`) and
  its existing minor-95 rules.
- Undo restores geometry only; the relation list is session-only (existing
  behavior), and a conflict/refusal writes neither geometry, relation nor undo
  step. A reopened archive is validated by `loaded_constraint_residual`; the
  saved geometry is not rewritten on load.
