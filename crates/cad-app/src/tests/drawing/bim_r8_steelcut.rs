//! Round-8 BIM steel end modifiers: `CORNERCUT` and `COPE`.
//!
//! The fixtures create a real `BEAM`/`BRACE` through the shared fake extrude
//! modeler and swap in a recording Boolean fake modeler that answers the one
//! `Boolean { op: Subtract, left, right }` request with a distinct marker box.
//! The contracts pin the cutter placement/size/corners, the exact declared
//! volume update, the kept psets, the one revision / one undo step and the
//! restoration on undo. Every refusal is checked for zero revision, zero
//! entity/BIM change, zero undo step and zero modeler call.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_refusal, assert_text, drawing, entity_count,
    execute, p, undo_depth, value_in,
};
use super::extrude_profile::{app_with, with_modeler};
use super::solids::{plane_face, unit_box};
use super::*;
use crate::command_payload::{CopeInput, CornerCutInput};
use cad_db::{BimElement, BimPatch, DbEntity};
use cad_domain::{
    BrepCurve, BrepData, BrepShell, BrepSurface, InstancePath, ObjectId, Point3, Revision,
    SemanticGeometry, SubElementId,
};
use cad_kernel_adapter::{
    brep_bounds, BooleanOp, MassAccuracy, ModelerCapabilities, ModelerPrimitives,
    SolidMassProperties, SolidModeler, SolidOperation, SolidOutcome, SolidProduct, SolidRequest,
    SolidResult,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

mod fixtures;
use fixtures::{
    add_point, assert_bounds, assert_has_points, assert_outward_planar_prism, assert_steel_refusal,
    cope_payload, cornercut_payload, create_member, cross_point, cutter_points, dot_point,
    member_brep, member_element, member_fixture, ref_of, result_box, scale_point, select,
    set_category, start_blocking_boolean, strip_start_end, sub_point, unique_points,
    with_boolean_modeler, FakeMassModeler, HEIGHT, LENGTH, MARGIN, WIDTH,
};

// ---- CORNERCUT ---------------------------------------------------------------

#[test]
fn cornercut_end_removes_the_positive_side_vertical_corner() {
    let (mut app, mut session, id, calls) = member_fixture(
        CommandId::Beam,
        p(0.0, 0.0, 2.0),
        p(6.0, 0.0, 2.0),
        "Beam A",
    );
    let before_revision = drawing(&app).revision();
    let before_undo = undo_depth(&app);
    let before_entities = entity_count(&app);
    let original_element = member_element(&app, id);
    let original_entity = drawing(&app).entity(id).expect("member row").clone();

    let leg = 0.1;
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CornerCut,
        cornercut_payload("end", leg),
    )
    .expect("CORNERCUT");
    assert_eq!(drawing(&app).revision(), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(
        entity_count(&app),
        before_entities,
        "the entity is replaced in place"
    );
    assert_eq!(outcome.objects, vec![ObjectId(id.0)]);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "cornercut.applied");
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("Beam A") && message.contains("END") && message.contains("0.1"),
        "{message}"
    );

    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1, "one exact Boolean subtract");
        assert_eq!(calls[0].op, BooleanOp::Subtract);
        assert_eq!(
            calls[0].left,
            unit_box(),
            "left is the member's exact B-rep"
        );
        assert_outward_planar_prism(&calls[0].right, 5);
        // +side is -Y and +vertical is +Z for this +X member: the corner is
        // (y = -Width/2, z = center_z + Height/2).
        assert_bounds(
            &calls[0].right,
            p(6.0 - leg, -WIDTH / 2.0, 2.0 + HEIGHT / 2.0 - leg),
            p(6.0 + MARGIN, 0.0, 2.0 + HEIGHT / 2.0),
        );
        let mut expected = Vec::new();
        for x in [6.0 - leg, 6.0 + MARGIN] {
            expected.push(p(x, -WIDTH / 2.0, 2.0 + HEIGHT / 2.0));
            expected.push(p(x, -WIDTH / 2.0 + leg, 2.0 + HEIGHT / 2.0));
            expected.push(p(x, -WIDTH / 2.0, 2.0 + HEIGHT / 2.0 - leg));
        }
        assert_has_points(&calls[0].right, &expected);
        assert_eq!(
            unique_points(&calls[0].right).len(),
            6,
            "one triangular prism has six corners"
        );
    }

    assert_eq!(
        member_brep(&app, id),
        result_box(),
        "the Boolean result was stored"
    );
    let entity = drawing(&app).entity(id).expect("member row");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    assert_eq!(entity.layer, original_entity.layer);
    assert_eq!(entity.space, original_entity.space);
    assert_eq!(entity.draw_order, original_entity.draw_order);

    let element = member_element(&app, id);
    assert_native_element(&element, "beam", "Beam A");
    assert_text(&element, "Identity Data", "Category", "beam");
    assert_text(&element, "Identity Data", "Name", "Beam A");
    assert_real(&element, "Identity Data", "StartX", 0.0);
    assert_real(&element, "Identity Data", "StartY", 0.0);
    assert_real(&element, "Identity Data", "StartZ", 2.0);
    assert_real(&element, "Identity Data", "EndX", 6.0);
    assert_real(&element, "Identity Data", "EndY", 0.0);
    assert_real(&element, "Identity Data", "EndZ", 2.0);
    assert_real(&element, "Dimensions", "Length", LENGTH);
    assert_real(&element, "Dimensions", "Width", WIDTH);
    assert_real(&element, "Dimensions", "Height", HEIGHT);
    assert_real(
        &element,
        "Dimensions",
        "Volume",
        WIDTH * HEIGHT * LENGTH - 0.5 * leg * leg * leg,
    );
    assert_real(&element, "Dimensions", "CornerCutLeg", leg);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(
        member_brep(&app, id),
        unit_box(),
        "undo restores the original body"
    );
    assert_eq!(
        member_element(&app, id),
        original_element,
        "undo restores the BIM row"
    );
}

