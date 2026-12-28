//! `HOLE ... THREAD Tr<major>x<pitch>` custom metric trapezoidal thread
//! contracts.
//!
//! A custom trapezoidal designation outside the 76-name standard tables sets
//! `thread_standard` (canonical `Tr<major>x<pitch>`) and `thread_nominal` (the
//! major diameter). The host requires the main hole `diameter` to equal
//! `major - pitch` within `1e-6` (`hole.thread_standard` otherwise), the
//! payload's `thread_nominal` to equal the designation's major diameter
//! within `1e-6` (`hole.thread` otherwise), and keeps the existing cosmetic
//! construction-circle path (radius `nominal / 2`). The real kernel is not
//! linked here.

use super::*;
use cad_domain::{Point3, SemanticGeometry};

use super::extrude_profile::{exact_target, refusal_text};
use super::hole::{hole_fixture, hole_fixture_with, run_hole, select, BODY};
use super::hole_face::{approx, face_fixture, face_hole, face_of, top_face_mut, with_exact};
use super::solids::{p, plane_face};

const POINT_ID: u128 = 1701;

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

/// A payload for the explicit form with a custom thread designation.
fn custom_hole(diameter: f64, nominal: f64, name: &str) -> HoleInput {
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
        ..custom_hole(diameter, nominal, "Tr10x2")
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

/// Replace the unit box's top face with a 20 x 20 square at z = 1 so the
/// trapezoidal-thread hole clears the face-region boundary.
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
fn hole_trapezoidal_thread_cuts_like_numeric_thread_and_adds_the_nominal_circle() {
    let (mut app_numeric, mut session_numeric, numeric_calls) = hole_fixture();
    select(&mut session_numeric, vec![ref_of(BODY)]);
    run_hole(
        &mut app_numeric,
        &mut session_numeric,
        numeric_hole(8.0, 10.0),
    )
    .expect("numeric THREAD 10");
    let numeric_calls = numeric_calls.lock().unwrap().clone();

    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let before_revision = revision(&app);
    let before_entities = entity_count(&app);
    let outcome = run_hole(&mut app, &mut session, custom_hole(8.0, 10.0, "Tr10x2"))
        .expect("HOLE ... THREAD Tr10x2");

    assert_eq!(
        calls.lock().unwrap().clone(),
        numeric_calls,
        "the machining cut requests of THREAD Tr10x2 equal numeric THREAD 10"
    );
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(
        entity_count(&app),
        before_entities + 1,
        "one appended circle"
    );
    let circle_id = expect_thread_circle(&app, [0.5, 0.5, 1.0], 5.0);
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
        "cosmetic thread Ø10 (construction circle) at the hole top"
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "hole.applied"));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert!(
        thread_circles(&app).is_empty(),
        "one undo removes the circle"
    );
    assert_eq!(entity_count(&app), before_entities);
}

#[test]
fn hole_trapezoidal_thread_supports_other_sizes_and_canonicalises() {
    for (diameter, nominal, name, radius) in
        [(5.0, 6.0, "Tr6x1", 3.0), (17.0, 20.0, "Tr20x3", 10.0)]
    {
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        run_hole(&mut app, &mut session, custom_hole(diameter, nominal, name))
            .unwrap_or_else(|error| panic!("{name} at {diameter}: {error:?}"));
        assert_eq!(
            calls.lock().unwrap().len(),
            2,
            "{name}: extrude and subtract once"
        );
        expect_thread_circle(&app, [0.5, 0.5, 1.0], radius);
    }

    for (name, canonical, tap_drill) in [
        ("TR10.0x2.00", "Tr10x2", 8.0),
        ("tr6X1", "Tr6x1", 5.0),
        ("tR10.0X2.00", "Tr10x2", 8.0),
    ] {
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let error = run_hole(&mut app, &mut session, custom_hole(0.5, 10.0, name))
            .expect_err("wrong tap drill");
        assert_eq!(
            refusal_text(error),
            format!(
                "hole.thread_standard: {canonical} needs the {tap_drill:.2} tap-drill \
                 hole diameter, got 0.50"
            ),
            "{name}"
        );
        assert!(calls.lock().unwrap().is_empty(), "{name}: no kernel call");
        assert!(thread_circles(&app).is_empty(), "{name}: no circle");
    }

    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(
        &mut app,
        &mut session,
        custom_hole(8.0, 10.0, "tR10.0X2.00"),
    )
    .expect("Tr10x2 canonicalised at 8");
    assert_eq!(calls.lock().unwrap().len(), 2, "extrude and subtract once");
    expect_thread_circle(&app, [0.5, 0.5, 1.0], 5.0);
}

