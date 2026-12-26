//! `HOLE ... THREAD M3|M4|M5|M6|M8|M10|M12|M16|M20` standard metric coarse
//! thread contracts.
//!
//! A standard name sets `thread_standard` alongside the numeric
//! `thread_nominal` (its nominal diameter). The host resolves the ISO metric
//! coarse table in `app_hole/thread.rs`, requires the main hole `diameter` to
//! equal that standard's tap-drill diameter within `1e-6` (`hole.thread_standard`
//! otherwise, before the nominal/diameter checks and with zero writes), and then
//! keeps the old cosmetic-circle path unchanged. The machining cut is the same
//! as the numeric `THREAD <nominal>` form. The real kernel is not linked here.

use super::*;
use cad_domain::{Point3, SemanticGeometry};

use super::extrude_profile::{exact_target, refusal_text};
use super::hole::{hole_fixture, hole_fixture_with, run_hole, select, stored_shell_id, BODY};
use super::hole_face::{approx, face_fixture, face_hole, face_of, top_face_mut, with_exact};
use super::solids::{p, plane_face};

const POINT_ID: u128 = 1601;

fn entity_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count()
}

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

/// A payload for the explicit form with a standard metric thread.
fn standard_hole(diameter: f64, nominal: f64, name: &str) -> HoleInput {
    HoleInput {
        x: 0.5,
        y: 0.5,
        diameter,
        depth: Some(0.5),
        counterbore: None,
        countersink: None,
        center_from_point: false,
        center_from_face: false,
        thread_nominal: Some(nominal),
        thread_standard: Some(name.to_string()),
    }
}

/// The same explicit payload with a numeric thread (no standard name).
fn numeric_hole(diameter: f64, nominal: f64) -> HoleInput {
    HoleInput {
        thread_nominal: Some(nominal),
        thread_standard: None,
        ..standard_hole(diameter, nominal, "M6")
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

/// Replace the unit box's top face with a 20 x 20 square at z = 1 so a 5 mm
/// standard-thread hole clears the face-region boundary.
fn big_top_face() -> DbEntity {
    let outer = vec![
        p(0.0, 0.0, 1.0),
        p(20.0, 0.0, 1.0),
        p(20.0, 20.0, 1.0),
        p(0.0, 20.0, 1.0),
    ];
    let outer_face = plane_face(1, &outer);
    let (entity, _) = with_exact(exact_target(BODY), move |brep| {
        let face = top_face_mut(brep);
        face.surface = outer_face.surface.clone();
        face.reversed = false;
        face.loops = vec![outer_face.loops[0].clone()];
    });
    entity
}

#[test]
fn hole_standard_thread_cuts_like_numeric_thread_and_adds_the_nominal_circle() {
    let (mut app_numeric, mut session_numeric, numeric_calls) = hole_fixture();
    select(&mut session_numeric, vec![ref_of(BODY)]);
    run_hole(&mut app_numeric, &mut session_numeric, numeric_hole(5.0, 6.0))
        .expect("numeric THREAD 6");
    let numeric_calls = numeric_calls.lock().unwrap().clone();

    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let before_revision = revision(&app);
    let before_entities = entity_count(&app);
    let outcome = run_hole(&mut app, &mut session, standard_hole(5.0, 6.0, "M6"))
        .expect("HOLE ... THREAD M6");

    assert_eq!(
        calls.lock().unwrap().clone(),
        numeric_calls,
        "the machining cut requests of THREAD M6 equal numeric THREAD 6"
    );
    assert_eq!(stored_shell_id(&app), 7, "the cut result is stored");
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(
        entity_count(&app),
        before_entities + 1,
        "one appended circle"
    );
    let circle_id = expect_thread_circle(&app, [0.5, 0.5, 1.0], 3.0);
    assert_eq!(
        outcome.objects,
        vec![ObjectId(BODY), ObjectId(circle_id.0)],
        "the outcome carries the replaced body and the circle"
    );
    let thread = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "hole.thread")
        .expect("a hole.thread diagnostic");
    assert_eq!(thread.object, Some(ObjectId(circle_id.0)));
    assert_eq!(
        thread.message,
        "cosmetic thread Ø6 (construction circle) at the hole top"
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
fn hole_standard_thread_works_for_the_point_and_face_forms() {
    // POINT form: the circle centre takes the point XY and the body top plane.
    let (mut app, mut session, calls) = hole_fixture_with(vec![
        exact_target(BODY),
        point_entity(POINT_ID, 0.75, 0.25, 99.0),
    ]);
    select(&mut session, vec![ref_of(POINT_ID), ref_of(BODY)]);
    let outcome = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            center_from_point: true,
            ..standard_hole(5.0, 6.0, "M6")
        },
    )
    .expect("HOLE POINT ... THREAD M6");
    assert_eq!(calls.lock().unwrap().len(), 2, "extrude and subtract once");
    let circle_id = expect_thread_circle(&app, [0.75, 0.25, 1.0], 3.0);
    assert_eq!(outcome.objects, vec![ObjectId(BODY), ObjectId(circle_id.0)]);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "hole.thread" && diagnostic.message.contains("Ø6")));

    // FACE form: the circle centre takes the face centroid.
    let (mut app, mut session, calls) = face_fixture(vec![big_top_face()]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let outcome = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            thread_nominal: Some(6.0),
            thread_standard: Some("M6".into()),
            ..face_hole(5.0, Some(0.5))
        },
    )
    .expect("HOLE FACE ... THREAD M6");
    assert!(!calls.lock().unwrap().is_empty());
    let circle_id = expect_thread_circle(&app, [10.0, 10.0, 1.0], 3.0);
    assert_eq!(outcome.objects, vec![ObjectId(BODY), ObjectId(circle_id.0)]);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "hole.thread" && diagnostic.message.contains("Ø6")));
}

