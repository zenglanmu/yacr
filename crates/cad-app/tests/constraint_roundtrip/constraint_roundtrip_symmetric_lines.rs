#![allow(unused_imports, unused_macros)]
use super::*;

fn line_of(controller: &HostController, id: EntityId) -> ([f64; 2], [f64; 2]) {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(id).expect("line");
    match &entity.geometry {
        cad_domain::SemanticGeometry::Line { start, end } => ([start.x, start.y], [end.x, end.y]),
        other => panic!("not a LINE: {other:?}"),
    }
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-5,
        "{actual} != {expected} (within 1e-5)"
    );
}

/// Reflection of `source` about the infinite line through `a` and `b`.
fn mirror_across(source: [f64; 2], a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    let ux = b[0] - a[0];
    let uy = b[1] - a[1];
    let length = ux.hypot(uy);
    let u = [ux / length, uy / length];
    let wx = source[0] - a[0];
    let wy = source[1] - a[1];
    let along = wx * u[0] + wy * u[1];
    [
        a[0] + 2.0 * along * u[0] - wx,
        a[1] + 2.0 * along * u[1] - wy,
    ]
}

/// Every endpoint of `second` must be the mirror of the paired endpoint of
/// `first` about the axis line (`start` with `start`, `end` with `end`).
fn assert_mirrored_lines(
    controller: &HostController,
    first: EntityId,
    second: EntityId,
    axis: EntityId,
) {
    let (axis_start, axis_end) = line_of(controller, axis);
    let (first_start, first_end) = line_of(controller, first);
    let (second_start, second_end) = line_of(controller, second);
    let expected_start = mirror_across(first_start, axis_start, axis_end);
    let expected_end = mirror_across(first_end, axis_start, axis_end);
    close(expected_start[0], second_start[0]);
    close(expected_start[1], second_start[1]);
    close(expected_end[0], second_end[0]);
    close(expected_end[1], second_end[1]);
}

fn undo_depth(controller: &HostController) -> usize {
    controller
        .application
        .history
        .get(&controller.document_id)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn symmetric_once(
    controller: &mut HostController,
) -> cad_domain::CadResult<cad_app::CommandOutcome> {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller.application.execute(
        &mut controller.session,
        Command {
            schema_version: 1,
            id: CommandId::Extended(ExtendedCommandId::GeomConstraint),
            document,
            viewport,
            payload: CommandPayload::SketchConstraint(SketchConstraint::Symmetric),
        },
    )
}

fn symmetric_error(controller: &mut HostController, ids: &[EntityId]) -> cad_domain::CadError {
    select(controller, ids);
    symmetric_once(controller).expect_err("the symmetric selection or solve is refused")
}

fn point(controller: &mut HostController, at: [f64; 2]) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreatePoint,
        CommandPayload::Points(vec![Point3 {
            x: at[0],
            y: at[1],
            z: 0.0,
        }]),
    );
    EntityId(outcome.objects[0].0)
}

fn circle(controller: &mut HostController, center: [f64; 2], rim: [f64; 2]) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreateCircle,
        CommandPayload::Points(vec![
            Point3 {
                x: center[0],
                y: center[1],
                z: 0.0,
            },
            Point3 {
                x: rim[0],
                y: rim[1],
                z: 0.0,
            },
        ]),
    );
    EntityId(outcome.objects[0].0)
}

#[test]
pub(crate) fn symmetric_lines_pair_two_lines_about_the_axis_and_persist() {
    let mut source = controller();
    let first = line(&mut source, [2.0, 4.0], [2.0, 8.0]);
    let second = line(&mut source, [12.0, 6.0], [12.0, 10.0]);
    let axis = line(&mut source, [5.0, 0.0], [5.0, 10.0]);
    let first_before = line_of(&source, first);
    let second_before = line_of(&source, second);
    let axis_before = line_of(&source, axis);

    // Selection order: the first two LINEs are mirrored, the third is the
    // axis; the row keeps that order.
    select(&mut source, &[first, second, axis]);
    let before_undo = undo_depth(&source);
    constrain(&mut source, SketchConstraint::Symmetric);

    assert_eq!(source.session.constraint_relations.len(), 1);
    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Symmetric);
    assert_eq!(relation.entities, vec![first, second, axis]);
    assert_eq!(relation.value, None);
    assert_mirrored_lines(&source, first, second, axis);
    assert_eq!(
        undo_depth(&source),
        before_undo + 1,
        "one transaction / one undo step"
    );
    assert_ne!(
        line_of(&source, second),
        second_before,
        "the mirrored LINE endpoint actually moves"
    );
    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["kind"], "symmetric");
    assert_eq!(
        rows[0]["entities"],
        serde_json::json!([first.0, second.0, axis.0])
    );
    assert!(rows[0].get("value").is_none());
    assert!(rows[0].get("fixed").is_none());

    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("symmetric-lines".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    assert_eq!(
        reopened.session.constraint_relations[0].kind,
        SketchConstraint::Symmetric
    );
    assert_eq!(
        reopened.session.constraint_relations[0].entities,
        vec![first, second, axis]
    );
    assert_mirrored_lines(&reopened, first, second, axis);

    execute(&mut source, CommandId::Undo, CommandPayload::None);
    assert_eq!(line_of(&source, first), first_before);
    assert_eq!(line_of(&source, second), second_before);
    assert_eq!(line_of(&source, axis), axis_before);
}

