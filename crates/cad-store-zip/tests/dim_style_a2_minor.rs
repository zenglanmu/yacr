//! The stored-only DIMSTYLE Batch A2 fields tier (`.ymodel` minor 73).
//!
//! A style row with any of the 16 Batch A2 fields (Alternate Units +
//! Tolerances) is stamped 73 and reads back with every value; an ordinary row
//! keeps its lower minor and omits the keys; a minor-72 archive still opens,
//! and a minor-72 archive that carries a new key is refused rather than
//! silently losing it.

mod common;

use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

use cad_db::{
    ChangeScope, DimStyle, DocumentSnapshot, DocumentStore, DrawingDatabase,
    DrawingDatabaseBuilder, Layer, MemorySink, MemorySource, TableKind,
};
use cad_domain::{DatabaseId, DimStyleId, DocumentIdentity, LayerId, UnitContext};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

use common::with_manifest;

const A2_KEYS: [&str; 16] = [
    "display_alternate_units",
    "alt_unit_format",
    "alt_decimals",
    "alt_multiplier",
    "alt_round",
    "alt_post",
    "alt_zero_suppression",
    "tolerance_generate",
    "tolerance_limits",
    "tolerance_decimals",
    "tolerance_upper",
    "tolerance_lower",
    "tolerance_vertical",
    "tolerance_zero_suppression",
    "alt_tolerance_decimals",
    "alt_tolerance_zero_suppression",
];

/// A style row with every one of the 16 Batch A2 fields moved off its default.
fn batch_a2_style() -> DimStyle {
    let mut style = DimStyle::standard_metric(DimStyleId(9));
    style.name = "AltTol".to_string();
    style.display_alternate_units = true;
    style.alt_unit_format = 3;
    style.alt_decimals = 4;
    style.alt_multiplier = 25.4;
    style.alt_round = 0.25;
    style.alt_post = "[]".to_string();
    style.alt_zero_suppression = 12;
    style.tolerance_generate = true;
    style.tolerance_limits = true;
    style.tolerance_decimals = 4;
    style.tolerance_upper = 0.2;
    style.tolerance_lower = 0.1;
    style.tolerance_vertical = 2;
    style.tolerance_zero_suppression = 15;
    style.alt_tolerance_decimals = 4;
    style.alt_tolerance_zero_suppression = 8;
    style
}

fn snapshot(style: Option<DimStyle>) -> DocumentSnapshot {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    if let Some(style) = style {
        builder.insert_dim_style(style).unwrap();
    }
    let db: DrawingDatabase = builder.finish().unwrap();
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        db.revision(),
    )
    .unwrap()
}

fn write_bytes(snapshot: &DocumentSnapshot) -> Vec<u8> {
    let mut sink = MemorySink::new();
    ZipDocumentStore::new()
        .write(snapshot, &ChangeScope::default(), &mut sink)
        .expect("write");
    sink.committed_bytes().expect("committed").to_vec()
}

fn read_bytes(bytes: &[u8]) -> cad_db::LoadedDocument {
    let mut source = MemorySource::new(bytes.to_vec());
    ZipDocumentStore::new().read(&mut source).expect("read")
}

fn minor_of(bytes: &[u8]) -> u64 {
    let mut archive = ZipArchive::new(Cursor::new(bytes.to_vec())).expect("zip");
    let mut file = archive.by_name(MANIFEST_ENTRY).expect("manifest");
    let mut body = Vec::new();
    file.read_to_end(&mut body).expect("manifest body");
    let manifest: Value = serde_json::from_slice(&body).expect("manifest json");
    manifest["format"]["minor"].as_u64().expect("minor")
}

fn with_minor(bytes: &[u8], minor: u64) -> Vec<u8> {
    with_manifest(bytes, |manifest| {
        manifest["format"]["read"] = Value::from(2);
        manifest["format"]["minor"] = Value::from(minor);
    })
}

