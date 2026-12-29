//! `LOFT`: linear loft between two or more closed planar profiles.
//!
//! Every profile must be a closed planar section (a closed straight LWPOLYLINE, a
//! LINE ring, a circle, a full ellipse, or a closed chain of LINE/ARC/partial
//! ELLIPSE edges) with the same vertex count. The planes may be **parallel or
//! skewed**: sections are ordered by their centroid projection along the first
//! profile's normal, and two sections that project to the same station are
//! refused as `loft.section_order` rather than guessed. Skewed planes are joined
//! by the same corresponding-edge bands; the command emits `loft.skewed_sections`
//! and, when a band is not planar, splits that quad into two planar triangles
//! (`loft.approx_side`). Circles/full ellipses are sampled into 48-vertex rings
//! and each ARC/partial ELLIPSE edge into 16 points, labelled
//! `loft.approx_section`. A lone open arc or partial ellipse is refused because
//! it is not a closed profile. Both profile rows stay as drawn, and the result is
//! one ordinary `AcDb3dSolid` in one transaction / one undo.
//! `LOFT CLOSED` additionally joins the last section back to the first with no
//! end caps; it needs at least three sections (`loft.closed_sections`).
//! The applied-history row records the whole-entity inputs and the
//! `loft_closed` flag; sub-element and block-member selections are refused as
//! `loft.not_addressable` before recording, and the rebuild chain replays the
//! same geometry through `app_loft_geom::rebuild_loft_brep`.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_drawing::solids::SOLID_TYPE_KEY;
use crate::app_follow_me::{
    add, check_planar, check_simple, dot, length, mul, normalize, plane_basis, profile_plane,
    same_point, sample_circle, sub,
};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepCurve, BrepData, BrepFace, BrepLoop,
    BrepPlacement, BrepShell, BrepSurface, Completeness, DocumentId, EntityId, Mesh, Point3,
    Precision, SelectionRef, SemanticGeometry,
};
use cad_geometry::arbitrary_axis;
include!("invalid_cross.rs");
include!("finish_loops.rs");
