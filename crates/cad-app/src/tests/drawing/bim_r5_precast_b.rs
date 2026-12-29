//! Round-5 precast concrete commands: `PRECASTCONNECTION` and `PRECASTSEGMENT`.
//!
//! Both commands are pinned against the shared fake extrude modeler: the tests
//! check validation, profile construction, extrusion arguments, psets, the one
//! transaction/one undo step and that every refusal happens before the
//! transaction (zero revision, zero new entities, zero undo steps).

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    add_ground_level, assert_native_element, assert_real, assert_refusal, assert_text, drawing,
    entity_count, execute, p, undo_depth, value_in,
};
use super::extrude_profile::{app_with, with_modeler, ExtrudeCall};
use super::*;
use cad_db::{BimElement, BimValue};
use cad_domain::BrepCurve;

fn assert_int(element: &BimElement, set: &str, name: &str, expected: i64) {
    match value_in(element, set, name) {
        BimValue::Integer(value) => assert_eq!(*value, expected, "{set}.{name}"),
        other => panic!("expected integer `{set}.{name}`, got {other:?}"),
    }
}

fn connection_payload(center: Point3, size: f64, name: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::PrecastConnection(PrecastConnectionInput {
        center,
        size,
        name: name.map(str::to_string),
    }))
}

fn segment_payload(
    start: Point3,
    end: Point3,
    count: usize,
    thickness: f64,
    height: f64,
    name: Option<&str>,
) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::PrecastSegment(PrecastSegmentInput {
        start,
        end,
        count,
        thickness,
        height,
        name: name.map(str::to_string),
    }))
}

fn same_point(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9 && (a.z - b.z).abs() < 1e-9
}

/// Four straight lines `corners[i] -> corners[i + 1]` forming a closed loop.
fn assert_profile(call: &ExtrudeCall, corners: [Point3; 4]) {
    assert_eq!(call.curves, 4, "the prism footprint must have four curves");
    assert_eq!(call.profile.len(), 4);
    for (index, expected) in corners.iter().enumerate() {
        let BrepCurve::Line { start, end } = &call.profile[index] else {
            panic!("the prism footprint must be four straight lines");
        };
        assert!(
            same_point(*start, *expected),
            "corner {index}: expected {expected:?}, got {start:?}"
        );
        assert!(
            same_point(*end, corners[(index + 1) % 4]),
            "edge {index} must close the loop"
        );
    }
}

