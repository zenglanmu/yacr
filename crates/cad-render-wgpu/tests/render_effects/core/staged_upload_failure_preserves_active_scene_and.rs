#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn staged_upload_failure_preserves_active_scene_and_overlay_prefix() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let base = lines_batch(rectangle_lines());
    renderer.upload(&scene(vec![base.clone()])).unwrap();
    let mut invalid = base.clone();
    invalid.vertices[0][0] = f32::NAN;
    assert!(renderer
        .prepare_upload(&scene(vec![base.clone(), invalid]))
        .is_err());
    assert_eq!(renderer.batch_count(), 1, "failed staging must retain base");
    let overlay = renderer.prepare_upload(&scene(vec![base])).unwrap();
    assert_eq!(renderer.batch_count(), 1, "prepare is not publication");
    renderer.commit_upload(overlay, 1).unwrap();
    assert_eq!(renderer.batch_count(), 2);
    let empty = renderer.prepare_upload(&scene(vec![])).unwrap();
    renderer.commit_upload(empty, 1).unwrap();
    assert_eq!(
        renderer.batch_count(),
        1,
        "clearing overlay retains base buffers"
    );
    let stale = renderer.prepare_upload(&scene(vec![])).unwrap();
    renderer.note_device_lost("test loss");
    assert!(renderer.commit_upload(stale, 0).is_err());
}
#[test]
pub(crate) fn texture_revision_changes_only_when_attachment_is_replaced() {
    let Some(gpu) = gpu() else {
        return;
    };
    let device = gpu.device.clone();
    let queue = gpu.queue.clone();
    let mut renderer = init(gpu);
    renderer
        .render(camera_2d(), &RenderTarget::new(64, 64))
        .unwrap();
    let first = renderer.texture_revision();
    renderer
        .render(camera_2d(), &RenderTarget::new(64, 64))
        .unwrap();
    assert_eq!(renderer.texture_revision(), first);
    renderer.initialize_with_device(device, queue).unwrap();
    renderer
        .render(camera_2d(), &RenderTarget::new(64, 64))
        .unwrap();
    assert!(
        renderer.texture_revision() > first,
        "same-size reattachment changes texture identity"
    );
    let reattached = renderer.texture_revision();
    renderer
        .render(camera_2d(), &RenderTarget::new(128, 64))
        .unwrap();
    assert!(renderer.texture_revision() > reattached);
}
#[test]
pub(crate) fn transparent_batch_composites_over_opaque() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);

    // Scene 1: overlay alpha = 0.5 (transparent pass).
    renderer
        .upload(&transparency_scene(0.5))
        .expect("upload transparent scene");
    let half_stats = renderer.render(camera_2d(), &target).expect("render half");
    assert_eq!(
        half_stats.transparent_batches, 1,
        "the 0.5-alpha overlay belongs to the transparent pass"
    );
    assert!(
        half_stats.opaque_batches >= 1,
        "the full-cover square is an opaque batch"
    );
    assert_eq!(
        half_stats.invisible_batches, 1,
        "the alpha = 0.0 ghost must be reported as invisible"
    );
    let half_image = renderer.read_target_rgba().expect("read half frame");

    // Scene 2: the exact same scene with the overlay alpha = 1.0 (opaque pass).
    renderer.clear_batches();
    renderer
        .upload(&transparency_scene(1.0))
        .expect("upload opaque scene");
    let opaque_stats = renderer
        .render(camera_2d(), &target)
        .expect("render opaque");
    assert_eq!(
        opaque_stats.transparent_batches, 0,
        "alpha = 1.0 must not use the transparent pass"
    );
    assert_eq!(opaque_stats.invisible_batches, 1);
    let opaque_image = renderer.read_target_rgba().expect("read opaque frame");

    // Probe pixels: one covered only by the full-cover square, one inside the
    // overlay. Neither lies on a quad diagonal.
    let cover = opaque_image.pixel(8, 9);
    let overlay = opaque_image.pixel(36, 28);
    let blended = half_image.pixel(36, 28);

    assert_ne!(
        overlay, cover,
        "the alpha = 1.0 overlay must repaint the covered pixel"
    );
    assert_ne!(
        blended, overlay,
        "alpha = 0.5 must differ from alpha = 1.0: blending ran"
    );
    assert_ne!(
        blended, cover,
        "the blended pixel must not equal the backdrop"
    );

    // A linear blend encoded to sRGB stays numerically between its endpoints,
    // channel by channel.
    for channel in 0..4 {
        let lo = cover[channel].min(overlay[channel]);
        let hi = cover[channel].max(overlay[channel]);
        assert!(
            blended[channel] >= lo.saturating_sub(3) && blended[channel] <= hi.saturating_add(3),
            "blended channel {channel} = {} not between {lo} and {hi} (cover {cover:?}, overlay {overlay:?}, blended {blended:?})",
            blended[channel]
        );
    }

    // Scene 3: only the alpha = 0.0 ghost; it must be counted and not drawn.
    renderer.clear_batches();
    renderer
        .upload(&scene(vec![ghost_quad()]))
        .expect("upload ghost scene");
    let ghost_stats = renderer.render(camera_2d(), &target).expect("render ghost");
    assert_eq!(ghost_stats.invisible_batches, 1);
    assert_eq!(ghost_stats.opaque_batches, 0);
    assert_eq!(ghost_stats.transparent_batches, 0);
    assert_eq!(
        ghost_stats.draw_calls, 0,
        "nothing submitted for an invisible batch"
    );
    let ghost_image = renderer.read_target_rgba().expect("read ghost frame");
    let background = ghost_image.pixel(0, 0);
    assert_eq!(
        ghost_image.count_differing_from(background, 0),
        0,
        "an alpha = 0.0 batch must leave the frame untouched"
    );
}
#[test]
pub(crate) fn frame_budget_over_budget_is_reported_not_silent() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    // Two line batches of four anti-aliased segments each (24 vertices per batch):
    // the first fits, the second crosses the tiny vertex limit.
    renderer.frame_budget = FrameBudget {
        max_vertices: 24,
        max_triangles: 1_000_000,
        max_bytes: usize::MAX,
    };
    renderer
        .upload(&scene(vec![
            lines_batch(rectangle_lines()),
            lines_batch(rectangle_lines()),
        ]))
        .expect("upload two batches");

    let target = RenderTarget::new(64, 64);
    let stats = renderer
        .render(camera_2d(), &target)
        .expect("over-budget frame must still render the batches that fit");

    let over = stats
        .over_budget
        .expect("crossing the frame budget must be reported, never silent");
    assert_eq!(over.report.category, "vertices");
    assert_eq!(over.report.limit, 24);
    assert!(
        over.report.skipped_batches >= 1,
        "at least the offending batch must be reported skipped: {over:?}"
    );
    assert!(
        stats.vertices <= 24,
        "only accepted vertices may be submitted, got {}",
        stats.vertices
    );
    assert_eq!(
        stats.draw_calls, 1,
        "exactly the one batch that fit should be drawn"
    );
}
#[test]
pub(crate) fn frame_byte_budget_is_reported_not_silent() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    // Two line batches of eight vertices each. Each converts to an instanced
    // stream of four segments, charged at the exact instance stride
    // (4 * 56 = 224 bytes), which is what the frame budget must account. The
    // first fits a 300-byte budget; the second crosses it on the byte category.
    renderer.frame_budget = FrameBudget {
        max_vertices: usize::MAX,
        max_triangles: usize::MAX,
        max_bytes: 300,
    };
    renderer
        .upload(&scene(vec![
            lines_batch(rectangle_lines()),
            lines_batch(rectangle_lines()),
        ]))
        .expect("upload two batches");
    // The upload phase records a real measured wall-clock time.
    let upload_ms = renderer
        .last_upload_ms()
        .expect("upload must record a measured time");
    assert!(upload_ms.is_finite() && upload_ms >= 0.0, "got {upload_ms}");

    let target = RenderTarget::new(64, 64);
    let stats = renderer
        .render(camera_2d(), &target)
        .expect("over-budget frame must still render the batches that fit");

    let over = stats
        .over_budget
        .expect("crossing the byte budget must be reported, never silent");
    assert_eq!(over.report.category, "bytes");
    assert_eq!(over.report.limit, 300);
    assert_eq!(over.report.requested, 448);
    assert_eq!(
        stats.draw_calls, 1,
        "the one accepted (converted) batch is a single instanced draw"
    );
}
#[test]
pub(crate) fn device_loss_is_classified_after_note() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    renderer.note_device_lost("test reset");
    assert!(renderer.is_device_lost(), "renderer must latch the loss");

    let target = RenderTarget::new(32, 32);
    let error = renderer
        .render(camera_2d(), &target)
        .err()
        .expect("rendering after a device loss must fail");
    assert!(
        matches!(error, RenderError::DeviceLost(_)),
        "device loss must not be reported as a bad frame: {error:?}"
    );
    assert!(error.is_device_loss());
}
#[test]
pub(crate) fn same_scene_is_deterministic() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    renderer
        .upload(&scene(vec![
            lines_batch(rectangle_lines()),
            quad_mesh(
                0.4,
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                1.0,
                FULL_COVER_NORMAL,
                1,
            ),
        ]))
        .expect("upload deterministic scene");

    let target = RenderTarget::new(64, 64);
    renderer.render(camera_2d(), &target).expect("render first");
    let first = renderer.read_target_rgba().expect("read first frame");
    renderer
        .render(camera_2d(), &target)
        .expect("render second");
    let second = renderer.read_target_rgba().expect("read second frame");

    assert_eq!(
        first.pixels, second.pixels,
        "rendering the same scene twice must be byte-identical"
    );
}
#[test]
pub(crate) fn large_coordinate_batch_keeps_precision() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    // A small local square placed at a very large world origin. The renderer
    // must subtract the camera centre in f64 before narrowing, so centring the
    // camera on the batch still rasterizes it.
    let origin = Point3 {
        x: 1.0e7,
        y: 1.0e7,
        z: 0.0,
    };
    renderer
        .upload(&scene(vec![quad_mesh(
            0.5,
            origin,
            1.0,
            FULL_COVER_NORMAL,
            0,
        )]))
        .expect("upload large-coordinate batch");

    let target = RenderTarget::new(64, 64);
    renderer
        .render(camera_2d_at(1.0e7, 1.0e7), &target)
        .expect("render large-coordinate frame");

    let image = renderer
        .read_target_rgba()
        .expect("read large-coordinate frame");
    let background = image.pixel(0, 0);
    assert!(
        image.count_differing_from(background, 8) > 0,
        "a batch at 1e7 centred under the camera must still rasterize"
    );
}
#[test]
pub(crate) fn uniform_arena_places_batches_across_shared_buffers() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    // The per-batch uniform arena's page/offset selection is a property of the
    // legacy per-batch path: converted line batches share one stream uniform and
    // deliberately collapse to a single draw. Force the legacy path here so this
    // test keeps exercising the multi-page arena (see
    // `instanced_lines_match_legacy_pixels` for the instanced equivalent).
    renderer.set_line_instancing(false);
    // Many more batches than one WebGPU-default uniform page (256 slots), so the
    // last batch necessarily lands in a later shared buffer with a non-zero
    // dynamic offset. Every other batch sits far off-screen; only the last one is
    // a visible rectangle at the origin. A wrong page/offset selection would hand
    // the visible batch a neighbour's far-away transform and blank the frame.
    let total = 300usize;
    let mut batches: Vec<RenderBatch> = (0..total - 1)
        .map(|k| {
            let x = 10_000.0 + k as f32;
            lines_batch(vec![[x, 0.0, 0.0], [x + 0.5, 0.5, 0.0]])
        })
        .collect();
    batches.push(lines_batch(rectangle_lines()));
    renderer
        .upload(&scene(batches))
        .expect("upload many batches");

    let target = RenderTarget::new(64, 64);
    let stats = renderer
        .render(camera_2d(), &target)
        .expect("render many batches");
    assert_eq!(
        stats.draw_calls, total as u64,
        "consolidating uniforms must not change the draw call count"
    );
    assert!(
        stats.uniform_writes < total as u64,
        "uniforms must consolidate into shared pages, got {} writes for {total} batches",
        stats.uniform_writes
    );

    let image = renderer.read_target_rgba().expect("read many-batch frame");
    let background = image.pixel(0, 0);
    assert!(
        image.count_differing_from(background, 8) > 0,
        "a batch in a later uniform buffer must still rasterize at its own origin"
    );

    // Repeating the frame must be byte-identical (stable slot assignment).
    renderer
        .render(camera_2d(), &target)
        .expect("render many batches again");
    let again = renderer.read_target_rgba().expect("read again");
    assert_eq!(
        image.pixels, again.pixels,
        "shared uniform slot assignment must be deterministic"
    );
}
