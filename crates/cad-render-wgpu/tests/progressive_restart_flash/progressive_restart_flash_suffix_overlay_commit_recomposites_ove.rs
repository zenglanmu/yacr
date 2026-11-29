#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn suffix_overlay_commit_recomposites_over_the_untouched_base_walk() {
    let Some(gpu) = gpu() else {
        return;
    };
    let (mut renderer, target) = paged_renderer(gpu);

    let settled = settle(&mut renderer, &target);
    assert_all_base_lines_drawn(&settled, "settled frame");
    assert_eq!(
        renderer.frame_progress(),
        Some((BATCH_COUNT, BATCH_COUNT)),
        "fixture: the base walk must be complete before the overlay commit"
    );

    // The runtime's deferred overlay refresh: stage one transient batch
    // **legacy** (the overlay pass draws it with per-batch uniforms only) and
    // commit it as a suffix on top of the whole resident base
    // (`keep_prefix == base_end == resident_batch_count`).
    let resident = renderer.batch_count();
    assert_eq!(resident, BATCH_COUNT, "the base scene must be resident");
    let overlay = renderer
        .prepare_upload_batches_legacy(&[line_batch(100, OVERLAY_Y)])
        .expect("stage the overlay suffix");
    renderer
        .commit_upload_with_base(overlay, resident, resident)
        .expect("commit the overlay suffix");
    assert_eq!(
        renderer.batch_count(),
        BATCH_COUNT + 1,
        "the overlay suffix must be resident"
    );
    assert_eq!(
        renderer.frame_progress(),
        Some((BATCH_COUNT, BATCH_COUNT)),
        "a suffix commit must not reset the base walk (the base prefix is unchanged)"
    );

    // Exactly one frame is presented after the commit, as in the runtime. The
    // base pass has no page work (cursor is complete, no clear); the base is
    // copied and the overlay is composited on top.
    renderer
        .render(camera_2d(), &target)
        .expect("render the frame after the suffix commit");
    let after = renderer
        .read_target_rgba()
        .expect("read the frame after the suffix commit");

    assert_all_base_lines_drawn(
        &after,
        "one frame after a suffix-only overlay commit: the untouched base must \
         still be presented under the overlay",
    );
    assert_line_drawn(
        &after,
        OVERLAY_Y,
        "one frame after a suffix-only overlay commit: the appended overlay must \
         be composited on top of the base",
    );
    assert_eq!(
        renderer.frame_progress(),
        Some((BATCH_COUNT, BATCH_COUNT)),
        "the base walk must still be complete after the overlay frame"
    );
}

// ---------------------------------------------------------------------------
// A suffix commit must not clear or redraw the base pixels
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn suffix_commit_does_not_clear_the_base_pixels_or_reset_the_walk() {
    let Some(gpu) = gpu() else {
        return;
    };
    let (mut renderer, target) = paged_renderer(gpu);

    let before = settle(&mut renderer, &target);
    assert_eq!(
        renderer.frame_progress(),
        Some((BATCH_COUNT, BATCH_COUNT)),
        "fixture: the base walk must be complete before the suffix commit"
    );
    // Base line 0 is far below the overlay line below, so the overlay cannot
    // cover the probe.
    let probe_index = 0;
    let probe_y = line_y(probe_index);
    let before_pixel = line_pixel(&before, probe_y);

    let overlay = renderer
        .prepare_upload_batches_legacy(&[line_batch(100, 0.9)])
        .expect("stage the overlay suffix");
    renderer
        .commit_upload_with_base(overlay, BATCH_COUNT, BATCH_COUNT)
        .expect("commit the overlay suffix");

    renderer
        .render(camera_2d(), &target)
        .expect("render the frame after the suffix commit");
    let after = renderer
        .read_target_rgba()
        .expect("read the frame after the suffix commit");

    assert_eq!(
        line_pixel(&after, probe_y),
        before_pixel,
        "a suffix commit must not clear or redraw the base: the base probe ({probe_y}) \
         changed from {before_pixel:?} to {:?}",
        line_pixel(&after, probe_y)
    );
    assert_eq!(
        renderer.frame_progress(),
        Some((BATCH_COUNT, BATCH_COUNT)),
        "a suffix commit must not reset the base walk"
    );
}
