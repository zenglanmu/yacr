//! `-XREF DETACH <name...>` contracts: runtime external-reference detach.
//!
//! Detach is the one post-import xref write. It cascades the INSERT instances,
//! the xref-owned block definitions (including the namespaced
//! `<name>$0$...` blocks the splice created), the xref-dependent layers no
//! surviving row uses, and the xref metadata rows — all in **one revision /
//! one ChangeSet / one undo step**. Shared host layers stay, locked layers and
//! nested references refuse with zero writes, and undo/redo plus a snapshot
//! reopen restore the exact pre-detach state.

use super::*;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DocumentSnapshot, DrawingDatabase, DrawingDatabaseBuilder,
    ExternalReference, ExternalReferenceStatus, Layer, LayerAttributes, TableKind,
};
use cad_domain::DocumentIdentity;
include!("xref_detach_chunks/detach_cascades.rs");
include!("xref_detach_chunks/detach_refuses.rs");
