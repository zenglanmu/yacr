//! The two `FS` contact passes: `FSMODE=OFF` (direct) and `FSMODE=ON` (chain).
//!
//! `FS` is the Express "add every object that touches the selected object" tool.
//! Both passes are **read-only**: the caller mutates only the session selection, so
//! there is no transaction, no revision bump and no undo entry to keep to one step.
//!
//! # `FSMODE=OFF` (the default, and the pre-`FSMODE` behaviour)
//!
//! Every visible, directly addressable model-space curve that touches the seed
//! **directly** is added. A touch is either an intersection (crossing or
//! tangency) or a pair of coincident endpoints; nothing is transitive.
//!
//! # `FSMODE=ON` (the tangent chain)
//!
//! Starting at the seed, entities are added while each new entity is connected to
//! the current frontier by a **tangent** contact, so a chain of tangent Fillet-like
//! contacts is selected as one set. The pass is deliberately strict — an
//! ambiguous or non-tangent continuation is never guessed:
//!
//! * a contact pair whose tangents at the contact point are not parallel within
//!   [`TANGENT_ANGLE_TOLERANCE`] is the named `fs.chain_nontangent` refusal;
//! * two distinct candidates tangent to the same frontier entity at the same
//!   contact point are the named `fs.chain_ambiguous` refusal (which one continues
//!   the chain is undefined);
//! * a chain longer than [`FS_CHAIN_MAX_ENTITIES`] entities is the named
//!   `fs.chain_bound` refusal instead of a silently truncated selection.
//!
//! Only links to entities that are **not yet** in the chain are classified, so an
//! ordinary crossing between two already-chained entities does not abort the pass.
//!
//! # Declared limits
//!
//! * the contact set is the same one the direct pass uses (engine intersection +
//!   coincident endpoints), so `FS` never claims a contact its intersection path
//!   cannot see;
//! * the tangent direction is computed analytically per supported kind (`LINE`,
//!   `CIRCLE`, `ARC`, `ELLIPSE`, `LWPOLYLINE` including bulges, `SPLINE` through
//!   the exact NURBS derivative), never by sampling a display tessellation;
//! * parallel **and** antiparallel tangents count as one tangent line: the test is
//!   "the contact is tangential", not "the traversal directions agree", so an
//!   orientation-reversing cusp is not distinguished from a smooth continuation;
//! * only tangent contacts continue the chain; any other contact of a candidate is
//!   invisible to the pass (the chain is a subgraph, not a replacement selection).

#![allow(unused_imports, unused_macros)]
use std::collections::BTreeSet;

use super::*;
use crate::picking::ref_visibility;
use crate::selection::model_ref;

use cad_domain::TolerancePolicy;
use cad_geometry::{
    bulge_arc_geometry, cross, distance, dot, length, normalize, scale, sub, DefaultGeometryEngine,
    GeometryEngine,
};

mod distance_to_segment;
mod fs_chain_max_entities;
pub(crate) use distance_to_segment::{
    contact_tolerance, curve_endpoints, distance_to_arc, distance_to_segment, refusal,
    shares_contact, unit,
};
pub(crate) use fs_chain_max_entities::{
    contact_points, direct_touching, ensure_tangent, fs_supported, polyline_tangent, tangent_at,
    tangent_chain, ContactPass, FS_CHAIN_MAX_ENTITIES, TANGENT_ANGLE_TOLERANCE,
};
