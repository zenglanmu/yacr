//! `HOLE FACE ... CBORE` / `HOLE FACE ... CSINK` selected-planar-face contracts.
//!
//! The fake modeler from `hole_face.rs` records the local cutter builds
//! (`ExtrudeProfile` or `Primitive(Cone)`), each `Transform` and each `Boolean
//! Subtract`, so the feature pair is pinned independently of the kernel: the
//! counterbore cylinder or countersink frustum is built in the same local frame
//! as the main hole, mapped by `translation(centroid) * rotation_between((0, 0,
//! -1), inward)`, and subtracted first, then the main cylinder. The real kernel
//! is not linked here.

use super::*;
use cad_domain::BrepCurve;
use cad_kernel_adapter::PrimitiveSpec;

use super::extrude_profile::{exact_target, refusal_text};
use super::hole::{run_hole, select, stored_shell_id, BODY};
use super::hole_face::{
    approx, expect_point, face_fixture, face_fixture_with, face_hole, face_of, slanted_face_body,
    transform_of, FaceHoleCall, SHIFTED_SHELL, TRANSFORMED_SHELL,
};
use super::solids::p;

/// A face-form payload with a counterbore.
fn face_hole_cbore(
    diameter: f64,
    depth: Option<f64>,
    cbore_diameter: f64,
    cbore_depth: f64,
) -> HoleInput {
    HoleInput {
        counterbore: Some(HoleCounterbore {
            diameter: cbore_diameter,
            depth: cbore_depth,
        }),
        ..face_hole(diameter, depth)
    }
}

/// A face-form payload with a countersink.
fn face_hole_csink(
    diameter: f64,
    depth: Option<f64>,
    sink_diameter: f64,
    sink_angle: f64,
) -> HoleInput {
    HoleInput {
        countersink: Some(HoleCountersink {
            diameter: sink_diameter,
            angle: sink_angle,
        }),
        ..face_hole(diameter, depth)
    }
}

/// Assert one recorded local extrusion is the single unit circle at the origin
/// with normal +Z and direction -Z; return `(radius, distance)`.
fn extrude_circle(call: &FaceHoleCall) -> (f64, f64) {
    match call {
        FaceHoleCall::Extrude {
            profile,
            direction,
            distance,
        } => {
            let BrepCurve::Circle {
                center,
                normal,
                u_dir,
                radius,
            } = &profile[0]
            else {
                panic!("the local profile must be a circle: {profile:?}");
            };
            expect_point(*center, 0.0, 0.0, 0.0);
            expect_point(*normal, 0.0, 0.0, 1.0);
            expect_point(*u_dir, 1.0, 0.0, 0.0);
            expect_point(*direction, 0.0, 0.0, -1.0);
            (*radius, *distance)
        }
        other => panic!("expected an Extrude call, got {other:?}"),
    }
}

/// Assert the recorded transform maps the local origin to `centroid` and local
/// `-Z` to `inward`.
fn expect_face_transform(call: &FaceHoleCall, centroid: [f64; 3], inward: [f64; 3]) {
    let transform = transform_of(call);
    expect_point(
        transform.apply_point(p(0.0, 0.0, 0.0)),
        centroid[0],
        centroid[1],
        centroid[2],
    );
    expect_point(
        transform.apply_vector(p(0.0, 0.0, -1.0)),
        inward[0],
        inward[1],
        inward[2],
    );
}

/// Assert a recorded subtract takes `left_shell` and the transformed cutter.
fn expect_subtract(call: &FaceHoleCall, left_shell: u32, right_shell: u32) {
    match call {
        FaceHoleCall::Subtract { left, right } => {
            assert_eq!(left.shells[0].id, left_shell, "the subtract left operand");
            assert_eq!(
                right.shells[0].id, right_shell,
                "the subtract right operand"
            );
        }
        other => panic!("expected a Subtract call, got {other:?}"),
    }
}

