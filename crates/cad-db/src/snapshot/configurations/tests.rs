//! Strictness of the `tables/configurations.json` codec (ADR-0043 P1).

use cad_domain::param::{
    BinaryOp, Expr, ParamConfig, ParamConfigTable, ParamKind, ParamRow, ParamSeq, ParamTable,
};
use cad_domain::{
    DatabaseId, DocumentIdentity, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry,
    SpaceId, UnitContext,
};
use serde_json::{json, Value};

use crate::drawing::DrawingDatabase;
use crate::entity::{DbEntity, DbObject};
use crate::scope::TableKind;
use crate::snapshot::{configurations, parameters, SnapshotError, TableSnapshot};
use crate::DrawingDatabaseBuilder;
include!("configuration_rows.rs");
include!("writer_refuses.rs");
