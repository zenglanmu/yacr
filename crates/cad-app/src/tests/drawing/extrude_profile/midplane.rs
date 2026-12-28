//! `extrudeSymmetric`: the mid-plane (two-sided) option for EXTRUDE and
//! EXTRUDECUT, including the applied-history flag and the FEATUREEDIT replay.
//!
//! The fake modelers capture the exact `ExtrudeProfile` request, so these cases
//! pin the translated profile curves, the direction and the total distance; the
//! real kernel result is exercised elsewhere.

#![allow(unused_imports, unused_macros)]
use super::*;

/// The Z of every straight profile curve, asserting each segment is XY-parallel.
fn profile_line_heights(profile: &[cad_domain::BrepCurve]) -> Vec<f64> {
    profile
        .iter()
        .map(|curve| match curve {
            cad_domain::BrepCurve::Line { start, end } => {
                assert!(
                    (start.z - end.z).abs() < 1e-9,
                    "profile line is not XY-parallel: {start:?} -> {end:?}"
                );
                start.z
            }
            other => panic!("expected a straight profile curve, got {other:?}"),
        })
        .collect()
}

#[test]
fn symmetric_extrude_centers_the_profile_for_either_distance_sign() {
    for distance in [10.0, -10.0] {
        let (mut app, mut session) = app_with(rectangle(0.0));
        let calls = with_modeler(&mut app);
        set_distance(&mut session, distance);
        session
            .set_tool_parameter(ToolParameter::ExtrudeSymmetric, ToolValue::Number(1.0))
            .expect("the flag is a legal stored value");
        let (id, payload) = command_with_refs(refs());
        let outcome =
            execute(&mut app, &mut session, id, payload).expect("the symmetric extrusion runs");
        let calls = calls.lock().unwrap().clone();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].curves, 4);
        assert!(
            (calls[0].distance - 10.0).abs() < 1e-9,
            "distance {distance} must use its magnitude as the total"
        );
        assert!(
            (calls[0].direction.z - 1.0).abs() < 1e-9,
            "a symmetric extrusion always runs along +Z"
        );
        let heights = profile_line_heights(&calls[0].profile);
        assert!(
            heights.iter().all(|z| (z + 5.0).abs() < 1e-9),
            "the profile must shift by -total/2: {heights:?}"
        );
        let history = &session.feature_history[0];
        assert!(
            history.symmetric,
            "the applied row records the mid-plane form"
        );
        assert_eq!(history.value, Some(10.0));
        assert_eq!(history.operation, cad_db::FeatureOperation::Extrude);
        let applied = outcome
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "extrude.applied")
            .expect("the success is reported");
        assert!(
            applied.message.contains("symmetrically"),
            "{}",
            applied.message
        );
    }
}

#[test]
fn a_zero_symmetric_flag_keeps_the_one_sided_signed_extrusion() {
    let (mut app, mut session) = app_with(rectangle(0.0));
    let calls = with_modeler(&mut app);
    set_distance(&mut session, -2.5);
    session
        .set_tool_parameter(ToolParameter::ExtrudeSymmetric, ToolValue::Number(0.0))
        .expect("zero is the one-sided default");
    let (id, payload) = command_with_refs(refs());
    execute(&mut app, &mut session, id, payload).expect("the one-sided extrusion runs");
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 1);
    assert!((calls[0].distance - 2.5).abs() < 1e-9);
    assert!((calls[0].direction.z + 1.0).abs() < 1e-9);
    assert!(
        profile_line_heights(&calls[0].profile)
            .iter()
            .all(|z| z.abs() < 1e-9),
        "the one-sided path must not move the profile"
    );
    let history = &session.feature_history[0];
    assert!(!history.symmetric);
    assert_eq!(history.value, Some(-2.5));
}

