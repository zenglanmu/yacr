#![allow(unused_imports, unused_macros)]
use super::*;
use std::time::Instant;

thread_local! {
    static SNAP_TARGET_CACHE: std::cell::RefCell<Option<SnapTargetCache>> =
        const { std::cell::RefCell::new(None) };
    static SNAP_QUERY_CACHE: std::cell::RefCell<Option<SnapQueryCache>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
thread_local! {
    static SNAP_TARGET_BUILD_COUNT: std::cell::Cell<u64> =
        const { std::cell::Cell::new(0) };
}

mod demo_database;
mod resolve_candidates;
#[cfg(feature = "formats-skp")]
pub(crate) use demo_database::carrier_has_stored_edge_snaps;
#[cfg(not(feature = "formats-skp"))]
pub(crate) use demo_database::carrier_has_stored_edge_snaps;
#[cfg(test)]
pub(crate) use demo_database::snap_target_build_count;
pub use demo_database::{blank_database, demo_database};
pub(crate) use demo_database::{
    body_aware_target, cached_snap_targets, class_name, p, point_bits, pz, snap_profile_enabled,
    snap_targets_for, validate_snap_inputs, SnapCacheKey, SnapQueryCache, SnapQueryKey,
    SnapTargetCache,
};
pub(crate) use resolve_candidates::{
    cached_hint_candidates, record_snap_query, resolve_candidates, snap_candidates_for_hint,
};
pub use resolve_candidates::{
    snap_candidates_near, snap_candidates_near_uncached, snap_candidates_near_with_policy,
};
