#![allow(unused_imports, unused_macros)]
use super::*;

impl<'a> ViewMetrics<'a> {
    pub fn new(canvas: CanvasMetrics, viewport: &'a Viewport) -> Self {
        ViewMetrics { canvas, viewport }
    }

    /// Surface logical point → canvas-local logical point.
    ///
    /// Returns `None` for an invalid canvas or non-finite input.
    pub fn surface_to_canvas_logical(&self, surface: [f64; 2]) -> Option<[f64; 2]> {
        if !self.canvas.is_valid() || !finite2(surface) {
            return None;
        }
        Some([
            surface[0] - self.canvas.origin_logical[0],
            surface[1] - self.canvas.origin_logical[1],
        ])
    }

    /// Canvas-local logical point → physical pixels (top-left of the canvas).
    pub fn canvas_to_physical(&self, canvas_logical: [f64; 2]) -> Option<[f64; 2]> {
        if !self.canvas.is_valid() || !finite2(canvas_logical) {
            return None;
        }
        Some([
            canvas_logical[0] * self.canvas.dpi_scale,
            canvas_logical[1] * self.canvas.dpi_scale,
        ])
    }

    /// Surface logical point → canvas-local logical point in one step, used by
    /// picking and by preview rendering so they cannot diverge.
    pub fn surface_to_world(&self, surface: [f64; 2]) -> Option<Point3> {
        let canvas_logical = self.surface_to_canvas_logical(surface)?;
        // The viewport owns the 2D mapping and the work plane; reuse it rather
        // than re-deriving a second formula (audit U07 "绘制与拾取一致").
        self.viewport
            .screen_to_world(canvas_logical, self.canvas.size_logical)
    }

    /// The `world_per_px` a measurement snap should use for this canvas.
    ///
    /// Derived from the same camera the mapping uses, so a tolerance in logical
    /// pixels converts to the same world scale that a pick would.
    pub fn world_per_px(&self) -> f64 {
        self.viewport.world_per_px()
    }

    /// The work plane the pick maps onto (surface `z` when the view is plan).
    pub fn work_plane(&self) -> WorkPlane {
        self.viewport.work_plane
    }

    /// A world-space pan delta equivalent to a physical-pixel drag.
    ///
    /// The renderer works in logical pixels, so a pointer delta is already in
    /// logical units; converting through `dpi_scale` would double-count it. This
    /// helper exists to keep that decision in one place: physical pixels are
    /// converted *down* to logical before applying `world_per_px`.
    pub fn pan_delta_world(&self, physical_delta: [f64; 2]) -> Option<[f64; 2]> {
        if !self.canvas.is_valid() || !finite2(physical_delta) {
            return None;
        }
        let scale = self.world_per_px();
        let logical_dx = physical_delta[0] / self.canvas.dpi_scale;
        let logical_dy = physical_delta[1] / self.canvas.dpi_scale;
        Some([logical_dx * scale, logical_dy * scale])
    }
}
/// Recompute a viewport's logical size from new canvas metrics without touching
/// the camera, so a resize/rotation keeps the *centre* of the view fixed.
pub fn apply_canvas_metrics(viewport: &mut Viewport, canvas: &CanvasMetrics) -> CadResult<()> {
    if !canvas.is_valid() {
        return Err(cad_domain::CadError::InvalidInput(
            "canvas metrics are degenerate (size/DPI must be finite and positive)".into(),
        ));
    }
    viewport.logical_size = canvas.size_logical;
    viewport.dpi_scale = canvas.dpi_scale;
    Ok(())
}
/// Fold safe-area insets into a surface rectangle, producing the canvas metrics.
///
/// `safe_insets` is ordered `[top, right, bottom, left]` in logical pixels
/// (matching CSS `env(safe-area-inset-*)`). The canvas origin shifts in by the
/// left/top inset
/// and the canvas size shrinks by the sum of the opposing insets, so the host
/// supplies the canvas rect **minus** the safe area (audit U07,
/// `docs/input.md` §3).
///
/// The insets are logical-pixel geometry: the DPI scale is carried through
/// unchanged and `CanvasMetrics::size_physical` owns the logical→physical
/// conversion, so DPR=1/2/3 map the same logical point to the same world point.
///
/// Degenerate input is rejected explicitly with `None` — a non-finite or
/// negative inset, a non-finite/non-positive surface size or origin, or insets
/// that leave no canvas. Insets are never clamped or invented, so a host that
/// cannot measure them must pass explicit zeros (see the Linux host) rather than
/// guess.
pub fn inset_canvas_metrics(
    surface_origin_logical: [f64; 2],
    surface_size_logical: [f64; 2],
    safe_insets: [f64; 4],
    dpi_scale: f64,
) -> Option<CanvasMetrics> {
    if !finite2(surface_origin_logical) || !finite2(surface_size_logical) {
        return None;
    }
    if surface_size_logical[0] <= 0.0 || surface_size_logical[1] <= 0.0 {
        return None;
    }
    // A negative or non-finite inset is not a smaller margin to clamp away: it
    // means the host could not measure the safe area, so it is refused.
    if safe_insets
        .iter()
        .any(|inset| !inset.is_finite() || *inset < 0.0)
    {
        return None;
    }
    let [top, right, bottom, left] = safe_insets;
    let canvas = CanvasMetrics::new(
        [
            surface_origin_logical[0] + left,
            surface_origin_logical[1] + top,
        ],
        [
            surface_size_logical[0] - left - right,
            surface_size_logical[1] - top - bottom,
        ],
        dpi_scale,
    );
    // `is_valid` re-checks the reduced size and the DPI, so an over-large inset
    // (no canvas left) or a non-positive DPI is an explicit `None`.
    canvas.is_valid().then_some(canvas)
}
/// Map a layout-panel `SpaceSelection` to the validated `SwitchSpace` payload.
///
/// The UI host installs a layout-switch sink that dispatches
/// the same command the layout rows use (`CommandId::SwitchSpace`); naming the
/// payload here keeps the host and the UI from drifting on the mapping. It does
/// **not** validate
/// the layout: the command layer refuses an unknown `LayoutId` against the real
/// layout table, so an unknown space is an explicit failure, never a silent
/// success or a database mutation (`docs/layouts.md` §4).
pub fn space_switch_payload(space: cad_representation::SpaceSelection) -> crate::CommandPayload {
    crate::CommandPayload::Space(match space {
        cad_representation::SpaceSelection::Model => cad_domain::SpaceId::Model,
        cad_representation::SpaceSelection::Paper(id) => cad_domain::SpaceId::Paper(id),
    })
}

