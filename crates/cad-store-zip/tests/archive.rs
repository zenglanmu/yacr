//! Contract tests for the `.ymodel` container (ADR-0037 D11/D12/D13).
//!
//! Every case is a real round trip through `MemorySink`/`MemorySource`: no test
//! inspects private state, and no test asserts a value it did not get back out of
//! an archive. The one exception is the fixture builder below, which hand-writes
//! archives that contain entries this build does not model — the situation the
//! store must preserve.

#![allow(unused_imports, unused_macros)]
mod common;

use std::io::{Cursor, Write};

use serde_json::Value;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipArchive, ZipWriter};

use cad_db::{
    table_entry, ChangeScope, DocumentSnapshot, DocumentStore, ElementSnapshot, MemorySink,
    MemorySource, ModelKind, ModelRecord, ShardSnapshot, StoreError, TableKind, CLASSES_ENTRY,
    DOCUMENT_ENTRY, MODELS_ENTRY,
};
use cad_domain::ymodel::{markers, DocumentHeader, IdCounters, ModelKey, PersistentIdOf, Shard};
use cad_domain::{DatabaseId, DocumentIdentity, EntityId, LayoutId, Revision, Unit, UnitContext};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

use common::{assemble, explode, frame, sha256_hex, v2_record, with_manifest};

#[path = "archive/archive_foreign_path.rs"]
mod archive_foreign_path;
#[path = "archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs"]
mod archive_two_writes_of_one_snapshot_are_byte_identical;
pub(crate) use archive_foreign_path::{
    a_newer_minor_is_refused_before_anything_else_is_parsed,
    a_newer_read_version_is_refused_before_anything_else_is_parsed,
    a_snapshot_survives_a_full_round_trip_with_a_foreign_entry,
    a_tampered_entry_is_an_invalid_document, an_unlisted_foreign_entry_is_preserved_too,
    archive_bytes, element, header, patch_manifest, read_archive, snapshot, tamper,
    the_manifest_never_lists_itself, with_foreign, write_entries_without_manifest, write_snapshot,
    FOREIGN_BODY, FOREIGN_PATH,
};
pub(crate) use archive_two_writes_of_one_snapshot_are_byte_identical::{
    a_budget_below_the_archive_size_aborts_the_sink, a_foreign_entry_cannot_overwrite_a_live_one,
    a_listed_entry_this_build_does_not_model_is_refused_not_dropped,
    a_previous_archive_that_cannot_be_read_fails_the_save,
    a_shard_map_that_disagrees_with_the_entries_is_refused,
    an_archive_without_a_manifest_is_refused,
    deleting_a_table_or_shard_from_the_snapshot_drops_its_entry,
    elements_are_sorted_by_id_and_a_duplicate_is_refused,
    every_modelled_entry_is_in_the_manifest_and_the_shard_map_agrees,
    host_metadata_tables_round_trip_as_opaque_rows,
    the_manifest_pins_the_document_and_the_import_baseline,
    two_writes_of_one_snapshot_are_byte_identical,
};
