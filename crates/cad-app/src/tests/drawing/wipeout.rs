//! WIPEOUT create-command contract tests.
//!
//! The pinned shape: a `Points([boundary…])` payload with at least three finite
//! `+Z`-coplanar vertices becomes **one** `SemanticGeometry::Mask`
//! (stored type key `AcDbWipeout`, `inverted: false`, the first vertex not
//! repeated) in one transaction / one undo step on the active layer. Every
//! refusal (`wipeout.*`) happens before the transaction and changes nothing.
//!
//! Also pinned here: the `Polyline` (+ `Erase Polyline Yes/No`) conversion and
//! the `WIPEOUTFRAME` (`Frames ON|OFF|Display but not plot`) option, which is
//! **session/drawing-wide display state**: it records no database write, no
//! revision and no undo entry. The frame's *visibility* is a renderer concern —
//! the display build draws the frame for `ON`/`DISPLAY`, and the vector-plot
//! build only for `ON` — and that mapping is pinned by the `cad-representation`
//! and `cad-host` tests, not here. This crate's tests therefore prove the token
//! write/read path and the no-write discipline only; they are **not** a pixel or
//! plotting acceptance of the frame itself.
//!
//! An existing mask is **selectable and editable**: the CPU pick catalogue carries
//! masks (`cad-spatial` `FAMILY_MASK` tests the closed boundary ring), so a click
//! on the boundary, `SELECTALL` and box selection yield the wipeout's real ref,
//! and `ERASE`/`MOVE` act on it through the ordinary entity paths (one
//! transaction / one undo step). A wipeout is picked by its **edge**, like
//! AutoCAD — a click in its interior resolves what is underneath. The
//! selection/hover **highlight** is the one remaining visual gap: it is the
//! renderer's per-pick-key flags path and the mask pass paints last, so a
//! selected mask is not tinted (see `cad-render-wgpu`'s `upload_masks`).
//!
//! Still declared limits: `inverted: true` authoring, vertex grips / grip
//! editing, and self-intersection is not rejected (the ring is stored as given
//! and filled even-odd; only a zero net area is refused). The `FRAME` system
//! variable itself is **not** modelled (it also controls image/xref/PDF frames,
//! which this build has no display model for); `WIPEOUTFRAME [0|1|2]` is the
//! modelled spelling and shares this test module's token.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::command_payload::{UtilityPayload, WipeoutPayload};

mod assert_mask;
mod find_wipeout;
pub(crate) use assert_mask::{
    assert_mask, create_wipeout_accepts_a_non_convex_polygon_and_keeps_click_order,
    create_wipeout_inserts_one_mask_and_one_undo_step, create_wipeout_is_work_only,
    create_wipeout_refuses_a_duplicate_vertex_and_a_collapsed_ring,
    create_wipeout_refuses_a_non_finite_vertex_without_change,
    create_wipeout_refuses_a_non_planar_ring_without_change,
    create_wipeout_refuses_a_wrong_payload_and_a_missing_active_layer,
    create_wipeout_refuses_fewer_than_three_vertices_without_change, square,
    wipeout_frames_state_is_session_wide_and_writes_nothing, wipeout_payload,
    wipeout_polyline_erase_yes_and_no_share_one_transaction,
};
pub(crate) use find_wipeout::{
    a_created_wipeout_is_pickable_on_its_boundary,
    a_moved_wipeout_keeps_its_ring_shape_in_one_transaction,
    a_selected_wipeout_is_erased_in_one_transaction_and_restored_by_undo, created_mask, empty_app,
    find_wipeout, mask_view, pick_mask, select_all_includes_a_wipeout_mask,
    wipeout_frames_are_display_state_and_leave_a_created_mask_untouched,
    wipeout_polyline_refuses_open_and_non_polyline_targets_without_writing,
    wipeout_refuses_another_utility_payload_and_keeps_the_frames_token, wipeout_undo_depth,
};
