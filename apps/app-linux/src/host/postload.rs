//! Env-gated, bounded post-load pan evidence driver (default OFF). Pure
//! decision helpers plus the main-thread tick driver; never a fake pass.

#![allow(unused_imports, unused_macros)]
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::{lock, lock_telemetry, RenderTelemetry, Shared, CAD, WEBVIEW};

mod actual_render_summary;
mod drive_postload_pan;
pub(crate) use actual_render_summary::{
    decode_eval_payload, is_nonfatal_gpu_warning, label_file_name, pan_report_matches_run,
    parse_pan_report, parse_pan_run_id, postload_pan_camera_changed, postload_pan_final_ok,
    postload_pan_gesture_complete, postload_pan_import_ready, postload_pan_step,
    ActualRenderSummary, PanReport, PostloadPanAction, PostloadPanPhase, PostloadPanState,
    GPU_PULLED_VRAM_WARNING, POSTLOAD_PAN_FINAL_GRACE, POSTLOAD_PAN_GESTURE_BUDGET,
    POSTLOAD_PAN_GESTURE_MS, POSTLOAD_PAN_MAX_GESTURES, POSTLOAD_PAN_MIN_ADMITTED_MOVES,
    POSTLOAD_PAN_MIN_ADMITTED_UPS, POSTLOAD_PAN_MIN_JS_MOVES, POSTLOAD_PAN_OVERALL,
    POSTLOAD_PAN_POLL,
};
pub use drive_postload_pan::requested_exit_code;
pub(crate) use drive_postload_pan::{
    drive_postload_pan, exit_postload_pan, resolve_process_exit, run_postload_pan_gesture,
    run_postload_pan_report,
};
