//! `HOLE ... THREAD <standard>` extended standard-thread table contracts (r184,
//! extended by r201, r266, r267, r268): all 76 standard designations (26 ISO
//! metric coarse/fine, 23 unified inch UNC/UNF, 9 BSPP parallel pipe, 9 BSPT
//! taper pipe and 9 NPT taper pipe) resolve case-insensitively, require the
//! main hole diameter to equal their tap-drill diameter within `1e-6`
//! (`hole.thread_standard` otherwise, zero writes, no kernel call), and append
//! the cosmetic construction circle of radius `nominal / 2`. The r184 additions
//! are `M24`, `M24x2`, `M30`, `M30x2`, `M36`, `M36x3`, `3/4-10`, `3/4-16`,
//! `7/8-9`, `7/8-14`, `1-8`, `1-12`, `1-1/4-7` and `1-1/4-12`; the r201
//! additions are the numbered `#4-40`, `#6-32`, `#8-32`, `#10-24` and `#10-32`;
//! the r266 additions are the BSPP parallel pipe `G1/8`..`G2`, the r267
//! additions are the BSPT taper pipe `R1/8`..`R2`, and the r268 additions are
//! the NPT taper pipe `NPT1/8`..`NPT2`.
//! The real kernel is not linked here (fake modeler).

use super::*;
use cad_domain::SemanticGeometry;

use super::extrude_profile::refusal_text;
use super::hole::{hole_fixture, run_hole, select, stored_shell_id, BODY};

/// Table order mirrors `crates/cad-app/src/app_hole/thread.rs`:
/// `(name, nominal mm, tap-drill mm)`, 26 ISO metric first.
const METRIC: [(&str, f64, f64); 26] = [
    ("M3", 3.0, 2.5),
    ("M3x0.35", 3.0, 2.7),
    ("M4", 4.0, 3.3),
    ("M4x0.5", 4.0, 3.5),
    ("M5", 5.0, 4.2),
    ("M5x0.5", 5.0, 4.5),
    ("M6", 6.0, 5.0),
    ("M6x0.75", 6.0, 5.2),
    ("M8", 8.0, 6.8),
    ("M8x1", 8.0, 7.0),
    ("M10", 10.0, 8.5),
    ("M10x1.25", 10.0, 8.8),
    ("M12", 12.0, 10.2),
    ("M12x1.25", 12.0, 10.8),
    ("M14x1.5", 14.0, 12.5),
    ("M16", 16.0, 14.0),
    ("M16x1.5", 16.0, 14.5),
    ("M18x1.5", 18.0, 16.5),
    ("M20", 20.0, 17.5),
    ("M20x1.5", 20.0, 18.5),
    ("M24", 24.0, 21.0),
    ("M24x2", 24.0, 22.0),
    ("M30", 30.0, 26.5),
    ("M30x2", 30.0, 28.0),
    ("M36", 36.0, 32.0),
    ("M36x3", 36.0, 33.0),
];

/// The 23 unified inch UNC/UNF designations in table order.
const INCH: [(&str, f64, f64); 23] = [
    ("#4-40", 2.8448, 2.2606),
    ("#6-32", 3.5052, 2.7051),
    ("#8-32", 4.1656, 3.4544),
    ("#10-24", 4.826, 3.7973),
    ("#10-32", 4.826, 4.0386),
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
    ("3/4-10", 19.05, 16.66875),
    ("3/4-16", 19.05, 17.859375),
    ("7/8-9", 22.225, 19.446875),
    ("7/8-14", 22.225, 20.6375),
    ("1-8", 25.4, 22.225),
    ("1-12", 25.4, 23.415625),
    ("1-1/4-7", 31.75, 28.178125),
    ("1-1/4-12", 31.75, 29.765625),
];

/// The 9 BSPP (ISO 228) parallel pipe designations in table order.
const PIPE: [(&str, f64, f64); 9] = [
    ("G1/8", 9.728, 8.8),
    ("G1/4", 13.157, 11.8),
    ("G3/8", 16.662, 15.25),
    ("G1/2", 20.955, 19.0),
    ("G3/4", 26.441, 24.5),
    ("G1", 33.249, 30.75),
    ("G1-1/4", 41.91, 39.0),
    ("G1-1/2", 47.803, 44.0),
    ("G2", 59.614, 56.0),
];

/// The 9 BSPT (ISO 7-1 / BS 21) taper pipe designations in table order.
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

/// The 9 NPT (ASME B1.20.1) taper pipe designations in table order.
const NPT: [(&str, f64, f64); 9] = [
    ("NPT1/8", 10.287, 8.334),
    ("NPT1/4", 13.716, 11.113),
    ("NPT3/8", 17.145, 14.684),
    ("NPT1/2", 21.336, 18.259),
    ("NPT3/4", 26.670, 23.416),
    ("NPT1", 33.401, 29.369),
    ("NPT1-1/4", 42.164, 38.1),
    ("NPT1-1/2", 48.260, 44.45),
    ("NPT2", 60.325, 56.356),
];

