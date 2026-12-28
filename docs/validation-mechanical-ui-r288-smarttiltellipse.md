# Round 288 `smarttiltellipse` lane validation

NOT RUN: this lane did not run `cargo test` / `cargo check` / `cargo build`,
`cargo clippy` / `cargo fmt`, `npm test` / `npm run build` / `tsc`, or any
screenshot/browser command. All verification below is for the main controller
to execute.

Branch: `solidworks/r288-smarttiltellipse`, based on `main` at `dff12dd46`.

## 1. Scope

`DRAWSMARTDIM` on a single full model ELLIPSE previously accepted only a
facing ellipse (`normal_faces_view`, old `plan_ellipse_major_dimension` path)
and refused every other plane with `drawsmartdim.not_in_view`. This lane makes
a full model ELLIPSE that is tilted relative to the sheet's first supported
viewport produce a major-diameter dimension at the SVD major axis of its
projected ellipse while the `Ø` text keeps the true model major diameter
`2·|major_axis|`. Facing ellipses keep the old geometry/text/order verbatim.
Edge-on planes keep the old `drawsmartdim.not_in_view` refusal; off-view
centre or projected major endpoint keeps `drawsmartdim.outside_view`;
non-finite/invalid parameters and degenerate projections report
`drawsmartdim.degenerate`; partial elliptical arcs keep
`drawsmartdim.ellipse_partial`. All refusals write nothing (zero revision /
entity). Copy-layer selections, LINE/CIRCLE/ARC/two-line/angle/parallel paths,
`DRAWMODELITEMS` output and paper entities are unchanged. No new command id,
schema, format minor, i18n key, frontend or plugin change.

## 2. Code changes

- `crates/cad-app/src/app_drawing_items_tilted_ellipse.rs` (156 -> 274 lines):
  extracted the existing SVD/validation body into a private
  `tilted_ellipse_projection(...) -> Option<TiltedEllipseProjection>`
  (`view_center`, `view_major`, `projected_ratio`, `true_diameter`) so
  `DRAWMODELITEMS`'s `plan_tilted_ellipse_dimension` keeps its exact behavior
  and return value (`Some((planned, projected_ratio))`, `.ok()?` paper-bounds
  skip). Added
  `plan_tilted_ellipse_smart_dimension(center, normal, major_axis, ratio,
  start, sweep, viewport) -> CadResult<EllipseMajorPlanned>`:
  - edge-on / unusable normal (`|normal.z| / |normal| <= 1e-9` or
    non-finite/zero length) -> `drawsmartdim.not_in_view` with the old message
    `the selected ELLIPSE does not face the active view`;
  - otherwise calls the shared `tilted_ellipse_projection` with the identity
    view rotation, no `DRAWVIEW ... ROTATE` extra rotation and the flattened
    `(center.x, center.y, 0)` view centre (the same top/first-view projection
    `DRAWSMARTDIM` uses for every model source);
  - `None` from the projection -> `drawsmartdim.degenerate`
    (`the selected ELLIPSE projects to a degenerate paper ellipse`);
  - delegates paper planning to `plan_ellipse_major_dimension_with_diameter`
    with the projected semi-major vector, projected ratio, `start = 0`,
    `sweep = TAU` and `true_diameter = 2·|major_axis|`, so centre/projected
    major-endpoint bounds use the old helper and surface
    `drawsmartdim.outside_view`; the 4 mm text anchor is not separately
    sheet-checked (same as the old single-ellipse rule).
- `crates/cad-app/src/app_drawing_items.rs` (900 -> 925 lines): the single
  model ELLIPSE arm first calls the unchanged
  `plan_ellipse_major_dimension`; `Ok` keeps the old facing output verbatim.
  Only when `!from_copy` and the error is
  `CadError::InvalidInput` starting with `drawsmartdim.not_in_view:` (the old
  helper's facing-only refusal, emitted after all parameter/full-turn
  validation) does it call `plan_tilted_ellipse_smart_dimension`. Every other
  old error (`degenerate`, `ellipse_partial`, `outside_view`, ...) is returned
  unchanged. Copy-layer selections keep the old facing-only behavior. Entity
  writing/commit/undo/diagnostic code is untouched: 2 paper entities (leader
  LINE draw_order 100, `Ø<diameter>.2f` TEXT draw_order 101, layer 0, paper
  space), the same `drawing.smart_dimension` diagnostic text via
  `ellipse_major_dimension_entities`, one transaction/undo step.
- `crates/cad-app/src/app_drawing_items_model.rs` (852 -> 853 lines): module
  doc only (notes DRAWSMARTDIM reuses the same projected SVD planning).
