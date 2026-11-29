#![allow(unused_imports, unused_macros)]
use super::*;

/// A small two-segment line batch (`LineList`), one per entity.
pub(crate) fn line_batch(index: usize, transparent: bool) -> RenderBatch {
    let x = index as f32 * 0.25;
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
        vertices: vec![
            [x, 0.0, 0.0],
            [x + 0.1, 0.1, 0.0],
            [x + 0.1, 0.1, 0.0],
            [x, 0.2, 0.0],
        ],
        normals: Vec::new(),
        colors: Vec::new(),
        indices: Vec::new(),
        edges: Vec::new(),
        mirrored: false,
        alpha: if transparent { 0.5 } else { 1.0 },
        color: cad_scene::DEFAULT_BATCH_COLOR,
        color_unresolved: true,
        lineweight: 0.0,
        lineweight_unresolved: true,
        linetype: cad_scene::LinetypePattern::continuous(),
        linetype_unresolved: true,
        sources: vec![source(index)],
        draw_order: index as i64,
        text_glyph: false,
    }
}
pub(crate) fn scene(batches: usize) -> SceneDelta {
    // ~1% transparent so the camera-dependent transparent re-sort is exercised
    // without dominating the opaque cost the pan/zoom frames are dominated by.
    let added = (0..batches).map(|i| line_batch(i, i % 100 == 0)).collect();
    SceneDelta {
        stamp: TaskStamp::new(DocumentId(1), 0),
        added,
        images: Vec::new(),
        masks: Vec::new(),
    }
}
/// The view state a measured leg drives the camera in.
///
/// `Full` fits the whole synthetic scene in the target; `Zoom` is
/// [`ZOOM_FACTOR`] times closer, so most of the scene is off-screen. Chunk
/// visibility (backlog §P1) only matters in the zoomed state, so the baseline
/// frame-cost distribution is recorded for both.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ViewMode {
    Full,
    Zoom,
}
impl ViewMode {
    pub(crate) fn label(self) -> &'static str {
        match self {
            ViewMode::Full => "full",
            ViewMode::Zoom => "zoom",
        }
    }
}
/// The `Full` view fits the scene; `Zoom` divides `world_per_px` by this.
pub(crate) const ZOOM_FACTOR: f64 = 16.0;
/// World-x extent of the synthetic [`scene`]: `line_batch(i)` spans
/// `x in [i*0.25, i*0.25 + 0.1]`, so the last batch ends at
/// `(batches-1)*0.25 + 0.1`.
pub(crate) fn scene_span_x(batches: usize) -> f64 {
    (batches.saturating_sub(1)) as f64 * 0.25 + 0.1
}
/// `world_per_px` that fits the whole synthetic scene into `target` (the `Full`
/// view). Uses the larger of the two axis requirements, so both axes fit.
pub(crate) fn fit_all_world_per_px(batches: usize, target: &RenderTarget) -> f64 {
    let span_x = scene_span_x(batches).max(f64::MIN_POSITIVE);
    let span_y = 0.2_f64;
    (span_x / target.width.max(1) as f64).max(span_y / target.height.max(1) as f64)
}
/// The `world_per_px` a leg measured in `view` drives.
pub(crate) fn view_world_per_px(
    view: ViewMode,
    batches: usize,
    target: &RenderTarget,
    zoom_factor: f64,
) -> f64 {
    let full = fit_all_world_per_px(batches, target);
    match view {
        ViewMode::Full => full,
        ViewMode::Zoom => full / zoom_factor,
    }
}
pub(crate) struct SceneResult {
    pub(crate) label: String,
    pub(crate) batches: usize,
    /// `"full"` or `"zoom"`: the view state this row was measured in.
    pub(crate) view: &'static str,
    /// The `world_per_px` this row's camera used.
    pub(crate) world_per_px: f64,
    pub(crate) cpu: Stats,
    pub(crate) wall: Stats,
    /// `wall - (plan_ms + uniform_ms + encode_ms + submit_ms)` per frame.
    ///
    /// **Not** a GPU measurement: it folds the blocking device poll (which
    /// waits on the GPU), any present and the pre-phase CPU (`ensure_target`
    /// and the flags-table top-up) together with timer noise.
    pub(crate) residual: Stats,
    pub(crate) plan: Stats,
    pub(crate) uniform: Stats,
    pub(crate) encode: Stats,
    pub(crate) submit: Stats,
    pub(crate) wait: Stats,
    pub(crate) draw_calls: u64,
    pub(crate) uniform_writes: u64,
    pub(crate) vertices: usize,
    pub(crate) opaque_batches: usize,
    pub(crate) transparent_batches: usize,
    pub(crate) invisible_batches: usize,
    pub(crate) set_pipeline_calls: u64,
    pub(crate) set_bind_group_calls: u64,
    pub(crate) set_vertex_buffer_calls: u64,
    pub(crate) set_index_buffer_calls: u64,
    pub(crate) uniform_slots: usize,
    pub(crate) progressive_restarts: u64,
    /// Per-frame draws issued through the instanced line path (coalesced runs).
    pub(crate) instanced_draws: u64,
    /// Per-frame batches drawn through the instanced line path.
    pub(crate) instanced_batches: usize,
    /// `true` when the measured scene ran on the instanced path.
    pub(crate) instanced: bool,
    /// The live draw tier of the frame (`"universal"`/`"accelerated"`).
    pub(crate) tier: &'static str,
    /// Whether the frame's opaque pass used the accelerated per-class draws.
    pub(crate) accelerated: bool,
    /// The over-budget reason when the frame was a *page* of the scene rather
    /// than the whole resident scene (a budget fallback), else `None`.
    pub(crate) over_budget: Option<String>,
    /// Resident instanced segments after the scene's upload.
    pub(crate) instance_segments: u64,
    /// Instanced stream buffers uploaded for the scene.
    pub(crate) instance_streams: usize,
}
/// One measurement leg: which synthetic scene scale, which draw path and which
/// view state. Kept as a struct so `measure_scene` stays within clippy's
/// argument limit.
pub(crate) struct Leg<'a> {
    pub(crate) label: &'a str,
    pub(crate) batches: usize,
    pub(crate) instanced: bool,
    pub(crate) view: ViewMode,
    pub(crate) world_per_px: f64,
}
pub(crate) fn measure_scene(
    renderer: &mut Renderer,
    target: &RenderTarget,
    leg: &Leg<'_>,
    frames: usize,
    warmup: usize,
) -> SceneResult {
    let samples = run_frames(
        renderer,
        target,
        &scene(leg.batches),
        frames,
        warmup,
        leg.instanced,
        leg.world_per_px,
    );
    let stats = samples.last.expect("at least one timed frame");
    SceneResult {
        label: leg.label.to_string(),
        batches: leg.batches,
        view: leg.view.label(),
        world_per_px: leg.world_per_px,
        cpu: percentiles(&samples.cpu),
        wall: percentiles(&samples.wall),
        residual: percentiles(&samples.residual),
        plan: percentiles(&samples.plan),
        uniform: percentiles(&samples.uniform),
        encode: percentiles(&samples.encode),
        submit: percentiles(&samples.submit),
        wait: percentiles(&samples.wait),
        draw_calls: stats.draw_calls,
        uniform_writes: stats.uniform_writes,
        vertices: stats.vertices,
        opaque_batches: stats.opaque_batches,
        transparent_batches: stats.transparent_batches,
        invisible_batches: stats.invisible_batches,
        set_pipeline_calls: stats.set_pipeline_calls,
        set_bind_group_calls: stats.set_bind_group_calls,
        set_vertex_buffer_calls: stats.set_vertex_buffer_calls,
        set_index_buffer_calls: stats.set_index_buffer_calls,
        uniform_slots: stats.uniform_slots,
        progressive_restarts: stats.progressive_restarts,
        instanced_draws: stats.instanced_draws,
        instanced_batches: stats.instanced_batches,
        instanced: leg.instanced,
        tier: stats.tier.as_str(),
        accelerated: stats.accelerated,
        over_budget: stats.over_budget.as_ref().map(|reason| {
            format!(
                "{} requested={} limit={} skipped_batches={}",
                reason.report.category,
                reason.report.requested,
                reason.report.limit,
                reason.report.skipped_batches
            )
        }),
        instance_segments: renderer.instance_segment_count(),
        instance_streams: renderer.instance_stream_count(),
    }
}
/// `(entity_count, pan mean_ms, zoom mean_ms)` parsed from a `cad-host`
/// `pan_zoom_cpu_baseline` `summary.json`. Hand-rolled to avoid a JSON
/// dependency; the schema is owned by `crates/cad-host/tests/perf_baseline.rs`.
pub(crate) fn parse_host_summary(text: &str) -> Vec<(usize, f64, f64)> {
    fn number_after(hay: &str, needle: &str) -> Option<f64> {
        let start = hay.find(needle)? + needle.len();
        let rest = hay[start..].trim_start();
        let end = rest
            .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == '+'))
            .unwrap_or(rest.len());
        rest[..end].parse().ok()
    }
    let mut out = Vec::new();
    for part in text.split("\"entity_count\":").skip(1) {
        let Some(entities) = number_after(part, "").map(|v| v as usize) else {
            continue;
        };
        let pan = part
            .find("\"pan\":")
            .and_then(|i| number_after(&part[i..], "\"mean_ms\":"));
        let zoom = part
            .find("\"zoom\":")
            .and_then(|i| number_after(&part[i..], "\"mean_ms\":"));
        if let (Some(pan), Some(zoom)) = (pan, zoom) {
            out.push((entities, pan, zoom));
        }
    }
    out
}
pub(crate) fn stat_row(label: &str, s: &Stats) -> String {
    format!(
        "| {label} | {} | {:.3} | {:.3} | {:.3} | {:.3} | {:.3} |",
        s.n, s.min_ms, s.mean_ms, s.median_ms, s.p95_ms, s.max_ms
    )
}
/// The device facts the report must state: which adapter actually ran the
/// frames, and which features are enabled on that device.
///
/// The features list is the honest proof that **no** feature was requested
/// (both device-creation sites use `DeviceDescriptor { ..Default::default() }`),
/// which is why there is no `TIMESTAMP_QUERY` and therefore no GPU time in this
/// report.
pub(crate) struct DeviceFacts {
    pub(crate) adapter: cad_render_wgpu::headless::AdapterInfo,
    /// `Renderer::device_features()` rendered with `Debug`.
    pub(crate) enabled_features: String,
    /// Whether `TIMESTAMP_QUERY` is enabled on the live device.
    pub(crate) timestamp_query_enabled: bool,
}
/// The frames/zoom shape a report describes.
pub(crate) struct RunShape {
    pub(crate) frames: usize,
    pub(crate) warmup: usize,
    pub(crate) zoom_factor: f64,
}
