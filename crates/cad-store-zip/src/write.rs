//! Encoding a [`cad_db::DocumentSnapshot`] into `.ymodel` bytes (ADR-0037 D11).
//!
//! The save is **incremental at the entry level**: an element shard the commit did
//! not touch (`dirty.shards ∪ dirty.prev_shards`, Phase 2) is copied from the
//! previous archive at the compressed-byte level with
//! [`zip::ZipWriter::raw_copy_file`], while a shard the commit touched is
//! re-encoded from the snapshot. An entry that is no longer live simply is not
//! written and cannot reappear on the next open. The other entries carried over
//! are the **foreign** ones, also raw-copied — never parsed, never re-compressed,
//! never dropped.
//!
//! Everything else is small and always re-encoded: `document.json`,
//! `schema/classes.json`, `tables/models.json` and every `tables/*.json` row set.
//! Raw-copying a modelled entry needs the previous archive's manifest to describe
//! it; a first save has no previous archive, so every entry is encoded then.
//!
//! # Entry payloads
//!
//! Every entry this save encodes is a `Stored` zip entry (a copied foreign entry
//! keeps its original compression method). A modelled JSON entry's payload is one
//! zstd frame ([`crate::codec`]) whose header pledges the logical JSON length; a
//! texture or resource entry's payload is its bytes verbatim. The manifest records
//! which (`codec`) plus the logical and stored lengths and digests. Because the
//! frame is a buffer, it is hashed (`sha256_c`) before it is written, and a
//! raw-copied entry inherits the source record verbatim — the copied payload is
//! unchanged.
//!
//! The write order is the format's: every entry in sorted path order, then
//! `manifest.json` **last** (its entry table can only be built once every other
//! entry has been hashed), then the zip central directory via `finish`.
//!
//! # Streaming, and why `begin` gets no size hint
//!
//! Entries are fed to the sink one at a time through [`SinkWriter`]: at most one
//! entry's JSON and its compressed frame exist as buffers, so a 200 MB document
//! does not need a 400 MB spike. The consequence is that the archive's total size
//! is genuinely unknown
//! when `sink.begin` runs — a hint would be a guess, and a wrong hint is worse
//! than `None` (a carrier could reserve the wrong amount or refuse a save that
//! would have fit). The budget is therefore enforced per chunk, which is what
//! ADR-0037 D16 asks for anyway.

#![allow(unused_imports, unused_macros)]
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Write};

use serde_json::Value;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipArchive, ZipWriter};

use cad_db::{
    table_entry, ByteSink, ChangeScope, DocumentSnapshot, ModelRecord, SaveReport, ShardSnapshot,
    StoreError, CLASSES_ENTRY, DOCUMENT_ENTRY, MODELS_ENTRY,
};
use cad_domain::ymodel::{markers, DocumentHeader, ModelKey, Shard};
use cad_domain::{BundledKind, DocumentIdentity};

