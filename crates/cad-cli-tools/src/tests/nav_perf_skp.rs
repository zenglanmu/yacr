//! Temporary, manual navigation-cost measurement for a real SketchUp model.
//!
//! Ignored by default: it needs `YACR_PERF_SKP` pointing at a local `.skp` and a
//! real GPU. Prints one JSON-ish line per phase so the numbers can be quoted in
//! a validation note without being mistaken for a CI budget.

#![allow(unused_imports, unused_macros)]

use super::*;
use std::time::Instant;

use cad_render_wgpu::{BackendPreference, Camera3d, GpuSelection, RenderTarget, Renderer};

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let index = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted[index.min(sorted.len() - 1)]
}

fn summarize(label: &str, cpu: &mut [f64], wait: &mut [f64], tris: &mut [u64]) {
    cpu.sort_by(|a, b| a.partial_cmp(b).unwrap());
    wait.sort_by(|a, b| a.partial_cmp(b).unwrap());
    tris.sort_unstable();
    let mean = |values: &[f64]| values.iter().sum::<f64>() / values.len() as f64;
    println!(
        "PERF {label}: n={} cpu_ms mean={:.3} p50={:.3} p95={:.3} max={:.3}; wait_ms mean={:.3} p50={:.3} p95={:.3} max={:.3}; tris p50={} max={}",
        cpu.len(),
        mean(cpu),
        percentile(cpu, 0.50),
        percentile(cpu, 0.95),
        cpu.last().copied().unwrap_or(0.0),
        mean(wait),
        percentile(wait, 0.50),
        percentile(wait, 0.95),
        wait.last().copied().unwrap_or(0.0),
        tris[tris.len() / 2],
        tris.last().copied().unwrap_or(0),
    );
}

