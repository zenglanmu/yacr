# Round 100 — parent-view cut/detail markers (lane `viewmarkers`)

Branch: `solidworks/r100-viewmarkers` (worktree
`/home/zenglanmu/sources/rust/yacr-worktrees/r100-viewmarkers`, based on main
`be62a7439`).

## Scope

`SECTIONVIEW x1 y1 x2 y2` and `DETAILVIEW cx cy r` now also draw the static
parent-view marker that SolidWorks-style drawings expect. No command name,
argument grammar, schema, `.ymodel` format minor or dependency changed. The
marker is plain drawing geometry in the same transaction and undo step as the
section/detail view; it does not associate with or update from the model.

- Section parent marker: `CUTMARK_<mark_layer_id>` layer, visible in the parent
  viewport (`viewports[0]`, top view) and hidden in the new section viewport and
  every other/future viewport.
- Detail parent marker: `DETAILMARK_<mark_layer_id>` layer, visible in the
  parent viewport and hidden in the detail viewport, the side/section viewport
  and every other/future viewport.
- Both marker layers are added to the `NEWSHEET` default-hidden prefix list, so
  a fresh sheet never shows markers created on another sheet.

## Section parent marker geometry (`app_drawing_section.rs`)

All model-space rows are on `CUTMARK_<id>` in `SpaceId::Model`; the two `A`
labels are paper `TEXT` on layer 0 in `SpaceId::Paper(layout_id)`, built with the
existing `label(...)` fields (height 4.0, left/bottom alignment, style 0).

- **Extension**: each end of the input cut line is extended outward along the
  cut axis by `CUT_EXTEND = 6.0` model units, clamped to the original
  `model_bounds` XY box (`model_min..model_max` captured before the marker is
  added):
  - lower end extends by `min(6.0, max(0.0, low - model_min_axis))`;
  - upper end extends by `min(6.0, max(0.0, model_max_axis - high))`.
  An end already on a model bound therefore extends by 0; a short cut extends
  only as far as the model bounds allow.
- **View direction**: an X-axis cut (horizontal, `dy <= 1e-6 < dx`) looks along
  `+Y`; a Y-axis cut (vertical, `dx <= 1e-6 < dy`) looks along `+X`. These are
  the two perpendicular model axes that `section_extents` keeps in the section
  view (X cut → model X × Z, Y cut → model Y × Z). The sign is fixed and does
  not depend on the order of the input endpoints.
- **Cut line**: one model `LINE` from the extended lower end to the extended
  upper end.
- **Arrowheads**: at each extended cut-line end one V arrowhead made of two
  model `LINE`s. Length `CUT_ARROW_LENGTH = 6.0` model units per leg, half-angle
  `CUT_ARROW_HALF_ANGLE = PI/12` (15°, total 30° opening). The apex is the
  extended cut-line endpoint and the legs open away from the viewing direction,
  so the arrow points in the viewing direction.
- **`A` labels**: the two extended ends are mapped to paper with the inverse of
  `viewports[0].model_to_paper`. The database field is stored as a
  **paper → model** transform (see `cad-representation/src/layout/mod.rs`
  "Coordinate convention" and `fit_transform`); the applied model → paper map
  is its inverse. Each label is then offset `CUT_LABEL_OFFSET = 2.0` mm outward
  along the cut axis (negative axis at the lower end, positive axis at the upper
  end). For the 100×60 fixture and the section-view clip
  `(30,60)..(150,190)` (1.08 paper/model), the X-cut labels land at
  `(34, 125)` and `(146, 125)`.
- **Draw order**: cut line `6100`, arrow legs `6101..=6104`, left `A` label
  `6110`, right `A` label `6111`. The section layer keeps its existing
  `6000 + index` band (at most 45 rows, so it cannot reach `6100`).
- **Transaction/undo**: the cut line, four arrow legs and two labels are added
  to the existing `entities` list and the two new layer rows (`SECTION_<id>`
  and `CUTMARK_<id>`) are passed in the same combined layer/layout/entity batch
  and the same `DrawingUndoRecord`; one undo removes both layers and all rows.

## Detail parent marker geometry (`app_drawing_detail.rs`)

- **Layer**: `DETAILMARK_<id>` (never `DETAIL_`, so existing `starts_with`
  detection and tests keep selecting the detail copy layer only).
