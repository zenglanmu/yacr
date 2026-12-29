
#[test]
pub(crate) fn pierce_ellipse_is_refused_in_viewer_mode_without_writing() {
    let mut source = controller();
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 0.0],
        [10.0, 0.0],
        0.5,
        0.0,
        std::f64::consts::TAU,
    );
    let point_id = create_point(&mut source, [14.0, 0.0]);
    let before_point = point_of(&source, point_id);
    let before_frame = ellipse_frame(&source, ellipse_id);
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
    assert_eq!(ellipse_frame(&source, ellipse_id), before_frame);
}

#[test]
pub(crate) fn delconstraint_drops_pierce_ellipse_and_frees_the_point() {
    let mut source = controller();
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 0.0],
        [10.0, 0.0],
        0.5,
        0.0,
        std::f64::consts::TAU,
    );
    let point_id = create_point(&mut source, [14.0, 0.0]);
    select(&mut source, &[point_id, ellipse_id]);
    constrain(&mut source, SketchConstraint::Pierce);
    assert_eq!(source.session.constraint_relations.len(), 1);
    let frame_before = ellipse_frame(&source, ellipse_id);
    let point_before = point_of(&source, point_id);
    let undo_before = undo_depth(&source);

    select(&mut source, &[point_id]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DelConstraint),
        CommandPayload::None,
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(point_of(&source, point_id), point_before);
    assert_eq!(ellipse_frame(&source, ellipse_id), frame_before);
    assert_eq!(undo_depth(&source), undo_before);
    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(
        snapshot
            .tables
            .get(cad_db::TableKind::Constraints)
            .is_none(),
        "a deleted pierce leaves no constraint table behind"
    );

    // With the relation gone a Y drive moves the point off the ellipse again.
    select(&mut source, &[point_id]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::CoordinateYPoint, 7.0),
    );
    close(point_of(&source, point_id)[1], 7.0);
}
