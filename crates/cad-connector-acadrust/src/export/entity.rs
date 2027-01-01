//! Reverse mapping: domain [`SemanticGeometry`] → acadrust entities.
//!
//! This inverts `crate::entity`'s import mapping. It is **exhaustive with no
//! catch-all arm**: adding a new `SemanticGeometry` variant must be handled here
//! (a compile error), never silently dropped. Every approximation is recorded in
//! the [`ExportReport`](super::report::ExportReport).
//!
//! "Exact" means **faithful to the domain database**, not faithful to the source
//! DWG: the database has already dropped information (per-entity `ByLayer`
//! transparency, spline closed/periodic flags), and a `Spline` is therefore
//! reported as `Converted`, never `Exact`. Colour, lineweight and linetype
//! **provenance** is not among the losses: a symbolic `ByLayer`/`ByBlock` value
//! is written back symbolically (see [`common_for`]). Block identity is no
//! longer a loss either: a representable reference is written as a real
//! `INSERT` record naming a written `BLOCK_RECORD` (see [`super::insert`]).

#![allow(unused_imports, unused_macros)]
use acadrust::entities::{
    Arc as DxfArc, Circle as DxfCircle, Ellipse as DxfEllipse, EntityType, Line as DxfLine,
    LwPolyline, LwVertex, MText, Point as DxfPoint, Polyline3D, Solid as DxfSolid,
    Spline as DxfSpline, Text as DxfText,
};
use acadrust::types::{Vector2, Vector3};
use acadrust::CadDocument;
use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::*;

pub(crate) use super::accumulator::ExportAccumulator;
use super::body::{emit_body3d, emit_polyface_mesh, record_texture_not_written};
use super::common::{
    common_for, map_h_align, map_v_align, mtext_attachment, ocs_from_wcs, v3, with_reasons,
};
use super::report::{ExportFormat, ExportLimits, MappingOutcome};
use super::solid_record::{face_class, face_record};
use super::tables::ensure_text_style;
use super::{AcisVersion, DxfTarget};

mod acis_tessellated_type_keys;
mod emit_leaf;
mod emit_polyline;
pub(crate) use acis_tessellated_type_keys::{
    construct_line_not_written_code, emit, emit_inner, flatten_children, EntityContext,
    ACIS_TESSELLATED_TYPE_KEYS, FINITE_CONSTRUCT_LINE_TYPE_KEYS,
};
pub(crate) use emit_leaf::emit_leaf;
pub(crate) use emit_polyline::{emit_polyline, kind_name};
