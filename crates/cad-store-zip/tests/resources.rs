//! Bundled external resources: `resources/<kind>/<key>` entries and
//! `tables/resources.json` (ADR-0040 D1/D4/D5/D6/D8/D12/D18).
//!
//! Everything here is a real archive round trip. The only hand-built archives are
//! the ones no API can produce: a listed entry with a path this build does not
//! model, and a **foreign** blob sitting at a content-addressed resource path —
//! both of which exist to prove the store refuses or takes over rather than
//! silently losing bytes.

#![allow(unused_imports, unused_macros)]
mod common;

use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::Value;

use cad_db::{
    ChangeScope, DocumentSnapshot, DocumentStore, DrawingDatabase, DrawingDatabaseBuilder,
    MemorySink, MemorySource, SaveReport, StoreError, TableKind,
};
use cad_domain::ymodel::{markers, DocumentHeader, IdCounters};
use cad_domain::{BundledKind, DatabaseId, DocumentIdentity, Revision, UnitContext};
use cad_store_zip::ZipDocumentStore;

use common::{assemble, crc32, explode, sha256_hex, v2_record};

#[path = "resources/resources_a_key_that_does_not_name_its_bytes_is_refused_on.rs"]
mod resources_a_key_that_does_not_name_its_bytes_is_refused_on;
#[path = "resources/resources_font.rs"]
mod resources_font;
pub(crate) use resources_a_key_that_does_not_name_its_bytes_is_refused_on::{
    a_foreign_blob_at_a_resource_path_is_taken_over_or_refused,
    a_key_that_does_not_name_its_bytes_is_refused_on_read_too,
    a_key_that_does_not_name_its_bytes_is_refused_on_write,
    a_name_edited_in_one_representation_only_refuses_the_save,
    a_resource_only_archive_is_kept_as_the_next_save_s_base,
    a_sourceless_resource_is_a_fixed_point_through_a_database,
    illegal_key_forms_are_refused_on_write_and_yield_unsupported_minor_on_read,
    rows_without_payloads_are_refused_not_written_as_a_lower_minor,
    the_loaded_resource_map_is_keyed_by_kind_and_key,
};
pub(crate) use resources_font::{
    add_resource, add_row, an_unchanged_resource_is_raw_copied_and_the_archive_stays_stable,
    header, key_for, manifest_entry, read_archive, rename_entry, replace_unlisted, snapshot,
    the_minor_is_per_document_so_a_plain_document_stays_minor_four,
    three_resources_round_trip_with_their_names_sources_and_table_body, unlist, with_listed_entry,
    write_snapshot, FONT,
};
