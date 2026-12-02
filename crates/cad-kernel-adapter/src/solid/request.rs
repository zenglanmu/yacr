//! The typed operations that cross the solid modelling seam, plus the pre-flight
//! validation every implementation must run before any kernel work.
//!
//! These types are plain data. Primitives and operands are borrowed from the
//! caller's [`BrepData`]; nothing here owns a kernel handle and nothing here
//! tessellates (the display mesh is built by `cad-kernel-adapter`'s existing
//! [`crate::BrepTessellator`] outside the modeler, ADR-0036 P1 design).

#![allow(unused_imports, unused_macros)]
use cad_domain::{BrepData, Point3, TaskStamp, Transform3};

use crate::codes;

mod primitive_kind;
mod solid_operation;
pub use primitive_kind::{
    BooleanOp, PrimitiveKind, PrimitiveSpec, SolidEdgeSelector, SolidFaceSelector,
    SolidOperationFamily, MAX_CHAMFER_DISTANCE, MAX_EXTRUDE_DISTANCE, MAX_FILLET_RADIUS,
    MAX_OFFSET_FACE_DISTANCE, MAX_PYRAMID_NGON_SIDES, MAX_REVOLVE_ANGLE, MIN_PYRAMID_NGON_SIDES,
};
pub(crate) use solid_operation::{
    require_chamfer_distance, require_face_offset_distance, require_fillet_radius,
    require_finite_point, require_ngon_ring, require_operand, require_positive, require_profile,
    validate_transform,
};
pub use solid_operation::{SolidInputError, SolidOperation, SolidRequest};
