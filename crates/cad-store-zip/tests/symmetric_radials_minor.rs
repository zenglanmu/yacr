//! The 2D symmetric-over-CIRCLE/ARC tier (`.ymodel` minor 93): a `symmetric`
//! row in `tables/constraints.json` naming a CIRCLE or ARC element is stamped
//! 93 and round-trips, the three-LINE form stays 92, the two-POINT form stays
//! 87, a `pierce` row on an ELLIPSE stays 91, a `tangent` side stays 90, a
//! `pierce` row stays 89, a `fix` row stays 88, a `tangent` row stays 86, an
//! ordinary constraint row keeps minor 33, an ordinary document keeps minor
//! 4, and a lower-minor archive carrying a symmetric-over-CIRCLE/ARC row is
//! refused with `unsupported_minor` instead of silently accepting or dropping
//! the relation.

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

fn circle_geometry(center: Point3, radius: f64) -> SemanticGeometry {
    SemanticGeometry::Circle {
        center,
        normal: p3(0.0, 0.0, 1.0),
        radius,
    }
}

fn arc_geometry(center: Point3, radius: f64) -> SemanticGeometry {
    SemanticGeometry::Arc {
        center,
        normal: p3(0.0, 0.0, 1.0),
        radius,
        start: 0.0,
        sweep: std::f64::consts::FRAC_PI_2,
    }
}

/// A document with two POINTs (7, 8), three LINEs (9, 10, 11), two CIRCLEs
/// (12, 15), two ARCs (14, 16) and an ELLIPSE (13), so the tier predicates can
/// tell the circle/arc symmetric form from the three-LINE form, the two-POINT
/// form and the pierce tiers.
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
            "AcDbPoint",
            SemanticGeometry::Point(p3(0.0, 8.0, 0.0)),
        ))
        .expect("point 8");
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
            "AcDbLine",
            SemanticGeometry::Line {
                start: p3(2.0, 4.0, 0.0),
                end: p3(2.0, 8.0, 0.0),
            },
        ))
        .expect("line 10");
    builder
        .insert_entity(entity(
            11,
            "AcDbLine",
            SemanticGeometry::Line {
                start: p3(5.0, 0.0, 0.0),
                end: p3(5.0, 10.0, 0.0),
            },
        ))
        .expect("line 11");
    builder
        .insert_entity(entity(
            12,
            "AcDbCircle",
            circle_geometry(p3(2.0, 3.0, 0.0), 2.0),
        ))
        .expect("circle 12");
    builder
        .insert_entity(entity(
            13,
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
        .expect("ellipse 13");
    builder
        .insert_entity(entity(14, "AcDbArc", arc_geometry(p3(12.0, 6.0, 0.0), 4.0)))
        .expect("arc 14");
    builder
        .insert_entity(entity(
            15,
            "AcDbCircle",
            circle_geometry(p3(20.0, 0.0, 0.0), 1.0),
        ))
        .expect("circle 15");
    builder
        .insert_entity(entity(16, "AcDbArc", arc_geometry(p3(30.0, 0.0, 0.0), 1.0)))
        .expect("arc 16");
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

fn symmetric_circle_arc_row() -> Value {
    serde_json::json!({ "kind": "symmetric", "entities": [12, 14, 11] })
}

fn symmetric_circle_circle_row() -> Value {
    serde_json::json!({ "kind": "symmetric", "entities": [12, 15, 11] })
}

fn symmetric_arc_arc_row() -> Value {
    serde_json::json!({ "kind": "symmetric", "entities": [14, 16, 11] })
}

fn symmetric_lines_row() -> Value {
    serde_json::json!({ "kind": "symmetric", "entities": [9, 10, 11] })
}

fn symmetric_points_row() -> Value {
    serde_json::json!({ "kind": "symmetric", "entities": [7, 8, 9] })
}

fn pierce_ellipse_row() -> Value {
    serde_json::json!({ "kind": "pierce", "entities": [7, 13] })
}

fn tangent_side_row() -> Value {
    serde_json::json!({ "kind": "tangent", "entities": [9, 12], "value": 1.0 })
}

fn pierce_row() -> Value {
    serde_json::json!({ "kind": "pierce", "entities": [7, 9] })
}

fn fix_row() -> Value {
    serde_json::json!({
        "kind": "fix",
        "entities": [9],
        "fixed": [0.0, 0.0, 10.0, 0.0]
    })
}

fn tangent_row() -> Value {
    serde_json::json!({ "kind": "tangent", "entities": [9, 12] })
}

fn ordinary_rows() -> Vec<Value> {
    vec![
        serde_json::json!({ "kind": "horizontal", "entities": [9] }),
        serde_json::json!({ "kind": "length", "entities": [10], "value": 12.5 }),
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
fn symmetric_radials_rows_are_minor_ninety_three_and_round_trip() {
    assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 95);
    let bytes = write_bytes(&snapshot(Some(vec![
        symmetric_circle_arc_row(),
        symmetric_lines_row(),
        symmetric_points_row(),
        serde_json::json!({ "kind": "horizontal", "entities": [9] }),
    ])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 93);

    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_symmetric_radials_constraint());
    assert!(loaded.snapshot.has_symmetric_lines_constraint());
    assert!(loaded.snapshot.has_symmetric_constraint());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Constraints)
        .expect("constraint rows");
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0]["kind"], "symmetric");
    assert_eq!(rows[0]["entities"], serde_json::json!([12, 14, 11]));
    assert!(rows[0].get("value").is_none());
    assert_eq!(rows[1]["kind"], "symmetric");
    assert_eq!(rows[1]["entities"], serde_json::json!([9, 10, 11]));
    assert_eq!(rows[2]["kind"], "symmetric");
    assert_eq!(rows[2]["entities"], serde_json::json!([7, 8, 9]));
    assert_eq!(rows[3]["kind"], "horizontal");

    // Writing the read-back snapshot again keeps the 93 tier.
    let rewritten = write_bytes(&loaded.snapshot);
    assert_eq!(manifest(&rewritten)["format"]["minor"], 93);
}

