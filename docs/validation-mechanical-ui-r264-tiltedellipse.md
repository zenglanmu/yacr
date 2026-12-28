# Round 264 `tiltedellipse` lane validation

NOT RUN: this lane did not run `cargo test` / `cargo check` / `cargo build`,
`cargo clippy` / `cargo fmt`, `npm test` / `npm run build` / `tsc`, or any
screenshot/browser command. All verification below is for the main controller
to execute.

Branch: `solidworks/r264-tiltedellipse`, based on `main` at `f062d75d7`
(round 263 docs commit).

## 1. Scope

`DRAWMODELITEMS` dimensioned a visible model ELLIPSE only when its rotated
normal faced the view (`normal_faces_view`, `|view z| ≈ 1`); a tilted source
ELLIPSE was silently skipped. This lane makes a full, tilted, non-edge-on
model ELLIPSE produce a major-diameter dimension at the position of its
projected ellipse while the value text keeps the true model major diameter
`Ø<2·|major_axis|>`. Facing ELLIPSEs keep the old path byte-for-byte.
`DRAWSMARTDIM` intentionally keeps its old facing-only ELLIPSE contract (its
output and error messages are unchanged). No new command id, schema, minor,
i18n key or frontend change.

## 2. Code changes

- `crates/cad-app/src/app_drawing_sheet/ellipse_dimension.rs` (198 lines):
  added `plan_ellipse_major_dimension_with_diameter(..., true_diameter, ...)`
  holding the original validation/planning body with the displayed diameter
  as a parameter. `plan_ellipse_major_dimension` is now a thin wrapper that
  computes `major = |major_axis|` and calls the new helper with
  `true_diameter = 2·major`, so every old validation, message and output stays
  exactly the same for `DRAWSMARTDIM` and the facing `DRAWMODELITEMS` path.
- `crates/cad-app/src/app_drawing_sheet.rs`: re-exports the new helper.
- `crates/cad-app/src/app_drawing_items_tilted_ellipse.rs` (new, 156 lines):
  `plan_tilted_ellipse_dimension`, the SVD planner for a tilted full ELLIPSE.
  Split out of `app_drawing_items_model.rs` so the shared model file stays
  below the 1000-line ceiling (model file is 852 lines after the edit). Module
  declared in `crates/cad-app/src/lib.rs`.
- `crates/cad-app/src/app_drawing_items_model.rs` (828 -> 852 lines):
  `SemanticGeometry::Ellipse` branch now branches:
  - facing (`normal_faces_view(&view_normal)`): calls the unchanged
    `plan_ellipse_major_dimension` with the same arguments as before, keeps
    the true model ratio in the dedup key, identical output;
  - otherwise: calls `plan_tilted_ellipse_dimension`; every degenerate case
    returns `None` and the item is skipped (`continue`) exactly like the old
    per-item error-skip rule; `saw_curve`, `drawitem.nothing`, `drawitem.cap`,
    dedup and sheet-bounds skipping are unchanged.
  Module doc updated to describe the new tilted behavior.
- `AGENTS.md`: `DRAWMODELITEMS` sentence now records tilted source ELLIPSE
  support, SVD major direction, true `Ø` text, facing old path, partial-arc /
  edge-on / degenerate skips, and that `DRAWSMARTDIM` is unchanged.

### SVD formula and branch (as implemented)

- Validate: center finite; `ratio in (0, 1]`; `start`/`sweep` finite;
  `|sweep| >= TAU - FULL_TURN_TOLERANCE_RADIANS`; `|major_axis| > 1e-9`;
  `true_diameter = 2·|major_axis|` finite `> 0`.
- Edge-on skip: `|view_normal.z| / |view_normal| <= 1e-9` or zero/non-finite
  normal.
- 3D axes: `u = major_axis`; `w = ratio · |u| · normalize(normal × u)`;
  degenerate cross product (`|normal × u| <= 1e-12` or non-finite) skips.
- View-plane linear projection: `u_view = flatten_xy(rotation.apply_vector(u))`,
  `w_view = flatten_xy(rotation.apply_vector(w))` (z dropped), each then passed
  through `rotate_view_vector(extra_rotation)` (no centre translation).
  `view_center = rotate_view_point(flatten_view_point(rotation, center), extra)`.
- `A = [u_view, w_view]`; `c11 = a11²+a12²`, `c22 = a21²+a22²`,
  `c12 = a11·a21+a12·a22`; discriminant
  `sqrt((c11-c22)² + 4·c12²)`; `λ1 = (c11+c22+disc)/2`,
  `λ2 = (c11+c22-disc)/2`; `σ1 = sqrt(max(λ1,0))` (≤1e-9 skips),
  `r = (sqrt(max(λ2,0)) / σ1).min(1.0)` (must be `> 0`).
- Major eigenvector: when `|c12| > 1e-12`, compare the norms of
  `(c12, λ1-c11)` and `(λ1-c22, c12)` and normalize the larger one; when
  `|c12| <= 1e-12`, use `(1,0)` if `c11 >= c22` else `(0,1)`.
- `view_major = σ1 · unit_eigenvector` (z = 0);
  `paper_normal = (0, 0, 1)`; call the new helper with
  `ratio = r`, `start = 0`, `sweep = TAU`, `true_diameter = 2·|u|`. The helper
  still checks center, major axis, ratio, full turn, facing normal
  (`paper_normal`) and paper bounds via `viewport.model_to_paper(view_center ±
  view_major)`.
