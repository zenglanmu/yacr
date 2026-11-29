#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn accelerated_overwrite_updates_the_mirror_and_the_pulled_records_together() {
    let Some(gpu) = gpu_or_skip("accelerated overwrite") else {
        return;
    };
    let mut renderer = init(&gpu, true, "accelerated overwrite");
    renderer.set_mesh_merging(false);
    commit(&mut renderer, &[line_batch(1, -0.5), line_batch(2, 0.25)]);
    render(&mut renderer);
    assert!(
        renderer.scene.pulled_lines.is_some(),
        "the accelerated tier must build the pulled line storage"
    );
    let record_count = renderer.pulled_line_instance_count();
    let key = renderer.pick_key_for_batch(0).unwrap();
    let run = renderer.scene.batches[0].instanced[0];
    assert_eq!(
        renderer.scene.pulled_lines.as_ref().unwrap().segments[0].instance_count,
        record_count,
        "one pulled segment covers the whole scene"
    );

    renderer
        .overwrite_batch(0, &line_batch(1, 0.5))
        .expect("a same-shape accelerated batch overwrites in place");

    // The CPU mirror is what a later pushed rebuild re-encodes.
    let stream = &renderer.scene.instance_streams[run.stream as usize];
    let first = (stream.base + run.offset) as usize;
    assert_eq!(
        stream.pulled_instances[first].p0_width[1], 0.5,
        "the stream mirror holds the moved y"
    );
    assert_eq!(
        stream.pulled_instances[first].id_flags[0], key,
        "the mirrored instance keeps the pick key"
    );
    assert_eq!(
        renderer.pulled_line_instance_count(),
        record_count,
        "the pulled record count is unchanged"
    );
    render(&mut renderer);
    assert!(
        max_channel(&renderer, 32, row_of(0.5)) > 40,
        "the accelerated draw shows the moved line"
    );
}
#[test]
pub(crate) fn accelerated_overwrite_resolves_the_record_range_in_a_later_pulled_segment() {
    let Some(gpu) = gpu_or_skip("multi-segment pulled overwrite") else {
        return;
    };
    let mut renderer = init(&gpu, true, "multi-segment pulled overwrite");
    // One stream per pulled segment, and two spatially separate streams, so the
    // second batch's records start at whole-scene record index 1.
    renderer.set_pulled_line_segment_elems_override(Some(1));
    let mut far = line_batch(2, 0.0);
    // Beyond 2x `MAX_STREAM_RADIUS`, so the two batches cannot share a chunk
    // (a union box would exceed the radius) and each gets its own stream.
    far.local_origin = Point3 {
        x: 0.0,
        y: 20_000.0,
        z: 0.0,
    };
    commit(&mut renderer, &[line_batch(1, -0.5), far.clone()]);
    render(&mut renderer);
    assert!(
        renderer.scene.pulled_lines.is_some(),
        "the pulled class is live"
    );
    assert_eq!(
        renderer.pulled_line_segment_count(),
        2,
        "one stream per segment makes the second batch live in a later segment"
    );
    let run = renderer.scene.batches[1].instanced[0];
    assert_eq!(run.stream, 1, "the far batch is the second stream");

    let mut moved = far;
    moved.vertices = vec![[-0.9, 0.25, 0.0], [0.9, 0.25, 0.0]];
    renderer
        .overwrite_batch(1, &moved)
        .expect("a far batch re-packs against its own stream origin");
    assert_eq!(
        renderer.scene.instance_streams[1].pulled_instances[0].p0_width[1], 0.25,
        "the second stream's mirror holds the moved y"
    );
    render(&mut renderer);
    // If the record index resolved to 0 (the first segment) the first batch's
    // record would have been clobbered with this batch's 0.25. Neither may happen.
    assert!(
        max_channel(&renderer, 32, row_of(-0.5)) > 40,
        "the first segment's geometry is untouched"
    );
    assert_eq!(
        max_channel(&renderer, 32, row_of(0.25)),
        0,
        "nothing was written into the first segment's record"
    );
}
#[test]
pub(crate) fn every_refusal_gate_names_its_reason_and_writes_nothing() {
    let Some(gpu) = gpu_or_skip("overwrite refusals") else {
        return;
    };
    // No device at all.
    let mut detached = Renderer::default();
    assert_eq!(
        detached.overwrite_batch(0, &line_batch(1, 0.0)),
        Err(crate::BatchOverwriteRefusal::NotInitialized)
    );

    // Legacy line batch for the shape/count gates.
    let mut renderer = init(&gpu, false, "overwrite refusals");
    renderer.set_line_instancing(false);
    renderer.set_mesh_merging(false);
    commit(&mut renderer, &[line_batch(1, -0.5)]);
    assert_eq!(
        renderer.overwrite_batch(9, &line_batch(1, 0.0)),
        Err(crate::BatchOverwriteRefusal::OutOfRange {
            index: 9,
            batches: 1
        }),
        "an out-of-range index is a refusal, not an append"
    );
    assert_eq!(
        renderer.overwrite_batch(0, &quad_mesh(1, 0.25)),
        Err(crate::BatchOverwriteRefusal::TopologyChanged)
    );
    let mut four_vertices = line_batch(1, 0.0);
    four_vertices.vertices = vec![
        [-0.9, 0.0, 0.0],
        [0.9, 0.0, 0.0],
        [-0.9, 0.2, 0.0],
        [0.9, 0.2, 0.0],
    ];
    assert_eq!(
        renderer.overwrite_batch(0, &four_vertices),
        Err(crate::BatchOverwriteRefusal::VertexCountChanged {
            existing: 2,
            rebuilt: 4
        })
    );
    let mut transparent = line_batch(1, 0.0);
    transparent.alpha = 0.5;
    assert_eq!(
        renderer.overwrite_batch(0, &transparent),
        Err(crate::BatchOverwriteRefusal::AlphaClassChanged)
    );
    let mut reordered = line_batch(1, 0.0);
    reordered.draw_order = 99;
    assert_eq!(
        renderer.overwrite_batch(0, &reordered),
        Err(crate::BatchOverwriteRefusal::DrawOrderChanged)
    );
    let mut mirrored = line_batch(1, 0.0);
    mirrored.mirrored = true;
    assert_eq!(
        renderer.overwrite_batch(0, &mirrored),
        Err(crate::BatchOverwriteRefusal::MirroredChanged)
    );
    assert_eq!(
        renderer.batch_overwrites(),
        0,
        "no refused call may count as an overwrite"
    );

    // Instanced batch for the run-list and origin gates.
    let mut instanced = init(&gpu, false, "overwrite refusals");
    commit(&mut instanced, &[line_batch(1, -0.5), line_batch(2, 0.25)]);
    instanced.scene.batches[0].instanced[0].count += 1;
    assert_eq!(
        instanced.overwrite_batch(0, &line_batch(1, 0.5)),
        Err(crate::BatchOverwriteRefusal::RunListChanged),
        "a run list that no longer covers the batch is refused"
    );
    let mut far = init(&gpu, false, "overwrite refusals");
    commit(&mut far, &[line_batch(1, -0.5), line_batch(2, 0.25)]);
    let mut far_away = line_batch(1, 0.5);
    far_away.vertices = vec![[-0.9, 9000.0, 0.0], [0.9, 9000.0, 0.0]];
    assert_eq!(
        far.overwrite_batch(0, &far_away),
        Err(crate::BatchOverwriteRefusal::StreamOriginChanged),
        "a move past the stream radius would need a different origin"
    );

    // Merged mesh.
    let mut merged = init(&gpu, false, "overwrite refusals");
    merged.set_mesh_merging(true);
    commit(&mut merged, &[quad_mesh(1, 0.25)]);
    assert!(
        !merged.scene.batches[0].mesh_runs.is_empty(),
        "the quad merged into a chunk"
    );
    assert_eq!(
        merged.overwrite_batch(0, &quad_mesh(1, 0.2)),
        Err(crate::BatchOverwriteRefusal::MeshNotSupported)
    );

    // SDF conic stream: the gate only refuses a conic list that no longer fits
    // the resident run split.
    let mut conic = init(&gpu, false, "overwrite refusals");
    commit(&mut conic, &[circle_batch(1)]);
    assert!(
        !conic.scene.batches[0].arc_runs.is_empty(),
        "the circle converted to the conic stream"
    );
    let mut two_conics = circle_batch(1);
    two_conics.conics.push(RenderConic {
        center: Point3 {
            x: 0.5,
            y: 0.0,
            z: 0.0,
        },
        major: Point3 {
            x: 0.1,
            y: 0.0,
            z: 0.0,
        },
        minor: Point3 {
            x: 0.0,
            y: 0.1,
            z: 0.0,
        },
        start: 0.0,
        sweep: std::f64::consts::TAU,
        full: true,
    });
    assert_eq!(
        conic.overwrite_batch(0, &two_conics),
        Err(crate::BatchOverwriteRefusal::ConicNotUpdatable),
        "a changed conic count is a different split"
    );
    let mut degenerate = circle_batch(1);
    degenerate.conics[0].full = false;
    degenerate.conics[0].sweep = 0.0;
    assert_eq!(
        conic.overwrite_batch(0, &degenerate),
        Err(crate::BatchOverwriteRefusal::ConicNotUpdatable),
        "a conic the packer would skip cannot shrink the run"
    );
    assert_eq!(
        conic.batch_overwrites(),
        0,
        "no conic refusal may count as an overwrite"
    );

    // A conic run whose instance range does not fit its stream (an offset past
    // the stream's instance count, or a stream index out of range) is the same
    // named refusal and writes nothing.
    let mut incoherent = init(&gpu, false, "overwrite refusals");
    commit(&mut incoherent, &[circle_batch(1)]);
    incoherent.scene.batches[0].arc_runs[0].offset = 5;
    assert_eq!(
        incoherent.overwrite_batch(0, &circle_batch(1)),
        Err(crate::BatchOverwriteRefusal::ConicNotUpdatable),
        "a run past the stream's instance count is refused"
    );
    incoherent.scene.batches[0].arc_runs[0].offset = 0;
    incoherent.scene.batches[0].arc_runs[0].stream = 9;
    assert_eq!(
        incoherent.overwrite_batch(0, &circle_batch(1)),
        Err(crate::BatchOverwriteRefusal::ConicNotUpdatable),
        "a run naming a missing stream is refused"
    );
    assert_eq!(incoherent.batch_overwrites(), 0);
}
#[test]
pub(crate) fn an_unresolvable_pulled_mapping_is_refused_rather_than_written() {
    let Some(gpu) = gpu_or_skip("pulled mapping refusal") else {
        return;
    };
    let mut renderer = init(&gpu, true, "pulled mapping refusal");
    commit(&mut renderer, &[line_batch(1, -0.5), line_batch(2, 0.25)]);
    let pulled = renderer.scene.pulled_lines.as_mut().expect("pulled lines");
    // Simulate an incoherent retained segment count (the state the mapping walk
    // must never guess about): it no longer equals the streams it covers.
    pulled.segments[0].instance_count += 1;
    assert_eq!(
        renderer.overwrite_batch(0, &line_batch(1, 0.5)),
        Err(crate::BatchOverwriteRefusal::PulledNotUpdatable),
        "an unresolvable pulled range must never be written partially"
    );
    assert_eq!(renderer.batch_overwrites(), 0);
}
