//! `XLINE` / `RAY` construct-line records beside the finite display row.
//!
//! The entity row stays a finite [`SemanticGeometry::Line`] (display/pick/
//! measure), while the retained record stores the true base point, unit
//! direction and ray flag. These tests pin the builder validation, the snapshot
//! round-trip (`construct` on `cad:Element`), the strict decode refusals, the
//! generic transform sync and delete/restore behaviour.

use super::*;

fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn xline_entity(id: u128, type_key: &str, start: Point3, end: Point3) -> DbEntity {
    let mut entity = line_entity(id, start, end);
    entity.object.type_key = type_key.into();
    entity
}

fn construct(base: Point3, direction: Point3, ray: bool) -> ConstructLine {
    ConstructLine::from_base_direction(base, direction, ray).expect("valid construct record")
}

fn db_with_construct(type_key: &str, record: ConstructLine) -> DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(xline_entity(
        1,
        type_key,
        point(-10.0, 0.0),
        point(10.0, 0.0),
    ))
    .unwrap();
    b.set_entity_construct_line(EntityId(1), record).unwrap();
    b.finish().unwrap()
}

#[test]
pub(crate) fn a_construct_record_round_trips_through_the_snapshot_payload() {
    let record = construct(
        Point3 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        },
        Point3 {
            x: 0.0,
            y: 3.0,
            z: 4.0,
        },
        true,
    );
    let db = db_with_construct("AcDbRay", record.clone());
    assert_eq!(
        db.entity_construct_line(EntityId(1)),
        Some(&record),
        "the builder setter stores the record beside the finite row"
    );
    // The display geometry is still the finite Line; the record is beside it.
    assert!(matches!(
        &db.entity(EntityId(1)).unwrap().geometry,
        SemanticGeometry::Line { .. }
    ));
    let snapshot = db
        .snapshot(
            UnitContext::drawing_units(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            db.revision(),
        )
        .expect("snapshot");
    assert!(snapshot.has_construct_line());
    let payload = &snapshot.shards[0].elements[0].payload;
    assert_eq!(payload["construct"]["ray"], serde_json::json!(true));
    assert_eq!(
        payload["construct"]["direction"],
        serde_json::json!({"x": 0.0, "y": 0.6, "z": 0.8})
    );
    let loaded = DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    let loaded_record = loaded
        .entity_construct_line(EntityId(1))
        .expect("record restored");
    assert!(loaded_record.ray);
    assert_eq!(loaded_record.base, record.base);
    for (actual, expected) in [
        (loaded_record.direction.x, record.direction.x),
        (loaded_record.direction.y, record.direction.y),
        (loaded_record.direction.z, record.direction.z),
    ] {
        assert!((actual - expected).abs() < 1e-15, "{actual} != {expected}");
    }
    assert!(matches!(
        &loaded.entity(EntityId(1)).unwrap().geometry,
        SemanticGeometry::Line { .. }
    ));
}

#[test]
pub(crate) fn an_ordinary_document_has_no_construct_tier() {
    let db = writable_db();
    let snapshot = db
        .snapshot(
            UnitContext::drawing_units(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            db.revision(),
        )
        .expect("snapshot");
    assert!(!snapshot.has_construct_line());
}

#[test]
pub(crate) fn the_builder_refuses_a_record_whose_ray_flag_does_not_match_the_type_key() {
    for (type_key, ray) in [("AcDbXline", true), ("AcDbRay", false), ("AcDbLine", false)] {
        let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
        b.insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
        b.insert_entity(xline_entity(1, type_key, point(-1.0, 0.0), point(1.0, 0.0)))
            .unwrap();
        let error = b
            .set_entity_construct_line(
                EntityId(1),
                construct(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0), ray),
            )
            .expect_err("a mismatched record must be refused");
        assert!(
            error
                .to_string()
                .contains("construct_line.type_key_mismatch"),
            "{error}"
        );
    }
    // Degenerate and non-finite records are refused by the record itself.
    for (base, direction, expected) in [
        (
            Point3 {
                x: f64::NAN,
                y: 0.0,
                z: 0.0,
            },
            point(1.0, 0.0),
            "construct_line.invalid_base",
        ),
        (
            point(0.0, 0.0),
            point(0.0, 0.0),
            "construct_line.degenerate_direction",
        ),
        (
            point(0.0, 0.0),
            Point3 {
                x: f64::INFINITY,
                y: 0.0,
                z: 0.0,
            },
            "construct_line.degenerate_direction",
        ),
    ] {
        let error =
            ConstructLine::from_base_direction(base, direction, false).expect_err("must refuse");
        assert!(error.to_string().contains(expected), "{error}");
    }
}

