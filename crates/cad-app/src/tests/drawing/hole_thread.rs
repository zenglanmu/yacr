//! `HOLE ... THREAD <nominal>` cosmetic thread contracts.
//!
//! `THREAD` never changes the machining cut: it appends one model-space
//! construction `CIRCLE` on the hole's top plane in the same transaction/undo
//! step. The fake modelers from `hole.rs` and `hole_face.rs` pin that the cut
//! requests are byte-for-byte the same as the no-thread form, while the circle
//! centre/radius/normal/attributes and the `hole.thread` diagnostic pin the
//! decoration. The real kernel is not linked here.

use super::*;
use cad_domain::{Point3, SemanticGeometry};

use super::extrude_profile::{exact_target, refusal_text};
use super::hole::{hole_fixture, hole_fixture_with, run_hole, select, stored_shell_id, BODY};
use super::hole_face::{face_fixture, face_hole, face_of};

const POINT_ID: u128 = 1501;

fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn entity_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count()
}

fn blind(thread_nominal: Option<f64>) -> HoleInput {
    HoleInput {
        x: 0.5,
        y: 0.5,
        diameter: 0.4,
        depth: Some(0.5),
        counterbore: None,
        countersink: None,
        center_from_point: false,
        center_from_face: false,
        thread_nominal,
        thread_standard: None,
    }
}

fn point_entity(id: u128, x: f64, y: f64, z: f64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbPoint".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Point(Point3 { x, y, z }),
        draw_order: id as i64,
    }
}

/// Every top-level model-space `SemanticGeometry::Circle` row in the fixture.
fn thread_circles(app: &Application) -> Vec<DbEntity> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| matches!(&entity.geometry, SemanticGeometry::Circle { .. }))
        .cloned()
        .collect()
}

/// Assert the one appended circle and return its entity id.
fn expect_thread_circle(app: &Application, center: [f64; 3], radius: f64) -> EntityId {
    let circles = thread_circles(app);
    assert_eq!(circles.len(), 1, "exactly one cosmetic thread circle");
    let circle = &circles[0];
    let SemanticGeometry::Circle {
        center: actual_center,
        normal,
        radius: actual_radius,
    } = &circle.geometry
    else {
        unreachable!("thread_circles only returns CIRCLE rows");
    };
    assert_eq!(circle.object.type_key, "AcDbCircle");
    assert_eq!(circle.layer, LayerId(0));
    assert_eq!(circle.space, SpaceId::Model);
    assert!(
        circle.draw_order > BODY as i64,
        "the circle sits above the existing model-space rows"
    );
    assert!(approx(actual_center.x, center[0]), "x: {actual_center:?}");
    assert!(approx(actual_center.y, center[1]), "y: {actual_center:?}");
    assert!(approx(actual_center.z, center[2]), "z: {actual_center:?}");
    assert!(approx(normal.x, 0.0) && approx(normal.y, 0.0) && approx(normal.z, 1.0));
    assert!(approx(*actual_radius, radius), "radius: {actual_radius}");
    let attributes = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_render_attributes(circle.id);
    assert!(
        attributes.construction,
        "the circle is a construction entity"
    );
    circle.id
}

#[test]
fn hole_thread_appends_one_construction_circle_without_changing_the_cut() {
    // The same cut without THREAD.
    let (mut app_plain, mut session_plain, calls_plain) = hole_fixture();
    select(&mut session_plain, vec![ref_of(BODY)]);
    run_hole(&mut app_plain, &mut session_plain, blind(None)).expect("plain HOLE");
    let plain_calls = calls_plain.lock().unwrap().clone();

    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let before_revision = revision(&app);
    let before_entities = entity_count(&app);
    let outcome = run_hole(&mut app, &mut session, blind(Some(0.8))).expect("HOLE THREAD");

    assert_eq!(
        calls.lock().unwrap().clone(),
        plain_calls,
        "the machining cut requests are unchanged by THREAD"
    );
    assert_eq!(stored_shell_id(&app), 7, "the cut result is stored");
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(
        entity_count(&app),
        before_entities + 1,
        "one appended circle"
    );
    let circle_id = expect_thread_circle(&app, [0.5, 0.5, 1.0], 0.4);
    assert_eq!(
        outcome.objects,
        vec![ObjectId(BODY), ObjectId(circle_id.0)],
        "the outcome carries the replaced body and the circle"
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "hole.applied"),
        "the existing applied diagnostic is unchanged"
    );
    let thread = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "hole.thread")
        .expect("a hole.thread diagnostic");
    assert_eq!(thread.object, Some(ObjectId(circle_id.0)));
    assert_eq!(
        thread.message,
        "cosmetic thread Ø0.8 (construction circle) at the hole top"
    );
    assert!(
        !app.closed_profile_selection(DocumentId(1), &[ref_of(circle_id.0)]),
        "the construction circle is skipped by the feature profile builder"
    );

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
    assert!(
        thread_circles(&app).is_empty(),
        "one undo removes the circle"
    );
    assert_eq!(entity_count(&app), before_entities);
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn hole_thread_through_form_places_the_circle_at_the_top_plane() {
    let (mut app, mut session, _calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let outcome = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            depth: None,
            thread_nominal: Some(0.6),
            thread_standard: None,
            ..blind(None)
        },
    )
    .expect("HOLE THROUGH THREAD");
    let circle_id = expect_thread_circle(&app, [0.5, 0.5, 1.0], 0.3);
    assert_eq!(outcome.objects, vec![ObjectId(BODY), ObjectId(circle_id.0)]);
    assert_eq!(stored_shell_id(&app), 7);
}

