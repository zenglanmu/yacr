//! The 2D pierce-on-ELLIPSE-arc tier (`.ymodel` minor 97): a `pierce` row in
//! `tables/constraints.json` naming an ELLIPSE element uses the ellipse arc
//! segment (stored `start`/`sweep` clamped), is stamped 97 and round-trips. A
//! full ellipse row is stamped 97 as well (the ellipse tier itself changed
//! semantics), a `pierce` row on an ARC takes 96, one on a LINE/CIRCLE stays
//! 89, the lower constraint tiers keep their own minors, an ordinary
//! constraint row keeps minor 33, an ordinary document keeps minor 4, and a
//! lower-minor archive (91..96 included) carrying a pierce-on-ellipse row is
//! refused with `unsupported_minor` instead of silently re-solving the old
//! supporting-ellipse semantics or dropping the relation.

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

fn ellipse_geometry(start: f64, sweep: f64) -> SemanticGeometry {
    SemanticGeometry::Ellipse {
        center: p3(0.0, 0.0, 0.0),
        normal: p3(0.0, 0.0, 1.0),
        major_axis: p3(5.0, 0.0, 0.0),
        ratio: 0.6,
        start,
        sweep,
    }
}

/// A document with POINTs (7, 12), ELLIPSEs (8 partial quarter, 18 full),
/// LINEs (9, 13, 14), CIRCLEs (10, 15), ARCs (11, 16), so the tier predicates
/// can tell pierce-on-ELLIPSE from pierce-on-ARC/LINE/CIRCLE and from the
/// lower tiers.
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
            SemanticGeometry::Point(p3(2.0, 3.0, 0.0)),
        ))
        .expect("point 7");
    builder
        .insert_entity(entity(
            8,
            "AcDbEllipse",
            ellipse_geometry(0.0, std::f64::consts::FRAC_PI_2),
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
            "AcDbArc",
            SemanticGeometry::Arc {
                center: p3(12.0, 6.0, 0.0),
                normal: p3(0.0, 0.0, 1.0),
                radius: 4.0,
                start: 0.0,
                sweep: std::f64::consts::FRAC_PI_2,
            },
        ))
        .expect("arc 11");
    builder
        .insert_entity(entity(
            12,
            "AcDbPoint",
            SemanticGeometry::Point(p3(2.0, 8.0, 0.0)),
        ))
        .expect("point 12");
    builder
        .insert_entity(entity(
            13,
            "AcDbLine",
            SemanticGeometry::Line {
                start: p3(2.0, 4.0, 0.0),
                end: p3(2.0, 8.0, 0.0),
            },
        ))
        .expect("line 13");
    builder
        .insert_entity(entity(
            14,
            "AcDbLine",
            SemanticGeometry::Line {
                start: p3(5.0, 0.0, 0.0),
                end: p3(5.0, 10.0, 0.0),
            },
        ))
        .expect("line 14");
    builder
        .insert_entity(entity(
            15,
            "AcDbCircle",
            SemanticGeometry::Circle {
                center: p3(20.0, 0.0, 0.0),
                normal: p3(0.0, 0.0, 1.0),
                radius: 3.0,
            },
        ))
        .expect("circle 15");
    builder
        .insert_entity(entity(
            16,
            "AcDbArc",
            SemanticGeometry::Arc {
                center: p3(30.0, 6.0, 0.0),
                normal: p3(0.0, 0.0, 1.0),
                radius: 4.0,
                start: 0.0,
                sweep: std::f64::consts::FRAC_PI_2,
            },
        ))
        .expect("arc 16");
    builder
        .insert_entity(entity(
            18,
            "AcDbEllipse",
            ellipse_geometry(0.0, std::f64::consts::TAU),
        ))
        .expect("ellipse 18");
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

fn pierce_ellipse_first_row() -> Value {
    serde_json::json!({ "kind": "pierce", "entities": [8, 7] })
}

fn pierce_full_ellipse_row() -> Value {
    serde_json::json!({ "kind": "pierce", "entities": [7, 18] })
}

fn pierce_arc_row() -> Value {
    serde_json::json!({ "kind": "pierce", "entities": [7, 11] })
}

fn pierce_line_row() -> Value {
    serde_json::json!({ "kind": "pierce", "entities": [7, 9] })
}

fn pierce_circle_row() -> Value {
    serde_json::json!({ "kind": "pierce", "entities": [7, 10] })
}

fn midpoint_arc_row() -> Value {
    serde_json::json!({ "kind": "midpoint", "entities": [7, 11] })
}

fn tangent_ellipse_row() -> Value {
    serde_json::json!({ "kind": "tangent", "entities": [9, 8] })
}

fn tangent_side_row() -> Value {
    serde_json::json!({ "kind": "tangent", "entities": [9, 10], "value": 1.0 })
}

fn symmetric_radials_row() -> Value {
    serde_json::json!({ "kind": "symmetric", "entities": [10, 16, 14] })
}

fn symmetric_lines_row() -> Value {
    serde_json::json!({ "kind": "symmetric", "entities": [9, 13, 14] })
}

fn symmetric_points_row() -> Value {
    serde_json::json!({ "kind": "symmetric", "entities": [7, 12, 14] })
}