// --- U08 status -------------------------------------------------------------
/// A brief status-bar model. Deliberately small: the full diagnostic detail
/// lives in [`DiagnosticsModel`], not in a single status line (audit U08 "单行
/// 状态栏只显示首条诊断").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusModel {
    pub loading: LoadingState,
    /// The active tool, for the "current tool" hint (audit U04).
    pub tool: ToolStatus,
    /// Unit label of the open document, or `None` when unknown.
    pub units: Option<String>,
}
/// Coarse load state shown in the status bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadingState {
    Idle,
    Opening { label: String },
    Error { message: String },
}
/// A short, non-localized tool hint for the status bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolStatus {
    None,
    Select,
    Pan,
    Measure,
    /// A multi-touch/pointer gesture is navigating the view.
    Navigating,
}
impl StatusModel {
    /// Derive a status model from the live session.
    pub fn from_session(
        session: &SessionState,
        units: Option<String>,
        loading: LoadingState,
    ) -> Self {
        let tool = match &session.tool {
            ToolState::Idle => ToolStatus::None,
            ToolState::Selecting => ToolStatus::Select,
            // The legacy status projection has no draw-specific catalog value;
            // preview/status panels consume the typed draw snapshot directly.
            ToolState::Drawing(_) => ToolStatus::None,
            ToolState::Measuring(_) => ToolStatus::Measure,
            ToolState::Panning => ToolStatus::Pan,
        };
        StatusModel {
            loading,
            tool,
            units,
        }
    }

    /// A one-line summary for the status bar. Never contains the first
    /// diagnostic message: detail belongs in the diagnostics drawer.
    pub fn summary_line(&self) -> String {
        let loading = match &self.loading {
            LoadingState::Idle => "就绪",
            LoadingState::Opening { .. } => "加载中",
            LoadingState::Error { .. } => "打开失败",
        };
        let tool = match self.tool {
            ToolStatus::None => "无工具",
            ToolStatus::Select => "选择",
            ToolStatus::Pan => "平移",
            ToolStatus::Measure => "测量",
            ToolStatus::Navigating => "浏览",
        };
        let units = self.units.as_deref().unwrap_or("单位未知");
        format!("{loading} · {tool} · {units}")
    }
}
/// Object-level diagnostics summary for the drawer (audit U08).
///
/// Wraps [`DiagnosticsModel`] so every object and every reason survives; a UI
/// must render the drawer from this, not from `summary_line`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DiagnosticsDrawer {
    pub model: DiagnosticsModel,
    /// The backend actually in use, when known (audit U08 "实际后端").
    pub backend: Option<String>,
    /// Recovery actions the user can take, as stable codes (localized by UI).
    pub recovery_actions: Vec<String>,
}
impl DiagnosticsDrawer {
    pub fn new() -> Self {
        DiagnosticsDrawer::default()
    }

    /// The document-level summary; keeps counts for every completeness bucket.
    pub fn summary(&self) -> DiagnosticsSummary {
        self.model.summary()
    }

    /// Every object with at least one reason, in insertion order. The UI must
    /// show all of them, not just the first.
    pub fn objects_with_reasons(&self) -> Vec<&cad_diagnostics::ObjectDiagnostics> {
        self.model
            .objects
            .iter()
            .filter(|entry| !entry.reasons.is_empty())
            .collect()
    }

    /// The total number of reasons across objects and document level.
    pub fn reason_count(&self) -> usize {
        self.summary().reasons
    }

    /// Whether the drawer has anything other than "complete".
    pub fn has_findings(&self) -> bool {
        !self.summary().complete
    }
}
