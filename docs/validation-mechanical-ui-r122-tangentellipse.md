# Round 122 — `GEOMCONSTRAINT TANGENT` on a LINE and an ELLIPSE (`.ymodel` minor 94)

Lane: `tangentellipse` (worktree `r122-tangentellipse`, branch
`solidworks/r122-tangentellipse`, base `f0cbb9aac`, which includes round 121).

This document is an honest **NOT RUN** record. Only source, tests, i18n strings
and this document were edited in this lane; every verification command below
is for the main controller to run. No `cargo test`/`cargo build`/`cargo check`/
`npm test`/`npm run build`/`npx tsc`/screenshot command was executed here.
(`rustfmt` was run on the edited Rust files only, with `--edition 2021`; no
compiler, linker or test was invoked.)

## What changed

### Solver (`crates/cad-constraint`)

- `solve/constraint.rs`: new variant

  ```rust
  TangentEllipse {
      a: usize,
      b: usize,
      center: [f64; 2],
      e1: [f64; 2],
      e2: [f64; 2],
      major: f64,
      minor: f64,
      side: Option<f64>,
  }
  ```

  - `a`/`b` are the LINE endpoint point indices; the ellipse is a constant
    (it adds no solver variable, so write-back never touches the ELLIPSE).
    `center` is the ellipse center in model XY, `e1`/`e2` are the unit
    major/minor directions in XY, `major`/`minor` are the semi-axes (`A`/`B`).
  - With `u = (b - a) / |b - a|` (`direction`), the unit left normal
    `n = (-u.y, u.x)` and the signed distance of the ellipse center from the
    line is

    ```text
    signed = dot(n, center - a)
           = n.x * (center.x - a.x) + n.y * (center.y - a.y)
           = cross(u, center - a)
    ```

    This is the same `+` convention as `Constraint::Tangent` (positive when
    the center is on the left of `a -> b`).
  - The ellipse support half-width along the line normal is

    ```text
    h = sqrt((A * dot(n, e1))^2 + (B * dot(n, e2))^2)
    ```

    which is strictly positive for positive semi-axes and orthonormal
    `e1`/`e2`.
  - The single residual is `signed - side_eff * h`, where
    `side_eff = side` for `Some(+1)`/`Some(-1)` and, for a legacy `None`,
    `-1` when `signed < 0` (else `+1`), exactly like `Constraint::Tangent`.
    `Some(+1)` places the ellipse center on the left of the line at distance
    `h`; `Some(-1)` places it on the right at distance `h`; `None` keeps the
    current side.
  - Guards/errors (same style as the existing tangent/point-on-ellipse
    primitives): non-finite center/e1/e2 or non-positive / non-finite / too
    small (`<= 1e-9`) semi-axes return `SolveError::InvalidEllipse`; a side
    other than `+1`/`-1` returns `SolveError::InvalidTangentSide`; a
    zero-length line returns `SolveError::Degenerate { a, b }` via the shared
    `direction` helper; missing point indices return
    `SolveError::IndexOutOfRange` via `point`. No new error enum was added.
  - The Jacobian stays the shared finite-difference path. The residual
    constrains only the line's signed support distance, **not** the tangency
    point along the line; the line can translate and rotate, so the solved
    `h` is generally larger than the semi-minor `B` after a tilt. Tests
    therefore recompute `signed` and `h` from the solved endpoints and assert
    `signed ≈ side * h` (plus `residual ≈ 0`), not a hard-coded `±5`.
- `lib.rs`: registered `tangent_ellipse_tests` and updated the crate-level
  supported-relations list (line-ellipse tangency, ellipse as a constant
  support curve).

### Application layer (`crates/cad-app/src/constraint`)

- `ellipse_support.rs`:
  - `ellipse_support(entity)` keeps its PIERCE refusal code
    (`constraint.pierce_entities`) by delegating to the new
    `ellipse_support_with_code(entity, code)`.
  - `ellipse_support_with_code` is the shared extraction: ELLIPSE geometry
    only; plane normal parallel to ±Z (`|normal.x|,|normal.y| <= 1e-9 *
    |normal|`, non-zero normal); `major_axis` in the XY plane (`|z| <= 1e-9 *
    a`); finite center and positive semi-axes (`a > 1e-9`, `ratio > 0`,
    `b = a * ratio > 1e-9`); returns `center`, `e1 = major_xy / a`,
    `e2 = (-e1.y, e1.x)`, `a`, `b`. Partial ellipses use the full support
    ellipse (`start`/`sweep` are not clamped), exactly like an ARC's
    supporting circle.
  - Non-ELLIPSE geometry and degenerate/tilted frames are refused by name
    with the caller's code; TANGENT passes `constraint.tangent_entities`,
    PIERCE keeps `constraint.pierce_entities`.
