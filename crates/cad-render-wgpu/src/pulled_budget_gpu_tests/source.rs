#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn source(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}
/// A 64 px target covering exactly the world square `[-1, 1]`, matching the
/// convention the other accelerated-tier tests use.
pub(crate) fn camera_2d() -> Camera2d {
    Camera2d {
        center: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        world_per_px: 2.0 / 64.0,
        z_plane: 0.0,
    }
}
pub(crate) fn lines_batch(entity: u128, y: f32) -> RenderBatch {
    RenderBatch {
        uvs: Vec::new(),
        texture: None,
        pbr: None,
        conics: Vec::new(),
        local_origin: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        topology: RenderTopology::Lines,
        vertices: vec![[-0.9, y, 0.0], [0.9, y, 0.0]],
        normals: Vec::new(),
        colors: Vec::new(),
        indices: Vec::new(),
        edges: Vec::new(),
        mirrored: false,
        alpha: 1.0,
        color: cad_scene::DEFAULT_BATCH_COLOR,
        color_unresolved: true,
        lineweight: 0.0,
        lineweight_unresolved: true,
        linetype: cad_scene::LinetypePattern::continuous(),
        linetype_unresolved: true,
        sources: vec![source(entity)],
        draw_order: 0,
        text_glyph: false,
    }
}
/// An opaque, mergeable triangle quad.
pub(crate) fn quad_mesh(entity: u128, half: f32, x: f64, y: f64) -> RenderBatch {
    RenderBatch {
        uvs: Vec::new(),
        texture: None,
        pbr: None,
        conics: Vec::new(),
        local_origin: Point3 { x, y, z: 0.0 },
        topology: RenderTopology::Mesh,
        vertices: vec![
            [-half, -half, 0.0],
            [-half, half, 0.0],
            [half, half, 0.0],
            [half, -half, 0.0],
        ],
        normals: vec![[0.0, 0.0, 1.0]; 4],
        colors: Vec::new(),
        indices: vec![[0, 2, 1], [0, 3, 2]],
        edges: Vec::new(),
        mirrored: false,
        alpha: 1.0,
        color: cad_scene::DEFAULT_BATCH_COLOR,
        color_unresolved: true,
        lineweight: 0.0,
        lineweight_unresolved: true,
        linetype: cad_scene::LinetypePattern::continuous(),
        linetype_unresolved: true,
        sources: vec![source(entity)],
        draw_order: 0,
        text_glyph: false,
    }
}
/// Two instanced line batches (both classes are then exercised) and one
/// mergeable mesh.
pub(crate) fn scene() -> Vec<RenderBatch> {
    vec![
        lines_batch(1, -0.4),
        lines_batch(2, 0.4),
        quad_mesh(3, 0.2, 0.0, 0.0),
    ]
}
pub(crate) fn gpu_or_skip(what: &str) -> Option<HeadlessGpu> {
    match create_headless_gpu(BackendPreference::Auto) {
        Ok(gpu) => {
            eprintln!(
                "[pulled-budget-gpu] {what}: adapter backend={} name={} device_type={} driver={}",
                gpu.adapter.backend, gpu.adapter.name, gpu.adapter.device_type, gpu.adapter.driver
            );
            Some(gpu)
        }
        Err(error) => {
            eprintln!(
                "[pulled-budget-gpu] {what}: SKIP — no headless adapter ({error}); NOT a pass"
            );
            None
        }
    }
}
/// Whether this device can host the accelerated tier (vertex-stage storage
/// buffers). A device that cannot is skipped, never failed.
pub(crate) fn accelerated_supported(gpu: &HeadlessGpu, what: &str) -> bool {
    let limits = gpu.device.limits();
    let supported = limits.max_storage_buffers_per_shader_stage >= 3
        && limits.max_storage_buffer_binding_size >= 64 * 1024
        && gpu.adapter.backend != "webgl2";
    if !supported {
        eprintln!(
            "[pulled-budget-gpu] {what}: SKIP — adapter lacks vertex-stage storage buffers; NOT a pass"
        );
    }
    supported
}
pub(crate) fn init_accelerated(gpu: &HeadlessGpu, what: &str) -> Renderer {
    let mut renderer = Renderer::new(BackendPreference::Auto);
    renderer.set_storage_buffer_support_override(Some(true));
    renderer
        .initialize_with_device(gpu.device.clone(), gpu.queue.clone())
        .expect("initialize the accelerated renderer");
    assert_eq!(
        renderer.render_tier(),
        RenderTier::Accelerated,
        "{what}: the forced tier must be accelerated"
    );
    renderer
}
pub(crate) fn init_universal(gpu: &HeadlessGpu, what: &str) -> Renderer {
    let mut renderer = Renderer::new(BackendPreference::Auto);
    renderer.set_storage_buffer_support_override(Some(false));
    renderer
        .initialize_with_device(gpu.device.clone(), gpu.queue.clone())
        .expect("initialize the universal renderer");
    assert_eq!(
        renderer.render_tier(),
        RenderTier::Universal,
        "{what}: the forced tier must be universal"
    );
    renderer
}
pub(crate) fn commit(renderer: &mut Renderer, batches: &[RenderBatch]) {
    let staged = renderer
        .prepare_upload_batches(batches)
        .expect("stage upload");
    renderer.commit_upload(staged, 0).expect("commit upload");
}
pub(crate) fn render_and_read(
    renderer: &mut Renderer,
    target: &RenderTarget,
) -> (Vec<u8>, crate::FrameStats) {
    let stats = renderer.render(camera_2d(), target).expect("render frame");
    let pixels = renderer
        .read_target_rgba()
        .expect("read the rendered frame back")
        .pixels;
    (pixels, stats)
}
/// The exact bytes one rebuild would allocate for the renderer's resident
/// classes, recomputed here from their real record counts (never copied from the
/// value under test) so the reported `required_bytes` is checked, not trusted.
pub(crate) fn resident_required_bytes(renderer: &Renderer) -> u64 {
    let line_instances: Vec<usize> = renderer
        .scene
        .instance_streams
        .iter()
        .map(|stream| stream.pulled_instances.len())
        .collect();
    let mesh_vertices: Vec<usize> = renderer
        .scene
        .mesh_chunks
        .iter()
        .map(|chunk| chunk.pulled_vertices.len())
        .collect();
    let mesh_indices: Vec<usize> = renderer
        .scene
        .mesh_chunks
        .iter()
        .map(|chunk| chunk.pulled_indices.len())
        .collect();
    pulled_payload_bytes(&line_instances, &mesh_vertices, &mesh_indices)
}
/// Bytes the resident pulled classes currently hold (geometry + chunk tables),
/// recomputed from the real buffers so the netting in the gate is checked
/// independently of the production helper.
pub(crate) fn resident_pulled_bytes(renderer: &Renderer) -> u64 {
    let lines = renderer.scene.pulled_lines.as_ref().map_or(0, |pulled| {
        pulled
            .segments
            .iter()
            .map(|segment| segment.geometry_buffer.size())
            .sum::<u64>()
            + pulled.chunk_table.size()
    });
    let mesh = renderer.scene.pulled_mesh.as_ref().map_or(0, |pulled| {
        pulled
            .segments
            .iter()
            .map(|segment| segment.vertex_buffer.size() + segment.index_buffer.size())
            .sum::<u64>()
            + pulled.chunk_table.size()
    });
    lines + mesh
}
#[test]
pub(crate) fn under_budget_scene_still_uses_the_pulled_path() {
    let what = "under-budget";
    let Some(gpu) = gpu_or_skip(what) else {
        return;
    };
    if !accelerated_supported(&gpu, what) {
        return;
    }
    let mut renderer = init_accelerated(&gpu, what);
    commit(&mut renderer, &scene());
    assert_eq!(
        renderer.pulled_state(),
        PulledState::Active,
        "{what}: a small scene must still build the pulled classes"
    );
    assert!(
        renderer.scene.pulled_lines.is_some(),
        "{what}: the line class must be resident"
    );
    assert!(
        renderer.scene.pulled_mesh.is_some(),
        "{what}: the mesh class must be resident"
    );
    let target = RenderTarget::new(64, 64);
    let (pixels, stats) = render_and_read(&mut renderer, &target);
    assert!(
        pixels
            .as_chunks::<4>()
            .0
            .iter()
            .any(|px| px[0] > 8 || px[1] > 8 || px[2] > 8),
        "{what}: the frame must draw ink"
    );
    assert_eq!(stats.pulled_state, PulledState::Active);
    assert!(
        stats.accelerated,
        "{what}: the accelerated organisation must be used"
    );
}
#[test]
pub(crate) fn over_budget_requirement_is_rejected_and_reported_exactly() {
    let what = "over-budget";
    let Some(gpu) = gpu_or_skip(what) else {
        return;
    };
    if !accelerated_supported(&gpu, what) {
        return;
    }
    let target = RenderTarget::new(64, 64);
    let mut renderer = init_accelerated(&gpu, what);
    commit(&mut renderer, &scene());
    assert_eq!(renderer.pulled_state(), PulledState::Active);
    let required = resident_required_bytes(&renderer);
    assert!(required > 0, "{what}: the fixture must convert geometry");

    // One byte below the exact requirement: the gate must reject. The budget is
    // injected, so no real GPU OOM is needed (and none would be reachable with a
    // scene this small).
    let budget = required - 1;
    renderer.set_pulled_memory_budget_override(Some(budget));
    commit(&mut renderer, &scene());
    match renderer.pulled_state() {
        PulledState::SkippedInsufficientVram {
            required_bytes,
            budget_bytes,
        } => {
            assert_eq!(
                required_bytes, required,
                "{what}: the reported requirement must be the exact payload"
            );
            assert_eq!(
                budget_bytes, budget,
                "{what}: the budget is what the pulled copy could claim"
            );
            assert!(
                required_bytes > budget_bytes,
                "{what}: the skip reason is required > available"
            );
        }
        other => panic!("{what}: expected a pre-flight VRAM skip, got {other:?}"),
    }
    assert!(
        renderer.scene.pulled_lines.is_none() && renderer.scene.pulled_mesh.is_none(),
        "{what}: a skipped rebuild must leave no pulled class resident"
    );
    let (skipped_px, skipped_stats) = render_and_read(&mut renderer, &target);
    assert!(
        !skipped_stats.accelerated,
        "{what}: a skipped rebuild must not be drawn through the pulled path"
    );
    assert!(
        !skipped_stats.pulled_state.allows_accelerated(),
        "{what}: the reported state must not permit the accelerated path"
    );
    assert_eq!(
        skipped_stats.pulled_state.as_str(),
        "skipped-insufficient-vram"
    );

    // The universal tier must draw the same pixels for the same scene: the
    // fallback is the existing fenced path, not a visual change.
    let mut universal = init_universal(&gpu, what);
    commit(&mut universal, &scene());
    let (universal_px, universal_stats) = render_and_read(&mut universal, &target);
    assert!(!universal_stats.accelerated);
    assert_eq!(
        skipped_px, universal_px,
        "{what}: the fallback frame must be byte-identical to the universal tier"
    );

    // An exact fit is accepted again (the gate is `>`, not `>=`), proving the
    // skip is the budget verdict and not a side effect of the override.
    renderer.set_pulled_memory_budget_override(Some(required));
    commit(&mut renderer, &scene());
    assert_eq!(
        renderer.pulled_state(),
        PulledState::Active,
        "{what}: an exact fit must build the pulled classes"
    );
    let (refit_px, refit_stats) = render_and_read(&mut renderer, &target);
    assert!(refit_stats.accelerated);
    assert_eq!(
        refit_px, universal_px,
        "{what}: the pulled frame must be byte-identical to the universal tier"
    );
}