#[test]
fn cornercut_start_uses_the_opposite_outward_axis_and_keeps_the_baseline() {
    let (mut app, mut session, id, calls) = member_fixture(
        CommandId::Beam,
        p(0.0, 0.0, 2.0),
        p(6.0, 0.0, 2.0),
        "Beam A",
    );
    let before_undo = undo_depth(&app);
    let original_element = member_element(&app, id);

    let leg = 0.05;
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CornerCut,
        cornercut_payload("START", leg),
    )
    .expect("CORNERCUT START");
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(outcome.objects, vec![ObjectId(id.0)]);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "cornercut.applied");
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("Beam A") && message.contains("START") && message.contains("0.05"),
        "{message}"
    );
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].left, unit_box());
        assert_outward_planar_prism(&calls[0].right, 5);
        assert_bounds(
            &calls[0].right,
            p(-MARGIN, -WIDTH / 2.0, 2.0 + HEIGHT / 2.0 - leg),
            p(leg, -WIDTH / 2.0 + leg, 2.0 + HEIGHT / 2.0),
        );
        let mut expected = Vec::new();
        for x in [-MARGIN, leg] {
            expected.push(p(x, -WIDTH / 2.0, 2.0 + HEIGHT / 2.0));
            expected.push(p(x, -WIDTH / 2.0 + leg, 2.0 + HEIGHT / 2.0));
            expected.push(p(x, -WIDTH / 2.0, 2.0 + HEIGHT / 2.0 - leg));
        }
        assert_has_points(&calls[0].right, &expected);
    }

    assert_eq!(member_brep(&app, id), result_box());
    let element = member_element(&app, id);
    assert_native_element(&element, "beam", "Beam A");
    assert_real(&element, "Identity Data", "StartX", 0.0);
    assert_real(&element, "Identity Data", "StartY", 0.0);
    assert_real(&element, "Identity Data", "StartZ", 2.0);
    assert_real(&element, "Identity Data", "EndX", 6.0);
    assert_real(&element, "Identity Data", "EndY", 0.0);
    assert_real(&element, "Identity Data", "EndZ", 2.0);
    assert_real(&element, "Dimensions", "Length", LENGTH);
    assert_real(
        &element,
        "Dimensions",
        "Volume",
        WIDTH * HEIGHT * LENGTH - 0.5 * leg * leg * leg,
    );
    assert_real(&element, "Dimensions", "CornerCutLeg", leg);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(member_brep(&app, id), unit_box());
    assert_eq!(member_element(&app, id), original_element);
}

