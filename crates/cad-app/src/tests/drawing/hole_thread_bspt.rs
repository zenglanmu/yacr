//! `HOLE ... THREAD R1/8|R1/4|R3/8|R1/2|R3/4|R1|R1-1/4|R1-1/2|R2` BSPT
//! (ISO 7-1 / BS 21) taper pipe thread contracts (r267).
//!
//! The nine taper pipe designations resolve case-insensitively (`R`/`r`; only
//! the canonical slash/hyphen spelling is accepted), require the main hole
//! `diameter` to equal their tap-drill diameter within `1e-6`
//! (`hole.thread_standard` otherwise, zero writes, no kernel call), and append
//! the cosmetic construction circle of radius `nominal / 2`. The BSPP `G` and
//! BSPT `R` tables stay separate (`G1/2` needs 19.0 while `R1/2` needs 18.5).
//! Unknown pipe spellings (`R1/16`, `R1/2x`, `R`, `R1.1/4`, `R1/2-14`, ...) are
//! `hole.thread` and never fall through to the custom `M`/`Tr` parsers. The
//! real kernel is not linked here (fake modeler).

use super::*;
use cad_domain::SemanticGeometry;

use super::extrude_profile::refusal_text;
use super::hole::{hole_fixture, run_hole, select, stored_shell_id, BODY};

/// Table order mirrors `crates/cad-app/src/app_hole/thread.rs`: `(name,
/// nominal (major outside) mm, tap-drill mm)`, 9 BSPT taper pipe rows.
const BSPT: [(&str, f64, f64); 9] = [
    ("R1/8", 9.728, 8.6),
    ("R1/4", 13.157, 11.5),
    ("R3/8", 16.662, 15.0),
    ("R1/2", 20.955, 18.5),
    ("R3/4", 26.441, 24.0),
    ("R1", 33.249, 30.25),
    ("R1-1/4", 41.91, 39.0),
    ("R1-1/2", 47.803, 45.0),
    ("R2", 59.614, 56.5),
];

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