#[test]
fn precast_connection_builds_a_centered_cube_with_bim_identity_and_undoes() {
    let (mut app, mut session) = app_with(Vec::new());
    let calls = with_modeler(&mut app);
    add_ground_level(&mut app, &mut session);
    let revision_before = drawing(&app).revision();
    let entities_before = entity_count(&app);
    let undo_before = undo_depth(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::PrecastConnection,
        connection_payload(p(10.0, 20.0, 0.0), 1.5, Some("Precast A")),
    )
    .expect("PRECASTCONNECTION");
    assert_eq!(drawing(&app).revision(), Revision(revision_before.0 + 1));
    assert_eq!(undo_depth(&app), undo_before + 1);
    assert_eq!(entity_count(&app), entities_before + 1);
    assert_eq!(outcome.objects.len(), 1);
    let id = EntityId(outcome.objects[0].0);
    let entity = drawing(&app).entity(id).expect("connection body");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    assert!(matches!(entity.geometry, SemanticGeometry::Body3d(_)));

    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].direction, p(0.0, 0.0, 1.0));
        assert_eq!(calls[0].distance, 1.5);
        // The footprint is centered on (10, 20) on z = 0 - 1.5 / 2.
        assert_profile(
            &calls[0],
            [
                p(9.25, 19.25, -0.75),
                p(10.75, 19.25, -0.75),
                p(10.75, 20.75, -0.75),
                p(9.25, 20.75, -0.75),
            ],
        );
    }

    let element = drawing(&app).bim_element(id).expect("connection identity");
    assert_native_element(element, "precast_connection", "Precast A");
    assert_real(element, "Dimensions", "Size", 1.5);
    assert_real(element, "Dimensions", "Volume", 3.375);
    assert_text(element, "Identity Data", "Category", "precast_connection");
    assert_text(element, "Identity Data", "Name", "Precast A");
    assert_real(element, "Identity Data", "CenterX", 10.0);
    assert_real(element, "Identity Data", "CenterY", 20.0);
    assert_real(element, "Identity Data", "CenterZ", 0.0);
    assert_text(element, "Level", "Name", "Ground");
    assert_real(element, "Level", "BaseOffset", 0.0);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "precastconnection.created");
    assert_eq!(outcome.diagnostics[0].object, Some(outcome.objects[0]));
    assert!(outcome.diagnostics[0].message.contains("Precast A"));
    assert!(outcome.diagnostics[0].message.contains("size 1.5"));
    assert!(outcome.diagnostics[0].message.contains("(10, 20, 0)"));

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

    // The auto name counts existing `precast_connection` elements; the undone
    // one is gone, so the next free name is `<prefix> 1`. A center that is not
    // on a level produces no `Level` pset.
    calls.lock().unwrap().clear();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::PrecastConnection,
        connection_payload(p(-2.0, 3.0, 4.0), 2.0, None),
    )
    .expect("auto-named PRECASTCONNECTION");
    assert_eq!(outcome.objects.len(), 1);
    let second = EntityId(outcome.objects[0].0);
    let element = drawing(&app)
        .bim_element(second)
        .expect("second connection");
    assert_native_element(element, "precast_connection", "PrecastConnection 1");
    assert_real(element, "Dimensions", "Size", 2.0);
    assert_real(element, "Dimensions", "Volume", 8.0);
    assert_real(element, "Identity Data", "CenterX", -2.0);
    assert_real(element, "Identity Data", "CenterY", 3.0);
    assert_real(element, "Identity Data", "CenterZ", 4.0);
    assert!(
        element.psets.iter().all(|set| set.name != "Level"),
        "no level matches z = 4.0"
    );
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].direction, p(0.0, 0.0, 1.0));
        assert_eq!(calls[0].distance, 2.0);
        assert_profile(
            &calls[0],
            [
                p(-3.0, 2.0, 3.0),
                p(-1.0, 2.0, 3.0),
                p(-1.0, 4.0, 3.0),
                p(-3.0, 4.0, 3.0),
            ],
        );
    }
}

#[test]
fn precast_connection_refusals_leave_the_document_untouched() {
    let (mut app, mut session) = app_with(Vec::new());
    let calls = with_modeler(&mut app);
    for (payload, marker) in [
        (
            connection_payload(p(0.0, 0.0, 0.0), 0.0, None),
            "precastconnection.size",
        ),
        (
            connection_payload(p(0.0, 0.0, 0.0), -1.0, None),
            "precastconnection.size",
        ),
        (
            connection_payload(p(0.0, 0.0, 0.0), f64::NAN, None),
            "precastconnection.size",
        ),
        (
            connection_payload(p(f64::NAN, 0.0, 0.0), 1.0, None),
            "precastconnection.point",
        ),
        (
            connection_payload(p(0.0, f64::INFINITY, 0.0), 1.0, None),
            "precastconnection.point",
        ),
        (
            connection_payload(p(0.0, 0.0, 0.0), 1.0, Some("   ")),
            "precastconnection.name",
        ),
        (CommandPayload::None, "precastconnection.payload"),
    ] {
        assert_refusal(
            &mut app,
            &mut session,
            CommandId::PrecastConnection,
            payload,
            marker,
        );
    }
    assert!(calls.lock().unwrap().is_empty(), "no modeler call is made");

    let (mut app, mut session) = app_with(Vec::new());
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::PrecastConnection,
        connection_payload(p(0.0, 0.0, 0.0), 1.0, None),
        "unsupported-runtime: solid-modeler",
    );
}

