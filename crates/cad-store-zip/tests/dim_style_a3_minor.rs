//! The stored-only DIMSTYLE Batch A3 fields tier (`.ymodel` minor 75).
//!
//! A style row with any of the seven Batch A3 fields (annotative,
//! extension-line linetypes and sub-units) is stamped 75 and reads back with
//! every value; an ordinary row keeps its lower minor and omits the keys; a
//! minor-74 archive still opens, and a minor-74 archive that carries a new key
//! is refused rather than silently losing it.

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

const A3_KEYS: [&str; 7] = [
    "annotative",
    "ext_line1_linetype",
    "ext_line2_linetype",
    "sub_units_factor",
    "sub_unit_suffix",
    "alt_sub_units_factor",
    "alt_sub_unit_suffix",
];

/// A style row with every one of the seven Batch A3 fields moved off its
/// default.
fn batch_a3_style() -> DimStyle {
    let mut style = DimStyle::standard_metric(DimStyleId(9));
    style.name = "AnnoSub".to_string();
    style.annotative = true;
    style.ext_line1_linetype = "DASHED".to_string();
    style.ext_line2_linetype = "CENTER".to_string();
    style.sub_units_factor = 10.0;
    style.sub_unit_suffix = "cm".to_string();
    style.alt_sub_units_factor = 25.4;
    style.alt_sub_unit_suffix = "in".to_string();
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
fn every_batch_a3_field_round_trips_at_minor_seventy_five() {
    let bytes = write_bytes(&snapshot(Some(batch_a3_style())));
    assert_eq!(minor_of(&bytes), 75);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_dim_style_a3());
    assert!(!loaded.snapshot.has_dim_style_a2());
    assert!(!loaded.snapshot.has_dim_style_a1());
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    let style = reopened.dim_style_by_name("AnnoSub").expect("style");
    assert!(style.annotative);
    assert_eq!(style.ext_line1_linetype, "DASHED");
    assert_eq!(style.ext_line2_linetype, "CENTER");
    assert!((style.sub_units_factor - 10.0).abs() < 1e-12);
    assert_eq!(style.sub_unit_suffix, "cm");
    assert!((style.alt_sub_units_factor - 25.4).abs() < 1e-12);
    assert_eq!(style.alt_sub_unit_suffix, "in");
}

#[test]
fn a_single_batch_a3_field_raises_the_tier() {
    let cases: [fn(&mut DimStyle); 7] = [
        |style| style.annotative = true,
        |style| style.ext_line1_linetype = "DASHED".to_string(),
        |style| style.ext_line2_linetype = "CENTER".to_string(),
        |style| style.sub_units_factor = 10.0,
        |style| style.sub_unit_suffix = "cm".to_string(),
        |style| style.alt_sub_units_factor = 25.4,
        |style| style.alt_sub_unit_suffix = "in".to_string(),
    ];
    for apply in cases {
        let mut style = DimStyle::standard_metric(DimStyleId(9));
        style.name = "One".to_string();
        apply(&mut style);
        let bytes = write_bytes(&snapshot(Some(style)));
        assert_eq!(minor_of(&bytes), 75);
        assert!(read_bytes(&bytes).snapshot.has_dim_style_a3());
    }
}

#[test]
fn an_ordinary_style_keeps_the_plain_minor_and_omits_the_batch_a3_keys() {
    let bytes = write_bytes(&snapshot(None));
    assert_eq!(minor_of(&bytes), 4);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_dim_style_a3());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::DimStyles)
        .expect("dim style rows");
    for row in rows {
        for key in A3_KEYS {
            assert!(row.get(key).is_none(), "default row carries no {key}");
        }
    }
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    let style = reopened.dim_style_by_name("Standard").expect("Standard");
    assert!(!style.annotative);
    assert_eq!(style.ext_line1_linetype, "ByBlock");
    assert_eq!(style.ext_line2_linetype, "ByBlock");
    assert!((style.sub_units_factor - 100.0).abs() < 1e-12);
    assert_eq!(style.sub_unit_suffix, "");
    assert!((style.alt_sub_units_factor - 100.0).abs() < 1e-12);
    assert_eq!(style.alt_sub_unit_suffix, "");
}

#[test]
fn an_earlier_tier_does_not_inherit_the_batch_a3_minor() {
    // A Batch A2 row still stamps its own tier (73), not 75.
    let mut style = DimStyle::standard_metric(DimStyleId(9));
    style.name = "AltOnly".to_string();
    style.display_alternate_units = true;
    let bytes = write_bytes(&snapshot(Some(style)));
    assert_eq!(minor_of(&bytes), 73);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_dim_style_a2());
    assert!(!loaded.snapshot.has_dim_style_a3());
}

#[test]
fn a_minor_seventy_four_archive_opens_when_it_carries_no_batch_a3_field() {
    let bytes = with_minor(&write_bytes(&snapshot(None)), 74);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_dim_style_a3());
}

#[test]
fn a_minor_seventy_four_archive_with_a_batch_a3_field_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(Some(batch_a3_style()))), 74);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a lower-minor archive carrying Batch A3 style keys is refused");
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
