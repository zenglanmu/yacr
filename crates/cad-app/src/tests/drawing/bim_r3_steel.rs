//! Round-3 steel fabrication commands: `PLATE`, `BOLTS` and `WELDS`.
//!
//! All three are pinned against the shared fake extrude modeler: the tests
//! check validation, the profile/extrusion arguments, the psets, the one
//! transaction/undo step and that every refusal happens before the transaction
//! (zero revision, zero new entities, zero undo steps).

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_refusal, assert_text, drawing, entity_count,
    execute, p, undo_depth, value_in,
};
use super::extrude_profile::{app_with, with_modeler};
use super::*;
use cad_db::{BimElement, BimValue};
use cad_domain::BrepCurve;

fn assert_int(element: &BimElement, set: &str, name: &str, expected: i64) {
    match value_in(element, set, name) {
        BimValue::Integer(value) => assert_eq!(*value, expected, "{set}.{name}"),
        other => panic!("expected integer `{set}.{name}`, got {other:?}"),
    }
}

fn plate_payload(
    first: Point3,
    second: Point3,
    thickness: f64,
    name: Option<&str>,
) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Plate(PlateInput {
        first,
        second,
        thickness,
        name: name.map(str::to_string),
    }))
}

fn bolts_payload(
    start: Point3,
    end: Point3,
    diameter: f64,
    length: f64,
    count: usize,
    name: Option<&str>,
) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Bolts(BoltsInput {
        start,
        end,
        diameter,
        length,
        count,
        name: name.map(str::to_string),
    }))
}

fn welds_payload(start: Point3, end: Point3, leg: f64, name: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Welds(WeldsInput {
        start,
        end,
        leg,
        name: name.map(str::to_string),
    }))
}

#[test]
fn plate_extrudes_a_normalised_rectangle_upward_and_undoes() {
    let (mut app, mut session) = app_with(Vec::new());
    let calls = with_modeler(&mut app);
    execute(
        &mut app,
        &mut session,
        CommandId::Level,
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 0.0,
            name: Some("Ground".into()),
        })),
    )
    .expect("LEVEL");
    let before = drawing(&app).revision();
    let entities_before = entity_count(&app);
    let undo_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Plate,
        plate_payload(p(4.0, 3.0, 0.0), p(0.0, 0.0, 0.0), 0.25, Some("Plate A")),
    )
    .expect("PLATE");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), undo_before + 1);
    assert_eq!(entity_count(&app), entities_before + 1);
    assert_eq!(outcome.objects.len(), 1);
    let id = EntityId(outcome.objects[0].0);
    let entity = drawing(&app).entity(id).expect("plate row");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    assert!(matches!(entity.geometry, SemanticGeometry::Body3d(_)));
    let corners = [
        p(0.0, 0.0, 0.0),
        p(4.0, 0.0, 0.0),
        p(4.0, 3.0, 0.0),
        p(0.0, 3.0, 0.0),
    ];
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].direction, p(0.0, 0.0, 1.0));
        assert_eq!(calls[0].distance, 0.25);
        assert_eq!(calls[0].curves, 4);
        for (index, expected) in corners.iter().enumerate() {
            let BrepCurve::Line { start, end } = &calls[0].profile[index] else {
                panic!("the plate profile must be four straight lines");
            };
            assert_eq!(start, expected, "plate corner {index}");
            assert_eq!(end, &corners[(index + 1) % 4], "edge {index} closes");
        }
    }
    let element = drawing(&app).bim_element(id).expect("plate identity");
    assert_native_element(element, "steel_plate", "Plate A");
    assert_real(element, "Dimensions", "Width", 4.0);
    assert_real(element, "Dimensions", "Depth", 3.0);
    assert_real(element, "Dimensions", "Thickness", 0.25);
    assert_real(element, "Dimensions", "Area", 12.0);
    assert_real(element, "Dimensions", "Volume", 3.0);
    assert_text(element, "Identity Data", "Category", "steel_plate");
    assert_text(element, "Identity Data", "Name", "Plate A");
    assert_real(element, "Identity Data", "MinX", 0.0);
    assert_real(element, "Identity Data", "MaxX", 4.0);
    assert_real(element, "Identity Data", "MaxY", 3.0);
    assert_text(element, "Level", "Name", "Ground");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "plate.created");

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

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Plate,
        plate_payload(p(0.0, 0.0, 0.0), p(2.0, 1.0, 0.0), 0.5, None),
    )
    .expect("auto-named PLATE");
    let second = EntityId(outcome.objects[0].0);
    let element = drawing(&app).bim_element(second).expect("second plate");
    assert_native_element(element, "steel_plate", "Plate 1");
}