#[test]
fn cornercut_accepts_the_full_section_leg_and_refuses_a_leg_longer_than_the_member() {
    // leg == min(Width, Height) is the allowed upper boundary.
    let (mut app, mut session, id, calls) = member_fixture(
        CommandId::Beam,
        p(0.0, 0.0, 2.0),
        p(6.0, 0.0, 2.0),
        "Beam A",
    );
    let leg = WIDTH.min(HEIGHT);
    execute(
        &mut app,
        &mut session,
        CommandId::CornerCut,
        cornercut_payload("END", leg),
    )
    .expect("CORNERCUT full-section leg");
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_outward_planar_prism(&calls[0].right, 5);
        assert_bounds(
            &calls[0].right,
            p(6.0 - leg, -WIDTH / 2.0, 2.0),
            p(6.0 + MARGIN, WIDTH / 2.0, 2.0 + HEIGHT / 2.0),
        );
        assert_eq!(unique_points(&calls[0].right).len(), 6);
    }
    let element = member_element(&app, id);
    assert_real(
        &element,
        "Dimensions",
        "Volume",
        WIDTH * HEIGHT * LENGTH - 0.5 * leg * leg * leg,
    );
    assert_real(&element, "Dimensions", "CornerCutLeg", leg);

    // A leg that fits the section but not the baseline length is refused as
    // `cornercut.geometry` before the modeler runs.
    let (mut app, mut session, id, calls) = member_fixture(
        CommandId::Beam,
        p(0.0, 0.0, 2.0),
        p(0.1, 0.0, 2.0),
        "Short beam",
    );
    select(&mut session, vec![ref_of(id)]);
    assert_steel_refusal(
        &mut app,
        &mut session,
        &calls,
        CommandId::CornerCut,
        cornercut_payload("END", 0.15),
        "cornercut.geometry",
    );
}

