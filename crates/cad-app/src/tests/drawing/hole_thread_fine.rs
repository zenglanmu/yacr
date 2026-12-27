//! `HOLE ... THREAD M3x0.35|M4x0.5|M5x0.5|M6x0.75|M8x1|M10x1.25|M12x1.25|
//! M14x1.5|M16x1.5|M18x1.5|M20x1.5` standard metric fine thread contracts, plus
//! the r163 unified inch UNC/UNF contracts (`1/4-20`..`5/8-11`, the same
//! `METRIC_THREADS`/`INCH_THREADS` host tables, tap-drill check and cosmetic
//! circle path).
//!
//! The host resolves the fine designation against the same `METRIC_THREADS`
//! table in `app_hole/thread.rs` as the coarse names, requires the main hole
//! `diameter` to equal the fine designation's tap-drill diameter within `1e-6`
//! (`hole.thread_standard` otherwise, before the nominal/diameter checks and
//! with zero writes), and keeps the cosmetic-circle path unchanged: radius
//! `nominal / 2`, `hole.thread` diagnostic carrying the nominal, one revision
//! and one undo. The real kernel is not linked here.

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

/// A payload for the explicit form with a standard metric fine thread.
fn fine_hole(diameter: f64, nominal: f64, name: &str) -> HoleInput {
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
        ..fine_hole(diameter, nominal, "M6")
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
fn hole_fine_thread_accepts_all_six_standards_at_their_tap_drill() {
    for (name, nominal, tap_drill) in [
        ("M6x0.75", 6.0, 5.2),
        ("M8x1", 8.0, 7.0),
        ("M10x1.25", 10.0, 8.8),
        ("M12x1.25", 12.0, 10.8),
        ("M16x1.5", 16.0, 14.5),
        ("M20x1.5", 20.0, 18.5),
    ] {
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let before_revision = revision(&app);
        let outcome = run_hole(&mut app, &mut session, fine_hole(tap_drill, nominal, name))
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
        assert!(
            thread.message.contains(&format!("Ø{nominal}")),
            "{name}: {}",
            thread.message
        );
        assert_eq!(
            thread.message,
            format!("cosmetic thread Ø{nominal} (construction circle) at the hole top"),
            "{name}"
        );
    }
}

#[test]
fn hole_fine_thread_refuses_the_wrong_tap_drill_with_zero_writes() {
    // The last case also pins the check order: diameter 9 > nominal 8 would be
    // `hole.thread_diameter`, but the tap-drill check runs first.
    for (diameter, name, nominal) in [
        ("6.8", "M8x1", 8.0),
        ("9", "M8x1", 8.0),
        ("5", "M6x0.75", 6.0),
        ("8.5", "M10x1.25", 10.0),
        ("10.2", "M12x1.25", 12.0),
        ("14", "M16x1.5", 16.0),
        ("17.5", "M20x1.5", 20.0),
    ] {
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let before_revision = revision(&app);
        let before_entities = entity_count(&app);
        let error = run_hole(
            &mut app,
            &mut session,
            fine_hole(diameter.parse().unwrap(), nominal, name),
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
    let error = run_hole(&mut app, &mut session, fine_hole(6.8, 8.0, "M8x1"))
        .expect_err("M8x1 at diameter 6.8");
    assert_eq!(
        refusal_text(error),
        "hole.thread_standard: M8x1 needs the 7.00 tap-drill hole diameter, got 6.80"
    );
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn hole_fine_thread_works_for_the_point_form_and_cbore() {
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
            ..fine_hole(8.8, 10.0, "M10x1.25")
        },
    )
    .expect("HOLE POINT ... THREAD M10x1.25");
    assert_eq!(calls.lock().unwrap().len(), 2, "extrude and subtract once");
    let circle_id = expect_thread_circle(&app, [0.75, 0.25, 1.0], 5.0);
    assert_eq!(outcome.objects, vec![ObjectId(BODY), ObjectId(circle_id.0)]);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "hole.thread" && diagnostic.message.contains("Ø10")));

    // CBORE on the explicit form: the counterbore mouth does not replace the
    // fine tap-drill diameter check, and the circle still uses the nominal 8.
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
            ..fine_hole(7.0, 8.0, "M8x1")
        },
    )
    .expect("HOLE ... CBORE 12 0.2 THREAD M8x1");
    assert_eq!(calls.lock().unwrap().len(), 4, "counterbore then main hole");
    let circle_id = expect_thread_circle(&app, [0.5, 0.5, 1.0], 4.0);
    assert_eq!(outcome.objects, vec![ObjectId(BODY), ObjectId(circle_id.0)]);
}

