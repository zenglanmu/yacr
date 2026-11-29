//! `FOLLOWME`: sweep one closed planar profile along an open straight path.
//!
//! SketchUp's Follow Me: select a closed profile loop **and** an open path, run
//! the tool, and one new mesh body appears. The profile is placed at the path's
//! start perpendicular to the first segment, projected into the angle-bisecting
//! plane at every bend (the mitre a SketchUp user sees), and both ends capped.
//!
//! # Why a mesh, not an exact B-rep
//!
//! The result is an `AcDbSubDMesh` with per-face identity, not an exact
//! `AcDb3dSolid`: the pinned kernel cannot skin a sheared mitre section (it
//! returns an invalid shell) and a rigid section pair pinches a 90° bend to
//! volume 6 instead of 8, so an exact mitred elbow is not expressible through
//! this seam. SketchUp's own result is a face soup, and `face_sources` keeps
//! `PRESSPULL`/`MOVE` working on each wall and cap. The command needs no kernel,
//! so it works on every carrier; the mesh is watertight and outward-oriented.
//!
//! # Inputs
//!
//! * **Profile**: one closed straight `LWPOLYLINE`, a `LINE` ring, or a `CIRCLE`
//!   (sampled as a 48-gon). It must be planar, non-degenerate and
//!   non-self-intersecting; arcs/bulged segments are refused.
//! * **Path**: one open straight `LWPOLYLINE` or an open `LINE` chain, at least
//!   two distinct points, no zero-length segment, not closed.
//!
//! Both rows stay exactly as they were: one insert, one transaction, one undo.
//!
//! # Refusals
//!
//! `followme.requires_payload`, `followme.selection_required`,
//! `followme.not_addressable`, `followme.not_model_space`,
//! `followme.unsupported_entity`, `followme.profile_missing`,
//! `followme.profile_multiple`, `followme.profile_unsupported`,
//! `followme.profile_degenerate`, `followme.profile_not_planar`,
//! `followme.profile_self_intersecting`, `followme.path_missing`,
//! `followme.path_multiple`, `followme.path_unsupported`,
//! `followme.path_degenerate`, `followme.path_closed`, `followme.path_reversal`,
//! `followme.ambiguous`, `followme.mesh_invalid`.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_extrude::{geometry_name, invalid};
use cad_domain::{DocumentId, Mesh, SelectionRef};

mod flat_axis;
mod rotation_of;
mod wall_prefix;
pub(crate) use flat_axis::{
    add, cross, dot, face_normal, flat_axis, flipped, length, mul, normalize, same_point,
    segments_cross, signed_volume, sub, MeshSummary,
};
pub(crate) use rotation_of::{
    align, apply3, check_path, check_planar, check_simple, cross_2d, ear_clip, identity3, mul3,
    path_tangents, place_ring, plane_basis, point_in_triangle, profile_plane, project_along,
    rodrigues, rotation_of, signed_area_2d, sub2, MeshBuilder,
};
pub(crate) use wall_prefix::{
    close_line_ring, open_line_chain, order_chain, sample_circle, sweep_mesh, SweepInput, CAP_END,
    CAP_START, CIRCLE_SEGMENTS, PLANAR_TOLERANCE, WALL_PREFIX,
};