#[test]
fn plate_refusals_leave_the_document_untouched() {
    let (mut app, mut session) = app_with(Vec::new());
    with_modeler(&mut app);
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Plate,
        plate_payload(p(1.0, 1.0, 0.0), p(1.0, 1.0, 0.0), 0.25, None),
        "plate.rect",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Plate,
        plate_payload(p(0.0, 0.0, 0.0), p(2.0, 1.0, 0.0), 0.0, None),
        "plate.thickness",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Plate,
        plate_payload(p(0.0, 0.0, 0.0), p(2.0, 1.0, 0.0), 0.25, Some("   ")),
        "plate.name",
    );

    let (mut app, mut session) = app_with(Vec::new());
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Plate,
        plate_payload(p(0.0, 0.0, 0.0), p(2.0, 1.0, 0.0), 0.25, None),
        "unsupported-runtime: solid-modeler",
    );
}

#[test]
fn bolts_places_round_shanks_and_heads_in_one_transaction() {
    let (mut app, mut session) = app_with(Vec::new());
    let calls = with_modeler(&mut app);
    let before = drawing(&app).revision();
    let undo_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Bolts,
        bolts_payload(
            p(0.0, 0.0, 1.0),
            p(4.0, 0.0, 1.0),
            0.5,
            1.0,
            3,
            Some("Bolt row"),
        ),
    )
    .expect("BOLTS");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), undo_before + 1);
    assert_eq!(entity_count(&app), 6);
    assert_eq!(outcome.objects.len(), 6);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 6);
        // Shank and head of each bolt, in order.
        for index in 0..3 {
            let x = 2.0 * index as f64;
            let shank = &calls[index * 2];
            assert_eq!(shank.direction, p(0.0, 0.0, 1.0));
            assert_eq!(shank.distance, 1.0);
            assert_eq!(shank.curves, 1);
            let BrepCurve::Circle {
                center,
                radius,
                normal,
                ..
            } = &shank.profile[0]
            else {
                panic!("the shank profile must be a circle");
            };
            assert_eq!(center, &p(x, 0.0, 1.0), "shank {index}");
            assert_eq!(normal, &p(0.0, 0.0, 1.0));
            assert!((radius - 0.25).abs() < 1e-12);
            let head = &calls[index * 2 + 1];
            assert_eq!(head.direction, p(0.0, 0.0, 1.0));
            assert!((head.distance - 0.3).abs() < 1e-12);
            let BrepCurve::Circle { center, radius, .. } = &head.profile[0] else {
                panic!("the head profile must be a circle");
            };
            assert_eq!(center, &p(x, 0.0, 2.0), "head {index}");
            assert!((radius - 0.4).abs() < 1e-12);
        }
    }
    let id = EntityId(outcome.objects[0].0);
    let element = drawing(&app).bim_element(id).expect("group identity");
    assert_native_element(element, "steel_bolt", "Bolt row");
    assert_int(element, "Dimensions", "Count", 3);
    assert_real(element, "Dimensions", "Diameter", 0.5);
    assert_real(element, "Dimensions", "ShankLength", 1.0);
    assert_real(element, "Dimensions", "HeadDiameter", 0.8);
    assert_real(element, "Dimensions", "HeadHeight", 0.3);
    assert_real(element, "Dimensions", "Spacing", 2.0);
    assert_real(element, "Dimensions", "SegmentLength", 4.0);
    for object in &outcome.objects[1..] {
        assert!(
            drawing(&app).bim_element(EntityId(object.0)).is_none(),
            "only the first shank carries the group identity"
        );
    }
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "bolts.created");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(entity_count(&app), 0);
    assert!(drawing(&app).bim_element(id).is_none());
    assert_eq!(undo_depth(&app), undo_before);
}