#[test]
fn precast_segment_splits_the_baseline_into_centered_prisms_in_one_transaction() {
    let (mut app, mut session) = app_with(Vec::new());
    let calls = with_modeler(&mut app);
    add_ground_level(&mut app, &mut session);
    let revision_before = drawing(&app).revision();
    let entities_before = entity_count(&app);
    let undo_before = undo_depth(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::PrecastSegment,
        segment_payload(
            p(0.0, 0.0, 0.0),
            p(6.0, 0.0, 0.0),
            2,
            0.6,
            0.5,
            Some("Seg A"),
        ),
    )
    .expect("PRECASTSEGMENT");
    assert_eq!(drawing(&app).revision(), Revision(revision_before.0 + 1));
    assert_eq!(undo_depth(&app), undo_before + 1);
    assert_eq!(entity_count(&app), entities_before + 2);
    assert_eq!(outcome.objects.len(), 2);
    let first = EntityId(outcome.objects[0].0);
    let second = EntityId(outcome.objects[1].0);
    for id in [first, second] {
        let entity = drawing(&app).entity(id).expect("segment body");
        assert_eq!(entity.object.type_key, "AcDb3dSolid");
        assert!(matches!(entity.geometry, SemanticGeometry::Body3d(_)));
    }
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        for call in calls.iter() {
            assert_eq!(call.direction, p(0.0, 0.0, 1.0));
            assert_eq!(call.distance, 0.5);
        }
        // Each segment is centered on its sub-baseline: 0.3 to either side.
        assert_profile(
            &calls[0],
            [
                p(0.0, 0.3, 0.0),
                p(3.0, 0.3, 0.0),
                p(3.0, -0.3, 0.0),
                p(0.0, -0.3, 0.0),
            ],
        );
        assert_profile(
            &calls[1],
            [
                p(3.0, 0.3, 0.0),
                p(6.0, 0.3, 0.0),
                p(6.0, -0.3, 0.0),
                p(3.0, -0.3, 0.0),
            ],
        );
    }

    let element = drawing(&app)
        .bim_element(first)
        .expect("first segment carries the group identity");
    assert!(
        drawing(&app).bim_element(second).is_none(),
        "only the first segment carries the group identity"
    );
    assert_native_element(element, "precast_segment", "Seg A");
    assert_int(element, "Dimensions", "Count", 2);
    assert_real(element, "Dimensions", "Length", 6.0);
    assert_real(element, "Dimensions", "SegmentLength", 3.0);
    assert_real(element, "Dimensions", "Thickness", 0.6);
    assert_real(element, "Dimensions", "Height", 0.5);
    assert_real(element, "Dimensions", "Volume", 1.8);
    assert_text(element, "Identity Data", "Category", "precast_segment");
    assert_text(element, "Identity Data", "Name", "Seg A");
    assert_real(element, "Identity Data", "StartX", 0.0);
    assert_real(element, "Identity Data", "StartY", 0.0);
    assert_real(element, "Identity Data", "StartZ", 0.0);
    assert_real(element, "Identity Data", "EndX", 6.0);
    assert_real(element, "Identity Data", "EndY", 0.0);
    assert_real(element, "Identity Data", "EndZ", 0.0);
    assert_text(element, "Level", "Name", "Ground");
    assert_real(element, "Level", "BaseOffset", 0.0);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "precastsegment.created");
    assert_eq!(outcome.diagnostics[0].object, Some(outcome.objects[0]));
    assert!(outcome.diagnostics[0].message.contains("Seg A"));
    assert!(outcome.diagnostics[0].message.contains("2 segment(s)"));
    assert!(outcome.diagnostics[0].message.contains("length 6"));
    assert!(outcome.diagnostics[0].message.contains("thickness 0.6"));
    assert!(outcome.diagnostics[0].message.contains("height 0.5"));

    // One undo removes every segment body and the pair's BIM identity.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(drawing(&app).entity(first).is_none());
    assert!(drawing(&app).entity(second).is_none());
    assert!(drawing(&app).bim_element(first).is_none());
    assert_eq!(undo_depth(&app), undo_before);
    assert_eq!(entity_count(&app), entities_before);

    // An angled baseline on a left-normal basis: the group is auto-named and
    // every segment stays symmetric about its own sub-baseline.
    calls.lock().unwrap().clear();
    let revision_before = drawing(&app).revision();
    let entities_before = entity_count(&app);
    let undo_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::PrecastSegment,
        segment_payload(p(1.0, 1.0, 0.0), p(4.0, 5.0, 0.0), 3, 1.0, 2.0, None),
    )
    .expect("auto-named angled PRECASTSEGMENT");
    assert_eq!(drawing(&app).revision(), Revision(revision_before.0 + 1));
    assert_eq!(outcome.objects.len(), 3);
    assert_eq!(entity_count(&app), entities_before + 3);
    assert_eq!(undo_depth(&app), undo_before + 1);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 3);
        // Unit direction is (3, 4) / 5 = (0.6, 0.8); the horizontal left
        // normal is (-0.8, 0.6), so the half-thickness offset is (-0.4, 0.3).
        let baseline = |t: f64| p(1.0 + 3.0 * t, 1.0 + 4.0 * t, 0.0);
        let side = |base: Point3, sign: f64| p(base.x - 0.4 * sign, base.y + 0.3 * sign, 0.0);
        for (index, call) in calls.iter().enumerate() {
            assert_eq!(call.direction, p(0.0, 0.0, 1.0));
            assert_eq!(call.distance, 2.0);
            let start = baseline(index as f64 / 3.0);
            let end = baseline((index + 1) as f64 / 3.0);
            assert_profile(
                call,
                [
                    side(start, 1.0),
                    side(end, 1.0),
                    side(end, -1.0),
                    side(start, -1.0),
                ],
            );
        }
    }
    let group = EntityId(outcome.objects[0].0);
    let element = drawing(&app).bim_element(group).expect("group identity");
    assert_native_element(element, "precast_segment", "PrecastSegment 1");
    assert_int(element, "Dimensions", "Count", 3);
    assert_real(element, "Dimensions", "Length", 5.0);
    assert_real(element, "Dimensions", "SegmentLength", 5.0 / 3.0);
    assert_real(element, "Dimensions", "Thickness", 1.0);
    assert_real(element, "Dimensions", "Height", 2.0);
    assert_real(element, "Dimensions", "Volume", 10.0);
    assert_real(element, "Identity Data", "StartX", 1.0);
    assert_real(element, "Identity Data", "StartY", 1.0);
    assert_real(element, "Identity Data", "EndX", 4.0);
    assert_real(element, "Identity Data", "EndY", 5.0);
    for object in &outcome.objects[1..] {
        assert!(
            drawing(&app).bim_element(EntityId(object.0)).is_none(),
            "only the first segment carries the group identity"
        );
    }

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo group");
    assert_eq!(entity_count(&app), entities_before);
    assert!(drawing(&app).bim_element(group).is_none());
    assert!(drawing(&app).entity(group).is_none());
}