#[test]
fn cornercut_start_on_an_angled_brace_uses_the_member_frame() {
    let start_point = p(0.0, 0.0, 0.0);
    let end_point = p(3.0, 0.0, 3.0);
    let (mut app, mut session, id, calls) =
        member_fixture(CommandId::Brace, start_point, end_point, "Brace 1");
    let before_undo = undo_depth(&app);
    let original_element = member_element(&app, id);

    let leg = 0.1;
    execute(
        &mut app,
        &mut session,
        CommandId::CornerCut,
        cornercut_payload("start", leg),
    )
    .expect("CORNERCUT START on a brace");
    assert_eq!(undo_depth(&app), before_undo + 1);

    let length = 18.0f64.sqrt();
    let axis = p(1.0 / 2.0f64.sqrt(), 0.0, 1.0 / 2.0f64.sqrt());
    let side = p(0.0, -1.0, 0.0);
    let vertical = cross_point(side, axis);
    let outward = scale_point(axis, -1.0);
    let hw = WIDTH / 2.0;
    let hh = HEIGHT / 2.0;
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].left, unit_box());
        assert_outward_planar_prism(&calls[0].right, 5);
        let mut expected = Vec::new();
        for t in [-leg, MARGIN] {
            for (s, v) in [(hw, hh), (hw - leg, hh), (hw, hh - leg)] {
                expected.push(add_point(
                    start_point,
                    add_point(
                        scale_point(outward, t),
                        add_point(scale_point(side, s), scale_point(vertical, v)),
                    ),
                ));
            }
        }
        assert_has_points(&calls[0].right, &expected);
        for point in cutter_points(&calls[0].right) {
            let relative = sub_point(point, start_point);
            let t = dot_point(outward, relative);
            let s = dot_point(side, relative);
            let v = dot_point(vertical, relative);
            assert!(t >= -leg - 1e-9 && t <= MARGIN + 1e-9, "axial offset {t}");
            assert!(s >= hw - leg - 1e-9 && s <= hw + 1e-9, "side offset {s}");
            assert!(
                v >= hh - leg - 1e-9 && v <= hh + 1e-9,
                "vertical offset {v}"
            );
            assert!(
                (hw - s) + (hh - v) <= leg + 1e-9,
                "corner {point:?} must stay inside the section triangle"
            );
        }
    }

    assert_eq!(member_brep(&app, id), result_box());
    let element = member_element(&app, id);
    assert_native_element(&element, "brace", "Brace 1");
    assert_real(&element, "Identity Data", "StartX", 0.0);
    assert_real(&element, "Identity Data", "StartZ", 0.0);
    assert_real(&element, "Identity Data", "EndX", 3.0);
    assert_real(&element, "Identity Data", "EndZ", 3.0);
    assert_real(&element, "Dimensions", "Length", length);
    assert_real(
        &element,
        "Dimensions",
        "Volume",
        length * WIDTH * HEIGHT - 0.5 * leg * leg * leg,
    );
    assert_real(&element, "Dimensions", "CornerCutLeg", leg);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(member_brep(&app, id), unit_box());
    assert_eq!(member_element(&app, id), original_element);
}

// ---- COPE -------------------------------------------------------------------

#[test]
fn cope_end_removes_the_top_rectangular_notch() {
    let (mut app, mut session, id, calls) = member_fixture(
        CommandId::Beam,
        p(0.0, 0.0, 2.0),
        p(6.0, 0.0, 2.0),
        "Beam A",
    );
    let before_revision = drawing(&app).revision();
    let before_undo = undo_depth(&app);
    let before_entities = entity_count(&app);
    let original_element = member_element(&app, id);
    let original_entity = drawing(&app).entity(id).expect("member row").clone();

    let depth = 0.1;
    let length = 1.0;
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Cope,
        cope_payload("END", depth, length),
    )
    .expect("COPE");
    assert_eq!(drawing(&app).revision(), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(entity_count(&app), before_entities);
    assert_eq!(outcome.objects, vec![ObjectId(id.0)]);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "cope.applied");
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("Beam A")
            && message.contains("END")
            && message.contains("0.1")
            && message.contains("length 1"),
        "{message}"
    );

    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1, "one exact Boolean subtract");
        assert_eq!(calls[0].op, BooleanOp::Subtract);
        assert_eq!(calls[0].left, unit_box());
        assert_outward_planar_prism(&calls[0].right, 6);
        // Full width plus margin on both sides, exact notch floor at
        // Height/2 - depth, top cleared past Height/2, end cleared past the
        // end face, notch reaches `length` into the member.
        assert_bounds(
            &calls[0].right,
            p(
                6.0 - length,
                -(WIDTH / 2.0 + MARGIN),
                2.0 + HEIGHT / 2.0 - depth,
            ),
            p(
                6.0 + MARGIN,
                WIDTH / 2.0 + MARGIN,
                2.0 + HEIGHT / 2.0 + MARGIN,
            ),
        );
        let mut expected = Vec::new();
        for x in [6.0 - length, 6.0 + MARGIN] {
            for y in [-(WIDTH / 2.0 + MARGIN), WIDTH / 2.0 + MARGIN] {
                for z in [2.0 + HEIGHT / 2.0 - depth, 2.0 + HEIGHT / 2.0 + MARGIN] {
                    expected.push(p(x, y, z));
                }
            }
        }
        assert_has_points(&calls[0].right, &expected);
        assert_eq!(
            unique_points(&calls[0].right).len(),
            8,
            "one box has eight corners"
        );
    }

    assert_eq!(member_brep(&app, id), result_box());
    let entity = drawing(&app).entity(id).expect("member row");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    assert_eq!(entity.layer, original_entity.layer);
    assert_eq!(entity.space, original_entity.space);
    assert_eq!(entity.draw_order, original_entity.draw_order);

    let element = member_element(&app, id);
    assert_native_element(&element, "beam", "Beam A");
    assert_text(&element, "Identity Data", "Category", "beam");
    assert_text(&element, "Identity Data", "Name", "Beam A");
    assert_real(&element, "Identity Data", "StartX", 0.0);
    assert_real(&element, "Identity Data", "StartY", 0.0);
    assert_real(&element, "Identity Data", "StartZ", 2.0);
    assert_real(&element, "Identity Data", "EndX", 6.0);
    assert_real(&element, "Identity Data", "EndY", 0.0);
    assert_real(&element, "Identity Data", "EndZ", 2.0);
    assert_real(&element, "Dimensions", "Length", LENGTH);
    assert_real(&element, "Dimensions", "Width", WIDTH);
    assert_real(&element, "Dimensions", "Height", HEIGHT);
    assert_real(
        &element,
        "Dimensions",
        "Volume",
        WIDTH * HEIGHT * LENGTH - WIDTH * depth * length,
    );
    assert_real(&element, "Dimensions", "CopeDepth", depth);
    assert_real(&element, "Dimensions", "CopeLength", length);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(member_brep(&app, id), unit_box());
    assert_eq!(member_element(&app, id), original_element);
}

