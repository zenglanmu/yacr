//! `RAILING` and `TRUSS` contracts.
//!
//! The exact-solid kernel is replaced by the shared fake extrude modeler, so
//! these tests pin validation, the comb profile / member layout, the exact-solid
//! call arguments, one revision / one undo step and the declared BIM identity
//! independently of the kernel. Every refusal happens before the transaction:
//! zero revision, zero undo, zero new rows.

#![allow(unused_imports, unused_macros)]
use super::extrude_profile::with_modeler;
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{BimElement, BimEvidence, BimValue};
use cad_domain::BrepCurve;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn app() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn drawing(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn railing(
    start: Point3,
    end: Point3,
    height: f64,
    spacing: f64,
    name: Option<&str>,
) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Railing(RailingInput {
        start,
        end,
        height,
        spacing,
        name: name.map(str::to_string),
    }))
}

fn truss(
    start: Point3,
    end: Point3,
    height: f64,
    panels: u32,
    name: Option<&str>,
) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Truss(TrussInput {
        start,
        end,
        height,
        panels,
        name: name.map(str::to_string),
    }))
}

fn real_in(element: &BimElement, set: &str, name: &str) -> f64 {
    element
        .pset_real(set, name)
        .unwrap_or_else(|| panic!("missing real `{set}.{name}`"))
}

fn int_in(element: &BimElement, set: &str, name: &str) -> i64 {
    match element.pset_value(set, name) {
        Some(BimValue::Integer(value)) => *value,
        other => panic!("expected integer `{set}.{name}`, got {other:?}"),
    }
}

fn assert_native_element(element: &BimElement, category: &str, name: &str) {
    assert_eq!(element.category.as_deref(), Some(category));
    assert_eq!(element.name.as_deref(), Some(name));
    assert_eq!(element.source.connector, "native");
    assert_eq!(element.evidence, BimEvidence::Declared);
}

fn assert_body_row(app: &Application, id: EntityId) {
    let entity = drawing(app).entity(id).expect("solid body row");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    assert!(matches!(entity.geometry, SemanticGeometry::Body3d(_)));
}

fn assert_refusal(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
    marker: &str,
) {
    let before = revision(app);
    let undo = app
        .history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0);
    let error = execute(app, session, id, payload).expect_err("must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(revision(app), before, "refusal writes nothing");
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(|history| history.undo_depth())
            .unwrap_or(0),
        undo
    );
}

fn assert_refusals(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    cases: Vec<(CommandPayload, &str)>,
) {
    for (payload, marker) in cases {
        assert_refusal(app, session, id, payload, marker);
    }
}

fn assert_closed_lines(profile: &[BrepCurve]) {
    assert!(
        profile.len() >= 3,
        "a closed profile has at least three edges"
    );
    for (index, curve) in profile.iter().enumerate() {
        let (
            BrepCurve::Line { start, end },
            BrepCurve::Line {
                start: next_start, ..
            },
        ) = (curve, &profile[(index + 1) % profile.len()])
        else {
            panic!("expected a straight profile edge");
        };
        let length = (end.x - start.x).abs() + (end.y - start.y).abs() + (end.z - start.z).abs();
        assert!(length > 1e-12, "the profile has a zero-length edge");
        assert!(
            (end.x - next_start.x).abs() < 1e-12
                && (end.y - next_start.y).abs() < 1e-12
                && (end.z - next_start.z).abs() < 1e-12,
            "edge {index} does not join the next edge"
        );
    }
}