- `crates/cad-app/src/app_drawing_sheet/ellipse_dimension.rs`: unchanged;
  `plan_ellipse_major_dimension` and
  `plan_ellipse_major_dimension_with_diameter` are reused as-is.
- `AGENTS.md`: `DRAWSMARTDIM` single-model ELLIPSE sentence records the tilted
  SVD path, true model diameter text, unchanged entity order/4 mm offset/
  diagnostic, and the edge-on/outside/degenerate/partial refusals with zero
  writes; facing old path and copy selection unchanged.
- `crates/cad-app/src/tests/drawing/mod.rs` (767 -> 772 lines): registers the
  new host test module.
- `crates/cad-app/src/tests/drawing/model_items_tilted_ellipse.rs`: doc/comment
  only; its edge-on `drawsmartdim.not_in_view` assertion is unchanged and still
  holds.

### View / rotation rule as actually implemented

`DRAWSMARTDIM` model sources always project through the first supported
viewport of the active sheet (`first_supported_view`); `DRAWVIEW` leaves the
first viewport as the sheet's top view (`VIEW_TOP`/identity), and a
`DRAWVIEW ... ROTATE` record belongs to the generated `VIEW_<dir>` copy layer
and its second viewport. `DRAWSMARTDIM` does not consult
`Application::drawing_view_rotations` for a model selection, so the tilted
path uses identity view rotation and no extra in-paper rotation. This preserves
the old model-source projection behavior for LINE/CIRCLE/ARC and for facing
ELLIPSEs. The new tests exercise FRONT/ISO/DIMETRIC/TRIMETRIC projections by
placing the model ellipse pre-rotated by that view's `projection_rotation`
(`drop_z(R·G)` equals the view's paper projection and keeps
`2·|major_axis|`).

## 3. Old tests synchronized

No old assertion was changed or loosened:

- `tests/drawing/smart_dim_ellipse.rs`
  `smart_dim_refuses_an_ellipse_off_the_view_plane_and_accepts_the_opposite_normal`:
  the ±X/±Y normals are edge-on in the top view and still fail with
  `drawsmartdim.not_in_view`; the `-Z` normal still takes the old facing path.
- `tests/drawing/model_items_tilted_ellipse.rs`
  `drawsmartdim_facing_ellipse_keeps_old_output_and_off_plane_error`: the
  off-plane fixture (normal +X in the top view) is edge-on and still errors
  `drawsmartdim.not_in_view`; the facing `Ø60.00` output is unchanged. Only its
  comment and the module doc now mention that a non-edge-on tilted ellipse
  takes the SVD path.
- All other `DRAWSMARTDIM` tests (`smart_dim`, `smart_dim_angle`,
  `smart_dim_parallel`, `smart_dim_copy`, `smart_dim_copy_angle`,
  `model_items_after_view`) use LINE/CIRCLE/ARC/two-line/copy/hidden-layer
  paths that were not modified.

## 4. New tests

`crates/cad-app/src/tests/drawing/smart_dim_tilted_ellipse.rs` (new, 717
lines; registered in `tests/drawing/mod.rs`):

1. `smart_dim_tilted_ellipse_writes_true_diameter_at_svd_position_and_undoes`
   — top/first-view tilted ellipse (center (60,35,0), normal (0,1,1), major
   (30,0,0), ratio 0.5, full turn): 2 entities, leader draw_order 100 from the
   independently computed SVD major endpoint to the 4 mm anchor, text
   `Ø60.00` draw_order 101 height 3.5, layer 0/paper space, diagnostic
   `drawing.smart_dimension` with `major diameter 60.00 model units` and
   `paper-space major-diameter annotation`, revision +1 and entity count +2,
   one undo removes both objects and restores the count.
2. `smart_dim_tilted_ellipse_matches_iso_dimetric_and_trimetric_xy_projections`
   — XY ellipse pre-rotated by ISO/DIMETRIC/TRIMETRIC `projection_rotation`:
   same SVD leader/anchor and `Ø60.00` for each.
3. `smart_dim_tilted_ellipse_matches_non_xy_plane_projections` — XZ-plane
   ellipse (normal +Y) pre-rotated by ISO/DIMETRIC/TRIMETRIC: same SVD
   leader/anchor and `Ø60.00`.
4. `smart_dim_pre_rotated_front_xz_ellipse_takes_the_old_facing_path` — the
   FRONT projection of the XZ-plane ellipse faces the first view; the old
   facing path writes the leader from the projected positive major endpoint to
   the 4 mm anchor and `Ø60.00`.
