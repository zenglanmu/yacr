# Round 121 — `GEOMCONSTRAINT SYMMETRIC` over two CIRCLE/ARC entities about an axis LINE (`.ymodel` minor 93)

Lane: `symmetricarcs` (worktree `r121-symmetricarcs`, branch
`solidworks/r121-symmetricarcs`, base main `5424af276`).

This document is an honest **NOT RUN** record. Only source, tests and this
document were edited in this lane; every verification command below is for the
main controller to run. No `cargo test`/`cargo build`/`cargo check`/`npm test`/
`npm run build`/`npx tsc`/screenshot command was executed here. (`rustfmt` was
run on the edited Rust files only; no compiler or test was invoked.)

## What changed

### Solver (`crates/cad-constraint`)

- `solve/constraint.rs`: new variant
  `Constraint::SymmetricRadials { c1, c2, r1, r2, a, b }`.
  - `c1`/`c2` are the two center point indices, `r1`/`r2` the two radius
    variable indices, `a`/`b` the axis endpoint point indices.
  - With `u = (b - a) / |b - a|` and `m = (c1 + c2) / 2`, the three residuals
    are exactly:

    ```text
    cross(u, m - a)  = u.x * (m.y - a.y) - u.y * (m.x - a.x)
    dot(u, c2 - c1)  = u.x * (c2.x - c1.x) + u.y * (c2.y - c1.y)
    r1 - r2
    ```

    Both zero geometric residuals mean the midpoint lies on the axis and the
    center-to-center segment is perpendicular to it (a reflection); the third
    drives the radii equal.
  - The axis unit direction reuses `direction(state, a, b)`, so a zero-length
    axis is `SolveError::Degenerate { a, b }` exactly like
    `SymmetricAboutLine`.
  - Missing center points return `SolveError::IndexOutOfRange { index, points }`
    through the shared `point` helper; missing radius variables return
    `SolveError::RadiusIndexOutOfRange { index, radii }` through
    `radius_value`. No new error enum was added.
  - The Jacobian stays the shared finite-difference path; no analytic
    Jacobian arm is needed. `radii` participate like every other radius
    variable, so the solve may move centers, the axis endpoints and both radii
    unless pinned.
- `lib.rs`: registered `symmetric_radials_tests` and updated the crate-level
  supported-relations list.
- New `symmetric_radials_tests.rs`:
  1. two free circles about the vertical axis `x = 5` (centers `(2,3)` radius
     `2` and `(12,6)` radius `4`, axis endpoints pinned at `(5,0)`/`(5,10)` so
     the vertical-axis coordinates are determinate): residual ≈ 0, solved
     `(c1.x + c2.x) / 2 = 5`, `c1.y = c2.y`, `r1 = r2`, and the projection
     writes a changed center/radius back;
  2. fixed `c1` + fixed axis + `Radius(0) = 2`: second center lands exactly on
     the mirror point `(8,3)` and `r2 = 2`;
  3. horizontal axis `y = 5` (endpoints pinned) with the radius indices
     deliberately crossed (`r1` index 1, `r2` index 0): centers share X with Y
     midpoint 5 and the two radii match, proving the primitive reads
     `r1`/`r2` as supplied;
  4. degenerate axis → `Degenerate { a: 2, b: 3 }`, missing second radius →
     `RadiusIndexOutOfRange { index: 1, radii: 1 }`, missing center →
     `IndexOutOfRange { index: 9, points: 4 }`.

### Application layer (`crates/cad-app/src/constraint`)