#[test]
fn hole_face_cbore_cuts_the_counterbore_then_main_on_top_side_and_slanted_faces() {
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let cases: [(&str, DbEntity, u32, [f64; 3], [f64; 3]); 3] = [
        (
            "top face",
            exact_target(BODY),
            1,
            [0.5, 0.5, 1.0],
            [0.0, 0.0, -1.0],
        ),
        (
            "+X side face",
            exact_target(BODY),
            3,
            [1.0, 0.5, 0.5],
            [-1.0, 0.0, 0.0],
        ),
        (
            "45 degree face",
            slanted_face_body(),
            1,
            [0.5, 0.5, 0.5],
            [-half, 0.0, -half],
        ),
    ];
    for (label, entity, face_id, centroid, inward) in cases {
        let (mut app, mut session, calls) = face_fixture(vec![entity]);
        select(&mut session, vec![face_of(BODY, 0, face_id)]);
        let before_revision = revision(&app);
        let before_entities = app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count();
        let outcome = run_hole(
            &mut app,
            &mut session,
            face_hole_cbore(0.4, Some(0.5), 0.8, 0.2),
        )
        .expect(label);
        assert_eq!(outcome.objects, vec![ObjectId(BODY)], "{label}");
        assert_eq!(
            revision(&app).0,
            before_revision.0 + 1,
            "{label}: one revision"
        );
        assert_eq!(
            app.workspace.documents[&DocumentId(1)]
                .drawing
                .entity_count(),
            before_entities,
            "{label}: the target is replaced in place, not duplicated"
        );
        assert_eq!(
            stored_shell_id(&app),
            SHIFTED_SHELL,
            "{label}: the final subtract result was stored"
        );
        assert!(
            outcome.diagnostics.iter().any(|diagnostic| {
                diagnostic.code == "hole.applied"
                    && diagnostic.message.contains("face-normal")
                    && diagnostic
                        .message
                        .contains("counterbore of diameter 0.8 and depth 0.2")
            }),
            "{label}: the face success reports its counterbore"
        );

        let recorded = calls.lock().unwrap().clone();
        assert_eq!(
            recorded.len(),
            6,
            "{label}: cbore extrude/transform/subtract, main extrude/transform/subtract"
        );
        let (radius, distance) = extrude_circle(&recorded[0]);
        assert!(
            approx(radius, 0.4),
            "{label}: the counterbore radius is its diameter / 2"
        );
        assert!(
            approx(distance, 0.2),
            "{label}: the counterbore depth is the first extrusion distance"
        );
        expect_face_transform(&recorded[1], centroid, inward);
        expect_subtract(&recorded[2], 0, TRANSFORMED_SHELL);
        let (radius, distance) = extrude_circle(&recorded[3]);
        assert!(
            approx(radius, 0.2),
            "{label}: the main radius is its diameter / 2"
        );
        assert!(
            approx(distance, 0.5),
            "{label}: the main blind depth follows the counterbore"
        );
        expect_face_transform(&recorded[4], centroid, inward);
        expect_subtract(&recorded[5], SHIFTED_SHELL, TRANSFORMED_SHELL);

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
            "{label}: one undo restores the exact pre-hole body"
        );
    }
}

#[test]
fn hole_face_csink_cuts_the_local_cone_frustum_then_the_main_hole() {
    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before_revision = revision(&app);
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let outcome = run_hole(
        &mut app,
        &mut session,
        face_hole_csink(0.4, Some(0.5), 0.8, 90.0),
    )
    .expect("HOLE FACE CSINK");
    assert_eq!(outcome.objects, vec![ObjectId(BODY)]);
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities,
        "the target is replaced in place, not duplicated"
    );
    assert_eq!(
        stored_shell_id(&app),
        SHIFTED_SHELL,
        "the final subtract result was stored"
    );
    assert!(
        outcome.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "hole.applied"
                && diagnostic.message.contains("face-normal")
                && diagnostic
                    .message
                    .contains("countersink of diameter 0.8 and angle 90")
        }),
        "the face success reports its countersink"
    );

    let recorded = calls.lock().unwrap().clone();
    assert_eq!(
        recorded.len(),
        6,
        "cone primitive/transform/subtract, main extrude/transform/subtract"
    );
    let FaceHoleCall::Primitive {
        spec:
            PrimitiveSpec::Cone {
                origin,
                radius_bottom,
                radius_top,
                height,
            },
    } = &recorded[0]
    else {
        panic!("the first call must be the local countersink cone primitive");
    };
    // h = (0.4 - 0.2) / tan(45 deg) = 0.2; the cone bottom sits at origin - h.
    assert!(approx(*height, 0.2), "height {height}");
    expect_point(*origin, 0.0, 0.0, -0.2);
    assert!(
        approx(*radius_bottom, 0.2),
        "bottom is the main hole radius"
    );
    assert!(
        approx(*radius_top, 0.4),
        "top is the countersink mouth radius"
    );
    expect_face_transform(&recorded[1], [0.5, 0.5, 1.0], [0.0, 0.0, -1.0]);
    expect_subtract(&recorded[2], 0, TRANSFORMED_SHELL);
    let (radius, distance) = extrude_circle(&recorded[3]);
    assert!(approx(radius, 0.2), "the main radius is its diameter / 2");
    assert!(
        approx(distance, 0.5),
        "the main blind depth follows the countersink"
    );
    expect_face_transform(&recorded[4], [0.5, 0.5, 1.0], [0.0, 0.0, -1.0]);
    expect_subtract(&recorded[5], SHIFTED_SHELL, TRANSFORMED_SHELL);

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
}

