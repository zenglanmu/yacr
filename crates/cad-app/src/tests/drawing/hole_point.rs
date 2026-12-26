//! `HOLE POINT` selected-sketch-point contracts.
//!
//! The same fake modeler as `hole.rs` records the cut requests, so these
//! contracts pin that the point form resolves the centre from the selected
//! `SemanticGeometry::Point`'s `(x, y)` and ignores the payload `x`/`y`
//! placeholders. The point `z` here is on/outside the body's z span (`99.0`
//! or `0.0`), so the hole top stays the body top `max.z` (pre-existing
//! behaviour); a point `z` strictly inside the body span uses its own plane
//! and is covered by `hole_point_z`. The form then reuses the explicit-centre
//! cut path, one transaction and one undo step. The real kernel is not linked
//! here.

use super::*;
use cad_domain::{BrepCurve, Point3, SemanticGeometry};
use cad_kernel_adapter::PrimitiveSpec;
use std::sync::{Arc, Mutex};

use super::extrude_profile::{exact_target, line, refusal_text};
use super::hole::{
    hole_fixture, hole_fixture_with, run_hole, select, stored_shell_id, HoleCall, BODY,
};
use super::solids::p;

const POINT_ID: u128 = 1401;
const POINT_OTHER: u128 = 1402;
const BODY_OTHER: u128 = 1403;
const LINE_ID: u128 = 1404;
const INSERT_ID: u128 = 1405;

fn point_entity(id: u128, space: SpaceId, x: f64, y: f64, z: f64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbPoint".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry: SemanticGeometry::Point(Point3 { x, y, z }),
        draw_order: id as i64,
    }
}

fn insert_entity(id: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Insert {
            block: cad_domain::BlockId(0),
            transform: Transform3::translation(p(0.0, 0.0, 0.0)),
            attributes: Vec::new(),
        },
        draw_order: id as i64,
    }
}

fn point_hole(x: f64, y: f64) -> HoleInput {
    HoleInput {
        x,
        y,
        diameter: 0.4,
        depth: Some(0.5),
        counterbore: None,
        countersink: None,
        center_from_point: true,
        center_from_face: false,
        thread_nominal: None,
        thread_standard: None,
    }
}

fn point_fixture() -> (Application, SessionState, Arc<Mutex<Vec<HoleCall>>>) {
    hole_fixture_with(vec![
        exact_target(BODY),
        point_entity(POINT_ID, SpaceId::Model, 0.75, 0.25, 99.0),
    ])
}

#[test]
fn hole_point_records_the_same_cut_as_the_explicit_centre_form_and_undoes_in_one_step() {
    // The explicit-centre form at the point's XY.
    let (mut app_old, mut session_old, calls_old) = hole_fixture();
    select(&mut session_old, vec![ref_of(BODY)]);
    run_hole(
        &mut app_old,
        &mut session_old,
        HoleInput {
            x: 0.75,
            y: 0.25,
            diameter: 0.4,
            depth: Some(0.5),
            counterbore: None,
            countersink: None,
            center_from_point: false,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        },
    )
    .expect("explicit HOLE");
    let explicit_calls = calls_old.lock().unwrap().clone();

    // The point form, with the point selected first and NaN placeholders:
    // neither the placeholder XY nor the point's out-of-body z may leak into
    // the cut.
    let (mut app, mut session, calls) = point_fixture();
    select(&mut session, vec![ref_of(POINT_ID), ref_of(BODY)]);
    let before_revision = revision(&app);
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let outcome =
        run_hole(&mut app, &mut session, point_hole(f64::NAN, f64::NAN)).expect("HOLE POINT");
    assert_eq!(outcome.objects, vec![ObjectId(BODY)]);
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities,
        "the target is replaced in place, not duplicated"
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "hole.applied"),
        "the success is reported"
    );
    let point_calls = calls.lock().unwrap().clone();
    assert_eq!(
        point_calls, explicit_calls,
        "the point form drives the same extrude/subtract requests as the explicit centre"
    );
    assert_eq!(point_calls.len(), 2);
    let HoleCall::Extrude {
        profile, distance, ..
    } = &point_calls[0]
    else {
        panic!("the first call must be the extrusion");
    };
    let BrepCurve::Circle { center, radius, .. } = &profile[0] else {
        panic!("the profile must be a circle");
    };
    assert!((center.x - 0.75).abs() < 1e-9, "x comes from the point");
    assert!((center.y - 0.25).abs() < 1e-9, "y comes from the point");
    assert!(
        (center.z - 1.0).abs() < 1e-9,
        "z stays the body top bound for a point z above the body"
    );
    assert!((radius - 0.2).abs() < 1e-9);
    assert!((distance - 0.5).abs() < 1e-9);
    assert_eq!(stored_shell_id(&app), 7, "the subtract result was stored");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(
        stored_shell_id(&app),
        0,
        "one undo restores the exact pre-hole body"
    );
}

