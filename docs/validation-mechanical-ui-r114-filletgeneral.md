# Round 114 — general sketch corners for `SKETCHFILLET` / `SKETCHCHAMFER`

Lane: `filletgeneral` (worktree `r114-filletgeneral`, branch
`solidworks/r114-filletgeneral`, base main `901bb1d98`).

This document is an honest **NOT RUN** record. Only source, tests and this
document were edited in this lane; every verification command below is for the
main controller to run. No `cargo`, `npm`, typecheck or screenshot command was
executed here.

## What changed

### Shared corner resolution (`crates/cad-app/src/app_drawing/sketch_corner.rs`)

New geometry helper shared by `SKETCHFILLET` and `SKETCHCHAMFER`. The file is
declared as `#[path = "sketch_corner.rs"] pub(super) mod sketch_corner;` inside
`sketch_fillet.rs` and reached from `sketch_chamfer.rs` as
`super::sketch_fillet::sketch_corner`; `app_drawing/mod.rs` is not modified
(outside this lane's file allowlist).

Both commands now resolve the corner and the two rays through
`resolve_corner(first, second) -> Result<CornerGeometry, CornerRefusal>`:

- **Shared endpoint (legacy, unchanged):** if an endpoint pair matches within
  `1e-9`, `P` is the midpoint of that pair, the shared endpoint is the replaced
  endpoint, `far` is the other endpoint, `dir = unit(far - P)` and
  `arm = |far - P|`. This is the previous `shared_corner` lookup and the
  previous ray/arm formulas, moved verbatim into the helper. The order of
  checks is also the legacy order: degenerate arm → `collinear`, then
  `theta <= 1e-9 || theta >= pi - 1e-9` → `collinear`, then the caller's
  `too_large` bound and tangent/cut-point construction.
- **No shared endpoint:** intersect the two infinite 2D lines through the
  endpoints. With `u = a_end - a_start`, `v = b_end - b_start`:
  - degenerate segment (`|u| <= 1e-12` or `|v| <= 1e-12`) → `Degenerate`
    (mapped to `collinear`);
  - parallel when `|cross(u, v)| <= 1e-9 * |u| * |v|`: if the distance from
    `b_start` to line `a` is `<= 1e-9` the supporting lines coincide
    (disjoint, touching or overlapping collinear segments) → `Collinear`;
    otherwise → `Parallel`;
  - otherwise `P = a_start + u * cross(b_start - a_start, v) / cross(u, v)`;
    if any coordinate of `P` is not finite (near-parallel/overflow), the result
    is `Parallel` (not `not_connected`);
  - **crossing ambiguity:** `P` is refused as `Crossing` when it lies strictly
    inside either segment: its 2D distance to **both** endpoints is `> 1e-9`
    and its 2D distance to the segment is `< 1e-9`. This catches a full
    crossing, a T-junction (an endpoint of one line on the interior of the
    other) and a T-junction whose intersection is outside one segment but
    inside the other;
  - otherwise, per line, `near` is the endpoint nearer to `P`, `far` is the
    other endpoint, `dir = unit(far - P)` and `arm = |far - P|`; the replaced
    endpoint is `near`. A distance tie keeps the stored `start` as the replaced
    endpoint (after the crossing refusal a tie cannot occur for a
    non-degenerate segment);
  - `theta = acos(dot(dir_a, dir_b))`; `theta <= 1e-9` or
    `theta >= pi - 1e-9` → `Collinear`.

`CornerRefusal` variants map to the command-prefixed codes:
`Degenerate`/`Collinear` → `sketch{fillet,chamfer}.collinear`,
`Parallel` → `sketch{fillet,chamfer}.parallel`,
`Crossing` → `sketch{fillet,chamfer}.crossing`. The new refusal messages are:

- `sketchfillet.parallel: the two lines are parallel and never meet; there is no corner to round`
- `sketchfillet.crossing: the two lines cross; the corner to fillet is ambiguous`
- `sketchchamfer.parallel: the two lines are parallel and never meet; there is no corner to chamfer`
- `sketchchamfer.crossing: the two lines cross; the corner to chamfer is ambiguous`

`not_connected` no longer has any trigger point in `sketch_fillet.rs` or
`sketch_chamfer.rs`; the two existing tests that asserted it were updated to
the new `parallel` refusal with a parallel pair (see below). Supporting
lines that coincide still report `collinear`, as before.

### Command math (unchanged from the shared-corner formula)

- Fillet: `t = r / tan(theta / 2)`;
  `T_A = P + dir_a * t`, `T_B = P + dir_b * t`;
  `O = P + normalize(dir_a + dir_b) * r / sin(theta / 2)`;
  arc `start = atan2(T_A - O)`, `end = atan2(T_B - O)`,
  `sweep = wrap_pi(end - start)` (so `|sweep| = pi - theta`).
- Chamfer: `C1 = P + dir_a * d1`, `C2 = P + dir_b * d2`; the new line is
  `C1-C2`; selection order still assigns `d1`/`d2`.
- Size bound: fillet requires `t < |far-P|` on both lines (checked as
  `t < min(arm_a, arm_b)` with the existing `1e-12 * (1 + arm)` tolerance);
  chamfer requires `d1 < arm_a` and `d2 < arm_b` with the existing
  per-distance tolerance. The bound is the **far** endpoint, not the distance
  to the near endpoint: with `P=(0,0)`, line 1 `(1,0)-(10,0)`, line 2
  `(0,0)-(0,5)`, `r=2`/`d1=d2=2` is accepted (line 1's cut point at distance 2
  passes its near endpoint at distance 1 but stays before `far` at distance 10).
- Endpoint replacement is in place: if `near` was the stored `start`, `start`
  becomes `T`/`C1`/`C2` and `end` is kept; if `near` was the stored `end`,
  `end` is replaced and `start` is kept.
- Everything else is unchanged: prechecks (family/count/type/document/
  instance/sub-element/exists/model-space/layer/plane/radius or distance),
  one transaction and one undo step, `outcome.objects=[line1, line2, arc|line]`,
  same layer / `SpaceId::Model` / `draw_order = model max + 1`, the existing
  diagnostics (`drawing.sketch_fillet`, `sketchchamfer.applied` with `d1`/`d2`)
  and the existing payload/argument codes (`payload`, `radius`, `distance`,
  `selection`, `layer`, `plane`, `too_large`, `collinear`). No new command,
  syntax, frontend, schema or `.ymodel` minor change.

Note on the arc sweep sign: for the extension right-angle test with
`dir_a = (1, 0)`, `dir_b = (0, 1)`, `P = (0, 0)`, `r = 2`, the tangent points
are `(2, 0)` and `(0, 2)`, the center is `(2, 2)`, `start = -pi/2`, `end = pi`,
and `sweep = wrap_pi(pi + pi/2) = -pi/2`. The sign follows the existing
`atan2`/`wrap_pi` formula and the existing 60°/120° tests (whose sweeps are
also negative for counter-clockwise ray order); it is asserted from the
implementation formula, not forced to `+pi/2`.

## Tests

### Existing files (updated)

- `crates/cad-app/src/tests/drawing/sketch_fillet.rs`:
  - old `sketchfillet.not_connected` case in
    `sketch_fillet_refuses_geometry_that_has_no_roundable_corner` replaced by
    parallel distinct lines `(0,0)-(10,0)` and `(0,5)-(10,5)` → assert
    `sketchfillet.parallel`; all shared-endpoint/collinear/plane/radius/
    `too_large`/layer/selection/Viewer/undo assertions are unchanged;
  - fixture helpers (`build_with_layers`, `two_line_app`, `exec_sketch_fillet`,
    `assert_point`, `assert_line`, `arc_of`, `assert_refused`) made
    `pub(super)` so `fillet_general.rs` can reuse them.
- `crates/cad-app/src/tests/drawing/sketch_chamfer.rs`:
  - old `sketchchamfer.not_connected` case replaced by the same parallel pair →
    assert `sketchchamfer.parallel`; all other assertions unchanged;
  - `exec_sketch_chamfer` and `assert_refused` made `pub(super)` for reuse.
- `crates/cad-app/src/tests/drawing/mod.rs`: registers `mod fillet_general;`.
- Shared-endpoint tests still exercise the byte-identical legacy geometry:
  right angle `(0,0)-(10,0)`/`(10,0)-(10,10)` → arc center `(8,2)`, start
  `-pi/2`, sweep `+pi/2`; 60° → center `(2*sqrt3,2)`, sweep `-2*pi/3`;
  120° → center `(2/sqrt3,2)`, sweep `-pi/3`; chamfer selection order and
  start/end trimming; one transaction/one undo; refusal zero-write checks.

### New file: `crates/cad-app/src/tests/drawing/fillet_general.rs`

1. `fillet_extends_a_line_to_a_corner_outside_the_segments` — line1
   `(5,0)-(10,0)`, line2 `(0,0)-(0,5)`, `r=2`: intersection `P=(0,0)`, line1
   `(2,0)-(10,0)` (extended), line2 `(0,2)-(0,5)`; arc center `(2,2)`, normal
   `+Z`, radius 2, start `-pi/2`, sweep `-pi/2`, layer 0, model space,
   `draw_order=8`, `objects=[1,2,3]`; one undo restores both lines and removes
   the arc.
2. `fillet_extends_both_lines_when_the_intersection_is_outside_both_segments` —
   line1 `(5,0)-(9,0)`, line2 `(0,3)-(0,7)`, `r=2`: both lines extend to
   `(2,0)-(9,0)` and `(0,2)-(0,7)`; arc center `(2,2)`, start `-pi/2`,
   sweep `-pi/2`.
3. `fillet_replaces_the_stored_end_when_it_is_the_near_endpoint` — line1 stored
   `(10,0)-(5,0)`, near endpoint is the stored end: result `(10,0)-(2,0)`;
   line2 `(0,2)-(0,5)`; same arc as above.
4. `fillet_allows_a_tangent_point_past_the_near_endpoint_but_refuses_past_the_far_endpoint` —
   line1 `(1,0)-(10,0)`, line2 `(0,0)-(0,5)`: `r=2` accepted with line1
   `(2,0)-(10,0)` and line2 `(0,2)-(0,5)`; `r=5` (equals the shorter far arm)
   and `r=11` refused `sketchfillet.too_large` with zero writes.
5. `fillet_handles_a_thirty_degree_extension_corner` — line1 `(5,0)-(10,0)`,
   line2 `(0,0)-(10 cos30°, 10 sin30°)`, `r=2`, formula-computed
   `t = 2 / tan(15°)`: line1 `(t,0)-(10,0)`, line2
   `(t cos30°, t sin30°)-(10 cos30°, 10 sin30°)`; center `(t,2)`, start
   `-pi/2`, sweep `-5*pi/6`.
6. `fillet_handles_a_one_hundred_twenty_degree_extension_corner` — same setup
   with 120°; center `(t,2)`, start `-pi/2`, sweep `-pi/3`.
7. `fillet_refuses_crossing_lines_and_t_junctions` — full crossing
   `(0,0)-(10,0)` × `(5,-5)-(5,5)`; T-junction `(5,0)-(5,5)` with an endpoint
   on line1's interior; one-inside-one-outside `(5,5)-(5,9)` with the
   intersection inside line1 only: all → `sketchfillet.crossing`, zero writes.
8. `fillet_refuses_parallel_and_collinear_lines_without_a_shared_endpoint` —
   parallel `(0,0)-(10,0)`/`(0,5)-(10,5)` → `sketchfillet.parallel`; collinear
   disjoint `(0,0)-(5,0)`/`(8,0)-(10,0)` and overlapping
   `(0,0)-(10,0)`/`(2,0)-(5,0)` → `sketchfillet.collinear`.
9. `chamfer_extends_lines_with_the_two_distances` — line1
   `(5,0)-(10,0)`, line2 `(0,0)-(0,5)`, `d1=1,d2=2`: line1
   `(1,0)-(10,0)`, line2 `(0,2)-(0,5)`, chamfer line `(1,0)-(0,2)`;
   `AcDbLine`, layer 0, model space, `draw_order=8`,
   `sketchchamfer.applied` diagnostic; one undo restores both lines and removes
   the chamfer line.
10. `chamfer_handles_a_thirty_degree_extension_corner` — same 30° setup,
    `d1=1,d2=2`: line1 `(1,0)-(10,0)`, line2
    `(2 cos30°, 2 sin30°)-(10 cos30°, 10 sin30°)`, chamfer line
    `(1,0)-(2 cos30°, 2 sin30°)`.
11. `chamfer_refuses_crossing_lines_and_t_junctions` — the same three cases →
    `sketchchamfer.crossing`, zero writes.
12. `chamfer_refuses_parallel_and_collinear_lines_without_a_shared_endpoint` —
    same parallel/collinear cases → `sketchchamfer.parallel` /
    `sketchchamfer.collinear`.
13. `chamfer_checks_too_large_against_the_far_endpoint` — line1
    `(1,0)-(10,0)`, line2 `(0,0)-(0,5)`: `(2,2)` accepted; `(10,2)`, `(2,5)`,
    `(11,2)`, `(2,6)` refused `sketchchamfer.too_large` with zero writes.
14. `extension_pairs_keep_the_plane_and_layer_refusals` — non-shared pair with
    line2 at `z=1` → `sketchfillet.plane` / `sketchchamfer.plane`; non-shared
    pair on layers 0/1 → `sketchfillet.layer` / `sketchchamfer.layer`.

## Boundaries / notes

- Crossing is decided purely from the selected geometry: there is no view,
  zoom or display check. A corner intersection outside the current viewport is
  still computed and written.
- An extension can lengthen a selected line (the near endpoint moves away from
  the kept endpoint); a corner whose intersection is outside both segments
  still modifies both segments because both near endpoints are between `P` and
  their far endpoints. A cut/tangent point may pass the near endpoint as long
  as it stays strictly before the far endpoint.
- Any T-junction is refused as `crossing`, even when one line's endpoint sits
  exactly on the other segment's interior; there is no partial trim/extend of
  only the touched line.
- Shared-endpoint behavior, refusal order, diagnostics, transaction structure
  and object order are unchanged. The only new refusals are `parallel` and
  `crossing`; `not_connected` is retired from both commands (no reachable
  trigger).
- `non-finite` intersection (e.g. a near-parallel pair whose crossing
  overflows) maps to `parallel`, consistent with "the lines never meet at a
  usable corner".
- `docs/compatibility.md`, `docs/validation-mechanical-ui-r104-sketchfillet.md`
  and `docs/validation-mechanical-ui-r105-sketchchamfer.md` still describe the
  old `not_connected` refusal; they are outside this lane's file allowlist and
  were left untouched. A follow-up documentation sync can update them.

## Main-controller verification commands (NOT RUN in this lane)

```bash
cargo test -p cad-app sketch_fillet --locked
cargo test -p cad-app sketch_chamfer --locked
cargo test -p cad-app fillet_general --locked
cargo test -p cad-app drawing --locked
cargo fmt --all -- --check
cargo clippy -p cad-app --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

## Evidence status

- All commands above: **NOT RUN**.
- Only source, tests and this document were edited. No build/test/typecheck/
  screenshot command was executed in this lane.
- The helper is compiled through the `#[path]` module declaration in
  `sketch_fillet.rs`; if the main controller prefers a normal
  `mod sketch_corner;` line in `app_drawing/mod.rs`, the helper file already
  lives at `app_drawing/sketch_corner.rs` and only the declaration has to move
  (the `#[path]` attribute can then be dropped).

## Risks / follow-ups

- `not_connected` strings remain in older docs (`compatibility.md`, r104/r105
  validation docs); runtime code no longer emits that code.
- The helper uses the existing `1e-9` tolerances; near-parallel pairs just
  above the threshold can produce very large intersection coordinates and
  almost-zero arc sweeps (the `too_large` bound still applies to the far
  endpoints).
- Repeated endpoint-distance ties in the non-shared case deterministically keep
  the stored `start` as the replaced endpoint; this path is only reachable for
  sub-tolerance segments.
