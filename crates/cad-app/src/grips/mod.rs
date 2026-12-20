//! Grip model: which draggable handles an entity exposes, hit-testing one
//! handle, and the geometry a **single-handle drag** produces.
//!
//! This is the pure model only. There is deliberately **no** transaction, no
//! history entry, no renderer marker and no host arming here: the `GRIPSTRETCH`
//! **command** lives in `crate::app_drawing::grip` (it re-reads the addressed
//! entity, calls [`apply_grip`] and owns the single transaction / undo entry),
//! the marker is `crate::render_scene::grip_marker_overlay` (fed by the host),
//! and pointer routing / arming lives in `cad-host` (`input/grip_drag.rs`).
//! Everything in this module is a pure function over one entity's geometry (or,
//! for [`grip_hit`]/[`grip_hit_planar`], over a list of entities), so it can be
//! unit-tested without a drawing, a session or a GPU.
//!
//! ## A grip is not a snap point
//!
//! Object snap points (OSNAP, `cad-measure`'s
//! `SnapKind::{Endpoint, Midpoint, Center, …}`) answer "where may a **new**
//! point land?"; they are derived per geometry and only exist while a point is
//! being captured. A grip answers a different question: "which **existing**
//! handle of this entity may be dragged, and what geometry does dragging it
//! produce?". The two surfaces are unrelated and this module neither reuses nor
//! extends `SnapKind`: `SnapKind::Midpoint` is a snap point and
//! [`GripKind::Midpoint`] is a handle, and they are two separate values on two
//! separate surfaces. Nothing here reads, wraps or re-derives an OSNAP point.
//!
//! The full model prose lives next to the code it describes: the handle table,
//! the refusal list and the shared plane frame in `handles`; the per-kind drag
//! and coordinate rules in `drag`; the DIMENSION family in `dimension`; the
//! `grip.*` refusal text in `reasons`; the square size (`GRIPSIZE`) and the one
//! world-space derivation both the marker and the hit radius read in `extent`;
//! and the reason codes plus hit-testing and the command-level
//! `grip.target_missing` in `reason_unsupported_kind`.
//!
//! Two further pure surfaces sit beside the drag model: `mode` is the five-mode
//! session state (the documented `Stretch → Move → Rotate → Scale → Mirror`
//! cycle, with `Copy` and the base point as options rather than modes), and
//! `menu` is the evidence-gated table of object-specific grip menu rows. Neither
//! opens a transaction, reads a drawing or invents a host event; see their
//! module documentation for the exact boundaries.
//!
//! `session` connects those two surfaces: [`GripSession`] holds the **hot** set
//! (one clicked handle, or several added by the host's `Shift`-click toggle) plus
//! the mode state beside it. [`grip_mode_is_wired`] states once which of the
//! five modes this build can commit with one hot handle (all five:
//! `Stretch`/`Move`/`Rotate`/`Scale`/`Mirror`; the pending refusal
//! [`REASON_GRIP_MODE_PENDING`] stays as the capability answer for a mode a host
//! does not wire). [`grip_mode_multi_is_wired`] states which modes commit with
//! more than one hot handle (`Stretch` moves every hot handle by the same
//! index-addressed displacement, `Move` translates the whole selection;
//! `Rotate`/`Scale`/`Mirror` refuse by name
//! [`REASON_GRIP_MULTI_MODE_PENDING`]). `Move` with the `Copy` option commits
//! through the existing `Copy` command, and `Mirror` with `Copy` keeps its
//! source; `Rotate`/`Scale`/`Stretch` with `Copy` refuse by name
//! ([`REASON_GRIP_COPY_PENDING`]) instead of silently editing the source. The
//! base point is a real non-stretch value (ignored by `Stretch`), and the
//! `Rotate`/`Scale`/`Mirror` parameters are the pure functions in `transform`.
//! The session is still pure state: the host owns the click that opens it, the
//! key presses that cycle it / toggle its options, and the command that commits
//! it.
//!
//! Grip **display** is not part of this model: which handles a selection may
//! show at all (the `GRIPOBJLIMIT` object limit and the locked-layer rule) is
//! the pure decision surface in `limit`, so the marker list and the arming path
//! consult one answer.

#![allow(unused_imports, unused_macros)]
use cad_db::DbEntity;
use cad_domain::{EntityId, Point3};

mod dimension;
mod drag;
mod extent;
mod handles;
mod limit;
mod menu;
mod mode;
mod reasons;
mod session;
mod transform;
pub use drag::apply_grip;
pub use extent::{
    grip_half_extent_world, grip_hit_half_extent_world, grip_size_is_valid,
    GRIP_HIT_MIN_HALF_EXTENT_DIP, GRIP_SIZE_DEFAULT, GRIP_SIZE_MAX, GRIP_SIZE_MIN,
};
pub use handles::grips_for_entity;
pub use limit::{
    grip_obj_limit_is_valid, grip_suppression, selection_exceeds_grip_limit, GripSuppression,
    GRIP_OBJ_LIMIT_DEFAULT, GRIP_OBJ_LIMIT_MAX, REASON_GRIP_LOCKED_LAYER, REASON_GRIP_OBJ_LIMIT,
};
pub use menu::{
    grip_menu, menu_context, menu_items, GripMenuAction, GripMenuContext, GripMenuItem,
    EVIDENCE_CONTEXTS, MENU_ADD_VERTEX, MENU_CONVERT_TO_ARC, MENU_HATCH_ANGLE, MENU_HATCH_SCALE,
    MENU_LENGTHEN, MENU_ORIGIN_POINT, MENU_REMOVE_VERTEX, MENU_STRETCH, MENU_STRETCH_VERTEX,
    PENDING_ADD_VERTEX, PENDING_CONVERT_TO_ARC, PENDING_REMOVE_VERTEX,
};
pub use mode::{GripBasePoint, GripMode, GripModeState, GRIP_MODE_ORDER};
pub(crate) use reasons::finite_target;
pub use session::{
    grip_mode_is_wired, grip_mode_multi_is_wired, grip_mode_pending_reason, GripSession,
    GripSessionEnd, GripSet, HotGrip, GRIP_MODE_MULTI_WIRED, GRIP_MODE_WIRED,
    REASON_GRIP_COPY_PENDING, REASON_GRIP_MODE_PENDING, REASON_GRIP_MULTI_MODE_PENDING,
};
pub use transform::{
    ghost_transform, mirror_axis_is_degenerate, mirror_axis_length, rotate_angle, rotate_is_noop,
    scale_factor, scale_is_noop, GRIP_MIRROR_AXIS_EPSILON, GRIP_ROTATE_ANGLE_EPSILON,
    GRIP_SCALE_FACTOR_EPSILON,
};

mod reason_unsupported_kind;
pub(crate) use reason_unsupported_kind::{
    distance, is_finite, planar_distance, transform_is_finite, QUADRANT_DIRECTIONS,
};
pub use reason_unsupported_kind::{
    grip_hit, grip_hit_planar, Grip, GripId, GripKind, ARC_SWEEP_EPSILON, REASON_DEGENERATE_ARC,
    REASON_DEGENERATE_RADIUS, REASON_DEGENERATE_TRANSFORM, REASON_DIMENSION_DEGENERATE,
    REASON_DIMENSION_INCONSISTENT, REASON_NON_FINITE_TARGET, REASON_PARTIAL_ELLIPSE,
    REASON_STALE_HANDLE, REASON_TARGET_MISSING, REASON_UNSUPPORTED_KIND, REASON_ZERO_DISPLACEMENT,
};