#[test]
fn every_batch_a2_field_round_trips_at_minor_seventy_three() {
    let bytes = write_bytes(&snapshot(Some(batch_a2_style())));
    assert_eq!(minor_of(&bytes), 73);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_dim_style_a2());
    assert!(!loaded.snapshot.has_dim_style_a1());
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    let style = reopened.dim_style_by_name("AltTol").expect("style");
    assert!(style.display_alternate_units);
    assert_eq!(style.alt_unit_format, 3);
    assert_eq!(style.alt_decimals, 4);
    assert!((style.alt_multiplier - 25.4).abs() < 1e-12);
    assert!((style.alt_round - 0.25).abs() < 1e-12);
    assert_eq!(style.alt_post, "[]");
    assert_eq!(style.alt_zero_suppression, 12);
    assert!(style.tolerance_generate);
    assert!(style.tolerance_limits);
    assert_eq!(style.tolerance_decimals, 4);
    assert!((style.tolerance_upper - 0.2).abs() < 1e-12);
    assert!((style.tolerance_lower - 0.1).abs() < 1e-12);
    assert_eq!(style.tolerance_vertical, 2);
    assert_eq!(style.tolerance_zero_suppression, 15);
    assert_eq!(style.alt_tolerance_decimals, 4);
    assert_eq!(style.alt_tolerance_zero_suppression, 8);
}

#[test]
fn a_single_batch_a2_field_raises_the_tier() {
    let mut style = DimStyle::standard_metric(DimStyleId(9));
    style.name = "Alternate".to_string();
    style.display_alternate_units = true;
    let bytes = write_bytes(&snapshot(Some(style)));
    assert_eq!(minor_of(&bytes), 73);
    assert!(read_bytes(&bytes).snapshot.has_dim_style_a2());
}

#[test]
fn an_ordinary_style_keeps_the_plain_minor_and_omits_the_batch_a2_keys() {
    let bytes = write_bytes(&snapshot(None));
    assert_eq!(minor_of(&bytes), 4);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_dim_style_a2());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::DimStyles)
        .expect("dim style rows");
    for row in rows {
        for key in A2_KEYS {
            assert!(row.get(key).is_none(), "default row carries no {key}");
        }
    }
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    let style = reopened.dim_style_by_name("Standard").expect("Standard");
    assert!(!style.display_alternate_units);
    assert_eq!(style.alt_unit_format, 2);
    assert_eq!(style.alt_decimals, 3);
    assert!((style.alt_multiplier - 0.0394).abs() < 1e-12);
    assert!((style.alt_round - 0.0).abs() < 1e-12);
    assert_eq!(style.alt_post, "");
    assert_eq!(style.alt_zero_suppression, 0);
    assert!(!style.tolerance_generate);
    assert!(!style.tolerance_limits);
    assert_eq!(style.tolerance_decimals, 2);
    assert!((style.tolerance_upper - 0.0).abs() < 1e-12);
    assert!((style.tolerance_lower - 0.0).abs() < 1e-12);
    assert_eq!(style.tolerance_vertical, 1);
    assert_eq!(style.tolerance_zero_suppression, 8);
    assert_eq!(style.alt_tolerance_decimals, 3);
    assert_eq!(style.alt_tolerance_zero_suppression, 0);
}

#[test]
fn a_minor_seventy_two_archive_opens_when_it_carries_no_batch_a2_field() {
    let bytes = with_minor(&write_bytes(&snapshot(None)), 72);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_dim_style_a2());
}

#[test]
fn a_minor_seventy_two_archive_with_a_batch_a2_field_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(Some(batch_a2_style()))), 72);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a lower-minor archive carrying Batch A2 style keys is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}

#[test]
fn a_minor_above_the_ceiling_is_refused() {
    let bytes = with_minor(
        &write_bytes(&snapshot(None)),
        u64::from(cad_domain::ymodel::FORMAT_MINOR) + 1,
    );
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a newer minor is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}
