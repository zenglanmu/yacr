
#[test]
pub(crate) fn delconstraint_drops_midpoint_and_symmetric_relations_without_moving_geometry() {
    // MIDPOINT: deleting the line drops the relation; the solved geometry is
    // kept.
    let mut midpoint = controller();
    let line_id = line(&mut midpoint, [0.0, 0.0], [10.0, 0.0]);
    let point_id = point(&mut midpoint, [5.0, 5.0]);
    select(&mut midpoint, &[point_id, line_id]);
    constrain(&mut midpoint, SketchConstraint::Midpoint);
    let line_before = line_of(&midpoint, line_id);
    let point_before = point_of(&midpoint, point_id);
    let undo_before = undo_depth(&midpoint);
    select(&mut midpoint, &[line_id]);
    execute(
        &mut midpoint,
        CommandId::Extended(ExtendedCommandId::DelConstraint),
        CommandPayload::None,
    );
    assert!(midpoint.session.constraint_relations.is_empty());
    assert_eq!(line_of(&midpoint, line_id), line_before);
    assert_eq!(point_of(&midpoint, point_id), point_before);
    assert_eq!(undo_depth(&midpoint), undo_before);
    let snapshot = midpoint.snapshot_document().expect("snapshot");
    assert!(
        snapshot
            .tables
            .get(cad_db::TableKind::Constraints)
            .is_none(),
        "a deleted midpoint leaves no table behind"
    );

    // SYMMETRIC: deleting either point drops the relation.
    let mut symmetric = controller();
    let axis = line(&mut symmetric, [0.0, 0.0], [10.0, 0.0]);
    let first = point(&mut symmetric, [2.0, 3.0]);
    let second = point(&mut symmetric, [8.0, 1.0]);
    select(&mut symmetric, &[first, second, axis]);
    constrain(&mut symmetric, SketchConstraint::Symmetric);
    let axis_before = line_of(&symmetric, axis);
    let first_before = point_of(&symmetric, first);
    let second_before = point_of(&symmetric, second);
    let undo_before = undo_depth(&symmetric);
    select(&mut symmetric, &[first]);
    execute(
        &mut symmetric,
        CommandId::Extended(ExtendedCommandId::DelConstraint),
        CommandPayload::None,
    );
    assert!(symmetric.session.constraint_relations.is_empty());
    assert_eq!(line_of(&symmetric, axis), axis_before);
    assert_eq!(point_of(&symmetric, first), first_before);
    assert_eq!(point_of(&symmetric, second), second_before);
    assert_eq!(undo_depth(&symmetric), undo_before);
    let snapshot = symmetric.snapshot_document().expect("snapshot");
    assert!(
        snapshot
            .tables
            .get(cad_db::TableKind::Constraints)
            .is_none(),
        "a deleted symmetric relation leaves no table behind"
    );
}

#[test]
pub(crate) fn midpoint_conflict_leaves_geometry_and_relations_untouched() {
    let mut source = controller();
    let first_line = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let second_line = line(&mut source, [0.0, 3.0], [10.0, 3.0]);
    let hub = point(&mut source, [5.0, 0.0]);

    // Pin the hub's height and the second line's height so the two midpoint
    // relations have no common point: line2 wants the midpoint at y = 3 while
    // the hub is pinned to y = 0.
    dim(
        &mut source,
        &[hub],
        SketchDimensionKind::CoordinateYPoint,
        0.0,
    );
    dim(
        &mut source,
        &[second_line],
        SketchDimensionKind::CoordinateY,
        3.0,
    );
    dim(
        &mut source,
        &[second_line],
        SketchDimensionKind::CoordinateYEnd,
        3.0,
    );
    select(&mut source, &[hub, first_line]);
    constrain(&mut source, SketchConstraint::Midpoint);

    let relations_before = source.session.constraint_relations.clone();
    let hub_before = point_of(&source, hub);
    let first_before = line_of(&source, first_line);
    let second_before = line_of(&source, second_line);
    let undo_before = undo_depth(&source);

    let error = midpoint_error(&mut source, &[hub, second_line]);
    let text = format!("{error:?}");
    assert!(
        text.contains("constraint.conflict"),
        "a pinned contradictory midpoint pair is a conflict: {text}"
    );
    assert_eq!(
        source.session.constraint_relations, relations_before,
        "the conflicting relation is not kept"
    );
    assert_eq!(
        point_of(&source, hub),
        hub_before,
        "the geometry is unchanged"
    );
    assert_eq!(
        line_of(&source, first_line),
        first_before,
        "the geometry is unchanged"
    );
    assert_eq!(
        line_of(&source, second_line),
        second_before,
        "the geometry is unchanged"
    );
    assert_eq!(
        undo_depth(&source),
        undo_before,
        "no transaction is written"
    );
}

#[test]
pub(crate) fn symmetric_conflict_leaves_geometry_and_relations_untouched() {
    let mut source = controller();
    let first_line = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let second_line = line(&mut source, [0.0, 3.0], [10.0, 3.0]);
    let first = point(&mut source, [2.0, 3.0]);
    let second = point(&mut source, [2.0, -3.0]);

    // Pin the pair across y = 0, so the first axis is consistent, and pin the
    // second axis at y = 3: a reflection about y = 3 cannot keep the pinned
    // pair where it is.
    dim(
        &mut source,
        &[first],
        SketchDimensionKind::CoordinateYPoint,
        3.0,
    );
    dim(
        &mut source,
        &[second],
        SketchDimensionKind::CoordinateYPoint,
        -3.0,
    );
    dim(
        &mut source,
        &[first],
        SketchDimensionKind::CoordinateXPoint,
        2.0,
    );
    dim(
        &mut source,
        &[second],
        SketchDimensionKind::CoordinateXPoint,
        2.0,
    );
    dim(
        &mut source,
        &[second_line],
        SketchDimensionKind::CoordinateY,
        3.0,
    );
    dim(
        &mut source,
        &[second_line],
        SketchDimensionKind::CoordinateYEnd,
        3.0,
    );
    dim(
        &mut source,
        &[second_line],
        SketchDimensionKind::CoordinateX,
        0.0,
    );
    dim(
        &mut source,
        &[second_line],
        SketchDimensionKind::CoordinateXEnd,
        10.0,
    );
    select(&mut source, &[first, second, first_line]);
    constrain(&mut source, SketchConstraint::Symmetric);

    let relations_before = source.session.constraint_relations.clone();
    let first_before = point_of(&source, first);
    let second_before = point_of(&source, second);
    let undo_before = undo_depth(&source);

    let error = symmetric_error(&mut source, &[first, second, second_line]);
    let text = format!("{error:?}");
    assert!(
        text.contains("constraint.conflict"),
        "a pinned contradictory symmetric pair is a conflict: {text}"
    );
    assert_eq!(
        source.session.constraint_relations, relations_before,
        "the conflicting relation is not kept"
    );
    assert_eq!(
        point_of(&source, first),
        first_before,
        "the geometry is unchanged"
    );
    assert_eq!(
        point_of(&source, second),
        second_before,
        "the geometry is unchanged"
    );
    assert_eq!(
        undo_depth(&source),
        undo_before,
        "no transaction is written"
    );
}
