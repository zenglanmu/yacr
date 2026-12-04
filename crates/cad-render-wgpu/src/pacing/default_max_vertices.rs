#![allow(unused_imports, unused_macros)]
use super::*;

/// Un-paced product ceiling on vertices per frame (the static pre-pacing budget).
pub const DEFAULT_MAX_VERTICES: usize = 32_000_000;
/// Un-paced product ceiling on triangles per frame (the static pre-pacing budget).
pub const DEFAULT_MAX_TRIANGLES: usize = 8_000_000;
/// Un-paced product ceiling on upload bytes per frame (not enforced in product).
pub const DEFAULT_MAX_BYTES: usize = usize::MAX;
/// Default target for `cpu_ms + wait_ms`: ~13 ms leaves headroom inside 16.7 ms.
pub const DEFAULT_TARGET_MS: f64 = 13.0;
/// Lower clamp on the adaptive scale.
pub const MIN_SCALE: f64 = 0.05;
/// Upper clamp on the adaptive scale.
pub const MAX_SCALE: f64 = 4.0;
/// Weight of a new observation in the cost EWMA.
pub const EWMA_NEW_WEIGHT: f64 = 0.25;
/// Upper deadband edge, as a factor of the target.
pub const OVER_THRESHOLD: f64 = 1.05;
/// Lower deadband edge, as a factor of the target.
pub const UNDER_THRESHOLD: f64 = 0.95;
/// Consecutive over-target observations before one fast-down step.
pub const OVER_STREAK_LIMIT: u32 = 2;
/// Consecutive under-target observations before one slow-up step.
pub const UNDER_STREAK_LIMIT: u32 = 8;
/// Fast-down gain.
pub const DOWN_GAIN: f64 = 0.75;
/// Slow-up gain.
pub const UP_GAIN: f64 = 1.08;
/// Identifier carried by an over-budget reason produced by the progress floor.
///
/// The diagnostic **code** stays `render.frame_over_budget`; this is the
/// category parameter that says the frame crossed the *paced* page budget only
/// because a floor batch was forced to make progress.
pub const PACING_FLOOR_REASON: &str = "pacing-floor";
/// The observable pacing regime reported on [`crate::FrameStats::pacing`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacingMode {
    /// Progressive rendering with a usable completion signal: the page budget
    /// is the scaled budget and every observed frame feeds the controller.
    Active,
    /// No completion signal exists (the wasm non-blocking poll path), so the
    /// measured wait is not a frame cost. The static ceiling is used unchanged
    /// (bit-identical to the pre-pacing behaviour).
    DisabledNoCompletionSignal,
    /// The renderer is not paging (non-progressive), so the whole scene is
    /// planned against the static ceiling. Nothing to pace.
    AtCeiling,
}
impl PacingMode {
    /// Stable lowercase name for `FrameStats::pacing` and host probe lines.
    pub fn as_str(self) -> &'static str {
        match self {
            PacingMode::Active => "active",
            PacingMode::DisabledNoCompletionSignal => "disabled-no-completion-signal",
            PacingMode::AtCeiling => "at-ceiling",
        }
    }
}
/// Adaptive controller state.
///
/// `seeded == false` means no observation has been folded in yet; the next
/// accepted sample seeds [`PacingState::cost_ema_ms`] instead of adapting.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PacingState {
    /// Multiplier applied to the un-paced vertex/triangle ceiling.
    pub scale: f64,
    /// EWMA of the observed `cpu_ms + wait_ms`, in milliseconds.
    pub cost_ema_ms: f64,
    /// Target for `cpu_ms + wait_ms`, in milliseconds.
    pub target_ms: f64,
    /// Consecutive over-target frames (reset by the deadband/opposite streak).
    pub over_streak: u32,
    /// Consecutive under-target frames (reset by the deadband/opposite streak).
    pub under_streak: u32,
    /// Whether the EWMA has been seeded from a real observation.
    pub seeded: bool,
}
impl PacingState {
    /// A fresh controller at `scale = 1.0` with no cost knowledge. An invalid
    /// (non-finite or non-positive) target falls back to
    /// [`DEFAULT_TARGET_MS`] rather than producing a nonsense budget.
    pub fn new(target_ms: f64) -> Self {
        PacingState {
            scale: 1.0,
            cost_ema_ms: 0.0,
            target_ms: sanitize_target_ms(target_ms),
            over_streak: 0,
            under_streak: 0,
            seeded: false,
        }
    }
}
impl Default for PacingState {
    fn default() -> Self {
        PacingState::new(DEFAULT_TARGET_MS)
    }
}
/// One observed frame's cost signal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    /// Renderer-measured CPU milliseconds (plan/uniform/encode/submit).
    pub cpu_ms: f64,
    /// Renderer-measured blocking-poll milliseconds (GPU wait).
    pub wait_ms: f64,
    /// Batches accepted by this frame's page plan. A frame that accepted no
    /// batch is not a cost observation (it drew nothing to pay for).
    pub accepted: usize,
    /// The controller's cost knowledge was reset before this frame (a
    /// base-changing scene mutation / `clear_batches` / a new device generation).
    /// This sample seeds the EWMA and does **not** adapt. A camera move is *not*
    /// a restart, and neither is a suffix-only overlay commit: cost knowledge is
    /// scene-specific, not view-specific, and a suffix commit leaves the base
    /// draw-cost profile unchanged.
    pub restart: bool,
}
/// Sanitise a user-supplied target: finite and positive, else the default.
pub fn sanitize_target_ms(target_ms: f64) -> f64 {
    if target_ms.is_finite() && target_ms > 0.0 {
        target_ms
    } else {
        DEFAULT_TARGET_MS
    }
}
pub(crate) fn sanitize_ms(value: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}
pub(crate) fn scaled_limit(limit: usize, scale: f64) -> usize {
    // `usize::MAX` must stay unenforced instead of losing precision through f64.
    if limit == usize::MAX {
        return usize::MAX;
    }
    let scaled = (limit as f64 * scale).round();
    if !scaled.is_finite() || scaled <= 0.0 {
        1
    } else {
        (scaled as usize).max(1)
    }
}
/// Apply `scale` to an un-paced [`FrameBudget`], preserving the vertex/triangle
/// ratio and the byte limit.
///
/// The renderer uses this against its own configurable `Renderer::frame_budget`
/// (tests inject tiny ceilings); [`step`] additionally returns the budget
/// derived from the product defaults so the pure controller is self-contained.
pub fn apply_scale(ceiling: &FrameBudget, scale: f64) -> FrameBudget {
    let scale = if scale.is_finite() {
        scale.clamp(MIN_SCALE, MAX_SCALE)
    } else {
        1.0
    };
    FrameBudget {
        max_vertices: scaled_limit(ceiling.max_vertices, scale),
        max_triangles: scaled_limit(ceiling.max_triangles, scale),
        max_bytes: ceiling.max_bytes,
    }
}
/// The canonical product page budget for `scale` (8M/2M, bytes unenforced).
pub fn canonical_budget(scale: f64) -> FrameBudget {
    apply_scale(
        &FrameBudget {
            max_vertices: DEFAULT_MAX_VERTICES,
            max_triangles: DEFAULT_MAX_TRIANGLES,
            max_bytes: DEFAULT_MAX_BYTES,
        },
        scale,
    )
}
/// Raise the adaptive scale to the un-paced ceiling for the settling walk.
///
/// This is a **policy** step, not cost knowledge: `cost_ema_ms`, `seeded` and
/// `target_ms` are retained; only the multiplier moves (and the streaks clear).
/// Camera motion may have driven the scale down for responsiveness; once the
/// camera is idle the remaining pages should use the full ceiling so the final
/// image completes quickly. The controller re-shrinks on two consecutive
/// over-target frames if a boosted page is genuinely too heavy.
pub fn boost_scale(mut state: PacingState) -> PacingState {
    state.scale = state.scale.max(1.0);
    state.over_streak = 0;
    state.under_streak = 0;
    state
}
/// Fold one observed frame into the controller and return the next state plus
/// the canonical product budget for its scale.
///
/// A frame that accepted no batch ([`Sample::accepted`] `== 0`) is ignored: it
/// performed no page work, so its cost is not a signal about page size.
pub fn step(mut state: PacingState, sample: Sample) -> (PacingState, FrameBudget) {
    if sample.accepted == 0 {
        return (state, canonical_budget(state.scale));
    }
    let cost = sanitize_ms(sample.cpu_ms) + sanitize_ms(sample.wait_ms);
    // First observation seeds the EWMA; no shrink before the third observed
    // frame (a shrink needs two over-target samples after the seed).
    if !state.seeded || sample.restart {
        state.cost_ema_ms = cost;
        state.seeded = true;
        state.over_streak = 0;
        state.under_streak = 0;
        return (state, canonical_budget(state.scale));
    }
    state.cost_ema_ms = EWMA_NEW_WEIGHT * cost + (1.0 - EWMA_NEW_WEIGHT) * state.cost_ema_ms;
    let high = state.target_ms * OVER_THRESHOLD;
    let low = state.target_ms * UNDER_THRESHOLD;
    if state.cost_ema_ms > high {
        state.over_streak = state.over_streak.saturating_add(1);
        state.under_streak = 0;
        if state.over_streak >= OVER_STREAK_LIMIT {
            state.scale = (state.scale * DOWN_GAIN).clamp(MIN_SCALE, MAX_SCALE);
            state.over_streak = 0;
        }
    } else if state.cost_ema_ms < low {
        state.under_streak = state.under_streak.saturating_add(1);
        state.over_streak = 0;
        if state.under_streak >= UNDER_STREAK_LIMIT {
            state.scale = (state.scale * UP_GAIN).clamp(MIN_SCALE, MAX_SCALE);
            state.under_streak = 0;
        }
    } else {
        // Inside the deadband: neither direction is asserting itself.
        state.over_streak = 0;
        state.under_streak = 0;
    }
    (state, canonical_budget(state.scale))
}
