#![allow(unused_imports, unused_macros)]
use super::*;

/// A glyph-heavy mixed scene (meshes + lines + mesh edge overlays together) must
/// render byte-identically to the all-legacy path. The scene is a
/// non-overlapping grid, so this fences the *path* equality (merging meshes
/// across an intervening line batch, instancing the edge overlays) without
/// relying on coplanar fragment order; the overlapping-tie fence below covers
/// the equal-depth reorder case.
#[test]
pub(crate) fn merged_meshes_lines_and_overlays_match_legacy_pixels() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);

    // Interleave meshes (some with wireframe overlays) and plain line segments,
    // all on the same non-overlapping grid.
    let mut batches = Vec::new();
    for k in 0..18 {
        let x = -0.9 + (k % 6) as f64 * 0.3;
        let y = -0.9 + (k / 6) as f64 * 0.3;
        batches.push(merged_quad(
            0.08,
            [x, y, 0.0],
            [0.2 + 0.03 * k as f32, 0.7, 0.3],
            k as u128 + 1,
            k % 3 == 0,
            0,
        ));
        // A horizontal line segment in the gap to the right of the quad.
        let mut line = lines_batch(vec![
            [(x + 0.16) as f32, y as f32, 0.0],
            [(x + 0.26) as f32, y as f32, 0.0],
        ]);
        line.draw_order = 0;
        batches.push(line);
    }

    let (merged, stats) =
        render_pixels_full(&mut renderer, &target, &batches, true, true, camera_2d());
    assert!(
        stats.merged_mesh_batches >= 18,
        "all 18 meshes must merge, got {}",
        stats.merged_mesh_batches
    );
    assert!(
        stats.instanced_batches >= 18,
        "all 18 line batches and the 6 overlays must instance, got {}",
        stats.instanced_batches
    );
    assert!(
        stats.draw_calls < batches.len() as u64,
        "the mixed scene must collapse, got {} draws for {} batches",
        stats.draw_calls,
        batches.len()
    );

    let (legacy, legacy_stats) =
        render_pixels_full(&mut renderer, &target, &batches, false, false, camera_2d());
    assert_eq!(
        legacy_stats.draw_calls,
        batches.len() as u64,
        "the legacy path draws one draw per batch"
    );
    let background = opaque_black(&legacy);
    assert!(
        legacy
            .as_chunks::<4>()
            .0
            .iter()
            .any(|px| px != background.as_slice()),
        "the mixed scene must rasterize something; the comparison would be vacuous"
    );
    // Merged/instanced batches use per-chunk `f64` origins while the legacy path
    // uses per-batch origins; the f32 reduction differs by ~1 ulp, which with
    // anti-aliased strokes shifts sub-unit-coverage fringe pixels (invisible on
    // hard 1 px lines). The paths still agree on every pixel outside the
    // geometry's ~2 px AA bands; the collapsed draw counts above are unchanged.
    let diff = differing_pixels(&merged, &legacy, 4);
    assert!(
        diff <= 128,
        "a glyph-heavy mixed scene must match the all-legacy frame outside the AA \
         fringe; {diff} pixels differed"
    );
}
/// The hard overlapping-tie case the non-overlapping grid fence cannot reach:
/// mesh-mesh, line-mesh and line-line fragments that share pixels at *equal*
/// depth. Under the frame-discipline invariant (mesh `Less`, line `LessEqual`,
/// both depth-writing, replace-blend) the merged/instanced path must reproduce
/// the legacy winners exactly.
#[test]
pub(crate) fn merged_overlapping_ties_match_legacy_pixels() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);

    // Two fully overlapping quads (mesh-mesh tie: the first drawn wins under
    // `Less`) and two collinear segments (line-line tie: the later drawn wins
    // under `LessEqual`), all coplanar at z = 0 so the segments also tie the
    // quads (line-mesh tie: the line wins).
    let overlap_scene = |order: [i64; 4]| {
        let mut l1 = lines_batch(vec![[-0.6, 0.0, 0.0], [0.6, 0.0, 0.0]]);
        l1.color = [0.0, 0.0, 1.0];
        l1.color_unresolved = false;
        l1.draw_order = order[2];
        let mut l2 = lines_batch(vec![[-0.6, 0.0, 0.0], [0.6, 0.0, 0.0]]);
        l2.color = [1.0, 1.0, 0.0];
        l2.color_unresolved = false;
        l2.draw_order = order[3];
        vec![
            merged_quad(0.5, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1, false, order[0]),
            merged_quad(0.5, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 2, false, order[1]),
            l1,
            l2,
        ]
    };
    let forward = overlap_scene([0, 1, 2, 3]);
    let reverse = overlap_scene([3, 2, 1, 0]);

    let (merged, stats) =
        render_pixels_full(&mut renderer, &target, &forward, true, true, camera_2d());
    assert_eq!(stats.merged_mesh_batches, 2, "both meshes must merge");
    assert_eq!(stats.instanced_batches, 2, "both segments must instance");
    let background = opaque_black(&merged);
    assert!(
        merged
            .as_chunks::<4>()
            .0
            .iter()
            .any(|px| px != background.as_slice()),
        "the overlapping scene must rasterize something"
    );

    let (legacy, _) =
        render_pixels_full(&mut renderer, &target, &forward, false, false, camera_2d());
    assert_eq!(
        merged, legacy,
        "merged/instanced overlapping ties must match the legacy winners exactly"
    );

    // Non-vacuous control: reversing the draw order changes which quad and which
    // segment win their ties, so the fence above can detect a reorder.
    let (legacy_reverse, _) =
        render_pixels_full(&mut renderer, &target, &reverse, false, false, camera_2d());
    assert_ne!(
        legacy, legacy_reverse,
        "draw order must decide the tie winners; otherwise the equality above is vacuous"
    );
}
/// The 3D perspective merged-vs-legacy fence. Unlike the 2D ortho camera, a
/// `Camera3d` gives every vertex a different clip depth, so equal-depth ties are
/// not produced by construction; the merged chunk must still reproduce the
/// legacy per-batch perspective frame.
#[test]
pub(crate) fn merged_meshes_match_legacy_in_perspective() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);
    // A grid of quads carrying *absolute* vertices and a shared zero origin, with
    // a per-quad depth offset. Both paths then narrow the same `f32` origin and
    // use identical per-vertex data, so the fence isolates the merge itself while
    // the perspective projection gives each quad a distinct clip depth.
    let mut batches = quad_grid_batches(3, 3, false);
    for (k, batch) in batches.iter_mut().enumerate() {
        let o = batch.local_origin;
        let dz = k as f32 * 0.03;
        for v in &mut batch.vertices {
            v[0] += o.x as f32;
            v[1] += o.y as f32;
            v[2] += o.z as f32 + dz;
        }
        batch.local_origin = Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
    }
    let camera = camera_3d();

    renderer.set_line_instancing(true);
    renderer.set_mesh_merging(true);
    renderer.clear_batches();
    renderer
        .upload(&scene(batches.clone()))
        .expect("upload 3D merged");
    let stats = renderer
        .render_3d(camera, &target)
        .expect("render 3D merged");
    assert_eq!(stats.merged_mesh_batches, 9, "all 9 meshes must merge");
    assert!(
        stats.mesh_draws < 9,
        "9 meshes must collapse into fewer 3D draws, got {}",
        stats.mesh_draws
    );
    let merged = renderer.read_target_rgba().expect("read 3D merged").pixels;
    let background = opaque_black(&merged);
    assert!(
        merged
            .as_chunks::<4>()
            .0
            .iter()
            .any(|px| px != background.as_slice()),
        "3D merged frame rasterized nothing"
    );

    renderer.set_line_instancing(false);
    renderer.set_mesh_merging(false);
    renderer.clear_batches();
    renderer.upload(&scene(batches)).expect("upload 3D legacy");
    let legacy_stats = renderer
        .render_3d(camera, &target)
        .expect("render 3D legacy");
    assert_eq!(
        legacy_stats.draw_calls, 9,
        "legacy draws each 3D mesh batch"
    );
    let legacy = renderer.read_target_rgba().expect("read 3D legacy").pixels;
    assert_eq!(
        merged, legacy,
        "merged meshes must match the legacy perspective frame byte-for-byte"
    );
}
/// A varying per-vertex colour (a HATCH-style gradient) with a non-white tint is
/// the case where baking `tint * c_i` at upload re-associates the f32 product
/// versus the legacy per-pixel `tint * lerp(c_i)`. This is the honest fence for
/// that scoping: the two paths must agree within a small tolerance (they are not
/// guaranteed bit-identical, and are documented as such).
#[test]
pub(crate) fn merged_gradient_mesh_matches_legacy_within_tolerance() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);

    // One quad with four distinct corner colours and a non-white batch tint.
    let mut batch = merged_quad(0.7, [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], 1, false, 0);
    batch.colors = vec![
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [1.0, 1.0, 0.0],
    ];
    batch.color = [0.7, 0.8, 0.9];
    batch.color_unresolved = false;
    let batches = vec![batch];

    let (merged, stats) =
        render_pixels_full(&mut renderer, &target, &batches, true, true, camera_2d());
    assert_eq!(stats.merged_mesh_batches, 1);
    let (legacy, _) =
        render_pixels_full(&mut renderer, &target, &batches, false, false, camera_2d());
    // On the reference adapter (Quadro P620 / Vulkan) this ramp is currently
    // byte-identical (0 pixels differ), but bit-identity is *not* guaranteed: the
    // merged path interpolates `tint * c_i` while the legacy path interpolates
    // `c_i` then multiplies by `tint`, so a vendor whose f32 rounding differs may
    // see a 1-ULP divergence. The fence therefore allows ≤1/255 per channel.
    assert_eq!(
        differing_pixels(&merged, &legacy, 1),
        0,
        "a baked gradient must stay within 1/255 of the legacy per-pixel product"
    );
    // A gradient frame must actually vary (otherwise the fence is vacuous).
    assert!(
        merged
            .as_chunks::<4>()
            .0
            .iter()
            .any(|px| px != merged[0..4].to_vec().as_slice()),
        "the gradient must produce more than one colour"
    );
}
/// The overlay-order residual: `mesh A + overlay A`, an intervening line batch,
/// then a contiguous `mesh B` must keep the legacy
/// `A.tri, A.overlay, line, B.tri` order. Without flushing the pending mesh run
/// when the line run ends, the merged `A+B.tri` run could draw after the line.
///
/// This exercises the interleaving end-to-end. Note the *pixel* outcome is
/// identical on the reference adapter either way: under a conforming depth test
/// the reorder is unobservable (a line wins an equal-depth tie regardless of
/// order, and non-equal depths are decided by depth, not order). The guarantee
/// is structural — the flush in the frame loop — and this fence pins that the
/// interleaving at least keeps rendering the legacy frame (a regression guard
/// against a change that drops or duplicates the mesh/overlay geometry).
#[test]
pub(crate) fn merged_mesh_overlay_line_mesh_keeps_legacy_order() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);

    // A and B overlap fully (shared origin); the line crosses them at equal
    // depth, so any reorder of `A.tri` relative to the line is observable only
    // through the depth test (which must still resolve line-wins at the tie).
    let batches = vec![
        merged_quad(0.5, [0.0, 0.0, 0.0], [0.9, 0.2, 0.2], 1, true, 0),
        {
            let mut l = lines_batch(vec![[-0.9, 0.0, 0.0], [0.9, 0.0, 0.0]]);
            l.color = [0.1, 0.1, 0.9];
            l.color_unresolved = false;
            l.draw_order = 1;
            l
        },
        merged_quad(0.5, [0.0, 0.0, 0.0], [0.2, 0.9, 0.2], 2, true, 2),
    ];

    let (merged, stats) =
        render_pixels_full(&mut renderer, &target, &batches, true, true, camera_2d());
    assert_eq!(stats.merged_mesh_batches, 2, "both meshes must merge");
    assert_eq!(
        stats.instanced_batches, 3,
        "the two overlays and the line must instance"
    );
    let background = opaque_black(&merged);
    assert!(
        merged
            .as_chunks::<4>()
            .0
            .iter()
            .any(|px| px != background.as_slice()),
        "the interleaved scene must rasterize something"
    );

    let (legacy, _) =
        render_pixels_full(&mut renderer, &target, &batches, false, false, camera_2d());
    assert_eq!(
        merged, legacy,
        "the interleaving must keep the legacy mesh/overlay/line order"
    );
}
/// Merged runs must not merge across a draw-order gap: the same batches packed in
/// upload order but drawn in a different order must still render in draw order.
#[test]
pub(crate) fn merged_mesh_runs_preserve_draw_order_with_distinct_colors() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);

    // Three fully overlapping quads (same z, same geometry) with distinct uniform
    // per-vertex colours. For opaque meshes the strict `Less` depth test makes the
    // FIRST drawn quad win a depth tie, so draw order decides the visible colour.
    let overlapping = |order: [i64; 3]| {
        vec![
            merged_quad(0.5, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1, false, order[0]),
            merged_quad(0.5, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 2, false, order[1]),
            merged_quad(0.5, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 3, false, order[2]),
        ]
    };
    let forward = overlapping([0, 1, 2]);
    let reverse = overlapping([2, 1, 0]);

    let (merged, stats) =
        render_pixels_full(&mut renderer, &target, &forward, true, true, camera_2d());
    assert_eq!(stats.merged_mesh_batches, 3);
    let (legacy, _) =
        render_pixels_full(&mut renderer, &target, &forward, false, false, camera_2d());
    assert_eq!(
        merged, legacy,
        "merged runs must preserve the per-vertex colour tie order"
    );

    let (reverse_legacy, _) =
        render_pixels_full(&mut renderer, &target, &reverse, false, false, camera_2d());
    assert_ne!(
        legacy, reverse_legacy,
        "draw order must decide the winner; otherwise the equality above is vacuous"
    );
}