#[test]
fn precast_segment_refusals_leave_the_document_untouched() {
    let (mut app, mut session) = app_with(Vec::new());
    let calls = with_modeler(&mut app);
    let baseline = |count: usize, thickness: f64, height: f64| {
        segment_payload(
            p(0.0, 0.0, 0.0),
            p(6.0, 0.0, 0.0),
            count,
            thickness,
            height,
            None,
        )
    };
    for (payload, marker) in [
        (baseline(0, 0.6, 0.5), "precastsegment.count"),
        (baseline(65, 0.6, 0.5), "precastsegment.count"),
        (
            segment_payload(p(1.0, 1.0, 0.0), p(1.0, 1.0, 0.0), 2, 0.6, 0.5, None),
            "precastsegment.length",
        ),
        (
            segment_payload(p(0.0, 0.0, 1.0), p(6.0, 0.0, 0.0), 2, 0.6, 0.5, None),
            "precastsegment.plane",
        ),
        (
            segment_payload(p(0.0, 0.0, 0.0), p(6.0, 0.0, 1.0), 2, 0.6, 0.5, None),
            "precastsegment.plane",
        ),
        (
            segment_payload(p(0.0, 0.0, 0.5), p(6.0, 0.0, 0.5), 2, 0.6, 0.5, None),
            "precastsegment.plane",
        ),
        (baseline(2, 0.0, 0.5), "precastsegment.thickness"),
        (baseline(2, f64::NAN, 0.5), "precastsegment.thickness"),
        (baseline(2, 0.6, 0.0), "precastsegment.height"),
        (baseline(2, 0.6, -1.0), "precastsegment.height"),
        (
            segment_payload(p(0.0, 0.0, 0.0), p(6.0, 0.0, 0.0), 2, 0.6, 0.5, Some("   ")),
            "precastsegment.name",
        ),
        (
            segment_payload(p(f64::NAN, 0.0, 0.0), p(6.0, 0.0, 0.0), 2, 0.6, 0.5, None),
            "precastsegment.point",
        ),
        (CommandPayload::None, "precastsegment.payload"),
    ] {
        assert_refusal(
            &mut app,
            &mut session,
            CommandId::PrecastSegment,
            payload,
            marker,
        );
    }
    assert!(calls.lock().unwrap().is_empty(), "no modeler call is made");

    let (mut app, mut session) = app_with(Vec::new());
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::PrecastSegment,
        baseline(2, 0.6, 0.5),
        "unsupported-runtime: solid-modeler",
    );
}