- **Circle**: one model `CIRCLE` on `DETAILMARK_<id>`, center
  `(cx, cy, 0)`, normal `(0, 0, 1)`, radius `r`, constructed with the existing
  `circle` helper. The requested center/radius are kept as given, even when the
  circle extends past the model bounds.
- **Label**: one paper `TEXT "A"` on layer 0. The model point
  `(cx + r*cos45°, cy + r*sin45°)` is mapped to paper with the inverse of
  `viewports[0].model_to_paper` and then offset
  `DETAILMARK_LABEL_OFFSET = 2.0` mm outward along the same 45° direction.
  For the 75/40/r18 fixture and the 1.08 paper/model fit, the label lands at
  `(132.1603693886396, 150.9603693886396)`.
- **Draw order**: circle `9600`, label `9610`. The detail copy rows own
  `8000 + index` (unbounded), so this marker sits above the old `9500` label
  default rather than inside the copy range.
- **Transaction/undo**: circle, label and both new layer rows (`DETAIL_<id>`,
  `DETAILMARK_<id>`) are in the existing one batch / one undo record.

## Hidden prefixes and `has_section`

- `app_drawing_sheet/sheet_w.rs` (`create_sheet`, used by both `MAKEDRAWING` and
  `NEWSHEET`) now hides `CUTMARK_` and `DETAILMARK_` in addition to `VIEW_`,
  `SECTION_` and `DETAIL_`.
- `app_drawing_section.rs` `has_section` still detects only the `SECTION_`
  prefix; `CUTMARK_` does not trigger `drawing.section_exists`.
- `app_drawing_detail.rs` layer lookups and tests still use `DETAIL_`;
  `DETAILMARK_` does not match that prefix (the 7th character differs).
- In the parent view neither marker layer is inserted in
  `viewports[0].layer_overrides`. The section viewport's `section_overrides`
  (built from `candidate.layers()` before the new layer rows are installed)
  explicitly inserts the new `CUTMARK_` layer as hidden. For a detail view:
  existing non-parent viewports (`viewports[1..]`) get the new `DETAILMARK_`
  layer inserted as hidden, and the new detail viewport's `detail_overrides`
  (also built before installation) explicitly inserts it as hidden.
- Both commands call `freeze_layers_in_other_layouts` with their copy layer and
  their marker layer, so markers created on one sheet are frozen in every
  viewport of every other existing sheet. Future viewports created by
  `NEWSHEET`/`DRAWVIEW`/`SECTIONVIEW`/`DETAILVIEW` freeze all currently installed
  layers except their own, so they hide existing marker layers as well.

## `model_bounds` impact and boundaries

`app_drawing_sheet::model_bounds` scans all model-space rows (LINE, POLYLINE,
ARC/CIRCLE, POINT, Body3d mesh) and `fit_transform`/`create_sheet` use it for
the sheet/view fit.

- Section: the cut-line extension is clamped to the pre-marker model XY bounds,
  so the cut line itself cannot grow the bounds. The arrowheads are anchored on
  the extended endpoints and open away from the viewing direction, so when an
  endpoint sits on a model bound (for example a cut spanning the full model
  width) a leg can protrude up to `CUT_ARROW_LENGTH` (6 model units) past the
  pre-marker bounds laterally and in the backward direction. `model_bounds`
  therefore includes the arrowhead extent in that case, and a later `NEWSHEET`
  fit reflects it; the full-span marker test pins those arrowhead coordinates.
  When the cut is short enough that extension plus arrows stay inside the model
  (20..80 on the 100×60 fixture), the test pins an unchanged new-sheet scale
  of `1/1.95`.
  Existing arrow-free `SECTION_` geometry already sat inside the fixture's
  bounds. The original input endpoints themselves are drawn as given; only the
  added extension is clamped.
- Detail: the marker CIRCLE has exactly the same center/radius as the existing
  detail-copy border CIRCLE, so it cannot grow `model_bounds` beyond what the
  detail view already did. A circle whose center/radius reaches past the model
  bounds (for example center `(5,5)`, radius `10` on a `0..100 × 0..60` model)
  is kept as requested and pinned by a test.
- Both commands compute `model_min`/`model_max` (and `fit_transform` for the
  parent view) before the marker rows are added; the marker never feeds back
  into its own parent-view fit.
