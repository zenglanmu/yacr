//! Round-5 precast contracts: `PRECASTELEMENT` and `PRECASTREBAR`.
//!
//! Both commands are pinned against the shared fake extrude modeler: the tests
//! check validation, the profile/extrusion arguments, the psets, the one
//! transaction/undo step and that every refusal happens before the transaction
//! (zero revision, zero new entities, zero undo steps).

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    add_ground_level, assert_circle, assert_native_element, assert_real, assert_refusal,
    assert_text, drawing, entity_count, execute, p, same_point, undo_depth,
};
use super::extrude_profile::{app_with, with_modeler};
use super::*;
use cad_db::BimElement;
use cad_domain::BrepCurve;

fn precast_element_payload(
    first: Point3,
    second: Point3,
    thickness: f64,
    height: f64,
    name: Option<&str>,
) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::PrecastElement(PrecastElementInput {
        first,
        second,
        thickness,
        height,
        name: name.map(str::to_string),
    }))
}

fn precast_rebar_payload(
    start: Point3,
    end: Point3,
    diameter: f64,
    name: Option<&str>,
) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::PrecastRebar(RebarInput {
        start,
        end,
        diameter,
        name: name.map(str::to_string),
    }))
}

fn has_pset(element: &BimElement, set: &str) -> bool {
    element.psets.iter().any(|candidate| candidate.name == set)
}

/// Four straight lines `corners[i] -> corners[i + 1]` forming a closed loop.
fn assert_rectangle(profile: &[BrepCurve], corners: [Point3; 4]) {
    assert_eq!(profile.len(), 4);
    for (index, expected) in corners.iter().enumerate() {
        let BrepCurve::Line { start, end } = &profile[index] else {
            panic!("the precast profile must be four straight lines");
        };
        assert!(same_point(*start, *expected), "precast corner {index}");
        assert!(
            same_point(*end, corners[(index + 1) % 4]),
            "the precast profile must close"
        );
    }
}

#[test]
fn precast_element_extrudes_a_centred_rectangle_upward_and_undoes() {
    let (mut app, mut session) = app_with(Vec::new());
    let calls = with_modeler(&mut app);
    add_ground_level(&mut app, &mut session);
    let before = drawing(&app).revision();
    let entities_before = entity_count(&app);
    let undo_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::PrecastElement,
        precast_element_payload(
            p(0.0, 0.0, 0.0),
            p(4.0, 0.0, 0.0),
            0.5,
            3.0,
            Some("Precast A"),
        ),
    )
    .expect("PRECASTELEMENT");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), undo_before + 1);
    assert_eq!(entity_count(&app), entities_before + 1);
    assert_eq!(outcome.objects.len(), 1);
    let id = EntityId(outcome.objects[0].0);
    let entity = drawing(&app).entity(id).expect("precast row");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    assert!(matches!(entity.geometry, SemanticGeometry::Body3d(_)));
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].direction, p(0.0, 0.0, 1.0));
        assert_eq!(calls[0].distance, 3.0);
        assert_eq!(calls[0].curves, 4);
        assert_rectangle(
            &calls[0].profile,
            [
                p(0.0, 0.25, 0.0),
                p(4.0, 0.25, 0.0),
                p(4.0, -0.25, 0.0),
                p(0.0, -0.25, 0.0),
            ],
        );
    }
    let element = drawing(&app).bim_element(id).expect("precast identity");
    assert_native_element(element, "precast_element", "Precast A");
    for (name, expected) in [
        ("Length", 4.0),
        ("Thickness", 0.5),
        ("Height", 3.0),
        ("Area", 2.0),
        ("Volume", 6.0),
    ] {
        assert_real(element, "Dimensions", name, expected);
    }
    assert_text(element, "Identity Data", "Category", "precast_element");
    assert_text(element, "Identity Data", "Name", "Precast A");
    for (name, expected) in [
        ("StartX", 0.0),
        ("StartY", 0.0),
        ("StartZ", 0.0),
        ("EndX", 4.0),
        ("EndY", 0.0),
        ("EndZ", 0.0),
    ] {
        assert_real(element, "Identity Data", name, expected);
    }
    assert_text(element, "Level", "Name", "Ground");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "precastelement.created");
    assert_eq!(outcome.diagnostics[0].object, Some(outcome.objects[0]));
    let message = &outcome.diagnostics[0].message;
    for part in ["Precast A", "4 long", "thickness 0.5", "height 3"] {
        assert!(
            message.contains(part),
            "diagnostic message missing `{part}`: {message}"
        );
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
    assert_eq!(undo_depth(&app), undo_before);
    assert_eq!(entity_count(&app), entities_before);
}

