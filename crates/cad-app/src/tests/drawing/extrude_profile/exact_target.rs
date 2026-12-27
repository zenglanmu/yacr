#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn exact_target(id: u128) -> DbEntity {
    let body =
        crate::app_drawing::solids::solid_body(unit_box(), None).expect("the unit box tessellates");
    DbEntity {
        object: cad_db::DbObject {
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
pub(crate) fn cut_app() -> (Application, SessionState, Arc<Mutex<Vec<CutCall>>>) {
    let mut entities = rectangle(0.0);
    entities.push(exact_target(TARGET_BODY));
    let (mut app, session) = app_with(entities);
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeCutModeler {
        calls: calls.clone(),
    })));
    (app, session, calls)
}
#[test]
pub(crate) fn extrudecut_extrudes_the_profile_through_the_target_and_subtracts_in_place() {
    let (mut app, mut session, calls) = cut_app();
    let mut selection = refs();
    selection.push(ref_of(TARGET_BODY));
    session.selection = SelectionSet::from_refs(selection);
    let before_revision = revision(&app);
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ExtrudeCut),
        CommandPayload::None,
    )
    .expect("EXTRUDECUT");
    assert_eq!(outcome.objects, vec![ObjectId(TARGET_BODY)]);
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities,
        "the target is replaced in place; the profile rows stay"
    );
    let target = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(TARGET_BODY))
        .expect("the target row still exists");
    assert!(matches!(target.geometry, SemanticGeometry::Body3d(_)));
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 2, "one extrude then one subtract");
    let CutCall::Extrude {
        curves,
        direction,
        distance,
        ..
    } = calls[0]
    else {
        panic!("the first call must be the extrusion");
    };
    assert_eq!(curves, 4);
    assert!(
        (direction.z - 1.0).abs() < 1e-9,
        "the target is above the profile"
    );
    assert!((distance - 2.0).abs() < 1e-9, "through-all distance");
    assert_eq!(calls[1], CutCall::Subtract);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "extrudecut.applied"),
        "the success is reported"
    );
    assert_eq!(
        session.feature_history.len(),
        1,
        "the cut is one applied feature"
    );
    let history = &session.feature_history[0];
    assert_eq!(history.operation, cad_db::FeatureOperation::BooleanSubtract);
    assert_eq!(history.target, EntityId(TARGET_BODY));
    assert_eq!(history.inputs.len(), 4, "the four profile lines");
    assert_eq!(
        history.value, None,
        "through-all records no user depth; the rebuild recomputes its reach"
    );
}
#[test]
pub(crate) fn extrudecut_requires_both_a_profile_and_a_target() {
    let (mut app, mut session, _) = cut_app();
    session.selection = SelectionSet::from_refs(refs());
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ExtrudeCut),
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("extrudecut.target_required")),
        "{error:?}"
    );

    session.selection = SelectionSet::from_refs([ref_of(TARGET_BODY)]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ExtrudeCut),
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("extrudecut.profile_required")),
        "{error:?}"
    );
}

