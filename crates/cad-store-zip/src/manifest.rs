//! `manifest.json`: the container's table of contents and the format's version
//! gate (ADR-0037 D11, D13).
//!
//! ```text
//! {"document_uuid": "…", "entries": [{"codec": "zstd", "crc": 1,
//!                                     "foreign": false, "len": 2, "len_c": 1,
//!                                     "path": "document.json",
//!                                     "sha256": "…", "sha256_c": "…"}, …],
//!  "format": {"minor": 2, "read": 2, "write": 2}, "generator": "yacr/0.1.16",
//!  "open_revision": 0, "saved_at": null, "saved_revision": 7,
//!  "shard_map": {"10": ["elements/10-0.json"]}}
//! ```
//!
//! Every encoded zip entry is `Stored` (a copied foreign entry keeps its original
//! compression method); `codec` says how to read its payload (`zstd`, `raw` or
//! `opaque`), `len` is the logical (decompressed) length and `len_c` the stored
//! payload's length. `sha256` describes the logical bytes, `sha256_c` the stored
//! payload (absent exactly for `opaque` entries), and `crc` is the central
//! directory's CRC — for a `Stored` entry, the stored payload's.
//!
//! Rules enforced here rather than left to convention:
//!
//! * `manifest.json` never lists itself — a self-referential hash has no fixed
//!   point, and its integrity is the zip CRC (D11);
//! * `entries` is sorted by `path`, so two writes of one snapshot produce one
//!   sequence of entry records;
//! * `shard_map` keys are the raw decimal model ids, values the shard entries of
//!   that model in sorted order;
//! * every hash is 64 lowercase hex digits, the single spelling this format
//!   emits (an uppercase hash is a different string, so accepting both would make
//!   the archive's bytes reader-dependent);
//! * unknown manifest fields are refused: a newer writer's field would be
//!   dropped by the next save (D11).

#![allow(unused_imports, unused_macros)]
use std::collections::BTreeMap;

use serde_json::{Map, Value};

use cad_db::{FormatVersion, ManifestSummary, StoreError};
use cad_domain::Revision;

use crate::json::{malformed, Reader};
use crate::MANIFEST_ENTRY;

#[cfg(test)]
mod tests {
    use super::*;

    fn record(path: &str) -> EntryRecord {
        EntryRecord {
            path: path.to_string(),
            codec: Codec::Zstd,
            sha256: "a".repeat(64),
            sha256_c: Some("b".repeat(64)),
            len: 12,
            len_c: 8,
            crc: 0xdead_beef,
            foreign: false,
        }
    }

    fn sample() -> Manifest {
        let mut shard_map = BTreeMap::new();
        shard_map.insert("10".to_string(), vec!["elements/10-0.json".to_string()]);
        Manifest {
            format: FormatVersion {
                read: 2,
                write: 2,
                minor: 2,
            },
            generator: "yacr/test".to_string(),
            document_uuid: "0f8fad5b-d9cb-469f-a165-70867728950e".to_string(),
            open_revision: 3,
            saved_revision: 9,
            saved_at: Some("2026-11-18T00:00:00Z".to_string()),
            shard_map,
            entries: vec![record("document.json")],
        }
    }

    fn round_trip(manifest: &Manifest) -> Manifest {
        let text = serde_json::to_string(&manifest.to_json_value()).expect("serialize");
        let parsed: Value = serde_json::from_str(&text).expect("parse");
        Manifest::from_json_value(&parsed).expect("decode")
    }

    #[test]
    fn manifest_round_trips_and_keeps_every_field() {
        let manifest = sample();
        assert_eq!(round_trip(&manifest), manifest);
    }

    #[test]
    fn entries_are_written_sorted_by_path() {
        let mut manifest = sample();
        manifest.entries = vec![record("tables/models.json"), record("document.json")];
        let value = manifest.to_json_value();
        let paths: Vec<&str> = value["entries"]
            .as_array()
            .expect("array")
            .iter()
            .map(|entry| entry["path"].as_str().expect("string"))
            .collect();
        assert_eq!(paths, ["document.json", "tables/models.json"]);
        // Reading sorts too, so the decoded order is the canonical one.
        let mut expected = manifest.entries.clone();
        expected.sort_by(|left, right| left.path.cmp(&right.path));
        assert_eq!(round_trip(&manifest).entries, expected);
    }

    #[test]
    fn a_manifest_listing_itself_is_refused() {
        let mut manifest = sample();
        manifest.entries = vec![record(MANIFEST_ENTRY)];
        let value = manifest.to_json_value();
        assert!(Manifest::from_json_value(&value).is_err());
    }