#[test]
fn hole_fine_thread_leaves_the_numeric_and_coarse_paths_unchanged() {
    // A coarse standard still resolves through the same table.
    let (mut app, mut session, _calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(&mut app, &mut session, fine_hole(5.0, 6.0, "M6")).expect("coarse THREAD M6");
    expect_thread_circle(&app, [0.5, 0.5, 1.0], 3.0);

    // A numeric THREAD <nominal> keeps the old path: no tap-drill check.
    let (mut app, mut session, _calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(&mut app, &mut session, numeric_hole(4.0, 6.0))
        .expect("numeric THREAD 6 on a diameter-4 hole has no tap-drill check");
    expect_thread_circle(&app, [0.5, 0.5, 1.0], 3.0);

    // A directly built payload with a damaged or absent pitch is `hole.thread`
    // (a well-formed custom metric `M<major>x<pitch>` is resolved separately).
    for name in ["M8x", "M7", "M7x8", "M7x0"] {
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let before = revision(&app);
        let error = run_hole(
            &mut app,
            &mut session,
            HoleInput {
                thread_standard: Some(name.to_string()),
                ..fine_hole(7.0, 8.0, "M8x1")
            },
        )
        .expect_err("an unknown fine designation");
        let text = refusal_text(error);
        assert!(text.starts_with("hole.thread"), "{name}: {text}");
        assert_eq!(revision(&app), before, "{name}: no revision");
        assert!(calls.lock().unwrap().is_empty(), "{name}: no kernel call");
        assert!(thread_circles(&app).is_empty(), "{name}: no circle");
    }
}

#[test]
fn hole_extra_fine_thread_accepts_all_five_new_standards_at_their_tap_drill() {
    for (name, nominal, tap_drill) in [
        ("M3x0.35", 3.0, 2.7),
        ("M4x0.5", 4.0, 3.5),
        ("M5x0.5", 5.0, 4.5),
        ("M14x1.5", 14.0, 12.5),
        ("M18x1.5", 18.0, 16.5),
    ] {
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let before_revision = revision(&app);
        let outcome = run_hole(&mut app, &mut session, fine_hole(tap_drill, nominal, name))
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
    }
}

#[test]
fn hole_extra_fine_thread_refuses_the_wrong_tap_drill_with_zero_writes() {
    for (diameter, name, nominal) in [
        ("2.5", "M3x0.35", 3.0),
        ("3.3", "M4x0.5", 4.0),
        ("4.2", "M5x0.5", 5.0),
        ("14", "M14x1.5", 14.0),
        ("17.5", "M18x1.5", 18.0),
    ] {
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let before_revision = revision(&app);
        let before_entities = entity_count(&app);
        let error = run_hole(
            &mut app,
            &mut session,
            fine_hole(diameter.parse().unwrap(), nominal, name),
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
    let error = run_hole(&mut app, &mut session, fine_hole(2.5, 3.0, "M3x0.35"))
        .expect_err("M3x0.35 at diameter 2.5");
    assert_eq!(
        refusal_text(error),
        "hole.thread_standard: M3x0.35 needs the 2.70 tap-drill hole diameter, got 2.50"
    );
    assert!(calls.lock().unwrap().is_empty());
    assert!(thread_circles(&app).is_empty());
}

#[test]
fn hole_inch_thread_accepts_all_ten_standards_at_their_tap_drill() {
    for (name, nominal, tap_drill) in [
        ("1/4-20", 6.35, 5.1054),
        ("1/4-28", 6.35, 5.4102),
        ("5/16-18", 7.9375, 6.5278),
        ("5/16-24", 7.9375, 6.9088),
        ("3/8-16", 9.525, 7.9375),
        ("3/8-24", 9.525, 8.4328),
        ("7/16-14", 11.1125, 9.921875),
        ("1/2-13", 12.7, 10.715625),
        ("1/2-20", 12.7, 11.509375),
        ("5/8-11", 15.875, 13.49375),
    ] {
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let before_revision = revision(&app);
        let outcome = run_hole(&mut app, &mut session, fine_hole(tap_drill, nominal, name))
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
    }
}

#[test]
fn hole_inch_thread_refuses_the_wrong_tap_drill_with_zero_writes() {
    for (diameter, name, nominal) in [
        ("5", "1/4-20", 6.35),
        ("5.2", "1/4-28", 6.35),
        ("6.35", "5/16-18", 7.9375),
        ("6.8", "5/16-24", 7.9375),
        ("8", "3/8-16", 9.525),
        ("8.3", "3/8-24", 9.525),
        ("10", "7/16-14", 11.1125),
        ("10.5", "1/2-13", 12.7),
        ("11", "1/2-20", 12.7),
        ("13", "5/8-11", 15.875),
    ] {
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let before_revision = revision(&app);
        let before_entities = entity_count(&app);
        let error = run_hole(
            &mut app,
            &mut session,
            fine_hole(diameter.parse().unwrap(), nominal, name),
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
    let error = run_hole(&mut app, &mut session, fine_hole(5.0, 6.35, "1/4-20"))
        .expect_err("1/4-20 at diameter 5.0");
    assert_eq!(
        refusal_text(error),
        "hole.thread_standard: 1/4-20 needs the 5.11 tap-drill hole diameter, got 5.00"
    );
    assert!(calls.lock().unwrap().is_empty());
    assert!(thread_circles(&app).is_empty());
}

#[test]
fn hole_inch_thread_tolerance_unknown_names_and_nominal_check() {
    // Within 1e-6 the tap-drill diameter matches; outside it refuses.
    let (mut app, mut session, _calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(
        &mut app,
        &mut session,
        fine_hole(5.1054 + 5e-7, 6.35, "1/4-20"),
    )
    .expect("within the 1e-6 tolerance");
    expect_thread_circle(&app, [0.5, 0.5, 1.0], 3.175);

    // A directly built designation with surrounding spaces resolves like the
    // metric table.
    let (mut app, mut session, _calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(
        &mut app,
        &mut session,
        fine_hole(13.49375, 15.875, " 5/8-11 "),
    )
    .expect("trimmed inch designation");
    expect_thread_circle(&app, [0.5, 0.5, 1.0], 7.9375);

    for (diameter, name, nominal) in [
        (5.1054 + 1e-5, "1/4-20", 6.35),
        (5.0, "1/4-32", 6.35),
        (5.0, "1/4-20UNC", 6.35),
        (5.0, "#12-24", 6.35),
        (5.0, "1/4", 6.35),
        (5.0, "1/4x20", 6.35),
        (8.0, "5/8-10", 15.875),
        (8.0, "3/16-20", 9.525),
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
                ..fine_hole(diameter, nominal, "1/4-20")
            },
        )
        .expect_err("an invalid inch standard thread payload");
        let expected = if name == "1/4-20" {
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
            thread_nominal: Some(5.1054),
            ..fine_hole(5.1054, 6.35, "1/4-20")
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
            ..fine_hole(5.1054, 6.35, "1/4-20")
        },
    )
    .expect_err("non-finite nominal");
    assert!(refusal_text(error).starts_with("hole.thread"));
    assert!(calls.lock().unwrap().is_empty());
    assert!(thread_circles(&app).is_empty());
}

#[test]
fn hole_inch_thread_works_for_the_point_form_and_cbore() {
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
            ..fine_hole(5.1054, 6.35, "1/4-20")
        },
    )
    .expect("HOLE POINT ... THREAD 1/4-20");
    assert_eq!(calls.lock().unwrap().len(), 2, "extrude and subtract once");
    let circle_id = expect_thread_circle(&app, [0.75, 0.25, 1.0], 3.175);
    assert_eq!(outcome.objects, vec![ObjectId(BODY), ObjectId(circle_id.0)]);

    // CBORE: the wider mouth does not replace the inch tap-drill check and
    // the circle still uses the inch nominal 6.35.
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
            ..fine_hole(5.1054, 6.35, "1/4-20")
        },
    )
    .expect("HOLE ... CBORE 12 0.2 THREAD 1/4-20");
    assert_eq!(calls.lock().unwrap().len(), 4, "counterbore then main hole");
    let circle_id = expect_thread_circle(&app, [0.5, 0.5, 1.0], 3.175);
    assert_eq!(outcome.objects, vec![ObjectId(BODY), ObjectId(circle_id.0)]);
}
