# Round 125 — `GEOMCONSTRAINT PIERCE` on an ELLIPSE uses the ellipse arc
# segment (`.ymodel` minor 97)

Lane: `pierceellipse` (worktree `r125-pierceellipse`, branch
`solidworks/r125-pierceellipse`, base `adfcb56b2`, which includes round 124).

This document is an honest **NOT RUN** record. Only source, tests and this
document were edited in this lane; no `cargo test` / `cargo build` /
`cargo check` / `npm test` / `npm run build` / `npx tsc` / screenshot command
was executed here. Every verification command below is for the main
controller to run.

## Behavior change

Before this round, `GEOMCONSTRAINT PIERCE` on a `POINT` and an `ELLIPSE` mapped
to `Constraint::PointOnEllipse` over the **supporting XY ellipse**; the stored
`start`/`sweep` were ignored, so a partial ellipse (`sweep < 2π`) behaved like
the full ellipse. Starting at `.ymodel` minor **97** the ELLIPSE target is the
**ellipse arc segment**:

- The `POINT` lands on the nearest point of the ellipse arc
  `E(theta) = center + major*cos(theta)*e1 + minor*sin(theta)*e2` for `theta`
  inside the closed interval between `start` and `start + sweep`.
- Outside that sweep the `POINT` clamps to the nearer ellipse arc endpoint.
- A full ellipse (`|sweep| = 2π`) covers the whole ellipse and keeps the old
  supporting-ellipse result.
- A `CIRCLE` target still uses its supporting circle; a `LINE` target still
  uses the infinite line; TANGENT on an ELLIPSE still uses the supporting
  ellipse (see boundaries).
- The ELLIPSE and its `start`/`sweep` remain solver constants: only the POINT
  variable moves, and the ellipse entity is never rewritten.

Old documents: the constraint row shape is unchanged (`kind == "pierce"`,
`entities == [point, ellipse]`, no `value`, no `fixed`). The new read gate
refuses a lower-minor archive (`minor < 97`) carrying a pierce-on-ELLIPSE row
with `unsupported_minor` rather than silently re-solving it under the old
supporting-ellipse semantics or dropping the relation. A row rebuilt in memory
by `relations_from_table` / `relation_constraints` (or a document re-written at
97) maps to `Constraint::PointOnEllipseArc`, i.e. arc-segment semantics; an old
minor-91/96 archive carrying such a row is refused by the new reader, not
silently upgraded. New writes of any document carrying a pierce-on-ELLIPSE row
are stamped minor 97.

## Solver (`crates/cad-constraint`)

- `solve/constraint.rs`: new variant

  ```rust
  PointOnEllipseArc {
      point: usize,
      center: [f64; 2],
      e1: [f64; 2],
      e2: [f64; 2],
      major: f64,
      minor: f64,
      start: f64,
      sweep: f64,
  }
  ```

  - The ellipse frame (`center`, orthonormal in-plane `e1`/`e2`, semi-axes
    `major`/`minor`, and the arc constants `start`/`sweep`) is fixed; only the
    POINT XY variable moves. `e1` is the `theta = 0` direction and `e2` is the
    `theta = pi/2` direction; the arc point is
    `E(theta) = center + major*cos(theta)*e1 + minor*sin(theta)*e2`.
  - Arc range: for `sweep >= 0` the closed interval is `[start, start+sweep]`;
    for `sweep < 0` the sign only orders the endpoints, so the same set is
    `[start+sweep, start]` (`lo = min(start, start+sweep)`,
    `hi = max(start, start+sweep)`). `|sweep| >= 2π - 1e-12` is a full turn and
    uses `[0, 2π]`. A zero or tiny sweep has `lo ≈ hi` and therefore reduces to
    its single endpoint.
  - Residuals: **2 rows**, `p - q` in model X and Y, where `q = E(theta*)` is
    the point of the arc segment nearest to `p`.
  - Local coordinates: `px = dot(p - center, e1)`,
    `py = dot(p - center, e2)`. The squared distance is
    `g(theta) = (px - major*cos(theta))^2 + (py - minor*sin(theta))^2`.
    Differentiating gives `g'(theta)/2 = major*px*sin(theta) -
    minor*py*cos(theta) - (major^2 - minor^2)*sin(theta)*cos(theta)`, so the
    stationary roots solve
    `f(theta) = (major^2 - minor^2)*sin(theta)*cos(theta) -
    major*px*sin(theta) + minor*py*cos(theta) = 0` (`f = -g'/2`).
  - Deterministic root scan: N = 32 equal subintervals of `[lo, hi]`; every
    subinterval where `f` changes sign is bisected 40 times; a sampled
    `|f| <= 1e-9` is treated as a root; the collected roots plus the two
    endpoints `E(lo)` and `E(hi)` are compared by squared distance to `p`
    (strictly smaller wins; ties keep the earlier candidate, roots in
    ascending angle order before endpoints, `lo` before `hi`), and the winner
    is `q`.
  - Point exactly at the center (`px = py = 0`, `major != minor`): the
    stationary roots are `theta = 0, pi/2, pi, 3*pi/2` in range; the nearest
    candidate is the smaller semi-axis vertex along `+e2` (for `major > minor`
    the root `theta = pi/2`, giving `center + minor*e2`).
  - Circular degenerate ellipse (`|major - minor| <= 1e-12*max(major, minor)`):
    falls back to the `PointOnArc` nearest-point rule in the `e1`/`e2` frame
    (radial projection inside the signed sweep, nearer endpoint outside; at the
    center the mid-sweep direction), matching the circle/arc behavior.
  - Validation: a non-finite center/e1/e2/semi-axis/start/sweep or a
    semi-axis `<= 1e-9` returns the existing `SolveError::InvalidEllipse`.
    Index errors use the existing `IndexOutOfRange`.
  - `lib.rs`: registered `pierce_ellipse_arc_tests` and updated the crate-level
    supported-constraint summary (point-on-ellipse-segment piercing).
