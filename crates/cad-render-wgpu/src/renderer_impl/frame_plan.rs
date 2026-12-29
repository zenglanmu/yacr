
/// Everything the plan phase hands to the frame's uniform/encode phases.
pub(super) struct FramePlan {
    pub(super) progressive_restarts: u64,
    /// Accepted base opaque/transparent indices (taken from the renderer's
    /// scratch buffers; the caller returns them when the frame finishes).
    pub(super) opaque: Vec<usize>,
    pub(super) transparent: Vec<usize>,
    pub(super) cull: ChunkCull,
    pub(super) draw_images: Vec<usize>,
    pub(super) budget_plan: plan::GpuPlan,
    pub(super) invisible_batches: usize,
    pub(super) active_budget: FrameBudget,
    pub(super) pacing_mode: pacing::PacingMode,
    pub(super) paced_scale: f64,
    pub(super) pacing_cost_ema_ms: f64,
    pub(super) clear_color: bool,
    pub(super) clear_depth: bool,
    pub(super) use_pulled: bool,
    pub(super) overlay_plan: OverlayPlan,
    pub(super) plan_ms: f64,
    pub(super) lineweight_not_drawn: Vec<LineweightNotDrawn>,
    /// The frame's cast-shadow pass, or `None` when off/2D/no mesh.
    pub(super) shadow: Option<ShadowPlan>,
}
