#![allow(unused_imports, unused_macros)]
use super::*;

/// A compact summary of the latest **actual** render (for the post-load driver's
/// readiness/final-frame admission). Not a replay of stats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ActualRenderSummary {
    pub(crate) render_seq: u64,
    pub(crate) view_revision: u64,
    pub(crate) device_epoch: u64,
}
/// Bounded post-load pan driver phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PostloadPanPhase {
    /// Waiting for the **requested** drawing (not the demo placeholder) to be
    /// imported, presented, and actually rendered at the current view/device.
    WaitingReady,
    /// Gesture dispatched; waiting for its structured completion report.
    Gesture,
    /// Gesture proven complete; waiting for the final rendered+presented frame.
    AwaitingFinal,
    Finished,
    Failed,
}
/// What the bounded post-load pan driver should do next (pure decision).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PostloadPanAction {
    None,
    StartGesture,
    PollReport,
    BeginFinal,
    Finish,
    Fail,
}
/// Parsed structured gesture report (from the RUNID-tracked eval-response marker).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct PanReport {
    pub(crate) run_id: u64,
    pub(crate) done: bool,
    pub(crate) moves: u64,
    pub(crate) downs: u64,
    pub(crate) ups: u64,
    pub(crate) elapsed_ms: i64,
    pub(crate) failed: bool,
}
/// Minimum JS-side moves proving the loop actually advanced.
pub(crate) const POSTLOAD_PAN_MIN_JS_MOVES: u64 = 60;
/// Minimum HOST-admitted moves/ups proving the gesture reached the IPC path.
pub(crate) const POSTLOAD_PAN_MIN_ADMITTED_MOVES: u64 = 1;
pub(crate) const POSTLOAD_PAN_MIN_ADMITTED_UPS: u64 = 1;
/// The JS gesture duration (mirrors `POSTLOAD_PAN_JS` `DURATION`).
pub(crate) const POSTLOAD_PAN_GESTURE_MS: i64 = 8000;
/// Bounded post-load pan driver state (`YACR_PROBE_POSTLOAD_PAN`). Default OFF and
/// independent of the input/lifecycle drivers.
pub(crate) struct PostloadPanState {
    pub(super) started: Instant,
    pub(super) overall_deadline: Instant,
    pub(crate) phase: PostloadPanPhase,
    /// View revision before the gesture (the pan must move away from it).
    pub(super) start_view_revision: u64,
    /// Actual-render sequence observed when the gesture report completed (the
    /// final frame must be a strictly newer actual render).
    pub(super) end_render_seq: u64,
    /// Next structured report poll.
    pub(super) poll_at: Option<Instant>,
    /// Bound for the final frame after the gesture completes.
    pub(super) final_deadline: Option<Instant>,
    /// Host-admitted gesture inputs during the run.
    pub(crate) admitted_moves: u64,
    pub(crate) admitted_ups: u64,
    /// A `resize` input arrived while the gesture/final wait was active: any
    /// resulting view change is not attributable to the pan → explicit failure.
    pub(crate) concurrent_resize: bool,
    /// Latest parsed report (RUNID-tracked).
    pub(super) report: Option<PanReport>,
    /// How many gestures this run performs (default 1 = unchanged semantics;
    /// `YACR_PROBE_POSTLOAD_PAN_GESTURES`).
    pub(super) gestures_target: u32,
    /// Gestures already settled in this run.
    pub(super) gestures_done: u32,
    /// The unique run id captured from the gesture response; a report with a
    /// different id is rejected.
    pub(super) expected_run_id: Option<u64>,
}
/// Total bound for the whole driver (import + present + gesture + final frame).
pub(crate) const POSTLOAD_PAN_OVERALL: Duration = Duration::from_secs(90);
/// Grace after the ~8 s gesture for the final frame to be rendered AND presented.
pub(crate) const POSTLOAD_PAN_FINAL_GRACE: Duration = Duration::from_secs(10);
/// Extra overall budget allowed per additional gesture (`N - 1` more settle
/// commits); the default `N == 1` therefore keeps the historical 90 s bound.
pub(crate) const POSTLOAD_PAN_GESTURE_BUDGET: Duration = Duration::from_secs(15);
/// Upper bound on `YACR_PROBE_POSTLOAD_PAN_GESTURES` (bounded evidence runs only).
pub(crate) const POSTLOAD_PAN_MAX_GESTURES: u32 = 10;
/// Structured report poll interval.
pub(crate) const POSTLOAD_PAN_POLL: Duration = Duration::from_millis(250);
impl PostloadPanState {
    pub(crate) fn new() -> Self {
        let started = Instant::now();
        let gestures_target = std::env::var("YACR_PROBE_POSTLOAD_PAN_GESTURES")
            .ok()
            .and_then(|value| value.trim().parse::<u32>().ok())
            .unwrap_or(1)
            .clamp(1, POSTLOAD_PAN_MAX_GESTURES);
        Self {
            started,
            overall_deadline: started
                + POSTLOAD_PAN_OVERALL
                + POSTLOAD_PAN_GESTURE_BUDGET * (gestures_target - 1),
            gestures_target,
            gestures_done: 0,
            phase: PostloadPanPhase::WaitingReady,
            start_view_revision: 0,
            end_render_seq: 0,
            poll_at: None,
            final_deadline: None,
            admitted_moves: 0,
            admitted_ups: 0,
            concurrent_resize: false,
            report: None,
            expected_run_id: None,
        }
    }
}
/// The file-name component of a document label (a path or a bare name).
pub(crate) fn label_file_name(label: &str) -> &str {
    label.rsplit(['/', '\\']).next().unwrap_or(label)
}
/// The stable status token for the non-fatal GPU pulled-copy fallback warning
/// (shared contract with the engine and the React notice).
pub(crate) const GPU_PULLED_VRAM_WARNING: &str = "gpu.pulled.insufficient-vram";
/// Whether a status error is the informational GPU fallback warning rather than
/// a load/import failure. The warning is surfaced to the user separately; it
/// must not keep the post-load gesture driver in `WaitingReady`.
pub(crate) fn is_nonfatal_gpu_warning(error: &str) -> bool {
    error.starts_with(GPU_PULLED_VRAM_WARNING)
}
/// Admission for starting the gesture: the **requested** drawing — not the
/// `yacr-demo` placeholder — has been imported (a verified import transition with
/// no pending load and no error, and its document label matches the requested
/// file name), it is **presented**, AND the latest actual render matches the
/// current view revision and device epoch. Never an entity count or a fixed delay.
pub(crate) fn postload_pan_import_ready(
    loading: bool,
    error: Option<&str>,
    document_label: Option<&str>,
    import_count: u64,
    requested_file_name: &str,
) -> bool {
    if loading || error.is_some_and(|error| !is_nonfatal_gpu_warning(error)) || import_count == 0 {
        return false;
    }
    document_label.is_some_and(|label| label_file_name(label) == requested_file_name)
}
/// Decode a Tauri/GTK eval-callback payload.
///
/// `eval_with_callback` hands back the JS result **JSON-encoded**: a string
/// result arrives as `"run=1 … failed="` (quotes and escapes). Decode that with
/// `serde_json::from_str::<String>` when it is a JSON string, and accept a raw
/// marker unchanged. Returns `None` for neither.
pub(crate) fn decode_eval_payload(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.starts_with('"') {
        return serde_json::from_str::<String>(trimmed).ok();
    }
    if trimmed.is_empty() {
        return None;
    }
    Some(trimmed.to_string())
}
/// Parse the unique `run=N` id from a gesture/report marker (decoding a quoted
/// eval payload first). `None` when absent/malformed.
pub(crate) fn parse_pan_run_id(text: &str) -> Option<u64> {
    let decoded = decode_eval_payload(text)?;
    for field in decoded.split_whitespace() {
        if let Some(value) = field.strip_prefix("run=") {
            return value.parse().ok();
        }
    }
    None
}
/// Parse the structured report marker `run=N done=… moves=N downs=N ups=N
/// elapsed_ms=N failed=…`, decoding the JSON-quoted eval payload first
/// (`"run=1 …"`). `None` when the marker is absent/malformed or has no `run=`.
pub(crate) fn parse_pan_report(raw: &str) -> Option<PanReport> {
    let text = decode_eval_payload(raw)?;
    if !text.contains("run=") {
        return None;
    }
    let mut report = PanReport::default();
    let mut seen_run = false;
    for field in text.split_whitespace() {
        let Some((key, value)) = field.split_once('=') else {
            continue;
        };
        match key {
            "run" => {
                report.run_id = value.parse().ok()?;
                seen_run = true;
            }
            "done" => report.done = value == "true",
            "moves" => report.moves = value.parse().unwrap_or(0),
            "downs" => report.downs = value.parse().unwrap_or(0),
            "ups" => report.ups = value.parse().unwrap_or(0),
            "elapsed_ms" => report.elapsed_ms = value.parse().unwrap_or(-1),
            // A non-empty `failed=` means the JS recorded a failure.
            "failed" => report.failed = !value.is_empty(),
            _ => {}
        }
    }
    seen_run.then_some(report)
}
/// Whether a parsed report belongs to the expected unique run id (`None` expected
/// accepts the first report; a mismatched id is a stale/foreign report).
pub(crate) fn pan_report_matches_run(expected: Option<u64>, report: &PanReport) -> bool {
    expected.is_none_or(|id| id == report.run_id)
}
/// Whether the gesture is proven complete: the report is done without failure,
/// the JS loop advanced (moves) and ended (`up`), the elapsed time covers the
/// gesture duration, AND the host actually admitted moves and an up.
pub(crate) fn postload_pan_gesture_complete(
    report: Option<&PanReport>,
    admitted_moves: u64,
    admitted_ups: u64,
) -> bool {
    report.is_some_and(|report| {
        report.done
            && !report.failed
            && report.ups >= 1
            && report.moves >= POSTLOAD_PAN_MIN_JS_MOVES
            && report.elapsed_ms >= POSTLOAD_PAN_GESTURE_MS
            && admitted_moves >= POSTLOAD_PAN_MIN_ADMITTED_MOVES
            && admitted_ups >= POSTLOAD_PAN_MIN_ADMITTED_UPS
    })
}
/// Whether the gesture actually changed the camera away from the start view.
pub(crate) fn postload_pan_camera_changed(
    actual: Option<&ActualRenderSummary>,
    start_view_revision: u64,
) -> bool {
    actual.is_some_and(|actual| actual.view_revision != start_view_revision)
}
/// Admission for the final frame: the requested drawing is presented AND a **new**
/// actual render (render_seq beyond the gesture end) landed at a view different
/// from the pre-gesture one. A concurrent WM resize can never satisfy this.
pub(crate) fn postload_pan_final_ok(
    presented: bool,
    actual: Option<&ActualRenderSummary>,
    start_view_revision: u64,
    end_render_seq: u64,
) -> bool {
    presented
        && actual.is_some_and(|actual| {
            actual.render_seq > end_render_seq && actual.view_revision != start_view_revision
        })
}
/// Pure step decision for the bounded post-load pan driver.
#[allow(clippy::too_many_arguments)]
pub(crate) fn postload_pan_step(
    phase: PostloadPanPhase,
    ready: bool,
    gesture_complete: bool,
    final_ok: bool,
    concurrent_resize: bool,
    overall_timed_out: bool,
    final_timed_out: bool,
) -> PostloadPanAction {
    match phase {
        PostloadPanPhase::WaitingReady => {
            if ready {
                PostloadPanAction::StartGesture
            } else if overall_timed_out {
                PostloadPanAction::Fail
            } else {
                PostloadPanAction::None
            }
        }
        PostloadPanPhase::Gesture => {
            if concurrent_resize {
                PostloadPanAction::Fail
            } else if gesture_complete {
                PostloadPanAction::BeginFinal
            } else if overall_timed_out {
                PostloadPanAction::Fail
            } else {
                PostloadPanAction::PollReport
            }
        }
        PostloadPanPhase::AwaitingFinal => {
            if concurrent_resize {
                PostloadPanAction::Fail
            } else if final_ok {
                PostloadPanAction::Finish
            } else if final_timed_out || overall_timed_out {
                PostloadPanAction::Fail
            } else {
                PostloadPanAction::None
            }
        }
        PostloadPanPhase::Finished | PostloadPanPhase::Failed => PostloadPanAction::None,
    }
}
