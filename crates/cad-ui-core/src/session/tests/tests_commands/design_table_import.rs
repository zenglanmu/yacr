//! `DESIGNTABLEIMPORT <path.csv>`: the inverse of the design-table CSV export.
//! The session owns the path grammar, the host file read and the RFC 4180
//! syntax; the application owns the document semantics and the atomic
//! configuration-table write.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use cad_db::{
    DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer, PARAM_MAX_CONFIGS,
};
use cad_domain::param::{
    Expr, ParamBindings, ParamConfig, ParamConfigTable, ParamKind, ParamRow, ParamSeq, ParamTable,
};
use cad_domain::{
    DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};
use cad_engine::render::RenderSessionHandle;
use cad_host::{HostCore, HostResources};
use cad_platform::NamedFileError;

use super::super::super::*;
use super::super::test_support::*;
include!("designtableimport_typed.rs");
include!("designtableimport_round.rs");