#[test]
fn precast_element_angled_and_reversed_baselines_follow_the_left_normal() {
    let (mut app, mut session) = app_with(Vec::new());
    let calls = with_modeler(&mut app);
    let angled = execute(
        &mut app,
        &mut session,
        CommandId::PrecastElement,
        precast_element_payload(p(1.0, 1.0, 0.0), p(4.0, 5.0, 0.0), 0.4, 1.5, None),
    )
    .expect("angled PRECASTELEMENT");
    let reversed = execute(
        &mut app,
        &mut session,
        CommandId::PrecastElement,
        precast_element_payload(p(4.0, 0.0, 0.0), p(0.0, 0.0, 0.0), 0.5, 2.0, None),
    )
    .expect("reversed PRECASTELEMENT");
    assert_eq!(drawing(&app).revision(), Revision(2));
    assert_eq!(undo_depth(&app), 2);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].direction, p(0.0, 0.0, 1.0));
        assert_eq!(calls[0].distance, 1.5);
        assert_rectangle(
            &calls[0].profile,
            [
                p(0.84, 1.12, 0.0),
                p(3.84, 5.12, 0.0),
                p(4.16, 4.88, 0.0),
                p(1.16, 0.88, 0.0),
            ],
        );
        assert_eq!(calls[1].direction, p(0.0, 0.0, 1.0));
        assert_eq!(calls[1].distance, 2.0);
        assert_rectangle(
            &calls[1].profile,
            [
                p(4.0, -0.25, 0.0),
                p(0.0, -0.25, 0.0),
                p(0.0, 0.25, 0.0),
                p(4.0, 0.25, 0.0),
            ],
        );
    }
    let first = drawing(&app)
        .bim_element(EntityId(angled.objects[0].0))
        .expect("angled identity");
    assert_native_element(first, "precast_element", "Precast 1");
    assert_real(first, "Dimensions", "Length", 5.0);
    assert_real(first, "Identity Data", "StartX", 1.0);
    assert_real(first, "Identity Data", "EndY", 5.0);
    let second = drawing(&app)
        .bim_element(EntityId(reversed.objects[0].0))
        .expect("reversed identity");
    assert_native_element(second, "precast_element", "Precast 2");
    assert_real(second, "Identity Data", "StartX", 4.0);
    assert_real(second, "Identity Data", "EndX", 0.0);
}

#[test]
fn precast_element_refuses_invalid_input_without_writing() {
    let (mut app, mut session) = app_with(Vec::new());
    let calls = with_modeler(&mut app);
    let origin = p(0.0, 0.0, 0.0);
    let east = p(4.0, 0.0, 0.0);
    for (payload, marker) in [
        (
            precast_element_payload(origin, origin, 0.5, 3.0, None),
            "precastelement.length",
        ),
        (
            precast_element_payload(origin, east, 0.0, 3.0, None),
            "precastelement.thickness",
        ),
        (
            precast_element_payload(origin, east, -0.5, 3.0, None),
            "precastelement.thickness",
        ),
        (
            precast_element_payload(origin, east, f64::NAN, 3.0, None),
            "precastelement.thickness",
        ),
        (
            precast_element_payload(origin, east, 0.5, 0.0, None),
            "precastelement.height",
        ),
        (
            precast_element_payload(origin, east, 0.5, f64::INFINITY, None),
            "precastelement.height",
        ),
        (
            precast_element_payload(p(f64::NAN, 0.0, 0.0), east, 0.5, 3.0, None),
            "precastelement.point",
        ),
        (
            precast_element_payload(origin, p(4.0, f64::INFINITY, 0.0), 0.5, 3.0, None),
            "precastelement.point",
        ),
        (
            precast_element_payload(p(0.0, 0.0, 1.0), p(4.0, 0.0, 1.0), 0.5, 3.0, None),
            "precastelement.point",
        ),
        (
            precast_element_payload(origin, east, 0.5, 3.0, Some("   ")),
            "precastelement.name",
        ),
        (CommandPayload::None, "precastelement.payload"),
    ] {
        assert_refusal(
            &mut app,
            &mut session,
            CommandId::PrecastElement,
            payload,
            marker,
        );
    }
    assert!(calls.lock().unwrap().is_empty(), "no modeler call is made");
}

#[test]
fn precast_element_without_a_modeler_refuses_by_name_and_writes_nothing() {
    let (mut app, mut session) = app_with(Vec::new());
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::PrecastElement,
        precast_element_payload(p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), 0.5, 3.0, None),
        "unsupported-runtime: solid-modeler",
    );
}

