//! The table projection exposed to SQL.
//!
//! `entities` is the one writable table in this version. `layers`, `blocks` and
//! `layouts` are read-only views over the authoritative `cad-db` tables; a write
//! to one of them is refused by name rather than silently ignored.
//!
//! Every column name is lower-case. A row is a map so `SELECT`, `WHERE` and
//! `ORDER BY` share one representation; the projection is rebuilt per statement
//! from the current scratch database, so a staged `UPDATE` is visible to the
//! next `SELECT` in the same transaction.

use std::collections::BTreeMap;

use cad_db::{
    DbEntity, DrawingDatabase, EntityColor, EntityDisplayState, EntityLineType, EntityLineWeight,
    EntityRenderAttributes, EntityTransparency, LayerColor, LayerLineWeight,
};
use cad_domain::{CadResult, EntityId, Point3, SemanticGeometry, SpaceId, TransactionId};

use super::catalog::{self, TableSchema};
use super::{SqlError, SqlValue};
use crate::SessionState;
include!("table_schema.rs");
include!("resolution_space.rs");