#[test]
fn hole_point_combines_with_countersink_and_counterbore() {
    // `HOLE POINT 8 THROUGH CSINK 14 90` shape: cone first, then the through
    // main hole, both centred on the selected point.
    let (mut app, mut session, calls) = point_fixture();
    select(&mut session, vec![ref_of(BODY), ref_of(POINT_ID)]);
    run_hole(
        &mut app,
        &mut session,
        HoleInput {
            x: 0.0,
            y: 0.0,
            diameter: 8.0,
            depth: None,
            counterbore: None,
            countersink: Some(HoleCountersink {
                diameter: 14.0,
                angle: 90.0,
            }),
            center_from_point: true,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        },
    )
    .expect("HOLE POINT CSINK");
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 4, "primitive, subtract, extrude, subtract");
    let HoleCall::Primitive {
        spec:
            PrimitiveSpec::Cone {
                origin,
                radius_bottom,
                radius_top,
                height,
            },
    } = &recorded[0]
    else {
        panic!("the first call must be the countersink cone primitive");
    };
    assert!((origin.x - 0.75).abs() < 1e-9);
    assert!((origin.y - 0.25).abs() < 1e-9);
    assert!((height - 3.0).abs() < 1e-9);
    assert!((origin.z + 2.0).abs() < 1e-9);
    assert!((radius_bottom - 4.0).abs() < 1e-9);
    assert!((radius_top - 7.0).abs() < 1e-9);
    let HoleCall::Extrude { profile, .. } = &recorded[2] else {
        panic!("the third call must be the main hole extrusion");
    };
    let BrepCurve::Circle { center, .. } = &profile[0] else {
        panic!("the main hole profile must be a circle");
    };
    assert!((center.x - 0.75).abs() < 1e-9);
    assert!((center.y - 0.25).abs() < 1e-9);

    // `HOLE POINT 8 6 CBORE 14 2` shape: counterbore first, main blind hole
    // second, both centred on the selected point.
    let (mut app, mut session, calls) = point_fixture();
    select(&mut session, vec![ref_of(POINT_ID), ref_of(BODY)]);
    run_hole(
        &mut app,
        &mut session,
        HoleInput {
            x: 0.0,
            y: 0.0,
            diameter: 8.0,
            depth: Some(6.0),
            counterbore: Some(HoleCounterbore {
                diameter: 14.0,
                depth: 2.0,
            }),
            countersink: None,
            center_from_point: true,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        },
    )
    .expect("HOLE POINT CBORE");
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 4, "extrude, subtract, extrude, subtract");
    let HoleCall::Extrude { profile, .. } = &recorded[0] else {
        panic!("the first call must be the counterbore extrusion");
    };
    let BrepCurve::Circle { center, radius, .. } = &profile[0] else {
        panic!("the counterbore profile must be a circle");
    };
    assert!((center.x - 0.75).abs() < 1e-9);
    assert!((center.y - 0.25).abs() < 1e-9);
    assert!((radius - 7.0).abs() < 1e-9);
}

#[test]
fn hole_point_refuses_a_point_outside_the_body_bounds_before_the_kernel() {
    let (mut app, mut session, calls) = hole_fixture_with(vec![
        exact_target(BODY),
        point_entity(POINT_ID, SpaceId::Model, 2.0, 0.5, 0.0),
    ]);
    select(&mut session, vec![ref_of(BODY), ref_of(POINT_ID)]);
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, point_hole(0.0, 0.0))
        .expect_err("a point outside the body");
    assert!(refusal_text(error).starts_with("hole.outside_body"));
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(calls.lock().unwrap().is_empty());
}