- New `crates/cad-constraint/src/pierce_ellipse_arc_tests.rs` (9 tests):
  1. Full ellipse (`start = 0`, `sweep = ±2π` and `start = 0.7`, `sweep = 2π`),
     `a = 5`, `b = 3`: point `(10, 0)` lands at `(5, 0)`; point `(0, 10)`
     lands at `(0, 3)`.
  2. Full ellipse, point `(4, 5)`: residual ≈ 0, point on the ellipse equation
     `(x/5)^2 + (y/3)^2 = 1`, and distances to `E(theta ± delta)` are not
     smaller than the projection (local minimum).
  3. Quarter arc (`start = 0`, `sweep = π/2`, from `(5, 0)` to `(0, 3)`):
     point `(-4, 4)` clamps to `(0, 3)` (sqrt(17) away vs sqrt(97) from
     `(5, 0)`).
  4. Quarter arc: point `(2, 1)` lands on the ellipse with local angle in
     `[0, π/2]`, and perturbing `theta` does not reduce the distance.
  5. Reverse sweep (`start = π/2`, `sweep = -π/2`): the same quarter arc;
     `(-4, 4)` lands on `(0, 3)` and `(2, 1)` projects onto the arc.
  6. Zero / tiny sweep (`0`, `±1e-12`): every point lands on the endpoint
     `(5, 0)`.
  7. Point at the center: lands on the smaller semi-axis vertex (`(0, 3)` for
     `a = 5, b = 3`; `(3, 0)` for `a = 3, b = 5`).
  8. Circular ellipse (`a = b = 5`): full turn matches the supporting circle
     at `(0, -5)`; a point below the upper semicircle clamps to `(-5, 0)`.
  9. Non-finite center/e1/e2/start/sweep and zero/negative semi-axes return
     `SolveError::InvalidEllipse`.

## `e1` / `e2` and `start` / `sweep` convention

- Entity parameterization (read from
  `crates/cad-geometry/src/tessellate/tessellate_geometry.rs`): an ELLIPSE
  point at angle `t` is `center + major_axis*cos(t) + minor*sin(t)` with
  `minor = normalize(cross(normal, unit(major_axis))) * |major_axis| * ratio`.
  This is the same convention documented on `SemanticGeometry::Ellipse`
  (`minor axis = cross(normal, major_axis)`).
- `crates/cad-app/src/constraint/ellipse_support.rs`:
  - `e1 = major_axis.xy / a` (unit major direction in model XY).
  - `e2` is the in-plane `cross(normal, e1)` projected to XY:
    `(-e1.y, e1.x)` for a `+Z` normal and `(e1.y, -e1.x)` for a `-Z` normal.
    Previously `e2` was always `(-e1.y, e1.x)`; the sign now follows the
    normal's Z component because the minor axis is `cross(normal, major)`.
    For TANGENT and the old supporting-ellipse residual this sign does not
    change the quadratic form; for the ellipse arc segment it is required so
    `theta` increases in the entity's own parameter direction.
  - `start` and `sweep` are read from the entity and passed through unchanged.
    A non-finite `start`/`sweep` is refused by `ellipse_support_with_code`
    with the caller's code (`constraint.pierce_entities` for PIERCE,
    `constraint.tangent_entities` for TANGENT).
  - The existing XY-parallel checks are unchanged: normal parallel to ±Z,
    major axis in XY, `a/b > 1e-9`, `ratio > 0`, finite center.