fn fix_row() -> Value {
    serde_json::json!({
        "kind": "fix",
        "entities": [9],
        "fixed": [0.0, 0.0, 10.0, 0.0]
    })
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
    assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 113);
    let bytes = write_bytes(&snapshot(Some(vec![
        pierce_ellipse_row(),
        pierce_arc_row(),
        pierce_line_row(),
        serde_json::json!({ "kind": "horizontal", "entities": [9] }),
    ])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 97);

    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_pierce_constraint());
    assert!(loaded.snapshot.has_pierce_ellipse_constraint());
    assert!(loaded.snapshot.has_pierce_arc_constraint());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Constraints)
        .expect("constraint rows");
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0]["kind"], "pierce");
    assert_eq!(rows[0]["entities"], serde_json::json!([7, 8]));
    assert!(rows[0].get("value").is_none());
    assert!(rows[0].get("fixed").is_none());
    assert_eq!(rows[1]["kind"], "pierce");
    assert_eq!(rows[1]["entities"], serde_json::json!([7, 11]));
    assert_eq!(rows[2]["kind"], "pierce");
    assert_eq!(rows[2]["entities"], serde_json::json!([7, 9]));
    assert_eq!(rows[3]["kind"], "horizontal");

    // Writing the read-back snapshot again keeps the 97 tier.
    let rewritten = write_bytes(&loaded.snapshot);
    assert_eq!(manifest(&rewritten)["format"]["minor"], 97);
}

#[test]
fn ellipse_in_either_pierce_slot_triggers_minor_ninety_seven() {
    for row in [pierce_ellipse_row(), pierce_ellipse_first_row()] {
        let bytes = write_bytes(&snapshot(Some(vec![row])));
        assert_eq!(manifest(&bytes)["format"]["minor"], 97);
        let mut source = MemorySource::new(bytes);
        let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
        assert!(
            loaded.snapshot.has_pierce_ellipse_constraint(),
            "an ELLIPSE entity in either slot of a pierce row is the minor-97 tier"
        );
    }
}

#[test]
fn a_full_ellipse_pierce_row_also_takes_minor_ninety_seven() {
    let bytes = write_bytes(&snapshot(Some(vec![pierce_full_ellipse_row()])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 97);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_pierce_ellipse_constraint());
}

#[test]
fn lower_tiers_keep_their_own_minors() {
    for (row, minor, predicate) in [
        (pierce_arc_row(), 96, "pierce_arc"),
        (midpoint_arc_row(), 95, "midpoint_arc"),
        (tangent_ellipse_row(), 94, "tangent_ellipse"),
        (symmetric_radials_row(), 93, "symmetric_radials"),
        (symmetric_lines_row(), 92, "symmetric_lines"),
        (tangent_side_row(), 90, "tangent_side"),
        (pierce_line_row(), 89, "pierce_line"),
        (pierce_circle_row(), 89, "pierce_circle"),
        (fix_row(), 88, "fix"),
        (symmetric_points_row(), 87, "symmetric"),
        (tangent_row(), 86, "tangent"),
    ] {
        let bytes = write_bytes(&snapshot(Some(vec![row])));
        assert_eq!(
            manifest(&bytes)["format"]["minor"].as_u64(),
            Some(minor),
            "{predicate} keeps minor {minor}"
        );
        let mut source = MemorySource::new(bytes);
        let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
        assert!(
            !loaded.snapshot.has_pierce_ellipse_constraint(),
            "{predicate} is not the pierce-on-ELLIPSE tier"
        );
        match predicate {
            "pierce_arc" => assert!(loaded.snapshot.has_pierce_arc_constraint()),
            "midpoint_arc" => assert!(loaded.snapshot.has_midpoint_arc_constraint()),
            "tangent_ellipse" => assert!(loaded.snapshot.has_tangent_ellipse_constraint()),
            "symmetric_radials" => assert!(loaded.snapshot.has_symmetric_radials_constraint()),
            "symmetric_lines" => assert!(loaded.snapshot.has_symmetric_lines_constraint()),
            "tangent_side" => assert!(loaded.snapshot.has_tangent_side()),
            "pierce_line" | "pierce_circle" => {
                assert!(loaded.snapshot.has_pierce_constraint())
            }
            "fix" => assert!(loaded.snapshot.has_fix_constraint()),
            "symmetric" => assert!(loaded.snapshot.has_symmetric_constraint()),
            "tangent" => assert!(loaded.snapshot.has_tangent_constraint()),
            other => panic!("unknown predicate {other}"),
        }
    }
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
fn a_minor_ninety_six_archive_without_a_pierce_ellipse_row_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot(Some(vec![pierce_arc_row()]))), 96);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_pierce_arc_constraint());
    assert!(!loaded.snapshot.has_pierce_ellipse_constraint());
}

#[test]
fn a_minor_eighty_nine_archive_with_pierce_on_line_or_circle_still_opens() {
    for row in [pierce_line_row(), pierce_circle_row()] {
        let bytes = with_minor(&write_bytes(&snapshot(Some(vec![row]))), 89);
        let mut source = MemorySource::new(bytes);
        let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
        assert!(loaded.snapshot.has_pierce_constraint());
        assert!(!loaded.snapshot.has_pierce_ellipse_constraint());
    }
}