// ---------------------------------------------------------------------------
// GEOMCONSTRAINT: the shared 2D solver through the command/transaction path.
// ---------------------------------------------------------------------------
pub(crate) const C_LINE_A: u128 = 1101;
pub(crate) const C_LINE_B: u128 = 1102;
pub(crate) fn constraint_app() -> (Application, SessionState) {
    app_with(vec![
        line(C_LINE_A, p(0.0, 0.0, 0.0), p(4.0, 3.0, 0.0)),
        line(C_LINE_B, p(0.0, 5.0, 0.0), p(4.0, 8.0, 0.0)),
    ])
}
pub(crate) fn apply(
    kind: crate::SketchConstraint,
) -> (Application, SessionState, crate::CommandOutcome) {
    let (mut app, mut session) = constraint_app();
    session.selection = SelectionSet::from_refs([ref_of(C_LINE_A), ref_of(C_LINE_B)]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::GeomConstraint),
        CommandPayload::SketchConstraint(kind),
    )
    .expect("the constraint solves");
    (app, session, outcome)
}
pub(crate) fn line_of(app: &Application, id: u128) -> (Point3, Point3) {
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .expect("line");
    match &entity.geometry {
        SemanticGeometry::Line { start, end } => (*start, *end),
        other => panic!("expected a line, got {other:?}"),
    }
}
#[test]
pub(crate) fn geomconstraint_horizontal_solves_both_lines_and_undoes() {
    let (mut app, mut session, outcome) = apply(crate::SketchConstraint::Horizontal);
    let (a0, a1) = line_of(&app, C_LINE_A);
    let (b0, b1) = line_of(&app, C_LINE_B);
    assert!((a0.y - a1.y).abs() < 1e-6, "{a0:?} {a1:?}");
    assert!((b0.y - b1.y).abs() < 1e-6, "{b0:?} {b1:?}");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|d| d.code == "constraint.applied"));
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    let (a0, a1) = line_of(&app, C_LINE_A);
    assert!((a1.y - 3.0).abs() < 1e-9, "{a0:?} {a1:?}");
}
#[test]
pub(crate) fn geomconstraint_parallel_and_equal_hold_on_two_lines() {
    let (app, _, _) = apply(crate::SketchConstraint::Parallel);
    let (a0, a1) = line_of(&app, C_LINE_A);
    let (b0, b1) = line_of(&app, C_LINE_B);
    let d1 = [a1.x - a0.x, a1.y - a0.y];
    let d2 = [b1.x - b0.x, b1.y - b0.y];
    assert!((d1[0] * d2[1] - d1[1] * d2[0]).abs() < 1e-6);

    let (app, _, _) = apply(crate::SketchConstraint::Equal);
    let (a0, a1) = line_of(&app, C_LINE_A);
    let (b0, b1) = line_of(&app, C_LINE_B);
    let left = (a1.x - a0.x).hypot(a1.y - a0.y);
    let right = (b1.x - b0.x).hypot(b1.y - b0.y);
    assert!((left - right).abs() < 1e-6, "{left} != {right}");
}
#[test]
pub(crate) fn geomconstraint_refuses_missing_or_wrong_selection_before_writing() {
    let (mut app, mut session) = constraint_app();
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::GeomConstraint),
        CommandPayload::SketchConstraint(crate::SketchConstraint::Horizontal),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("constraint.selection_required")),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);

    session.selection = SelectionSet::from_refs([ref_of(C_LINE_A)]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::GeomConstraint),
        CommandPayload::SketchConstraint(crate::SketchConstraint::Parallel),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("constraint.needs_two_lines")),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn geomconstraint_solves_the_whole_session_relation_set() {
    let (mut app, mut session) = constraint_app();
    session.selection = SelectionSet::from_refs([ref_of(C_LINE_A)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::GeomConstraint),
        CommandPayload::SketchConstraint(crate::SketchConstraint::Horizontal),
    )
    .expect("HORIZONTAL");
    session.selection = SelectionSet::from_refs([ref_of(C_LINE_B)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::GeomConstraint),
        CommandPayload::SketchConstraint(crate::SketchConstraint::Vertical),
    )
    .expect("VERTICAL");
    let (a0, a1) = line_of(&app, C_LINE_A);
    let (b0, b1) = line_of(&app, C_LINE_B);
    assert!(
        (a0.y - a1.y).abs() < 1e-6,
        "the earlier HORIZONTAL survived: {a0:?} {a1:?}"
    );
    assert!(
        (b0.x - b1.x).abs() < 1e-6,
        "the later VERTICAL applied: {b0:?} {b1:?}"
    );
    assert_eq!(session.constraint_relations.len(), 2);
}
#[test]
pub(crate) fn a_conflicting_constraint_leaves_relations_and_geometry_untouched() {
    let (mut app, mut session) = constraint_app();
    session.selection = SelectionSet::from_refs([ref_of(C_LINE_A)]);
    for kind in [
        crate::SketchConstraint::Length,
        crate::SketchConstraint::Horizontal,
    ] {
        execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::GeomConstraint),
            CommandPayload::SketchConstraint(kind),
        )
        .expect("the consistent prefix solves");
    }
    let before = line_of(&app, C_LINE_A);
    let relations = session.constraint_relations.len();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::GeomConstraint),
        CommandPayload::SketchConstraint(crate::SketchConstraint::Vertical),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("constraint.conflict")),
        "{error:?}"
    );
    assert_eq!(line_of(&app, C_LINE_A), before, "the geometry is unchanged");
    assert_eq!(
        session.constraint_relations.len(),
        relations,
        "no relation was kept"
    );
}
#[test]
pub(crate) fn dimconstraint_sets_and_replaces_the_driving_length() {
    let (mut app, mut session) = constraint_app();
    session.selection = SelectionSet::from_refs([ref_of(C_LINE_A)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Length, 10.0),
    )
    .expect("DIMCONSTRAINT 10");
    let (a0, a1) = line_of(&app, C_LINE_A);
    let length = (a1.x - a0.x).hypot(a1.y - a0.y);
    assert!((length - 10.0).abs() < 1e-6, "{length}");
    assert_eq!(session.constraint_relations.len(), 1);
    assert_eq!(session.constraint_relations[0].value, Some(10.0));

    // A second dimension on the same line edits the driving value; it must not
    // add a conflicting duplicate relation.
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Length, 12.5),
    )
    .expect("DIMCONSTRAINT 12.5");
    let (a0, a1) = line_of(&app, C_LINE_A);
    let length = (a1.x - a0.x).hypot(a1.y - a0.y);
    assert!((length - 12.5).abs() < 1e-6, "{length}");
    assert_eq!(session.constraint_relations.len(), 1);
    assert_eq!(session.constraint_relations[0].value, Some(12.5));
}
#[test]
pub(crate) fn dimconstraint_refuses_a_non_positive_value_before_writing() {
    let (mut app, mut session) = constraint_app();
    let before = revision(&app);
    session.selection = SelectionSet::from_refs([ref_of(C_LINE_A)]);
    for value in [0.0, -1.0, f64::NAN] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::DimConstraint),
            CommandPayload::SketchDimension(SketchDimensionKind::Length, value),
        )
        .unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(text) if text.starts_with("constraint.value_invalid")),
            "{error:?}"
        );
    }
    assert_eq!(revision(&app), before);
    assert!(session.constraint_relations.is_empty());
}
#[test]
pub(crate) fn delconstraint_drops_the_selected_relations_without_moving_geometry() {
    let (mut app, mut session, _) = apply(crate::SketchConstraint::Equal);
    assert_eq!(session.constraint_relations.len(), 1);
    let before_a = line_of(&app, C_LINE_A);
    let before_b = line_of(&app, C_LINE_B);
    let before_revision = revision(&app);

    session.selection = SelectionSet::from_refs([ref_of(C_LINE_A)]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DelConstraint),
        CommandPayload::None,
    )
    .expect("DELCONSTRAINT");
    assert!(session.constraint_relations.is_empty());
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "constraint.deleted"));
    assert_eq!(line_of(&app, C_LINE_A), before_a, "geometry is untouched");
    assert_eq!(line_of(&app, C_LINE_B), before_b, "geometry is untouched");
    assert_eq!(
        revision(&app),
        before_revision,
        "no drawing revision is written"
    );
}
#[test]
pub(crate) fn dimconstraint_angular_sets_the_angle_between_two_lines() {
    let (mut app, mut session) = app_with(vec![
        line(C_LINE_A, p(0.0, 0.0, 0.0), p(10.0, 0.0, 0.0)),
        line(C_LINE_B, p(0.0, 0.0, 0.0), p(0.0, 10.0, 0.0)),
    ]);
    session.selection = SelectionSet::from_refs([ref_of(C_LINE_A), ref_of(C_LINE_B)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Angular, 45.0),
    )
    .expect("DIMCONSTRAINT ANGULAR 45");
    let (a0, a1) = line_of(&app, C_LINE_A);
    let (b0, b1) = line_of(&app, C_LINE_B);
    let d1 = [a1.x - a0.x, a1.y - a0.y];
    let d2 = [b1.x - b0.x, b1.y - b0.y];
    let angle = (d1[0] * d2[1] - d1[1] * d2[0]).atan2(d1[0] * d2[0] + d1[1] * d2[1]);
    assert!(
        (angle.abs() - 45.0_f64.to_radians()).abs() < 1e-6,
        "{angle}"
    );
    assert_eq!(session.constraint_relations.len(), 1);
    assert_eq!(
        session.constraint_relations[0].kind,
        crate::SketchConstraint::Angle
    );
    assert_eq!(session.constraint_relations[0].value, Some(45.0));
}