## Application layer (`crates/cad-app/src/constraint`)

- `selection_lines.rs`: `SelectedEllipse` now carries `start` and `sweep`;
  PIERCE on a POINT + ELLIPSE maps to `Constraint::PointOnEllipseArc` with
  `center`, `e1`, `e2`, `major = a`, `minor = b`, `start`, `sweep`. Lines,
  circles and arcs keep their existing mappings (`PointOnLine`,
  `PointOnCircle`, `PointOnArc`). The ellipse adds no solver point/radius
  variables; only the POINT variable is moved and written back by the existing
  transaction path (`solve_relations`), one transaction / one undo step.
- `ellipse_support.rs` / `sketch_constraint.rs` / `pierce.rs`: comments and
  the `SelectedEllipse` fields updated to the arc-segment semantics; the
  selection-time refusal code is unchanged (`constraint.pierce_entities`),
  and the row stays normalized `[point, ellipse]` with no value.
- Conflict: a FIXed point off the ellipse arc plus PIERCE leaves the geometry
  and relation set untouched (`constraint.conflict`), because the ellipse is a
  constant. `DELCONSTRAINT` drops the relation and leaves the geometry.
- New `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_pierce_ellipse_arc.rs`
  (registered in `constraint_roundtrip.rs`; 11 tests):
  1. Quarter ellipse (`a = 5`, `b = 3`, center `(0, 0)`, `start = 0`,
     `sweep = π/2`): point `(-4, 4)` lands at `(0, 3)`; relation normalized
     `[point, ellipse]`; snapshot has the pierce-ellipse predicate; ellipse
     frame unchanged; one undo; reopen restores relation + zero residual;
     idempotent repeat; two undos restore the point; old supporting-ellipse
     semantics would have produced a second-quadrant point.
  2. Quarter ellipse: point `(2, 1)` moves onto the ellipse arc with angle in
     `[0, π/2]`, locally nearest; ellipse state unchanged.
  3. Reverse sweep (`start = π/2`, `sweep = -π/2`): outside point clamps to
     `(0, 3)`, inside point projects onto the arc.
  4. Tiny sweep (`1e-6`, since `CreateEllipse` refuses a zero sweep): the arc
     reduces to the endpoint `(5, 0)`.
  5. Full ellipse (`sweep = 2π`): `(10, 0) → (5, 0)`, `(0, 10) → (0, 3)`,
     off-axis point on the ellipse (old supporting-ellipse results kept).
  6. `normal = -Z` quarter ellipse: `e2 = cross(-Z, +X) = -Y`, arc runs from
     `(5, 0)` to `(0, -3)`; `(-4, 4)` lands at `(0, -3)` (a wrong `e2` sign
     would give `(0, 3)`); normal/frame unchanged.
  7. FIXed off-arc point + PIERCE conflict: `constraint.conflict`, zero writes,
     no undo step.
  8. Viewer mode: `PermissionDenied`, zero writes.
  9. Idempotent same pair in either selection order.
  10. Undo restores the point after PIERCE on the ellipse arc.
  11. `DELCONSTRAINT`: relation removed, geometry unchanged, no constraint
      table; then a coordinate drive moves the point off the ellipse.
- Existing `constraint_roundtrip_pierce_ellipse.rs`: the partial-ellipse test
  was renamed `pierce_point_onto_partial_ellipse_uses_the_ellipse_segment`
  and now asserts the half-ellipse (`sweep = π`, upper half) point `(0, -8)`
  clamps to the nearer endpoint `(10, 0)` (tie with `(-10, 0)`, `lo` wins;
  distance sqrt(164) vs 13 to `(0, 5)`), instead of the old
  supporting-ellipse result `(0, -5)`. The full-ellipse, rotated-ellipse,
  rejection, conflict, Viewer and DELCONSTRAINT tests are unchanged.
- `constraint_roundtrip.rs`: registered the new module and re-exported its
  test functions; the renamed old test is updated in the re-export list.

## `.ymodel` minor 97

- `crates/cad-domain/src/ymodel/mod.rs`: **`FORMAT_MINOR = 97`**; new doc
  paragraph for 97 (pierce on ELLIPSE uses the ellipse arc segment, start/sweep
  clamped; old minor-91 tier superseded; full ellipse equivalent). The 91/96
  paragraphs now describe the historical tiers.