- `tangent.rs` (`apply_tangent_constraint`):
  - Selection now accepts one LINE and one CIRCLE/ARC **or one ELLIPSE** in
    either order; whole top-level model-space rows of this document only
    (`constraint.foreign_document`, `constraint.not_addressable`,
    `constraint.selection_changed`, `constraint.not_model_space` unchanged;
    construction/hidden markers still do not block, as before).
  - The persisted relation keeps `SketchConstraint::Tangent` (the row
    `kind` stays `"tangent"`, no new token), normalized line-first
    `[line_id, curve_id]`; the ELLIPSE is the curve. The side is computed
    from the current geometry with the same rule as the CIRCLE/ARC form:
    `signed = cross(u, center - a)` using the LINE direction and the
    CIRCLE/ARC/ELLIPSE **center**, `+1` when `signed >= 0` (zero counts as
    `+1`), otherwise `-1`. The side is stored in
    `ConstraintRelation.value = Some(±1)` and the row `value` (LINE tangent
    side semantics from minor 90 unchanged).
  - Before creating the relation, an ELLIPSE curve is passed through
    `ellipse_support_with_code(..., "constraint.tangent_entities")`, so a
    tilted/degenerate ellipse is refused with no relation and no write. A
    non-ELLIPSE/non-CIRCLE/ARC geometry selection is refused with
    `constraint.tangent_entities`; the messages now name
    "one LINE and one CIRCLE, ARC or ELLIPSE".
  - Repeating the same unordered line/curve pair replaces the old `Tangent`
    row (one row only) and refreshes `value` from the current geometry, the
    same semantics as the circle/arc tangent form.
  - The ELLIPSE is never in the write-back: only the LINE endpoints move
    (the existing `solve_relations` transaction/undo path). A conflict
    (`constraint.conflict`) returns before publishing geometry or the
    relation set, leaving both unchanged.
- `selection_lines.rs` (`relation_constraints` TANGENT arm):
  - Finds the LINE, the CIRCLE/ARC (`radials`) and the ELLIPSE (`ellipses`)
    slots in the relation row. LINE + radial emits `Constraint::Tangent`;
    LINE + ellipse emits the new `Constraint::TangentEllipse` with
    `center/e1/e2/a/b` from `SelectedEllipse`. A row that is not exactly one
    LINE and one curve is refused with `constraint.tangent_entities`.
  - `value` mapping is shared: `Some(±1)` is passed as `side`, `None` is
    passed through as a legacy side, any other stored value is
    `constraint.tangent_side` (unchanged from the circle/arc tangent form).
  - `build_model` already adds ELLIPSE rows to `model.ellipses` as constant
    support geometry (no solver variable); loading/importing a tangent row
    goes through the same `solve_imported_relations` /
    `loaded_constraint_residual` re-solve path, so a reopened relation keeps
    residual ≈ 0.
- `sketch_constraint.rs` / `constraint.rs`: docs describe the LINE +
  CIRCLE/ARC/ELLIPSE tangent form, the stored side and the constant-ellipse
  write-back rule.

### `.ymodel` minor 94

- `crates/cad-domain/src/constraint.rs`: docs describe the ELLIPSE tangent
  row (same `tangent` kind, line-first row, optional `value` side) and the
  minor-94 tier. No domain enum/validator change: the validator already
  checks arity 2, distinct ids, optional `value` in `{+1, -1}`, no `fixed`
  array for any `tangent` row.
- `crates/cad-domain/src/ymodel/mod.rs`: `FORMAT_MINOR` 93 → **94**, with
  the tier rationale (only `tangent` rows naming an ELLIPSE raise to 94; a
  CIRCLE/ARC tangent row keeps 86/90).
