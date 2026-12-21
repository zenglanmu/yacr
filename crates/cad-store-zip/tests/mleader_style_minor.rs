//! The extended MLEADERSTYLE fields tier (`.ymodel` minor 70).
//!
//! A style row with any of the 22 extended Modify-dialog fields is stamped 70
//! and reads back with every value; an ordinary row keeps the plain minor and
//! omits the keys; a minor-69 archive still opens, and a minor-69 archive that
//! carries a new key is refused rather than silently losing it.

mod common;

use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

use cad_db::{
    ChangeScope, DocumentSnapshot, DocumentStore, DrawingDatabase, DrawingDatabaseBuilder, Layer,
    MLeaderStyle, MemorySink, MemorySource, TableKind,
};
use cad_domain::{
    DatabaseId, DocumentIdentity, LayerId, MLeaderColor, MLeaderStyleId, UnitContext,
};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

use common::with_manifest;

/// A style row with every one of the 22 extended fields moved off its default.
fn extended_style() -> MLeaderStyle {
    let mut style = MLeaderStyle::standard_metric(MLeaderStyleId(9));
    style.name = "Extended".to_string();
    style.leader_color = MLeaderColor {
        index: Some(3),
        true_color: Some(0x112233),
    };
    style.leader_linetype = "DASHED".to_string();
    style.leader_lineweight = "0.50".to_string();
    style.arrowhead_block = "ARROW".to_string();
    style.break_size = 0.25;
    style.max_leader_points = 4;
    style.first_segment_angle = 15.0;
    style.second_segment_angle = 30.0;
    style.enable_landing = false;
    style.annotative = true;
    style.scale_factor = 2.0;
    style.default_text = "NOTE".to_string();
    style.text_color = MLeaderColor {
        index: Some(1),
        true_color: None,
    };
    style.text_always_left = true;
    style.text_frame = true;
    style.right_attachment = 2;
    style.top_attachment = 9;
    style.bottom_attachment = 10;
    style.block_name = "PART".to_string();
    style.block_connection = 1;
    style.block_color = MLeaderColor {
        index: Some(256),
        true_color: None,
    };
    style.block_scale = 0.5;
    style
}

fn snapshot(style: Option<MLeaderStyle>) -> DocumentSnapshot {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    if let Some(style) = style {
        builder.insert_mleader_style(style).unwrap();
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
fn every_extended_field_round_trips_at_minor_seventy() {
    let bytes = write_bytes(&snapshot(Some(extended_style())));
    assert_eq!(minor_of(&bytes), 70);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_mleader_style_extended());
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    let style = reopened.mleader_style_by_name("Extended").expect("style");
    assert_eq!(style.leader_color.index, Some(3));
    assert_eq!(style.leader_color.true_color, Some(0x112233));
    assert_eq!(style.leader_linetype, "DASHED");
    assert_eq!(style.leader_lineweight, "0.50");
    assert_eq!(style.arrowhead_block, "ARROW");
    assert!((style.break_size - 0.25).abs() < 1e-12);
    assert_eq!(style.max_leader_points, 4);
    assert!((style.first_segment_angle - 15.0).abs() < 1e-12);
    assert!((style.second_segment_angle - 30.0).abs() < 1e-12);
    assert!(!style.enable_landing);
    assert!(style.annotative);
    assert!((style.scale_factor - 2.0).abs() < 1e-12);
    assert_eq!(style.default_text, "NOTE");
    assert_eq!(style.text_color.index, Some(1));
    assert!(style.text_always_left);
    assert!(style.text_frame);
    assert_eq!(style.right_attachment, 2);
    assert_eq!(style.top_attachment, 9);
    assert_eq!(style.bottom_attachment, 10);
    assert_eq!(style.block_name, "PART");
    assert_eq!(style.block_connection, 1);
    assert_eq!(style.block_color.index, Some(256));
    assert!((style.block_scale - 0.5).abs() < 1e-12);
}

#[test]
fn a_single_extended_field_raises_the_tier() {
    let mut style = MLeaderStyle::standard_metric(MLeaderStyleId(9));
    style.name = "Annotated".to_string();
    style.annotative = true;
    let bytes = write_bytes(&snapshot(Some(style)));
    assert_eq!(minor_of(&bytes), 70);
    assert!(read_bytes(&bytes).snapshot.has_mleader_style_extended());
}

#[test]
fn an_ordinary_style_keeps_the_plain_minor_and_omits_the_extended_keys() {
    let bytes = write_bytes(&snapshot(None));
    assert_eq!(minor_of(&bytes), 4);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_mleader_style_extended());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::MLeaderStyles)
        .expect("mleader style rows");
    for row in rows {
        for key in [
            "leader_color",
            "leader_linetype",
            "arrowhead_block",
            "enable_landing",
            "annotative",
            "scale_factor",
            "block_scale",
        ] {
            assert!(row.get(key).is_none(), "default row carries no {key}");
        }
    }
    // A pre-70 archive with no extended keys decodes to the pinned defaults.
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    let style = reopened
        .mleader_style_by_name("Standard")
        .expect("Standard");
    assert_eq!(style.leader_linetype, "ByBlock");
    assert_eq!(style.leader_lineweight, "ByBlock");
    assert!(style.enable_landing);
    assert!((style.scale_factor - 1.0).abs() < 1e-12);
    assert_eq!(style.right_attachment, 1);
    assert_eq!(style.top_attachment, 0);
    assert_eq!(style.bottom_attachment, 4);
}

#[test]
fn a_minor_sixty_nine_archive_opens_when_it_carries_no_extended_field() {
    let bytes = with_minor(&write_bytes(&snapshot(None)), 69);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_mleader_style_extended());
}

#[test]
fn a_minor_sixty_nine_archive_with_an_extended_field_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(Some(extended_style()))), 69);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a lower-minor archive carrying extended style keys is refused");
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