#[test]
fn railing_creates_one_comb_solid_with_bim_identity_in_one_undo() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Railing,
        railing(p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), 1.0, 1.0, Some("Rail A")),
    )
    .expect("RAILING");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
    assert_eq!(outcome.objects.len(), 1);
    let id = EntityId(outcome.objects[0].0);
    assert_body_row(&app, id);
    let element = drawing(&app).bim_element(id).expect("railing identity");
    assert_native_element(element, "railing", "Rail A");
    // 4 long, 5 posts (0, 1, 2, 3, 4) of width 0.05; area = 5 * 0.05 * 0.95 + 4 * 0.05.
    assert_eq!(int_in(element, "Dimensions", "PostCount"), 5);
    assert!((real_in(element, "Dimensions", "Length") - 4.0).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Height") - 1.0).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Spacing") - 1.0).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Thickness") - 0.05).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Area") - 0.4375).abs() < 1e-9);
    assert!((real_in(element, "Dimensions", "Volume") - 0.021875).abs() < 1e-12);
    assert_eq!(
        element.pset_text("Identity Data", "Category"),
        Some("railing")
    );
    assert_eq!(element.pset_text("Identity Data", "Name"), Some("Rail A"));
    assert!((real_in(element, "Identity Data", "EndX") - 4.0).abs() < 1e-12);
    assert!((real_in(element, "Identity Data", "BaseZ")).abs() < 1e-12);
    assert!(!element.psets.iter().any(|set| set.name == "Level"));
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "railing.created")
        .expect("railing diagnostic");
    assert!(
        diagnostic.message.contains("Rail A"),
        "{}",
        diagnostic.message
    );
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert!((calls[0].distance - 0.05).abs() < 1e-12);
        assert_eq!(calls[0].direction, p(0.0, 1.0, 0.0));
        assert_eq!(calls[0].curves, 20);
        assert_closed_lines(&calls[0].profile);
    }
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(drawing(&app).entity(id).is_none());
    assert!(drawing(&app).bim_element(id).is_none());
}

#[test]
fn railing_auto_names_and_uses_the_y_baseline_normal() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Railing,
        railing(p(0.0, 0.0, 0.0), p(0.0, 3.0, 0.0), 1.0, 1.0, None),
    )
    .expect("RAILING");
    let id = EntityId(outcome.objects[0].0);
    let element = drawing(&app).bim_element(id).expect("railing identity");
    assert_native_element(element, "railing", "Railing 1");
    // 3 long, 4 posts; area = 4 * 0.05 * 0.95 + 3 * 0.05.
    assert_eq!(int_in(element, "Dimensions", "PostCount"), 4);
    assert!((real_in(element, "Dimensions", "Area") - 0.34).abs() < 1e-9);
    assert!(!element.psets.iter().any(|set| set.name == "Level"));
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].direction, p(-1.0, 0.0, 0.0));
    assert!((calls[0].distance - 0.05).abs() < 1e-12);
    assert_eq!(calls[0].curves, 16);
    assert_closed_lines(&calls[0].profile);
}

#[test]
fn railing_refuses_invalid_inputs_without_writing() {
    let (mut app, mut session) = app();
    with_modeler(&mut app);
    let start = p(0.0, 0.0, 0.0);
    let end = p(4.0, 0.0, 0.0);
    let short_end = p(0.15, 0.0, 0.0);
    let cases = vec![
        (railing(start, end, 1.0, 0.0, None), "railing.spacing"),
        (railing(start, end, 1.0, -0.5, None), "railing.spacing"),
        (railing(start, end, 0.0, 1.0, None), "railing.height"),
        (
            railing(p(1.0, 1.0, 0.0), p(1.0, 1.0, 0.0), 1.0, 1.0, None),
            "railing.length",
        ),
        (
            railing(p(f64::NAN, 0.0, 0.0), end, 1.0, 1.0, None),
            "railing.point",
        ),
        (
            railing(start, p(4.0, 0.0, 1.0), 1.0, 1.0, None),
            "railing.point",
        ),
        // spacing 0.14 at length 0.15 leaves the last intermediate post and the
        // flush end post overlapping: the comb would self-intersect.
        (
            railing(start, short_end, 1.0, 0.14, None),
            "railing.spacing",
        ),
        (railing(start, end, 1.0, 1.0, Some("   ")), "railing.name"),
        (CommandPayload::None, "railing.payload"),
    ];
    assert_refusals(&mut app, &mut session, CommandId::Railing, cases);
}

