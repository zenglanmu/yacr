#![allow(unused_imports, unused_macros)]
use super::*;

/// Whether the production session keeps the imported database after an open.
///
/// **`true`**, and it is not a flag this module may flip: the session *is* the
/// document authority (`cad-db`), which is what makes the command router,
/// selection, layers and `entityCount` real. The viewer's
/// [`crate::budget::DB_RETAINED`] describes the other carrier (the worker's
/// viewer session, which still releases the database) and stays `false`.
pub const DB_RETAINED: bool = true;
/// The compiled-in synthetic fixture (`fixtures/manifest`): four `LINE`s, no text
/// and no raster image, so the browser resource strategy is a real no-op.
pub const SYNTHETIC_DWG: &[u8] =
    include_bytes!("../../../../fixtures/dwg/synthetic-four-lines.dwg");
/// The label `start` reports as the open document.
pub const SYNTHETIC_LABEL: &str = "synthetic-four-lines.dwg";
/// Install the mesh kernel on the page session (ADR-0061 P-MESH-1a/1b).
///
/// `dom-canvas` has no worker thread, so the kernel is the **synchronous
/// exception** to the native worker contract: `cad-app` runs the job inline on
/// this session thread and refuses oversized operands with `mesh.sync_budget`
/// before calling it. The native hosts keep their worker + cancellation path.
///
/// Only wasm links the kernel (`apps/app-web/Cargo.toml`); the host-side session
/// tests compile this helper as a no-op so the real `CadSession` contracts stay
/// testable on a plain Linux host.
#[cfg(target_arch = "wasm32")]
pub(crate) fn install_mesh_modeler(session: &CadSession) {
    session.set_mesh_modeler(Some(std::sync::Arc::new(
        cad_kernel_manifold::ManifoldMeshModeler::new(),
    )));
}
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn install_mesh_modeler(session: &CadSession) {
    let _ = session;
}

// ---------------------------------------------------------------------------
// The stable failure vocabulary
// ---------------------------------------------------------------------------
/// Stable step names, the same vocabulary the viewer session publishes, so a host
/// that keys on `step` (evidence collection, the `webgl2` marker, exit codes) does
/// not have to learn a second set.
pub const STEP_VIEWPORT: &str = "viewport";
pub const STEP_CANVAS: &str = "canvas-element";
pub const STEP_WEBGL2: &str = "webgl2";
pub const STEP_IMPORT: &str = "import";
pub const STEP_BUDGET: &str = "budget";
pub const STEP_STATE: &str = "state";
pub const STEP_DEVICE: &str = "device";
pub const STEP_RENDER: &str = "render";
pub const STEP_PRESENT: &str = "present";
pub const STEP_UPLOAD: &str = "upload";
pub const STEP_INPUT: &str = "input";
pub const STEP_NAVIGATION: &str = "navigation";
/// The stable refusal marker of a `dom-canvas` host without usable WebGL2
/// (ADR 0024 D5). Only [`STEP_WEBGL2`] carries it.
pub const WEBGL2_MARKER: &str = "yacr: unsupported-runtime: webgl2";
/// One failed step: the stable step name, the technical message, and — for a
/// named memory budget — the structured numbers behind the refusal.
#[derive(Debug, Clone)]
pub struct Failure {
    pub step: &'static str,
    pub message: String,
    pub budget: Option<BudgetRefusal>,
}
impl Failure {
    pub fn new(step: &'static str, message: impl Into<String>) -> Self {
        Self {
            step,
            message: message.into(),
            budget: None,
        }
    }

    /// A [`STEP_BUDGET`] failure from a named budget refusal.
    pub fn from_refusal(refusal: BudgetRefusal) -> Self {
        Self {
            step: STEP_BUDGET,
            message: refusal.message.clone(),
            budget: Some(refusal),
        }
    }

    /// The stable marker this step carries, if any (only `webgl2` does).
    pub fn marker(&self) -> Option<&'static str> {
        (self.step == STEP_WEBGL2).then_some(WEBGL2_MARKER)
    }

    /// `step: message`, the shape every canvas export rejects with.
    pub fn describe(&self) -> String {
        format!("{}: {}", self.step, self.message)
    }

    /// Add this failure to a status object (`step`, `error`, `marker`, `budget`).
    pub fn apply(&self, object: &mut Value) {
        object["step"] = json!(self.step);
        object["error"] = json!(self.message);
        if let Some(marker) = self.marker() {
            object["marker"] = json!(marker);
        }
        if let Some(refusal) = &self.budget {
            object["budget"] = budget_json(refusal);
        }
    }
}
/// The structured `budget: {name, limit_bytes, measured_bytes}` block.
pub fn budget_json(refusal: &BudgetRefusal) -> Value {
    json!({
        "name": refusal.name,
        "limit_bytes": refusal.limit_bytes,
        "measured_bytes": refusal.measured_bytes,
    })
}

