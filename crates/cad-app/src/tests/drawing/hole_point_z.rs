//! `HOLE POINT` point-z top-plane contracts.
//!
//! When the selected sketch point's `z` lies **strictly** inside the body's
//! display-bounding z span, the point form cuts downward from that z plane:
//! the blind depth starts there, the `THROUGH` length is the drop to `min.z`
//! plus `max(drop * 0.25, 1.0)`, the `CBORE`/`CSINK` cutters start there and
//! the `THREAD` circle sits there. A point `z` on either z bound or outside
//! the span keeps the body top (the pre-existing behaviour). The fake modeler
//! from `hole.rs` records the cut requests; the real kernel is not linked.
//!
//! The body here is a `[0, 10]^3` exact box so the point `(5, 5, 6)` is
//! strictly inside the z span `0..10` and the old body-top `10` is clearly
//! distinguishable from the new top `6`.

use super::*;
use cad_domain::{BrepCurve, BrepData, BrepShell, Point3, SemanticGeometry};
use cad_kernel_adapter::PrimitiveSpec;
use std::sync::{Arc, Mutex};

use super::extrude_profile::refusal_text;
use super::hole::{
    hole_fixture_with, run_hole, select, stored_shell_id, HoleCall, BODY, SHIFTED_SHELL,
};
use super::solids::{p, plane_face};

const POINT_ID: u128 = 1601;

/// A `[0, 10]^3` exact box: the optional `plane_face` helper builds the six
/// outward-wound planar faces, and the real tessellator turns them into a
/// display mesh whose bounds are `min = (0, 0, 0)`, `max = (10, 10, 10)`.
fn ten_box() -> BrepData {
    let corners = [
        p(0.0, 0.0, 0.0),
        p(10.0, 0.0, 0.0),
        p(10.0, 10.0, 0.0),
        p(0.0, 10.0, 0.0),
        p(0.0, 0.0, 10.0),
        p(10.0, 0.0, 10.0),
        p(10.0, 10.0, 10.0),
        p(0.0, 10.0, 10.0),
    ];
    let cycles: [&[usize]; 6] = [
        &[0, 3, 2, 1],
        &[4, 5, 6, 7],
        &[0, 1, 5, 4],
        &[1, 2, 6, 5],
        &[2, 3, 7, 6],
        &[3, 0, 4, 7],
    ];
    let faces = cycles
        .iter()
        .enumerate()
        .map(|(id, cycle)| {
            let points: Vec<Point3> = cycle.iter().map(|&index| corners[index]).collect();
            plane_face(id as u32, &points)
        })
        .collect();
    BrepData {
        shells: vec![BrepShell { id: 0, faces }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    }
}

fn ten_target(id: u128) -> DbEntity {
    let body = crate::app_drawing::solids::solid_body(ten_box(), None)
        .expect("the [0, 10]^3 box tessellates");
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(body)),
        draw_order: id as i64,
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

/// `HOLE POINT 5 2` at `(5, 5, z)` with NaN payload XY placeholders.
fn point_hole() -> HoleInput {
    HoleInput {
        x: f64::NAN,
        y: f64::NAN,
        diameter: 5.0,
        depth: Some(2.0),
        counterbore: None,
        countersink: None,
        center_from_point: true,
        center_from_face: false,
        thread_nominal: None,
        thread_standard: None,
    }
}

fn fixture_with_point(point_z: f64) -> (Application, SessionState, Arc<Mutex<Vec<HoleCall>>>) {
    hole_fixture_with(vec![
        ten_target(BODY),
        point_entity(POINT_ID, 5.0, 5.0, point_z),
    ])
}

/// Extract `(center, radius, distance)` from one recorded extrusion, pinning
/// the world `-Z` cut direction.
fn circle_of(call: &HoleCall) -> (Point3, f64, f64) {
    let HoleCall::Extrude {
        profile,
        direction,
        distance,
    } = call
    else {
        panic!("a circle cutter must be an extrusion, got {call:?}");
    };
    let BrepCurve::Circle { center, radius, .. } = &profile[0] else {
        panic!("the extrusion profile must be a circle");
    };
    assert!(direction.x.abs() < 1e-9);
    assert!(direction.y.abs() < 1e-9);
    assert!((direction.z + 1.0).abs() < 1e-9, "the cut runs along -Z");
    (*center, *radius, *distance)
}

fn entity_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count()
}

