//! Derived GPU state. Never builds representations or owns a window.
#![allow(unused_imports, unused_macros)]
use super::controller::PreparedScene;
use super::*;
use cad_app::render_scene::{BaseAppend, ResidentScene, SceneDelta};
use cad_domain::SelectionRef;
use cad_render_wgpu::{
    wgpu, BackendCapabilities, PulledState, RenderError, RenderTarget, Renderer,
};
use std::sync::Arc;

mod navigation;
mod session;
pub(crate) use session::AttachPolicies;
mod frame_completeness;
mod missing_cpu_payload;
mod staging;
#[cfg(test)]
mod tests;
pub(crate) use frame_completeness::{
    flags_delta_applies, flags_diagnostic, gpu_warning_transition, merge_diagnostics,
    overlay_identity_matches, FrameInvalidation, GpuWarningDecision, GPU_PULLED_VRAM_WARNING,
};
pub use frame_completeness::{CadRenderRuntime, FrameCompleteness, PresentedFrame};
pub(crate) use missing_cpu_payload::{
    admit_base_append, overwrite_admission, upload_decision, BaseUploadPlan, OverwriteAdmission,
    PendingUpload, UploadDecision, MISSING_CPU_PAYLOAD,
};
pub use missing_cpu_payload::{
    render_target_size, FrameBinding, RenderLifecycle, RenderStatsObservation, RuntimeDiagnostics,
    UploadDiagnostics, UploadTimingObservation,
};