- `crates/cad-db/src/snapshot/tangent_ellipse_tier.rs` (new sibling module,
  registered in `snapshot/mod.rs` so existing files stay under the 1000-line
  gate): `DocumentSnapshot::has_tangent_ellipse_constraint()`.
  - Predicate: any `tables/constraints.json` row with `kind == "tangent"`
    whose `entities` array has an id matching an element shard whose
    `payload.geometry.class == "cad:Ellipse"`. Constraint rows store
    `EntityId.0`, the same value as `ElementSnapshot::id`; either row order
    is caught because every listed id is matched. No shards or no ELLIPSE
    element means false, so circle/arc tangent rows keep their lower tiers.
- `crates/cad-store-zip/src/minor/format_minor_plain.rs`:
  - `FORMAT_MINOR_TANGENT_ELLIPSE = 94`; chain assert
    `SYMMETRIC_RADIALS (93) + 1 == TANGENT_ELLIPSE (94)`.
  - `document_minor` checks `has_tangent_ellipse_constraint()` **first** →
    94, then `has_symmetric_radials_constraint()` → 93, symmetric-lines → 92,
    pierce-on-ellipse → 91, tangent side → 90, pierce → 89, fix → 88,
    midpoint/symmetric → 87, tangent → 86, and the existing lower chain.
- `crates/cad-store-zip/src/read/max_entry_bytes.rs`: a lower-minor archive
  (`minor < 94`) that carries a `tangent` row naming an ELLIPSE is refused
  with `unsupported_minor`. The gate is inserted before the r121
  symmetric-radials gate (and before the older constraint gates); each gate
  remains independent so a lower-tier row never masks a higher one.
- `crates/cad-store-zip/src/minor.rs`: doc table row
  (`tangent` on an ELLIPSE → 94); top-tier unit test pins
  `FORMAT_MINOR_TANGENT_ELLIPSE == FORMAT_MINOR` and
  `SYMMETRIC_RADIALS == TANGENT_ELLIPSE - 1`; constant re-exported.
- Existing `FORMAT_MINOR` assertions synchronized 93 → 94 (tier-specific
  expected minor values unchanged):
  `cad-store-zip/tests/{pierce_ellipse_minor.rs, tangent_constraint_minor.rs,
  symmetric_lines_minor.rs, fix_constraint_minor.rs, tangent_side_minor.rs,
  constraint_more_minor.rs, pierce_constraint_minor.rs,
  symmetric_radials_minor.rs}` and
  `cad-store-zip/tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs`
  (assertion + changelog sentence; plain documents still assert minor 4).

### Connector (`crates/cad-connector-acadrust`)

Decision: **real mapping**, not a named drop. acadrust 0.6.9 already models
`AssocConstraintNodeData::Ellipse` in its DXF writer/reader and DWG
object writer/reader, and the connector's `geometry_dependency` already maps
`AssocConstraintNodeData::Ellipse` / `BoundedEllipse` to `Geometry::Ellipse`;
`geometry_node` already writes an `AssocConstraintNodeData::Ellipse` node
(and `ACCONSTRAINEDELLIPSE` class) for an ELLIPSE entity.

- Import (`constraints.rs`): `ACTANGENTCONSTRAINT` accepts exactly two
  geometry nodes: one `Line` and one `Circle` **or** one `Line` and one
  `Ellipse` (ARC nodes arrive as their supporting `Geometry::Circle`). Any
  other shape (e.g. ELLIPSE + CIRCLE, two LINEs) stays unresolved
  (`import.constraint.node_unresolved`) and is not guessed. The row keeps the
  source appearance order (line-first when the source wrote the line first).
- Export (`export/constraints/write_constraints.rs`): a new
  `one_line_one_ellipse` shape (exactly one LINE and one ELLIPSE) is accepted
  by `ConstraintKind::Tangent` alongside the existing `one_line_one_radial`;
  the LINE emits its geometry node and the ELLIPSE reaches `geometry_node`'s
  ELLIPSE arm (`ACCONSTRAINEDELLIPSE`). No point node is created for either
  entity. Any other shape (e.g. ELLIPSE + CIRCLE, or a third entity) still
  drops the row by name with `export.constraint.geometry_mismatch` and marks
  the report not `Complete`.
- The stored tangent side (`value`) is not a DXF/DWG constraint field and
  imports without a side, exactly like the existing LINE + CIRCLE tangent
  test (documented contract, unchanged).
