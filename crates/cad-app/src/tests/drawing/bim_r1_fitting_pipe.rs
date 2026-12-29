//! R1 `PIPEFITTING` contracts: two circular legs unioned into one elbow.
//!
//! Split from `bim_r1_fitting.rs` for the file-size limit; the shared fake
//! modeler helpers live there and are imported here.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_fitting::{
    assert_body_row, assert_native_element, assert_nothing_written, drawing, fitting_app, near, p,
    pipe_payload, real_in, refusal_text, text_in, undo_depth, BoolAnswer, FitCall,
};
use super::*;
use cad_domain::BrepCurve;
use cad_kernel_adapter::BooleanOp;

#[test]
fn pipe_fitting_unions_two_legs_with_its_identity_and_undo() {
    let (mut app, mut session, calls) = fitting_app(BoolAnswer::Body);
    let before = revision(&app);
    let payload = pipe_payload(0.6, 1.5, p(1.0, 2.0, 3.0));
    let outcome =
        execute(&mut app, &mut session, CommandId::PipeFitting, payload).expect("PIPEFITTING");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(outcome.objects.len(), 1);
    let id = EntityId(outcome.objects[0].0);
    assert_body_row(&app, id);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 3, "two legs plus one union");
        let legs = [
            (p(1.0, 0.0, 0.0), p(0.0, -1.0, 0.0)),
            (p(0.0, 1.0, 0.0), p(1.0, 0.0, 0.0)),
        ];
        for (index, (direction, u_dir)) in legs.iter().enumerate() {
            let FitCall::Extrude {
                direction: actual,
                distance,
                profile,
            } = &calls[index]
            else {
                panic!("leg {index} must be an ExtrudeProfile");
            };
            assert_eq!(*actual, *direction);
            near(*distance, 1.5);
            assert_eq!(profile.len(), 1);
            let BrepCurve::Circle {
                center,
                normal,
                u_dir: actual_u,
                radius,
            } = &profile[0]
            else {
                panic!("a pipe leg profile is one circle");
            };
            assert_eq!(*center, p(1.0, 2.0, 3.0));
            assert_eq!(*normal, *direction);
            assert_eq!(*actual_u, *u_dir);
            near(*radius, 0.3);
        }
        assert_eq!(calls[2], FitCall::Boolean(BooleanOp::Union));
    }
    let element = drawing(&app)
        .bim_element(id)
        .expect("pipe fitting identity");
    assert_native_element(element, "pipe_fitting", "PipeFitting 1");
    near(real_in(element, "Dimensions", "Diameter"), 0.6);
    near(real_in(element, "Dimensions", "Radius"), 0.3);
    near(real_in(element, "Dimensions", "Arm"), 1.5);
    let expected_legs = 2.0 * std::f64::consts::PI * 0.3 * 0.3 * 1.5;
    near(real_in(element, "Dimensions", "LegVolume"), expected_legs);
    let dimensions = element
        .psets
        .iter()
        .find(|set| set.name == "Dimensions")
        .expect("dimensions pset");
    assert!(
        !dimensions
            .properties
            .iter()
            .any(|property| property.name == "Volume"),
        "LegVolume is the sum of the legs, never the net union volume"
    );
    assert_eq!(
        text_in(element, "Identity Data", "Category"),
        "pipe_fitting"
    );
    assert_eq!(text_in(element, "Identity Data", "Name"), "PipeFitting 1");
    near(real_in(element, "Identity Data", "CornerX"), 1.0);
    near(real_in(element, "Identity Data", "CornerY"), 2.0);
    near(real_in(element, "Identity Data", "CornerZ"), 3.0);
    let diagnostic = outcome.diagnostics.first().expect("created diagnostic");
    assert_eq!(diagnostic.code, "pipefitting.created");
    assert_eq!(diagnostic.object, Some(outcome.objects[0]));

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
}

#[test]
fn pipe_fitting_validates_its_dimensions_name_and_carrier() {
    let (mut app, mut session, _calls) = fitting_app(BoolAnswer::Body);
    let named = execute(
        &mut app,
        &mut session,
        CommandId::PipeFitting,
        CommandPayload::Architecture(ArchCommand::PipeFitting(PipeFittingInput {
            corner: p(0.0, 0.0, 0.0),
            diameter: 1.0,
            arm: 1.0,
            name: Some("Pipe Elbow A".into()),
        })),
    )
    .expect("explicit name");
    let named_id = EntityId(named.objects[0].0);
    assert_eq!(
        drawing(&app)
            .bim_element(named_id)
            .and_then(|element| element.name.as_deref()),
        Some("Pipe Elbow A")
    );
    let o = p(0.0, 0.0, 0.0);
    for (payload, marker) in [
        (pipe_payload(1.0, 0.5, o), "pipefitting.arm"),
        (pipe_payload(1.0, 0.4, o), "pipefitting.arm"),
        (pipe_payload(0.0, 1.0, o), "pipefitting.diameter"),
        (pipe_payload(-1.0, 1.0, o), "pipefitting.diameter"),
        (
            pipe_payload(1.0, 1.0, p(f64::NAN, 0.0, 0.0)),
            "pipefitting.point",
        ),
        (CommandPayload::None, "pipefitting.payload"),
    ] {
        assert_nothing_written(
            &mut app,
            &mut session,
            CommandId::PipeFitting,
            payload,
            marker,
        );
    }
    app.set_solid_modeler(None);
    assert_nothing_written(
        &mut app,
        &mut session,
        CommandId::PipeFitting,
        pipe_payload(1.0, 1.0, o),
        "unsupported-runtime: solid-modeler",
    );
}

#[test]
fn pipe_fitting_propagates_a_refused_union_and_writes_nothing() {
    for (answer, marker, detail) in [
        (
            BoolAnswer::Unsupported,
            "solid.unsupported",
            "this fake modeler declines the union",
        ),
        (
            BoolAnswer::Failed,
            "solid.kernel_failed",
            "the fake kernel produced nothing",
        ),
    ] {
        let (mut app, mut session, calls) = fitting_app(answer);
        let before = revision(&app);
        let error = execute(
            &mut app,
            &mut session,
            CommandId::PipeFitting,
            pipe_payload(0.6, 1.5, p(0.0, 0.0, 0.0)),
        )
        .expect_err("the union is refused");
        let text = refusal_text(error);
        assert!(text.contains(marker), "expected `{marker}` in {text}");
        assert!(text.contains(detail), "expected `{detail}` in {text}");
        assert_eq!(revision(&app), before);
        assert_eq!(undo_depth(&app), 0);
        assert_eq!(drawing(&app).entities().count(), 0);
        assert!(drawing(&app).bim_elements().is_empty());
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 3);
        assert_eq!(calls[2], FitCall::Boolean(BooleanOp::Union));
    }
}