/// A fixture that carries one sheet layout so a paper-space POINT row is a
/// valid database entity (the shared fixture has no layout table).
fn paper_point_app() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(cad_db::Layout {
            id: cad_domain::LayoutId(0),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder.insert_entity(exact_target(BODY)).unwrap();
    builder
        .insert_entity(point_entity(
            POINT_ID,
            SpaceId::Paper(cad_domain::LayoutId(0)),
            0.75,
            0.25,
            0.0,
        ))
        .unwrap();
    let (app, session, _) = crate::tests::inquiry::app_from_builder(builder);
    (app, session)
}

#[test]
fn hole_point_refuses_a_selection_that_is_not_exactly_one_body_and_one_point() {
    let outside = point_entity(POINT_OTHER, SpaceId::Model, 0.5, 0.5, 0.0);
    let mut cases: Vec<(&str, Vec<DbEntity>, Vec<SelectionRef>)> = vec![
        (
            "no selection",
            vec![
                exact_target(BODY),
                point_entity(POINT_ID, SpaceId::Model, 0.75, 0.25, 0.0),
            ],
            vec![],
        ),
        (
            "only a body",
            vec![
                exact_target(BODY),
                point_entity(POINT_ID, SpaceId::Model, 0.75, 0.25, 0.0),
            ],
            vec![ref_of(BODY)],
        ),
        (
            "only a point",
            vec![
                exact_target(BODY),
                point_entity(POINT_ID, SpaceId::Model, 0.75, 0.25, 0.0),
            ],
            vec![ref_of(POINT_ID)],
        ),
        (
            "two points",
            vec![
                exact_target(BODY),
                point_entity(POINT_ID, SpaceId::Model, 0.75, 0.25, 0.0),
                outside,
            ],
            vec![ref_of(POINT_ID), ref_of(POINT_OTHER)],
        ),
        (
            "two bodies",
            vec![exact_target(BODY), exact_target(BODY_OTHER)],
            vec![ref_of(BODY), ref_of(BODY_OTHER)],
        ),
        (
            "a point and a non-body",
            vec![
                exact_target(BODY),
                point_entity(POINT_ID, SpaceId::Model, 0.75, 0.25, 0.0),
                line(LINE_ID, p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0)),
            ],
            vec![ref_of(BODY), ref_of(LINE_ID)],
        ),
        (
            "a body and a line",
            vec![
                exact_target(BODY),
                point_entity(POINT_ID, SpaceId::Model, 0.75, 0.25, 0.0),
                line(LINE_ID, p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0)),
            ],
            vec![ref_of(BODY), ref_of(LINE_ID)],
        ),
        (
            "a point and a whole component",
            vec![
                exact_target(BODY),
                point_entity(POINT_ID, SpaceId::Model, 0.75, 0.25, 0.0),
                insert_entity(INSERT_ID),
            ],
            vec![ref_of(POINT_ID), ref_of(INSERT_ID)],
        ),
        (
            "a sub-element ref",
            vec![
                exact_target(BODY),
                point_entity(POINT_ID, SpaceId::Model, 0.75, 0.25, 0.0),
            ],
            vec![
                ref_of(BODY),
                super::chamfer_edge::face_ref(POINT_ID, "face-0"),
            ],
        ),
        (
            "a block-instance member",
            vec![
                exact_target(BODY),
                point_entity(POINT_ID, SpaceId::Model, 0.75, 0.25, 0.0),
            ],
            vec![
                ref_of(BODY),
                SelectionRef {
                    instance: InstancePath(vec![EntityId(INSERT_ID)]),
                    ..ref_of(POINT_ID)
                },
            ],
        ),
        (
            "a foreign-document body ref",
            vec![
                exact_target(BODY),
                point_entity(POINT_ID, SpaceId::Model, 0.75, 0.25, 0.0),
            ],
            vec![
                SelectionRef {
                    document: DocumentId(2),
                    ..ref_of(BODY)
                },
                ref_of(POINT_ID),
            ],
        ),
    ];
    for (label, entities, refs) in cases.drain(..) {
        let (mut app, mut session, calls) = hole_fixture_with(entities);
        select(&mut session, refs);
        let before = revision(&app);
        let error = run_hole(&mut app, &mut session, point_hole(0.0, 0.0)).expect_err(label);
        let text = refusal_text(error);
        assert!(text.starts_with("hole.point_selection"), "{label}: {text}");
        assert_eq!(revision(&app), before, "{label}: no revision");
        assert!(!app.can_undo(&DocumentId(1)), "{label}: no undo");
        assert!(calls.lock().unwrap().is_empty(), "{label}: no kernel call");
    }

    // A paper-space point is not a model sketch point; the fixture carries a
    // real sheet layout so the row itself is valid.
    let (mut app, mut session) = paper_point_app();
    select(&mut session, vec![ref_of(BODY), ref_of(POINT_ID)]);
    let before = revision(&app);
    let error =
        run_hole(&mut app, &mut session, point_hole(0.0, 0.0)).expect_err("a paper-space point");
    let text = refusal_text(error);
    assert!(text.starts_with("hole.point_selection"), "{text}");
    assert_eq!(revision(&app), before, "paper point: no revision");
    assert!(!app.can_undo(&DocumentId(1)), "paper point: no undo");
}

#[test]
fn hole_point_is_work_only_and_refused_in_viewer_mode() {
    let (mut app, mut session, calls) = point_fixture();
    select(&mut session, vec![ref_of(BODY), ref_of(POINT_ID)]);
    session.switch_mode(AppMode::Viewer).expect("Viewer mode");
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, point_hole(0.0, 0.0)).expect_err("Viewer");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app), before);
    assert!(calls.lock().unwrap().is_empty());
}
