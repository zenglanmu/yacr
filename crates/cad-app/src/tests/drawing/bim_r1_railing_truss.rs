//! `TRUSS` contracts: chords, verticals and alternating diagonals in one undo.
//!
//! Split from `bim_r1_railing.rs` for the file-size limit; the shared fake
//! modeler helpers live there and are imported here.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_railing::{
    app, assert_body_row, assert_closed_lines, assert_native_element, assert_refusal,
    assert_refusals, drawing, int_in, p, real_in, truss,
};
use super::extrude_profile::with_modeler;
use super::*;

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