#[test]
fn symmetric_extrude_also_centers_a_circle_profile() {
    let (mut app, mut session) = app_with(vec![ent(
        900,
        SemanticGeometry::Circle {
            center: p(0.0, 0.0, 0.0),
            normal: p(0.0, 0.0, 1.0),
            radius: 2.0,
        },
        900,
    )]);
    let calls = with_modeler(&mut app);
    set_distance(&mut session, 6.0);
    session
        .set_tool_parameter(ToolParameter::ExtrudeSymmetric, ToolValue::Number(1.0))
        .expect("the flag is a legal stored value");
    let (id, payload) = command_with_refs(vec![ref_of(900)]);
    execute(&mut app, &mut session, id, payload).expect("the symmetric circle extrusion runs");
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 1);
    assert!((calls[0].distance - 6.0).abs() < 1e-9);
    assert!((calls[0].direction.z - 1.0).abs() < 1e-9);
    let cad_domain::BrepCurve::Circle { center, normal, .. } = &calls[0].profile[0] else {
        panic!(
            "the circle profile must stay a circle: {:?}",
            calls[0].profile
        );
    };
    assert!((center.z + 3.0).abs() < 1e-9, "center z {}", center.z);
    assert!((normal.z - 1.0).abs() < 1e-9, "normal {:?}", normal);
}

#[test]
fn an_out_of_domain_symmetric_flag_is_refused_before_the_kernel() {
    for bad in [
        ToolValue::Number(2.0),
        ToolValue::Number(-1.0),
        ToolValue::Number(0.5),
        ToolValue::Flag(true),
    ] {
        let (mut app, mut session) = app_with(rectangle(0.0));
        let calls = with_modeler(&mut app);
        set_distance(&mut session, 5.0);
        session.force_tool_parameter(ToolParameter::ExtrudeSymmetric, bad);
        let before = revision(&app);
        let (id, payload) = command_with_refs(refs());
        let text = refusal_text(execute(&mut app, &mut session, id, payload).unwrap_err());
        assert!(
            text.starts_with("extrude.symmetric_invalid:"),
            "{bad:?}: {text}"
        );
        assert_eq!(revision(&app), before, "{bad:?} must not write");
        assert!(
            calls.lock().unwrap().is_empty(),
            "{bad:?} must not call the kernel"
        );
        assert!(
            session.feature_history.is_empty(),
            "{bad:?} must not record a feature"
        );
    }
}

#[test]
fn a_symmetric_extrude_cut_centers_the_cutter_about_the_profile_plane() {
    let (mut app, mut session, calls) = cut_app();
    let mut selection = refs();
    selection.push(ref_of(TARGET_BODY));
    session.selection = SelectionSet::from_refs(selection);
    session
        .set_tool_parameter(ToolParameter::ExtrudeSymmetric, ToolValue::Number(1.0))
        .expect("the flag is a legal stored value");
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ExtrudeCut),
        CommandPayload::None,
    )
    .expect("the symmetric cut runs");
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 2, "one extrude then one subtract");
    let CutCall::Extrude {
        curves,
        direction,
        distance,
        profile,
    } = &calls[0]
    else {
        panic!("the first call must be the extrusion");
    };
    assert_eq!(*curves, 4);
    assert!((direction.z - 1.0).abs() < 1e-9, "{direction:?}");
    // The target box spans z in [0, 1] and the profile sits at z = 0: the
    // farther reach is 1, the margin is max(1 * 0.25, 1) = 1, so the symmetric
    // total is 2 * (1 + 1) = 4 and the profile shifts by -2.
    assert!(
        (*distance - 4.0).abs() < 1e-9,
        "symmetric through-all total {distance}"
    );
    let heights = profile_line_heights(profile);
    assert!(
        heights.iter().all(|z| (z + 2.0).abs() < 1e-9),
        "the cut profile must shift by -total/2: {heights:?}"
    );
    assert_eq!(calls[1], CutCall::Subtract);
    let history = &session.feature_history[0];
    assert_eq!(history.operation, cad_db::FeatureOperation::BooleanSubtract);
    assert!(history.symmetric);
    assert_eq!(history.value, Some(4.0));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "extrudecut.applied"));
}

