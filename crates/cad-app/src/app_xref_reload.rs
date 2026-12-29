//! `-XREF RELOAD <name...>` and `-XREF PATH <name> <newpath>`.
//! `-XREF ATTACH` shares the same payload and runtime load/merge entry and is
//! handled in [`crate::app_xref_attach`].
//!
//! Both commands re-read one or more directly attached external references and
//! replace their merged content in **one transaction / one revision / one
//! `ChangeSet` / one undo step**:
//!
//! 1. [`cad_db::DrawingDatabase::plan_xref_replace`] computes the removal half
//!    (old member entities, namespaced blocks, unshared xref-dependent layers,
//!    nested xref rows) before anything mutates;
//! 2. the host read policy supplied in the payload re-reads and parses each
//!    referenced drawing (`cad_connector_acadrust::load_runtime_xref`) under the
//!    same lexical path policy, byte budget, cycle stack and depth rule as the
//!    open-time importer;
//! 3. [`cad_connector_acadrust::plan_xref_merge`] produces the namespaced new
//!    content without touching the host until the application applies one
//!    combined batch.
//!
//! Any refusal (unknown/ambiguous/nested/locked/collision/cycle/depth/missing/
//! refused-path/browser-unavailable/unsupported/budget/unreadable) leaves the
//! drawing, revision, history and session untouched. When several names are
//! given, all are loaded and planned first: one failing name refuses the whole
//! line (the classic "-XREF Reload undoes the entire reloading sequence" rule).
//!
//! # Change Path
//!
//! `-XREF PATH <name> <newpath>` is RELOAD against the **new** path: the new
//! path is lexically checked, read, parsed and merged first. Only after all of
//! that succeeds is the row's `raw_path`/`resolved_path`/`status` updated. A
//! failing new path keeps the old path, content and status verbatim.
//!
//! The persisted `tables/xrefs.json` row shape is unchanged and no minor is
//! bumped: success writes the existing `loaded` status with the re-resolved
//! `resolved_path` and clears `reason`.
//!
//! # Bounded synchronous carve-out
//!
//! The re-read/parse/merge runs synchronously on the command thread with hard
//! limits instead of an unbounded parse: 64 MiB per referenced file, 128 MiB per
//! reload tree and 200,000 materialized entities (exceeding any of them is a
//! stable `xref.<op>_budget` refusal, never a truncated merge). Moving this to a
//! background worker with progress/cancellation is a follow-up; this carve-out
//! is deliberate and bounded.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_drawing::next_transaction_id;
use crate::app_utility::document_drawing;
use crate::command_payload::{XrefRuntimeAction, XrefRuntimeCommand};
use cad_connector_acadrust::{
    load_runtime_xref_with_path_type, plan_xref_merge, RuntimeXrefLoadError, XrefMergeJob,
    XrefMergeOutcome,
};
use cad_db::{
    BlockPatch, BlockRow, DbEntity, EntityDisplayState, ExternalReference, LayerPatch, LayerRow,
    XrefPatch, XrefPathType, XrefReplacePlan,
};
use cad_domain::{BlockId, EntityId, LayerId};
use cad_history::{DrawingPatch, DrawingUndoRecord};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
include!("xref_replace.rs");