/// Assert the one appended construction circle at the unit-box hole top and
/// return its entity id.
fn expect_thread_circle(app: &Application, radius: f64) -> EntityId {
    let circles = thread_circles(app);
    assert_eq!(circles.len(), 1, "exactly one cosmetic thread circle");
    let circle = &circles[0];
    let SemanticGeometry::Circle {
        center,
        normal,
        radius: actual_radius,
    } = &circle.geometry
    else {
        unreachable!("thread_circles only returns CIRCLE rows");
    };
    assert_eq!(circle.object.type_key, "AcDbCircle");
    assert_eq!(circle.layer, LayerId(0));
    assert_eq!(circle.space, SpaceId::Model);
    assert!((center.x - 0.5).abs() <= 1e-9, "x: {center:?}");
    assert!((center.y - 0.5).abs() <= 1e-9, "y: {center:?}");
    assert!((center.z - 1.0).abs() <= 1e-9, "z: {center:?}");
    assert!(
        normal.x.abs() <= 1e-9 && normal.y.abs() <= 1e-9 && (normal.z - 1.0).abs() <= 1e-9,
        "normal: {normal:?}"
    );
    assert!(
        (actual_radius - radius).abs() <= 1e-9,
        "radius: {actual_radius} vs {radius}"
    );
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
fn all_nine_bspt_pipe_threads_accept_their_tap_drill_and_append_the_nominal_circle() {
    for (name, nominal, tap_drill) in BSPT {
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let before_revision = revision(&app);
        let outcome = run_hole(
            &mut app,
            &mut session,
            standard_hole(tap_drill, nominal, name),
        )
        .unwrap_or_else(|error| panic!("{name} at tap drill {tap_drill}: {error:?}"));
        assert_eq!(
            revision(&app).0,
            before_revision.0 + 1,
            "{name}: one revision"
        );
        assert_eq!(stored_shell_id(&app), 7, "{name}: the cut result is stored");
        assert!(!calls.lock().unwrap().is_empty(), "{name}: kernel calls");
        let circle_id = expect_thread_circle(&app, nominal / 2.0);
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
fn bspt_pipe_threads_refuse_the_wrong_tap_drill_with_zero_writes() {
    for (name, nominal, tap_drill) in BSPT {
        let wrong = tap_drill + 1e-5;
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let before_revision = revision(&app);
        let before_entities = entity_count(&app);
        let error = run_hole(&mut app, &mut session, standard_hole(wrong, nominal, name))
            .expect_err("a wrong tap-drill diameter");
        let text = refusal_text(error);
        assert!(
            text.starts_with("hole.thread_standard"),
            "{name} d={wrong}: {text}"
        );
        assert!(text.contains(name), "{name}: canonical name: {text}");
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

    // The canonical R1/2 refusal names the exact 18.50 tap drill.
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let error = run_hole(&mut app, &mut session, standard_hole(19.0, 20.955, "R1/2"))
        .expect_err("R1/2 at diameter 19.0");
    assert_eq!(
        refusal_text(error),
        "hole.thread_standard: R1/2 needs the 18.50 tap-drill hole diameter, got 19.00"
    );
    assert!(calls.lock().unwrap().is_empty());
    assert!(thread_circles(&app).is_empty());
}

#[test]
fn bspt_pipe_names_are_case_insensitive_and_report_the_canonical_name() {
    for (payload, canonical, nominal, tap_drill) in [
        ("r1/8", "R1/8", 9.728, 8.6),
        ("R1/4", "R1/4", 13.157, 11.5),
        (" r3/8 ", "R3/8", 16.662, 15.0),
        (" R1/2 ", "R1/2", 20.955, 18.5),
        ("r3/4", "R3/4", 26.441, 24.0),
        ("r1", "R1", 33.249, 30.25),
        ("r1-1/4", "R1-1/4", 41.91, 39.0),
        ("R1-1/2", "R1-1/2", 47.803, 45.0),
        ("r2", "R2", 59.614, 56.5),
    ] {
        let (mut app, mut session, _calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        run_hole(
            &mut app,
            &mut session,
            standard_hole(tap_drill, nominal, payload),
        )
        .unwrap_or_else(|error| panic!("{payload} at tap drill {tap_drill}: {error:?}"));
        expect_thread_circle(&app, nominal / 2.0);

        // A wrong drill still reports the canonical designation, not the input
        // spelling (`r1/2` -> `R1/2`, `r1-1/4` -> `R1-1/4`).
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let wrong = nominal - 0.5;
        let error = run_hole(
            &mut app,
            &mut session,
            standard_hole(wrong, nominal, payload),
        )
        .expect_err("a wrong tap-drill diameter");
        assert_eq!(
            refusal_text(error),
            format!(
                "hole.thread_standard: {canonical} needs the {tap_drill:.2} tap-drill hole \
                 diameter, got {wrong:.2}"
            ),
            "{payload}"
        );
        assert!(
            calls.lock().unwrap().is_empty(),
            "{payload}: no kernel call"
        );
        assert!(thread_circles(&app).is_empty(), "{payload}: no circle");
    }
}

#[test]
fn bspt_pipe_tap_drill_tolerance_is_one_micrometre() {
    let (mut app, mut session, _calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(
        &mut app,
        &mut session,
        standard_hole(18.5 + 5e-7, 20.955, "R1/2"),
    )
    .expect("within the 1e-6 tolerance");
    expect_thread_circle(&app, 20.955 / 2.0);

    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let before = revision(&app);
    let error = run_hole(
        &mut app,
        &mut session,
        standard_hole(18.5 + 2e-6, 20.955, "R1/2"),
    )
    .expect_err("outside the 1e-6 tolerance");
    assert!(refusal_text(error).starts_with("hole.thread_standard"));
    assert_eq!(revision(&app), before);
    assert!(calls.lock().unwrap().is_empty());
    assert!(thread_circles(&app).is_empty());
}

#[test]
fn bspt_pipe_unknown_names_are_hole_thread_refusals_and_never_enter_custom_parsers() {
    for name in [
        "R1/16", "R1/2x", "R", "R1.1/4", "R1/2-14", "r1/16", "Rx1", "R1/2x1",
    ] {
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let before_revision = revision(&app);
        let before_entities = entity_count(&app);
        let error = run_hole(&mut app, &mut session, standard_hole(18.5, 20.0, name))
            .expect_err("an unlisted taper pipe designation");
        let text = refusal_text(error);
        assert!(text.starts_with("hole.thread:"), "{name}: {text}");
        assert!(
            text.contains("unknown thread designation"),
            "{name}: {text}"
        );
        assert!(text.contains("R1/8"), "{name}: {text}");
        assert!(text.contains("R1-1/2"), "{name}: {text}");
        assert!(text.contains("R2"), "{name}: {text}");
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
}

#[test]
fn bspp_g1_2_keeps_19_mm_and_bspt_r1_2_keeps_18_5_mm() {
    // G1/2 (BSPP) still needs 19.0 and keeps its own table entry.
    let (mut app, mut session, _calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(&mut app, &mut session, standard_hole(19.0, 20.955, "G1/2"))
        .expect("G1/2 at 19.0");
    expect_thread_circle(&app, 20.955 / 2.0);

    // R1/2 (BSPT) needs 18.5; the G tap drill is refused with the R message.
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let error = run_hole(&mut app, &mut session, standard_hole(19.0, 20.955, "R1/2"))
        .expect_err("R1/2 at the G1/2 tap drill");
    assert_eq!(
        refusal_text(error),
        "hole.thread_standard: R1/2 needs the 18.50 tap-drill hole diameter, got 19.00"
    );
    assert!(calls.lock().unwrap().is_empty());
    assert!(thread_circles(&app).is_empty());

    let (mut app, mut session, _calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(&mut app, &mut session, standard_hole(18.5, 20.955, "R1/2"))
        .expect("R1/2 at 18.5");
    expect_thread_circle(&app, 20.955 / 2.0);
}
