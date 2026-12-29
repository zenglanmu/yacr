//! Constraint export → import equality (DXF and DWG), plus named drops.
//!
//! The database is built directly and the rows are the same shape the importer
//! produces; both formats go through the real acadrust writer and reader.

use std::sync::Arc;

use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::constraint::{ConstraintKind, ConstraintRow};
use cad_domain::{
    DocumentId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};

use super::export::{
    export_with_constraints, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportRequest,
    ExportSpace,
};
use super::*;
include!("constraint_rows.rs");
include!("symmetric_lines.rs");
include!("midpoint_arc.rs");
