
#[test]
pub(crate) fn tangent_ellipse_refuses_wrong_selections_and_tilted_plane_by_name() {
    let mut source = controller();
    let first_line = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let second_line = line(&mut source, [0.0, 3.0], [10.0, 3.0]);
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 6.0],
        [10.0, 0.0],
        0.5,
        0.0,
        std::f64::consts::TAU,
    );
    let second_ellipse = create_ellipse(
        &mut source,
        [20.0, 0.0],
        [10.0, 0.0],
        0.5,
        0.0,
        std::f64::consts::TAU,
    );
    let circle_id = EntityId({
        let outcome = execute(
            &mut source,
            CommandId::CreateCircle,
            CommandPayload::Points(vec![at([5.0, 5.0]), at([7.0, 5.0])]),
        );
        outcome.objects[0].0
    });
    let point_id = EntityId({
        let outcome = execute(
            &mut source,
            CommandId::CreatePoint,
            CommandPayload::Points(vec![at([1.0, 1.0])]),
        );
        outcome.objects[0].0
    });
    let tilted_id = create_vertical_ellipse(&mut source);
    let ellipse_before = ellipse_geometry(&source, ellipse_id);
    let tilted_before = ellipse_geometry(&source, tilted_id);
    let before_undo = undo_depth(&source);

    for (ids, expected, detail) in [
        (vec![], "constraint.selection_required", ""),
        (
            vec![ellipse_id],
            "constraint.tangent_entities",
            "one LINE and one CIRCLE",
        ),
        (
            vec![first_line, second_line],
            "constraint.tangent_entities",
            "one LINE and one CIRCLE",
        ),
        (
            vec![ellipse_id, second_ellipse],
            "constraint.tangent_entities",
            "one LINE and one CIRCLE",
        ),
        (
            vec![ellipse_id, circle_id],
            "constraint.tangent_entities",
            "one LINE and one CIRCLE",
        ),
        (
            vec![ellipse_id, point_id],
            "constraint.tangent_entities",
            "TANGENT needs one LINE",
        ),
        (
            vec![first_line, tilted_id],
            "constraint.tangent_entities",
            "XY-parallel",
        ),
    ] {
        let error = tangent_error(&mut source, &ids);
        let text = format!("{error:?}");
        assert!(text.contains(expected), "{expected}: {text}");
        if !detail.is_empty() {
            assert!(text.contains(detail), "detail {detail}: {text}");
        }
        assert!(
            source.session.constraint_relations.is_empty(),
            "a refusal writes no relation: {ids:?}"
        );
        assert_eq!(
            undo_depth(&source),
            before_undo,
            "a refusal writes no transaction: {ids:?}"
        );
    }
    assert_eq!(ellipse_geometry(&source, ellipse_id), ellipse_before);
    assert_eq!(ellipse_geometry(&source, tilted_id), tilted_before);

    // A reference to another document is refused by name.
    let document = source.document_id;
    source.session.selection = SelectionSet::from_refs(vec![SelectionRef {
        document: cad_domain::DocumentId(document.0.saturating_add(999)),
        entity: ellipse_id,
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let error = tangent_once(&mut source).expect_err("a foreign reference is refused");
    let text = format!("{error:?}");
    assert!(text.contains("constraint.foreign_document"), "{text}");

    // A sub-element reference is refused by name.
    source.session.selection = SelectionSet::from_refs(vec![SelectionRef {
        document,
        entity: ellipse_id,
        instance: InstancePath::default(),
        sub_element: Some(cad_domain::SubElementId {
            source_key: "edge:1".into(),
            topology_revision: cad_domain::Revision(0),
        }),
    }]);
    let error = tangent_once(&mut source).expect_err("a sub-element reference is refused");
    let text = format!("{error:?}");
    assert!(text.contains("constraint.not_addressable"), "{text}");

    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(undo_depth(&source), before_undo);
}

#[test]
pub(crate) fn tangent_ellipse_conflict_leaves_geometry_and_relations_untouched() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 6.0],
        [10.0, 0.0],
        0.5,
        0.0,
        std::f64::consts::TAU,
    );
    // Pin the line at y=0, which is not tangent to the ellipse (the bottom
    // tangent is y=1 for a horizontal line, and any tilted tangent is farther
    // from the fixed pair of endpoints).
    select(&mut source, &[line_id]);
    constrain(&mut source, SketchConstraint::Fix);
    assert_eq!(source.session.constraint_relations.len(), 1);

    let relations_before = source.session.constraint_relations.clone();
    let line_before = line_of(&source, line_id);
    let ellipse_before = ellipse_geometry(&source, ellipse_id);
    let undo_before = undo_depth(&source);

    let error = tangent_error(&mut source, &[line_id, ellipse_id]);
    let text = format!("{error:?}");
    assert!(
        text.contains("constraint.conflict"),
        "a pinned non-tangent line cannot also be tangent: {text}"
    );
    assert_eq!(
        source.session.constraint_relations, relations_before,
        "the conflicting relation is not kept"
    );
    assert_eq!(line_of(&source, line_id), line_before);
    assert_eq!(ellipse_geometry(&source, ellipse_id), ellipse_before);
    assert_eq!(
        undo_depth(&source),
        undo_before,
        "no transaction is written"
    );
}

