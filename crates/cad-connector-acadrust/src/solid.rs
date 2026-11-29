//! ACIS/SAT/SAB → neutral B-rep lift for 3DSOLID/BODY/REGION/SURFACE.
//!
//! This is the only place an acadrust `SatDocument` is interpreted. It walks
//! the body → shell → face → loop → coedge → edge → vertex record graph and
//! emits [`cad_kernel_adapter::BrepData`], which carries no acadrust type. The
//! kernel seam then tessellates that neutral data without ever seeing SAT/SAB.
//!
//! Nothing is guessed: a surface or curve this lift does not understand becomes
//! [`BrepSurface::Unsupported`] / [`BrepCurve::Unsupported`] and is reported by
//! the tessellator as a missing face. An unparseable payload stays raw bytes so
//! the default kernel reports it honestly as unsupported.

#![allow(unused_imports, unused_macros)]
use acadrust::entities::acis::{
    SabReader, SatCoedge, SatConeSurface, SatDocument, SatEdge, SatEllipseCurve, SatFace, SatLoop,
    SatPlaneSurface, SatPoint, SatSphereSurface, SatTorusSurface, SatVertex, Sense,
};
use acadrust::entities::AcisData;
use acadrust::EntityType;
use cad_domain::Point3;
use cad_kernel_adapter::{
    BrepCurve, BrepData, BrepFace, BrepLoop, BrepPlacement, BrepShell, BrepSurface, SolidExchange,
    TessellationTolerance,
};

mod arc_curve;
mod sat_to_brep;
pub(crate) use arc_curve::{
    arc_curve, cross, dot, is_axis, length, normalize, sub, tuple, vertex_point,
};
pub use sat_to_brep::{
    acis_exchange, acis_raw_payload, acis_tolerance, sab_to_brep, sat_to_brep,
    solid_exchange_from_entity,
};
pub(crate) use sat_to_brep::{build_loop, coedge_curve, face_loops, face_surface, unsupported};