- Tests (`tests_export_constraints.rs`):
  - `tangent_on_an_ellipse_round_trips_through_dxf_and_dwg`: LINE 1 +
    ELLIPSE 8 exports and imports through the real acadrust writer/reader for
    **both DXF and DWG**, with equal canonical rows and no
    `geometry_mismatch`;
  - `a_tangent_ellipse_side_is_not_a_dxf_field_and_imports_without_a_side`:
    stored side `-1.0` exports and imports as `tangent:...:None:...`;
  - `a_tangent_with_an_ellipse_and_circle_is_dropped_by_name`:
    ELLIPSE + CIRCLE (no LINE) is dropped with
    `export.constraint.geometry_mismatch` and the report is not `Complete`.

### i18n / frontend

No command syntax/payload/glyph/panel changed (`TANGENT`/`TAN` and
`ConstraintGlyphs` are untouched).

- `crates/cad-ui-core/i18n/{zh-CN,en}.json`: `draw.kind.geomconstraint.hint`
  and `ribbon.parametric.geometric.hint` now name an ELLIPSE for TANGENT:
  - zh draw: `…对一个 LINE 和一个 CIRCLE/ARC 或 ELLIPSE 添加相切关系…`;
  - en draw: `…TANGENT to one selected LINE and one CIRCLE/ARC or ELLIPSE…`;
  - zh ribbon: `…TANGENT（相切）需要选中一个 LINE 和一个 CIRCLE/ARC 或 ELLIPSE…`;
  - en ribbon: `…TANGENT needs one selected LINE and one CIRCLE/ARC or ELLIPSE…`.
- `apps/desktop-ui/test/mechanical-copy-clean.test.ts`: new test
  `tangent copy also names an ellipse curve` pins those four phrases. No
  TS/TSX source edited, so no hardcoded Chinese was introduced; the two
  catalogs keep identical key sets.

## Tests added

### Solver (`crates/cad-constraint/src/tangent_ellipse_tests.rs`)

1. `the_stored_side_drives_the_placement_from_either_starting_side`: axis
   ellipse `center (0,6), A=10 (major X), B=5`, horizontal line starting at
   `y=0` (center above, signed +6) and `y=12` (center below, signed -6):
   `side=+1` converges to `signed = +h` and `side=-1` to `signed = -h` for
   both starts; residual < 1e-6 and the line actually moved.
2. `a_missing_side_keeps_the_current_side`: `side=None` from `y=0` keeps the
   `+` side; from `y=8` (center below, signed -2) keeps the `-` side and the
   line lands above the center.
3. `a_rotated_ellipse_keeps_its_support_half_width`:
   - major at 45° (`e1=(1/√2,1/√2)`, `e2=(-1/√2,1/√2)`), with an explicit
     `Horizontal` constraint so `n=(0,1)` and
     `h = sqrt((10² + 5²)/2) = sqrt(62.5)`: `side=+1` gives
     `signed = +sqrt(62.5)` and line `y = 6 - sqrt(62.5)`; `side=-1` gives
     `signed = -sqrt(62.5)` and line `y = 6 + sqrt(62.5)`;
   - without `Horizontal`, for both sides, recomputed `h` in `[5, 10]` and
     `signed ≈ side * h`.
4. `a_degenerate_or_non_finite_ellipse_and_bad_parameters_are_refused`:
   `major=0`, `minor=NaN`, `e1=INFINITY`, `e2=NaN`, `center.x=NaN` →
   `InvalidEllipse`; side `0.5/0/-2/NaN/INFINITY` → `InvalidTangentSide`;
   zero-length line → `Degenerate { a: 0, b: 1 }`; missing endpoint index 7 →
   `IndexOutOfRange { index: 7, points: 2 }`.
5. `a_pinned_line_off_the_ellipse_tangent_conflicts`: both LINE endpoints
   fixed at `(0,0)`/`(10,0)` (not tangent to the ellipse) → status
   `Conflict | NotConverged` with residual > 1e-6.

### Application (`crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_tangent_ellipse.rs`, registered in `constraint_roundtrip.rs`)

1. `tangent_line_and_ellipse_solves_line_first_and_persists`: LINE + full
   ELLIPSE (`center (0,6)`, major `(10,0)`, ratio 0.5), selected
   `[ellipse, line]` → one relation `kind=Tangent`, entities
   `[line, ellipse]`, `value=Some(1.0)`; diagnostics report the solved line;
   line endpoints written back, ELLIPSE geometry byte-identical; one undo
   step; snapshot row `kind="tangent"`, `entities=[line,ellipse]`,
   `value=1.0`, no `fixed`, `has_tangent_ellipse_constraint()` true;
   snapshot install restores the relation/value and the tangency residual
   ≈ 0; undo restores the original line endpoints.