#[test]
fn hole_trapezoidal_thread_refuses_the_wrong_tap_drill_with_zero_writes() {
    for (diameter, name, nominal, canonical, tap_drill) in [
        (9.0, "Tr10x2", 10.0, "Tr10x2", 8.0),
        (7.0, "Tr10x2", 10.0, "Tr10x2", 8.0),
        (8.0, "Tr6x1", 6.0, "Tr6x1", 5.0),
        (16.0, "Tr20x3", 20.0, "Tr20x3", 17.0),
    ] {
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let before = revision(&app);
        let error = run_hole(&mut app, &mut session, custom_hole(diameter, nominal, name))
            .expect_err("a wrong trapezoidal tap drill");
        let text = refusal_text(error);
        assert!(text.starts_with("hole.thread_standard"), "{name}: {text}");
        assert!(
            text.contains(&format!("{canonical} needs the {tap_drill:.2} tap-drill")),
            "{name}: {text}"
        );
        assert_eq!(revision(&app), before, "{name}: no revision");
        assert!(calls.lock().unwrap().is_empty(), "{name}: no kernel call");
        assert!(thread_circles(&app).is_empty(), "{name}: no circle");
    }

    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let error = run_hole(&mut app, &mut session, custom_hole(9.0, 10.0, "Tr10x2"))
        .expect_err("Tr10x2 at diameter 9");
    assert_eq!(
        refusal_text(error),
        "hole.thread_standard: Tr10x2 needs the 8.00 tap-drill hole diameter, got 9.00"
    );
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn hole_trapezoidal_thread_tolerance_and_unknown_or_inconsistent_payloads() {
    let (mut app, mut session, _calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(
        &mut app,
        &mut session,
        custom_hole(8.0000005, 10.0, "Tr10x2"),
    )
    .expect("within the 1e-6 tolerance");
    expect_thread_circle(&app, [0.5, 0.5, 1.0], 5.0);

    for (name, nominal) in [
        ("Tr10", 10.0),
        ("Tr10x", 10.0),
        ("Tr10x12", 10.0),
        ("Tr10x10", 10.0),
        ("Tr0x2", 0.0),
        ("Tr10x0", 10.0),
        ("Tr10x-1", 10.0),
        ("Tr10xabc", 10.0),
        ("Tr10x1e2", 10.0),
        ("MTr10x2", 10.0),
        ("TrM10x2", 10.0),
        ("bogus", 10.0),
        ("Tr10x2", 11.0),
    ] {
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let before = revision(&app);
        let error = run_hole(
            &mut app,
            &mut session,
            HoleInput {
                thread_nominal: Some(nominal),
                thread_standard: Some(name.to_string()),
                ..custom_hole(8.0, 10.0, "Tr10x2")
            },
        )
        .expect_err("an invalid trapezoidal payload");
        let text = refusal_text(error);
        assert!(text.starts_with("hole.thread:"), "{name} {nominal}: {text}");
        if name == "Tr10x2" {
            assert_eq!(
                text,
                "hole.thread: thread nominal 11 does not match the custom trapezoidal \
                 designation Tr10x2 (nominal 10)"
            );
        } else {
            assert!(text.contains("Tr<major>x<pitch>"), "{name}: {text}");
        }
        assert_eq!(revision(&app), before, "{name}: no revision");
        assert!(!app.can_undo(&DocumentId(1)), "{name}: no undo");
        assert!(calls.lock().unwrap().is_empty(), "{name}: no kernel call");
        assert!(thread_circles(&app).is_empty(), "{name}: no circle");
    }

    // A custom trapezoidal designation needs its major diameter as the nominal.
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let error = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            thread_nominal: None,
            thread_standard: Some("Tr10x2".into()),
            ..custom_hole(8.0, 10.0, "Tr10x2")
        },
    )
    .expect_err("trapezoidal designation without nominal");
    assert_eq!(
        refusal_text(error),
        "hole.thread: the custom trapezoidal designation Tr10x2 needs its major diameter as \
         the thread nominal"
    );
    assert!(calls.lock().unwrap().is_empty());
    assert!(thread_circles(&app).is_empty());
}

#[test]
fn hole_trapezoidal_thread_works_for_the_point_and_face_forms() {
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
            ..custom_hole(8.0, 10.0, "Tr10x2")
        },
    )
    .expect("HOLE POINT ... THREAD Tr10x2");
    assert_eq!(calls.lock().unwrap().len(), 2, "extrude and subtract once");
    let circle_id = expect_thread_circle(&app, [0.75, 0.25, 1.0], 5.0);
    assert_eq!(outcome.objects, vec![ObjectId(BODY), ObjectId(circle_id.0)]);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "hole.thread" && diagnostic.message.contains("Ø10")));

    // FACE form: the circle centre takes the face centroid.
    let (mut app, mut session, calls) = face_fixture(vec![big_top_face()]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let outcome = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            thread_nominal: Some(10.0),
            thread_standard: Some("tr10X2".into()),
            ..face_hole(8.0, Some(0.5))
        },
    )
    .expect("HOLE FACE ... THREAD Tr10x2");
    assert!(!calls.lock().unwrap().is_empty());
    let circle_id = expect_thread_circle(&app, [10.0, 10.0, 1.0], 5.0);
    assert_eq!(outcome.objects, vec![ObjectId(BODY), ObjectId(circle_id.0)]);
}

#[test]
fn hole_trapezoidal_thread_keeps_standard_precedence_and_the_numeric_path() {
    // Table lookup runs first: M10x1.25 keeps its 8.8 tap drill, not 8.75.
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(&mut app, &mut session, custom_hole(8.8, 10.0, "M10x1.25"))
        .expect("standard M10x1.25 at its table tap drill 8.8");
    assert_eq!(calls.lock().unwrap().len(), 2);
    expect_thread_circle(&app, [0.5, 0.5, 1.0], 5.0);

    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let error = run_hole(&mut app, &mut session, custom_hole(8.75, 10.0, "M10x1.25"))
        .expect_err("the standard table tap drill, not major - pitch");
    assert!(refusal_text(error).starts_with("hole.thread_standard"));
    assert!(calls.lock().unwrap().is_empty());

    // Numeric THREAD <nominal> keeps its old path (no tap-drill check).
    let (mut app, mut session, _calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(&mut app, &mut session, numeric_hole(5.0, 10.0))
        .expect("numeric THREAD 10 on a diameter-5 hole has no tap-drill check");
    expect_thread_circle(&app, [0.5, 0.5, 1.0], 5.0);

    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let error = run_hole(&mut app, &mut session, numeric_hole(10.0, 10.0))
        .expect_err("numeric nominal equal to the hole diameter");
    assert!(refusal_text(error).starts_with("hole.thread_diameter"));
    assert!(calls.lock().unwrap().is_empty());
    assert!(thread_circles(&app).is_empty());
}
