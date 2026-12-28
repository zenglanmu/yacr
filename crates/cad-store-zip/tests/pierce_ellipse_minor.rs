//! The 2D pierce-on-ellipse tier (`.ymodel` minor 97): a `pierce` row in
//! `tables/constraints.json` whose curve is an ELLIPSE uses the ellipse arc
//! segment, is stamped 97 and round-trips, a `pierce` row on a LINE/CIRCLE
//! stays 89, a `tangent` row with a stored side stays 90, a `fix` row stays
//! 88, a `midpoint`/`symmetric` row stays 87, a `tangent` row stays 86, an
//! ordinary constraint row keeps minor 33, an ordinary document keeps minor 4,
//! and a lower-minor archive (91..96 included) carrying a pierce-on-ellipse
//! row is refused with `unsupported_minor` instead of silently re-solving the
//! old supporting-ellipse semantics or dropping the relation.

mod common;

use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

use cad_db::{
    ChangeScope, DbEntity, DbObject, DocumentSnapshot, DocumentStore, DrawingDatabase,
    DrawingDatabaseBuilder, Layer, MemorySink, MemorySource, TableKind,
};
use cad_domain::{
    DatabaseId, DocumentIdentity, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry,
    SpaceId, UnitContext,
};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

use common::with_manifest;

fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn entity(id: u128, type_key: &str, geometry: SemanticGeometry) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: type_key.into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry,
        draw_order: id as i64,
    }
}

/// A document with a POINT (7), an ELLIPSE (8), a LINE (9), a CIRCLE (10)
/// and a second POINT (11), so the tier predicates can tell a pierce row on
/// an ellipse from one on a line/circle.
fn database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    builder
        .insert_entity(entity(
            7,
            "AcDbPoint",
            SemanticGeometry::Point(p3(14.0, 0.0, 0.0)),
        ))
        .expect("point 7");
    builder
        .insert_entity(entity(
            8,
            "AcDbEllipse",
            SemanticGeometry::Ellipse {
                center: p3(0.0, 0.0, 0.0),
                normal: p3(0.0, 0.0, 1.0),
                major_axis: p3(10.0, 0.0, 0.0),
                ratio: 0.5,
                start: 0.0,
                sweep: std::f64::consts::TAU,
            },
        ))
        .expect("ellipse 8");
    builder
        .insert_entity(entity(
            9,
            "AcDbLine",
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(10.0, 0.0, 0.0),
            },
        ))
        .expect("line 9");
    builder
        .insert_entity(entity(
            10,
            "AcDbCircle",
            SemanticGeometry::Circle {
                center: p3(0.0, 0.0, 0.0),
                normal: p3(0.0, 0.0, 1.0),
                radius: 5.0,
            },
        ))
        .expect("circle 10");
    builder
        .insert_entity(entity(
            11,
            "AcDbPoint",
            SemanticGeometry::Point(p3(0.0, 8.0, 0.0)),
        ))
        .expect("point 11");
    builder.finish().expect("database")
}

fn snapshot(rows: Option<Vec<Value>>) -> DocumentSnapshot {
    let db = database();
    let mut document = db
        .snapshot(
            UnitContext::drawing_units(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            db.revision(),
        )
        .expect("snapshot");
    if let Some(rows) = rows {
        document.tables.set(TableKind::Constraints, rows);
    }
    document
}

fn pierce_ellipse_row() -> Value {
    serde_json::json!({ "kind": "pierce", "entities": [7, 8] })
}

fn pierce_line_row() -> Value {
    serde_json::json!({ "kind": "pierce", "entities": [7, 9] })
}

fn pierce_circle_row() -> Value {
    serde_json::json!({ "kind": "pierce", "entities": [7, 10] })
}

fn tangent_side_row() -> Value {
    serde_json::json!({ "kind": "tangent", "entities": [9, 10], "value": 1.0 })
}

fn fix_row() -> Value {
    serde_json::json!({
        "kind": "fix",
        "entities": [9],
        "fixed": [0.0, 0.0, 10.0, 0.0]
    })
}

fn midpoint_row() -> Value {
    serde_json::json!({ "kind": "midpoint", "entities": [7, 9] })
}

fn symmetric_row() -> Value {
    serde_json::json!({ "kind": "symmetric", "entities": [7, 11, 9] })
}

fn tangent_row() -> Value {
    serde_json::json!({ "kind": "tangent", "entities": [9, 10] })
}

fn ordinary_rows() -> Vec<Value> {
    vec![
        serde_json::json!({ "kind": "horizontal", "entities": [9] }),
        serde_json::json!({ "kind": "length", "entities": [9], "value": 12.5 }),
    ]
}

fn write_bytes(snapshot: &DocumentSnapshot) -> Vec<u8> {
    let mut sink = MemorySink::new();
    ZipDocumentStore::new()
        .write(snapshot, &ChangeScope::default(), &mut sink)
        .expect("write archive");
    sink.committed_bytes().expect("bytes").to_vec()
}

fn manifest(bytes: &[u8]) -> Value {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).expect("zip");
    let mut entry = archive.by_name(MANIFEST_ENTRY).expect("manifest");
    let mut text = String::new();
    entry.read_to_string(&mut text).expect("manifest text");
    serde_json::from_str(&text).expect("manifest json")
}