#[test]
fn hole_point_inside_z_cuts_a_blind_hole_from_the_point_plane() {
    let (mut app, mut session, calls) = fixture_with_point(6.0);
    select(&mut session, vec![ref_of(POINT_ID), ref_of(BODY)]);
    let before_revision = revision(&app);
    let before_entities = entity_count(&app);
    let outcome = run_hole(&mut app, &mut session, point_hole()).expect("HOLE POINT inside z");
    assert_eq!(outcome.objects, vec![ObjectId(BODY)]);
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(
        entity_count(&app),
        before_entities,
        "the target is replaced in place, not duplicated"
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "hole.applied"),
        "the success is reported"
    );
    assert_eq!(
        stored_shell_id(&app),
        SHIFTED_SHELL,
        "the subtract result was stored"
    );

    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 2, "one extrude then one subtract");
    let (center, radius, distance) = circle_of(&recorded[0]);
    assert!((center.x - 5.0).abs() < 1e-9);
    assert!((center.y - 5.0).abs() < 1e-9);
    assert!(
        (center.z - 6.0).abs() < 1e-9,
        "the hole top is the point's z plane, not the body top 10"
    );
    assert!((radius - 2.5).abs() < 1e-9);
    assert!(
        (distance - 2.0).abs() < 1e-9,
        "the blind depth is used as given"
    );
    assert!(
        (center.z - distance - 4.0).abs() < 1e-9,
        "the blind cut spans z in [4, 6]"
    );
    assert!(matches!(recorded[1], HoleCall::Subtract { .. }));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(
        stored_shell_id(&app),
        0,
        "one undo restores the exact pre-hole body"
    );
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn hole_point_inside_z_through_depth_starts_at_the_point_plane() {
    let (mut app, mut session, calls) = fixture_with_point(6.0);
    select(&mut session, vec![ref_of(BODY), ref_of(POINT_ID)]);
    run_hole(
        &mut app,
        &mut session,
        HoleInput {
            depth: None,
            ..point_hole()
        },
    )
    .expect("HOLE POINT THROUGH inside z");
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 2, "one extrude then one subtract");
    let (center, radius, distance) = circle_of(&recorded[0]);
    assert!((center.z - 6.0).abs() < 1e-9, "the hole top is z = 6");
    // drop = 6 - 0 = 6, margin = max(6 * 0.25, 1.0) = 1.5, distance = 7.5.
    assert!(
        (distance - 7.5).abs() < 1e-9,
        "THROUGH depth = (6 - 0) + max(6 * 0.25, 1.0) = 7.5, not the old 10 + 2.5"
    );
    assert!(
        (center.z - distance - (-1.5)).abs() < 1e-9,
        "the through cut ends below the body bottom 0"
    );
    assert!((radius - 2.5).abs() < 1e-9);
    assert_eq!(stored_shell_id(&app), SHIFTED_SHELL);
}