#[test]
pub(crate) fn symmetric_lines_mirror_two_fixed_lines_about_a_fixed_axis() {
    let mut source = controller();
    let first = line(&mut source, [2.0, 4.0], [2.0, 8.0]);
    let second = line(&mut source, [12.0, 6.0], [12.0, 10.0]);
    let axis = line(&mut source, [5.0, 0.0], [5.0, 10.0]);
    select(&mut source, &[first]);
    constrain(&mut source, SketchConstraint::Fix);
    select(&mut source, &[axis]);
    constrain(&mut source, SketchConstraint::Fix);

    select(&mut source, &[first, second, axis]);
    constrain(&mut source, SketchConstraint::Symmetric);
    assert_eq!(source.session.constraint_relations.len(), 3);
    let symmetric = source
        .session
        .constraint_relations
        .iter()
        .find(|relation| relation.kind == SketchConstraint::Symmetric)
        .expect("symmetric relation");
    assert_eq!(symmetric.entities, vec![first, second, axis]);

    // The fixed LINE and axis stay put, so the mirrored LINE lands on the
    // exact mirror points: (2,4)->(8,4) and (2,8)->(8,8) about x=5.
    let (first_start, first_end) = line_of(&source, first);
    close(first_start[0], 2.0);
    close(first_start[1], 4.0);
    close(first_end[0], 2.0);
    close(first_end[1], 8.0);
    let (axis_start, axis_end) = line_of(&source, axis);
    close(axis_start[0], 5.0);
    close(axis_start[1], 0.0);
    close(axis_end[0], 5.0);
    close(axis_end[1], 10.0);
    let (start, end) = line_of(&source, second);
    close(start[0], 8.0);
    close(start[1], 4.0);
    close(end[0], 8.0);
    close(end[1], 8.0);
    assert_mirrored_lines(&source, first, second, axis);
}

#[test]
pub(crate) fn symmetric_lines_keep_selection_order_and_are_idempotent() {
    let mut source = controller();
    let first = line(&mut source, [2.0, 4.0], [2.0, 8.0]);
    let second = line(&mut source, [12.0, 6.0], [12.0, 10.0]);
    let axis = line(&mut source, [5.0, 0.0], [5.0, 10.0]);

    // The mirrored lines are selected in the opposite order: the row keeps it.
    select(&mut source, &[second, first, axis]);
    constrain(&mut source, SketchConstraint::Symmetric);
    assert_eq!(source.session.constraint_relations.len(), 1);
    assert_eq!(
        source.session.constraint_relations[0].entities,
        vec![second, first, axis]
    );

    // The same pair in the other order is the same relation: no second row is
    // added and the stored order is unchanged.
    select(&mut source, &[first, second, axis]);
    constrain(&mut source, SketchConstraint::Symmetric);
    assert_eq!(
        source.session.constraint_relations.len(),
        1,
        "two mirrored LINEs and their axis are one relation"
    );
    assert_eq!(
        source.session.constraint_relations[0].entities,
        vec![second, first, axis]
    );
    assert_mirrored_lines(&source, first, second, axis);
}

