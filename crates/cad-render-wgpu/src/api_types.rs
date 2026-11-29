#![allow(unused_imports, unused_macros)]
use super::*;

/// Selection/hover/visibility bits of the flags table (see
/// [`Renderer::set_entity_flags`]).
///
/// The canonical values live in `cad-scene` (`cad_scene::FLAG_*`) so the app
/// layer, which does not depend on this crate, can name them without a second
/// definition drifting out of sync; this crate re-exports them and its WGSL
/// shaders declare the matching constants.
pub use cad_scene::{FLAG_HIDDEN, FLAG_HOVERED, FLAG_SELECTED};

mod backend_preference;
mod fmt;
mod frame_stats;
pub use backend_preference::{
    background_is_light, ActiveBackend, BackendCapabilities, BackendPreference, CommitTiming,
    GpuSelection, PulledState, RenderTarget, RenderTier,
};
pub use fmt::{
    ImageUploadReport, LINE_INSTANCE_BYTES, LINE_QUAD_BYTES, MIN_GUARANTEED_TEXTURE_DIMENSION,
};
pub use frame_stats::{
    EntityFlagReport, FrameStats, IdTargetFormat, LineweightNotDrawn, OverBudgetReason,
    PickCollision, PickHit, RenderError,
};