#[test]
pub(crate) fn a_corrupt_construct_payload_is_refused_strictly() {
    let record = construct(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0), false);
    let db = db_with_construct("AcDbXline", record);
    let snapshot = db
        .snapshot(
            UnitContext::drawing_units(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            db.revision(),
        )
        .expect("snapshot");
    let base_payload = snapshot.shards[0].elements[0].payload.clone();

    let cases = [
        serde_json::json!({"type_key": "no", "ray": true, "value": null}),
        serde_json::json!({"type_key": "null", "ray": false, "value": null}),
        serde_json::json!({"type_key": "nan", "ray": false, "value": null}),
        serde_json::json!({"type_key": "zero", "ray": false, "value": null}),
    ];
    for case in cases {
        let mut payload = base_payload.clone();
        match case["type_key"].as_str().unwrap() {
            "no" => {
                payload["construct"]["ray"] = serde_json::json!(true);
            }
            "null" => payload["construct"] = serde_json::Value::Null,
            "nan" => {
                payload["construct"]["base"]["x"] = serde_json::json!({"$f64": "nan"});
            }
            "zero" => {
                payload["construct"]["direction"] =
                    serde_json::json!({"x": 0.0, "y": 0.0, "z": 0.0});
            }
            other => panic!("unknown case {other}"),
        }
        let mut bad = snapshot.clone();
        bad.shards[0].elements[0].payload = payload;
        let error = DrawingDatabase::from_snapshot(&bad)
            .expect_err("a corrupt construct record must be refused");
        let message = error.to_string();
        assert!(
            message.contains("construct") || message.contains("construct_line"),
            "{message}"
        );
    }
}

#[test]
pub(crate) fn transform_entity_moves_the_base_and_turns_the_direction_with_the_geometry() {
    let mut db = db_with_construct(
        "AcDbRay",
        construct(p3(1.0, 0.0, 0.0), p3(1.0, 0.0, 0.0), true),
    );
    let mut tx = db
        .begin_drawing_transaction("rotate ray", TransactionId(1))
        .unwrap();
    let transform = Transform3::rotation_axis(
        cad_domain::WorldAxis::Z,
        std::f64::consts::FRAC_PI_2,
        point(0.0, 0.0),
    );
    tx.transform_entity(EntityId(1), &transform).unwrap();
    tx.commit().unwrap();
    let moved = db.entity_construct_line(EntityId(1)).expect("record kept");
    assert!(moved.ray, "the ray flag is preserved by a transform");
    assert!((moved.base.x).abs() < 1e-12, "{:?}", moved.base);
    assert!((moved.base.y - 1.0).abs() < 1e-12, "{:?}", moved.base);
    assert!((moved.direction.x).abs() < 1e-12, "{:?}", moved.direction);
    assert!(
        (moved.direction.y - 1.0).abs() < 1e-12,
        "{:?}",
        moved.direction
    );
    match &db.entity(EntityId(1)).unwrap().geometry {
        SemanticGeometry::Line { start, end } => {
            // The fixture display segment (-10,0)-(10,0) rotates by +90° about Z.
            assert!(
                (start.x).abs() < 1e-9 && (start.y + 10.0).abs() < 1e-9,
                "{start:?}"
            );
            assert!(
                (end.x).abs() < 1e-9 && (end.y - 10.0).abs() < 1e-9,
                "{end:?}"
            );
        }
        other => panic!("expected a line, got {other:?}"),
    }
}

#[test]
pub(crate) fn a_display_only_update_keeps_the_record_and_delete_restore_round_trips_it() {
    let record = construct(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0), false);
    let mut db = db_with_construct("AcDbXline", record.clone());
    // A display-only update (colour) must not clear the retained record.
    let mut tx = db
        .begin_drawing_transaction("recolour", TransactionId(1))
        .unwrap();
    let mut attributes = EntityRenderAttributes::default();
    attributes.color = EntityColor::Explicit([1, 2, 3]);
    tx.update_entity_display(EntityId(1), attributes).unwrap();
    tx.commit().unwrap();
    assert_eq!(
        db.entity_construct_line(EntityId(1)),
        Some(&record),
        "a display state without a record leaves the stored record untouched"
    );

    // Delete prunes the record; re-inserting the row with the captured display
    // state (what undo does) restores it in the same revision.
    let before = db.entity(EntityId(1)).cloned().unwrap();
    let state = db.entity_display_state(EntityId(1));
    assert_eq!(state.construct_line.as_ref(), Some(&record));
    let mut tx = db
        .begin_drawing_transaction("erase", TransactionId(2))
        .unwrap();
    tx.delete_entity(EntityId(1)).unwrap();
    tx.commit().unwrap();
    assert!(db.entity_construct_line(EntityId(1)).is_none());
    assert!(db.entity(EntityId(1)).is_none());

    let mut tx = db
        .begin_drawing_transaction("undo erase", TransactionId(3))
        .unwrap();
    tx.insert_entity(before).unwrap();
    tx.update_entity_display_state(EntityId(1), &state).unwrap();
    tx.commit().unwrap();
    assert_eq!(db.entity_construct_line(EntityId(1)), Some(&record));
}