fn with_minor(bytes: &[u8], minor: u64) -> Vec<u8> {
    with_manifest(bytes, |manifest| {
        manifest["format"]["read"] = Value::from(2);
        manifest["format"]["minor"] = Value::from(minor);
    })
}

#[test]
fn pierce_ellipse_rows_are_minor_ninety_seven_and_round_trip() {
    assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 100);
    let bytes = write_bytes(&snapshot(Some(vec![
        pierce_ellipse_row(),
        pierce_line_row(),
        serde_json::json!({ "kind": "horizontal", "entities": [9] }),
    ])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 97);

    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_pierce_constraint());
    assert!(loaded.snapshot.has_pierce_ellipse_constraint());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Constraints)
        .expect("constraint rows");
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["kind"], "pierce");
    assert_eq!(rows[0]["entities"], serde_json::json!([7, 8]));
    assert!(rows[0].get("value").is_none());
    assert!(rows[0].get("fixed").is_none());
    assert_eq!(rows[1]["kind"], "pierce");
    assert_eq!(rows[1]["entities"], serde_json::json!([7, 9]));
    assert_eq!(rows[2]["kind"], "horizontal");

    // Writing the read-back snapshot again keeps the 97 tier.
    let rewritten = write_bytes(&loaded.snapshot);
    assert_eq!(manifest(&rewritten)["format"]["minor"], 97);
}

#[test]
fn a_pierce_row_on_a_line_or_circle_stays_minor_eighty_nine() {
    for row in [pierce_line_row(), pierce_circle_row()] {
        let bytes = write_bytes(&snapshot(Some(vec![row])));
        assert_eq!(manifest(&bytes)["format"]["minor"], 89);
        let mut source = MemorySource::new(bytes);
        let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
        assert!(loaded.snapshot.has_pierce_constraint());
        assert!(
            !loaded.snapshot.has_pierce_ellipse_constraint(),
            "a LINE/CIRCLE pierce row is not the minor-97 tier"
        );
    }
}

#[test]
fn a_tangent_side_row_still_takes_minor_ninety() {
    let bytes = write_bytes(&snapshot(Some(vec![tangent_side_row()])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 90);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_tangent_side());
    assert!(!loaded.snapshot.has_pierce_ellipse_constraint());
}

#[test]
fn a_fix_row_still_takes_minor_eighty_eight() {
    let bytes = write_bytes(&snapshot(Some(vec![fix_row()])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 88);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_fix_constraint());
    assert!(!loaded.snapshot.has_pierce_ellipse_constraint());
}

#[test]
fn midpoint_and_symmetric_rows_still_take_minor_eighty_seven() {
    let bytes = write_bytes(&snapshot(Some(vec![midpoint_row(), symmetric_row()])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 87);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_midpoint_constraint());
    assert!(loaded.snapshot.has_symmetric_constraint());
    assert!(!loaded.snapshot.has_pierce_ellipse_constraint());
}

#[test]
fn a_tangent_row_still_takes_minor_eighty_six() {
    let bytes = write_bytes(&snapshot(Some(vec![tangent_row()])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 86);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_tangent_constraint());
    assert!(!loaded.snapshot.has_pierce_ellipse_constraint());
}

#[test]
fn an_ordinary_constraint_table_keeps_minor_thirty_three() {
    let bytes = write_bytes(&snapshot(Some(ordinary_rows())));
    assert_eq!(manifest(&bytes)["format"]["minor"], 33);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_pierce_ellipse_constraint());
}

#[test]
fn an_ordinary_document_keeps_minor_four() {
    let bytes = write_bytes(&snapshot(None));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_pierce_ellipse_constraint());
}

#[test]
fn lower_minor_archives_with_a_pierce_ellipse_row_are_refused() {
    let bytes = write_bytes(&snapshot(Some(vec![pierce_ellipse_row()])));
    for minor in [96u64, 95, 94, 93, 92, 91, 90, 89] {
        let mut source = MemorySource::new(with_minor(&bytes, minor));
        let error = ZipDocumentStore::new()
            .read(&mut source)
            .expect_err("a lower-minor archive carrying a pierce-on-ellipse row is refused");
        assert_eq!(
            error.marker,
            cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
            "{error}"
        );
    }
}

#[test]
fn a_minor_ninety_archive_without_a_pierce_ellipse_row_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot(Some(vec![pierce_line_row()]))), 90);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_pierce_constraint());
    assert!(!loaded.snapshot.has_pierce_ellipse_constraint());
}
