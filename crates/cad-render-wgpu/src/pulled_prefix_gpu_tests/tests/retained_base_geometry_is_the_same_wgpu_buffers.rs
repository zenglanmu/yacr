#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn retained_base_geometry_is_the_same_wgpu_buffers_across_repeated_suffix_commits() {
    const WHAT: &str = "retained_base_geometry";
    let Some(gpu) = gpu_or_skip(WHAT) else {
        return;
    };
    if !accelerated_supported(&gpu, WHAT) {
        return;
    }
    let mut renderer = init_accelerated(&gpu, WHAT);
    let target = RenderTarget::new(64, 64);
    let base = base_batches();
    let base_len = base.len();

    // Base commit with no retained prefix: nothing to establish yet.
    commit(&mut renderer, &base, 0);
    assert!(
        renderer.scene.pulled_prefix_checkpoint.is_none(),
        "{WHAT}: a base commit with no prefix must not establish a checkpoint"
    );

    // First suffix commit: the full warm-up that establishes the checkpoint.
    commit(&mut renderer, &suffix_batches(10, 0.75), base_len);
    let checkpoint = renderer
        .scene
        .pulled_prefix_checkpoint
        .clone()
        .expect("the warm-up must establish a checkpoint");
    assert_eq!(checkpoint.retained_batches, base_len, "{WHAT}");
    assert!(
        checkpoint.instance_streams >= 1 && checkpoint.mesh_chunks >= 1,
        "{WHAT}: the fixture must retain resources of BOTH pulled classes (lines={}, meshes={})",
        checkpoint.instance_streams,
        checkpoint.mesh_chunks
    );
    assert!(
        checkpoint.line_segments >= 1 && checkpoint.mesh_segments >= 1,
        "{WHAT}: the warm-up must record base segments of both pulled classes"
    );
    assert_eq!(
        renderer.pulled_prefix_reuses(),
        0,
        "{WHAT}: the warm-up is a full rebuild, not a reuse"
    );
    assert!(renderer.pulled_prefix_rebuilds() >= 1, "{WHAT}");

    // Capture the real base buffers and the chunk tables of the warm-up.
    let base_line = base_line_buffers(&renderer, checkpoint.line_segments);
    let base_mesh = base_mesh_buffers(&renderer, checkpoint.mesh_segments);
    let line_table_before = renderer
        .scene
        .pulled_lines
        .as_ref()
        .expect("line storage")
        .chunk_table
        .clone();
    let mesh_table_before = renderer
        .scene
        .pulled_mesh
        .as_ref()
        .expect("mesh storage")
        .chunk_table
        .clone();
    let streams_after_warmup = renderer.instance_stream_count();
    let chunks_after_warmup = renderer.mesh_chunk_count();

    // Second suffix commit: admitted reuse of the retained base.
    commit(&mut renderer, &suffix_batches(20, -0.75), base_len);
    assert_eq!(
        renderer.pulled_prefix_reuses(),
        1,
        "{WHAT}: the second suffix commit must reuse the retained base"
    );
    assert_eq!(
        renderer.instance_stream_count(),
        streams_after_warmup,
        "{WHAT}: the replaced suffix's streams must be collected, not accumulated"
    );
    assert_eq!(
        renderer.mesh_chunk_count(),
        chunks_after_warmup,
        "{WHAT}: the replaced suffix's mesh chunks must be collected, not accumulated"
    );
    assert_same_line_buffers(&renderer, &base_line, WHAT);
    assert_same_mesh_buffers(&renderer, &base_mesh, WHAT);

    // Identity is discriminating: the chunk table is a *new* buffer every commit,
    // so a same-buffer assertion above cannot be satisfied vacuously.
    assert!(
        renderer
            .scene
            .pulled_lines
            .as_ref()
            .expect("line storage")
            .chunk_table
            != line_table_before,
        "{WHAT}: the line chunk table must be rebuilt (a fresh buffer) on every commit"
    );
    assert!(
        renderer
            .scene
            .pulled_mesh
            .as_ref()
            .expect("mesh storage")
            .chunk_table
            != mesh_table_before,
        "{WHAT}: the mesh chunk table must be rebuilt (a fresh buffer) on every commit"
    );

    // The new suffix is fresh geometry, never one of the retained base buffers.
    let all_line_after_reuse = line_buffers(&renderer);
    assert!(
        all_line_after_reuse.len() > base_line.len(),
        "{WHAT}: the reuse must still build a suffix segment"
    );
    let suffix_line = &all_line_after_reuse[base_line.len()..];
    assert!(
        all_distinct(suffix_line, &base_line),
        "{WHAT}: the rebuilt suffix must use fresh buffers, distinct from the retained base"
    );
    let all_mesh_after_reuse = mesh_buffers(&renderer);
    let suffix_mesh = &all_mesh_after_reuse[base_mesh.len()..];
    assert!(
        suffix_mesh
            .iter()
            .all(|suffix| base_mesh.iter().all(|base| suffix != base)),
        "{WHAT}: the rebuilt mesh suffix must use fresh buffers, distinct from the retained base"
    );

    // Repeat: the base identity never changes and the resident resources stay
    // bounded (the previous suffix is collected every time).
    let streams_after_reuse = renderer.instance_stream_count();
    let chunks_after_reuse = renderer.mesh_chunk_count();
    let line_segments_after_reuse = renderer.pulled_line_segment_count();
    let mesh_segments_after_reuse = renderer.pulled_mesh_segment_count();
    for (index, y) in [0.85_f32, -0.45, 0.45].into_iter().enumerate() {
        commit(
            &mut renderer,
            &suffix_batches(30 + (index as u128) * 2, y),
            base_len,
        );
        assert_eq!(
            renderer.pulled_prefix_reuses(),
            2 + index as u64,
            "{WHAT}: repeat {index} must reuse the retained base again"
        );
        assert_eq!(
            renderer.instance_stream_count(),
            streams_after_reuse,
            "{WHAT}: repeat {index} must not accumulate instance streams"
        );
        assert_eq!(
            renderer.mesh_chunk_count(),
            chunks_after_reuse,
            "{WHAT}: repeat {index} must not accumulate mesh chunks"
        );
        assert_eq!(
            renderer.pulled_line_segment_count(),
            line_segments_after_reuse,
            "{WHAT}: repeat {index} must not accumulate pulled line segments"
        );
        assert_eq!(
            renderer.pulled_mesh_segment_count(),
            mesh_segments_after_reuse,
            "{WHAT}: repeat {index} must not accumulate pulled mesh segments"
        );
        assert_same_line_buffers(&renderer, &base_line, WHAT);
        assert_same_mesh_buffers(&renderer, &base_mesh, WHAT);
    }

    // The retained base still submits and draws after all the reuse commits.
    assert_draws_and_picks(&mut renderer, &target, WHAT);
}