#[test]
fn cope_start_cuts_from_the_start_end_and_keeps_the_baseline() {
    let (mut app, mut session, id, calls) = member_fixture(
        CommandId::Beam,
        p(0.0, 0.0, 2.0),
        p(6.0, 0.0, 2.0),
        "Beam A",
    );
    let before_undo = undo_depth(&app);
    let original_element = member_element(&app, id);

    let depth = 0.15;
    let length = 2.0;
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Cope,
        cope_payload("Start", depth, length),
    )
    .expect("COPE START");
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(outcome.objects, vec![ObjectId(id.0)]);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "cope.applied");
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("START") && message.contains("0.15") && message.contains("length 2"),
        "{message}"
    );
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].left, unit_box());
        assert_outward_planar_prism(&calls[0].right, 6);
        assert_bounds(
            &calls[0].right,
            p(-MARGIN, -(WIDTH / 2.0 + MARGIN), 2.0 + HEIGHT / 2.0 - depth),
            p(length, WIDTH / 2.0 + MARGIN, 2.0 + HEIGHT / 2.0 + MARGIN),
        );
        let mut expected = Vec::new();
        for x in [-MARGIN, length] {
            for y in [-(WIDTH / 2.0 + MARGIN), WIDTH / 2.0 + MARGIN] {
                for z in [2.0 + HEIGHT / 2.0 - depth, 2.0 + HEIGHT / 2.0 + MARGIN] {
                    expected.push(p(x, y, z));
                }
            }
        }
        assert_has_points(&calls[0].right, &expected);
    }

    assert_eq!(member_brep(&app, id), result_box());
    let element = member_element(&app, id);
    assert_native_element(&element, "beam", "Beam A");
    assert_real(&element, "Identity Data", "StartX", 0.0);
    assert_real(&element, "Identity Data", "StartY", 0.0);
    assert_real(&element, "Identity Data", "StartZ", 2.0);
    assert_real(&element, "Identity Data", "EndX", 6.0);
    assert_real(&element, "Identity Data", "EndY", 0.0);
    assert_real(&element, "Identity Data", "EndZ", 2.0);
    assert_real(&element, "Dimensions", "Length", LENGTH);
    assert_real(
        &element,
        "Dimensions",
        "Volume",
        WIDTH * HEIGHT * LENGTH - WIDTH * depth * length,
    );
    assert_real(&element, "Dimensions", "CopeDepth", depth);
    assert_real(&element, "Dimensions", "CopeLength", length);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(member_brep(&app, id), unit_box());
    assert_eq!(member_element(&app, id), original_element);
}