use crate::codec::FrameEncoder;
use crate::crc32::crc32;
use crate::json::{hex_lower, malformed, sha256_hex, Sha256Sum};
use crate::manifest::{Codec, EntryRecord, Manifest};
use crate::models::{models_value, storable_model_id};
use crate::previous::{self, PreviousArchive};
use crate::resources::{self, check_write_key_matches_digest};
use crate::schema::classes_value;
use crate::sink::{io_error, zip_error, SinkWriter, WriteMetrics};
use crate::MANIFEST_ENTRY;

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    use cad_db::ModelKind;
    use cad_domain::ymodel::markers;
    use cad_domain::ymodel::ModelKey;
    use cad_domain::ymodel::{IdCounters, Shard};
    use cad_domain::{DatabaseId, Revision, UnitContext};

    fn header(serial: u128) -> DocumentHeader {
        DocumentHeader {
            database: DatabaseId(1),
            units: UnitContext::drawing_units(),
            identity: DocumentIdentity::Temporary(serial),
            resource_keys: Vec::new(),
            embed_resources: false,
            application_domain: None,
            variables: serde_json::json!({}),
            next: IdCounters::default(),
        }
    }

    #[test]
    fn a_saved_archive_reads_back_through_the_zstd_codec() {
        use cad_db::{ChangeScope, MemorySink};

        let snapshot = DocumentSnapshot {
            header: header(1),
            revision: Revision(3),
            models: Vec::new(),
            shards: Vec::new(),
            tables: Default::default(),
            textures: Default::default(),
            resources: Default::default(),
            resource_names: Default::default(),
            resource_sources: Default::default(),
        };
        let mut sink = MemorySink::new();
        encode(
            None,
            None,
            &ChangeScope::default(),
            None,
            None,
            None,
            &snapshot,
            &mut sink,
        )
        .expect("save");
        let bytes = sink.into_committed_bytes().expect("committed");
        let parsed = crate::read::parse(&bytes).expect("parse");
        assert_eq!(parsed.loaded.snapshot.revision, Revision(3));

        // Every modelled JSON entry is a zstd frame in a Stored zip entry, and the
        // manifest records the stored payload's digest and length for it.
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).expect("zip");
        let mut manifest = Vec::new();
        {
            use std::io::Read as _;
            archive
                .by_name(MANIFEST_ENTRY)
                .expect("manifest")
                .read_to_end(&mut manifest)
                .expect("read manifest");
        }
        let manifest: Value = serde_json::from_slice(&manifest).expect("manifest json");
        let entries = manifest["entries"].as_array().expect("entries");
        assert!(!entries.is_empty());
        let mut saw_zstd = false;
        for entry in entries {
            assert_eq!(entry["codec"], Value::from("zstd"), "{entry}");
            assert!(entry["sha256_c"].is_string(), "a modelled entry records it");
            let record_len_c = entry["len_c"].as_u64().expect("len_c");
            let file = archive
                .by_name(entry["path"].as_str().expect("path"))
                .expect("entry");
            assert_eq!(
                file.compression(),
                zip::CompressionMethod::Stored,
                "{} must be Stored",
                entry["path"]
            );
            assert_eq!(file.compressed_size(), record_len_c);
            saw_zstd = true;
        }
        assert!(saw_zstd);
    }

    #[test]
    fn texture_entry_accepts_only_the_canonical_key_form() {
        let key = "4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png";
        assert_eq!(
            texture_entry(key).expect("a canonical png key"),
            format!("textures/{key}")
        );
        assert_eq!(
            texture_entry("0f1e2d3c4b5a69788796a5b4c3d2e1f0.jpg").expect("a canonical jpg key"),
            "textures/0f1e2d3c4b5a69788796a5b4c3d2e1f0.jpg"
        );
        for bad in [
            "",
            "/tmp/tex.png",
            "../tex.png",
            "textures/4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png",
            "4C2F2E0A5F3D9B7C1E8A6D4B2C0F9E71.png",
            "4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.jpeg",
            "tex.png",
        ] {
            let error = texture_entry(bad).expect_err(bad);
            assert_eq!(error.marker, markers::INVALID_DOCUMENT, "{bad}: {error}");
        }
    }

    #[test]
    fn the_plan_emits_one_binary_entry_per_snapshot_texture() {
        let key = "4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png";
        let mut snapshot = DocumentSnapshot {
            header: header(1),
            revision: Revision(1),
            models: Vec::new(),
            shards: Vec::new(),
            tables: Default::default(),
            textures: BTreeMap::from([(
                key.to_string(),
                Arc::from(vec![0x89u8, b'P', b'N', b'G']),
            )]),
            resources: Default::default(),
            resource_names: Default::default(),
            resource_sources: Default::default(),
        };
        let (planned, _) = plan_entries(&snapshot).expect("plan");
        let entry = planned
            .iter()
            .find(|entry| entry.path == format!("textures/{key}"))
            .expect("the texture entry is planned");
        assert!(
            matches!(entry.body, Some(Body::Binary(_))),
            "a texture is a binary body"
        );
        assert!(entry.copy.is_none(), "a texture is never raw-copied");

        // The snapshot is the authority: dropping the texture drops the entry.
        snapshot.textures.clear();
        let (planned, _) = plan_entries(&snapshot).expect("plan");
        assert!(
            planned
                .iter()
                .all(|entry| !entry.path.starts_with("textures/")),
            "no orphan texture entry may be written"
        );

        // An invalid key is refused before any byte is written.
        snapshot
            .textures
            .insert("../escape.png".to_string(), Arc::from(vec![1u8]));
        assert!(plan_entries(&snapshot).is_err());
    }

    #[test]
    fn shard_entries_name_the_model_and_shard() {
        assert_eq!(shard_entry(1024, Shard(0)), "elements/1024-0.json");
        assert_eq!(shard_entry(1024, Shard(7)), "elements/1024-7.json");
    }

    #[test]
    fn the_derived_uuid_is_stable_and_uuid_shaped() {
        let first = derive_document_uuid(&header(1));
        assert_eq!(first, derive_document_uuid(&header(1)));
        assert_ne!(first, derive_document_uuid(&header(2)));
        assert_eq!(first.len(), 36);
        let groups: Vec<&str> = first.split('-').collect();
        assert_eq!(
            groups.iter().map(|group| group.len()).collect::<Vec<_>>(),
            [8, 4, 4, 4, 12]
        );
        assert!(groups[2].starts_with('8'), "{first}");
        assert!(groups[3].starts_with('a'), "{first}");
        assert!(first.chars().all(|c| c.is_ascii_hexdigit() || c == '-'));
    }

    #[test]
    fn the_plan_covers_the_header_registry_models_tables_and_shards() {
        let mut snapshot = DocumentSnapshot {
            header: header(1),
            revision: Revision(4),
            models: vec![ModelRecord {
                key: ModelKey::ModelSpace,
                kind: ModelKind::ModelSpace,
                name: None,
                owner: None,
            }],
            shards: vec![
                ShardSnapshot {
                    model: ModelKey::ModelSpace,
                    shard: Shard(1),
                    elements: Vec::new(),
                },
                ShardSnapshot {
                    model: ModelKey::ModelSpace,
                    shard: Shard(0),
                    elements: Vec::new(),
                },
            ],
            tables: Default::default(),
            textures: Default::default(),
            resources: Default::default(),
            resource_names: Default::default(),
            resource_sources: Default::default(),
        };
        snapshot.tables.set(cad_db::TableKind::Layers, Vec::new());
        let (planned, shard_map) = plan_entries(&snapshot).expect("plan");
        let paths: Vec<&str> = planned.iter().map(|entry| entry.path.as_str()).collect();
        assert!(paths.contains(&DOCUMENT_ENTRY));
        assert!(paths.contains(&CLASSES_ENTRY));
        assert!(paths.contains(&MODELS_ENTRY));
        assert!(paths.contains(&"tables/layers.json"));
        let key = ModelKey::ModelSpace.persistent().raw().to_string();
        assert_eq!(
            shard_map.get(&key).map(Vec::as_slice),
            Some(
                &[
                    format!("elements/{key}-0.json"),
                    format!("elements/{key}-1.json"),
                ][..]
            )
        );
        // Only shard entries are marked copyable; the header, registry, models and
        // tables are always re-encoded.
        let marked: BTreeSet<(ModelKey, Shard)> = planned
            .iter()
            .filter_map(|entry| match entry.copy {
                Some(CopySource::Shard(model, shard)) => Some((model, shard)),
                _ => None,
            })
            .collect();
        assert_eq!(
            marked,
            BTreeSet::from([
                (ModelKey::ModelSpace, Shard(0)),
                (ModelKey::ModelSpace, Shard(1))
            ])
        );
    }

    #[test]
    fn two_shards_cannot_share_an_entry() {
        let snapshot = DocumentSnapshot {
            header: header(1),
            revision: Revision(1),
            models: Vec::new(),
            shards: vec![
                ShardSnapshot {
                    model: ModelKey::ModelSpace,
                    shard: Shard(0),
                    elements: Vec::new(),
                },
                ShardSnapshot {
                    model: ModelKey::ModelSpace,
                    shard: Shard(0),
                    elements: Vec::new(),
                },
            ],
            tables: Default::default(),
            textures: Default::default(),
            resources: Default::default(),
            resource_names: Default::default(),
            resource_sources: Default::default(),
        };
        assert!(plan_entries(&snapshot).is_err());
    }
}
mod no_import_baseline;
mod write_entries;
pub(crate) use no_import_baseline::{
    copyable_shard, encode, encode_error, plan_entries, shard_entry, texture_entry,
    unrepresentable_model, Body, CopySource, Planned, ShardMap, ZipSink, NO_IMPORT_BASELINE,
};
pub(crate) use write_entries::{
    derive_document_uuid, entry_options, start_entry, write_binary, write_entries,
};
