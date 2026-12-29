//! `MATLISTEXPORT <path.csv>` and `SHEETLISTEXPORT <path.csv>`: the material
//! list and sheet index written through the host file channel. The CSV rows are
//! the pure derivations `cad_app::material_list_rows` / `cad_app::sheet_list_rows`
//! (the same rows and columns the paper `MATLIST` / `SHEETLIST` tables print);
//! the drawing is never modified.

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer, Layout};
use cad_domain::material::MaterialDocument;
use cad_domain::{
    DatabaseId, EntityId, LayerId, LayoutId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};
use cad_host::{HostCore, HostResources};
use cad_platform::NamedFileError;

use super::super::super::*;
use super::super::test_support::*;
include!("matlistexport_typed.rs");
include!("sheetlistexport_writes.rs");
