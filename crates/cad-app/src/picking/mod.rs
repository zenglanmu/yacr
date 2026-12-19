//! Screen → world ray → precise pick (spec F14 / F05).
//!
//! This module joins the two halves of picking that already exist elsewhere:
//!
//! * [`camera::Camera::screen_to_ray`] turns a logical screen pixel into a world
//!   [`Ray3`] for both projections (F13);
//! * [`cad_spatial::pick_closest`] runs the precise CPU hit test and returns the
//!   **closest** hit (F14).
//!
//! It adds the part that needs the database: walking model-space entities,
//! expanding `INSERT`s through their block definitions while accumulating the
//! [`InstancePath`], and deriving the world pick tolerance from the
//! [`TolerancePolicy`]. Two insert placements of the same block therefore
//! produce two distinct [`SelectionRef`]s and the hit carries the instance path
//! that separates them (audit F05).
//!
//! It never touches the GPU or a depth buffer: the pick is pure CPU geometry, so
//! it works on the WebGL2 path and in a host with no device (spec §8.5).
//!
//! What is deliberately *not* done here is recorded in `docs/picking-3d.md`:
//! sub-element (mesh-face) selection, GPU depth-test comparison and exact
//! analytic curve/line precision are open items; none of them is faked.

#![allow(unused_imports, unused_macros)]
use crate::camera::{Camera, Projection};
use crate::layers::LayerOverrideSet;
use crate::vendor::VendorRepresentationStore;
use cad_db::{DrawingDatabase, LayerScope, MAX_INSTANCE_DEPTH};
use cad_domain::*;
use cad_spatial::{BackFacePolicy, ChunkGridIndex, PickItem, PickOptions, PickReport};
// The hit type is re-exported so a host can name the one pick funnel's result
// (position + identity) without a second spatial dependency.
pub use cad_spatial::PickHit;
use std::borrow::Cow;
use std::sync::Arc;
use std::time::Instant;

mod vendor;

pub use vendor::drawing_pick_items_with_vendor;

thread_local! {
    static LAST_PICK_STATS: std::cell::Cell<Option<PickStats>> = const { std::cell::Cell::new(None) };
}

thread_local! {
    static PICK_INDEX_CACHE: std::cell::RefCell<Option<Arc<PickIndex>>> =
        const { std::cell::RefCell::new(None) };
}

pub(crate) use vendor::vendor_backed_entity;

mod build;
mod pick_candidates;
mod pick_profile_enabled;
mod pick_ray_with_index_filtered;
#[cfg(test)]
mod tests;
pub(crate) use build::{
    cached_pick_index, item_transform, pick_ray_exhaustive_filtered, pick_ray_filtered,
};
pub use build::{
    pick_ray, pick_ray_exhaustive, pick_ray_with_index, pick_ray_with_vendor,
    pick_ray_with_visibility,
};
pub use pick_candidates::{
    pick_candidates_along_ray, pick_candidates_at_screen, PickCandidates,
    MAX_SELECTION_CYCLE_CANDIDATES,
};
#[cfg(target_os = "linux")]
pub(crate) use pick_profile_enabled::process_rss_kb;
#[cfg(not(target_os = "linux"))]
pub(crate) use pick_profile_enabled::process_rss_kb;
pub use pick_profile_enabled::{
    drawing_pick_items, last_pick_stats, pick_tolerance, ref_effective_layer, ref_is_visible,
    ref_visibility, resolve_pick_transform, PickIndex, PickStats,
};
pub(crate) use pick_profile_enabled::{
    exhaustive_forced, pick_profile_enabled, record_pick_stats, walk_ref_chain,
};
pub use pick_ray_with_index_filtered::{
    filter_by_index, pick_at_screen, pick_at_screen_with_visibility,
    pick_at_screen_with_visibility_and_vendor,
};
pub(crate) use pick_ray_with_index_filtered::{
    pick_at_screen_filtered, pick_ray_with_index_filtered,
};
