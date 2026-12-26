# Round 119 — `GEOMCONSTRAINT PIERCE` on an ELLIPSE (`.ymodel` minor 91)

Lane: `pierceellipse` (worktree `r119-pierceellipse`, branch
`solidworks/r119-pierceellipse`, base main `88ea9560d`).

This document is an honest **NOT RUN** record. Only source, tests and this
document were edited in this lane; every verification command below is for the
main controller to run. No `cargo test`/`cargo build`/`cargo check`/`npm test`/
`npm run build`/`npx tsc`/screenshot command was executed here.

## What changed

### Solver (`crates/cad-constraint`)

New primitive in `solve/constraint.rs`:

- `Constraint::PointOnEllipse { point, center, e1, e2, a, b }` — one residual
  `((p - c) · e1 / a)^2 + ((p - c) · e2 / b)^2 - 1` over the current POINT
  variable. The ellipse is an **entity constant**, not a solver variable:
  `center`, `e1`/`e2` (unit major/in-plane-perpendicular directions) and the
  semi-axes `a`/`b` are copied into the constraint, so PIERCE never adds point
  or radius variables for the ELLIPSE and never writes it back.
- Guard in `residuals`: `a`/`b` must be finite and `> 1e-9`, `e1`/`e2` must be
  finite, otherwise `SolveError::InvalidEllipse` (new variant). The
  application layer refuses a degenerate or tilted ellipse first by name (see
  below), so this guard only protects direct solver callers.
- `crates/cad-constraint/src/pierce_ellipse_tests.rs` (new, registered in
  `lib.rs`):
  - axis-aligned `a=10, b=5`, point `(14, 0)` → solved point at `(10, 0)`,
    residual `≈ 0`;
  - point `(0, 8)` → `(0, 5)`, residual `≈ 0`;
  - off-axis point `(9, 4)` → on the ellipse (`(x/a)^2 + (y/b)^2 ≈ 1`), point
    moved, in the first-quadrant box;
  - rotated major axis 45° (`a=8, b=4`, start `12·e1`) → on the support
    ellipse (`(u/a)^2 + (v/b)^2 ≈ 1`), lands on the major vertex;
  - degenerate/non-finite `a`, `b`, `e1` → `SolveError::InvalidEllipse`;
  - pinned point off the ellipse + `PointOnEllipse` → `Conflict`/
    `NotConverged` with residual `> 1e-6`.
- The LM loop and finite-difference Jacobian are unchanged; with one POINT
  variable and one residual the single point entity is `UnderConstrained`
  (rank 1 of 2 variables), which the application accepts like the other
  pierce primitives.

### Application layer (`crates/cad-app/src/constraint`)

- `SketchConstraint::Pierce` (token `PIERCE`, no value, arity 2) is unchanged in
  the row vocabulary; ELLIPSE is added as a supported curve target.