// ---------------------------------------------------------------------------
// 2. `clear_batches` invalidates, so the next commit is a full warm-up
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn clear_batches_forces_the_next_commit_to_be_a_full_warmup() {
    const WHAT: &str = "clear_invalidates";
    let Some(gpu) = gpu_or_skip(WHAT) else {
        return;
    };
    if !accelerated_supported(&gpu, WHAT) {
        return;
    }
    let mut renderer = init_accelerated(&gpu, WHAT);
    let base = base_batches();
    let base_len = base.len();

    commit(&mut renderer, &base, 0);
    commit(&mut renderer, &suffix_batches(10, 0.75), base_len);
    assert!(
        renderer.scene.pulled_prefix_checkpoint.is_some(),
        "{WHAT}: the warm-up must establish a checkpoint"
    );
    let epoch_before = renderer.scene.pulled_cache_epoch;

    renderer.clear_batches();
    assert!(
        renderer.scene.pulled_prefix_checkpoint.is_none(),
        "{WHAT}: clear_batches must invalidate the retained prefix"
    );
    assert!(
        renderer.scene.pulled_cache_epoch > epoch_before,
        "{WHAT}: clear_batches must bump the pulled cache epoch"
    );
    assert!(
        renderer.scene.pulled_lines.is_none() && renderer.scene.pulled_mesh.is_none(),
        "{WHAT}: clear_batches must drop the pulled storage"
    );

    // A commit after the clear cannot reuse anything: the checkpoint is gone.
    commit(&mut renderer, &base, 0);
    assert_eq!(
        renderer.pulled_prefix_reuses(),
        0,
        "{WHAT}: no commit after clear_batches may count a reuse"
    );
    assert!(
        renderer.scene.pulled_prefix_checkpoint.is_none(),
        "{WHAT}: a prefix-less commit must not establish a checkpoint"
    );

    // The first prefix-bearing commit after the clear is a full warm-up again.
    let rebuilds_before = renderer.pulled_prefix_rebuilds();
    commit(&mut renderer, &suffix_batches(20, -0.75), base_len);
    assert_eq!(
        renderer.pulled_prefix_reuses(),
        0,
        "{WHAT}: the post-clear suffix commit must be a full rebuild, not a reuse"
    );
    assert!(
        renderer.pulled_prefix_rebuilds() > rebuilds_before,
        "{WHAT}: the post-clear suffix commit must re-establish the checkpoint"
    );
    assert!(
        renderer.scene.pulled_prefix_checkpoint.is_some(),
        "{WHAT}: a fresh checkpoint must be established after the full warm-up"
    );

    // ...and only the commit after that reuses.
    commit(&mut renderer, &suffix_batches(30, 0.45), base_len);
    assert_eq!(
        renderer.pulled_prefix_reuses(),
        1,
        "{WHAT}: the commit after the post-clear warm-up is the first that may reuse"
    );
}

// ---------------------------------------------------------------------------
// 3. Device recovery: documented `rebuild_device` teardown + host re-attach
//    (stale uploads rejected, new generation/device rebuilds, draws + picks)
// ---------------------------------------------------------------------------