#[test]
fn hole_face_through_without_a_feature_keeps_the_three_call_sequence() {
    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    run_hole(&mut app, &mut session, face_hole(0.4, None)).expect("HOLE FACE THROUGH");
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 3, "extrude, transform, subtract");
    let (radius, distance) = extrude_circle(&recorded[0]);
    assert!(approx(radius, 0.2), "radius is diameter / 2");
    assert!(
        approx(distance, 2.0),
        "unit height projection 1.0 + max(0.25, 1.0) margin = 2.0"
    );
    expect_face_transform(&recorded[1], [0.5, 0.5, 1.0], [0.0, 0.0, -1.0]);
    expect_subtract(&recorded[2], 0, TRANSFORMED_SHELL);
}

#[test]
fn hole_face_through_features_are_not_bounded_by_the_body_height() {
    // A through main hole lets the counterbore depth exceed the unit body
    // height, matching the explicit-centre THROUGH semantics.
    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    run_hole(&mut app, &mut session, face_hole_cbore(0.4, None, 0.8, 1.5))
        .expect("HOLE FACE THROUGH CBORE");
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 6);
    let (_, distance) = extrude_circle(&recorded[0]);
    assert!(
        approx(distance, 1.5),
        "the through main hole does not bound the counterbore depth"
    );
    let (_, distance) = extrude_circle(&recorded[3]);
    assert!(approx(distance, 2.0), "the main through distance is 2.0");

    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    run_hole(
        &mut app,
        &mut session,
        face_hole_csink(0.4, None, 0.8, 20.0),
    )
    .expect("HOLE FACE THROUGH CSINK");
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 6);
    let expected = 0.2 / (10.0_f64).to_radians().tan();
    assert!(expected > 1.0, "the cone is deeper than the unit body");
    let FaceHoleCall::Primitive {
        spec: PrimitiveSpec::Cone { origin, height, .. },
    } = &recorded[0]
    else {
        panic!("the first call must be the local countersink cone primitive");
    };
    assert!(
        approx(*height, expected),
        "the through main hole does not bound the cone height"
    );
    expect_point(*origin, 0.0, 0.0, -expected);
    let (_, distance) = extrude_circle(&recorded[3]);
    assert!(approx(distance, 2.0), "the main through distance is 2.0");
}