#[test]
fn railing_and_truss_without_a_modeler_refuse_by_name_and_write_nothing() {
    let (mut app, mut session) = app();
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Railing,
        railing(p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), 1.0, 1.0, None),
    )
    .expect_err("must refuse");
    assert!(
        format!("{error:?}").contains("unsupported-runtime: solid-modeler"),
        "{error:?}"
    );
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Truss,
        truss(p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), 1.0, 2, None),
    )
    .expect_err("must refuse");
    assert!(
        format!("{error:?}").contains("unsupported-runtime: solid-modeler"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(drawing(&app).entities().count(), 0);
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn truss_creates_chords_verticals_and_alternating_diagonals_in_one_undo() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Truss,
        truss(p(0.0, 0.0, 0.0), p(6.0, 0.0, 0.0), 2.0, 3, Some("Truss A")),
    )
    .expect("TRUSS");
    // 2 chords + 4 verticals + 3 diagonals = 9 members, one row each.
    let member_count = 2 + 4 + 3;
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
    assert_eq!(outcome.objects.len(), member_count);
    for object in &outcome.objects {
        assert_body_row(&app, EntityId(object.0));
    }
    let first = EntityId(outcome.objects[0].0);
    let element = drawing(&app).bim_element(first).expect("truss identity");
    assert_native_element(element, "truss", "Truss A");
    for object in &outcome.objects[1..] {
        assert!(
            drawing(&app).bim_element(EntityId(object.0)).is_none(),
            "only the bottom chord carries the identity"
        );
    }
    assert_eq!(int_in(element, "Dimensions", "Panels"), 3);
    assert_eq!(int_in(element, "Dimensions", "MemberCount"), 9);
    assert!((real_in(element, "Dimensions", "Length") - 6.0).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Height") - 2.0).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "ChordSize") - 0.12).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "WebSize") - 0.08).abs() < 1e-12);
    let diagonal_length = (2.0f64 * 2.0 + 2.0f64 * 2.0).sqrt();
    let expected_volume =
        2.0 * 0.12 * 0.12 * 6.0 + 4.0 * 0.08 * 0.08 * 2.0 + 3.0 * 0.08 * 0.08 * diagonal_length;
    assert!((real_in(element, "Dimensions", "Volume") - expected_volume).abs() < 1e-9);
    assert_eq!(
        element.pset_text("Identity Data", "Category"),
        Some("truss")
    );
    assert_eq!(element.pset_text("Identity Data", "Name"), Some("Truss A"));
    assert!((real_in(element, "Identity Data", "EndX") - 6.0).abs() < 1e-12);
    assert!(!element.psets.iter().any(|set| set.name == "Level"));
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "truss.created")
        .expect("truss diagnostic");
    assert!(
        diagnostic.message.contains("Truss A"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("3 panels"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("9 members"),
        "{}",
        diagnostic.message
    );
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), member_count);
    for call in calls.iter() {
        assert_eq!(call.curves, 4, "every member is a rectangular section");
        assert_closed_lines(&call.profile);
    }
    // 0/1: bottom and top chords, 6 long along +X.
    for call in calls.iter().take(2) {
        assert!((call.distance - 6.0).abs() < 1e-12);
        assert_eq!(call.direction, p(1.0, 0.0, 0.0));
    }
    // 2..6: verticals at x = 0, 2, 4, 6, 2 high along +Z.
    for call in calls.iter().skip(2).take(4) {
        assert!((call.distance - 2.0).abs() < 1e-12);
        assert_eq!(call.direction, p(0.0, 0.0, 1.0));
    }
    // 6..9: panels 0/1/2 alternate up, down, up between the two chords.
    let inv = 1.0 / diagonal_length;
    let directions = [
        p(2.0 * inv, 0.0, 2.0 * inv),
        p(2.0 * inv, 0.0, -2.0 * inv),
        p(2.0 * inv, 0.0, 2.0 * inv),
    ];
    for (offset, expected) in directions.iter().enumerate() {
        let call = &calls[6 + offset];
        assert!((call.distance - diagonal_length).abs() < 1e-12);
        assert!((call.direction.x - expected.x).abs() < 1e-12);
        assert!((call.direction.y - expected.y).abs() < 1e-12);
        assert!((call.direction.z - expected.z).abs() < 1e-12);
    }
}