    #[test]
    fn duplicate_entries_and_bad_hashes_are_refused() {
        let mut manifest = sample();
        manifest.entries = vec![record("a.json"), record("a.json")];
        assert!(Manifest::from_json_value(&manifest.to_json_value()).is_err());

        let mut manifest = sample();
        manifest.entries[0].sha256 = "A".repeat(64);
        assert!(Manifest::from_json_value(&manifest.to_json_value()).is_err());

        let mut manifest = sample();
        manifest.entries[0].sha256 = "a".repeat(63);
        assert!(Manifest::from_json_value(&manifest.to_json_value()).is_err());

        let mut manifest = sample();
        manifest.entries[0].sha256_c = Some("z".repeat(64));
        assert!(Manifest::from_json_value(&manifest.to_json_value()).is_err());
    }

    #[test]
    fn the_codec_decides_which_hash_fields_may_be_present() {
        // An opaque entry is not hashed at the payload level; a modelled one is.
        let mut manifest = sample();
        manifest.entries[0].codec = Codec::Opaque;
        manifest.entries[0].sha256_c = None;
        assert!(Manifest::from_json_value(&manifest.to_json_value()).is_ok());

        let mut manifest = sample();
        manifest.entries[0].codec = Codec::Opaque;
        assert!(Manifest::from_json_value(&manifest.to_json_value()).is_err());

        let mut manifest = sample();
        manifest.entries[0].sha256_c = None;
        assert!(Manifest::from_json_value(&manifest.to_json_value()).is_err());

        // A raw entry stores its logical bytes, so both pairs must agree.
        let mut manifest = sample();
        manifest.entries[0].codec = Codec::Raw;
        manifest.entries[0].sha256_c = Some(manifest.entries[0].sha256.clone());
        manifest.entries[0].len_c = manifest.entries[0].len;
        assert!(Manifest::from_json_value(&manifest.to_json_value()).is_ok());

        let mut manifest = sample();
        manifest.entries[0].codec = Codec::Raw;
        manifest.entries[0].sha256_c = Some(manifest.entries[0].sha256.clone());
        assert!(
            Manifest::from_json_value(&manifest.to_json_value()).is_err(),
            "raw: len != len_c"
        );

        let mut manifest = sample();
        manifest.entries[0].codec = Codec::Raw;
        manifest.entries[0].len_c = manifest.entries[0].len;
        assert!(
            Manifest::from_json_value(&manifest.to_json_value()).is_err(),
            "raw: sha256 != sha256_c"
        );

        // An unknown codec token is not silently treated as opaque.
        let mut value = sample().to_json_value();
        value["entries"][0]["codec"] = Value::String("gzip".to_string());
        assert!(Manifest::from_json_value(&value).is_err());
    }

    #[test]
    fn probe_format_reads_only_the_version() {
        let value = sample().to_json_value();
        assert_eq!(
            probe_format(&value).expect("probe"),
            FormatVersion {
                read: 2,
                write: 2,
                minor: 2,
            }
        );

        // The gate runs before the rest is parsed: other fields may be damaged
        // or absent, and are not this function's business.
        let value = serde_json::json!({
            "format": {"read": 2, "write": 2, "minor": 3},
            "entries": "not an array",
        });
        assert_eq!(probe_format(&value).expect("probe").minor, 3);

        // Inside `format` it is still strict, and a missing `format` is refused.
        let value = serde_json::json!({
            "format": {"read": 2, "write": 2, "minor": 3, "future": true},
        });
        assert!(probe_format(&value).is_err());
        let value = serde_json::json!({"entries": []});
        assert!(probe_format(&value).is_err());
    }

    #[test]
    fn unknown_fields_and_bad_types_are_refused() {
        let mut value = sample().to_json_value();
        value["future"] = Value::Bool(true);
        assert!(Manifest::from_json_value(&value).is_err());

        let mut value = sample().to_json_value();
        value["format"]["future"] = Value::Bool(true);
        assert!(Manifest::from_json_value(&value).is_err());

        let mut value = sample().to_json_value();
        value["shard_map"] = serde_json::json!({"model": []});
        assert!(Manifest::from_json_value(&value).is_err());

        let mut value = sample().to_json_value();
        value["format"]["read"] = Value::from(u64::from(u32::MAX) + 1);
        assert!(Manifest::from_json_value(&value).is_err());

        let mut value = sample().to_json_value();
        value["format"]["minor"] = Value::from(-1);
        assert!(Manifest::from_json_value(&value).is_err());
    }

    #[test]
    fn the_summary_hides_the_hash_table() {
        let manifest = sample();
        let summary = manifest.summary(vec!["raw/x.bin".to_string()]);
        assert_eq!(summary.format, manifest.format);
        assert_eq!(summary.open_revision, Revision(3));
        assert_eq!(summary.saved_revision, Revision(9));
        assert_eq!(summary.foreign_entries, ["raw/x.bin"]);
    }
}
mod context;
pub(crate) use context::{
    check_hash, probe_format, u32_field, Codec, EntryRecord, Manifest, CONTEXT,
};
