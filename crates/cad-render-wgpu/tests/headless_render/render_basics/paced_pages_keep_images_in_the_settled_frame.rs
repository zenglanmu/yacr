#![allow(unused_imports, unused_macros)]
use super::*;

/// An image-heavy scene must keep its images in the settled frame under small
/// paced pages: the full image charge is reserved on the cleared page before
/// geometry fills the remainder.
#[test]
pub(crate) fn paced_pages_keep_images_in_the_settled_frame() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    // Five 30-segment line batches (180 vertices each), drawn outside the image
    // box so the image centre stays assertable. A 183-vertex ceiling fits one
    // batch; adding the image's 4 vertices pushes a geometry-first plan over it,
    // which is exactly the latent drop this change fixes.
    let big_line = || {
        let mut vertices = Vec::new();
        for i in 0..30 {
            let x = 0.85 + i as f32 * 0.001;
            vertices.push([x, -0.5, 0.0]);
            vertices.push([x, 0.5, 0.0]);
        }
        lines_batch(vertices)
    };
    let batches: Vec<RenderBatch> = (0..5).map(|_| big_line()).collect();
    renderer
        .upload(&scene(batches))
        .expect("upload line batches");
    let mut cache = DecodedImageCache::new();
    cache
        .insert(
            ResourceKey("red".into()),
            solid_image(2, 2, [255, 0, 0, 255]),
            &ResourceLimits::default(),
        )
        .expect("insert red image");
    renderer
        .upload_images(&[image_batch("red")], &cache)
        .expect("upload red image");

    renderer.frame_budget.max_vertices = 183;
    renderer.set_progressive_rendering(true);
    renderer.set_frame_budget_target_ms(0.001);

    let target = RenderTarget::new(64, 64);
    let mut image_draws = 0usize;
    let mut saw_paced_page = false;
    let mut pages = 0;
    loop {
        let stats = renderer.render(camera_2d(), &target).unwrap();
        image_draws += stats.image_batches;
        if stats.budget_scale < 1.0 {
            saw_paced_page = true;
        }
        pages += 1;
        assert!(pages <= 16, "paced image scene did not terminate");
        if !renderer.frame_pending() {
            break;
        }
    }
    assert!(saw_paced_page, "the trace must exercise a paced page");
    assert_eq!(
        image_draws, 1,
        "the resident image must be drawn exactly once, on the cleared page"
    );
    let frame = renderer.read_target_rgba().expect("read settled frame");
    let centre = frame.pixel(32, 32);
    assert!(
        centre[0] > 240 && centre[1] < 15 && centre[2] < 15,
        "the image centre must be opaque red in the settled frame, got {centre:?}"
    );
}
/// With no completion signal the pacing is disabled by state: the static ceiling
/// is used and no cost knowledge is accumulated.
#[test]
pub(crate) fn disabled_pacing_uses_the_static_default_budget() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    renderer
        .upload(&scene(line_batches(4)))
        .expect("upload line batches");
    renderer.frame_budget.max_vertices = 6;
    renderer.frame_budget.max_triangles = 2;
    renderer.set_progressive_rendering(true);
    // The wasm non-blocking poll has no completion signal; force that decision.
    renderer.set_pacing_signal_override(Some(false));
    renderer.set_frame_budget_target_ms(0.001);

    let target = RenderTarget::new(64, 64);
    let mut pages = 0;
    loop {
        let stats = renderer.render(camera_2d(), &target).unwrap();
        assert_eq!(stats.pacing, "disabled-no-completion-signal");
        assert_eq!(stats.budget_scale, 1.0, "the static budget is not scaled");
        assert_eq!(
            stats.budget_vertices, 6,
            "the static vertex ceiling is used"
        );
        assert_eq!(
            stats.budget_triangles, 2,
            "the static triangle ceiling is used"
        );
        assert_eq!(
            stats.budget_cost_ema_ms, 0.0,
            "a disabled controller must not accumulate cost knowledge"
        );
        pages += 1;
        assert!(pages <= 4, "paced frame did not terminate");
        if !renderer.frame_pending() {
            break;
        }
    }
    assert!(pages > 1);
    assert_eq!(renderer.pacing_scale(), 1.0);
    assert_eq!(renderer.pacing_cost_ema_ms(), 0.0);
}
/// A non-progressive frame is planned against the un-paced ceiling and says so:
/// there is no page to pace.
#[test]
pub(crate) fn non_progressive_frames_report_the_un_paced_ceiling() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    renderer
        .upload(&scene(line_batches(3)))
        .expect("upload line batches");
    let stats = renderer
        .render(camera_2d(), &RenderTarget::new(64, 64))
        .unwrap();
    assert_eq!(stats.pacing, "at-ceiling");
    assert_eq!(stats.budget_scale, 1.0);
    assert_eq!(stats.budget_vertices, renderer.frame_budget.max_vertices);
    assert_eq!(stats.budget_triangles, renderer.frame_budget.max_triangles);
}
/// A **base-changing** scene mutation / `clear_batches` drop the scene-specific
/// cost knowledge; a camera move does not (covered by the parity test), and
/// neither does a suffix-only overlay commit (see `tests/pacing_commit_suffix.rs`).
#[test]
pub(crate) fn scene_mutation_resets_pacing_knowledge() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    renderer.frame_budget.max_vertices = 6;
    renderer.frame_budget.max_triangles = 2;
    renderer
        .upload(&scene(line_batches(8)))
        .expect("upload line batches");
    renderer.set_progressive_rendering(true);
    renderer.set_frame_budget_target_ms(0.001);

    let target = RenderTarget::new(64, 64);
    let mut frames = 0;
    while renderer.pacing_scale() >= 1.0 && frames < 40 {
        renderer.render(camera_2d(), &target).unwrap();
        frames += 1;
    }
    assert!(
        renderer.pacing_scale() < 1.0 && renderer.pacing_cost_ema_ms() > 0.0,
        "the controller must have adapted before the reset is meaningful"
    );

    // A **base-changing** scene mutation (a commit with `keep_prefix == 0`)
    // forgets the cost knowledge immediately. A suffix-only commit does **not**
    // reset it — that is the separate `pacing_commit_suffix` contract.
    let staged = renderer
        .prepare_upload_batches(&line_batches(8))
        .expect("stage a base replacement");
    renderer
        .commit_upload(staged, 0)
        .expect("mutate the base scene");
    assert_eq!(renderer.pacing_scale(), 1.0);
    assert_eq!(renderer.pacing_cost_ema_ms(), 0.0);
    let stats = renderer.render(camera_2d(), &target).unwrap();
    assert_eq!(stats.pacing, "active");
    assert_eq!(
        stats.budget_scale, 1.0,
        "the first post-mutation frame is un-paced"
    );
    assert_eq!(
        stats.budget_cost_ema_ms, 0.0,
        "the seed frame has no prior EMA"
    );

    // Adapt again, then clear: `clear_batches` is also a reset.
    let mut frames = 0;
    while renderer.pacing_scale() >= 1.0 && frames < 40 {
        renderer.render(camera_2d(), &target).unwrap();
        frames += 1;
    }
    assert!(renderer.pacing_scale() < 1.0);
    renderer.clear_batches();
    assert_eq!(renderer.pacing_scale(), 1.0);
    assert_eq!(renderer.pacing_cost_ema_ms(), 0.0);
}
#[test]
pub(crate) fn headless_adapter_is_reported_as_software_vulkan() {
    let Some(gpu) = gpu() else {
        return;
    };
    assert!(
        !gpu.adapter.backend.is_empty() && !gpu.adapter.name.is_empty(),
        "adapter must report backend and name: {:?}",
        gpu.adapter
    );
    // Forcing the lavapipe ICD must yield the Vulkan backend on a CPU device.
    if std::env::var("VK_ICD_FILENAMES")
        .map(|v| v.contains("lvp"))
        .unwrap_or(false)
    {
        assert_eq!(gpu.adapter.backend, "vulkan");
        assert_eq!(gpu.adapter.device_type, "cpu");
        assert_eq!(gpu.adapter.driver, "llvmpipe");
    }
}
#[test]
pub(crate) fn lines_render_onto_target() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    renderer
        .upload(&scene(vec![lines_batch(rectangle_lines())]))
        .expect("upload line batch");

    let target = RenderTarget::new(64, 64);
    let stats = renderer
        .render(camera_2d(), &target)
        .expect("render line frame");
    assert!(stats.draw_calls > 0, "frame submitted no draw calls");
    // Anti-aliased line strokes charge 6 vertices (two triangles) per 2-vertex
    // segment: the rectangle outline is four segments.
    assert_eq!(stats.vertices, 6 * (rectangle_lines().len() / 2));

    let image = renderer.read_target_rgba().expect("read back frame");
    assert_eq!((image.width, image.height), (64, 64));
    assert_eq!(image.pixels.len(), 64 * 64 * 4);
    let background = image.pixel(0, 0);
    let differing = image.count_differing_from(background, 8);
    assert!(
        differing > 0,
        "line geometry rasterized nothing (background {background:?})"
    );
    assert!(
        differing < 64 * 64,
        "the whole target differs from the corner; camera fit is wrong"
    );
    // The center of the rectangle outline is empty, so the exact middle pixel
    // must remain background — a sanity check that we are not painting a blob.
    let center = image.pixel(32, 32);
    assert_eq!(
        center, background,
        "rectangle interior should be background, got {center:?}"
    );
}
#[test]
pub(crate) fn positive_world_y_renders_above_center_after_pan() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    // Asymmetric geometry, nonzero camera and batch origins: symmetric smoke
    // scenes cannot detect an upside-down projection or a translation sign bug.
    let mut batch = lines_batch(vec![[-0.5, 0.5, 0.0], [0.5, 0.5, 0.0]]);
    batch.local_origin = Point3 {
        x: 10.0,
        y: 20.0,
        z: 0.0,
    };
    renderer.upload(&scene(vec![batch])).unwrap();
    let mut camera = camera_2d();
    camera.center = Point3 {
        x: 10.0,
        y: 20.0,
        z: 0.0,
    };
    let target = RenderTarget::new(64, 64);
    renderer.render(camera, &target).unwrap();
    let image = renderer.read_target_rgba().unwrap();
    let background = image.pixel(0, 0);
    let mut rows = Vec::new();
    for y in 0..64 {
        for x in 0..64 {
            if image.pixel(x, y) != background {
                rows.push(y);
            }
        }
    }
    assert!(!rows.is_empty());
    assert!(rows.iter().all(|y| (15..=16).contains(y)), "rows: {rows:?}");
    // Pan upward by 0.5 world units: the same line now reaches screen center.
    camera.center.y += 0.5;
    renderer.render(camera, &target).unwrap();
    let image = renderer.read_target_rgba().unwrap();
    assert!((31..=32).any(|y| image.pixel(32, y) != background));
}
#[test]
pub(crate) fn mesh_render_uses_triangle_pipeline() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    renderer
        .upload(&scene(vec![triangle_mesh()]))
        .expect("upload mesh batch");

    let target = RenderTarget::new(64, 64);
    let stats = renderer
        .render(camera_2d(), &target)
        .expect("render mesh frame");
    assert!(stats.triangles >= 1, "mesh batch reported no triangles");
    assert_eq!(stats.opaque_batches, 1);

    let image = renderer.read_target_rgba().expect("read back mesh frame");
    let background = image.pixel(0, 0);
    let differing = image.count_differing_from(background, 8);
    assert!(
        differing > 0,
        "mesh geometry rasterized nothing (background {background:?})"
    );
}
/// A per-vertex gradient must reach the fragment shader: the two ends of a
/// red→blue ramp rasterize as different, channel-dominant colours. This is a
/// real software-Vulkan (lavapipe) frame.
#[test]
pub(crate) fn gradient_mesh_renders_a_visible_ramp() {
    let Some(_gpu) = gpu() else {
        return;
    };
    let (left, right) = render_gradient_probes([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    assert_ne!(left, right, "gradient endpoints rendered identically");
    assert!(
        left[0] > left[2],
        "left end should be red-dominant, got {left:?}"
    );
    assert!(
        right[2] > right[0],
        "right end should be blue-dominant, got {right:?}"
    );
}
/// Two gradients with the same stops but swapped directions must produce
/// different frames, proving the vertex colours (not just a constant tint)
/// drive the raster.
#[test]
pub(crate) fn gradient_direction_changes_the_frame() {
    let Some(_gpu) = gpu() else {
        return;
    };
    let forward = render_gradient_probes([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let reversed = render_gradient_probes([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    assert_ne!(
        forward, reversed,
        "reversing the gradient must change the rendered frame"
    );
    // The first probe swaps dominance.
    assert!(forward.0[0] > forward.0[2] && reversed.0[2] > reversed.0[0]);
}
