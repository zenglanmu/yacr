//! `EXTRUDE`: one selected closed planar profile extruded into a new exact solid.
//!
//! This is the "draw a shape, pull it up" half of SketchUp's modelling surface,
//! kept as an atomic command: the **profile** is the current selection (LINEs, a
//! closed straight LWPOLYLINE, or one CIRCLE) and the signed distance is the
//! session typed channel. The result is a **new** `AcDb3dSolid` row on the active
//! layer; the profile entities stay exactly as they were (this build has no
//! first-class face entity, so the 2D loop is the durable input).
//!
//! The host also reaches this command from the **Push/Pull** tool when the
//! selection is such a profile (there is no solid face to pick yet), through
//! [`Application::closed_profile_selection`]; the command, its validation and
//! its single transaction are the same either way.
//!
//! # Supported profiles (first cut)
//!
//! * LINEs forming exactly one closed chain (every endpoint used twice);
//! * one closed LWPOLYLINE whose segments are all straight;
//! * one CIRCLE, alone.
//!
//! Every entity must be a top-level model-space row and the loop must lie in a
//! plane parallel to XY (`z` constant): the canonical drafting case. Anything
//! else is refused by name, never approximated:
//!
//! * `extrude.profile_not_closed` — an open or branching chain;
//! * `extrude.profile_unsupported` — an entity family this cut cannot use
//!   (ARC/ELLIPSE/SPLINE/bulged LWPOLYLINE), or a circle mixed with other rows;
//! * `extrude.not_planar` — a chain whose points leave one XY-parallel plane;
//! * `extrude.distance_invalid` — unset/zero/non-finite/oversized distance.
//!
//! Partial-arc walls are deliberately absent: the pinned kernel builds them but
//! its exact B-rep comes back as a rational-spline edge, which this seam's
//! `record → BrepData` reader does not map (`solid.lift_unsupported`). Refusing
//! the profile up front is honest, and the named refusal says why.
//!
//! # Evidence boundary
//!
//! `cad-app` links no kernel: the command contracts use a fake modeler, and the
//! real extrusion is exercised by `cad-kernel-solidcore/tests/extrude_profile.rs`.
//! Nothing here is GPU, pixel, carrier or performance evidence.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::DbEntity;
use cad_history::{drawing_patch, DrawingUndoRecord};
use cad_kernel_adapter::{
    execute_solid, BooleanOp, SolidOperation, SolidOutcome, SolidProduct, SolidRequest,
    MAX_EXTRUDE_DISTANCE,
};

mod body_display_bounds;
mod edge;
mod extrude_cut_scope;
mod extrude_cut_selected;
mod midplane;
pub(crate) use body_display_bounds::{body_display_bounds, profile_plane_z};
pub(crate) use edge::Edge;
pub(crate) use extrude_cut_scope::resolve_cut_scope;
pub(crate) use extrude_cut_selected::{
    close_chain, geometry_name, invalid, validate_extrude_cut_depth, validate_extrude_distance,
    ExtrudeProfile,
};
pub(crate) use midplane::{extrude_symmetric, symmetric_extrusion, translate_curves_z};
