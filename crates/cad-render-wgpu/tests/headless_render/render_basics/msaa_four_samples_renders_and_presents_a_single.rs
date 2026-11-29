#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn msaa_four_samples_renders_and_presents_a_single_sample_frame() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    renderer
        .upload(&scene(vec![triangle_mesh()]))
        .expect("upload mesh batch");
    // Four samples is the spec-guaranteed maximum for the renderer's formats;
    // the default supported set is exactly {1,4}. The product path requests it
    // only in a 3D view (the 2D path keeps its analytic-line pixels).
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
    let target = RenderTarget::new(64, 64).with_samples(4);
    let stats = renderer
        .render_3d(camera, &target)
        .expect("render 4x MSAA frame");
    assert_eq!(renderer.msaa_samples(), 4);
    assert!(stats.draw_calls > 0, "4x MSAA submitted no draw calls");
    // Presentation stays 1x: the overlay/mask target is the resolve output.
    let presented = renderer.frame_texture().expect("frame texture");
    assert_eq!(presented.sample_count(), 1);
    let image = renderer.read_target_rgba().expect("read back 4x frame");
    let background = image.pixel(0, 0);
    assert!(
        image.count_differing_from(background, 8) > 0,
        "4x MSAA rasterized nothing (background {background:?})"
    );

    // Off is a real sample-count change, not a cache flag: the renderer rebuilds
    // the base pipelines and reallocates the attachments at 1x.
    let off = RenderTarget::new(64, 64).with_samples(1);
    renderer.render_3d(camera, &off).expect("render 1x frame");
    assert_eq!(renderer.msaa_samples(), 1);
    assert_eq!(renderer.frame_texture().unwrap().sample_count(), 1);
    assert!(
        renderer
            .read_target_rgba()
            .unwrap()
            .count_differing_from(background, 8)
            > 0
    );
}
#[test]
pub(crate) fn progressive_pages_match_full_scene_without_raising_per_frame_budget() {
    let Some(gpu) = gpu() else {
        return;
    };
    eprintln!("progressive contract adapter: {:?}", gpu.adapter);
    let mut renderer = init(gpu);
    let mut batches: Vec<_> = rectangle_lines()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|points| lines_batch(points.to_vec()))
        .collect();
    let mut transparent = triangle_mesh();
    transparent.alpha = 0.5;
    transparent.draw_order = -10;
    batches.push(transparent);
    batches.push(triangle_mesh());
    let delta = scene(batches);
    let mut staged = renderer.prepare_upload_batches(&delta.added[..2]).unwrap();
    staged
        .append(renderer.prepare_upload_batches(&delta.added[2..]).unwrap())
        .unwrap();
    assert_eq!(
        renderer.batch_count(),
        0,
        "staging must not publish a prefix"
    );
    renderer.commit_upload(staged, 0).unwrap();
    let target = RenderTarget::new(64, 64);
    renderer.render(camera_2d(), &target).unwrap();
    let reference = renderer.read_target_rgba().unwrap();
    // Anti-aliased line strokes charge 6 vertices + 2 triangles per segment and a
    // triangle mesh charges 3 vertices + 1 triangle; a `6`/`2` budget fits exactly
    // one batch per page.
    renderer.frame_budget.max_vertices = 6;
    renderer.frame_budget.max_triangles = 2;
    renderer.set_progressive_rendering(true);
    // Drive the controller hard down: the paced page then cannot fit a 6-vertex
    // batch, so the progress floor must keep every page advancing while the
    // settled frame stays byte-identical to the single un-paced full scene.
    renderer.set_frame_budget_target_ms(0.001);
    let mut pages = 0;
    let mut saw_paced_page = false;
    let mut saw_floor = false;
    loop {
        let stats = renderer.render(camera_2d(), &target).unwrap();
        assert!(stats.vertices <= 6);
        assert!(stats.triangles <= 2);
        assert_eq!(
            stats.pacing, "active",
            "progressive native pacing is active"
        );
        if stats.budget_scale < 1.0 {
            saw_paced_page = true;
            assert_eq!(stats.budget_target_ms, 0.001);
        }
        if stats
            .over_budget
            .as_ref()
            .is_some_and(|over| over.report.category == "pacing-floor")
        {
            saw_floor = true;
        }
        pages += 1;
        assert!(pages <= delta.added.len());
        if !renderer.frame_pending() {
            break;
        }
    }
    assert!(pages > 1);
    assert!(
        saw_paced_page,
        "the controller must have scaled the page budget down for this trace"
    );
    assert!(
        saw_floor,
        "a paced page smaller than one batch must report the progress floor"
    );
    assert_eq!(
        renderer.frame_progress(),
        Some((delta.added.len(), delta.added.len()))
    );
    assert_eq!(
        renderer.read_target_rgba().unwrap().pixels,
        reference.pixels
    );
    let mut camera = camera_2d();
    camera.center.x = 0.1;
    let reuses_before = renderer.progressive_order_reuses();
    let rebuilds_before = renderer.progressive_order_rebuilds();
    renderer.render(camera, &target).unwrap();
    assert!(
        renderer.frame_pending(),
        "navigation must restart accumulation, not retain stale pixels"
    );
    // This fixture includes a transparent batch, so its back-to-front order is
    // camera-dependent: the restart must rebuild rather than reuse. (The
    // opaque-only reuse path is covered by the dedicated navigation_lod /
    // retained-overlay fixtures.)
    assert_eq!(
        renderer.progressive_order_reuses(),
        reuses_before,
        "a transparent batch makes the order camera-dependent"
    );
    assert_eq!(
        renderer.progressive_order_rebuilds(),
        rebuilds_before + 1,
        "a transparent camera change must rebuild the retained order/page index"
    );
    renderer.clear_batches();
    assert!(!renderer.frame_pending());
}
#[test]
pub(crate) fn progressive_oversized_batch_is_an_explicit_error_not_empty_completion() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    renderer
        .upload(&scene(vec![lines_batch(rectangle_lines())]))
        .unwrap();
    renderer.frame_budget.max_vertices = 1;
    renderer.set_progressive_rendering(true);
    assert!(renderer
        .render(camera_2d(), &RenderTarget::new(64, 64))
        .is_err());
    assert_eq!(renderer.frame_progress(), Some((0, 1)));
}
/// The paced page budget must follow the per-frame ceiling and the cursor must
/// advance by exactly the accepted count — no skip, no duplicate.
#[test]
pub(crate) fn paced_budget_is_adjustable_per_frame_without_skipping_or_duplicating() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let batches = line_batches(8);
    let delta = scene(batches);
    renderer.upload(&delta).expect("upload eight line batches");
    let target = RenderTarget::new(64, 64);
    renderer.render(camera_2d(), &target).unwrap();
    let reference = renderer.read_target_rgba().unwrap();

    renderer.set_progressive_rendering(true);
    // A huge target disables adaptation, so the *ceiling* is the budget and we
    // control it directly frame by frame.
    renderer.set_frame_budget_target_ms(1.0e9);

    let alternate = [12usize, 18];
    let mut accepted_sequence = Vec::new();
    let mut previous_cursor = 0usize;
    let mut frames = 0;
    loop {
        renderer.frame_budget.max_vertices = alternate[frames % alternate.len()];
        let stats = renderer.render(camera_2d(), &target).unwrap();
        let (cursor, total) = renderer.frame_progress().expect("progressive frame");
        assert_eq!(total, 8);
        assert!(
            cursor > previous_cursor,
            "the cursor must advance on every page, {previous_cursor} -> {cursor}"
        );
        assert_eq!(
            cursor - previous_cursor,
            stats.opaque_batches,
            "the cursor must advance by exactly the accepted batch count"
        );
        accepted_sequence.push(stats.opaque_batches);
        previous_cursor = cursor;
        frames += 1;
        assert!(frames <= 8, "paged frame did not terminate");
        if !renderer.frame_pending() {
            break;
        }
    }
    assert_eq!(
        accepted_sequence,
        vec![2, 3, 2, 1],
        "each page must accept exactly what its budget allows"
    );
    assert_eq!(renderer.frame_progress(), Some((8, 8)));
    assert_eq!(
        renderer.read_target_rgba().unwrap().pixels,
        reference.pixels,
        "no skip and no duplicate: the settled frame equals the full scene"
    );
}
/// A pick reads the un-paced ceiling, so shrinking the *active* page budget must
/// not change a pick result.
#[test]
pub(crate) fn pick_is_invariant_under_a_tiny_active_page_budget() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    // The pickable quad is uploaded first (renderer key 1) and drawn last
    // (highest draw order), so both the full-ceiling reference pick and the tiny
    // ceiling pick resolve the centre to it. It charges 4 vertices, more than a
    // scaled 6-vertex page can hold once pacing has stepped down.
    let mut pickable = quad_mesh();
    pickable.draw_order = 100;
    let mut batches = vec![pickable];
    batches.extend(line_batches(6));
    renderer
        .upload(&scene(batches))
        .expect("upload pickable scene");
    let target = RenderTarget::new(64, 64);
    renderer.render(camera_2d(), &target).unwrap();
    let reference_pick = renderer.pick_at(32, 32).expect("reference pick");
    assert!(reference_pick.is_some(), "the centre must be pickable");

    renderer.frame_budget.max_vertices = 6;
    renderer.frame_budget.max_triangles = 2;
    renderer.set_progressive_rendering(true);
    renderer.set_frame_budget_target_ms(0.001);
    let mut frames = 0;
    loop {
        renderer.render(camera_2d(), &target).unwrap();
        frames += 1;
        assert!(frames <= 16, "paced pick scene did not terminate");
        if !renderer.frame_pending() {
            break;
        }
    }
    assert!(
        renderer.pacing_scale() < 1.0,
        "the trace must have shrunk the active page budget, got {}",
        renderer.pacing_scale()
    );
    let paced_pick = renderer.pick_at(32, 32).expect("paced pick");
    assert_eq!(
        paced_pick, reference_pick,
        "picking must be independent of the paced page budget"
    );
}
/// The progress floor: batches that fit the un-paced ceiling must never produce
/// the "one GPU batch exceeds..." error, and the cursor must strictly advance.
#[test]
pub(crate) fn progress_floor_keeps_the_cursor_monotone_for_ceiling_fitting_batches() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    // One batch per un-paced page (6 vertices), so a scaled page cannot fit a
    // batch once the controller has stepped down.
    renderer.frame_budget.max_vertices = 6;
    renderer.frame_budget.max_triangles = 2;
    renderer
        .upload(&scene(line_batches(8)))
        .expect("upload eight line batches");
    renderer.set_progressive_rendering(true);
    renderer.set_frame_budget_target_ms(0.001);

    let target = RenderTarget::new(64, 64);
    let mut previous_cursor = 0usize;
    let mut saw_floor = false;
    let mut pages = 0;
    loop {
        let stats = renderer
            .render(camera_2d(), &target)
            .expect("a batch that fits the ceiling must not be an error");
        let (cursor, total) = renderer.frame_progress().expect("progressive frame");
        assert!(cursor > previous_cursor, "cursor must strictly advance");
        assert!(total == 8);
        if stats
            .over_budget
            .as_ref()
            .is_some_and(|over| over.report.category == "pacing-floor")
        {
            saw_floor = true;
        }
        previous_cursor = cursor;
        pages += 1;
        assert!(pages <= 8, "paced frame did not terminate");
        if !renderer.frame_pending() {
            break;
        }
    }
    assert_eq!(previous_cursor, 8);
    assert!(
        saw_floor,
        "a paced page smaller than one batch must take the progress floor"
    );
}
