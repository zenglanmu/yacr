//! `HOLE ... THREAD #4-40|#6-32|#8-32|#10-24|#10-32` numbered unified inch
//! thread contracts (r201): the five `#`-prefixed designations resolve through
//! the same `INCH_THREADS` host table in `app_hole/thread.rs`, require the main
//! hole `diameter` to equal the standard tap-drill diameter within `1e-6`
//! (`hole.thread_standard` otherwise, before the nominal/diameter checks and
//! with zero writes), and append the cosmetic construction circle of radius
//! `nominal / 2` with the `hole.thread` diagnostic. The real kernel is not
//! linked here.

use super::*;
use cad_domain::{Point3, SemanticGeometry};

use super::extrude_profile::{exact_target, refusal_text};
use super::hole::{hole_fixture, hole_fixture_with, run_hole, select, stored_shell_id, BODY};

const POINT_ID: u128 = 1651;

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

fn approx(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() <= 1e-9
}

/// Assert the one appended cosmetic circle and return its entity id.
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

/// A payload for the explicit form with a numbered unified inch thread.
fn sharp_hole(diameter: f64, nominal: f64, name: &str) -> HoleInput {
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

#[test]
fn hole_sharp_thread_accepts_all_five_standards_at_their_tap_drill() {
    for (name, nominal, tap_drill) in [
        ("#4-40", 2.8448, 2.2606),
        ("#6-32", 3.5052, 2.7051),
        ("#8-32", 4.1656, 3.4544),
        ("#10-24", 4.826, 3.7973),
        ("#10-32", 4.826, 4.0386),
    ] {
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let before_revision = revision(&app);
        let outcome = run_hole(&mut app, &mut session, sharp_hole(tap_drill, nominal, name))
            .unwrap_or_else(|error| panic!("{name} at tap drill {tap_drill}: {error:?}"));
        assert_eq!(
            revision(&app).0,
            before_revision.0 + 1,
            "{name}: one revision"
        );
        assert_eq!(stored_shell_id(&app), 7, "{name}: the cut result is stored");
        assert!(!calls.lock().unwrap().is_empty(), "{name}: kernel calls");
        let circle_id = expect_thread_circle(&app, [0.5, 0.5, 1.0], nominal / 2.0);
        assert_eq!(
            outcome.objects,
            vec![ObjectId(BODY), ObjectId(circle_id.0)],
            "{name}: the outcome carries the replaced body and the circle"
        );
        let thread = outcome
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "hole.thread")
            .unwrap_or_else(|| panic!("{name}: a hole.thread diagnostic"));
        assert_eq!(thread.object, Some(ObjectId(circle_id.0)), "{name}");
        assert_eq!(
            thread.message,
            format!("cosmetic thread Ø{nominal} (construction circle) at the hole top"),
            "{name}"
        );
        assert!(
            outcome
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "hole.applied"),
            "{name}: the existing hole.applied diagnostic"
        );
    }
}

#[test]
fn hole_sharp_thread_refuses_the_wrong_tap_drill_with_zero_writes() {
    // The last case pins the check order: diameter 2.9 > nominal 2.8448 would
    // be `hole.thread_diameter`, but the tap-drill check runs first.
    for (diameter, name, nominal) in [
        ("2.8448", "#4-40", 2.8448),
        ("3.5052", "#6-32", 3.5052),
        ("4.1656", "#8-32", 4.1656),
        ("4.826", "#10-24", 4.826),
        ("4.826", "#10-32", 4.826),
        ("2.9", "#4-40", 2.8448),
        ("2.2606", "#6-32", 3.5052),
        ("4.0386", "#10-24", 4.826),
        ("3.7973", "#10-32", 4.826),
    ] {
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let before_revision = revision(&app);
        let before_entities = entity_count(&app);
        let error = run_hole(
            &mut app,
            &mut session,
            sharp_hole(diameter.parse().unwrap(), nominal, name),
        )
        .expect_err("a wrong tap-drill diameter");
        let text = refusal_text(error);
        assert!(
            text.starts_with("hole.thread_standard"),
            "{name} d={diameter}: {text}"
        );
        assert_eq!(revision(&app), before_revision, "{name}: no revision");
        assert_eq!(
            entity_count(&app),
            before_entities,
            "{name}: no entity written"
        );
        assert!(!app.can_undo(&DocumentId(1)), "{name}: no undo");
        assert!(calls.lock().unwrap().is_empty(), "{name}: no kernel call");
        assert!(thread_circles(&app).is_empty(), "{name}: no circle");
    }

    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let error = run_hole(&mut app, &mut session, sharp_hole(2.8448, 2.8448, "#4-40"))
        .expect_err("#4-40 at the major diameter");
    assert_eq!(
        refusal_text(error),
        "hole.thread_standard: #4-40 needs the 2.26 tap-drill hole diameter, got 2.84"
    );
    assert!(calls.lock().unwrap().is_empty());
    assert!(thread_circles(&app).is_empty());
}

