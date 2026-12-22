//! External-reference (XREF) resolution and merge-at-import contracts.
//!
//! Every referenced file here is synthetic: host documents are built as
//! `acadrust::CadDocument` values and referenced files are written with
//! acadrust's own DXF writer. No fixture file is added and no network/real
//! filesystem is required; the loader is a recording in-memory
//! [`XrefFileSource`].

#![allow(unused_imports, unused_macros)]
use super::*;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use cad_resources::{ResourceLimits, XrefFileSource, XrefSourceError};

mod attach_info;
mod dir;
#[path = "tests_xref_nested.rs"]
mod nested;
mod preview;
mod runtime_path_and_units;
mod unloaded_attachment_is_never_read;
mod visretain_merge;
mod visretain_mode;
mod xref_override;
pub(crate) use dir::{
    add_block, add_block_line, add_layer, add_model_insert, add_model_line, add_xref_block,
    block_named, browser_source_reports_unavailable_not_empty_success, dxf_bytes, entity,
    has_diagnostic, host_with_xref, loader_refusal_is_refused_path_not_missing,
    missing_file_is_missing_and_never_a_silent_empty_block, options, reference, reference_line_doc,
    run_import, run_level_missing_xref_weakens_the_insert_and_report,
    unsafe_absolute_path_is_refused_without_reading, MemorySource, XrefSpec, DIR,
};
pub(crate) use unloaded_attachment_is_never_read::{
    depth_nine_is_refused_before_reading,
    empty_referenced_model_is_loaded_with_an_informational_diagnostic,
    host_layer_override_wins_over_referenced_attributes,
    insert_to_a_missing_xref_is_missing_after_resolution,
    insert_to_an_xref_without_a_loader_is_missing,
    insert_to_unloaded_xref_is_missing_with_a_stable_message,
    loaded_xref_merges_model_members_and_namespaces_layers,
    non_xref_host_layer_with_the_target_name_is_reused_not_duplicated,
    total_byte_budget_is_enforced_before_parse, unloaded_attachment_is_never_read,
};