- `midpoint_symmetric.rs` (`apply_symmetric_constraint`):
  - `SYMMETRIC` now accepts a third form: exactly two CIRCLE/ARC entities and
    one LINE. Selection order is semantic for this form: the **first two**
    selected entities must be the CIRCLE/ARC rows (any mix of CIRCLE+CIRCLE,
    CIRCLE+ARC, ARC+ARC) and the **third** must be the axis LINE; any other
    order or mix stays `constraint.symmetric_entities`. The persisted row is
    `[radial1_id, radial2_id, axis_id]` in that selection order, so the axis is
    still last.
  - The existing two-POINTs + LINE and three-LINEs forms keep their previous
    normalization and behavior (`[point1, point2, line]`,
    `[line1, line2, axis]`), including the three-LINE third-is-axis
    convention.
  - Shared selection resolution (`selection_sketch_entities`, renamed from
    `selection_point_line_entities`; MIDPOINT keeps using it with its own
    point/line count checks) now accepts whole top-level
    POINT/LINE/CIRCLE/ARC rows. The copied validation rules are: same
    document (`constraint.foreign_document`), no block member / sub-element
    (`constraint.not_addressable`), existing entity
    (`constraint.selection_changed`), model space only
    (`constraint.not_model_space`), and other geometry refused with the
    caller's code. Construction/hidden markers do not block, as before.
  - **Plane/z rule:** the point and line symmetric forms currently apply no
    explicit z/plane check (the solver works on the XY coordinates and
    write-back preserves each entity's original z/normal); that exact rule is
    copied for the radial form, no new plane gate was added. This matches the
    existing TANGENT/CONCENTRIC selection treatment of CIRCLE/ARC.
  - Idempotency reuses the existing symmetric duplicate rule: an existing
    three-entity `symmetric` row with the same axis (last entity) and the same
    two mirrored entities in either order is the same relation. The stored
    order is kept and no second row is added.
  - Empty selection stays `constraint.selection_required`; messages for
    `constraint.symmetric_entities` now list all three forms: two POINTs + one
    LINE, two LINEs + axis LINE, or two CIRCLE/ARC entities + axis LINE.
    There is no 2-entity or 4+ entity form; repeated references are
    de-duplicated before the arity check.
  - `DELCONSTRAINT` is unchanged: it drops every session relation naming a
    selected entity (so selecting either radial or the axis drops the row);
    geometry is untouched and no undo step is added.
- `selection_lines.rs` (`relation_constraints` SYMMETRIC arm):
  - Added a radial branch before the point branch: when the row has three
    entities with two radial slots and one LINE slot, it emits one
    `Constraint::SymmetricRadials` with
    `c1/c2` = the two radials' `SelectedRadial.center` indices,
    `r1/r2` = their `SelectedRadial.radius` indices, and
    `a/b` = the axis LINE's `SelectedLine.start`/`end` indices. The two radial
    ids keep their persisted order; the unique LINE is the axis.
  - The three-LINE branch (two `SymmetricAboutLine` primitives) and the
    two-POINT branch are unchanged. Any unresolved shape still returns
    `constraint.symmetric_entities` with the three-form message.
  - Solver variables: `build_model` already creates two point slots plus one
    radius slot per CIRCLE/ARC and two point slots per LINE, so the axis LINE
    is a solver variable like the radials. Without FIX/coordinates the
    least-norm projection may move the centers, the axis and both radii
    together; with FIX on the radials/axis the remaining one lands on the
    exact mirror. Tests cover both.
  - Write-back is the existing `solve_relations` path: each CIRCLE keeps its
    original `normal` and gets the solved center/radius; each ARC keeps its
    original `normal`, `start` and `sweep` and gets the solved center/radius;
    LINE endpoints are rewritten from the solved point slots. One transaction
    and one undo record are produced; a conflict (`constraint.conflict`)
    returns before the transaction/candidate publication, so nothing is
    written. Load/import re-solve uses the same `relation_constraints` mapping
    through `solve_imported_relations` / `loaded_constraint_residual`.
- `constraint.rs` / `sketch_constraint.rs`: module and `SketchConstraint::
  Symmetric` docs now describe the three row forms and state that the radial
  form mirrors centers and drives radii equal without constraining the arc
  sweep.

### Application tests

- New
  `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_symmetric_radials.rs`
  (registered in `constraint_roundtrip.rs`):
  1. CIRCLE+CIRCLE+axis, selection `[c1, c2, axis]` → one relation
     `[c1, c2, axis]`, no value/fixed, midpoint on axis / center segment
     perpendicular to axis / radii equal, actual center/radius write-back,
     one undo step; snapshot row `kind = symmetric`,
     `entities = [c1, c2, axis]`; snapshot install/reopen keeps the relation
     and the symmetry (re-solve residual ≈ 0); undo restores both circles and
     the axis;
  2. FIX on the first circle (center + radius via the FIX target) and FIX on
     the axis: second circle lands exactly on `(8,3)` with radius `2`;
  3. CIRCLE+ARC and ARC+ARC pairings succeed and both ARC `start`/`sweep`
     spans are unchanged by the solve;
  4. reversed mirrored-pair selection `[c2, c1, axis]` preserves that order;
     repeating in the other order is idempotent and keeps the first stored
     order;
  5. refusals: empty (`constraint.selection_required`); two radials; radial +
     point + line; radial + two lines; three radials; four entities; duplicate
     radial reference; two lines + radial; two lines + point; and wrong radial
     selection order (`[axis, radial, radial]`, `[radial, axis, radial]`) all
     `constraint.symmetric_entities`; foreign document →
     `constraint.foreign_document`; sub-element →
     `constraint.not_addressable`; no relation, geometry or undo write on
     refusals;
  6. conflict: FIX on both circles and the axis at non-mirror positions/non-equal
     radii + SYMMETRIC → `constraint.conflict`, relations/geometry/undo
     unchanged;
  7. Viewer mode → `PermissionDenied`, no relation/geometry written;
  8. `DELCONSTRAINT` on one circle drops the relation, geometry unchanged, no
     additional undo step, snapshot has no constraint table.
- Existing two-POINT symmetric tests in `constraint_roundtrip_more.rs` and the
  three-LINE tests in `constraint_roundtrip_symmetric_lines.rs` are untouched
  and remain the regression coverage for the older forms.

### `.ymodel` minor 93

- `crates/cad-domain/src/constraint.rs`: module/enum docs describe the radial
  `symmetric` row (`[radial1, radial2, axis]`, minor 93) in addition to the
  two-POINT (minor 87) and three-LINE (minor 92) forms. The domain validator
  still checks only arity 3, distinct entity ids, no value and no fixed array;
  the tier is decided from the snapshot element geometry.
- `crates/cad-domain/src/ymodel/mod.rs`: `FORMAT_MINOR` 92 → **93**, with the
  tier rationale (the radial form takes 93; the three-LINE form keeps 92 and
  the two-POINT form keeps 87).
- `crates/cad-db/src/snapshot/symmetric_radials_tier.rs` (new sibling module,
  registered in `snapshot/mod.rs` so existing files stay under the 1000-line
  gate): `DocumentSnapshot::has_symmetric_radials_constraint()`.
  - Predicate: any `tables/constraints.json` row with `kind == "symmetric"`
    whose `entities` array has exactly three ids and at least one id matches
    an element shard whose `payload.geometry.class` is `"cad:Circle"` or
    `"cad:Arc"`. Constraint rows store `EntityId.0`, the same value as
    `ElementSnapshot::id`. With no shards, no radial element, or a non-3
    entity list the predicate is false, so the point and three-LINE forms keep
    their lower tiers.
- `crates/cad-store-zip/src/minor/format_minor_plain.rs`:
  - `FORMAT_MINOR_SYMMETRIC_RADIALS = 93`; chain assert
    `SYMMETRIC_LINES (92) + 1 == SYMMETRIC_RADIALS (93)`;
  - `document_minor` checks `has_symmetric_radials_constraint()` **first** →
    93, then `has_symmetric_lines_constraint()` → 92, pierce-on-ellipse → 91,
    tangent side → 90, pierce → 89, fix → 88, midpoint/symmetric → 87,
    tangent → 86, …
- `crates/cad-store-zip/src/read/max_entry_bytes.rs`: a lower-minor archive
  (`minor < 93`) that carries a `symmetric` row naming a CIRCLE/ARC is refused
  with `unsupported_minor` (after the three-LINE gate and before the
  pierce-ellipse/tangent-side/pierce/fix gates; each gate is independent and
  the highest matching tier never masks a lower-tier row).
- `crates/cad-store-zip/src/minor.rs`: doc table row added
  (`symmetric` over two CIRCLE/ARC + axis LINE → 93), top-tier unit test pins
  `SYMMETRIC_RADIALS == FORMAT_MINOR` and
  `SYMMETRIC_LINES == SYMMETRIC_RADIALS − 1`; constant re-exported.
- Existing `FORMAT_MINOR` assertions synchronized 92 → 93 (per-tier expected
  minors unchanged): `cad-store-zip/tests/{pierce_ellipse_minor.rs,
  tangent_constraint_minor.rs, symmetric_lines_minor.rs, fix_constraint_minor.rs,
  tangent_side_minor.rs, constraint_more_minor.rs, pierce_constraint_minor.rs}`
  and
  `cad-store-zip/tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs`
  (assertion + changelog sentence; plain documents still assert minor 4).
- New `crates/cad-store-zip/tests/symmetric_radials_minor.rs`:
  - CIRCLE+ARC symmetric row → 93, mixed with a three-LINE row (92), two-POINT
    row (87) and an ordinary row in one table still stamps 93; read-back
    preserves all rows and rewriting keeps 93;
  - CIRCLE+CIRCLE / CIRCLE+ARC / ARC+ARC each trigger 93 (both
    `cad:Circle` and `cad:Arc` geometry classes are recognized);
  - three-LINE symmetric → 92; two-POINT symmetric → 87; pierce on ELLIPSE
    → 91; tangent side → 90; pierce → 89; fix → 88; tangent → 86; ordinary
    constraint table → 33; ordinary document (with CIRCLE/ARC/other entities
    but no constraints) → 4;
  - minor 92/91/87 archives carrying a radial symmetric row →
    `unsupported_minor`;
  - a minor-92 archive carrying only the three-LINE symmetric row still opens.
- `cad-domain` has no independent numeric `FORMAT_MINOR` assertion in this
  lane; the `minor.rs` top-tier unit test pins the chain to the constant.

### Connector (`crates/cad-connector-acadrust`)

Decision: **real mapping**, not a named drop. The exporter already writes
`AssocConstraintNodeData::Circle` / `Arc` / `Line` geometry nodes, and the
importer's `geometry_dependency` maps both `AssocConstraintNodeData::Circle`
and `Arc` to `Geometry::Circle` (the existing PIERCE precedent reads an ARC
source node as its supporting circle). Therefore
`ACSYMMETRICCONSTRAINT` can reference two circular geometry nodes and one line
geometry node.

- Import (`constraints.rs`): the `ACMIDPOINTCONSTRAINT` /
  `ACSYMMETRICCONSTRAINT` block now accepts `symmetric` with:
  - two `Point` nodes + one `Line` node (existing),
  - three `Line` nodes (existing, r120),
  - two `Geometry::Circle` nodes (CIRCLE or ARC source entities) + one `Line`
    node.
  Any other shape (e.g. circle + point + line, one circle + two lines) stays
  `unresolved` (`import.constraint.node_unresolved`) and is not guessed.
  Normalization: the two circular nodes keep their source appearance order and
  the unique LINE node is always the axis, giving
  `[radial1, radial2, axis]` regardless of where the LINE node appeared in the
  source connection list; this matches the application row convention (axis
  last).
- Export (`export/constraints/write_constraints.rs`): a new
  `two_radials_one_line` shape (exactly two CIRCLE/ARC entities and one LINE)
  is accepted by `ConstraintKind::Symmetric` alongside the existing
  two-POINTs + LINE and three-LINE shapes. CIRCLE and ARC entities each emit
  their existing geometry node (the ARC node keeps its center/normal/radius
  and start/end parameters), the LINE emits its geometry node; no point node
  is created for radial entities. Any other shape still drops the row by name
  with `export.constraint.geometry_mismatch` and marks the report not
  `Complete`.
- Tests (`tests_export_constraints.rs`):
  - fixture now includes two ARCs (ids 9 and 10; `entity()` type key
    `AcDbArc`) in addition to the existing CIRCLEs (4, 5), LINEs (1, 2, 3),
    POINTs (6, 7) and ELLIPSE (8);
  - new `symmetric_radials_round_trip_through_dxf_and_dwg`: rows
    `[4, 5, 3]` (CIRCLE+CIRCLE+axis), `[4, 9, 3]` (CIRCLE+ARC+axis) and
    `[9, 10, 3]` (ARC+ARC+axis) are exported and re-imported through the real
    acadrust writer/reader for both DXF and DWG; imported rows equal the
    supplied rows (order preserved, no `geometry_mismatch`);
  - new `a_symmetric_with_a_circle_point_and_line_is_dropped_by_name`:
    `entities: [4, 6, 3]` (CIRCLE + POINT + LINE) is dropped with
    `export.constraint.geometry_mismatch` and the report is not `Complete`;
  - existing symmetric two-POINT and three-LINE tests remain.

### i18n / frontend

No command syntax, payload, glyph, panel or UI component changed
(`GEOMCONSTRAINT SYM` and `ConstraintGlyphs` are untouched).

- `crates/cad-ui-core/i18n/{zh-CN,en}.json`:
  `draw.kind.geomconstraint.hint` and `ribbon.parametric.geometric.hint` now
  also describe two CIRCLE/ARC entities mirrored about an axis LINE:
  - zh draw: `…或对两个 CIRCLE/ARC 关于第三条 LINE（对称轴）添加对称关系…`;
  - en draw: `…or to two selected CIRCLE/ARC entities mirrored about a third
    selected LINE (the axis of symmetry)…`;
  - zh ribbon: `…或选中两个 CIRCLE/ARC 和一条对称轴 LINE（按选择顺序第三条为对称轴）…`;
  - en ribbon: `…or two selected CIRCLE/ARC entities and one axis LINE (the
    third selected LINE)…`.
- `apps/desktop-ui/test/mechanical-copy-clean.test.ts`: a new assertion test
  pins those four phrases; the existing PIERCE and two-LINE symmetric hint
  assertions are unchanged. The frontend has no hardcoded Chinese.

## Boundaries

- Only three SYMMETRIC row shapes are accepted: two POINTs + one LINE, two
  LINEs + one axis LINE, and two CIRCLE/ARC entities + one axis LINE. A
  CIRCLE/ARC + POINT + LINE, CIRCLE/ARC + LINE + LINE, three CIRCLE/ARCs or a
  4-entity selection is refused with `constraint.symmetric_entities`.
- For the radial form the first two selected entities must be the CIRCLE/ARC
  rows and the third the axis LINE; a LINE in the first two positions is not
  reordered and is refused by name.
- The relation mirrors the **centers** about the supporting infinite axis LINE
  and makes the **radii equal**. It does not rotate, flip, mirror or otherwise
  constrain the ARC start angle or sweep; the solved write-back preserves
  them. A partial ARC uses its supporting circle center/radius for the
  symmetry equations, exactly like the existing TANGENT/PIERCE treatment of
  circles and arcs.
- As with the existing two-POINT / three-LINE symmetric forms and
  TANGENT/CONCENTRIC, there is no explicit z or plane-normal gate at the
  application layer: the solver projects XY coordinates and write-back keeps
  each entity's original z/normal/arc angles. Only whole top-level
  model-space rows of the same document are accepted, as documented above.
- The axis LINE is part of the solve set and may move unless pinned by
  FIX/coordinates; a zero-length axis remains `SolveError::Degenerate` (the
  application reports `constraint.solve_invalid`).
- No new solver error enum, command syntax, payload field or glyph. A
  hand-edited radial `symmetric` row still requires the snapshot's element
  shards to classify the tier (an archive without shards keeps the lower
  tiers), matching the existing pierce-on-ellipse / three-LINE contracts.
- Connector normalization is source-appearance based for the two circular
  nodes (the unique LINE is always the axis); other shapes are not guessed and
  stay unresolved/dropped by name. Source ARC entities are read as their
  supporting `Geometry::Circle` node.
- Existing `.ymodel` versions below 93 that contain a radial symmetric row are
  refused by the read gate rather than silently dropping/mis-solving it.
- No GUI/GPU/pixel or real-DXF-vendor evidence is claimed; all tests are
  contract/synthetic tests and are **NOT RUN** in this lane.

## Main controller verification commands (all NOT RUN here)

```bash
cargo test -p cad-constraint symmetric_radials_tests --locked
cargo test -p cad-app --test constraint_roundtrip symmetric_radials --locked
cargo test -p cad-store-zip --test symmetric_radials_minor --locked
cargo test -p cad-store-zip --test symmetric_lines_minor --locked
cargo test -p cad-store-zip --test pierce_ellipse_minor --locked
cargo test -p cad-store-zip --test tangent_constraint_minor --locked
cargo test -p cad-store-zip --test fix_constraint_minor --locked
cargo test -p cad-store-zip --test tangent_side_minor --locked
cargo test -p cad-store-zip --test constraint_more_minor --locked
cargo test -p cad-store-zip --test pierce_constraint_minor --locked
cargo test -p cad-store-zip --test archive --locked
cargo test -p cad-connector-acadrust symmetric_radials --locked
cargo test -p cad-connector-acadrust a_symmetric_with_a_circle_point_and_line_is_dropped_by_name --locked
cargo test -p cad-domain --lib constraint --locked
(cd apps/desktop-ui && node --test test/mechanical-copy-clean.test.ts)
cargo fmt --all -- --check
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

All of the above are **NOT RUN** in this lane.
