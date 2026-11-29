//! `resources/<kind>/<key>` binary entries and the
//! `tables/resources.json` mapping (ADR-0040 D1/D4/D5/D6/D8).
//!
//! Three kinds of asset can be packed into an archive beside the document:
//! `font`, `xref` and `image`. The bytes live in one content-addressed binary
//! entry each (`<sha256 prefix as 32 lowercase hex>.<ext>`), and the logical name
//! that references them lives in `tables/resources.json` — a **plain row array**
//! like every other table, never an object envelope (D4: an object shell would
//! make every archive carrying resources unreadable).
//!
//! # One entry predicate, not a prefix match
//!
//! [`resource_entry`] is the only definition of "this path is a modelled resource
//! entry": `resources/<kind>/<key>` with a kind this build knows and a key form
//! [`cad_domain::is_valid_bundled_key`] accepts. It is used by the read side (is
//! this entry modelled, and what does it hold), by the planner (what path does
//! this snapshot resource become) and by the mapping check. A bare `resources/`
//! prefix must **not** be treated as modelled: `is_modelled` is an allow-list of
//! what the next save re-encodes, so accepting a path nothing decodes would carry
//! it into the snapshot-less void and drop its bytes on the next save (D6).
//!
//! # Key/content invariant
//!
//! A key's hex prefix **is** the payload's SHA-256 prefix. That cannot be checked
//! in `cad-db` (it has no hash dependency), so it is asserted here, on both
//! sides, at the one place that already has the digest:
//!
//! * writing: [`check_write_key_matches_digest`] runs before the zip entry is
//!   started, and reports `resource.invalid_key` (a collector bug);
//! * reading: the manifest's `sha256` has already been verified against the bytes
//!   by the reader, and a key that does not match them is
//!   `ymodel.invalid_document` ([`check_read_key_matches_digest`]).
//!
//! Without the write-side check a collector that computed the wrong key would
//! store bytes under a name that does not describe them, and every later save
//! would raw-copy those stale bytes under the wrong key (D1/D8).
//!
//! # What is *not* here
//!
//! `textures/<key>` (ADR-0038) keeps its own predicate and is never raw-copied
//! (ADR-0040 D14). `raw/` entries stay foreign: never parsed, never re-encoded.

#![allow(unused_imports, unused_macros)]
use std::collections::btree_map::Entry;
use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::Value;

use cad_db::{DocumentSnapshot, StoreError, TableKind};
use cad_domain::ymodel::markers;
use cad_domain::{is_valid_bundled_key, BundledKind};

use crate::crc32::Crc32;
use crate::json::{malformed, sha256_hex, Reader, Sha256Sum};

#[cfg(test)]
mod tests {
    use super::*;

    /// The canonical 32-hex prefix of a key.
    const HEX: &str = "9f3a1c0d5e7b2468ace013579bdf2468";

    #[test]
    fn only_the_canonical_entry_form_is_modelled() {
        for (path, kind, key) in [
            (
                format!("resources/font/{HEX}.ttf"),
                BundledKind::Font,
                format!("{HEX}.ttf"),
            ),
            (
                format!("resources/xref/{HEX}.dwg"),
                BundledKind::Xref,
                format!("{HEX}.dwg"),
            ),
            (
                format!("resources/image/{HEX}.webp"),
                BundledKind::Image,
                format!("{HEX}.webp"),
            ),
        ] {
            assert_eq!(resource_entry(&path), Some((kind, key.as_str())));
            assert_eq!(
                resource_path(kind, &key).expect("valid"),
                path,
                "the path helper must agree with the predicate"
            );
        }
        for bad in [
            String::new(),
            "resources/".to_string(),
            "resources/font/".to_string(),
            format!("resources/font/{HEX}.TTF"),
            format!("resources/font/{HEX}.docx"),
            format!("resources/texture/{HEX}.png"),
            format!("resources/font/../{HEX}.ttf"),
            format!("resources/font//tmp/{HEX}.ttf"),
            format!("resources/font/{HEX}.ttf/"),
            format!("resources//{HEX}.ttf"),
            format!("textures/{HEX}.png"),
            format!("raw/{HEX}.ttf"),
            format!("{HEX}.ttf"),
        ] {
            assert_eq!(resource_entry(&bad), None, "accepted {bad:?}");
        }
        // A key that is not canonical cannot become a path either.
        assert_eq!(
            resource_path(BundledKind::Font, "../x.ttf")
                .unwrap_err()
                .marker,
            markers::RESOURCE_UNSUPPORTED_KIND
        );
    }

    #[test]
    fn a_key_must_name_its_payload_on_both_sides() {
        let bytes = b"a font payload";
        let digest = crate::json::sha256_hex(bytes);
        let key = format!("{}.ttf", &digest[..32]);
        check_read_key_matches_digest(BundledKind::Font, &key, &digest, "resources/font/x")
            .expect("the key names its content");
        check_write_key_matches_digest(BundledKind::Font, &key, &digest, "resources/font/x")
            .expect("the key names its content");

        let wrong = format!("{}.ttf", "0".repeat(32));
        // Load side: the manifest already described the bytes, so this is a
        // malformed archive.
        let error = check_read_key_matches_digest(BundledKind::Font, &wrong, &digest, "p")
            .expect_err("wrong prefix");
        assert_eq!(error.marker, markers::INVALID_DOCUMENT, "{error}");
        // Write side: the caller computed the wrong key, which is not a corrupt
        // file (`resource.invalid_key`, not `ymodel.invalid_document`).
        let error = check_write_key_matches_digest(BundledKind::Font, &wrong, &digest, "p")
            .expect_err("wrong prefix");
        assert_eq!(error.marker, markers::RESOURCE_INVALID_KEY, "{error}");
    }