#[test]
fn hole_standard_thread_accepts_all_nine_standards_at_their_tap_drill() {
    for (name, nominal, tap_drill) in [
        ("M3", 3.0, 2.5),
        ("M4", 4.0, 3.3),
        ("M5", 5.0, 4.2),
        ("M6", 6.0, 5.0),
        ("M8", 8.0, 6.8),
        ("M10", 10.0, 8.5),
        ("M12", 12.0, 10.2),
        ("M16", 16.0, 14.0),
        ("M20", 20.0, 17.5),
    ] {
        let (mut app, mut session, _calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let outcome = run_hole(
            &mut app,
            &mut session,
            standard_hole(tap_drill, nominal, name),
        )
        .unwrap_or_else(|error| panic!("{name} at tap drill {tap_drill}: {error:?}"));
        expect_thread_circle(&app, [0.5, 0.5, 1.0], nominal / 2.0);
        let thread = outcome
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "hole.thread")
            .unwrap_or_else(|| panic!("{name}: a hole.thread diagnostic"));
        assert!(
            thread.message.contains(&format!("Ø{nominal}")),
            "{name}: {}",
            thread.message
        );
    }
}

#[test]
fn hole_standard_thread_refuses_the_wrong_tap_drill_with_zero_writes() {
    // The last case also pins the check order: diameter 9 > nominal 8 would be
    // `hole.thread_diameter`, but the tap-drill check runs first.
    for (diameter, name, nominal, expected) in [
        ("4.5", "M6", 6.0, "hole.thread_standard"),
        ("6", "M6", 6.0, "hole.thread_standard"),
        ("8", "M8", 8.0, "hole.thread_standard"),
        ("9", "M8", 8.0, "hole.thread_standard"),
        ("4", "M6", 6.0, "hole.thread_standard"),
    ] {
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let before_revision = revision(&app);
        let before_entities = entity_count(&app);
        let error = run_hole(
            &mut app,
            &mut session,
            standard_hole(diameter.parse().unwrap(), nominal, name),
        )
        .expect_err("a wrong tap-drill diameter");
        let text = refusal_text(error);
        assert!(text.starts_with(expected), "{name} d={diameter}: {text}");
        assert_eq!(revision(&app), before_revision, "{name}: no revision");
        assert_eq!(
            entity_count(&app),
            before_entities,
            "{name}: no entity written"
        );
        assert!(!app.can_undo(&DocumentId(1)), "{name}: no undo");
        assert!(
            calls.lock().unwrap().is_empty(),
            "{name}: no kernel call"
        );
        assert!(thread_circles(&app).is_empty(), "{name}: no circle");
    }

    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let error = run_hole(&mut app, &mut session, standard_hole(4.5, 6.0, "M6"))
        .expect_err("M6 at diameter 4.5");
    assert_eq!(
        refusal_text(error),
        "hole.thread_standard: M6 needs the 5.00 tap-drill hole diameter, got 4.50"
    );
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn hole_standard_thread_combines_with_cbore_and_csink_and_ignores_their_mouth() {
    // A counterbore wider than the main hole (8 vs tap drill 5) does not enter
    // the tap-drill check; the circle still uses the nominal 6.
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let outcome = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            depth: Some(2.0),
            counterbore: Some(HoleCounterbore {
                diameter: 8.0,
                depth: 0.2,
            }),
            ..standard_hole(5.0, 6.0, "M6")
        },
    )
    .expect("HOLE ... CBORE 8 2 THREAD M6");
    assert_eq!(calls.lock().unwrap().len(), 4, "counterbore then main hole");
    let circle_id = expect_thread_circle(&app, [0.5, 0.5, 1.0], 3.0);
    assert_eq!(outcome.objects, vec![ObjectId(BODY), ObjectId(circle_id.0)]);

    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(
        &mut app,
        &mut session,
        HoleInput {
            depth: Some(2.0),
            countersink: Some(HoleCountersink {
                diameter: 8.0,
                angle: 90.0,
            }),
            ..standard_hole(5.0, 6.0, "M6")
        },
    )
    .expect("HOLE ... CSINK 8 90 THREAD M6");
    assert_eq!(calls.lock().unwrap().len(), 4, "cone then main hole");
    expect_thread_circle(&app, [0.5, 0.5, 1.0], 3.0);
}

