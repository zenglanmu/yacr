//! `ADCINSERT <path> BLOCK <name> REDEFINE` contracts.
//!
//! The target drawing owns a block `TITLE` (id 2) with one old member line and a
//! model-space INSERT that references it. The source DXF carries a block
//! `Title` (different spelling, same name case-insensitively) with a line, a
//! TEXT on style `NOTES`, and an INSERT of the nested block `INNER`, all on
//! layer `WALLS` with linetype `DASHED`, with a non-zero base point.
//!
//! Redefine keeps the target `BlockId` and stored name, replaces the members
//! (fresh entity ids in `SpaceId::Block(target)`), remaps the nested block and
//! style, updates the base point, copies missing dependencies and leaves the
//! existing model-space INSERT pointing at the same block id — all in one
//! revision / ChangeSet / undo step, with save/reopen and undo/redo evidence.

use super::*;
use crate::{
    DesignCenterFileError, DesignCenterFileSource, DesignCenterInsertCommand, ExtendedCommandId,
};
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DocumentSnapshot, DrawingDatabase, DrawingDatabaseBuilder,
    DynamicBlockVisibility, Layer, TableKind,
};
use cad_domain::{
    BlockId, DocumentIdentity, EntityId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId,
    Transform3,
};
use std::path::Path;
use std::sync::Arc;
include!("design_center_redefine_chunks/adcredefine_replaces.rs");
include!("design_center_redefine_chunks/adcredefine_refuses.rs");