5. `smart_dim_tilted_ellipse_refuses_edge_on_planes_with_zero_writes` — XY
   ellipse pre-rotated by FRONT/RIGHT/LEFT/BACK (normal has zero view-depth
   component): `drawsmartdim.not_in_view`, revision and entity count
   unchanged.
6. `smart_dim_tilted_ellipse_refuses_out_of_view_centre_and_major_endpoints`
   — manual 0..100 identity viewport: tilted ellipse with out-of-view centre,
   positive major endpoint outside, or negative major endpoint outside ->
   `drawsmartdim.outside_view`, zero writes.
7. `smart_dim_tilted_ellipse_keeps_the_old_unchecked_text_anchor_rule` —
   centre (85,50) and projected major endpoint x=96.5 are inside the 0..100
   view, the 4 mm anchor at x=100.5 is accepted (the old single-ellipse path
   does not bounds-check the text anchor), text `Ø23.00`.
8. `smart_dim_tilted_ellipse_refuses_degenerate_and_partial_ellipses_zero_writes`
   — tilted normal with zero/NaN/Inf major, ratio 0/-0.5/1.5/NaN/Inf,
   start NaN / sweep Inf -> `drawsmartdim.degenerate`; sweep 0/±π/2 ->
   `drawsmartdim.ellipse_partial`; all zero writes.
9. `smart_dim_model_ellipse_ignores_a_drawview_rotate_record_for_the_first_view`
   — `DRAWVIEW ISO ROTATE 30` creates the `VIEW_ISO` record; selecting the
   model tilted ellipse still writes the identity/top-view SVD leader/anchor
   and `Ø60.00`, and the precondition check shows the record would move the
   anchor if applied.

Facing old ellipse output is covered by the unchanged
`smart_dim_ellipse.rs` tests and
`model_items_tilted_ellipse.rs::drawsmartdim_facing_ellipse_keeps_old_output_and_off_plane_error`.

## 5. Line counts

| File | Lines |
|---|---:|
| `crates/cad-app/src/app_drawing_items.rs` | 925 |
| `crates/cad-app/src/app_drawing_items_tilted_ellipse.rs` | 274 |
| `crates/cad-app/src/app_drawing_items_model.rs` | 853 |
| `crates/cad-app/src/app_drawing_sheet/ellipse_dimension.rs` | 198 (unchanged) |
| `crates/cad-app/src/tests/drawing/smart_dim_tilted_ellipse.rs` (new) | 717 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 772 |

## 6. Main controller verification commands

```bash
cargo test -p cad-app --lib smart
cargo test -p cad-app --lib drawsmartdim
cargo test -p cad-app --lib model_items
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core \
  -p cad-host -p cad-constraint -p cad-connector-acadrust \
  -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
```

## 7. Risks / notes for the main controller

- `DRAWSMARTDIM` has no selected-view notion for model sources: the tilted
  path always uses the first supported viewport with identity rotation. The
  FRONT/ISO/DIMETRIC/TRIMETRIC tests therefore use pre-rotated model geometry;
  if product intent is instead to project a model selection through the
  selected copy viewport, that would require a new view-selection rule (not
  implemented here to keep old LINE/CIRCLE/ARC and facing ELLIPSE behavior
  unchanged).
- The tilted path catches the old helper's `drawsmartdim.not_in_view` error by
  matching the `InvalidInput` message prefix (`drawsmartdim.not_in_view:`), the
  format produced by `invalid(...)`; all other errors are returned verbatim.
- `tilted_ellipse_projection` is the verbatim former body of
  `plan_tilted_ellipse_dimension` (same arithmetic order and tolerance checks);
  DRAWMODELITEMS output should remain byte-identical.
- The text anchor is not bounds-checked: this matches the old single-ellipse
  rule (only centre and projected major-axis endpoints are checked against
  `viewport.paper_bounds()`); the validation doc and test 6 record this.
- No test/build/clippy was run in this lane (explicit instruction); only the
  edited Rust files were formatted with the standalone `rustfmt` binary. All
  evidence above is source-level.

## 主控验证（2026-12-29）

- 主控修复：`smart_dim_tilted_ellipse.rs` 一处未使用 `mut app`（clippy）；`cargo fmt --all`。
- 主控验证：`cad-app --lib smart` 68 passed、`--lib drawsmartdim` 1、`--lib model_items` 63、`cad-app --lib` 5656 / 3 ignored、`cad-ui-core --lib` 1662 / 1 ignored、10-crate clippy、fmt、门禁（i18n 11127、file-size 7586、architecture 42、file-naming、command-docs 0 mismatches）全部通过；本轮无截图。