// ---------------------------------------------------------------------------
// Canvas metrics
// ---------------------------------------------------------------------------
/// Canvas sizing in **CSS** pixels plus the device pixel ratio.
///
/// The same validation and the same messages the viewer uses, so a bad viewport is
/// refused identically on both carriers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    pub css: [f64; 2],
    pub dpr: f64,
}
impl Metrics {
    pub fn new(css_w: f64, css_h: f64, dpr: f64) -> Result<Self, String> {
        if !(css_w.is_finite() && css_h.is_finite() && dpr.is_finite()) {
            return Err(format!(
                "viewport must be finite: css={css_w}x{css_h}, dpr={dpr}"
            ));
        }
        if css_w <= 0.0 || css_h <= 0.0 {
            return Err(format!("canvas CSS size must be positive: {css_w}x{css_h}"));
        }
        if dpr <= 0.0 {
            return Err("devicePixelRatio must be positive".to_string());
        }
        Ok(Self {
            css: [css_w, css_h],
            dpr,
        })
    }

    /// The physical (device-pixel) size the presenter configures.
    pub fn physical(self) -> Result<(u32, u32), String> {
        let width = (self.css[0] * self.dpr).round();
        let height = (self.css[1] * self.dpr).round();
        if width < 1.0 || height < 1.0 {
            return Err(format!(
                "physical size rounds to zero: {width}x{height} (css {}x{} at dpr {})",
                self.css[0], self.css[1], self.dpr
            ));
        }
        if width > f64::from(u32::MAX) || height > f64::from(u32::MAX) {
            return Err(format!("physical size out of range: {width}x{height}"));
        }
        Ok((width as u32, height as u32))
    }

    /// The viewport centre in logical (CSS) pixels: the anchor a cursor-less
    /// selector (`ZOOMIN`/`ZOOMOUT`, a synthetic pan) uses.
    pub fn centre(self) -> [f64; 2] {
        [self.css[0] * 0.5, self.css[1] * 0.5]
    }
}

// ---------------------------------------------------------------------------
// The live session
// ---------------------------------------------------------------------------
/// The production session: the real `CadSession` plus the facts this carrier owns.
pub struct Live {
    /// The authoritative owner-thread CAD session (host core + `cad-db`).
    pub session: CadSession,
    /// The browser platform contracts it was built over (its surface cell is what
    /// `resize` reports into).
    pub platform: BrowserPlatform,
    /// The source file name of the open document.
    pub label: String,
    /// The source DWG length in bytes (evidence: what was actually opened).
    pub bytes: usize,
    /// The current canvas metrics.
    pub metrics: Metrics,
    /// Build + import + first preparation of the last install, in milliseconds,
    /// measured with the injected monotonic clock — never `std::time` on wasm.
    pub import_ms: f64,
    /// Wasm linear-memory length right after the last install (a high-water mark).
    pub heap_after_open: Option<f64>,
    /// The post-install measurement when it is over [`budget::MAX_WASM_HEAP_BYTES`].
    pub over_budget: Option<BudgetRefusal>,
    /// `tick` calls that returned `Ok`.
    pub ticks: u64,
    /// `render` calls that produced a frame.
    pub frames: u64,
    /// `render` calls that returned no frame (a real wait, never a present).
    pub waited: u64,
    /// The last failure, kept so `status()` keeps reporting it while the session
    /// stays usable.
    pub last_error: Option<Failure>,
    /// The monotonic millisecond clock the session was built with (the same one
    /// `HostCore` uses for its request pump), so a replacement can be timed without
    /// a second time source.
    pub(crate) clock: RequestClock,
    /// The single modal popup (ADR-0021 D1/D2), the same state machine the desktop
    /// hosts run.
    pub popups: PopupSlot,
    /// The synthetic pointer gesture `pan`/`zoom_at` maintain (see [`input`]).
    pub input: input::InputState,
}