#[test]
fn bolts_refusals_leave_the_document_untouched() {
    let (mut app, mut session) = app_with(Vec::new());
    with_modeler(&mut app);
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Bolts,
        bolts_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 1.0), 0.5, 1.0, 1, None),
        "bolts.plane",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Bolts,
        bolts_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.5, 1.0, 0, None),
        "bolts.count",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Bolts,
        bolts_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.5, 1.0, 65, None),
        "bolts.count",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Bolts,
        bolts_payload(p(0.0, 0.0, 0.0), p(0.0, 0.0, 0.0), 0.5, 1.0, 2, None),
        "bolts.segment",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Bolts,
        bolts_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.0, 1.0, 1, None),
        "bolts.diameter",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Bolts,
        bolts_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.5, 0.0, 1, None),
        "bolts.length",
    );

    // One bolt needs no segment length, so a single bolt at one point is legal.
    let (mut app, mut session) = app_with(Vec::new());
    with_modeler(&mut app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Bolts,
        bolts_payload(p(0.0, 0.0, 0.0), p(0.0, 0.0, 0.0), 0.5, 1.0, 1, None),
    )
    .expect("single bolt");
    assert_eq!(entity_count(&app), 2);
    let element = drawing(&app)
        .bim_element(EntityId(outcome.objects[0].0))
        .expect("single bolt identity");
    assert_int(element, "Dimensions", "Count", 1);
    assert_real(element, "Dimensions", "Spacing", 0.0);

    let (mut app, mut session) = app_with(Vec::new());
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Bolts,
        bolts_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.5, 1.0, 1, None),
        "unsupported-runtime: solid-modeler",
    );
}

#[test]
fn welds_extrudes_a_triangular_prism_along_the_segment_and_undoes() {
    let (mut app, mut session) = app_with(Vec::new());
    let calls = with_modeler(&mut app);
    let before = drawing(&app).revision();
    let undo_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Welds,
        welds_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.5, Some("Weld A")),
    )
    .expect("WELDS");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), undo_before + 1);
    assert_eq!(entity_count(&app), 1);
    assert_eq!(outcome.objects.len(), 1);
    let id = EntityId(outcome.objects[0].0);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].direction, p(1.0, 0.0, 0.0));
        assert_eq!(calls[0].distance, 2.0);
        assert_eq!(calls[0].curves, 3);
        let root = p(0.0, 0.0, 0.0);
        let side = p(0.0, -0.5, 0.0);
        let up = p(0.0, 0.0, 0.5);
        let expected = [(root, side), (side, up), (up, root)];
        for (index, (start, end)) in expected.iter().enumerate() {
            let BrepCurve::Line {
                start: actual_start,
                end: actual_end,
            } = &calls[0].profile[index]
            else {
                panic!("the weld profile must be three straight lines");
            };
            assert_eq!(actual_start, start, "weld corner {index}");
            assert_eq!(actual_end, end, "weld edge {index}");
        }
    }
    let element = drawing(&app).bim_element(id).expect("weld identity");
    assert_native_element(element, "steel_weld", "Weld A");
    assert_real(element, "Dimensions", "Length", 2.0);
    assert_real(element, "Dimensions", "Leg", 0.5);
    assert_real(element, "Dimensions", "Area", 0.125);
    assert_real(element, "Dimensions", "Volume", 0.25);
    assert_text(element, "Identity Data", "Category", "steel_weld");
    assert_real(element, "Identity Data", "StartX", 0.0);
    assert_real(element, "Identity Data", "EndX", 2.0);
    assert_eq!(outcome.diagnostics[0].code, "welds.created");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(entity_count(&app), 0);
    assert!(drawing(&app).bim_element(id).is_none());
    assert_eq!(undo_depth(&app), undo_before);
}

#[test]
fn welds_refusals_leave_the_document_untouched() {
    let (mut app, mut session) = app_with(Vec::new());
    with_modeler(&mut app);
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Welds,
        welds_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.0, None),
        "welds.leg",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Welds,
        welds_payload(p(1.0, 1.0, 1.0), p(1.0, 1.0, 1.0), 0.5, None),
        "welds.direction",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Welds,
        welds_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.5, Some("   ")),
        "welds.name",
    );
    let (mut app, mut session) = app_with(Vec::new());
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Welds,
        welds_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.5, None),
        "unsupported-runtime: solid-modeler",
    );
}
