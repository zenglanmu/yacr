//! Source-structure contracts of the Android-only host modules, run on the
//! **development host**.
//!
//! `crate::host`/`crate::surface` are `cfg(target_os = "android")` (they name
//! `tauri`, `jni`, `ndk` and GPU types), so a `#[cfg(test)]` module inside them is
//! never compiled — let alone run — by `cargo test -p app-android`, which builds
//! for the host. The assertions that are about the **source structure** of those
//! modules therefore live here and read the files with `include_str!`; the
//! behavioural tests stay next to the code they exercise (and are Android-target
//! tests when they need the Android-only types).
//!
//! Rules for what belongs here:
//!
//! * an assertion must match the **real** source (a gate that cannot fail is worse
//!   than no gate — the defect this module fixes was a needle that no longer existed
//!   in the file);
//! * a **negative** assertion must not match its own text: this module is not
//!   `include_str!`-ed by itself today, but needles are still assembled
//!   (`concat!`/runtime `format!`) so they cannot be found in this file if that ever
//!   changes — and so the assertion message can spell the forbidden name without
//!   making the check pass for the wrong reason;
//! * pin the **wiring**, not phrase-of-the-day formatting where a stable anchor
//!   exists (call sites, markers, error kinds, field order).
//!
//! The frozen JNI symbol list is already covered by [`crate::policy`]'s own tests
//! (all four names, and exactly three in `surface.rs` / one in `platform.rs`), so it
//! is not duplicated here.

#![allow(unused_imports, unused_macros)]
use crate::policy;

mod the_popup_seam_is_registered_and_routes_through;
mod tick;
pub(crate) use the_popup_seam_is_registered_and_routes_through::{
    the_bim_read_seam_is_registered_and_reads_the_open_document,
    the_popup_seam_is_registered_and_routes_through_the_shared_lifecycle,
    the_release_page_opener_is_wired_through_the_activity_without_a_new_native_symbol,
};
pub(crate) use tick::{
    a_missing_vulkan_presenter_emits_the_stable_gpu_marker,
    a_refused_surface_reaches_cad_status_as_a_present_error,
    an_opened_ymodel_is_decoded_by_the_archive_and_never_offered_to_a_connector, slice_between,
    the_carrier_never_fabricates_a_document_or_an_open_funnel,
    the_file_poll_only_drains_the_platform_queue, the_native_session_installs_the_mesh_kernel,
    the_native_session_installs_the_ymodel_archive_and_recovery_store,
    the_open_funnel_is_the_platform_and_never_the_tick,
    the_presenter_is_dropped_before_its_native_window_and_detaches_on_drop,
    the_render_target_stays_the_full_surface,
    the_saf_save_path_never_claims_an_atomic_replace_or_a_backup_it_did_not_keep,
    the_tick_creates_the_session_only_after_the_accepted_layout_rect,
    the_tick_moves_partition_local_input_into_canvas_space_before_the_session,
    the_visible_cad_rect_is_reported_with_its_origin, HOST, HOST_READ, MAIN_ACTIVITY, PLATFORM,
    POPUP, RELEASE, SAF, SURFACE, TICK,
};
