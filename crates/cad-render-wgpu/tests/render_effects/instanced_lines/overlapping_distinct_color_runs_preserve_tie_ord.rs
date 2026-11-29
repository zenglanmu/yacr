#![allow(unused_imports, unused_macros)]
use super::*;

/// Overlapping segments with DISTINCT colours must coalesce into one run that
/// preserves the tie order. The coalesced instanced frame must equal the legacy
/// frame where the same segments are drawn separately; a reversed draw order is a
/// non-vacuous control that must differ, so the fence can detect a reorder.
#[test]
pub(crate) fn overlapping_distinct_color_runs_preserve_tie_order() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);
    let geometry = vec![[-0.9, 0.0, 0.0], [0.9, 0.0, 0.0]];
    let two_overlapping = |first: [f32; 3], second: [f32; 3]| {
        let mut a = lines_batch(geometry.clone());
        a.color = first;
        a.color_unresolved = false;
        a.draw_order = 0;
        let mut b = lines_batch(geometry.clone());
        b.color = second;
        b.color_unresolved = false;
        b.draw_order = 1;
        vec![a, b]
    };
    let forward = two_overlapping([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let reverse = two_overlapping([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);

    let (instanced, stats) = render_pixels(&mut renderer, &target, &forward, true, camera_2d());
    assert_eq!(
        stats.instanced_batches, 2,
        "both overlapping segments convert"
    );
    assert_eq!(
        stats.instanced_draws, 1,
        "the two overlapping segments coalesce into one run"
    );
    let (legacy, _) = render_pixels(&mut renderer, &target, &forward, false, camera_2d());
    assert_eq!(
        instanced, legacy,
        "coalescing distinct-colour overlapping segments must preserve the tie order"
    );

    let (reverse_legacy, _) = render_pixels(&mut renderer, &target, &reverse, false, camera_2d());
    assert_ne!(
        legacy, reverse_legacy,
        "draw order must decide the winner; otherwise the equality above is vacuous"
    );
}
/// Runs must not merge across a draw-order gap. Three segments are packed in
/// upload order but drawn in a different order (non-monotonic `draw_order`), so
/// their instance slices are only partly adjacent in draw order; the gap must
/// force a second coalesced draw, and the frame must still equal the legacy path.
#[test]
pub(crate) fn non_monotonic_draw_order_does_not_merge_runs_across_the_gap() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);
    let mut a = lines_batch(vec![[-0.9, -0.6, 0.0], [-0.2, -0.6, 0.0]]);
    a.draw_order = 2;
    let mut b = lines_batch(vec![[-0.9, 0.0, 0.0], [-0.2, 0.0, 0.0]]);
    b.draw_order = 0;
    let mut c = lines_batch(vec![[-0.9, 0.6, 0.0], [-0.2, 0.6, 0.0]]);
    c.draw_order = 1;
    // Upload order a, b, c; draw order b, c, a -> slices (1,2), (2,3), (0,1).
    let batches = vec![a, b, c];

    let (instanced, stats) = render_pixels(&mut renderer, &target, &batches, true, camera_2d());
    assert_eq!(stats.instanced_batches, 3);
    assert_eq!(
        stats.instanced_draws, 2,
        "the draw-order gap must split the run into (b,c) + (a), not merge all three"
    );
    let (legacy, _) = render_pixels(&mut renderer, &target, &batches, false, camera_2d());
    assert_eq!(instanced, legacy, "draw order must be preserved end to end");
}
/// A single batch larger than the injected per-stream cap is split across several
/// streams: no segment is lost, no empty stream is created and the frame matches
/// the legacy path.
#[test]
pub(crate) fn a_batch_beyond_the_stream_cap_splits_without_loss() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);
    renderer.set_max_instances_per_stream(3);
    // One batch of 8 disjoint segments (> cap 3): 3 + 3 + 2.
    let mut vertices = Vec::new();
    for i in 0..8 {
        let x = -0.9 + i as f32 * 0.22;
        vertices.push([x, 0.3, 0.0]);
        vertices.push([x + 0.12, 0.45, 0.0]);
    }
    let batches = vec![lines_batch(vertices)];
    let (instanced, stats) = render_pixels(&mut renderer, &target, &batches, true, camera_2d());
    assert_eq!(renderer.instance_segment_count(), 8, "no segment lost");
    assert_eq!(
        renderer.instance_stream_count(),
        3,
        "ceil(8 / 3) streams, and none of them empty"
    );
    assert_eq!(stats.instanced_batches, 1);
    assert_eq!(
        stats.instanced_draws, 3,
        "one coalesced draw per split piece"
    );
    let (legacy, _) = render_pixels(&mut renderer, &target, &batches, false, camera_2d());
    assert_eq!(instanced, legacy, "splitting must not change the frame");
}
/// Incremental `keep_prefix` commit plus stream GC must keep converted batches'
/// stream references valid through renumbering, and render exactly like the
/// equivalent batches uploaded in one go.
#[test]
pub(crate) fn incremental_commit_and_gc_renumber_converted_batches() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);
    renderer.set_line_instancing(true);
    renderer.clear_batches();

    // Three base batches (one stream), a two-batch overlay A (second stream),
    // then overlay B replaces A (keep_prefix = 3), dropping A's stream. The
    // overlay sits at a different y so it is visibly distinct from the base.
    let base = || grid_line_batches(1, 3);
    let overlay = |count: usize| -> Vec<RenderBatch> {
        (0..count)
            .map(|k| {
                let x = -0.9 + k as f32 * 0.22;
                lines_batch(vec![[x, -0.3, 0.0], [x + 0.12, -0.15, 0.0]])
            })
            .collect()
    };
    renderer.upload(&scene(base())).expect("upload base");
    assert_eq!(renderer.instance_stream_count(), 1);
    let staged = renderer
        .prepare_upload(&scene(overlay(2)))
        .expect("stage overlay A");
    renderer.commit_upload(staged, 3).expect("commit overlay A");
    assert_eq!(renderer.batch_count(), 5);
    assert_eq!(renderer.instance_stream_count(), 2);
    let staged = renderer
        .prepare_upload(&scene(overlay(1)))
        .expect("stage overlay B");
    renderer.commit_upload(staged, 3).expect("commit overlay B");
    assert_eq!(renderer.batch_count(), 4, "overlay A's batch is replaced");
    assert_eq!(
        renderer.instance_stream_count(),
        2,
        "overlay A's stream is collected and the survivors renumbered"
    );
    assert_eq!(renderer.instance_segment_count(), 4, "3 base + 1 overlay");

    // The same batches uploaded in one go render identically.
    let expected = render_pixels(
        &mut renderer,
        &target,
        &{
            let mut all = base();
            all.extend(overlay(1));
            all
        },
        true,
        camera_2d(),
    )
    .0;

    // Rebuild the incremental sequence and compare.
    renderer.clear_batches();
    renderer.upload(&scene(base())).expect("upload base");
    let staged = renderer
        .prepare_upload(&scene(overlay(2)))
        .expect("stage overlay A");
    renderer.commit_upload(staged, 3).expect("commit overlay A");
    let staged = renderer
        .prepare_upload(&scene(overlay(1)))
        .expect("stage overlay B");
    renderer.commit_upload(staged, 3).expect("commit overlay B");
    renderer
        .render(camera_2d(), &target)
        .expect("render incremental scene");
    let incremental = renderer
        .read_target_rgba()
        .expect("read incremental")
        .pixels;
    assert_eq!(
        incremental, expected,
        "GC renumbering must not change the rendered frame"
    );
}
/// Perspective (3D) line batches go through the instanced gate too; the instanced
/// frame must match the legacy perspective frame byte-for-byte (the f32
/// `translate_left` origin path).
#[test]
pub(crate) fn instanced_lines_match_legacy_in_perspective() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);
    let batches = vec![
        lines_batch(vec![[-0.8, -0.8, 0.0], [0.8, -0.8, 0.0]]),
        lines_batch(vec![[-0.8, 0.8, 0.0], [0.8, 0.8, 0.0]]),
    ];
    let camera = Camera3d {
        eye: Point3 {
            x: 0.0,
            y: 0.0,
            z: 4.0,
        },
        target: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        up: Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        fov_y: std::f64::consts::FRAC_PI_4,
        near: 0.1,
        far: 100.0,
    };

    renderer.set_line_instancing(true);
    renderer.clear_batches();
    renderer.upload(&scene(batches.clone())).expect("upload 3D");
    let stats = renderer
        .render_3d(camera, &target)
        .expect("render 3D instanced");
    assert_eq!(stats.instanced_batches, 2, "3D line batches convert");
    let instanced = renderer
        .read_target_rgba()
        .expect("read 3D instanced")
        .pixels;
    assert!(
        instanced
            .as_chunks::<4>()
            .0
            .iter()
            .any(|px| px != opaque_black(&instanced).as_slice()),
        "3D instanced frame rasterized nothing"
    );

    renderer.set_line_instancing(false);
    renderer.clear_batches();
    renderer.upload(&scene(batches)).expect("upload 3D legacy");
    renderer
        .render_3d(camera, &target)
        .expect("render 3D legacy");
    let legacy = renderer.read_target_rgba().expect("read 3D legacy").pixels;
    assert_eq!(
        instanced, legacy,
        "instanced 3D line batches must match the legacy perspective path"
    );
}
/// Flat-merged mesh runs must be byte-identical to the legacy per-batch mesh
/// path: the concatenated chunk reproduces the individual draws exactly (baked
/// tint, per-vertex colour, same order). A non-vacuous control (a different
/// frame) proves the fence can detect a change.
#[test]
pub(crate) fn merged_meshes_match_legacy_pixels() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);
    let batches = quad_grid_batches(6, 6, false);

    let (merged, stats) =
        render_pixels_full(&mut renderer, &target, &batches, true, true, camera_2d());
    assert!(
        renderer.mesh_chunk_count() >= 1,
        "the mesh batches must convert to merged chunks"
    );
    assert_eq!(
        stats.merged_mesh_batches, 36,
        "every mesh batch must be drawn through the merged path"
    );
    assert!(
        stats.mesh_draws < 36,
        "36 batches must collapse into fewer merged draws, got {}",
        stats.mesh_draws
    );
    let background = opaque_black(&merged);
    assert!(
        merged
            .as_chunks::<4>()
            .0
            .iter()
            .any(|px| px != background.as_slice()),
        "merged mesh frame rasterized nothing"
    );

    let (legacy, legacy_stats) =
        render_pixels_full(&mut renderer, &target, &batches, false, false, camera_2d());
    assert_eq!(legacy_stats.draw_calls, 36, "legacy draws each mesh batch");
    assert_eq!(
        merged, legacy,
        "merged mesh runs must be byte-identical to the legacy per-batch path"
    );

    // Non-vacuous control: moving one quad changes the frame.
    let mut moved = batches.clone();
    moved[0].local_origin.x += 0.05;
    let (changed, _) = render_pixels_full(&mut renderer, &target, &moved, true, true, camera_2d());
    assert_ne!(merged, changed, "the fence must be able to detect a change");
}
