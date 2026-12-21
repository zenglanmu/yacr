//! The stored-only DIMSTYLE Batch A1 fields tier (`.ymodel` minor 71).
//!
//! A style row with any of the 12 Batch A1 fields is stamped 71 and reads back
//! with every value; an ordinary row keeps the plain minor and omits the keys;
//! a minor-70 archive still opens, and a minor-70 archive that carries a new
//! key is refused rather than silently losing it.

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

/// A style row with every one of the 12 Batch A1 fields moved off its default.
fn batch_a1_style() -> DimStyle {
    let mut style = DimStyle::standard_metric(DimStyleId(9));
    style.name = "Extended".to_string();
    style.fixed_length_ext = true;
    style.fixed_length_ext_length = 2.5;
    style.radius_jog_angle = 60.0;
    style.text_fill = 2;
    style.text_fill_color = 4;
    style.text_direction = true;
    style.suppress_outside_arrows = true;
    style.text_move = 1;
    style.place_text_manually = true;
    style.angular_unit_format = 2;
    style.angular_decimals = 3;
    style.angular_zero_suppression = 3;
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
fn every_batch_a1_field_round_trips_at_minor_seventy_one() {
    let bytes = write_bytes(&snapshot(Some(batch_a1_style())));
    assert_eq!(minor_of(&bytes), 71);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_dim_style_a1());
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    let style = reopened.dim_style_by_name("Extended").expect("style");
    assert!(style.fixed_length_ext);
    assert!((style.fixed_length_ext_length - 2.5).abs() < 1e-12);
    assert!((style.radius_jog_angle - 60.0).abs() < 1e-12);
    assert_eq!(style.text_fill, 2);
    assert_eq!(style.text_fill_color, 4);
    assert!(style.text_direction);
    assert!(style.suppress_outside_arrows);
    assert_eq!(style.text_move, 1);
    assert!(style.place_text_manually);
    assert_eq!(style.angular_unit_format, 2);
    assert_eq!(style.angular_decimals, 3);
    assert_eq!(style.angular_zero_suppression, 3);
}

#[test]
fn a_single_batch_a1_field_raises_the_tier() {
    let mut style = DimStyle::standard_metric(DimStyleId(9));
    style.name = "Annotated".to_string();
    style.radius_jog_angle = 60.0;
    let bytes = write_bytes(&snapshot(Some(style)));
    assert_eq!(minor_of(&bytes), 71);
    assert!(read_bytes(&bytes).snapshot.has_dim_style_a1());
}

#[test]
fn an_ordinary_style_keeps_the_plain_minor_and_omits_the_batch_a1_keys() {
    let bytes = write_bytes(&snapshot(None));
    assert_eq!(minor_of(&bytes), 4);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_dim_style_a1());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::DimStyles)
        .expect("dim style rows");
    for row in rows {
        for key in [
            "fixed_length_ext",
            "fixed_length_ext_length",
            "radius_jog_angle",
            "text_fill",
            "text_fill_color",
            "text_direction",
            "suppress_outside_arrows",
            "text_move",
            "place_text_manually",
            "angular_unit_format",
            "angular_decimals",
            "angular_zero_suppression",
        ] {
            assert!(row.get(key).is_none(), "default row carries no {key}");
        }
    }
    // A pre-71 archive with no Batch A1 keys decodes to the pinned defaults.
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    let style = reopened.dim_style_by_name("Standard").expect("Standard");
    assert!(!style.fixed_length_ext);
    assert!((style.fixed_length_ext_length - 1.0).abs() < 1e-12);
    assert!((style.radius_jog_angle - 45.0).abs() < 1e-12);
    assert_eq!(style.text_fill, 0);
    assert_eq!(style.text_fill_color, 0);
    assert!(!style.text_direction);
    assert!(!style.suppress_outside_arrows);
    assert_eq!(style.text_move, 0);
    assert!(!style.place_text_manually);
    assert_eq!(style.angular_unit_format, 0);
    assert_eq!(style.angular_decimals, 0);
    assert_eq!(style.angular_zero_suppression, 0);
}

#[test]
fn a_minor_seventy_archive_opens_when_it_carries_no_batch_a1_field() {
    let bytes = with_minor(&write_bytes(&snapshot(None)), 70);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_dim_style_a1());
}

#[test]
fn a_minor_seventy_archive_with_a_batch_a1_field_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(Some(batch_a1_style()))), 70);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a lower-minor archive carrying Batch A1 style keys is refused");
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
