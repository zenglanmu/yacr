//! `-XREF BIND <name...>` contracts: bind a loaded directly attached external
//! reference's namespaced blocks and layers into the xref namespace.
//!
//! One invocation is **one revision / one ChangeSet / one undo step**. The plan
//! keeps the xref namespace: blocks stay `<prefix>$0$<name>` and xref-dependent
//! layers become `<prefix>$0$<name>` (clearing `xref_dependent`), with the next
//! `$<n>$` slot on a conflict; ids are kept so member layers, INSERT block
//! references and nested block references follow automatically, and the
//! external-reference row is removed. Nested/unloaded/opaque/dynamic/locked/
//! unresolved-symbol cases refuse with zero writes. Undo/redo and a snapshot
//! reopen restore the exact pre-bind state.

use super::*;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DocumentSnapshot, DrawingDatabase, DrawingDatabaseBuilder,
    DynamicBlockVisibility, ExternalReference, ExternalReferenceStatus, Layer, LayerAttributes,
    Style, TableKind,
};
use cad_domain::DocumentIdentity;
include!("xref_bind_chunks/bind_renames.rs");
include!("xref_bind_chunks/bind_references.rs");