2. `tangent_ellipse_side_minus_drives_the_other_side_and_persists`: line
   `y=12` above ellipse center `(0,6)` stores `value=Some(-1.0)`, solves to
   `signed = -h`, row value -1, snapshot install restores -1 and keeps
   `signed = -h`.
3. `tangent_ellipse_legacy_row_without_a_side_keeps_the_current_side`: strip
   `value` from the saved row; install succeeds with `value=None` and keeps
   the current `+` side; a later `Horizontal` re-solve derives the side from
   the current geometry and keeps the center above the line with
   `value` still `None`.
4. `tangent_ellipse_partial_and_rotated_use_the_supporting_ellipse`: half
   ellipse (`sweep = pi`, upper side) with line `y=-8`: solves tangent to the
   supporting (full) ellipse with both endpoints below y=0 and the ellipse
   frame (including sweep) unchanged; a 45°-rotated ellipse solves with
   recomputed `signed = h` and unchanged geometry.
5. `tangent_ellipse_refuses_wrong_selections_and_tilted_plane_by_name`: empty
   (`constraint.selection_required`); one ELLIPSE; LINE+LINE; ELLIPSE+ELLIPSE;
   ELLIPSE+CIRCLE; ELLIPSE+POINT; LINE + vertical-plane ELLIPSE
   (`constraint.tangent_entities`, the tilted case names "XY-parallel");
   foreign document (`constraint.foreign_document`); sub-element
   (`constraint.not_addressable`) — no relation/undo/geometry write.
6. `tangent_ellipse_conflict_leaves_geometry_and_relations_untouched`: FIX
   on the line at non-tangent `y=0` + TANGENT on the ellipse →
   `constraint.conflict`, relation list/geometry/undo unchanged.
7. `tangent_ellipse_is_refused_in_viewer_mode_without_writing`: Viewer mode →
   `PermissionDenied`, no relation/geometry write.
8. `repeating_tangent_ellipse_refreshes_the_stored_side_from_current_geometry`:
   after a stale `value=Some(-1.0)` is forced, re-applying TANGENT in the
   reversed selection order keeps one relation `[line, ellipse]`, refreshes
   `value=Some(1.0)` from the current geometry and solves on the `+` side.
9. `delconstraint_drops_tangent_ellipse_and_frees_the_line`: DELCONSTRAINT on
   the ELLIPSE drops the relation with geometry and undo unchanged, no
   constraint table / no tangent-ellipse tier left; a later
   `DIMCONSTRAINT COORDY 7` moves the line's start Y to 7 (the line is free).

### Store-zip (`crates/cad-store-zip/tests/tangent_ellipse_minor.rs`)

1. `tangent_ellipse_rows_are_minor_ninety_four_and_round_trip`:
   `FORMAT_MINOR == 94`; a table with a tangent-on-ELLIPSE row, a
   symmetric-over-CIRCLE/ARC row, a three-LINE symmetric row, a two-POINT
   symmetric row and an ordinary horizontal row stamps **94**; read-back
   keeps all rows/values and the predicate is true; rewrite stays 94.
2. `ellipse_order_and_missing_side_still_trigger_minor_ninety_four`:
   `[ellipse, line]` with side and `[line, ellipse]` with no side both stamp
   94; legacy row is not a tangent-side row.
3. `lower_tiers_keep_their_own_minors`: symmetric radials → 93, symmetric
   lines → 92, pierce ELLIPSE → 91, tangent side → 90, pierce → 89, fix → 88,
   symmetric points → 87, tangent circle → 86; each predicate matches and
   `has_tangent_ellipse_constraint()` is false.
4. `an_ordinary_constraint_table_keeps_minor_thirty_three` → 33.
5. `an_ordinary_document_keeps_minor_four` → 4.
6. `lower_minor_archives_with_tangent_ellipse_are_refused`: minor
   93/91/86 archives carrying the tangent-on-ELLIPSE row → `unsupported_minor`.
7. `a_minor_ninety_three_archive_without_tangent_ellipse_still_opens`: the
   symmetric-over-CIRCLE/ARC row at minor 93 still opens.
8. `a_minor_eighty_six_archive_with_a_circle_tangent_still_opens`: a circle
   tangent row at minor 86 still opens.

### Existing tests synchronized

