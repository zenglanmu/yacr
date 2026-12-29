//! `-XREF INSERT <name...>` contracts: insert a loaded directly attached
//! external reference's symbols with the xref name stripped.
//!
//! One invocation is **one revision / one ChangeSet / one undo step**.
//! `<prefix>$0$<block>` becomes `<block>` and `<prefix>|<name>` becomes
//! `<name>`. When a local object with the same name exists, no name incrementing
//! happens: it is reused as is (layers keep their local id, layers' entity
//! references are retargeted, blocks keep their local row and INSERT references
//! are retargeted while the owned block's member entities are dropped with its
//! row). The external-reference row is removed. Undo/redo and a snapshot reopen
//! restore the exact pre-insert state. Refusal cases live in
//! `xref_insert_refusals.rs`.

use super::*;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DocumentSnapshot, DrawingDatabase, DrawingDatabaseBuilder,
    ExternalReference, ExternalReferenceStatus, Layer, LayerAttributes, TableKind,
};
use cad_domain::DocumentIdentity;
include!("xref_insert_chunks/insert_strips.rs");
include!("xref_insert_chunks/insert_reuses.rs");