#[test]
fn hole_point_inside_z_counterbore_and_countersink_follow_the_point_plane() {
    // `CBORE 8 1`: the wide counterbore spans z in [5, 6], the main hole [4, 6].
    let (mut app, mut session, calls) = fixture_with_point(6.0);
    select(&mut session, vec![ref_of(BODY), ref_of(POINT_ID)]);
    run_hole(
        &mut app,
        &mut session,
        HoleInput {
            counterbore: Some(HoleCounterbore {
                diameter: 8.0,
                depth: 1.0,
            }),
            ..point_hole()
        },
    )
    .expect("HOLE POINT CBORE inside z");
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 4, "extrude, subtract, extrude, subtract");
    let (cb_center, cb_radius, cb_depth) = circle_of(&recorded[0]);
    assert!(
        (cb_center.z - 6.0).abs() < 1e-9,
        "the counterbore top is z = 6"
    );
    assert!((cb_depth - 1.0).abs() < 1e-9);
    assert!(
        (cb_center.z - cb_depth - 5.0).abs() < 1e-9,
        "the counterbore spans z in [5, 6]"
    );
    assert!((cb_radius - 4.0).abs() < 1e-9);
    assert!(matches!(recorded[1], HoleCall::Subtract { .. }));
    let (main_center, main_radius, main_depth) = circle_of(&recorded[2]);
    assert!(
        (main_center.z - 6.0).abs() < 1e-9,
        "the main hole top is z = 6"
    );
    assert!((main_depth - 2.0).abs() < 1e-9);
    assert!(
        (main_center.z - main_depth - 4.0).abs() < 1e-9,
        "the main hole spans z in [4, 6]"
    );
    assert!((main_radius - 2.5).abs() < 1e-9);
    assert!(matches!(recorded[3], HoleCall::Subtract { .. }));

    // `CSINK 8 90` on a blind depth 2: cone height = (4 - 2.5) / tan 45° = 1.5,
    // so the cone bottom is z = 4.5 and its mouth is the point plane z = 6.
    let (mut app_cs, mut session_cs, calls_cs) = fixture_with_point(6.0);
    select(&mut session_cs, vec![ref_of(POINT_ID), ref_of(BODY)]);
    run_hole(
        &mut app_cs,
        &mut session_cs,
        HoleInput {
            countersink: Some(HoleCountersink {
                diameter: 8.0,
                angle: 90.0,
            }),
            ..point_hole()
        },
    )
    .expect("HOLE POINT CSINK inside z");
    let recorded = calls_cs.lock().unwrap().clone();
    assert_eq!(recorded.len(), 4, "cone, subtract, extrude, subtract");
    let HoleCall::Primitive {
        spec:
            PrimitiveSpec::Cone {
                origin,
                radius_bottom,
                radius_top,
                height,
            },
    } = &recorded[0]
    else {
        panic!("the first call must be the countersink cone primitive");
    };
    assert!((origin.z - 4.5).abs() < 1e-9, "cone bottom z = 6 - 1.5");
    assert!(
        (origin.z + height - 6.0).abs() < 1e-9,
        "the cone mouth sits on the point plane z = 6"
    );
    assert!((height - 1.5).abs() < 1e-9);
    assert!((radius_bottom - 2.5).abs() < 1e-9);
    assert!((radius_top - 4.0).abs() < 1e-9);
    assert!(matches!(recorded[1], HoleCall::Subtract { .. }));
    let (main_center, _, _) = circle_of(&recorded[2]);
    assert!((main_center.z - 6.0).abs() < 1e-9);
}

#[test]
fn hole_point_inside_z_thread_circle_is_centred_on_the_point_plane() {
    let (mut app, mut session, calls) = fixture_with_point(6.0);
    select(&mut session, vec![ref_of(POINT_ID), ref_of(BODY)]);
    let outcome = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            thread_nominal: Some(6.0),
            thread_standard: None,
            ..point_hole()
        },
    )
    .expect("HOLE POINT THREAD inside z");
    assert_eq!(
        calls.lock().unwrap().len(),
        2,
        "THREAD adds no kernel call on the inside-z point form"
    );
    let circles: Vec<_> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| matches!(&entity.geometry, SemanticGeometry::Circle { .. }))
        .cloned()
        .collect();
    assert_eq!(circles.len(), 1, "exactly one cosmetic thread circle");
    let circle = &circles[0];
    let SemanticGeometry::Circle {
        center,
        normal,
        radius,
    } = &circle.geometry
    else {
        unreachable!("the filter keeps only CIRCLE rows");
    };
    assert!((center.x - 5.0).abs() < 1e-9);
    assert!((center.y - 5.0).abs() < 1e-9);
    assert!(
        (center.z - 6.0).abs() < 1e-9,
        "the thread circle centre z equals the hole top z = 6"
    );
    assert!((radius - 3.0).abs() < 1e-9, "radius = nominal / 2");
    assert!(
        normal.x.abs() < 1e-9 && normal.y.abs() < 1e-9 && (normal.z - 1.0).abs() < 1e-9,
        "the circle normal is world +Z"
    );
    let attributes = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_render_attributes(circle.id);
    assert!(
        attributes.construction,
        "the circle is construction geometry"
    );
    assert_eq!(
        outcome.objects,
        vec![ObjectId(BODY), ObjectId(circle.id.0)],
        "the outcome carries the replaced body and the circle"
    );
    let thread = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "hole.thread")
        .expect("a hole.thread diagnostic");
    assert_eq!(
        thread.message,
        "cosmetic thread Ø6 (construction circle) at the hole top"
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "hole.applied"));
}

