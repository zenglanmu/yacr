//! Write the session's driving constraints as an `AcDbAssoc2dConstraintGroup`.
//!
//! The importer maps `Distance`/`Angle`/`RadiusDiameter` and the explicit
//! geometric nodes this build models (parallel/horizontal/vertical,
//! perpendicular, equal, coincident, concentric, tangent, midpoint and
//! symmetric, pierce and fix); this writer emits the same shape, so a DXF/DWG
//! export followed by an import reproduces the rows it started with. Rows whose
//! entity was not written, or whose geometry no longer matches the relation
//! kind, are reported as dropped and never guessed.

#![allow(unused_imports, unused_macros)]
use std::collections::BTreeMap;

use acadrust::classes::DxfClass;
use acadrust::objects::{
    Assoc2dConstraintGroup, AssocConstraintNode, AssocConstraintNodeData, AssocDependency,
    AssocEvalValue, AssocEvalVariant, AssocGeomDependency, AssocValueDependency, AssociativeData,
    AssociativeObject, ObjectType,
};
use acadrust::types::{Handle, Vector3};
use acadrust::CadDocument;

use cad_db::DrawingDatabase;
use cad_domain::constraint::{ConstraintKind, ConstraintRow};
use cad_domain::{EntityId, SemanticGeometry};

use super::report::{ExportDiagnostic, ExportOutcome, ExportReport};

mod point_node;
mod write_constraints;
pub(crate) use point_node::{
    add_object, geom_dependency, normalize, point_node, value_dependency, vector,
};
pub(crate) use write_constraints::{drop_constraint, geometry_node, write_constraints};