#[test]
fn hole_sharp_thread_tolerance_case_and_unknown_names() {
    // Within 1e-6 the tap-drill diameter matches; outside it refuses.
    let (mut app, mut session, _calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(
        &mut app,
        &mut session,
        sharp_hole(2.2606 + 5e-7, 2.8448, "#4-40"),
    )
    .expect("within the 1e-6 tolerance");
    expect_thread_circle(&app, [0.5, 0.5, 1.0], 1.4224);

    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let before = revision(&app);
    let error = run_hole(
        &mut app,
        &mut session,
        sharp_hole(4.0386 + 2e-6, 4.826, "#10-32"),
    )
    .expect_err("outside the 1e-6 tolerance");
    assert!(refusal_text(error).starts_with("hole.thread_standard"));
    assert_eq!(revision(&app), before);
    assert!(calls.lock().unwrap().is_empty());
    assert!(thread_circles(&app).is_empty());

    // A directly built designation with surrounding spaces resolves like the
    // other tables (the name lookup trims).
    let (mut app, mut session, _calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(
        &mut app,
        &mut session,
        sharp_hole(4.0386, 4.826, " #10-32 "),
    )
    .expect("trimmed sharp designation");
    expect_thread_circle(&app, [0.5, 0.5, 1.0], 2.413);

    for (diameter, name, nominal) in [
        (2.2606 + 1e-5, "#4-40", 2.8448),
        (3.4544, "#12-24", 4.1656),
        (3.4544, "#4-40x", 2.8448),
        (3.4544, "#5-40", 3.5052),
        (3.4544, "#10-24UNC", 4.826),
        (3.4544, "4-40", 2.8448),
        (2.7051, "#6-32-", 3.5052),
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
                ..sharp_hole(diameter, nominal, "#4-40")
            },
        )
        .expect_err("an invalid sharp standard thread payload");
        let expected = if name == "#4-40" {
            "hole.thread_standard"
        } else {
            "hole.thread"
        };
        let text = refusal_text(error);
        assert!(text.starts_with(expected), "{name} d={diameter}: {text}");
        assert_eq!(revision(&app), before, "{name}: no revision");
        assert!(!app.can_undo(&DocumentId(1)), "{name}: no undo");
        assert!(calls.lock().unwrap().is_empty(), "{name}: no kernel call");
        assert!(thread_circles(&app).is_empty(), "{name}: no circle");
    }

    // A standard-name payload still runs the nominal checks after the
    // tap-drill check: the matching tap drill with a nominal equal to it is
    // `hole.thread_diameter`, and a non-finite nominal is `hole.thread`.
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let error = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            thread_nominal: Some(2.2606),
            ..sharp_hole(2.2606, 2.8448, "#4-40")
        },
    )
    .expect_err("nominal equal to the hole diameter");
    assert!(refusal_text(error).starts_with("hole.thread_diameter"));
    assert!(calls.lock().unwrap().is_empty());
    assert!(thread_circles(&app).is_empty());

    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let error = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            thread_nominal: Some(f64::NAN),
            ..sharp_hole(2.2606, 2.8448, "#4-40")
        },
    )
    .expect_err("non-finite nominal");
    assert!(refusal_text(error).starts_with("hole.thread"));
    assert!(calls.lock().unwrap().is_empty());
    assert!(thread_circles(&app).is_empty());
}

#[test]
fn hole_sharp_thread_leaves_the_numeric_and_metric_paths_unchanged() {
    // A numeric THREAD <nominal> keeps the old path: no tap-drill check.
    let (mut app, mut session, _calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(
        &mut app,
        &mut session,
        HoleInput {
            thread_nominal: Some(6.0),
            thread_standard: None,
            ..sharp_hole(4.0, 6.0, "#4-40")
        },
    )
    .expect("numeric THREAD 6 on a diameter-4 hole has no tap-drill check");
    expect_thread_circle(&app, [0.5, 0.5, 1.0], 3.0);

    // A metric standard still resolves through the same validation path.
    let (mut app, mut session, _calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(&mut app, &mut session, sharp_hole(5.0, 6.0, "M6")).expect("metric THREAD M6");
    expect_thread_circle(&app, [0.5, 0.5, 1.0], 3.0);
}

#[test]
fn hole_sharp_thread_works_for_the_point_form_and_cbore() {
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
            ..sharp_hole(3.4544, 4.1656, "#8-32")
        },
    )
    .expect("HOLE POINT ... THREAD #8-32");
    assert_eq!(calls.lock().unwrap().len(), 2, "extrude and subtract once");
    let circle_id = expect_thread_circle(&app, [0.75, 0.25, 1.0], 2.0828);
    assert_eq!(outcome.objects, vec![ObjectId(BODY), ObjectId(circle_id.0)]);

    // CBORE on the explicit form: the counterbore mouth does not replace the
    // sharp tap-drill diameter check and the circle still uses the nominal.
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let outcome = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            depth: Some(2.0),
            counterbore: Some(HoleCounterbore {
                diameter: 12.0,
                depth: 0.2,
            }),
            ..sharp_hole(4.0386, 4.826, "#10-32")
        },
    )
    .expect("HOLE ... CBORE 12 0.2 THREAD #10-32");
    assert_eq!(calls.lock().unwrap().len(), 4, "counterbore then main hole");
    let circle_id = expect_thread_circle(&app, [0.5, 0.5, 1.0], 2.413);
    assert_eq!(outcome.objects, vec![ObjectId(BODY), ObjectId(circle_id.0)]);
}