#[test]
fn both_circle_and_arc_classes_trigger_minor_ninety_three() {
    for row in [
        symmetric_circle_circle_row(),
        symmetric_circle_arc_row(),
        symmetric_arc_arc_row(),
    ] {
        let bytes = write_bytes(&snapshot(Some(vec![row])));
        assert_eq!(manifest(&bytes)["format"]["minor"], 93);
        let mut source = MemorySource::new(bytes);
        let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
        assert!(
            loaded.snapshot.has_symmetric_radials_constraint(),
            "a CIRCLE/ARC entity in a symmetric row is the minor-93 tier"
        );
        assert!(!loaded.snapshot.has_symmetric_lines_constraint());
    }
}

#[test]
fn the_three_line_symmetric_form_stays_minor_ninety_two() {
    let bytes = write_bytes(&snapshot(Some(vec![symmetric_lines_row()])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 92);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_symmetric_lines_constraint());
    assert!(!loaded.snapshot.has_symmetric_radials_constraint());
}

#[test]
fn the_two_point_symmetric_form_stays_minor_eighty_seven() {
    let bytes = write_bytes(&snapshot(Some(vec![symmetric_points_row()])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 87);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_symmetric_constraint());
    assert!(!loaded.snapshot.has_symmetric_radials_constraint());
}

#[test]
fn a_pierce_ellipse_row_still_takes_minor_ninety_one() {
    let bytes = write_bytes(&snapshot(Some(vec![pierce_ellipse_row()])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 91);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_pierce_ellipse_constraint());
    assert!(!loaded.snapshot.has_symmetric_radials_constraint());
}

#[test]
fn a_tangent_side_row_still_takes_minor_ninety() {
    let bytes = write_bytes(&snapshot(Some(vec![tangent_side_row()])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 90);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_tangent_side());
    assert!(!loaded.snapshot.has_symmetric_radials_constraint());
}

#[test]
fn a_pierce_row_still_takes_minor_eighty_nine() {
    let bytes = write_bytes(&snapshot(Some(vec![pierce_row()])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 89);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_pierce_constraint());
    assert!(!loaded.snapshot.has_symmetric_radials_constraint());
}

#[test]
fn a_fix_row_still_takes_minor_eighty_eight() {
    let bytes = write_bytes(&snapshot(Some(vec![fix_row()])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 88);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_fix_constraint());
    assert!(!loaded.snapshot.has_symmetric_radials_constraint());
}

#[test]
fn a_tangent_row_still_takes_minor_eighty_six() {
    let bytes = write_bytes(&snapshot(Some(vec![tangent_row()])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 86);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_tangent_constraint());
    assert!(!loaded.snapshot.has_symmetric_radials_constraint());
}

#[test]
fn an_ordinary_constraint_table_keeps_minor_thirty_three() {
    let bytes = write_bytes(&snapshot(Some(ordinary_rows())));
    assert_eq!(manifest(&bytes)["format"]["minor"], 33);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_symmetric_radials_constraint());
}

#[test]
fn an_ordinary_document_keeps_minor_four() {
    let bytes = write_bytes(&snapshot(None));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_symmetric_radials_constraint());
}

#[test]
fn lower_minor_archives_with_symmetric_radials_are_refused() {
    let bytes = write_bytes(&snapshot(Some(vec![symmetric_circle_arc_row()])));
    for minor in [92u64, 91, 87] {
        let mut source = MemorySource::new(with_minor(&bytes, minor));
        let error = ZipDocumentStore::new().read(&mut source).expect_err(
            "a lower-minor archive carrying a symmetric-over-CIRCLE/ARC row is refused",
        );
        assert_eq!(
            error.marker,
            cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
            "{error}"
        );
    }
}

#[test]
fn a_minor_ninety_two_archive_without_symmetric_radials_still_opens() {
    let bytes = with_minor(
        &write_bytes(&snapshot(Some(vec![symmetric_lines_row()]))),
        92,
    );
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_symmetric_lines_constraint());
    assert!(!loaded.snapshot.has_symmetric_radials_constraint());
}
