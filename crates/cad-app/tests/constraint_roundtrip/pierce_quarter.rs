
#[test]
pub(crate) fn pierce_quarter_ellipse_with_negative_z_normal_uses_cross_normal_major_for_minor_axis()
{
    let mut source = controller();
    // normal = -Z: minor = cross(normal, major) = cross(-Z, +X) = -Y, so the
    // quarter arc (start 0, sweep pi/2) runs from (5, 0) down to (0, -3). A
    // wrong e2 sign would put the arc in the upper-right quadrant and send
    // (-4, 4) to (0, 3) instead.
    let ellipse_id = create_ellipse_with_normal_z(
        &mut source,
        [0.0, 0.0],
        [5.0, 0.0],
        0.6,
        0.0,
        std::f64::consts::FRAC_PI_2,
        -1.0,
    );
    let state_before = ellipse_state(&source, ellipse_id);
    let point_id = create_point(&mut source, [-4.0, 4.0]);
    select(&mut source, &[point_id, ellipse_id]);
    constrain(&mut source, SketchConstraint::Pierce);

    assert_eq!(source.session.constraint_relations.len(), 1);
    let at = point_of(&source, point_id);
    close(at[0], 0.0);
    close(at[1], -3.0);
    assert!(ellipse_residual(&source, point_id, ellipse_id).abs() < 1e-6);
    assert_state_close(ellipse_state(&source, ellipse_id), state_before);
}

#[test]
pub(crate) fn pierce_ellipse_arc_conflict_leaves_geometry_and_relations_untouched() {
    let mut source = controller();
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 0.0],
        [5.0, 0.0],
        0.6,
        0.0,
        std::f64::consts::FRAC_PI_2,
    );
    let point_id = create_point(&mut source, [-4.0, 4.0]);
    select(&mut source, &[point_id]);
    constrain(&mut source, SketchConstraint::Fix);
    assert_eq!(source.session.constraint_relations.len(), 1);
    let relations_before = source.session.constraint_relations.clone();
    let state_before = ellipse_state(&source, ellipse_id);
    let undo_before = undo_depth(&source);

    let error = pierce_error(&mut source, &[point_id, ellipse_id]);
    let text = format!("{error:?}");
    assert!(
        text.contains("constraint.conflict"),
        "a pinned off-arc point cannot also pierce the constant ellipse arc: {text}"
    );
    assert_eq!(source.session.constraint_relations, relations_before);
    assert_eq!(point_of(&source, point_id), [-4.0, 4.0]);
    assert_state_close(ellipse_state(&source, ellipse_id), state_before);
    assert_eq!(undo_depth(&source), undo_before);
}

#[test]
pub(crate) fn pierce_ellipse_arc_is_refused_in_viewer_mode_without_writing() {
    let mut source = controller();
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 0.0],
        [5.0, 0.0],
        0.6,
        0.0,
        std::f64::consts::FRAC_PI_2,
    );
    let point_id = create_point(&mut source, [2.0, 1.0]);
    let before_point = point_of(&source, point_id);
    let before_state = ellipse_state(&source, ellipse_id);
    source
        .session
        .switch_mode(cad_app::AppMode::Viewer)
        .expect("viewer");

    let error = pierce_error(&mut source, &[point_id, ellipse_id]);
    assert!(
        matches!(error, cad_domain::CadError::PermissionDenied),
        "{error:?}"
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(point_of(&source, point_id), before_point);
    assert_state_close(ellipse_state(&source, ellipse_id), before_state);
}

#[test]
pub(crate) fn pierce_on_ellipse_arc_is_idempotent_for_the_same_pair() {
    let mut source = controller();
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 0.0],
        [5.0, 0.0],
        0.6,
        0.0,
        std::f64::consts::FRAC_PI_2,
    );
    let point_id = create_point(&mut source, [2.0, 1.0]);
    select(&mut source, &[point_id, ellipse_id]);
    constrain(&mut source, SketchConstraint::Pierce);
    let relations = source.session.constraint_relations.clone();
    let point_after = point_of(&source, point_id);
    let state_after = ellipse_state(&source, ellipse_id);

    select(&mut source, &[ellipse_id, point_id]);
    constrain(&mut source, SketchConstraint::Pierce);
    assert_eq!(source.session.constraint_relations.len(), 1);
    assert_eq!(source.session.constraint_relations, relations);
    assert_eq!(point_of(&source, point_id), point_after);
    assert_state_close(ellipse_state(&source, ellipse_id), state_after);
}

#[test]
pub(crate) fn undo_restores_point_after_pierce_on_ellipse_arc() {
    let mut source = controller();
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 0.0],
        [5.0, 0.0],
        0.6,
        0.0,
        std::f64::consts::FRAC_PI_2,
    );
    let point_id = create_point(&mut source, [2.0, 1.0]);
    let point_before = point_of(&source, point_id);
    let state_before = ellipse_state(&source, ellipse_id);
    select(&mut source, &[point_id, ellipse_id]);
    constrain(&mut source, SketchConstraint::Pierce);
    assert_point_on_ellipse_arc(&source, point_id, ellipse_id);

    execute(&mut source, CommandId::Undo, CommandPayload::None);
    assert_eq!(point_of(&source, point_id), point_before);
    assert_state_close(ellipse_state(&source, ellipse_id), state_before);
}

#[test]
pub(crate) fn delconstraint_drops_pierce_ellipse_arc_and_frees_the_point() {
    let mut source = controller();
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 0.0],
        [5.0, 0.0],
        0.6,
        0.0,
        std::f64::consts::FRAC_PI_2,
    );
    let point_id = create_point(&mut source, [2.0, 1.0]);
    select(&mut source, &[point_id, ellipse_id]);
    constrain(&mut source, SketchConstraint::Pierce);
    assert_eq!(source.session.constraint_relations.len(), 1);
    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(snapshot.has_pierce_ellipse_constraint());
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows.len(), 1);
    let point_before = point_of(&source, point_id);
    let state_before = ellipse_state(&source, ellipse_id);
    let undo_before = undo_depth(&source);

    select(&mut source, &[point_id]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DelConstraint),
        CommandPayload::None,
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(point_of(&source, point_id), point_before);
    assert_state_close(ellipse_state(&source, ellipse_id), state_before);
    assert_eq!(undo_depth(&source), undo_before);
    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(!snapshot.has_pierce_ellipse_constraint());
    assert!(
        snapshot
            .tables
            .get(cad_db::TableKind::Constraints)
            .is_none(),
        "a deleted pierce leaves no constraint table behind"
    );

    // With the relation gone a Y drive moves the point off the ellipse arc.
    select(&mut source, &[point_id]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::CoordinateYPoint, 7.0),
    );
    close(point_of(&source, point_id)[1], 7.0);
}
