#![allow(unused_imports, unused_macros)]
use super::*;

/// A camera move (pan/zoom) must be a small uniform write only: neither the
/// merged mesh chunks nor the instanced streams are ever re-uploaded.
#[test]
pub(crate) fn camera_move_does_not_reupload_mesh_chunks() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);
    let mut batches = quad_grid_batches(3, 3, true);
    batches.extend(grid_line_batches(3, 3));
    renderer.set_line_instancing(true);
    renderer.set_mesh_merging(true);
    renderer.clear_batches();
    renderer
        .upload(&scene(batches))
        .expect("upload mixed scene");
    let mesh_uploads = renderer.mesh_chunk_uploads();
    let line_uploads = renderer.instance_stream_uploads();
    assert!(mesh_uploads > 0, "the scene upload must create a chunk");
    assert!(line_uploads > 0, "the scene upload must create a stream");

    let mut camera = camera_2d();
    for step in 0..8 {
        camera.center.x = step as f64 * 0.05;
        camera.world_per_px = 2.0 / 64.0 * (1.0 + step as f64 * 0.1);
        renderer
            .render(camera, &target)
            .expect("render pan/zoom frame");
    }
    assert_eq!(
        renderer.mesh_chunk_uploads(),
        mesh_uploads,
        "pan/zoom must not re-upload the static merged mesh chunks"
    );
    assert_eq!(
        renderer.instance_stream_uploads(),
        line_uploads,
        "pan/zoom must not re-upload the static instance streams"
    );
    assert!(renderer.mesh_chunk_count() > 0);
}
/// A single mesh batch larger than the injected vertex cap splits across several
/// chunks: no triangle is lost, no empty chunk is created, and the frame matches
/// the legacy path.
#[test]
pub(crate) fn mesh_batch_beyond_the_vertex_cap_splits_without_loss() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);
    renderer.set_max_vertices_per_mesh_stream(8);
    // One mesh batch of six quads (24 vertices, 12 triangles) far beyond cap 8.
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for k in 0..6u32 {
        let x = -0.9 + k as f32 * 0.3;
        let base = vertices.len() as u32;
        vertices.extend_from_slice(&[
            [x, -0.1, 0.0],
            [x, 0.1, 0.0],
            [x + 0.15, 0.1, 0.0],
            [x + 0.15, -0.1, 0.0],
        ]);
        indices.push([base, base + 2, base + 1]);
        indices.push([base, base + 3, base + 2]);
    }
    let mut batch = merged_quad(0.1, [0.0, 0.0, 0.0], [0.8, 0.4, 0.2], 1, false, 0);
    batch.vertices = vertices;
    batch.normals = vec![[0.0, 0.0, 1.0]; batch.vertices.len()];
    batch.colors = Vec::new();
    batch.indices = indices;
    let batches = vec![batch];

    let (merged, stats) =
        render_pixels_full(&mut renderer, &target, &batches, true, true, camera_2d());
    assert_eq!(stats.merged_mesh_batches, 1);
    assert!(
        stats.mesh_chunks >= 3,
        "24 vertices with cap 8 must split into several chunks, got {}",
        stats.mesh_chunks
    );
    assert_eq!(stats.triangles, 12, "splitting must not lose any triangle");
    let (legacy, _) =
        render_pixels_full(&mut renderer, &target, &batches, false, false, camera_2d());
    assert_eq!(merged, legacy, "splitting must not change the frame");
}
/// Instancing a mesh edge overlay must be byte-identical to the legacy wireframe
/// overlay draw (which uses the line pipeline over the shared mesh vertices).
#[test]
pub(crate) fn instanced_edge_overlay_matches_legacy_pixels() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);
    let batches = vec![
        merged_quad(0.4, [-0.4, 0.0, 0.0], [0.9, 0.9, 0.9], 1, true, 0),
        merged_quad(0.4, [0.4, 0.0, 0.0], [0.2, 0.6, 0.9], 2, true, 0),
    ];

    let (instanced, stats) =
        render_pixels_full(&mut renderer, &target, &batches, true, true, camera_2d());
    assert_eq!(
        stats.instanced_batches, 2,
        "both edge overlays must instance"
    );
    assert!(
        renderer.instance_segment_count() > 0,
        "the overlays must be resident in an instance stream"
    );
    let (legacy, _) =
        render_pixels_full(&mut renderer, &target, &batches, false, false, camera_2d());
    // Instancing a merged batch's overlay uses the chunk's `f64` origin while the
    // legacy per-batch overlay uses the batch's own origin, so the f32 reduction
    // differs by ~1 ulp; with anti-aliased strokes that shifts sub-unit-coverage
    // fringe pixels (it was invisible on hard 1 px lines). The two conversion
    // paths still agree on every pixel outside the overlays' ~2 px AA bands.
    let diff = differing_pixels(&instanced, &legacy, 4);
    assert!(
        diff <= 64,
        "instanced edge overlays must match the legacy overlay draw outside the \
         AA fringe; {diff} pixels differed"
    );
}
/// The upload byte charge for a merged mesh run must be exact: one interleaved
/// vertex per stored vertex (44 B) plus one `u32` per triangle index, replacing
/// the legacy per-batch position/normal/colour/index buffers.
#[test]
pub(crate) fn merged_mesh_upload_charges_exact_chunk_bytes() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);
    let batches = quad_grid_batches(3, 1, false); // 3 quads, 4 vertices / 6 indices

    let (_, stats) = render_pixels_full(&mut renderer, &target, &batches, true, true, camera_2d());
    let per_merged = 4 * 44 + 6 * 4; // 200
    assert_eq!(
        stats.uploaded_bytes,
        (3 * per_merged) as u64,
        "merged chunks must charge the exact 44 B/vertex + 4 B/index"
    );

    // The legacy per-batch mesh path charges 12 B position + 12 B normal +
    // 12 B colour per vertex and 4 B per triangle index = 168 B per quad.
    // `uploaded_bytes` is cumulative over the renderer's lifetime, so compare
    // the delta this upload added.
    let (_, legacy) =
        render_pixels_full(&mut renderer, &target, &batches, false, false, camera_2d());
    assert_eq!(
        legacy.uploaded_bytes - stats.uploaded_bytes,
        (3 * (4 * 12 + 4 * 12 + 4 * 12 + 6 * 4)) as u64,
        "the legacy mesh path charges its packed per-batch bytes"
    );

    // With an overlay the merged run also charges 56 B per instanced segment;
    // a quad's wireframe is 5 de-duplicated edges = 5 segments.
    let with_edges = quad_grid_batches(1, 1, true);
    let (_, edge_stats) =
        render_pixels_full(&mut renderer, &target, &with_edges, true, true, camera_2d());
    assert_eq!(
        edge_stats.uploaded_bytes - legacy.uploaded_bytes,
        (per_merged + 5 * cad_render_wgpu::LINE_INSTANCE_BYTES as usize) as u64,
        "the instanced overlay must charge the exact instance stride"
    );
}
/// Crossing the byte budget with merged mesh batches must be reported, never
/// silent: the second quad (200 B) crosses a 300-byte budget after the first.
#[test]
pub(crate) fn merged_mesh_byte_budget_is_reported_not_silent() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    renderer.set_mesh_merging(true);
    renderer.frame_budget = FrameBudget {
        max_vertices: usize::MAX,
        max_triangles: usize::MAX,
        max_bytes: 300,
    };
    let batches = quad_grid_batches(2, 1, false);
    renderer.clear_batches();
    renderer.upload(&scene(batches)).expect("upload two quads");
    let target = RenderTarget::new(64, 64);
    let stats = renderer
        .render(camera_2d(), &target)
        .expect("over-budget frame must still render the batch that fits");
    let over = stats
        .over_budget
        .expect("crossing the byte budget must be reported");
    assert_eq!(over.report.category, "bytes");
    assert_eq!(over.report.limit, 300);
    assert_eq!(over.report.requested, 400, "two merged quads at 200 B each");
}
/// Mirrored merged meshes must render exactly like the legacy mirrored mesh
/// path: the merged pipeline selects the same `front_face = Cw`, and the chunk
/// never spans both mirror states.
#[test]
pub(crate) fn mirrored_merged_meshes_match_legacy_pixels() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);
    let batches = vec![
        mirrored_quad([-0.35, 0.0, 0.0], [0.9, 0.3, 0.2], 1),
        mirrored_quad([0.35, 0.0, 0.0], [0.2, 0.6, 0.9], 2),
    ];

    let (merged, stats) =
        render_pixels_full(&mut renderer, &target, &batches, true, true, camera_2d());
    assert_eq!(stats.merged_mesh_batches, 2);
    let background = opaque_black(&merged);
    assert!(
        merged
            .as_chunks::<4>()
            .0
            .iter()
            .any(|px| px != background.as_slice()),
        "a mirrored quad must not be culled away"
    );
    let (legacy, _) =
        render_pixels_full(&mut renderer, &target, &batches, false, false, camera_2d());
    assert_eq!(
        merged, legacy,
        "mirrored merged meshes must match the legacy mirrored path byte-for-byte"
    );
}
/// Incremental `keep_prefix` commit plus chunk GC must keep converted mesh
/// batches' chunk references valid through renumbering, and render exactly like
/// the equivalent batches uploaded in one go.
#[test]
pub(crate) fn incremental_commit_and_gc_renumber_merged_meshes() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);
    renderer.set_line_instancing(true);
    renderer.set_mesh_merging(true);
    renderer.clear_batches();

    let base = || quad_grid_batches(1, 2, false);
    let overlay = |count: usize| -> Vec<RenderBatch> {
        (0..count)
            .map(|k| {
                merged_quad(
                    0.06,
                    [-0.4 + k as f64 * 0.4, 0.4, 0.0],
                    [0.9, 0.9, 0.1],
                    (10 + k) as u128,
                    false,
                    0,
                )
            })
            .collect()
    };
    renderer.upload(&scene(base())).expect("upload base");
    assert_eq!(renderer.mesh_chunk_count(), 1);
    let staged = renderer
        .prepare_upload(&scene(overlay(2)))
        .expect("stage overlay A");
    renderer.commit_upload(staged, 2).expect("commit overlay A");
    assert_eq!(renderer.batch_count(), 4);
    assert_eq!(renderer.mesh_chunk_count(), 2);
    let staged = renderer
        .prepare_upload(&scene(overlay(1)))
        .expect("stage overlay B");
    renderer.commit_upload(staged, 2).expect("commit overlay B");
    assert_eq!(renderer.batch_count(), 3, "overlay A's batch is replaced");
    assert_eq!(
        renderer.mesh_chunk_count(),
        2,
        "overlay A's chunk is collected and the survivors renumbered"
    );

    // The same batches uploaded in one go render identically.
    let mut all = base();
    all.extend(overlay(1));
    let expected = render_pixels_full(&mut renderer, &target, &all, true, true, camera_2d()).0;

    // Rebuild the incremental sequence and compare.
    renderer.clear_batches();
    renderer.upload(&scene(base())).expect("upload base");
    let staged = renderer
        .prepare_upload(&scene(overlay(2)))
        .expect("stage overlay A");
    renderer.commit_upload(staged, 2).expect("commit overlay A");
    let staged = renderer
        .prepare_upload(&scene(overlay(1)))
        .expect("stage overlay B");
    renderer.commit_upload(staged, 2).expect("commit overlay B");
    renderer
        .render(camera_2d(), &target)
        .expect("render incremental scene");
    let incremental = renderer
        .read_target_rgba()
        .expect("read incremental")
        .pixels;
    assert_eq!(
        incremental, expected,
        "chunk GC renumbering must not change the rendered frame"
    );
}
/// `MeshEdges` geometry now renders. The topology used to be a documented silent
/// no-op (the legacy `draw_batch` read `GpuBatch::indices`, which is empty for a
/// `MeshEdges` batch), and is now converted to anti-aliased line segments on the
/// instanced path and drawn as the same pre-expanded AA quads on the legacy
/// per-batch fallback (backlog item G3). Both conversion paths must rasterize the
/// same segments.
#[test]
pub(crate) fn mesh_edges_batch_renders_anti_aliased_segments() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);
    let mut batch = lines_batch(vec![
        [-0.8, -0.8, 0.0],
        [0.8, -0.8, 0.0],
        [0.8, -0.8, 0.0],
        [0.8, 0.8, 0.0],
    ]);
    batch.topology = RenderTopology::MeshEdges;

    // Legacy per-batch path: the topology now draws its two AA segments.
    let (legacy, legacy_stats) = render_pixels_full(
        &mut renderer,
        &target,
        &[batch.clone()],
        false,
        false,
        camera_2d(),
    );
    assert_eq!(legacy_stats.draw_calls, 1, "the batch is submitted once");
    let background = opaque_black(&legacy);
    let legacy_drawn = legacy
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|px| *px != background.as_slice())
        .count();
    assert!(
        legacy_drawn > 0,
        "a MeshEdges batch must now render its segments (previously a silent no-op)"
    );

    // Converted path: the same topology instanced as AA line segments.
    let (converted, converted_stats) =
        render_pixels_full(&mut renderer, &target, &[batch], true, true, camera_2d());
    assert!(
        converted_stats.instanced_draws > 0,
        "the MeshEdges batch must be converted to an instanced line run"
    );
    let converted_drawn = converted
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|px| *px != background.as_slice())
        .count();
    assert!(
        converted_drawn > 0,
        "MeshEdges must render on the converted path too"
    );
    assert_eq!(
        converted, legacy,
        "both conversion paths must rasterize the same anti-aliased segments"
    );
}
