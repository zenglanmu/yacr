//! External-reference (XREF) resolution and merge-at-import.
//!
//! Spec v2.0 §7.3, §16.2 and ADR 0025: an xref is *read-only content merged into
//! the host database at import time*. Nothing here keeps a live link or
//! re-reads a file later; the host database is the sole authority after import.
//!
//! The module owns three things:
//!
//! 1. The host-side loading policy ([`XrefOptions`]) and its private session
//!    state (active path stack + remaining byte budget). No filesystem access
//!    happens here: [`cad_resources::XrefFileSource`] is implemented by the
//!    carrier.
//! 2. Resolution of every top-level xref block discovered by the importer,
//!    including nested references inside the referenced drawings. Cycle
//!    detection compares the **lexically normalized** path from
//!    [`cad_resources::check_xref_path`]: canonicalisation would need host I/O
//!    and is deliberately left to the carrier.
//! 3. Splicing a referenced [`DrawingDatabase`] into the host builder with id
//!    remapping. Referenced layers and blocks are namespaced, model-space
//!    entities become members of the host xref block, and paper-space content is
//!    deliberately not merged (an xref is model content).
//!
//! # Namespacing (viewer naming, not round-trip)
//!
//! Layers use the host xref block name as a prefix joined with `|`, composing
//! through nesting: `outer|inner|Layer`. Blocks use the same chain with
//! `prefix$0$Name`, so an anonymous `*D0` in a referenced drawing becomes
//! `XREF$0$*D0` and cannot collide with the host's own `*D0`. These names are a
//! stable *viewer* naming scheme; the importer makes no claim that a re-export
//! restores the original external-reference graph.
//!
//! # Status honesty
//!
//! Every failure keeps its specific status (`Missing`, `BrowserUnavailable`,
//! `RefusedPath`, `Cycle`, `DepthExceeded`, `SkippedOverlay`, `Unsupported`,
//! `Unloaded`) plus a stable `import.xref_*` diagnostic. A reference is never
//! turned into an empty success; only a file that really loaded with no
//! model-space geometry is `Loaded`, and that gets an informational diagnostic.

#![allow(unused_imports, unused_macros)]
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use cad_connector_core::DEFAULT_XREF_BYTE_BUDGET;
use cad_resources::{check_xref_path, ResourceLimits, XrefPathVerdict, XrefSourceError};

use super::*;

mod remap;
pub(crate) use remap::remap_geometry;
use remap::remap_visibility;
#[cfg(test)]
pub(crate) use remap::UNMAPPED_BLOCK;

thread_local! {
    static XREF_SESSION: RefCell<Option<XrefSession>> = const { RefCell::new(None) };
}

mod naming;
mod push_xref_diagnostic;
mod splice_xref;
mod xref_session;
pub(crate) use naming::{source_block_name, xref_block_target_name, xref_layer_target_name};
mod merge_plan;
pub use merge_plan::{
    plan_xref_attach, plan_xref_merge, XrefAttachJob, XrefMergeJob, XrefMergeOutcome,
};
pub mod attach_info;
mod preview;
mod runtime_load;
pub use runtime_load::{
    load_runtime_xref, load_runtime_xref_with_path_type, LoadedRuntimeXref, RuntimeXrefLoadError,
    RUNTIME_XREF_MAX_ENTITIES, RUNTIME_XREF_MAX_FILE_BYTES,
};
mod unit_factor;
pub use unit_factor::{metres_per_unit, xref_unit_factor, xref_unit_token};
pub(crate) use xref_session::{
    session_contains, session_depth, session_pop, session_push, session_remaining, session_start,
    session_start_rooted, session_try_charge, xref_current_depth, xref_support_status, XrefSession,
    XrefSessionGuard,
};