const NEW_METRIC: [(&str, f64, f64); 6] = [
    ("M24", 24.0, 21.0),
    ("M24x2", 24.0, 22.0),
    ("M30", 30.0, 26.5),
    ("M30x2", 30.0, 28.0),
    ("M36", 36.0, 32.0),
    ("M36x3", 36.0, 33.0),
];

const NEW_INCH: [(&str, f64, f64); 8] = [
    ("3/4-10", 19.05, 16.66875),
    ("3/4-16", 19.05, 17.859375),
    ("7/8-9", 22.225, 19.446875),
    ("7/8-14", 22.225, 20.6375),
    ("1-8", 25.4, 22.225),
    ("1-12", 25.4, 23.415625),
    ("1-1/4-7", 31.75, 28.178125),
    ("1-1/4-12", 31.75, 29.765625),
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
fn all_seventy_six_standard_threads_accept_their_tap_drill_and_append_the_nominal_circle() {
    for (name, nominal, tap_drill) in METRIC
        .into_iter()
        .chain(INCH)
        .chain(PIPE)
        .chain(BSPT)
        .chain(NPT)
    {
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
fn all_seventy_six_standard_threads_refuse_a_wrong_tap_drill_outside_the_tolerance() {
    for (name, nominal, tap_drill) in METRIC
        .into_iter()
        .chain(INCH)
        .chain(PIPE)
        .chain(BSPT)
        .chain(NPT)
    {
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
}

#[test]
fn new_standards_are_case_insensitive_and_report_the_canonical_name() {
    for (payload, canonical, nominal, tap_drill) in [
        ("m24", "M24", 24.0, 21.0),
        ("M24X2", "M24x2", 24.0, 22.0),
        (" m30 ", "M30", 30.0, 26.5),
        ("M30x2", "M30x2", 30.0, 28.0),
        ("m36", "M36", 36.0, 32.0),
        ("M36X3", "M36x3", 36.0, 33.0),
        (" 3/4-10 ", "3/4-10", 19.05, 16.66875),
        ("3/4-16", "3/4-16", 19.05, 17.859375),
        ("7/8-9", "7/8-9", 22.225, 19.446875),
        ("7/8-14", "7/8-14", 22.225, 20.6375),
        ("1-8", "1-8", 25.4, 22.225),
        ("1-12", "1-12", 25.4, 23.415625),
        ("1-1/4-7", "1-1/4-7", 31.75, 28.178125),
        ("1-1/4-12", "1-1/4-12", 31.75, 29.765625),
        (" g1/8 ", "G1/8", 9.728, 8.8),
        ("G1/4", "G1/4", 13.157, 11.8),
        ("g3/8", "G3/8", 16.662, 15.25),
        ("g1/2", "G1/2", 20.955, 19.0),
        ("G3/4", "G3/4", 26.441, 24.5),
        ("g1", "G1", 33.249, 30.75),
        ("G1-1/4", "G1-1/4", 41.91, 39.0),
        ("g1-1/2", "G1-1/2", 47.803, 44.0),
        ("G2", "G2", 59.614, 56.0),
        (" r1/8 ", "R1/8", 9.728, 8.6),
        ("R1/4", "R1/4", 13.157, 11.5),
        ("r3/8", "R3/8", 16.662, 15.0),
        ("r1/2", "R1/2", 20.955, 18.5),
        ("R3/4", "R3/4", 26.441, 24.0),
        ("r1", "R1", 33.249, 30.25),
        ("R1-1/4", "R1-1/4", 41.91, 39.0),
        ("r1-1/2", "R1-1/2", 47.803, 45.0),
        ("R2", "R2", 59.614, 56.5),
        (" npt1/8 ", "NPT1/8", 10.287, 8.334),
        ("NPT1/4", "NPT1/4", 13.716, 11.113),
        ("npt3/8", "NPT3/8", 17.145, 14.684),
        ("npT1/2", "NPT1/2", 21.336, 18.259),
        ("Npt3/4", "NPT3/4", 26.670, 23.416),
        ("npt1", "NPT1", 33.401, 29.369),
        ("NPT1-1/4", "NPT1-1/4", 42.164, 38.1),
        ("npt1-1/2", "NPT1-1/2", 48.260, 44.45),
        ("NPT2", "NPT2", 60.325, 56.356),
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
        // spelling (`m24` -> `M24`, `M36X3` -> `M36x3`).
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
    }
}

#[test]
fn the_tables_cover_every_listed_addition_with_its_exact_tap_drill() {
    for (name, nominal, tap_drill) in NEW_METRIC {
        let entry = METRIC
            .iter()
            .find(|(listed, _, _)| *listed == name)
            .unwrap_or_else(|| panic!("{name} missing from the metric mirror"));
        assert_eq!((entry.1, entry.2), (nominal, tap_drill), "{name}");
    }
    for (name, nominal, tap_drill) in NEW_INCH {
        let entry = INCH
            .iter()
            .find(|(listed, _, _)| *listed == name)
            .unwrap_or_else(|| panic!("{name} missing from the inch mirror"));
        assert_eq!((entry.1, entry.2), (nominal, tap_drill), "{name}");
    }
    for (name, nominal, tap_drill) in PIPE {
        let entry = PIPE
            .iter()
            .find(|(listed, _, _)| *listed == name)
            .unwrap_or_else(|| panic!("{name} missing from the pipe mirror"));
        assert_eq!((entry.1, entry.2), (nominal, tap_drill), "{name}");
    }
    for (name, nominal, tap_drill) in BSPT {
        let entry = BSPT
            .iter()
            .find(|(listed, _, _)| *listed == name)
            .unwrap_or_else(|| panic!("{name} missing from the taper pipe mirror"));
        assert_eq!((entry.1, entry.2), (nominal, tap_drill), "{name}");
    }
    for (name, nominal, tap_drill) in NPT {
        let entry = NPT
            .iter()
            .find(|(listed, _, _)| *listed == name)
            .unwrap_or_else(|| panic!("{name} missing from the NPT mirror"));
        assert_eq!((entry.1, entry.2), (nominal, tap_drill), "{name}");
    }
    assert_eq!(METRIC.len(), 26);
    assert_eq!(INCH.len(), 23);
    assert_eq!(PIPE.len(), 9);
    assert_eq!(BSPT.len(), 9);
    assert_eq!(NPT.len(), 9);
    assert_eq!(
        METRIC.len() + INCH.len() + PIPE.len() + BSPT.len() + NPT.len(),
        76
    );
}

#[test]
fn m24_exact_tap_drill_boundary_and_unknown_extended_names() {
    // Explicit new-standard pin: M24 accepts 21.0 and refuses 21.1 with the
    // exact `hole.thread_standard` message.
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(&mut app, &mut session, standard_hole(21.0, 24.0, "M24")).expect("M24 at 21.0");
    expect_thread_circle(&app, 12.0);
    assert!(!calls.lock().unwrap().is_empty());

    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, standard_hole(21.1, 24.0, "M24"))
        .expect_err("M24 at 21.1");
    assert_eq!(
        refusal_text(error),
        "hole.thread_standard: M24 needs the 21.00 tap-drill hole diameter, got 21.10"
    );
    assert_eq!(revision(&app), before);
    assert!(calls.lock().unwrap().is_empty());
    assert!(thread_circles(&app).is_empty());

    // Within 1e-6 the tap-drill diameter matches; outside it refuses.
    let (mut app, mut session, _calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(
        &mut app,
        &mut session,
        standard_hole(21.0 + 5e-7, 24.0, "M24"),
    )
    .expect("within the 1e-6 tolerance");
    expect_thread_circle(&app, 12.0);

    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let before = revision(&app);
    let error = run_hole(
        &mut app,
        &mut session,
        standard_hole(21.0 + 2e-6, 24.0, "M24"),
    )
    .expect_err("outside the 1e-6 tolerance");
    assert!(refusal_text(error).starts_with("hole.thread_standard"));
    assert_eq!(revision(&app), before);
    assert!(calls.lock().unwrap().is_empty());
    assert!(thread_circles(&app).is_empty());

    // Designations absent from all five tables stay `hole.thread`; the message
    // lists the metric, inch, BSPP, BSPT and NPT names.
    for (name, nominal) in [
        ("M22", 22.0),
        ("1-1/2-6", 38.1),
        ("3/4-8", 19.05),
        ("1-1/4-8", 31.75),
        ("G1/16", 9.0),
        ("G1.1/4", 41.91),
        ("R1/16", 9.0),
        ("R1.1/4", 41.91),
        ("R1/2-14", 20.955),
        ("NPT1/16", 10.0),
        ("NPT1.1/4", 42.164),
        ("NPT1/2-14", 21.336),
    ] {
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let before = revision(&app);
        let error = run_hole(&mut app, &mut session, standard_hole(19.0, nominal, name))
            .expect_err("an unlisted designation");
        let text = refusal_text(error);
        assert!(text.starts_with("hole.thread:"), "{name}: {text}");
        assert!(text.contains("M36x3"), "{name}: {text}");
        assert!(text.contains("1-1/4-12"), "{name}: {text}");
        assert!(text.contains("G1-1/2"), "{name}: {text}");
        assert!(text.contains("R1-1/2"), "{name}: {text}");
        assert!(text.contains("R2"), "{name}: {text}");
        assert!(text.contains("NPT1-1/2"), "{name}: {text}");
        assert!(text.contains("NPT2"), "{name}: {text}");
        assert_eq!(revision(&app), before, "{name}: no revision");
        assert!(calls.lock().unwrap().is_empty(), "{name}: no kernel call");
        assert!(thread_circles(&app).is_empty(), "{name}: no circle");
    }
}
