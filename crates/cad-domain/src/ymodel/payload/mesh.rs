//! Mesh and 3D-body payload classes (ADR-0037 D4).
//!
//! Covers `cad:Mesh` and `cad:Body3d`, plus the nested `Mesh`, `SubElementId`,
//! `BodyKind`, `BodyExact`, `BodyDisplay`, `Precision`, `Completeness` and the
//! whole neutral B-rep tree ([`crate::brep`]).
//!
//! Two format rules matter here:
//!
//! * **Nothing is re-derived.** A body's `display` is the stored tessellation
//!   cache; the payload reader rebuilds the value exactly as written, because
//!   the kernel seam is not reachable from `cad-domain` and a re-tessellation
//!   would change the file on the next save. Likewise `BrepData` is the exact
//!   geometry as stored: a placement is never baked in, a tolerance is never
//!   invented.
//! * **Missing geometry is a state, not an absence.** `BodyExact::Unavailable`
//!   carries its reason; a `BrepSurface::Unsupported`/`BrepCurve::Unsupported`
//!   carries its type key. Both round-trip as data rather than becoming `null`
//!   or an empty list.

#![allow(unused_imports, unused_macros)]
use serde_json::{Map, Value};

use super::{fields, mesh_pbr, object, PayloadError};
use crate::brep::{BrepCurve, BrepData, BrepFace, BrepLoop, BrepPlacement, BrepShell, BrepSurface};
use crate::ymodel::json::{self, ObjectReader};
use crate::{
    Body3d, BodyDisplay, BodyExact, BodyKind, Completeness, Mesh, Point3, Precision,
    SemanticGeometry, SubElementId,
};

// ---------------------------------------------------------------------------
// Mesh.
// ---------------------------------------------------------------------------

mod decode_brep_placement;
mod encode_f64_matrix;
mod encode_mesh;
pub(crate) use decode_brep_placement::{
    decode_brep_curve, decode_brep_face, decode_brep_loop, decode_brep_placement,
    decode_brep_shell, decode_brep_surface, encode_brep_curve, encode_brep_face, encode_brep_loop,
    encode_brep_shell, encode_brep_surface,
};
pub(crate) use encode_f64_matrix::{decode_f64_matrix, encode_f64_matrix};
pub(crate) use encode_mesh::{
    decode_body, decode_body_display, decode_body_exact, decode_body_kind, decode_brep,
    decode_completeness, decode_mesh, decode_points, decode_precision, decode_sub_element,
    encode_body, encode_body_display, encode_body_exact, encode_body_kind, encode_brep,
    encode_brep_placement, encode_completeness, encode_mesh, encode_precision, encode_sub_element,
};
