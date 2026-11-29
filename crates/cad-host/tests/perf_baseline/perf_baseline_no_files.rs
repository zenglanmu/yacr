#![allow(unused_imports, unused_macros)]
use super::*;

/// A platform with no file interaction: the harness delivers bytes directly.
pub(crate) struct NoFiles;
impl PlatformFiles for NoFiles {
    fn begin_open(&self) -> cad_domain::CadResult<()> {
        Ok(())
    }
    fn begin_open_target(&self, _target: &FileTarget) -> cad_domain::CadResult<()> {
        Ok(())
    }
    fn begin_save(&self, _purpose: SavePurpose, _default_name: &str) -> cad_domain::CadResult<()> {
        Ok(())
    }
    fn write_atomic(&self, _target: &FileTarget, _bytes: &[u8]) -> cad_domain::CadResult<()> {
        Ok(())
    }
    fn set_source(&self, _target: Option<&FileTarget>) {}
    fn poll(&self) -> Vec<FileEvent> {
        Vec::new()
    }
}
pub(crate) struct NoConfig;
impl ConfigStore for NoConfig {
    fn load_config(&self) -> ConfigLoad {
        ConfigLoad::Absent
    }
    fn load_preference(&self) -> ConfigLoad {
        ConfigLoad::Absent
    }
    fn persist_preference(&self, _text: &str) -> cad_domain::CadResult<()> {
        Ok(())
    }
}
pub(crate) struct TestSurface;
impl SurfaceSource for TestSurface {
    fn surface(&self) -> Option<SurfaceMetrics> {
        Some(SurfaceMetrics {
            logical: [1280.0, 800.0],
            origin: [0.0, 0.0],
            scale: 1.0,
            safe_insets: [0.0; 4],
        })
    }
}
pub(crate) fn build_core() -> HostCore {
    let platform = HostPlatform {
        files: Rc::new(NoFiles),
        config_store: Rc::new(NoConfig),
        surface: Rc::new(TestSurface),
        resources: Rc::new(UnsupportedResources),
        capabilities: HostCapabilities {
            open: true,
            new: true,
            save: true,
            plot: true,
            import_worker: false,
        },
    };
    let options = HostOptions {
        fonts: Vec::new(),
        fonts_dir: None,
        images_dir: None,
        headless: false,
        drawing: None,
        // fixture: the performance baseline keeps the historical demo document
        document_at_start: StartDocument::Demo,
        size: [1280.0, 800.0],
    };
    HostCore::new(options, platform, RenderSessionHandle::default()).expect("host core")
}
/// Open a real DWG through the real import pipeline and settle preparation.
pub(crate) fn open_dwg(core: &HostCore, path: &Path) -> usize {
    let bytes: Arc<[u8]> = std::fs::read(path).expect("read dwg").into();
    let target = FileTarget::from_path(&path.to_string_lossy());
    core.deliver_external_open(target, bytes)
        .expect("deliver external open");
    settle(core);
    let drawing = core
        .controller
        .borrow()
        .drawing()
        .expect("drawing installed");
    drawing.entity_count()
}
/// Settle the pipeline: drain completions, then wait for the CPU preparation
/// worker (the O(#entities) overlay rebuild) to go idle.
pub(crate) fn settle(core: &HostCore) {
    let _ = core.poll_completions(usize::MAX);
    let deadline = Instant::now() + Duration::from_secs(60);
    while core.render.poll_preparation().expect("poll preparation") {
        assert!(
            Instant::now() < deadline,
            "preparation pipeline did not settle within 60s"
        );
        std::thread::yield_now();
    }
}
/// Re-fit the camera and republish the render inputs, then settle.
pub(crate) fn refit(core: &HostCore) {
    core.controller.borrow_mut().fit().expect("fit");
    core.sync_view().expect("sync view");
    settle(core);
}
pub(crate) fn drawing_center(core: &HostCore) -> (Point3, f64) {
    let drawing = core.controller.borrow().drawing().expect("drawing");
    let (min, max) = drawing.bounds().expect("drawing has model-space bounds");
    let center = Point3 {
        x: (min.x + max.x) * 0.5,
        y: (min.y + max.y) * 0.5,
        z: 0.0,
    };
    let span = (max.x - min.x).max(max.y - min.y).max(1.0);
    (center, span)
}
pub(crate) fn pointer(core: &HostCore, id: PointerId, phase: PointerPhase, position: Point3) {
    core.dispatch(EngineRequest::Interaction(InteractionRequest::Pointer {
        id,
        kind: PointerKind::Mouse,
        phase,
        button: Some(PointerButton::Primary),
        position: PointInput::World(position),
        modifiers: Modifiers::default(),
    }))
    .map(|_| ())
    .expect("pointer dispatch");
}
pub(crate) fn scroll(core: &HostCore, position: Point3) {
    core.dispatch(EngineRequest::Interaction(InteractionRequest::Scroll {
        delta_logical: [0.0, 20.0],
        position: PointInput::World(position),
        modifiers: Modifiers::default(),
    }))
    .map(|_| ())
    .expect("scroll dispatch");
}
/// Time one pan step (a single drag move) including preparation settle.
pub(crate) fn timed_pan(core: &HostCore, id: PointerId, position: Point3) -> f64 {
    let start = Instant::now();
    pointer(core, id, PointerPhase::Move, position);
    settle(core);
    start.elapsed().as_secs_f64() * 1000.0
}
/// Time one zoom step (a single scroll) including preparation settle.
pub(crate) fn timed_zoom(core: &HostCore, position: Point3) -> f64 {
    let start = Instant::now();
    scroll(core, position);
    settle(core);
    start.elapsed().as_secs_f64() * 1000.0
}
pub(crate) fn percentiles(samples: &[f64]) -> Stats {
    let mut sorted = samples.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = sorted.len();
    let at = |p: f64| -> f64 {
        if n == 0 {
            return f64::NAN;
        }
        let idx = ((n as f64) * p).ceil() as usize;
        sorted[idx.clamp(1, n) - 1]
    };
    let total: f64 = sorted.iter().sum();
    Stats {
        n,
        min_ms: sorted.first().copied().unwrap_or(f64::NAN),
        max_ms: sorted.last().copied().unwrap_or(f64::NAN),
        mean_ms: total / n as f64,
        median_ms: at(0.5),
        p95_ms: at(0.95),
        total_ms: total,
    }
}
#[derive(Clone, Copy)]
pub(crate) struct Stats {
    pub(crate) n: usize,
    pub(crate) min_ms: f64,
    pub(crate) max_ms: f64,
    pub(crate) mean_ms: f64,
    pub(crate) median_ms: f64,
    pub(crate) p95_ms: f64,
    pub(crate) total_ms: f64,
}
pub(crate) struct FixtureResult {
    pub(crate) path: String,
    pub(crate) bytes: u64,
    pub(crate) entity_count: usize,
    /// Read-only merge-ratio counters for the same model-space scene build the
    /// host draws (fragments in vs. draw items out).
    pub(crate) merge: SceneAssemblyStats,
    /// Direct one-shot cost of the suspected O(#entities) call (diagnostic).
    pub(crate) bounds: Stats,
    pub(crate) pan: Stats,
    pub(crate) zoom: Stats,
}
/// One-shot `DrawingDatabase::bounds()` cost, called directly (not through the
/// pipeline) as an attribution diagnostic for the per-step numbers.
pub(crate) fn measure_bounds(core: &HostCore, repeats: usize) -> Stats {
    let drawing = core.controller.borrow().drawing().expect("drawing");
    let mut samples = Vec::with_capacity(repeats);
    for _ in 0..repeats {
        let start = Instant::now();
        let bounds = drawing.bounds();
        samples.push(start.elapsed().as_secs_f64() * 1000.0);
        assert!(bounds.is_some(), "drawing has model-space bounds");
    }
    percentiles(&samples)
}
/// Read-only merge-ratio counters for the drawing the host has open.
///
/// Runs the same model-space compaction the host open uses, on a throwaway
/// cache, and never touches live scene state. This is a measurement, not a
/// change to what the harness draws.
pub(crate) fn measure_merge(core: &HostCore) -> SceneAssemblyStats {
    let controller = core.controller.borrow();
    let document = controller.document_id;
    let drawing = controller.drawing().expect("drawing installed");
    model_scene_merge_stats(&drawing, TaskStamp::new(document, 0)).expect("merge stats")
}
pub(crate) fn run_fixture(
    core: &HostCore,
    path: &Path,
    steps: usize,
    warmup: usize,
) -> FixtureResult {
    let entity_count = open_dwg(core, path);
    let merge = measure_merge(core);
    let bounds = measure_bounds(core, 3);
    let (center, span) = drawing_center(core);
    let step_world = span * 0.02;
    let id = PointerId(1);

    // Warmup: page cache, worker spin-up, tool transitions.
    pointer(core, id, PointerPhase::Down, center);
    for i in 0..warmup {
        let position = Point3 {
            x: center.x + step_world * (i + 1) as f64,
            y: center.y,
            z: 0.0,
        };
        let _ = timed_pan(core, id, position);
    }
    for _ in 0..warmup {
        let _ = timed_zoom(core, center);
    }
    pointer(core, id, PointerPhase::Up, center);

    refit(core);
    pointer(core, id, PointerPhase::Down, center);
    let mut pan = Vec::with_capacity(steps);
    for i in 0..steps {
        let position = Point3 {
            x: center.x + step_world * (i + 1) as f64,
            y: center.y,
            z: 0.0,
        };
        pan.push(timed_pan(core, id, position));
    }
    pointer(core, id, PointerPhase::Up, center);

    refit(core);
    let mut zoom = Vec::with_capacity(steps);
    for _ in 0..steps {
        zoom.push(timed_zoom(core, center));
    }

    FixtureResult {
        path: path.display().to_string(),
        bytes: std::fs::metadata(path).map(|m| m.len()).unwrap_or(0),
        entity_count,
        merge,
        bounds,
        pan: percentiles(&pan),
        zoom: percentiles(&zoom),
    }
}

// --- report -----------------------------------------------------------------
pub(crate) fn stats_row(label: &str, s: &Stats) -> String {
    format!(
        "| {label} | {} | {:.3} | {:.3} | {:.3} | {:.3} | {:.3} | {:.1} |",
        s.n, s.min_ms, s.mean_ms, s.median_ms, s.p95_ms, s.max_ms, s.total_ms
    )
}