#[test]
fn precast_segment_accepts_the_count_boundaries_one_and_sixty_four() {
    let (mut app, mut session) = app_with(Vec::new());
    let calls = with_modeler(&mut app);
    let single = execute(
        &mut app,
        &mut session,
        CommandId::PrecastSegment,
        segment_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 1, 0.4, 0.3, None),
    )
    .expect("one segment");
    assert_eq!(single.objects.len(), 1);
    assert_eq!(entity_count(&app), 1);
    assert_eq!(undo_depth(&app), 1);
    let single_id = EntityId(single.objects[0].0);
    let element = drawing(&app)
        .bim_element(single_id)
        .expect("single segment identity");
    assert_native_element(element, "precast_segment", "PrecastSegment 1");
    assert_int(element, "Dimensions", "Count", 1);
    assert_real(element, "Dimensions", "Length", 2.0);
    assert_real(element, "Dimensions", "SegmentLength", 2.0);

    let undo_before = undo_depth(&app);
    let entities_before = entity_count(&app);
    let revision_before = drawing(&app).revision();
    let full = execute(
        &mut app,
        &mut session,
        CommandId::PrecastSegment,
        segment_payload(p(0.0, 0.0, 0.0), p(64.0, 0.0, 0.0), 64, 0.25, 1.0, None),
    )
    .expect("sixty-four segments");
    assert_eq!(full.objects.len(), 64);
    assert_eq!(entity_count(&app), entities_before + 64);
    assert_eq!(undo_depth(&app), undo_before + 1);
    assert_eq!(drawing(&app).revision(), Revision(revision_before.0 + 1));
    assert_eq!(calls.lock().unwrap().len(), 65);
    let group = EntityId(full.objects[0].0);
    let element = drawing(&app).bim_element(group).expect("group identity");
    assert_native_element(element, "precast_segment", "PrecastSegment 2");
    assert_int(element, "Dimensions", "Count", 64);
    assert_real(element, "Dimensions", "Length", 64.0);
    assert_real(element, "Dimensions", "SegmentLength", 1.0);
    assert_real(element, "Dimensions", "Volume", 16.0);
    assert!(
        full.objects[1..]
            .iter()
            .all(|object| drawing(&app).bim_element(EntityId(object.0)).is_none()),
        "only the first segment carries the group identity"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo group");
    assert_eq!(entity_count(&app), entities_before);
    assert!(drawing(&app).bim_element(group).is_none());
    assert!(drawing(&app).bim_element(single_id).is_some());
}