- New `ellipse_support.rs` (`ellipse_support`): reads
  `SemanticGeometry::Ellipse { center, normal, major_axis, ratio, .. }` and
  returns the solver constants plus a copy of the entity:
  - plane contract: `normal` is finite, non-zero and parallel to ±Z
    (`|normal.x|`, `|normal.y| ≤ 1e-9 · |normal|`), `major_axis.z` is
    negligible (`≤ 1e-9 · a`) — i.e. an **XY-parallel plane**;
  - `a = |major_axis|`, `b = a · ratio`; both must be finite and `> 1e-9`;
    `ratio` must be finite and `> 0` (a `ratio > 1` remains representable, the
    longer axis is simply not normalized to `a`, mirroring the existing
    measure/grip contract);
  - `e1 = (major_axis.x / a, major_axis.y / a)`, `e2 = (-e1.y, e1.x)`
    (perpendicular in XY, sign is immaterial for the squared residual);
  - `center` is the model XY center; `start`/`sweep` are ignored (support
    ellipse, not clamped — same contract as an ARC's supporting circle);
  - any violation → `constraint.pierce_entities` with the message
    `entity <id> needs a finite ELLIPSE in an XY-parallel plane with positive
    semi-axes (...)`.
- `pierce.rs`:
  - selection now accepts `SemanticGeometry::Ellipse`; an ELLIPSE row is run
    through `ellipse_support` at selection time, so a tilted/degenerate ellipse
    is refused before any relation is staged;
  - row normalization is still `[point, curve]` regardless of selection order;
    repeating the same pair is idempotent (`contains` check);
  - every message was updated from
    `one POINT and one LINE, CIRCLE or ARC` to
    `one POINT and one LINE, CIRCLE, ARC or ELLIPSE` (codes unchanged:
    `constraint.selection_required`, `constraint.pierce_entities`,
    `constraint.foreign_document`, `constraint.not_addressable`,
    `constraint.not_model_space`, `constraint.selection_changed`);
  - other validation (foreign document, block member/sub-element, non-model
    space, missing entity) is unchanged.
- `SolveModel` gained `ellipses: Vec<SelectedEllipse>` (`sketch_constraint.rs`);
  `build_model` (`selection_lines.rs`) fills it for `SemanticGeometry::Ellipse`
  and validates through `ellipse_support` (loaded/imported rows therefore hit
  the same XY-parallel/degenerate refusal). An ELLIPSE contributes no point or
  radius slots; the other entities' slots are unchanged.
- `relation_constraints` PIERCE arm:
  - POINT + LINE → `Constraint::PointOnLine` (unchanged);
  - POINT + CIRCLE/ARC → `Constraint::PointOnCircle` (unchanged);
  - POINT + ELLIPSE → `Constraint::PointOnEllipse { point, center, e1, e2, a, b }`;
  - any other combination → `constraint.pierce_entities` with the ELLIPSE
    wording. Type lookup is order-insensitive like the existing arm.
- Write-back: `solve_relations` / `solve_imported_relations` already rewrite the
  POINT entity and the line/radial rows; the ELLIPSE is absent from those loops
  by construction and is never rewritten. `loaded_constraint_residual` solves
  the loaded graph through the same model/mapping, so a saved point-on-ellipse
  row is re-solved at load and conflicts are named (`constraint.conflict_on_load`
  in the existing mapping).
- One transaction / one undo step, `constraint.conflict` zero writes, and
  `DELCONSTRAINT` removal all reuse the existing pierce path.

### `.ymodel` minor 91

- `crates/cad-domain/src/ymodel/mod.rs`: `FORMAT_MINOR` 90 → **91**, with the
  tier rationale (`pierce` on an ELLIPSE takes 91; a `pierce` row on
  LINE/CIRCLE/ARC keeps 89).
- `crates/cad-db/src/snapshot/pierce_ellipse_tier.rs` (new sibling module,
  registered in `snapshot/mod.rs` so `bytes_equal.rs` stays under the 1000-line
  gate): `DocumentSnapshot::has_pierce_ellipse_constraint()`.
  - Predicate: any constraint row with `kind == "pierce"` naming an entity id
    whose element shard `id` (`EntityId.0`, the same value as the constraint
    row's `entities[i]`) has `payload.geometry.class == "cad:Ellipse"`. The
    writer normalizes `[point, curve]`, so in practice this is the ELLIPSE
    curve; scanning every named id also catches a hand-authored row in the
    other order. No ELLIPSE element / no element shards → false, so an
    ordinary document keeps its lower tier.
- `crates/cad-store-zip/src/minor/format_minor_plain.rs`:
  - `FORMAT_MINOR_PIERCE_ELLIPSE = 91`, chain assert
    `TANGENT_SIDE (90) + 1 == PIERCE_ELLIPSE (91)`;
  - `document_minor` checks `has_pierce_ellipse_constraint()` **first** → 91,
    then tangent side → 90, pierce → 89, fix → 88, midpoint/symmetric → 87,
    tangent → 86, … (unchanged below).
- `crates/cad-store-zip/src/read/max_entry_bytes.rs`: a lower-minor archive
  (`minor < 91`) that carries a pierce-on-ellipse row is refused with
  `unsupported_minor` before the tangent-side/pierce/fix gates; a minor-90
  archive with a pierce-on-line/circle row still opens.
- `crates/cad-store-zip/src/minor.rs`: doc table row added
  (`pierce` on an ELLIPSE → 91), top-tier unit test now pins
  `PIERCE_ELLIPSE == FORMAT_MINOR`, `TANGENT_SIDE == PIERCE_ELLIPSE − 1`, and the
  constant is re-exported.
- Existing FORMAT_MINOR assertions synchronized 90 → 91:
  `cad-store-zip/tests/{tangent_constraint_minor.rs, fix_constraint_minor.rs,
  tangent_side_minor.rs, constraint_more_minor.rs, pierce_constraint_minor.rs}`
  and
  `cad-store-zip/tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs`
  (assertion + changelog sentence). Per-tier expectations (pierce 89,
  tangent side 90, fix 88, midpoint/symmetric 87, tangent 86, ordinary rows 33,
  plain 4) are unchanged.
- New `crates/cad-store-zip/tests/pierce_ellipse_minor.rs`: pierce-on-ellipse →
  minor 91 (round-trip + rewrite keeps 91); pierce on LINE/CIRCLE → 89;
  tangent side → 90; fix → 88; midpoint+symmetric → 87; tangent → 86;
  ordinary constraint table → 33; ordinary document (with an ELLIPSE entity,
  no constraint rows) → 4; minor 90 and 89 archives carrying a
  pierce-on-ellipse row → `unsupported_minor`; a minor-90 archive without one
  still opens.

### Connector (`crates/cad-connector-acadrust`)

acadrust 0.6.9 models `AssocConstraintNodeData::Ellipse { geometry_dependency,
geometry_node_id, center, major_axis, axis_ratio }` (and `BoundedEllipse`) and
reads/writes the `ACCONSTRAINEDELLIPSE` / `ACCONSTRAINEDBOUNDEDELLIPSE` DXF/DWG
nodes; both upstream readers and writers handle the ellipse variant. Therefore
the mapping is **real**, not a drop:

- Import (`constraints.rs`): new `Geometry::Ellipse` variant;
  `geometry_dependency` maps `AssocConstraintNodeData::Ellipse` and
  `BoundedEllipse` to it; the `ACPOINTCURVECONSTRAINT` → `ConstraintKind::Pierce`
  arm accepts one `Point` node plus one `Line` / `Circle` (ARC as its
  supporting circle) / `Ellipse` node and normalizes `[point, curve]`. Any other
  shape stays `unresolved`, as before.
- Export (`export/constraints/write_constraints.rs`): `one_point_one_ellipse`
  is now an accepted PIERCE shape (`one_point_one_line || one_point_one_radial
  || one_point_one_ellipse`); `geometry_node` writes
  `AssocConstraintNodeData::Ellipse { center, major_axis: full major_axis,
  axis_ratio: ratio }` with class `ACCONSTRAINEDELLIPSE`. Shape mismatches
  still drop by name with `export.constraint.geometry_mismatch`.
- Tests (`tests_export_constraints.rs`): the shared fixture database gained an
  ELLIPSE (id 8) and a `pierce` row `[6, 8]`, so the existing DXF and DWG
  round-trip tests now cover the ellipse node in both directions; plus
  `pierce_on_an_ellipse_round_trips_as_a_point_curve_constraint` (focused
  DXF round trip, propagated through the real acadrust writer/reader) and
  `a_pierce_between_two_point_entities_is_dropped_by_name`
  (`export.constraint.geometry_mismatch`, report not `Complete`).

### i18n / frontend

No syntax token, command payload, glyph, panel or UI component changed
(`GEOMCONSTRAINT PIERCE` and `ConstraintGlyphs` are untouched).

- `crates/cad-ui-core/i18n/{zh-CN,en}.json`:
  `draw.kind.geomconstraint.hint` and `ribbon.parametric.geometric.hint` now
  list ELLIPSE among PIERCE's curves:
  - zh: `…一个 POINT 放到一条 LINE、CIRCLE、ARC 或 ELLIPSE 上` and
    `需要选中一个 POINT 和一条 LINE、CIRCLE、ARC 或 ELLIPSE`;
  - en: `PIERCE puts one selected POINT on one selected LINE, CIRCLE, ARC or
    ELLIPSE` and `PIERCE needs one selected POINT and one LINE, CIRCLE, ARC or
    ELLIPSE`.
- `apps/desktop-ui/test/mechanical-copy-clean.test.ts`: the existing PIERCE
  hint assertions now also require `LINE、CIRCLE、ARC 或 ELLIPSE` (zh) and
  `LINE, CIRCLE, ARC or ELLIPSE` (en) in both keys. No other frontend test
  pinned the curve list (`ribbon-parametric-panels.test.ts` only matches
  `PIERCE`).

## Tests added / updated (all **NOT RUN**)

- `crates/cad-constraint/src/pierce_ellipse_tests.rs` (new, 6 tests).
- `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_pierce_ellipse.rs`
  (new, registered in `crates/cad-app/tests/constraint_roundtrip.rs`):
  - `pierce_point_onto_ellipse_solves_writes_back_and_persists` — CURVE-first
    selection normalizes `[point, ellipse]`; `constraint.applied` reports
    `solved 1 point(s)`; point solved to `(10, 0)`, residual `≈ 0`; ellipse
    frame unchanged; one undo step; repeat idempotent (1 relation); row
    `kind: "pierce"`, `entities: [point, ellipse]`, no `value`, no `fixed`;
    snapshot predicate true; reopen keeps relation, residual `≈ 0` and ellipse
    geometry; two undos restore `(14, 0)`.
  - `pierce_point_onto_partial_ellipse_uses_the_supporting_ellipse` — half
    ellipse (`sweep = π`, upper) with point `(0, -8)` solves to `(0, -5)` on the
    lower support ellipse and leaves `start`/`sweep` untouched.
  - `pierce_point_onto_rotated_ellipse_keeps_the_axis_direction` — major axis
    at 45°, `a=8, b=4`, point `12·e1` → major vertex `8·e1`, rotated residual
    `≈ 0`, ellipse frame unchanged.
  - `pierce_ellipse_refuses_wrong_selections_and_tilted_plane_by_name` —
    POINT+POINT, ELLIPSE+ELLIPSE → `constraint.pierce_entities`; POINT+ELLIPSE
    with `normal = +X` (vertical plane) → `constraint.pierce_entities` with
    `XY-parallel`; foreign document → `constraint.foreign_document`;
    sub-element → `constraint.not_addressable`; every refusal leaves no
    relation/undo step and no geometry change.
  - `fixed_off_ellipse_point_conflicts_with_pierce_without_writing` — FIX on
    the point at `(14, 0)` plus PIERCE → `constraint.conflict`, relation list /
    point / ellipse / undo depth unchanged.
  - `pierce_ellipse_is_refused_in_viewer_mode_without_writing` —
    `PermissionDenied`, zero writes.
  - `delconstraint_drops_pierce_ellipse_and_frees_the_point` — DELCONSTRAINT
    empties the relation set, no constraint table in the snapshot, geometry
    unchanged, no undo step; a later `DIMCONSTRAINT COORDYPOINT 7` moves the
    point off the ellipse.
- `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_pierce.rs`:
  the wrong-selection table now uses ELLIPSE+ELLIPSE (POINT+ELLIPSE is no
  longer a refusal).
- `crates/cad-store-zip/tests/pierce_ellipse_minor.rs` (new, 10 tests, see
  above) and the five FORMAT_MINOR assertion updates plus the archive test.
- `crates/cad-connector-acadrust/src/tests_export_constraints.rs`: shared
  rows fixture now includes pierce-on-ellipse; two focused tests added.
- `apps/desktop-ui/test/mechanical-copy-clean.test.ts`: hint assertions synced.

## Boundaries (documented, not approximated)

- **XY-parallel ellipse only**: an ELLIPSE whose `normal` is not parallel to ±Z
  (including the model's representable rotation-about-major-axis frames) is
  refused with `constraint.pierce_entities`; PIERCE's solver variable is the
  POINT's model XY, so no 3D support-ellipse projection is attempted.
- **Partial ellipse = supporting ellipse**: `start`/`sweep` are not clamped;
  a point can land anywhere on the full support ellipse, exactly like an ARC's
  supporting circle. The ellipse geometry is never modified.
- **POINT z is ignored**: the solver reads/writes POINT X/Y (writing keeps the
  entity's existing Z), same as the existing LINE/CIRCLE/ARC pierce paths.
- **Degenerate/tilted refusal at selection and load**: `ellipse_support` checks
  finiteness, `a/b > 1e-9`, `ratio > 0` and the XY-parallel plane in both
  `selection_pierce_entities` and `build_model`; a loaded/imported relation
  with such an ELLIPSE is refused when the graph is rebuilt.
- **Connector mapping is DXF/DWG node-level only**: PIERCE on a tilted ELLIPSE
  may be exported/imported at the node level (the connector does not re-check
  the ellipse plane); solving/applying the imported graph through `cad-app`
  then refuses it with `constraint.pierce_entities`. The shared fixture's
  ELLIPSE is XY-parallel.
- **No new `SolveError` mapping code**: `InvalidEllipse` is only reachable by a
  direct solver caller; the application refuses before building the constraint
  and keeps its existing `constraint.solve_invalid` mapping for other solver
  errors.
- Minor 91 is chosen by the ELLIPSE **geometry** of the entity named by a
  `pierce` row; an archive whose constraint row names an id that has no
  matching ELLIPSE element in the shards (stale row) stays at the lower tier
  and remains the existing load-time orphan refusal concern.

## Commands for the main controller to run (all NOT RUN here)

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r119-pierceellipse
cargo test -p cad-constraint pierce_ellipse --locked
cargo test -p cad-constraint --locked
cargo test -p cad-store-zip --test pierce_ellipse_minor --locked
cargo test -p cad-store-zip --test pierce_constraint_minor --test tangent_side_minor \
  --test fix_constraint_minor --test tangent_constraint_minor --test constraint_more_minor --locked
cargo test -p cad-store-zip --test archive --locked
cargo test -p cad-domain --locked
cargo test -p cad-app --test constraint_roundtrip --locked
cargo test -p cad-connector-acadrust --locked
(cd apps/desktop-ui && node --test test/mechanical-copy-clean.test.ts test/ribbon-parametric-panels.test.ts test/constraint-argument.test.ts)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
cargo fmt --all -- --check
```

All of the above are **NOT RUN** in this lane.