#[test]
fn hole_point_on_or_outside_the_z_bounds_keeps_the_body_top() {
    // The explicit-centre form is the no-point-z baseline: it cuts from the
    // body top 10.
    let (mut app_old, mut session_old, calls_old) = hole_fixture_with(vec![ten_target(BODY)]);
    select(&mut session_old, vec![ref_of(BODY)]);
    run_hole(
        &mut app_old,
        &mut session_old,
        HoleInput {
            x: 5.0,
            y: 5.0,
            diameter: 5.0,
            depth: Some(2.0),
            counterbore: None,
            countersink: None,
            center_from_point: false,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        },
    )
    .expect("explicit HOLE");
    let explicit_calls = calls_old.lock().unwrap().clone();
    let (center, _, _) = circle_of(&explicit_calls[0]);
    assert!(
        (center.z - 10.0).abs() < 1e-9,
        "the explicit form uses the body top"
    );

    // Body z span is 0..10: both bounds (0 and 10), above (12) and below (-3)
    // all keep the old body-top cut, byte-for-byte equal to the explicit form.
    for point_z in [0.0, 10.0, 12.0, -3.0] {
        let (mut app, mut session, calls) = fixture_with_point(point_z);
        select(&mut session, vec![ref_of(POINT_ID), ref_of(BODY)]);
        run_hole(&mut app, &mut session, point_hole())
            .unwrap_or_else(|error| panic!("point z {point_z}: {error:?}"));
        assert_eq!(
            calls.lock().unwrap().clone(),
            explicit_calls,
            "point z {point_z} on/outside the body span keeps the body-top cut"
        );
    }
}

#[test]
fn hole_point_inside_z_but_outside_xy_still_refuses_as_outside_body() {
    let (mut app, mut session, calls) = hole_fixture_with(vec![
        ten_target(BODY),
        point_entity(POINT_ID, 12.0, 5.0, 6.0),
    ]);
    select(&mut session, vec![ref_of(POINT_ID), ref_of(BODY)]);
    let before = revision(&app);
    let before_entities = entity_count(&app);
    let error = run_hole(&mut app, &mut session, point_hole()).expect_err("outside XY");
    assert!(refusal_text(error).starts_with("hole.outside_body"));
    assert_eq!(revision(&app), before);
    assert_eq!(entity_count(&app), before_entities, "no entity written");
    assert_eq!(stored_shell_id(&app), 0);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(calls.lock().unwrap().is_empty(), "no kernel call");
}

#[test]
fn hole_point_inside_z_blind_depth_is_not_clamped_to_the_body_bottom() {
    // The pre-existing blind-hole semantics put no containment check on the
    // depth; with the hole top at z = 6 a depth 8 reaches z = -2, past the
    // body bottom 0, and is still cut as given.
    let (mut app, mut session, calls) = fixture_with_point(6.0);
    select(&mut session, vec![ref_of(BODY), ref_of(POINT_ID)]);
    run_hole(
        &mut app,
        &mut session,
        HoleInput {
            depth: Some(8.0),
            ..point_hole()
        },
    )
    .expect("a blind depth past the body bottom is allowed");
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 2);
    let (center, radius, distance) = circle_of(&recorded[0]);
    assert!(
        (center.z - 6.0).abs() < 1e-9,
        "the hole top is the point plane"
    );
    assert!(
        (distance - 8.0).abs() < 1e-9,
        "the blind depth is used as given, with no clamp to the body bottom"
    );
    assert!(
        (center.z - distance - (-2.0)).abs() < 1e-9,
        "the blind cut reaches z = -2, below the body bottom 0"
    );
    assert!((radius - 2.5).abs() < 1e-9);
    assert_eq!(stored_shell_id(&app), SHIFTED_SHELL);
}