#[test]
fn hole_point_thread_takes_the_circle_centre_from_the_selected_point_xy_and_the_body_top() {
    let (mut app, mut session, calls) = hole_fixture_with(vec![
        exact_target(BODY),
        point_entity(POINT_ID, 0.75, 0.25, 99.0),
    ]);
    select(&mut session, vec![ref_of(POINT_ID), ref_of(BODY)]);
    let outcome = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            x: f64::NAN,
            y: f64::NAN,
            diameter: 0.4,
            depth: Some(0.5),
            counterbore: None,
            countersink: None,
            center_from_point: true,
            center_from_face: false,
            thread_nominal: Some(0.8),
            thread_standard: None,
        },
    )
    .expect("HOLE POINT THREAD");
    assert_eq!(
        calls.lock().unwrap().len(),
        2,
        "the point form still extrudes and subtracts once"
    );
    let circle_id = expect_thread_circle(&app, [0.75, 0.25, 1.0], 0.4);
    assert_eq!(outcome.objects, vec![ObjectId(BODY), ObjectId(circle_id.0)]);
    // The point's own z (99.0) never leaks into the circle plane.
    let circles = thread_circles(&app);
    let circle = &circles[0];
    let SemanticGeometry::Circle { center, .. } = &circle.geometry else {
        unreachable!();
    };
    assert!(approx(center.z, 1.0));
}

#[test]
fn hole_face_thread_places_the_circle_at_the_face_centroid() {
    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let outcome = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            thread_nominal: Some(0.8),
            thread_standard: None,
            ..face_hole(0.4, Some(0.5))
        },
    )
    .expect("HOLE FACE THREAD");
    assert!(!calls.lock().unwrap().is_empty());
    let circle_id = expect_thread_circle(&app, [0.5, 0.5, 1.0], 0.4);
    assert_eq!(outcome.objects, vec![ObjectId(BODY), ObjectId(circle_id.0)]);
    assert_eq!(stored_shell_id(&app), 7);
}

#[test]
fn hole_thread_combines_with_counterbore_and_countersink_and_only_compares_the_main_diameter() {
    // Counterbore 0.8 is wider than the thread nominal 0.6: only the main hole
    // diameter (0.4) enters the thread-nominal comparison.
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let outcome = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            counterbore: Some(HoleCounterbore {
                diameter: 0.8,
                depth: 0.2,
            }),
            thread_nominal: Some(0.6),
            thread_standard: None,
            ..blind(None)
        },
    )
    .expect("HOLE CBORE THREAD");
    assert_eq!(calls.lock().unwrap().len(), 4, "counterbore then main hole");
    let circle_id = expect_thread_circle(&app, [0.5, 0.5, 1.0], 0.3);
    assert_eq!(outcome.objects, vec![ObjectId(BODY), ObjectId(circle_id.0)]);

    // The same independence for a countersink mouth wider than the nominal.
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(
        &mut app,
        &mut session,
        HoleInput {
            countersink: Some(HoleCountersink {
                diameter: 0.8,
                angle: 90.0,
            }),
            thread_nominal: Some(0.6),
            thread_standard: None,
            ..blind(None)
        },
    )
    .expect("HOLE CSINK THREAD");
    assert_eq!(calls.lock().unwrap().len(), 4, "cone then main hole");
    expect_thread_circle(&app, [0.5, 0.5, 1.0], 0.3);

    // And on the FACE form with a counterbore.
    let (mut app, mut session, _calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    run_hole(
        &mut app,
        &mut session,
        HoleInput {
            counterbore: Some(HoleCounterbore {
                diameter: 0.8,
                depth: 0.2,
            }),
            thread_nominal: Some(0.6),
            thread_standard: None,
            ..face_hole(0.4, Some(0.5))
        },
    )
    .expect("HOLE FACE CBORE THREAD");
    expect_thread_circle(&app, [0.5, 0.5, 1.0], 0.3);
}

#[test]
fn hole_thread_refuses_bad_nominals_before_the_kernel_or_any_write() {
    for (nominal, code) in [
        (Some(0.4), "hole.thread_diameter"),
        (Some(0.2), "hole.thread_diameter"),
        (Some(f64::NAN), "hole.thread"),
        (Some(f64::INFINITY), "hole.thread"),
        (Some(0.0), "hole.thread"),
        (Some(-1.0), "hole.thread"),
        (Some(1_000_001.0), "hole.thread"),
    ] {
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let before = revision(&app);
        let before_entities = entity_count(&app);
        let error = run_hole(&mut app, &mut session, blind(nominal)).expect_err("bad thread");
        let text = refusal_text(error);
        assert!(text.starts_with(code), "{nominal:?}: {text}");
        assert_eq!(revision(&app), before, "{nominal:?}: no revision");
        assert_eq!(
            entity_count(&app),
            before_entities,
            "{nominal:?}: no entity written"
        );
        assert!(!app.can_undo(&DocumentId(1)), "{nominal:?}: no undo");
        assert!(
            calls.lock().unwrap().is_empty(),
            "{nominal:?}: no kernel call"
        );
        if code == "hole.thread_diameter" {
            assert!(
                text.contains("must be larger than the hole diameter"),
                "{nominal:?}: {text}"
            );
        }
    }

    // A counterbore wider than the nominal does not rescue a nominal that is
    // not larger than the main hole diameter.
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let before = revision(&app);
    let error = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            counterbore: Some(HoleCounterbore {
                diameter: 0.8,
                depth: 0.2,
            }),
            thread_nominal: Some(0.3),
            thread_standard: None,
            ..blind(None)
        },
    )
    .expect_err("thread below the main diameter with a counterbore");
    assert!(refusal_text(error).starts_with("hole.thread_diameter"));
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(calls.lock().unwrap().is_empty());
    assert!(thread_circles(&app).is_empty());
}
