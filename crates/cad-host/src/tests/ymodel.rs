//! Native `.ymodel` open/save through the host file funnel (ADR-0037 D2/D3/D12).
//!
//! The archive itself is carrier-owned (`cad-store-zip` is unreachable from
//! `cad-*`), so these contracts drive a **fake** [`DocumentArchive`]: what is
//! under test is the host wiring — which pipeline a target selects, what is
//! installed, which revision is recorded, and that every refusal leaves both the
//! document and the target file untouched.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_app::{Command, CommandId, CommandPayload};
use cad_db::{ChangeScope, DocumentSnapshot, FormatVersion, ManifestSummary};
use cad_domain::ymodel::{ModelKey, Shard};
use cad_domain::Revision;
use cad_platform::{ArchiveBytes, ArchiveError, ArchiveWrite, DocumentArchive, LoadedArchive};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Mutex;

mod a_second_save_carries_only_the_edits_since_the_f;
mod layer_settings_persist;
mod persisted_settings;
mod save_is_always_the_native_archive_whatever_the_s;
mod ymodel_path;
pub(crate) use a_second_save_carries_only_the_edits_since_the_f::{
    a_layer_rename_marks_the_layers_table_and_survives_a_save_and_reopen,
    a_native_save_refuses_an_externally_modified_target,
    a_save_as_keeps_the_source_archive_and_the_accumulated_scope,
    a_save_stamps_document_times_and_a_reopen_preserves_them,
    a_second_save_carries_only_the_edits_since_the_first_one,
    opening_a_document_clears_the_accumulated_scope,
};
pub(crate) use save_is_always_the_native_archive_whatever_the_s::{
    a_ymodel_save_without_an_archive_refuses_by_name,
    import_report_and_source_rows_survive_a_save_and_reopen,
    save_is_always_the_native_archive_whatever_the_source_was,
};
pub(crate) use ymodel_path::{
    a_corrupt_ymodel_archive_refuses_and_keeps_the_previous_document,
    a_native_save_writes_the_archive_and_advances_the_saved_revision, archived_document, core_with,
    manifest, open_ymodel, opening_a_ymodel_target_installs_the_archived_document,
    opening_a_ymodel_target_without_an_archive_refuses_by_name, target, FakeArchive, RecordedWrite,
    YmodelFiles, YMODEL_PATH,
};
