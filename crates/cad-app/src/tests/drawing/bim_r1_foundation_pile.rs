//! Round-1 `PILEFOUNDATION` contracts: circular piles, naming and level
//! association.
//!
//! Split from `bim_r1_foundation.rs` for the file-size limit; the shared fake
//! modeler helpers live there and are imported here.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    add_ground_level, app, assert_body_row, assert_circle, assert_native_element, assert_real,
    assert_refusal, assert_text, drawing, entity_count, execute, p, pile_payload, undo_depth,
};
use super::extrude_profile::with_modeler;
use super::*;

#[test]
fn pile_foundation_builds_piles_names_them_and_associates_level() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    add_ground_level(&mut app, &mut session);
    let undo_before = undo_depth(&app);
    let before = drawing(&app).revision();
    let entities_before = entity_count(&app);
    let first = execute(
        &mut app,
        &mut session,
        CommandId::PileFoundation,
        pile_payload(p(1.5, -2.0, 0.0), 0.8, 6.0, None),
    )
    .expect("first PILEFOUNDATION");
    let second = execute(
        &mut app,
        &mut session,
        CommandId::PileFoundation,
        pile_payload(p(2.0, 2.0, 0.0), 0.5, 1.5, Some("Pile A")),
    )
    .expect("named PILEFOUNDATION");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 2));
    assert_eq!(undo_depth(&app), undo_before + 2);
    assert_eq!(entity_count(&app), entities_before + 2);
    assert_eq!((first.objects.len(), second.objects.len()), (1, 1));
    let first_id = EntityId(first.objects[0].0);
    let second_id = EntityId(second.objects[0].0);
    assert_body_row(&app, first_id);
    assert_body_row(&app, second_id);
    assert_eq!(first.diagnostics[0].code, "pilefoundation.created");
    assert_eq!(second.diagnostics[0].code, "pilefoundation.created");
    assert_eq!(second.diagnostics[0].object, Some(second.objects[0]));
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        for call in calls.iter() {
            assert_eq!(call.direction, p(0.0, 0.0, -1.0));
            assert_eq!(call.curves, 1);
        }
        assert_eq!(calls[0].distance, 6.0);
        assert_circle(&calls[0].profile, p(1.5, -2.0, 0.0), 0.4, p(0.0, 0.0, -1.0));
        assert_eq!(calls[1].distance, 1.5);
        assert_circle(&calls[1].profile, p(2.0, 2.0, 0.0), 0.25, p(0.0, 0.0, -1.0));
    }
    let first_element = drawing(&app).bim_element(first_id).expect("first pile");
    assert_native_element(first_element, "pile_foundation", "PileFoundation 1");
    let first_volume = std::f64::consts::PI * 0.4 * 0.4 * 6.0;
    for (name, expected) in [
        ("Diameter", 0.8),
        ("Radius", 0.4),
        ("Depth", 6.0),
        ("Volume", first_volume),
    ] {
        assert_real(first_element, "Dimensions", name, expected);
    }
    assert_text(
        first_element,
        "Identity Data",
        "Category",
        "pile_foundation",
    );
    assert_text(first_element, "Identity Data", "Name", "PileFoundation 1");
    for (name, expected) in [
        ("CenterX", 1.5),
        ("CenterY", -2.0),
        ("BaseZ", 0.0),
        ("TipZ", -6.0),
        ("TopX", 1.5),
        ("TopY", -2.0),
        ("TopZ", 0.0),
        ("BottomX", 1.5),
        ("BottomY", -2.0),
        ("BottomZ", -6.0),
    ] {
        assert_real(first_element, "Identity Data", name, expected);
    }
    assert_text(first_element, "Level", "Name", "Ground");
    assert_real(first_element, "Level", "BaseOffset", 0.0);
    let second_element = drawing(&app).bim_element(second_id).expect("named pile");
    assert_native_element(second_element, "pile_foundation", "Pile A");
    assert_real(second_element, "Dimensions", "Diameter", 0.5);
    assert_real(second_element, "Dimensions", "Radius", 0.25);
    assert_real(second_element, "Dimensions", "Depth", 1.5);
    let second_volume = std::f64::consts::PI * 0.25 * 0.25 * 1.5;
    assert_real(second_element, "Dimensions", "Volume", second_volume);
    assert_text(second_element, "Identity Data", "Name", "Pile A");
    assert_real(second_element, "Identity Data", "CenterX", 2.0);
    assert_real(second_element, "Identity Data", "CenterY", 2.0);
    assert_text(second_element, "Level", "Name", "Ground");
}

#[test]
fn pile_foundation_refuses_invalid_input_without_writing() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let origin = p(0.0, 0.0, 0.0);
    let pile = |diameter: f64, depth: f64| pile_payload(origin, diameter, depth, None);
    for (payload, marker) in [
        (pile(0.0, 4.0), "pilefoundation.diameter"),
        (pile(-0.5, 4.0), "pilefoundation.diameter"),
        (pile(0.8, 0.0), "pilefoundation.depth"),
        (pile(0.8, f64::NAN), "pilefoundation.depth"),
        (
            pile_payload(p(0.0, f64::NAN, 0.0), 0.8, 4.0, None),
            "pilefoundation.point",
        ),
        (
            pile_payload(p(f64::INFINITY, 0.0, 0.0), 0.8, 4.0, None),
            "pilefoundation.point",
        ),
        (
            pile_payload(p(0.0, 0.0, 2.0), 0.8, 4.0, None),
            "pilefoundation.point",
        ),
        (
            pile_payload(origin, 0.8, 4.0, Some("  ")),
            "pilefoundation.name",
        ),
        (CommandPayload::None, "pilefoundation.payload"),
    ] {
        assert_refusal(
            &mut app,
            &mut session,
            CommandId::PileFoundation,
            payload,
            marker,
        );
    }
    assert!(calls.lock().unwrap().is_empty(), "no modeler call is made");
}