- Dedup key for the tilted path uses the projected ratio `r`; the facing path
  keeps the original `ratio`. Sheet-bounds skip and the entity helper
  (`ellipse_major_dimension_entities`, `Ø<diameter>.2f`) are unchanged.
- Text output is the true model major diameter (`Ø20.00` for
  `major_axis = (10,0,0)`).

## 3. Old tests synchronized

No old test was modified. Grepped `ellipse` in `model_items*`, `smart_dim*`,
`view_*` and checked the tilted view tests:
- `model_items_curves.rs` / `model_items_filter.rs` use the top (identity)
  view, a facing ELLIPSE -> old path.
- `model_items_projection.rs` `FRONT` selection uses an XZ ellipse (normal
  `(0,1,0)`, faces FRONT -> old path) and an XY ellipse (normal `(0,0,1)`,
  edge-on in FRONT -> my branch's edge-on skip keeps the old skip).
- `model_items_rotated.rs` rotates a FRONT-facing ellipse in the paper plane;
  the normal stays `±Z` after the extra rotation -> old path.
- `smart_dim_ellipse.rs` calls `DRAWSMARTDIM`; the old helper and all its
  messages are preserved verbatim.
No existing assertion expected a tilted ellipse to be skipped, so none was
updated.

## 4. New tests

`crates/cad-app/src/tests/drawing/model_items_tilted_ellipse.rs` (new, 892
lines; registered in `tests/drawing/mod.rs`):

1. `iso_tilted_ellipse_writes_true_major_diameter_at_projected_svd_position`
   — ISO view selected `VIEW_ISO`; XY full ELLIPSE center (0,0,0), normal
   (0,0,1), major (10,0,0), ratio 0.5; expects 2 paper entities, text
   `Ø20.00`, leader from the SVD projected positive major endpoint to the
   4 mm anchor (1e-6 tolerance), diagnostic `drawing.model_items` with
   `wrote 1 dimension(s)` and `visible model geometry`.
2. `dimetric_and_trimetric_tilted_ellipses_use_the_same_svd_rule` — same
   fixture for `DIMETRIC` and `TRIMETRIC`.
3. `facing_ellipse_keeps_the_old_major_axis_path` — top view (first supported
   viewport, identity) and FRONT view XZ ellipse; old formula leader/anchor
   and `Ø20.00`.
4. `iso_skips_partial_elliptical_arc_but_keeps_the_full_ellipse` — full +
   `sweep = π/2` ellipse in ISO: only the full one yields 2 entities/text;
   a lone partial ellipse in ISO errors `drawitem.nothing` with
   `no visible model geometry to dimension`, zero revision/entity change, no
   `Ø` paper text.
5. `side_on_ellipse_is_skipped_and_degenerate_tilted_ones_do_not_write` —
   FRONT view of an XY ellipse (edge-on) errors `drawitem.nothing`; ISO view
   with valid full ellipse plus ratio `0`, `1.5` and `NaN` ellipses writes
   only the valid one (`2` objects, `Ø20.00`).
6. `iso_rotated_tilted_ellipse_with_extra_view_rotation_aligns` —
   `DRAWVIEW ISO ROTATE 30`; record `(30, centre)`, leader/text at the
   extra-rotated SVD position, unrotated position absent, diagnostic
   `wrote 1 dimension(s)`.
7. `drawsmartdim_facing_ellipse_keeps_old_output_and_off_plane_error` —
   `DRAWSMARTDIM` on a facing model ellipse keeps `Ø60.00` at the old
   major endpoint and `major diameter 60.00`; an off-plane ellipse still
   errors `drawsmartdim.not_in_view`.

## 5. Line counts

| File | Lines |
|---|---:|
| `crates/cad-app/src/app_drawing_items_model.rs` | 852 |
| `crates/cad-app/src/app_drawing_items_tilted_ellipse.rs` (new) | 156 |
| `crates/cad-app/src/app_drawing_sheet/ellipse_dimension.rs` | 198 |
| `crates/cad-app/src/tests/drawing/model_items_tilted_ellipse.rs` | 892 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 728 |

## 6. Main controller verification commands

```bash
cargo fmt --all -- --check
cargo test -p cad-app --lib model_items --locked
cargo test -p cad-app --lib ellipse --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py
python3 scripts/check-architecture.py
python3 scripts/check-command-docs.py && python3 scripts/test-check-command-docs.py
python3 scripts/check-i18n.py
```

(Full 10-crate clippy per the round gate: `cargo clippy --workspace --exclude
app-android --exclude app-web --all-targets --locked -- -D warnings`.)

## 7. Risks / notes for the main controller

- New module `app_drawing_items_tilted_ellipse` was added to `lib.rs`; the
  helper file is 156 lines and the model file is 852 lines, both under 1000.
- `rotate_view_vector` in `app_drawing_items_model.rs` became `pub(crate)` so
  the split helper reuses the exact same extra-rotation formula.
- The projected ratio is clamped to `≤ 1.0`; a projected circle (ratio ≈ 1)
  is accepted and still reads `Ø<true major diameter>`.
- Facing ELLIPSE output/error behavior depends on the wrapper passing
  `2·|major_axis|`; `smart_dim_ellipse.rs` and the facing model-item tests
  guard that.
- No tests/build were run in this lane (explicit instruction); all evidence
  above is source-level.

## 主控验证（2026-12-29）

- `cargo fmt --all`（与 notetext lane 合并后）通过；`cad-app --lib model_items` 62 passed、`cad-app --lib` 5516 / 3 ignored、`cad-ui-core --lib` 1622 / 1 ignored、10-crate clippy、fmt、`npm test` 6773 / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11106、file-size 7513、architecture 42）通过。
