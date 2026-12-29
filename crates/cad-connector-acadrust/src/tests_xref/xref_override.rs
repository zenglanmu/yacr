//! `XREFOVERRIDE` contracts for the open-time splice and the runtime merge
//! plans.
//!
//! With `XREFOVERRIDE = 1`, entities merged from a referenced drawing are
//! treated as if their colour, linetype, lineweight and transparency were
//! ByLayer; with `0` (the initial/default value) their explicit properties are
//! kept. Layer ownership, geometry, linetype scale, host entities and xref
//! layer rows are never changed by the conversion.

use super::*;

use crate::{
    load_runtime_xref, plan_xref_attach, plan_xref_merge, XrefAttachJob, XrefMergeJob,
    XrefMergeOutcome,
};
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, EntityColor,
    EntityLineType, EntityLineWeight, EntityRenderAttributes, EntityTransparency,
    ExternalReference, ExternalReferenceStatus, Layer, LayerAttributes, LayerLineWeight,
};
use cad_domain::{BlockId, EntityId, LayerId, ObjectId, Point3, SemanticGeometry, SpaceId};
include!("open_import_xref.rs");
include!("runtime_reload.rs");