// ---- parameter boundaries ---------------------------------------------------

#[test]
fn cornercut_refuses_invalid_legs_and_end_tokens() {
    let (mut app, mut session, id, calls) = member_fixture(
        CommandId::Beam,
        p(0.0, 0.0, 2.0),
        p(6.0, 0.0, 2.0),
        "Beam A",
    );
    for leg in [
        0.0,
        -0.05,
        f64::NAN,
        f64::INFINITY,
        WIDTH.min(HEIGHT) + 0.01,
        0.3,
    ] {
        select(&mut session, vec![ref_of(id)]);
        assert_steel_refusal(
            &mut app,
            &mut session,
            &calls,
            CommandId::CornerCut,
            cornercut_payload("END", leg),
            "cornercut.leg",
        );
    }
    for token in ["middle", "BOTH", ""] {
        select(&mut session, vec![ref_of(id)]);
        assert_steel_refusal(
            &mut app,
            &mut session,
            &calls,
            CommandId::CornerCut,
            cornercut_payload(token, 0.1),
            "cornercut.end",
        );
    }
}

#[test]
fn cope_refuses_invalid_depths_lengths_and_end_tokens() {
    let (mut app, mut session, id, calls) = member_fixture(
        CommandId::Beam,
        p(0.0, 0.0, 2.0),
        p(6.0, 0.0, 2.0),
        "Beam A",
    );
    for depth in [0.0, -0.1, f64::NAN, f64::INFINITY, HEIGHT, HEIGHT + 0.1] {
        select(&mut session, vec![ref_of(id)]);
        assert_steel_refusal(
            &mut app,
            &mut session,
            &calls,
            CommandId::Cope,
            cope_payload("END", depth, 1.0),
            "cope.depth",
        );
    }
    for length in [0.0, -1.0, f64::NAN, f64::INFINITY, LENGTH, LENGTH + 1.0] {
        select(&mut session, vec![ref_of(id)]);
        assert_steel_refusal(
            &mut app,
            &mut session,
            &calls,
            CommandId::Cope,
            cope_payload("END", 0.1, length),
            "cope.length",
        );
    }
    for token in ["sideways", "BOTH", ""] {
        select(&mut session, vec![ref_of(id)]);
        assert_steel_refusal(
            &mut app,
            &mut session,
            &calls,
            CommandId::Cope,
            cope_payload(token, 0.1, 1.0),
            "cope.end",
        );
    }
}

// ---- shared refusals --------------------------------------------------------

/// The "not a beam/brace member" refusal cases for both commands.
fn member_refusal_cases() -> Vec<(CommandId, CommandPayload, &'static str)> {
    vec![
        (
            CommandId::CornerCut,
            cornercut_payload("END", 0.1),
            "cornercut.not_member",
        ),
        (
            CommandId::Cope,
            cope_payload("END", 0.1, 1.0),
            "cope.not_member",
        ),
    ]
}

