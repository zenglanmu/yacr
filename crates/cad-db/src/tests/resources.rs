//! Document-bundled external resource contracts (ADR-0040 A3/A5).
//!
//! What must hold for the feature to be honest:
//!
//! 1. a bundled key is the canonical `<32 lower hex>.<allowed ext>` form or
//!    nothing — the same refusal at insert time and at load time;
//! 2. `(kind, name)` is unique, so one logical reference never resolves to two
//!    payloads (D4);
//! 3. the bytes, the name mapping and the collection-time source are document
//!    state: inserted through the builder, carried by [`DocumentSnapshot`], and
//!    readable through `resource*`/`resource_name`/`resource_key_for_name`;
//! 4. the policy is document state too: it round-trips through `document.json`
//!    and a `None` document is byte-compatible with a minor ≤ 4 archive.

#![allow(unused_imports, unused_macros)]
use std::sync::Arc;

use cad_domain::*;

use crate::{DocumentSnapshot, DrawingDatabase, DrawingDatabaseBuilder};

mod font_key;
mod the_resource_table_is_a_plain_row_array;
pub(crate) use font_key::{
    a_document_with_resources_writes_the_resource_table,
    a_document_without_resources_writes_no_resource_table_at_all,
    a_second_key_cannot_claim_a_used_name, database_with_resources,
    drop_resource_removes_the_payload_name_and_source,
    embed_resources_is_document_state_and_survives_a_snapshot, font_bytes, image_bytes,
    insert_resource_is_idempotent_for_one_content_addressed_key,
    insert_resource_refuses_a_key_the_archive_could_not_name,
    insert_resource_refuses_an_empty_payload_or_name,
    resources_name_mapping_and_sources_round_trip_through_a_snapshot,
    set_resource_source_refuses_an_absent_resource, snapshot_of, xref_bytes, FONT_KEY, IMAGE_KEY,
    OTHER_FONT_KEY, XREF_KEY,
};
pub(crate) use the_resource_table_is_a_plain_row_array::{
    a_duplicate_resource_name_or_key_is_refused,
    a_payload_without_a_table_row_or_a_row_without_bytes_refuses_the_load,
    an_unusable_resource_in_a_snapshot_refuses_the_load, the_resource_table_is_a_plain_row_array,
};