#[test]
fn hole_face_cbore_refuses_bad_values_before_the_kernel_or_any_write() {
    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    for (input, code) in [
        (
            face_hole_cbore(0.4, Some(0.5), 0.4, 0.2),
            "hole.counterbore_diameter",
        ),
        (
            face_hole_cbore(0.4, Some(0.5), 0.2, 0.2),
            "hole.counterbore_diameter",
        ),
        (
            face_hole_cbore(0.4, Some(0.5), f64::NAN, 0.2),
            "hole.counterbore_diameter",
        ),
        (
            face_hole_cbore(0.4, Some(0.5), f64::INFINITY, 0.2),
            "hole.counterbore_diameter",
        ),
        (
            face_hole_cbore(0.4, Some(0.5), 0.8, 0.0),
            "hole.counterbore_depth",
        ),
        (
            face_hole_cbore(0.4, Some(0.5), 0.8, -0.2),
            "hole.counterbore_depth",
        ),
        (
            face_hole_cbore(0.4, Some(0.5), 0.8, f64::NAN),
            "hole.counterbore_depth",
        ),
        (
            face_hole_cbore(0.4, Some(0.5), 0.8, f64::INFINITY),
            "hole.counterbore_depth",
        ),
        (
            face_hole_cbore(
                0.4,
                None,
                0.8,
                cad_kernel_adapter::MAX_EXTRUDE_DISTANCE + 1.0,
            ),
            "hole.counterbore_depth",
        ),
        (
            face_hole_cbore(0.4, Some(0.5), 0.8, 0.5),
            "hole.counterbore_depth",
        ),
        (
            face_hole_cbore(0.4, Some(0.5), 0.8, 0.6),
            "hole.counterbore_depth",
        ),
    ] {
        let error = run_hole(&mut app, &mut session, input).expect_err(code);
        assert!(refusal_text(error).starts_with(code));
    }
    let error = run_hole(
        &mut app,
        &mut session,
        face_hole_cbore(0.4, Some(0.5), 0.8, 0.5),
    )
    .expect_err("a counterbore as deep as the blind hole");
    assert_eq!(
        refusal_text(error),
        "hole.counterbore_depth: the counterbore must be shallower than the blind hole"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn hole_face_csink_refuses_bad_values_before_the_kernel_or_any_write() {
    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    for (input, code) in [
        (
            face_hole_csink(0.4, Some(0.5), 0.4, 90.0),
            "hole.countersink_diameter",
        ),
        (
            face_hole_csink(0.4, Some(0.5), 0.2, 90.0),
            "hole.countersink_diameter",
        ),
        (
            face_hole_csink(0.4, Some(0.5), f64::NAN, 90.0),
            "hole.countersink_diameter",
        ),
        (
            face_hole_csink(0.4, Some(0.5), f64::INFINITY, 90.0),
            "hole.countersink_diameter",
        ),
        (
            face_hole_csink(0.4, Some(0.5), 0.8, 0.0),
            "hole.countersink_angle",
        ),
        (
            face_hole_csink(0.4, Some(0.5), 0.8, -10.0),
            "hole.countersink_angle",
        ),
        (
            face_hole_csink(0.4, Some(0.5), 0.8, 180.0),
            "hole.countersink_angle",
        ),
        (
            face_hole_csink(0.4, Some(0.5), 0.8, 200.0),
            "hole.countersink_angle",
        ),
        (
            face_hole_csink(0.4, Some(0.5), 0.8, f64::NAN),
            "hole.countersink_angle",
        ),
        (
            face_hole_csink(0.4, Some(0.5), 0.8, f64::INFINITY),
            "hole.countersink_angle",
        ),
        (
            face_hole_csink(0.4, None, 0.8, 1e-6),
            "hole.countersink_depth",
        ),
        (
            face_hole_csink(0.4, Some(0.2), 0.8, 90.0),
            "hole.countersink_depth",
        ),
        (
            face_hole_csink(0.4, Some(0.1), 0.8, 90.0),
            "hole.countersink_depth",
        ),
    ] {
        let error = run_hole(&mut app, &mut session, input).expect_err(code);
        assert!(refusal_text(error).starts_with(code));
    }
    let error = run_hole(
        &mut app,
        &mut session,
        face_hole_csink(0.4, Some(0.2), 0.8, 90.0),
    )
    .expect_err("a countersink as deep as the blind hole");
    assert_eq!(
        refusal_text(error),
        "hole.countersink_depth: the countersink must be shallower than the blind hole"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn hole_face_refuses_both_features_and_bad_selection_before_the_kernel() {
    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let both = HoleInput {
        counterbore: Some(HoleCounterbore {
            diameter: 0.8,
            depth: 0.2,
        }),
        countersink: Some(HoleCountersink {
            diameter: 0.8,
            angle: 90.0,
        }),
        ..face_hole(0.4, Some(0.5))
    };
    let error = run_hole(&mut app, &mut session, both).expect_err("CBORE and CSINK together");
    assert!(
        refusal_text(error).starts_with("hole.counterbore_csink"),
        "CBORE and CSINK stay mutually exclusive on the face form"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(calls.lock().unwrap().is_empty());

    // Bad feature values are refused before even resolving the selection.
    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![]);
    let before = revision(&app);
    let error = run_hole(
        &mut app,
        &mut session,
        face_hole_cbore(0.4, Some(0.5), 0.4, 0.2),
    )
    .expect_err("bad counterbore with no face selection");
    assert!(refusal_text(error).starts_with("hole.counterbore_diameter"));
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn hole_face_feature_kernel_failure_or_viewer_writes_nothing() {
    // The fake fails its first transform: the feature extrusion and the failed
    // transform are recorded, no subtract runs, and nothing is committed.
    let (mut app, mut session, calls) = face_fixture_with(vec![exact_target(BODY)], true);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let error = run_hole(
        &mut app,
        &mut session,
        face_hole_cbore(0.4, Some(0.5), 0.8, 0.2),
    )
    .expect_err("the feature transform fails");
    assert!(refusal_text(error).starts_with("solid.kernel_failed"));
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert_eq!(stored_shell_id(&app), 0, "no result was committed");
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(
        recorded.len(),
        2,
        "cbore extrude then the failed transform; no subtract"
    );
    assert!(matches!(recorded[0], FaceHoleCall::Extrude { .. }));
    assert!(matches!(recorded[1], FaceHoleCall::Transform { .. }));

    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    session.switch_mode(AppMode::Viewer).expect("Viewer mode");
    let before = revision(&app);
    let error = run_hole(
        &mut app,
        &mut session,
        face_hole_csink(0.4, Some(0.5), 0.8, 90.0),
    )
    .expect_err("Viewer");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app), before);
    assert!(calls.lock().unwrap().is_empty());
}