- `cad-store-zip` tests listed under minor 94 above only changed their
  `FORMAT_MINOR == 93` assertion to 94 (and the archive changelog sentence);
  tier-specific expected minors (93/92/91/90/89/88/87/86/33/4) were not
  relaxed.
- Existing LINE + CIRCLE/ARC tangent tests (`constraint_roundtrip_tangent.rs`,
  `constraint_roundtrip_tangent_side.rs`, `tangent_constraint_minor.rs`,
  `tangent_side_minor.rs`) are unchanged and remain the regression coverage;
  their error-code assertions still match the shared
  `constraint.tangent_entities` / `constraint.tangent_side` codes (the old
  "CIRCLE or ARC" message text was not asserted anywhere in tests).

## Boundaries

- The ellipse is a **constant** supporting curve: it is never written back,
  never adds solver variables, and only the LINE endpoints move. Tangency is
  the signed center distance equal to the support half-width along the line
  normal; the **tangency point along the line is not constrained or stored**.
- Only whole top-level model-space LINE and CIRCLE/ARC/ELLIPSE rows of the
  same document are accepted; block members, sub-elements, foreign documents
  and other geometry keep their existing named refusals. Construction/hidden
  markers do not block, matching the existing tangent form.
- Only XY-parallel ellipses (normal parallel to ±Z, major axis in XY) with
  finite positive semi-axes are supported; a tilted or degenerate ellipse
  is refused with `constraint.tangent_entities`. Partial ellipses use their
  full support ellipse (sweep not clamped), exactly like PIERCE.
- The solver is a local least-squares projection: after tangency the line
  may be rotated, so `h` (and hence the solved signed distance) is `>= B`
  and generally not `B`; tests assert the invariant `signed = ±h` with `h`
  recomputed from the solved endpoints. A pinned non-tangent line is a
  conflict, not an adjusted FIX.
- The persisted row stays `kind = "tangent"` with `value` ±1 side; no new
  domain kind or token was added. Minor 94 is raised only when the snapshot
  element shards classify a referenced id as `cad:Ellipse` (an archive
  without shards keeps lower tiers, matching the existing pierce-ellipse /
  symmetric tier contracts).
- A hand-authored tangent-on-ELLIPSE row in a lower-minor archive is refused
  with `unsupported_minor`; the pre-94 reader would refuse the ELLIPSE target
  when rebuilding the solve model.
- Connector import keeps source appearance order for the two entities; the
  application writer normalizes to line-first, and both `relation_constraints`
  and the connector accept either order. The connector does not invent or
  persist the tangent side (DXF/DWG have no such field); import yields a
  legacy `value=None` row.
- No GUI/GPU/pixel, real vendor DXF/DWG, or cross-platform evidence is
  claimed; all tests here are contract/synthetic tests and are **NOT RUN** in
  this lane.

## Main controller verification commands (all NOT RUN here)

```bash
cargo test -p cad-constraint tangent_ellipse_tests --locked
cargo test -p cad-app --test constraint_roundtrip tangent_ellipse --locked
cargo test -p cad-app --test constraint_roundtrip tangent_line_and_ellipse --locked
cargo test -p cad-app --test constraint_roundtrip tangent --locked
cargo test -p cad-store-zip --test tangent_ellipse_minor --locked
cargo test -p cad-store-zip --test symmetric_radials_minor --locked
cargo test -p cad-store-zip --test symmetric_lines_minor --locked
cargo test -p cad-store-zip --test pierce_ellipse_minor --locked
cargo test -p cad-store-zip --test tangent_constraint_minor --locked
cargo test -p cad-store-zip --test tangent_side_minor --locked
cargo test -p cad-store-zip --test fix_constraint_minor --locked
cargo test -p cad-store-zip --test constraint_more_minor --locked
cargo test -p cad-store-zip --test pierce_constraint_minor --locked
cargo test -p cad-store-zip --test archive --locked
cargo test -p cad-connector-acadrust tangent_on_an_ellipse --locked
cargo test -p cad-connector-acadrust a_tangent_ellipse_side_is_not_a_dxf_field --locked
cargo test -p cad-connector-acadrust a_tangent_with_an_ellipse_and_circle_is_dropped_by_name --locked
cargo test -p cad-domain --lib constraint --locked
(cd apps/desktop-ui && node --test test/mechanical-copy-clean.test.ts)
cargo fmt --all -- --check
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

All of the above are **NOT RUN** in this lane.