#[test]
fn truss_one_panel_has_the_minimum_member_set() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Truss,
        truss(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 1.0, 1, None),
    )
    .expect("TRUSS");
    // 2 chords + 2 verticals + 1 diagonal = 5 members.
    assert_eq!(outcome.objects.len(), 5);
    let first = EntityId(outcome.objects[0].0);
    let element = drawing(&app).bim_element(first).expect("truss identity");
    assert_native_element(element, "truss", "Truss 1");
    assert_eq!(int_in(element, "Dimensions", "Panels"), 1);
    assert_eq!(int_in(element, "Dimensions", "MemberCount"), 5);
    let diagonal_length = (2.0f64 * 2.0 + 1.0f64).sqrt();
    let expected_volume =
        2.0 * 0.12 * 0.12 * 2.0 + 2.0 * 0.08 * 0.08 * 1.0 + 0.08 * 0.08 * diagonal_length;
    assert!((real_in(element, "Dimensions", "Volume") - expected_volume).abs() < 1e-9);
    for object in &outcome.objects[1..] {
        assert!(drawing(&app).bim_element(EntityId(object.0)).is_none());
    }
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 5);
    // 0 bottom chord, 1 top chord, 2/3 verticals, 4 the single rising diagonal.
    assert!((calls[0].distance - 2.0).abs() < 1e-12);
    assert!((calls[1].distance - 2.0).abs() < 1e-12);
    assert!((calls[2].distance - 1.0).abs() < 1e-12);
    assert!((calls[3].distance - 1.0).abs() < 1e-12);
    assert!((calls[4].distance - diagonal_length).abs() < 1e-12);
    let inv = 1.0 / diagonal_length;
    assert!((calls[4].direction.x - 2.0 * inv).abs() < 1e-12);
    assert!((calls[4].direction.y).abs() < 1e-12);
    assert!((calls[4].direction.z - inv).abs() < 1e-12);
}

#[test]
fn truss_refuses_invalid_inputs_without_writing() {
    let (mut app, mut session) = app();
    with_modeler(&mut app);
    let start = p(0.0, 0.0, 0.0);
    let end = p(4.0, 0.0, 0.0);
    let cases = vec![
        (truss(start, end, 1.0, 0, None), "truss.panels"),
        (truss(start, end, 1.0, u32::MAX, None), "truss.panels"),
        (truss(start, end, 0.0, 2, None), "truss.height"),
        (truss(start, end, f64::NAN, 2, None), "truss.height"),
        (
            truss(p(1.0, 1.0, 0.0), p(1.0, 1.0, 0.0), 1.0, 2, None),
            "truss.length",
        ),
        (
            truss(p(0.0, f64::NAN, 0.0), end, 1.0, 2, None),
            "truss.point",
        ),
        (truss(start, p(4.0, 0.0, 1.0), 1.0, 2, None), "truss.point"),
        (truss(start, end, 1.0, 2, Some(" ")), "truss.name"),
        (CommandPayload::None, "truss.payload"),
    ];
    assert_refusals(&mut app, &mut session, CommandId::Truss, cases);
}

#[test]
fn truss_undo_removes_every_member_and_redo_restores_them() {
    let (mut app, mut session) = app();
    with_modeler(&mut app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Truss,
        truss(p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), 1.0, 2, Some("Truss U")),
    )
    .expect("TRUSS");
    let ids: Vec<EntityId> = outcome
        .objects
        .iter()
        .map(|object| EntityId(object.0))
        .collect();
    // 2 chords + 3 verticals + 2 diagonals = 7 members.
    assert_eq!(ids.len(), 7);
    for &id in &ids {
        assert!(drawing(&app).entity(id).is_some());
    }
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    for &id in &ids {
        assert!(drawing(&app).entity(id).is_none());
    }
    assert!(drawing(&app).bim_element(ids[0]).is_none());
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    for &id in &ids {
        assert!(drawing(&app).entity(id).is_some());
    }
    assert_eq!(
        drawing(&app)
            .bim_element(ids[0])
            .and_then(|element| element.name.as_deref()),
        Some("Truss U")
    );
}