- Known boundary in the existing copy sources: `DETAILVIEW` clips every
  model-space `LINE`/`POLYLINE` (`clipped`), not only the parent view's layers.
  A later detail view can therefore copy marker linework (cut line / arrow legs
  from a prior section on the same document) when it falls inside its circle,
  just as it can already copy `SECTION_`/`VIEW_` model rows. This round does not
  add layer filtering to that source. `SECTIONVIEW`'s body count only inspects
  `Body3d` display meshes, so marker lines do not change `drawing.section_body`.
- Known pre-existing `draw_order` interaction: `has_bom` treats any paper row
  with `draw_order >= 1000` as BOM geometry, and a BOM rebuild deletes that
  paper band. The existing `SECTION A-A` and `DETAIL A` labels already live in
  that band (the section/detail loops overwrite their initial 7000/9500
  orders). The new `A` labels follow the requested paper-label convention
  (`6110+` / `9610`), so they share the same pre-existing interaction with
  `DRAWBOM` rebuilds; this round does not change BOM band rules.

## Files changed

- `crates/cad-app/src/app_drawing_section.rs`: marker constants/helpers,
  `CUTMARK_<id>` layer, model cut line + four arrow legs + two paper `A` labels,
  section-viewport override, cross-layout freeze, diagnostics.
- `crates/cad-app/src/app_drawing_detail.rs`: marker constants, `DETAILMARK_<id>`
  layer, model CIRCLE + paper `A` label, non-parent viewport overrides,
  cross-layout freeze, diagnostics.
- `crates/cad-app/src/app_drawing_sheet/sheet_w.rs`: `NEWSHEET` hidden-prefix
  list now includes `CUTMARK_`/`DETAILMARK_`.
- `crates/cad-app/src/tests/drawing/section.rs`: three new tests: parent cut
  marker geometry (cut line bounds, arrow apex/legs, label paper coordinates
  and draw orders, visibility, single undo); bounded extension + new-sheet
  hidden marker + unchanged new-sheet fit scale; Y-axis cut marker direction and
  labels.
- `crates/cad-app/src/tests/drawing/detail.rs`: two new tests: parent circle
  center/normal/radius, label paper position and draw orders, visibility and
  undo; marker hidden in side/detail viewports and a new `NEWSHEET`, requested
  out-of-bounds circle kept.
- `crates/cad-app/src/tests/drawing/multisheet.rs`: each sheet shows only its
  own `CUTMARK_` layer; sheet 2 hides sheet 1's cut marker; sheet 1 hides sheet
  2's detail marker.
- `crates/cad-app/tests/drawing_section_view.rs` and
  `crates/cad-app/tests/drawing_detail_view.rs`: the marker layer and its
  viewport overrides persist across save/reinstall.

## Validation commands (main controller)

All commands below are **NOT RUN** by this sub-agent.

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r100-viewmarkers

# Targeted unit tests
cargo test -p cad-app --lib drawing::section --locked
cargo test -p cad-app --lib drawing::detail --locked
cargo test -p cad-app --lib drawing::multisheet --locked

# Targeted persistence integration tests
cargo test -p cad-app --test drawing_section_view --locked
cargo test -p cad-app --test drawing_detail_view --locked
cargo test -p cad-app --test drawing_multisheet --locked

# Own-scope gates
cargo fmt --all -- --check
cargo clippy -p cad-app --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
```

## Evidence boundary (all NOT RUN)

- NOT RUN: `cargo test`, `cargo build`, `cargo check`, `cargo clippy`,
  `cargo fmt --check`, or any other compile/test/verification command.
- NOT RUN: any desktop/web UI, screenshot, DOM, GPU or pixel check.
- NOT VERIFIED: that the edited Rust files compile, that any new/updated test
  passes, or that rendering visually matches the expected drawing convention.
  Arithmetic for the expected paper coordinates and fit scales was done by hand
  from `fit_transform` and the fixture dimensions, not by running code.
- Only non-build action taken: `rustfmt` was run on the eight edited Rust files
  to keep formatting consistent; this is formatting, not compile/test evidence.
- Documentation note: `AGENTS.md` and `docs/compatibility.md` still contain the
  pre-round-100 sentences "父视图剖切线/箭头 ... 未实现" and "父视图局部圆圈/标记
  ... 未实现". They were intentionally left untouched in this lane (the lane
  only writes this validation document); the main controller should update
  them when merging the round.