- `crates/cad-store-zip/src/minor/format_minor_plain.rs`:
  `FORMAT_MINOR_PIERCE_ELLIPSE_SEGMENT = 97`; `FORMAT_MINOR_PIERCE_ELLIPSE =
  91` and `FORMAT_MINOR_PIERCE_ARC = 96` remain in the chain. The compile-time
  chain adds `96 + 1 == 97`. `document_minor` now checks
  `has_pierce_ellipse_constraint()` **first** → 97, then
  `has_pierce_arc_constraint()` → 96, midpoint-arc 95, tangent-ellipse 94, …
  (the old 91 branch was removed). `has_pierce_ellipse_constraint` is the
  existing `cad-db` snapshot predicate (`snapshot/pierce_ellipse_tier.rs`:
  any `pierce` row entity id whose shard element has `geometry.class ==
  "cad:Ellipse"`); no new predicate or `cad-db` change was needed.
- `crates/cad-store-zip/src/minor.rs`: doc table adds the minor-97 row and
  annotates 89/91/96; the top-tier unit test pins
  `FORMAT_MINOR_PIERCE_ELLIPSE_SEGMENT == cad_domain::ymodel::FORMAT_MINOR`
  and `FORMAT_MINOR_PIERCE_ARC == FORMAT_MINOR_PIERCE_ELLIPSE_SEGMENT - 1`;
  the re-export list adds the new constant.
- Read gate: new
  `crates/cad-store-zip/src/read/pierce_ellipse_segment_gate.rs`
  (`reject_pierce_ellipse_segment_below_minor`: `minor < 97 &&
  has_pierce_ellipse_constraint()` → `StoreError` with
  `markers::UNSUPPORTED_MINOR`). Registered as
  `mod pierce_ellipse_segment_gate;` in `read.rs`. In
  `read/max_entry_bytes.rs` the gate is called **before** the pierce-arc gate;
  the old inline minor-91 pierce-ellipse block and its
  `FORMAT_MINOR_PIERCE_ELLIPSE` import were removed (the file shrinks from 990
  to 978 lines, still ≤ 1000).
- New `crates/cad-store-zip/tests/pierce_ellipse_arc_minor.rs` (9 tests):
  partial-ellipse pierce row → 97 + round-trip (row shape unchanged, no value/
  fixed); ELLIPSE in either pierce slot → 97; full-ellipse pierce row → 97;
  lower tiers keep their own minors (pierce-arc 96, midpoint-arc 95,
  tangent-ellipse 94, symmetric-radials 93, symmetric-lines 92, tangent-side
  90, pierce line/circle 89, fix 88, symmetric points 87, tangent 86);
  ordinary constraint table 33; ordinary document 4; lower-minor archives
  91..96, 90, 89 carrying a pierce-on-ellipse row → `unsupported_minor`; a
  minor-96 archive without a pierce-ellipse row still opens; a minor-89
  archive with pierce line/circle still opens.
- Existing tests synced: `pierce_ellipse_minor.rs` (pierce-ellipse now 97,
  round-trip and lower-minor refusal range 89..96); `pierce_arc_minor.rs`
  (removed the ellipse row from the combined minor-96 test and the lower-tier
  list, since an ellipse row now gives 97; ellipse doc updated);
  `midpoint_arc_minor.rs`, `tangent_ellipse_minor.rs` (pierce-ellipse lower
  tier expectation 91 → 97); `symmetric_lines_minor.rs` and
  `symmetric_radials_minor.rs` (`a_pierce_ellipse_row_still_takes_minor_
  ninety_one` renamed to `_ninety_seven`, 91 → 97); all 10 constraint minor
  tests assert `FORMAT_MINOR == 97`;
  `archive_two_writes_of_one_snapshot_are_byte_identical.rs` top-tier
  assertion 96 → 97 plus the tier explanation.

## Connector (`crates/cad-connector-acadrust`)

- Already preserved before this round: ELLIPSE entity import reads
  `start = e.start_parameter` and
  `sweep = normalize_sweep(e.end_parameter - e.start_parameter)`; entity
  export writes `start_parameter = start`, `end_parameter = start + sweep`.
  The constraint node (`AssocConstraintNodeData::Ellipse` /
  `ACCONSTRAINEDELLIPSE`) carries center, major axis and axis ratio only;
  start/sweep live on the ELLIPSE entity. The PIERCE mapping already accepts
  `Geometry::Ellipse` in either order and normalizes point-first. Therefore no
  connector source change was needed.