#[test]
fn cornercut_and_cope_refuse_non_members_and_non_bodies() {
    // Wrong category (wall): both modifiers require beam/brace.
    for (command, payload, marker) in member_refusal_cases() {
        let (mut app, mut session, id, calls) = member_fixture(
            CommandId::Beam,
            p(0.0, 0.0, 2.0),
            p(6.0, 0.0, 2.0),
            "Beam A",
        );
        set_category(&mut app, id, "wall");
        select(&mut session, vec![ref_of(id)]);
        assert_steel_refusal(&mut app, &mut session, &calls, command, payload, marker);
    }

    // A plain LINE is not a body.
    let line = ent(
        77,
        SemanticGeometry::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(1.0, 0.0, 0.0),
        },
        0,
    );
    for (command, payload, marker) in member_refusal_cases() {
        let (mut app, mut session) = app_with(vec![line.clone()]);
        let calls = with_boolean_modeler(&mut app, result_box());
        select(&mut session, vec![ref_of(EntityId(77))]);
        assert_steel_refusal(&mut app, &mut session, &calls, command, payload, marker);
    }

    // A body without any BIM identity is not a member.
    let body = crate::app_drawing::solids::solid_body(unit_box(), None).expect("unit box");
    let plain_body = ent(78, SemanticGeometry::Body3d(Box::new(body)), 1);
    for (command, payload, marker) in member_refusal_cases() {
        let (mut app, mut session) = app_with(vec![plain_body.clone()]);
        let calls = with_boolean_modeler(&mut app, result_box());
        select(&mut session, vec![ref_of(EntityId(78))]);
        assert_steel_refusal(&mut app, &mut session, &calls, command, payload, marker);
    }
}

#[test]
fn cornercut_and_cope_refuse_bad_payloads_selections_and_identity() {
    let (mut app, mut session, id, _calls) = member_fixture(
        CommandId::Beam,
        p(0.0, 0.0, 2.0),
        p(6.0, 0.0, 2.0),
        "Beam A",
    );
    // A second distinct valid member: `SelectionSet` de-duplicates repeated
    // refs, so a two-row selection must name two different entities.
    let second = create_member(
        &mut app,
        &mut session,
        CommandId::Beam,
        p(0.0, 1.0, 2.0),
        p(6.0, 1.0, 2.0),
        "Beam B",
    );
    let calls = with_boolean_modeler(&mut app, result_box());

    // Wrong payload variants and bad end tokens.
    for (command, payload, marker) in [
        (
            CommandId::CornerCut,
            CommandPayload::None,
            "cornercut.payload",
        ),
        (
            CommandId::CornerCut,
            cope_payload("END", 0.1, 1.0),
            "cornercut.payload",
        ),
        (CommandId::Cope, CommandPayload::None, "cope.payload"),
        (
            CommandId::Cope,
            cornercut_payload("END", 0.1),
            "cope.payload",
        ),
        (
            CommandId::CornerCut,
            cornercut_payload("middle", 0.1),
            "cornercut.end",
        ),
        (CommandId::Cope, cope_payload("BOTH", 0.1, 1.0), "cope.end"),
    ] {
        select(&mut session, vec![ref_of(id)]);
        assert_steel_refusal(&mut app, &mut session, &calls, command, payload, marker);
    }

    // Selection count, foreign document, sub-element and block instance.
    for (command, marker) in [
        (CommandId::CornerCut, "cornercut.selection"),
        (CommandId::Cope, "cope.selection"),
    ] {
        let mut refuse = |refs: Vec<SelectionRef>| {
            select(&mut session, refs);
            let payload = match command {
                CommandId::CornerCut => cornercut_payload("END", 0.1),
                CommandId::Cope => cope_payload("END", 0.1, 1.0),
                other => panic!("unexpected refusal command {other:?}"),
            };
            assert_steel_refusal(&mut app, &mut session, &calls, command, payload, marker);
        };
        refuse(vec![]);
        refuse(vec![ref_of(id), ref_of(second)]);
        let mut foreign = ref_of(id);
        foreign.document = DocumentId(2);
        refuse(vec![foreign]);
        let mut face = ref_of(id);
        face.sub_element = Some(SubElementId {
            source_key: "brep:face:0/1".into(),
            topology_revision: Revision(0),
        });
        refuse(vec![face]);
        let mut instance = ref_of(id);
        instance.instance = InstancePath(vec![EntityId(999)]);
        refuse(vec![instance]);
    }

    // Missing `Identity Data` Start/End coordinates are a named refusal.
    for (command, payload, marker) in [
        (
            CommandId::CornerCut,
            cornercut_payload("END", 0.1),
            "cornercut.identity",
        ),
        (
            CommandId::Cope,
            cope_payload("END", 0.1, 1.0),
            "cope.identity",
        ),
    ] {
        let (mut app, mut session, id, calls) = member_fixture(
            CommandId::Beam,
            p(0.0, 0.0, 2.0),
            p(6.0, 0.0, 2.0),
            "Beam A",
        );
        strip_start_end(&mut app, id);
        select(&mut session, vec![ref_of(id)]);
        assert_steel_refusal(&mut app, &mut session, &calls, command, payload, marker);
    }
}

