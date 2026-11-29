#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn dimconstraint_angular_refuses_a_reflex_or_missing_value() {
    let (mut app, mut session) = app_with(vec![
        line(C_LINE_A, p(0.0, 0.0, 0.0), p(10.0, 0.0, 0.0)),
        line(C_LINE_B, p(0.0, 0.0, 0.0), p(0.0, 10.0, 0.0)),
    ]);
    session.selection = SelectionSet::from_refs([ref_of(C_LINE_A), ref_of(C_LINE_B)]);
    let before = revision(&app);
    for value in [0.0, 180.0, 200.0, f64::NAN] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::DimConstraint),
            CommandPayload::SketchDimension(SketchDimensionKind::Angular, value),
        )
        .unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(text) if text.starts_with("constraint.angle_invalid")),
            "{error:?}"
        );
    }
    assert_eq!(revision(&app), before);
    assert!(session.constraint_relations.is_empty());
}
#[test]
pub(crate) fn dimconstraint_radius_and_diameter_drive_a_circle() {
    let (mut app, mut session) = app_with(Vec::new());
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CreateCircle,
        CommandPayload::Points(vec![p(0.0, 0.0, 0.0), p(3.0, 0.0, 0.0)]),
    )
    .expect("CIRCLE");
    let circle = EntityId(outcome.objects[0].0);
    session.selection = SelectionSet::from_refs([ref_of(circle.0)]);

    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Radius, 5.0),
    )
    .expect("DIMCONSTRAINT RADIUS 5");
    let radius_of = |app: &Application| match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(circle)
        .expect("circle")
        .geometry
    {
        SemanticGeometry::Circle { radius, .. } => *radius,
        other => panic!("expected a circle, got {other:?}"),
    };
    assert!((radius_of(&app) - 5.0).abs() < 1e-9, "{}", radius_of(&app));
    assert_eq!(session.constraint_relations.len(), 1);
    assert_eq!(
        session.constraint_relations[0].kind,
        crate::SketchConstraint::Radius
    );
    assert_eq!(session.constraint_relations[0].value, Some(5.0));

    // DIAMETER is the same drive under another spelling: it replaces the
    // radius relation and sets r = d / 2.
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Diameter, 12.0),
    )
    .expect("DIMCONSTRAINT DIAMETER 12");
    assert!((radius_of(&app) - 6.0).abs() < 1e-9, "{}", radius_of(&app));
    assert_eq!(session.constraint_relations.len(), 1);
    assert_eq!(
        session.constraint_relations[0].kind,
        crate::SketchConstraint::Diameter
    );
    assert_eq!(session.constraint_relations[0].value, Some(12.0));
}
#[test]
pub(crate) fn dimconstraint_radius_refuses_a_line_and_a_non_positive_value() {
    let (mut app, mut session) = constraint_app();
    session.selection = SelectionSet::from_refs([ref_of(C_LINE_A)]);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Radius, 5.0),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("constraint.not_a_circle")),
        "{error:?}"
    );

    let (mut app2, mut session2) = app_with(Vec::new());
    let outcome = execute(
        &mut app2,
        &mut session2,
        CommandId::CreateCircle,
        CommandPayload::Points(vec![p(0.0, 0.0, 0.0), p(3.0, 0.0, 0.0)]),
    )
    .expect("CIRCLE");
    session2.selection = SelectionSet::from_refs([ref_of(outcome.objects[0].0)]);
    for value in [0.0, -1.0, f64::NAN] {
        let error = execute(
            &mut app2,
            &mut session2,
            CommandId::Extended(ExtendedCommandId::DimConstraint),
            CommandPayload::SketchDimension(SketchDimensionKind::Radius, value),
        )
        .unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(text) if text.starts_with("constraint.radius_invalid")),
            "{error:?}"
        );
    }
    assert_eq!(revision(&app), before);
    assert!(session.constraint_relations.is_empty());
}
