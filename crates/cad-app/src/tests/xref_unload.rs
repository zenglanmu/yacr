//! `-XREF UNLOAD <name...>` contracts: runtime external-reference unload.
//!
//! Unload is not detach. It keeps the external-reference row, every owned
//! block definition, every xref-dependent layer, every member entity and every
//! top-level INSERT instance row; only the stored status changes to `unloaded`
//! in **one revision / one ChangeSet / one undo step**. The instances stop
//! being displayed through the shared non-loaded-reference rule in
//! `cad_db::DrawingDatabase::entity_hidden`, never through a deleted or faked
//! row. Unknown/already/nested/locked/ambiguous names and Viewer mode refuse
//! with zero writes, and undo/redo plus a snapshot reopen restore the exact
//! state.

use super::*;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DocumentSnapshot, DrawingDatabase, DrawingDatabaseBuilder,
    ExternalReference, ExternalReferenceStatus, Layer, LayerAttributes, TableKind,
};
use cad_domain::DocumentIdentity;
include!("xref_unload_chunks/unload_keeps.rs");
include!("xref_unload_chunks/unload_refuses.rs");