#[test]
fn cornercut_and_cope_refuse_carriers_without_a_modeler() {
    for (command, payload) in [
        (CommandId::CornerCut, cornercut_payload("END", 0.1)),
        (CommandId::Cope, cope_payload("END", 0.1, 1.0)),
    ] {
        let (mut app, mut session, id, _calls) = member_fixture(
            CommandId::Beam,
            p(0.0, 0.0, 2.0),
            p(6.0, 0.0, 2.0),
            "Beam A",
        );
        let original_element = member_element(&app, id);
        app.set_solid_modeler(None);
        let before_revision = drawing(&app).revision();
        let before_entities = entity_count(&app);
        let before_undo = undo_depth(&app);
        select(&mut session, vec![ref_of(id)]);
        let error = execute(&mut app, &mut session, command, payload).expect_err("no modeler");
        assert!(
            error
                .to_string()
                .contains("unsupported-runtime: solid-modeler"),
            "{error}"
        );
        assert_eq!(drawing(&app).revision(), before_revision);
        assert_eq!(entity_count(&app), before_entities);
        assert_eq!(undo_depth(&app), before_undo);
        assert_eq!(member_brep(&app, id), unit_box());
        assert_eq!(member_element(&app, id), original_element);
    }
}

#[test]
fn cornercut_and_cope_refuse_a_modeler_mass_answer_and_a_busy_kernel() {
    for (command, payload, marker) in [
        (
            CommandId::CornerCut,
            cornercut_payload("END", 0.1),
            "cornercut.unexpected_mass",
        ),
        (
            CommandId::Cope,
            cope_payload("END", 0.1, 1.0),
            "cope.unexpected_mass",
        ),
    ] {
        let (mut app, mut session, id, calls) = member_fixture(
            CommandId::Beam,
            p(0.0, 0.0, 2.0),
            p(6.0, 0.0, 2.0),
            "Beam A",
        );
        app.set_solid_modeler(Some(Arc::new(FakeMassModeler)));
        select(&mut session, vec![ref_of(id)]);
        assert_steel_refusal(&mut app, &mut session, &calls, command, payload, marker);
    }

    for (command, payload, marker) in [
        (
            CommandId::CornerCut,
            cornercut_payload("END", 0.1),
            "cornercut.kernel_busy",
        ),
        (
            CommandId::Cope,
            cope_payload("END", 0.1, 1.0),
            "cope.kernel_busy",
        ),
    ] {
        let (mut app, mut session, id, calls) = member_fixture(
            CommandId::Beam,
            p(0.0, 0.0, 2.0),
            p(6.0, 0.0, 2.0),
            "Beam A",
        );
        let release = Arc::new(AtomicBool::new(false));
        start_blocking_boolean(&mut app, release.clone(), id);
        assert!(app.solid_boolean_running(), "the kernel slot is held");
        select(&mut session, vec![ref_of(id)]);
        assert_steel_refusal(&mut app, &mut session, &calls, command, payload, marker);
        release.store(true, Ordering::SeqCst);
        app.abort_solid_boolean();
    }
}
