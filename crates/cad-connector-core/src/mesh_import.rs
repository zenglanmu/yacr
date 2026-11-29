//! Shared database scaffold for format readers whose whole payload is meshes.
//!
//! OBJ and STL (and a future STEP tessellation path) all reduce to the same
//! neutral shape: one or more [`Mesh`] objects written to layer `0` in model
//! space, with no blocks, layouts, xrefs or vendor records. Keeping that
//! bookkeeping here means the format crates only own parsing and the honest
//! loss reporting, and every mesh-producing importer reports the same
//! capabilities for the same geometry.
//!
//! This helper intentionally knows nothing about a file format. It never
//! invents units, colours or completeness: the caller supplies every value.

#![allow(unused_imports, unused_macros)]
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use cad_db::{
    validate_geometry, BimDefinitions, BimElement, BimRelations, DbEntity, DbObject,
    DrawingDatabaseBuilder, EntityColor, EntityRenderAttributes, Layer, LayerAttributes,
};
use cad_domain::{
    Body3d, CadError, CadResult, Completeness, Diagnostic, EntityCapability, EntityId, LayerId,
    Mesh, ObjectId, Revision, SemanticGeometry, SpaceId, SupportStatus,
};

use crate::{ImportLimits, ImportRequest};

mod diag_bim_entity_refused;
mod new;
#[cfg(test)]
#[path = "mesh_import/tests.rs"]
mod tests;
pub(crate) use diag_bim_entity_refused::{texture_extension, texture_key, JPEG_MAGIC, PNG_MAGIC};
pub use diag_bim_entity_refused::{MeshImport, MeshImportOutcome, DIAG_BIM_ENTITY_REFUSED};