#[test]
#[ignore = "manual GPU cost measurement; set YACR_PERF_SKP=<path>.skp"]
fn navigation_cost_on_a_real_skp() {
    let Some(path) = std::env::var_os("YACR_PERF_SKP").map(std::path::PathBuf::from) else {
        eprintln!("SKIP: set YACR_PERF_SKP=<path>.skp>; NOT a pass");
        return;
    };
    let mut invocation = CliInvocation::new(CliOperation::FixedViewportRender, "");
    invocation.input = path.clone();
    invocation.render_width = 1280;
    invocation.render_height = 720;

    let open_start = Instant::now();
    let controller = domain(load_document(&invocation)).expect("open skp");
    let open_ms = open_start.elapsed().as_secs_f64() * 1000.0;
    println!("PERF open_ms={open_ms:.1}");

    let document = controller
        .application
        .workspace
        .documents
        .get(&controller.document_id)
        .expect("document open");
    let registry = cad_representation::ProviderRegistry::with_default_provider();
    let fonts = domain(load_fonts(
        &invocation.fonts,
        &fonts_requested(&controller),
        drawing_needs_text(&controller),
        drawing_locale(&controller),
    ))
    .expect("fonts");
    let (image_cache, image_report) =
        domain(load_images(&invocation, &controller)).expect("images");
    let mut context =
        representation_context(&controller, fonts.as_ref()).with_packed_line_segments();
    if !image_report.requested.is_empty() {
        context = context.with_images(image_cache.clone());
    }

    let build_start = Instant::now();
    let mut cache = cad_scene::SceneCache::new(Default::default());
    let mut delta = cad_scene::SceneDelta {
        stamp: context.stamp.clone(),
        added: Vec::new(),
        images: Vec::new(),
        masks: Vec::new(),
    };
    for entity in document.drawing.model_space() {
        if document.drawing.entity_hidden(entity.id) {
            continue;
        }
        let representation = registry
            .build_expanded(&document.drawing, entity, &context)
            .expect("representation");
        let built = cache
            .build_compact(&representation, context.stamp.clone())
            .expect("batch");
        delta.added.extend(built.added);
        delta.images.extend(built.images);
        delta.masks.extend(built.masks);
    }
    let build_ms = build_start.elapsed().as_secs_f64() * 1000.0;
    let scene_batches = delta.added.len();
    let scene_vertices: usize = delta.added.iter().map(|b| b.vertices.len()).sum();
    let scene_triangles: usize = delta
        .added
        .iter()
        .filter(|b| b.topology == cad_scene::RenderTopology::Mesh)
        .map(|b| b.triangle_count())
        .sum();
    println!(
        "PERF scene: batches={scene_batches} vertices={scene_vertices} triangles={scene_triangles} build_ms={build_ms:.1}"
    );

    // 3D extent exactly like the CLI fitter (vertices + conic AABBs).
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    let mut point = |x: f64, y: f64, z: f64| {
        if x.is_finite() && y.is_finite() && z.is_finite() {
            lo = [lo[0].min(x), lo[1].min(y), lo[2].min(z)];
            hi = [hi[0].max(x), hi[1].max(y), hi[2].max(z)];
        }
    };
    for batch in &delta.added {
        for v in &batch.vertices {
            point(
                batch.local_origin.x + v[0] as f64,
                batch.local_origin.y + v[1] as f64,
                batch.local_origin.z + v[2] as f64,
            );
        }
    }
    let bounds = Some((
        cad_domain::Point3 {
            x: lo[0],
            y: lo[1],
            z: lo[2],
        },
        cad_domain::Point3 {
            x: hi[0],
            y: hi[1],
            z: hi[2],
        },
    ));
    let center = cad_domain::Point3 {
        x: (lo[0] + hi[0]) / 2.0,
        y: (lo[1] + hi[1]) / 2.0,
        z: (lo[2] + hi[2]) / 2.0,
    };

    let headless = cad_render_wgpu::headless::create_headless_gpu_with(
        BackendPreference::Auto,
        GpuSelection::HighPerformance,
    )
    .expect("headless gpu");
    let mut renderer = Renderer::new(BackendPreference::Auto);
    renderer
        .initialize_with_device(headless.device, headless.queue)
        .expect("device");
    renderer.set_poll_timeout(std::time::Duration::from_secs(600));
    renderer.set_ibl_enabled(true);

    let upload_start = Instant::now();
    renderer.upload(&delta).expect("upload");
    let mesh_keys = cad_scene::mesh_texture_keys(&delta.added);
    renderer
        .upload_mesh_textures(&mesh_keys, &image_cache)
        .expect("mesh textures");
    let upload_ms = upload_start.elapsed().as_secs_f64() * 1000.0;
    println!("PERF upload_ms={upload_ms:.1}");

    let target = RenderTarget::new(1280, 720);
    let view = cad_app::StandardView::Isometric;
    let mut camera = cad_app::Camera::top_view_2d();
    camera.target = center;
    camera.eye = cad_domain::Point3 {
        x: center.x + view.eye_offset().x * 1000.0,
        y: center.y + view.eye_offset().y * 1000.0,
        z: center.z + view.eye_offset().z * 1000.0,
    };
    camera.up = view.up_hint();
    let camera = camera
        .enter_3d(bounds, 45.0_f64.to_radians())
        .expect("camera");
    let params = camera.camera3d_params().expect("params");
    let make_camera = |eye: cad_domain::Point3| Camera3d {
        eye,
        target: params.target,
        up: params.up,
        fov_y: params.fov_y,
        near: params.near,
        far: params.far,
    };
    let base_camera = make_camera(params.eye);

    // Baseline: progressive off, every gesture step redraws the whole scene.
    renderer.set_progressive_rendering(false);
    let mut first = renderer
        .render_3d(base_camera, &target)
        .expect("baseline warmup");
    for _ in 0..2 {
        first = renderer
            .render_3d(base_camera, &target)
            .expect("baseline warmup");
    }
    println!(
        "PERF full-frame: draw_calls={} tris={} verts={} budget_scale={:.3} pacing={}",
        first.draw_calls, first.triangles, first.vertices, first.budget_scale, first.pacing
    );

    let mut cpu = Vec::new();
    let mut wait = Vec::new();
    let mut tris = Vec::new();
    let mut eye = params.eye;
    let mut target_point = params.target;
    let full_start = Instant::now();
    let mut full_frames = 0u32;
    for step in 0..30 {
        let zoom = 0.97;
        eye = cad_domain::Point3 {
            x: target_point.x + (eye.x - target_point.x) * zoom,
            y: target_point.y + (eye.y - target_point.y) * zoom,
            z: target_point.z + (eye.z - target_point.z) * zoom,
        };
        // A little pan so the cull also changes, not only the distance.
        let shift = (step as f64 - 15.0) * 0.5;
        target_point = cad_domain::Point3 {
            x: params.target.x + shift,
            y: params.target.y - shift * 0.5,
            z: params.target.z,
        };
        let camera = Camera3d {
            target: target_point,
            ..make_camera(eye)
        };
        let stats = renderer.render_3d(camera, &target).expect("full render");
        cpu.push(stats.cpu_ms);
        wait.push(stats.wait_ms);
        tris.push(stats.triangles as u64);
        full_frames += 1;
    }
    let full_ms = full_start.elapsed().as_secs_f64() * 1000.0;
    summarize("counterfactual-full-redraw", &mut cpu, &mut wait, &mut tris);
    println!(
        "PERF counterfactual: frames={full_frames} wall_ms={:.1} avg_wall_ms={:.2}",
        full_ms,
        full_ms / full_frames as f64
    );

    // Initial progressive load/settle.
    renderer.set_progressive_rendering(true);
    let initial_start = Instant::now();
    let mut initial_pages = 0u32;
    let mut initial_max_cpu = 0.0f64;
    let mut initial_max_tris = 0usize;
    loop {
        let stats = renderer
            .render_3d(base_camera, &target)
            .expect("initial page");
        initial_pages += 1;
        initial_max_cpu = initial_max_cpu.max(stats.cpu_ms + stats.wait_ms);
        initial_max_tris = initial_max_tris.max(stats.triangles);
        if !renderer.frame_pending() {
            break;
        }
    }
    println!(
        "PERF initial-settle: pages={initial_pages} wall_ms={:.1} max_frame_cpu_wait_ms={initial_max_cpu:.3} max_tris={initial_max_tris}",
        initial_start.elapsed().as_secs_f64() * 1000.0
    );

    // Design under test: navigation pause, one page per camera change, LOD on.
    // The settle then walks the frame with the boosted budget and LOD off.
    renderer.set_navigation_lod(true);
    let mut cpu = Vec::new();
    let mut wait = Vec::new();
    let mut tris = Vec::new();
    let mut drawn_fraction = Vec::new();
    let gesture_start = Instant::now();
    let mut eye = params.eye;
    let mut target_point = params.target;
    for step in 0..30 {
        let zoom = 0.97;
        eye = cad_domain::Point3 {
            x: target_point.x + (eye.x - target_point.x) * zoom,
            y: target_point.y + (eye.y - target_point.y) * zoom,
            z: target_point.z + (eye.z - target_point.z) * zoom,
        };
        let shift = (step as f64 - 15.0) * 0.5;
        target_point = cad_domain::Point3 {
            x: params.target.x + shift,
            y: params.target.y - shift * 0.5,
            z: params.target.z,
        };
        let camera = Camera3d {
            target: target_point,
            ..make_camera(eye)
        };
        let stats = renderer
            .render_3d_navigation(camera, &target, true)
            .expect("navigation page");
        cpu.push(stats.cpu_ms);
        wait.push(stats.wait_ms);
        tris.push(stats.triangles as u64);
        if let Some((cursor, total)) = renderer.frame_progress() {
            if total > 0 {
                drawn_fraction.push(cursor as f64 / total as f64);
            }
        }
    }
    let gesture_ms = gesture_start.elapsed().as_secs_f64() * 1000.0;
    summarize("design-gesture-one-page", &mut cpu, &mut wait, &mut tris);
    let mean_fraction = drawn_fraction.iter().sum::<f64>() / drawn_fraction.len().max(1) as f64;
    println!(
        "PERF design-gesture: frames=30 wall_ms={:.1} avg_wall_ms={:.2} mean_batch_fraction={:.4} min={:.4} max={:.4}",
        gesture_ms,
        gesture_ms / 30.0,
        mean_fraction,
        drawn_fraction.iter().fold(1.0f64, |a, b| a.min(*b)),
        drawn_fraction.iter().fold(0.0f64, |a, b| a.max(*b)),
    );

    // Settle: LOD off drops the plan, then the boosted walk repaints everything.
    // The engine raises the pacing scale at the 250 ms camera settle; doing it
    // before the walk here models that steady state.
    renderer.set_navigation_lod(false);
    renderer.boost_pacing_scale();
    let settle_start = Instant::now();
    let mut settle_pages = 0u32;
    let mut settle_cpu = Vec::new();
    let mut settle_tris = Vec::new();
    loop {
        let stats = renderer
            .render_3d(
                Camera3d {
                    target: target_point,
                    ..make_camera(eye)
                },
                &target,
            )
            .expect("settle page");
        settle_pages += 1;
        settle_cpu.push(stats.cpu_ms + stats.wait_ms);
        settle_tris.push(stats.triangles as u64);
        if !renderer.frame_pending() {
            break;
        }
    }
    let settle_ms = settle_start.elapsed().as_secs_f64() * 1000.0;
    settle_cpu.sort_by(|a, b| a.partial_cmp(b).unwrap());
    settle_tris.sort_unstable();
    println!(
        "PERF design-settle: pages={settle_pages} wall_ms={:.1} max_frame_cpu_wait_ms={:.3} max_tris={}",
        settle_ms,
        settle_cpu.last().copied().unwrap_or(0.0),
        settle_tris.last().copied().unwrap_or(0)
    );
}