#[test]
fn feature_edit_replays_a_symmetric_extrude_as_symmetric() {
    let (mut app, mut session) = app_with(rectangle(0.0));
    let calls = with_modeler(&mut app);
    set_distance(&mut session, 10.0);
    session
        .set_tool_parameter(ToolParameter::ExtrudeSymmetric, ToolValue::Number(1.0))
        .expect("the flag is a legal stored value");
    let (id, payload) = command_with_refs(refs());
    execute(&mut app, &mut session, id, payload).expect("the symmetric extrusion runs");
    // The rebuild must read the row's symmetric flag, not the live session
    // parameter: reset it before editing the feature.
    session
        .set_tool_parameter(ToolParameter::ExtrudeSymmetric, ToolValue::Number(0.0))
        .expect("the flag can be reset");
    execute(
        &mut app,
        &mut session,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(crate::FeatureEditInput {
            order: 0,
            value: 4.0,
            mode: None,
        }),
    )
    .expect("the symmetric extrude rebuilds");
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 2, "the kernel ran again");
    assert!(
        (calls[1].distance - 4.0).abs() < 1e-9,
        "{}",
        calls[1].distance
    );
    assert!((calls[1].direction.z - 1.0).abs() < 1e-9);
    let heights = profile_line_heights(&calls[1].profile);
    assert!(
        heights.iter().all(|z| (z + 2.0).abs() < 1e-9),
        "the rebuilt profile must shift by -new total/2: {heights:?}"
    );
    assert!(session.feature_history[0].symmetric);
    assert_eq!(session.feature_history[0].value, Some(4.0));
}

#[test]
fn feature_edit_replays_a_symmetric_cut_about_its_profile_plane() {
    let (mut app, mut session, calls) = cut_app();
    session.feature_history = vec![
        crate::FeatureHistoryRow {
            order: 0,
            operation: cad_db::FeatureOperation::Extrude,
            target: EntityId(TARGET_BODY),
            inputs: [LINE_A, LINE_B, LINE_C, LINE_D]
                .into_iter()
                .map(EntityId)
                .collect(),
            value: Some(1.0),
            suppressed: false,
            symmetric: false,
            opening: None,
            loft_closed: None,
            sweep_twist: None,
            sweep_twist_law: None,
        },
        crate::FeatureHistoryRow {
            order: 1,
            operation: cad_db::FeatureOperation::BooleanSubtract,
            target: EntityId(TARGET_BODY),
            inputs: [LINE_A, LINE_B, LINE_C, LINE_D]
                .into_iter()
                .map(EntityId)
                .collect(),
            value: Some(4.0),
            suppressed: false,
            symmetric: true,
            opening: None,
            loft_closed: None,
            sweep_twist: None,
            sweep_twist_law: None,
        },
    ];
    execute(
        &mut app,
        &mut session,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(crate::FeatureEditInput {
            order: 1,
            value: 3.0,
            mode: None,
        }),
    )
    .expect("the symmetric cut rebuilds");
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 3, "base extrude + cutter extrude + subtract");
    let CutCall::Extrude { distance, .. } = &calls[0] else {
        panic!("base extrude first");
    };
    assert!((*distance - 1.0).abs() < 1e-9, "base {distance}");
    let CutCall::Extrude {
        direction,
        distance,
        profile,
        ..
    } = &calls[1]
    else {
        panic!("second call is the cutter");
    };
    assert!((direction.z - 1.0).abs() < 1e-9, "{direction:?}");
    assert!((*distance - 3.0).abs() < 1e-9, "cutter total {distance}");
    let heights = profile_line_heights(profile);
    assert!(
        heights.iter().all(|z| (z + 1.5).abs() < 1e-9),
        "the rebuilt cutter profile must shift by -total/2: {heights:?}"
    );
    assert_eq!(calls[2], CutCall::Subtract);
    assert!(session.feature_history[1].symmetric);
    assert_eq!(session.feature_history[1].value, Some(3.0));
}
