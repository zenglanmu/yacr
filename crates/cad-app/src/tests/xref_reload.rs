//! `-XREF RELOAD <name...>` and `-XREF PATH <name> <newpath>` contracts.
//!
//! Reload re-reads a directly attached referenced drawing through the host
//! source policy and replaces its merged content in **one revision / one
//! ChangeSet / one undo step**. The placement INSERT and provenance block are
//! kept; old members, namespaced blocks, unshared xref-dependent layers and
//! nested xref rows are replaced. Every load/merge refusal (missing, cycle,
//! locked, unsupported, ...) leaves the drawing, revision and history untouched.
//! Change Path is RELOAD against the new path: only a fully successful read +
//! merge updates `raw_path`/`resolved_path`/`status`; a failure keeps the old
//! path and content verbatim.

use super::*;
use crate::{XrefRuntimeAction, XrefRuntimeCommand};
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DocumentSnapshot, DrawingDatabase, DrawingDatabaseBuilder,
    ExternalReference, ExternalReferenceStatus, Layer, LayerAttributes,
};
use cad_domain::DocumentIdentity;
use cad_resources::{XrefFileSource, XrefSourceError};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
include!("xref_reload_chunks/reload_re.rs");
include!("xref_reload_chunks/reload_refuses.rs");

mod visretain;