#[test]
fn hole_standard_thread_tolerance_unknown_names_and_numeric_threads() {
    // Within 1e-6 the tap-drill diameter matches; outside it refuses.
    let (mut app, mut session, _calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(&mut app, &mut session, standard_hole(5.0000005, 6.0, "M6"))
        .expect("within the 1e-6 tolerance");
    expect_thread_circle(&app, [0.5, 0.5, 1.0], 3.0);

    for (diameter, name, nominal) in [(5.00001, "M6", 6.0), (5.0, "M7", 7.0), (5.0, "bogus", 6.0)] {
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let before = revision(&app);
        let error = run_hole(
            &mut app,
            &mut session,
            HoleInput {
                thread_nominal: Some(nominal),
                thread_standard: Some(name.to_string()),
                ..standard_hole(diameter, nominal, "M6")
            },
        )
        .expect_err("an invalid standard thread payload");
        let expected = if name == "M6" {
            "hole.thread_standard"
        } else {
            "hole.thread"
        };
        assert!(
            refusal_text(error).starts_with(expected),
            "{name} d={diameter}: {}",
            refusal_text(error)
        );
        assert_eq!(revision(&app), before);
        assert!(!app.can_undo(&DocumentId(1)));
        assert!(calls.lock().unwrap().is_empty());
        assert!(thread_circles(&app).is_empty());
    }

    // A numeric THREAD <nominal> keeps the old path: no tap-drill check.
    let (mut app, mut session, _calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(&mut app, &mut session, numeric_hole(4.0, 6.0))
        .expect("numeric THREAD 6 on a diameter-4 hole has no tap-drill check");
    expect_thread_circle(&app, [0.5, 0.5, 1.0], 3.0);

    // ... and the nominal-must-exceed-diameter check still applies.
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, numeric_hole(6.0, 6.0))
        .expect_err("numeric THREAD 6 on a diameter-6 hole");
    assert!(refusal_text(error).starts_with("hole.thread_diameter"));
    assert_eq!(revision(&app), before);
    assert!(calls.lock().unwrap().is_empty());
    assert!(thread_circles(&app).is_empty());
}
