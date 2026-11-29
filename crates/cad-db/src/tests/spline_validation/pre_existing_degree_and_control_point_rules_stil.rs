#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn pre_existing_degree_and_control_point_rules_still_refuse() {
    // Regression: the new length relations must not shadow the older checks, and
    // the older checks must not be relaxed to let a shorter vector through.
    let degree_zero = SemanticGeometry::Spline {
        degree: 0,
        knots: vec![0.0, 1.0],
        control_points: vec![point(0.0, 0.0)],
        weights: vec![1.0],
        closed: false,
    };
    let message = refusal(&degree_zero);
    assert!(
        message.contains("spline degree must be at least 1"),
        "{message}"
    );
    assert!(
        !message.contains(crate::REASON_SPLINE_KNOT_COUNT),
        "{message}"
    );

    let too_few_control_points = SemanticGeometry::Spline {
        degree: 3,
        knots: vec![0.0, 0.0, 0.0, 0.0, 1.0],
        control_points: vec![point(0.0, 0.0), point(1.0, 1.0)],
        weights: vec![1.0, 1.0],
        closed: false,
    };
    let message = refusal(&too_few_control_points);
    assert!(
        message.contains("fewer control points than its degree requires"),
        "{message}"
    );
    assert!(
        !message.contains(crate::REASON_SPLINE_KNOT_COUNT),
        "{message}"
    );
}
#[test]
pub(crate) fn refusal_leaves_the_revision_the_entity_table_and_the_stored_spline_untouched() {
    let mut db = writable_db();
    let mut tx = db
        .begin_drawing_transaction("create spline", TransactionId(1))
        .unwrap();
    tx.insert_entity(spline_entity(1, cubic())).unwrap();
    tx.commit().unwrap();
    let revision = db.revision();
    let stored = db.entity(EntityId(1)).cloned().unwrap();

    // An insert of an inconsistent definition is refused at commit time.
    let mut tx = db
        .begin_drawing_transaction("create bad spline", TransactionId(2))
        .unwrap();
    tx.insert_entity(spline_entity(
        2,
        SemanticGeometry::Spline {
            degree: 3,
            knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            control_points: vec![
                point(0.0, 0.0),
                point(1.0, 2.0),
                point(3.0, 2.0),
                point(4.0, 0.0),
            ],
            weights: vec![1.0, 1.0, 1.0, 1.0],
            closed: false,
        },
    ))
    .unwrap();
    let error = tx.commit().unwrap_err();
    assert!(
        error.to_string().contains(crate::REASON_SPLINE_KNOT_COUNT),
        "{error}"
    );
    assert_eq!(db.revision(), revision, "a refused write must not bump");
    assert_eq!(db.entity_count(), 1, "a refused write must not insert");
    assert_eq!(db.entity(EntityId(2)), None);
    assert_eq!(db.entity(EntityId(1)), Some(&stored));

    // An update of an existing spline into an inconsistent definition is refused
    // for the same reason, through the same path, and stores nothing.
    let mut inconsistent = stored.clone();
    inconsistent.geometry = SemanticGeometry::Spline {
        degree: 3,
        knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        control_points: match &stored.geometry {
            SemanticGeometry::Spline { control_points, .. } => control_points.clone(),
            other => panic!("expected a stored spline, got {other:?}"),
        },
        weights: vec![1.0, 1.0],
        closed: false,
    };
    let mut tx = db
        .begin_drawing_transaction("bad spline edit", TransactionId(3))
        .unwrap();
    tx.update_entity(inconsistent).unwrap();
    let error = tx.commit().unwrap_err();
    assert!(
        error
            .to_string()
            .contains(crate::REASON_SPLINE_WEIGHT_COUNT),
        "{error}"
    );
    assert_eq!(db.revision(), revision);
    assert_eq!(db.entity_count(), 1);
    assert_eq!(db.entity(EntityId(1)), Some(&stored));
}
#[test]
pub(crate) fn a_valid_spline_round_trips_through_an_update() {
    let mut db = writable_db();
    let mut tx = db
        .begin_drawing_transaction("create spline", TransactionId(1))
        .unwrap();
    tx.insert_entity(spline_entity(1, cubic())).unwrap();
    tx.commit().unwrap();
    let revision = db.revision();

    // Moving one control point keeps every vector length: a definition that was
    // consistent stays consistent, and the update goes through.
    let mut moved = db.entity(EntityId(1)).cloned().unwrap();
    moved.geometry = SemanticGeometry::Spline {
        degree: 3,
        knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        control_points: vec![
            point(0.0, 0.0),
            point(1.0, 3.0),
            point(3.0, 2.0),
            point(4.0, 0.0),
        ],
        weights: vec![1.0, 1.0, 1.0, 1.0],
        closed: false,
    };
    let mut tx = db
        .begin_drawing_transaction("move control point", TransactionId(2))
        .unwrap();
    tx.update_entity(moved.clone()).unwrap();
    let changes = tx.commit().unwrap();
    assert_eq!(changes.after, Revision(revision.0 + 1));
    assert_eq!(db.revision(), Revision(revision.0 + 1));
    assert_eq!(db.entity(EntityId(1)), Some(&moved));
}
