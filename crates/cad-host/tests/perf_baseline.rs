//! CPU-cost baseline harness for pan/zoom viewport changes.
//!
//! ## What it measures
//!
//! Per pan step / zoom step, the wall time of the *real* host path:
//!
//! 1. an [`InteractionRequest::Pointer`] (pan drag) or
//!    [`InteractionRequest::Scroll`] (zoom) dispatched through
//!    [`EngineClient::dispatch`], exactly as the React host does via
//!    `session.handle_input` → `HostCore::dispatch_interaction`; the host
//!    internally runs `HostCore::immediate_command(CommandId::Pan | Zoom, …)`
//!    and the post-business `sync_render`;
//! 2. settling the CPU scene-preparation pipeline (`poll_preparation` until the
//!    worker is idle), which includes the O(#entities) overlay rebuild
//!    (`DrawingDatabase::bounds()` inside the transient-overlay build) triggered
//!    by every `viewport_bounds` change.
//!
//! The drawing is opened through the real import pipeline
//! (`HostCore::deliver_external_open` → `HostController::open_bytes` /*acadrust*/).
//!
//! ## Honest scope
//!
//! * CPU only. No wgpu frame is drawn and no GPU is touched; this is the
//!   command + preparation cost, not a render/GPU cost.
//! * Synthetic/office machine timing, for a BEFORE/AFTER comparison of the same
//!   machine and build profile — not an absolute performance claim.
//! * Not part of the default CI gates (`#[ignore]`). Run explicitly, see the
//!   reproduction commands written into the output report.
//!
//! ## Inputs
//!
//! * `YACR_PERF_DWGS` — colon-separated DWG paths (preferred; used to run both
//!   fixtures). Falls back to `YACR_TEST_DWG` (single path). Absent → clean skip.
//! * `YACR_PERF_STEPS` — steps per motion (default 30).
//! * `YACR_PERF_WARMUP` — warmup steps per motion (default 5).
//! * `YACR_PERF_OUT` — output directory (default `/tmp/opencode/yacr-perf/<unix>`).

#![allow(unused_imports, unused_macros)]
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use cad_app::interaction::{
    InteractionRequest, Modifiers, PointInput, PointerButton, PointerId, PointerKind, PointerPhase,
};
use cad_app::render_scene::{model_scene_merge_stats, SceneAssemblyStats};
use cad_domain::{Point3, TaskStamp};
use cad_engine::protocol::{EngineClient, EngineRequest};
use cad_engine::render::RenderSessionHandle;
use cad_host::{HostCore, HostOptions, HostPlatform, StartDocument, UnsupportedResources};
use cad_platform::{
    ConfigLoad, ConfigStore, FileEvent, FileTarget, HostCapabilities, PlatformFiles, SavePurpose,
    SurfaceMetrics, SurfaceSource,
};

// --- test-local platform fakes ---------------------------------------------

#[path = "perf_baseline/perf_baseline_no_files.rs"]
mod perf_baseline_no_files;
#[path = "perf_baseline/perf_baseline_write_report.rs"]
mod perf_baseline_write_report;
pub(crate) use perf_baseline_no_files::{
    build_core, drawing_center, measure_bounds, measure_merge, open_dwg, percentiles, pointer,
    refit, run_fixture, scroll, settle, stats_row, timed_pan, timed_zoom, FixtureResult, NoConfig,
    NoFiles, Stats, TestSurface,
};
pub(crate) use perf_baseline_write_report::{
    env_usize, output_dir, pan_zoom_cpu_baseline, per_entity, ratio, short, stats_json,
    timestamp_human, write_report, write_summary,
};