#[test]
pub(crate) fn symmetric_lines_refuse_wrong_selections_by_name() {
    let mut source = controller();
    let first = line(&mut source, [0.0, 0.0], [2.0, 0.0]);
    let second = line(&mut source, [0.0, 3.0], [2.0, 3.0]);
    let axis = line(&mut source, [5.0, 0.0], [5.0, 10.0]);
    let first_point = point(&mut source, [1.0, 1.0]);
    let second_point = point(&mut source, [2.0, 2.0]);
    let circle_id = circle(&mut source, [5.0, 5.0], [7.0, 5.0]);
    let before_undo = undo_depth(&source);

    for (ids, expected) in [
        (vec![], "constraint.selection_required"),
        (vec![first, second], "constraint.symmetric_entities"),
        (
            vec![first, second, circle_id],
            "constraint.symmetric_entities",
        ),
        (
            vec![first, second, first_point],
            "constraint.symmetric_entities",
        ),
        (
            vec![first, first_point, axis],
            "constraint.symmetric_entities",
        ),
        (
            vec![first, second, axis, first_point],
            "constraint.symmetric_entities",
        ),
        (
            vec![first, second, first_point, second_point],
            "constraint.symmetric_entities",
        ),
        (vec![first, first, axis], "constraint.symmetric_entities"),
        (
            vec![first_point, axis, second_point, first],
            "constraint.symmetric_entities",
        ),
    ] {
        let error = symmetric_error(&mut source, &ids);
        let text = format!("{error:?}");
        assert!(text.contains(expected), "SYMMETRIC {expected}: {text}");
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

    // A reference to another document is refused by name.
    let document = source.document_id;
    source.session.selection = SelectionSet::from_refs(vec![SelectionRef {
        document: cad_domain::DocumentId(document.0.saturating_add(999)),
        entity: first,
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let error = symmetric_once(&mut source).expect_err("a foreign reference is refused");
    let text = format!("{error:?}");
    assert!(text.contains("constraint.foreign_document"), "{text}");

    // A sub-element reference is refused by name.
    source.session.selection = SelectionSet::from_refs(vec![SelectionRef {
        document,
        entity: first,
        instance: InstancePath::default(),
        sub_element: Some(cad_domain::SubElementId {
            source_key: "edge:1".into(),
            topology_revision: cad_domain::Revision(0),
        }),
    }]);
    let error = symmetric_once(&mut source).expect_err("a sub-element reference is refused");
    let text = format!("{error:?}");
    assert!(text.contains("constraint.not_addressable"), "{text}");
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(undo_depth(&source), before_undo);
}

#[test]
pub(crate) fn symmetric_lines_conflict_leaves_geometry_and_relations_untouched() {
    let mut source = controller();
    let first = line(&mut source, [2.0, 4.0], [2.0, 8.0]);
    let second = line(&mut source, [12.0, 6.0], [12.0, 10.0]);
    let axis = line(&mut source, [5.0, 0.0], [5.0, 10.0]);
    for id in [first, axis, second] {
        select(&mut source, &[id]);
        constrain(&mut source, SketchConstraint::Fix);
    }
    let relations_before = source.session.constraint_relations.clone();
    let first_before = line_of(&source, first);
    let second_before = line_of(&source, second);
    let axis_before = line_of(&source, axis);
    let undo_before = undo_depth(&source);

    let error = symmetric_error(&mut source, &[first, second, axis]);
    let text = format!("{error:?}");
    assert!(
        text.contains("constraint.conflict"),
        "three pinned lines that cannot mirror are a conflict: {text}"
    );
    assert_eq!(
        source.session.constraint_relations, relations_before,
        "the conflicting relation is not kept"
    );
    assert_eq!(line_of(&source, first), first_before);
    assert_eq!(line_of(&source, second), second_before);
    assert_eq!(line_of(&source, axis), axis_before);
    assert_eq!(undo_depth(&source), undo_before);
}

#[test]
pub(crate) fn symmetric_lines_are_refused_in_viewer_mode_without_writing() {
    let mut source = controller();
    let first = line(&mut source, [2.0, 4.0], [2.0, 8.0]);
    let second = line(&mut source, [12.0, 6.0], [12.0, 10.0]);
    let axis = line(&mut source, [5.0, 0.0], [5.0, 10.0]);
    let first_before = line_of(&source, first);
    let second_before = line_of(&source, second);
    let axis_before = line_of(&source, axis);
    source
        .session
        .switch_mode(cad_app::AppMode::Viewer)
        .expect("viewer");

    let error = symmetric_error(&mut source, &[first, second, axis]);
    assert!(
        matches!(error, cad_domain::CadError::PermissionDenied),
        "{error:?}"
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(line_of(&source, first), first_before);
    assert_eq!(line_of(&source, second), second_before);
    assert_eq!(line_of(&source, axis), axis_before);
}

#[test]
pub(crate) fn delconstraint_drops_symmetric_lines_and_frees_the_lines() {
    let mut source = controller();
    let first = line(&mut source, [2.0, 4.0], [2.0, 8.0]);
    let second = line(&mut source, [12.0, 6.0], [12.0, 10.0]);
    let axis = line(&mut source, [5.0, 0.0], [5.0, 10.0]);
    select(&mut source, &[first, second, axis]);
    constrain(&mut source, SketchConstraint::Symmetric);
    let first_before = line_of(&source, first);
    let second_before = line_of(&source, second);
    let axis_before = line_of(&source, axis);
    let undo_before = undo_depth(&source);

    select(&mut source, &[second]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DelConstraint),
        CommandPayload::None,
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(line_of(&source, first), first_before);
    assert_eq!(line_of(&source, second), second_before);
    assert_eq!(line_of(&source, axis), axis_before);
    assert_eq!(undo_depth(&source), undo_before);
    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(
        snapshot
            .tables
            .get(cad_db::TableKind::Constraints)
            .is_none(),
        "a deleted symmetric-lines relation leaves no table behind"
    );
}