#[test]
fn precast_rebar_creates_one_round_bar_with_identity_and_undo() {
    let (mut app, mut session) = app_with(Vec::new());
    let calls = with_modeler(&mut app);
    let before = drawing(&app).revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::PrecastRebar,
        precast_rebar_payload(
            p(0.0, 0.0, 0.0),
            p(2.0, 0.0, 0.0),
            0.2,
            Some("Precast Bar A"),
        ),
    )
    .expect("PRECASTREBAR");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(outcome.objects.len(), 1);
    let id = EntityId(outcome.objects[0].0);
    {
        let entity = drawing(&app).entity(id).expect("bar row");
        assert_eq!(entity.object.type_key, "AcDb3dSolid");
        assert!(matches!(entity.geometry, SemanticGeometry::Body3d(_)));
    }
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].curves, 1, "one circular section");
        assert_eq!(calls[0].direction, p(1.0, 0.0, 0.0));
        assert_eq!(calls[0].distance, 2.0);
        assert_circle(
            &calls[0].profile[0],
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
            0.1,
        );
    }
    let element = drawing(&app)
        .bim_element(id)
        .expect("precast rebar identity");
    assert_native_element(element, "precast_rebar", "Precast Bar A");
    for (name, expected) in [
        ("Length", 2.0),
        ("Diameter", 0.2),
        ("Radius", 0.1),
        ("Volume", std::f64::consts::PI * 0.1 * 0.1 * 2.0),
    ] {
        assert_real(element, "Dimensions", name, expected);
    }
    assert_text(element, "Identity Data", "Category", "precast_rebar");
    assert_text(element, "Identity Data", "Name", "Precast Bar A");
    for (name, expected) in [
        ("StartX", 0.0),
        ("StartY", 0.0),
        ("StartZ", 0.0),
        ("EndX", 2.0),
        ("EndY", 0.0),
        ("EndZ", 0.0),
    ] {
        assert_real(element, "Identity Data", name, expected);
    }
    assert!(!has_pset(element, "Level"));
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "precastrebar.created");
    assert_eq!(outcome.diagnostics[0].object, Some(outcome.objects[0]));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(drawing(&app).entity(id).is_none());
    assert!(drawing(&app).bim_element(id).is_none());
    assert_eq!(undo_depth(&app), 0);
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert!(drawing(&app).entity(id).is_some());
    assert!(drawing(&app).bim_element(id).is_some());
}

#[test]
fn precast_rebar_auto_names_and_uses_the_ground_level() {
    let (mut app, mut session) = app_with(Vec::new());
    let calls = with_modeler(&mut app);
    let first = execute(
        &mut app,
        &mut session,
        CommandId::PrecastRebar,
        precast_rebar_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.2, None),
    )
    .expect("first PRECASTREBAR");
    let first_element = drawing(&app)
        .bim_element(EntityId(first.objects[0].0))
        .expect("first identity");
    assert_native_element(first_element, "precast_rebar", "PrecastRebar 1");
    assert!(!has_pset(first_element, "Level"));
    add_ground_level(&mut app, &mut session);
    let second = execute(
        &mut app,
        &mut session,
        CommandId::PrecastRebar,
        precast_rebar_payload(p(0.0, 0.0, 0.0), p(0.0, 3.0, 0.0), 0.1, None),
    )
    .expect("second PRECASTREBAR");
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[1].direction, p(0.0, 1.0, 0.0));
        assert_eq!(calls[1].distance, 3.0);
        assert_circle(
            &calls[1].profile[0],
            p(0.0, 0.0, 0.0),
            p(0.0, 1.0, 0.0),
            0.05,
        );
    }
    let second_element = drawing(&app)
        .bim_element(EntityId(second.objects[0].0))
        .expect("second identity");
    assert_native_element(second_element, "precast_rebar", "PrecastRebar 2");
    assert_text(second_element, "Level", "Name", "Ground");
}

#[test]
fn precast_rebar_refuses_invalid_geometry_before_any_write() {
    let (mut app, mut session) = app_with(Vec::new());
    let calls = with_modeler(&mut app);
    for (payload, marker) in [
        (
            precast_rebar_payload(p(0.0, 0.0, 0.0), p(0.0, 0.0, 0.0), 0.1, None),
            "precastrebar.length",
        ),
        (
            precast_rebar_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.0, None),
            "precastrebar.diameter",
        ),
        (
            precast_rebar_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), -0.1, None),
            "precastrebar.diameter",
        ),
        (
            precast_rebar_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), f64::NAN, None),
            "precastrebar.diameter",
        ),
        (
            precast_rebar_payload(p(f64::NAN, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.1, None),
            "precastrebar.point",
        ),
        (
            precast_rebar_payload(p(0.0, 0.0, 0.0), p(f64::INFINITY, 0.0, 0.0), 0.1, None),
            "precastrebar.point",
        ),
        (
            precast_rebar_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.1, Some("  ")),
            "precastrebar.name",
        ),
        (CommandPayload::None, "precastrebar.payload"),
    ] {
        assert_refusal(
            &mut app,
            &mut session,
            CommandId::PrecastRebar,
            payload,
            marker,
        );
    }
    assert!(calls.lock().unwrap().is_empty(), "no modeler call is made");
}

#[test]
fn precast_rebar_without_a_modeler_refuses_by_name_and_writes_nothing() {
    let (mut app, mut session) = app_with(Vec::new());
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::PrecastRebar,
        precast_rebar_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.2, None),
        "unsupported-runtime: solid-modeler",
    );
}