    #[test]
    fn the_read_budget_is_the_adr_per_entry_limit() {
        assert_eq!(MAX_RESOURCE_BYTES, 32 * 1024 * 1024);
        check_budget("resources/font/x", MAX_RESOURCE_BYTES).expect("at the limit");
        let error =
            check_budget("resources/font/x", MAX_RESOURCE_BYTES + 1).expect_err("over the limit");
        assert_eq!(error.marker, markers::RESOURCE_BUDGET_ENTRY, "{error}");
    }

    #[test]
    fn rows_round_trip_names_and_sources() {
        let hex = HEX;
        let rows = vec![
            serde_json::json!({
                "key": format!("{hex}.ttf"),
                "kind": "font",
                "name": "arial.ttf",
                "source": "C:/proj/fonts/arial.ttf",
            }),
            serde_json::json!({
                "key": format!("{hex}.png"),
                "kind": "image",
                "name": "logo.png",
                "source": null,
            }),
            // `source` may be absent, which decodes like `null` (D4).
            serde_json::json!({
                "key": format!("{hex}.dxf"),
                "kind": "xref",
                "name": "STRUCT",
            }),
        ];
        let (names, sources) = decode_rows(&rows).expect("decode");
        assert_eq!(names.len(), 3);
        assert_eq!(
            names[&(BundledKind::Font, format!("{hex}.ttf"))],
            "arial.ttf"
        );
        assert_eq!(
            sources[&(BundledKind::Font, format!("{hex}.ttf"))],
            Some("C:/proj/fonts/arial.ttf".to_string())
        );
        // "No path" has one spelling on both sides of a save: the absent key.
        assert!(!sources.contains_key(&(BundledKind::Image, format!("{hex}.png"))));
        assert!(!sources.contains_key(&(BundledKind::Xref, format!("{hex}.dxf"))));
        assert_eq!(sources.len(), 1);
        // An absent table is an empty mapping.
        assert_eq!(decode_rows(&[]).expect("empty").0.len(), 0);
    }

    #[test]
    fn malformed_rows_are_refused() {
        let key = format!("{HEX}.ttf");
        let good = serde_json::json!({
            "key": key,
            "kind": "font",
            "name": "arial.ttf",
            "source": null,
        });
        assert!(decode_rows(std::slice::from_ref(&good)).is_ok());

        let mut bad_rows: Vec<Value> = Vec::new();
        // Unknown field: the writer could not preserve it.
        let mut row = good.clone();
        row["future"] = Value::Bool(true);
        bad_rows.push(row);
        // Unknown kind.
        let mut row = good.clone();
        row["kind"] = Value::from("texture");
        bad_rows.push(row);
        // Non-canonical key.
        let mut row = good.clone();
        row["key"] = Value::from("../arial.ttf");
        bad_rows.push(row);
        // Empty name.
        let mut row = good.clone();
        row["name"] = Value::from("  ");
        bad_rows.push(row);
        // `source` of the wrong type.
        let mut row = good.clone();
        row["source"] = Value::from(7);
        bad_rows.push(row);
        for row in bad_rows {
            assert!(
                decode_rows(std::slice::from_ref(&row)).is_err(),
                "accepted {row}"
            );
        }

        // One name bound to two keys is `resource.name_conflict` (D4).
        let mut other = good.clone();
        other["key"] = Value::from(format!("{}.otf", "0".repeat(32)));
        let error = decode_rows(&[good.clone(), other]).expect_err("name conflict");
        assert_eq!(error.marker, markers::RESOURCE_NAME_CONFLICT, "{error}");

        // The same row twice is a duplicate, not a conflict.
        let error = decode_rows(&[good.clone(), good]).expect_err("duplicate");
        assert_eq!(error.marker, markers::INVALID_DOCUMENT, "{error}");
    }

    #[test]
    fn the_mapping_and_the_payloads_must_describe_the_same_set() {
        let key = format!("{HEX}.ttf");
        let id = (BundledKind::Font, key.clone());
        let payloads = BTreeMap::from([(id.clone(), Arc::from(&b"font"[..]))]);
        let names = BTreeMap::from([(id.clone(), "arial.ttf".to_string())]);
        let sources = BTreeMap::from([(id.clone(), None)]);
        check_mapping(&payloads, &(names.clone(), sources.clone())).expect("consistent");

        let mut orphan_names = names.clone();
        orphan_names.insert(
            (BundledKind::Xref, format!("{HEX}.dwg")),
            "STRUCT".to_string(),
        );
        assert!(check_mapping(&payloads, &(orphan_names, sources.clone())).is_err());
        assert!(check_mapping(&BTreeMap::new(), &(names, sources)).is_err());
    }
}
mod resources_prefix;
pub(crate) use resources_prefix::{
    check_budget, check_mapping, check_read_key_matches_digest, check_write_key_matches_digest,
    conflict, decode_rows, foreign_has_same_content, key_matches_digest, key_mismatch, measure,
    plan, resource_entry, resource_path, PlannedResource, ResourceTables, BINARY_CHUNK,
    MAX_RESOURCE_BYTES, RESOURCES_PREFIX, TABLE,
};
