//! `-XREF ATTACH <name> <path> [ATTACH|OVERLAY] [SCALE s | SCALE sx sy sz]
//! [ROTATE deg] [INSERT x y [z]]` contracts.
//!
//! Attach re-reads one referenced drawing through the host source policy and
//! creates its rows in **one revision / one ChangeSet / one undo step**: the
//! new `tables/xrefs.json` row (`loaded`, depth 0, overlay flag, raw and
//! resolved paths), the new `<name>` xref block, the namespaced `<name>$0$...`
//! blocks and `<name>|...` xref-dependent layers, the merged member entities and
//! one model-space placement `INSERT` whose transform is
//! `T(insertion) · Rz(rotation) · S(sx, sy, sz)`. The multi-axis scale and
//! three-dimensional insertion contracts live in the `axes` submodule. Every
//! refusal (duplicate name, block
//! collision, missing/corrupt/cycle/depth/budget source, bad parameters, viewer
//! mode) leaves the drawing, revision and history untouched. Undo/redo and the
//! snapshot/reopen path keep the row, members, layers and placement verbatim.

use super::*;
use crate::{XrefAttachSpec, XrefPathType, XrefRuntimeAction, XrefRuntimeCommand};
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DocumentSnapshot, DrawingDatabase, DrawingDatabaseBuilder,
    ExternalReference, ExternalReferenceStatus, Layer, LayerAttributes,
};
use cad_domain::DocumentIdentity;
use cad_resources::{XrefFileSource, XrefSourceError};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
include!("xref_attach_chunks/attach_creates.rs");
include!("xref_attach_chunks/attach_honors.rs");
include!("xref_attach_chunks/attach_reload.rs");

mod axes;
mod path_type;
