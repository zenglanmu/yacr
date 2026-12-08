//! Owner-thread render session state and CPU scene preparation.
#![allow(unused_imports, unused_macros)]
use cad_app::layers::LayerOverrideSet;
use cad_app::recovery::{ActiveBackendKind, BackendFailure, BackendOutcome};
use cad_app::render_scene as controller;
use cad_app::render_scene::{
    CadSceneController, DecodedImageCache, DisplaySettings, DrawingEditReceipt, OverlayInputs,
    SnapHint,
};
use cad_app::vendor::VendorRepresentationStore;
use cad_app::{Camera, MeasurementPreview, ProjectionKind, SelectionSet};
use cad_db::DrawingDatabase;
use cad_domain::{CadError, CadResult, DocumentId, Point3, SpaceId};
/// Re-exported so platform adapters (for example Android) can name a render
/// session's backend preference without depending on `cad-render-wgpu`.
pub use cad_render_wgpu::BackendPreference;
use cad_render_wgpu::{
    wgpu, ActiveBackend, GpuBudgetConfig, GpuMemoryRefusal, GpuMemoryReport, RenderError,
};
use cad_representation::{FontEngine, SpaceSelection};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

// `std::time::Instant::now()` panics on wasm32-unknown-unknown ("time not
// implemented on this platform"); `web-time` re-exports std off wasm, so this is
// a no-op for every native host and the only monotonic source here.
use web_time::Instant;

#[cfg(not(target_arch = "wasm32"))]
mod preparation;
#[cfg(not(target_arch = "wasm32"))]
use preparation::{NativePreparation, PreparationInput};
mod camera;
mod runtime;
pub use camera::{
    camera2d_from_params, camera3d_from_params, fit_camera, place_canvas_camera2d, BridgeCamera,
};
use runtime::CadRenderRuntime;
pub use runtime::{
    render_target_size, FrameBinding, FrameCompleteness, PresentedFrame, RenderLifecycle,
    RenderStatsObservation, RuntimeDiagnostics, UploadDiagnostics, UploadTimingObservation,
};

mod capture;
mod diagnostics;
mod host_error;
mod session_display;
mod session_gpu;
mod session_impl;
mod session_msaa;
mod session_ready;
pub use capture::CapturedPng;
pub use diagnostics::{RenderDiagnostics, RenderGateReason};

pub use cad_app::viewer_config::OverlayVisibility;

mod advance_input;
mod backend_kind;
#[cfg(test)]
mod contracts;
#[cfg(test)]
mod tests;
pub use advance_input::RenderSessionHandle;
pub(crate) use advance_input::{
    current_ready_scene, publish_controller, resident_scene_presentable, same_arc_option,
};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use advance_input::{
    preparation_input, prepare_full_base_synchronously, prepare_synchronously,
};
#[cfg(target_arch = "wasm32")]
pub(crate) use advance_input::{prepare_full_base_synchronously, prepare_synchronously};
pub(crate) use backend_kind::{
    backend_kind, grid_refresh_label, preference_choice, viewport_world_bounds, BaseInputIdentity,
    State, CAMERA_SETTLE_TIMEOUT, NAVIGATION_SETTLE_TIMEOUT,
};
pub use backend_kind::{space_selection, FogSnapshot, IncomingDocument, RenderWake, ViewSnapshot};