- New `crates/cad-connector-acadrust/src/tests_export_constraints_pierce_ellipse_arc.rs`
  (registered in `lib.rs`): a quarter ELLIPSE (`center (0,0)`, `a = 5`,
  `ratio = 0.6`, `start = 0`, `sweep = π/2`) + POINT 6 + PIERCE row exports to
  DXF and DWG, the DXF text contains `ACCONSTRAINEDELLIPSE`, no
  `export.constraint.geometry_mismatch` note is emitted, the imported row is
  `Pierce` normalized point-first, and the imported ELLIPSE keeps center,
  normal `+Z`, major axis, ratio and `start = 0`, `sweep = π/2`.
- Existing connector ellipse/pierce tests are unchanged.

## i18n

`grep` of both catalogs found the PIERCE hints (`draw.kind.geomconstraint.hint`
and `ribbon.parametric.geometric.hint`) only say "LINE、CIRCLE、ARC 或 ELLIPSE"
/ "LINE, CIRCLE, ARC or ELLIPSE"; neither mentions a supporting ellipse or a
full ellipse. No i18n string or `mechanical-copy-clean.test.ts` change was
needed.

## Tests summary

- Solver: `pierce_ellipse_arc_tests.rs` 9 tests (new).
- Application: `constraint_roundtrip_pierce_ellipse_arc.rs` 11 tests (new);
  `constraint_roundtrip_pierce_ellipse.rs` partial-ellipse test updated.
- Store: `pierce_ellipse_arc_minor.rs` 9 tests (new); 12 existing minor/
  archive tests synchronized (minor 97 and ellipse tier expectations).
- Connector: `tests_export_constraints_pierce_ellipse_arc.rs` 1 test (new).

## Boundaries

- Only XY-parallel ellipses are accepted (existing `ellipse_support` rules:
  normal parallel to ±Z, major axis in XY, finite positive semi-axes,
  `ratio > 0`, finite `start`/`sweep`); a tilted or degenerate ellipse is
  still refused with `constraint.pierce_entities` before any relation is
  staged. `normal = ±Z` orientation is honored through
  `e2 = cross(normal, e1)`.
- The ellipse and its `start`/`sweep` are constants; PIERCE never moves,
  rotates or changes the ellipse. Only the POINT's XY moves (POINT `z` is
  ignored by the existing 2D model).
- Root finding is a deterministic scan (N = 32, bisection 40, sample
  `|f| <= 1e-9`) over the arc range plus endpoints; this is a local
  projection of the nearest arc point, not a global theorem for pathological
  clustered stationary roots near the evolute.
- A full ellipse (`|sweep| = 2π`) is equivalent to the old supporting-ellipse
  semantics; a partial ellipse now clamps to its arc segment. Old minor
  91..96 archives carrying a pierce-on-ellipse row are refused by the new
  read gate (the new reader does not silently re-solve them from an old
  minor); re-saving any document with a pierce-on-ellipse row stamps 97.
- TANGENT on an ELLIPSE still uses the supporting ellipse (sweep not clamped);
  its `e1`/`e2` frame now follows the normal sign, which leaves the
  tangency half-width unchanged (squares of the dot products).
- Connector: the constraint node does not store ellipse start/sweep; they are
  preserved on the ELLIPSE entity through the existing DXF/DWG mapping. The
  existing import normalizes the sweep into `(0, 2π]`, so a negative-sweep
  ellipse authored through the connector is re-expressed as its positive-sweep
  equivalent interval (the connector test uses a positive quarter sweep); the
  application-level tests cover negative sweeps directly.

## Main-controller verification commands (NOT RUN)

All commands below are **NOT RUN** in this lane; only source, tests and this
document were edited.

```bash
cargo check -p cad-constraint -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-connector-acadrust --all-targets --locked
cargo test -p cad-constraint --lib pierce_ellipse_arc_tests --locked
cargo test -p cad-constraint --lib pierce_ellipse_tests --locked
cargo test -p cad-store-zip --test pierce_ellipse_arc_minor --locked
cargo test -p cad-store-zip --test pierce_ellipse_minor --locked
cargo test -p cad-store-zip --test pierce_arc_minor --locked
cargo test -p cad-store-zip --test midpoint_arc_minor --locked
cargo test -p cad-store-zip --test tangent_ellipse_minor --locked
cargo test -p cad-store-zip --test symmetric_lines_minor --locked
cargo test -p cad-store-zip --test symmetric_radials_minor --locked
cargo test -p cad-store-zip --test archive --locked
cargo test -p cad-store-zip --lib --locked
cargo test -p cad-app --test constraint_roundtrip pierce --locked
cargo test -p cad-connector-acadrust --lib partial_ellipse --locked
cargo test -p cad-domain --lib constraint --locked
cargo fmt --all -- --check
cargo clippy -p cad-constraint -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-connector-acadrust --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
```

All of the above are **NOT RUN** here.