#[test]
pub(crate) fn tangent_ellipse_is_refused_in_viewer_mode_without_writing() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 6.0],
        [10.0, 0.0],
        0.5,
        0.0,
        std::f64::consts::TAU,
    );
    let line_before = line_of(&source, line_id);
    let ellipse_before = ellipse_geometry(&source, ellipse_id);
    source
        .session
        .switch_mode(cad_app::AppMode::Viewer)
        .expect("viewer");

    let error = tangent_error(&mut source, &[line_id, ellipse_id]);
    assert!(
        matches!(error, cad_domain::CadError::PermissionDenied),
        "{error:?}"
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(line_of(&source, line_id), line_before);
    assert_eq!(ellipse_geometry(&source, ellipse_id), ellipse_before);
}

#[test]
pub(crate) fn repeating_tangent_ellipse_refreshes_the_stored_side_from_current_geometry() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 6.0],
        [10.0, 0.0],
        0.5,
        0.0,
        std::f64::consts::TAU,
    );
    select(&mut source, &[line_id, ellipse_id]);
    constrain(&mut source, SketchConstraint::Tangent);
    assert_eq!(source.session.constraint_relations[0].value, Some(1.0));

    // Simulate a stale stored side: re-applying TANGENT recomputes the side
    // from the current geometry and replaces the value instead of adding a
    // second conflicting relation.
    source.session.constraint_relations[0].value = Some(-1.0);
    select(&mut source, &[ellipse_id, line_id]);
    constrain(&mut source, SketchConstraint::Tangent);

    assert_eq!(
        source.session.constraint_relations.len(),
        1,
        "one relation per unordered line/curve pair"
    );
    assert_eq!(
        source.session.constraint_relations[0].entities,
        vec![line_id, ellipse_id]
    );
    assert_eq!(
        source.session.constraint_relations[0].value,
        Some(1.0),
        "re-applying refreshes the side from the current geometry"
    );
    let (signed, half_width) = signed_and_half_width(&source, line_id, ellipse_id, 1.0);
    close(signed, half_width);
    assert!(
        signed > 0.0,
        "the refreshed +side keeps the center above: {signed}"
    );
}

#[test]
pub(crate) fn delconstraint_drops_tangent_ellipse_and_frees_the_line() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 6.0],
        [10.0, 0.0],
        0.5,
        0.0,
        std::f64::consts::TAU,
    );
    select(&mut source, &[line_id, ellipse_id]);
    constrain(&mut source, SketchConstraint::Tangent);
    assert_eq!(source.session.constraint_relations.len(), 1);
    let line_before = line_of(&source, line_id);
    let ellipse_before = ellipse_geometry(&source, ellipse_id);
    let undo_before = undo_depth(&source);

    select(&mut source, &[ellipse_id]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DelConstraint),
        CommandPayload::None,
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(line_of(&source, line_id), line_before);
    assert_eq!(ellipse_geometry(&source, ellipse_id), ellipse_before);
    assert_eq!(undo_depth(&source), undo_before);
    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(
        !snapshot.has_tangent_ellipse_constraint(),
        "a deleted tangent leaves no ELLIPSE tangent tier behind"
    );
    assert!(
        snapshot
            .tables
            .get(cad_db::TableKind::Constraints)
            .is_none(),
        "a deleted tangent leaves no constraint table behind"
    );

    // With the relation gone a Y drive moves the line off the tangency again.
    select(&mut source, &[line_id]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::CoordinateY, 7.0),
    );
    close(line_of(&source, line_id).0[1], 7.0);
}
