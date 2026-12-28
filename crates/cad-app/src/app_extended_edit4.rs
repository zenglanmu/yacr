//! Wave 4 **real selection-based 2D edits** for the extended command batch.
//!
//! Twelve names that write entity rows (or create fresh entities) through the
//! existing planners and write paths — there is no second geometry engine here:
//!
//! * `CENTERMARK` / `CENTERLINE` create plain LINEs through the shared creation
//!   funnel (one transaction / one undo step per command). On an active paper
//!   sheet they write paper-space LINEs (layer 0, `draw_order = 805`, z = 0)
//!   from paper CIRCLE/ARC or two paper LINE selections (parallel or
//!   non-parallel angle bisector); the model branch uses the same parallel /
//!   angle-bisector helper and a selection that crosses spaces is refused.
//! * `NCOPY` copies the members of a selected block reference into model space
//!   with the placement transform baked in (the same walk EXPLODE uses, without
//!   deleting the source).
//! * `COPYTOLAYER` / `-COPYTOLAYER` copy the selection onto the first selected
//!   entity's layer as new ids; the originals are untouched.
//! * `CDORDER` rewrites stored draw order by colour index.
//! * `FLATTEN` rewrites the supported geometry's z to 0.
//! * `XPLODE` reuses the EXPLODE path for INSERTs and reports that it does not
//!   convert attribute values (`BURST` is the converting path).
//! * `BTRIM` / `BEXTEND` reuse the shared TRIM/EXTEND target dispatch
//!   (`plan_trim_target` / `plan_extend_target`, the same functions the standalone
//!   commands call) with the first selected INSERT's member geometry as the
//!   boundary.
//! * `CHANGE` / `CHPROP` apply a **typed property list** (layer, colour,
//!   linetype, lineweight, transparency) through the same `plan_entity` /
//!   `PropertyValue` surface `SETENTITYPROPERTY` uses; unsupported property names
//!   are refused by name. `property_ops` owns the handler.
//!
//! Every refusal happens **before** the transaction opens: nothing is written
//! and no history entry appears. A successful write is exactly one transaction
//! / one undo step.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_drawing::{
    class_name, collect_boundaries, cut_tolerance, extend_target_gap, next_transaction_id,
    plan_entity, plan_extend_target, plan_trim_target, polyline_midpoint, trim_target_gap,
    BoundarySet, CurveChange, DrawOrderScope, TargetCurve, TrimPlan,
};
use crate::property_value::aci_for_rgb;
use cad_db::{transform_geometry, DbEntity, EntityColor};
use cad_geometry::{cross, dot, length, scale, sub};
use cad_history::{drawing_patch, DrawingPatch, DrawingUndoRecord};

mod block_ops;
mod property_ops;
mod xplode;

mod cdorder;
mod center_slot;
mod centerline_angle;
mod extend_centerline;
mod insert_similarity_tolerance;
mod paper_center;
pub(crate) use cdorder::{midway_parallel_line, point_add, require_none_payload, resolve_direct};
pub(crate) use center_slot::{slot_mark_geometries, slot_shape, SlotShape, SLOT_TOLERANCE};
pub(crate) use centerline_angle::centerline_between;
pub(crate) use extend_centerline::{color_index, extend_centerline};
pub(crate) use insert_similarity_tolerance::{
    centerline_applied_message, centermark_applied_message, invalid, unsupported, NewProduct,
    FLAT_TOLERANCE, INSERT_SIMILARITY_TOLERANCE, PARALLEL_TOLERANCE,
};
