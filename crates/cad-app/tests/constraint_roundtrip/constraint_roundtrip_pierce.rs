#![allow(unused_imports, unused_macros)]
use super::*;

fn at(value: [f64; 2]) -> Point3 {
    Point3 {
        x: value[0],
        y: value[1],
        z: 0.0,
    }
}

fn point(controller: &mut HostController, position: [f64; 2]) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreatePoint,
        CommandPayload::Points(vec![at(position)]),
    );
    EntityId(outcome.objects[0].0)
}

fn circle(controller: &mut HostController, center: [f64; 2], rim: [f64; 2]) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreateCircle,
        CommandPayload::Points(vec![at(center), at(rim)]),
    );
    EntityId(outcome.objects[0].0)
}

fn arc(
    controller: &mut HostController,
    first: [f64; 2],
    second: [f64; 2],
    third: [f64; 2],
) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreateArc,
        CommandPayload::Points(vec![at(first), at(second), at(third)]),
    );
    EntityId(outcome.objects[0].0)
}

fn ellipse(controller: &mut HostController) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreateEllipse,
        CommandPayload::Points(vec![at([-2.0, 0.0]), at([2.0, 0.0]), at([0.0, 1.0])]),
    );
    EntityId(outcome.objects[0].0)
}

fn point_of(controller: &HostController, id: EntityId) -> [f64; 2] {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(id).expect("point");
    match &entity.geometry {
        cad_domain::SemanticGeometry::Point(position) => [position.x, position.y],
        other => panic!("not a POINT: {other:?}"),
    }
}

fn line_of(controller: &HostController, id: EntityId) -> ([f64; 2], [f64; 2]) {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(id).expect("line");
    match &entity.geometry {
        cad_domain::SemanticGeometry::Line { start, end } => ([start.x, start.y], [end.x, end.y]),
        other => panic!("not a LINE: {other:?}"),
    }
}

fn radial_of(controller: &HostController, id: EntityId) -> ([f64; 2], f64) {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(id).expect("radial");
    match &entity.geometry {
        cad_domain::SemanticGeometry::Circle { center, radius, .. }
        | cad_domain::SemanticGeometry::Arc { center, radius, .. } => {
            ([center.x, center.y], *radius)
        }
        other => panic!("not a CIRCLE/ARC: {other:?}"),
    }
}

fn arc_span(controller: &HostController, id: EntityId) -> (f64, f64) {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(id).expect("arc");
    match &entity.geometry {
        cad_domain::SemanticGeometry::Arc { start, sweep, .. } => (*start, *sweep),
        other => panic!("not an ARC: {other:?}"),
    }
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-5,
        "{actual} != {expected} (within 1e-5)"
    );
}

fn undo_depth(controller: &HostController) -> usize {
    controller
        .application
        .history
        .get(&controller.document_id)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

/// Signed distance of `at` from the infinite line start -> end, positive on
/// the left of the segment.
fn signed_distance(line: ([f64; 2], [f64; 2]), at: [f64; 2]) -> f64 {
    let (start, end) = line;
    let ux = end[0] - start[0];
    let uy = end[1] - start[1];
    (ux * (at[1] - start[1]) - uy * (at[0] - start[0])) / ux.hypot(uy)
}

fn pierce_once(controller: &mut HostController) -> cad_domain::CadResult<cad_app::CommandOutcome> {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller.application.execute(
        &mut controller.session,
        Command {
            schema_version: 1,
            id: CommandId::Extended(ExtendedCommandId::GeomConstraint),
            document,
            viewport,
            payload: CommandPayload::SketchConstraint(SketchConstraint::Pierce),
        },
    )
}

fn pierce_error(controller: &mut HostController, ids: &[EntityId]) -> cad_domain::CadError {
    select(controller, ids);
    pierce_once(controller).expect_err("the pierce selection or solve is refused")
}

#[test]
pub(crate) fn pierce_point_onto_line_solves_writes_back_and_persists() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let point_id = point(&mut source, [5.0, 3.0]);
    // Curve first: the stored row is still normalized point-first.
    select(&mut source, &[line_id, point_id]);
    let before_undo = undo_depth(&source);
    let outcome = pierce_once(&mut source).expect("PIERCE applies");

    assert!(
        outcome.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "constraint.applied"
                && diagnostic.message.contains("solved 1 point(s)")
        }),
        "the POINT entity is part of the solved model and written back: {:?}",
        outcome.diagnostics
    );
    assert_eq!(source.session.constraint_relations.len(), 1);
    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Pierce);
    assert_eq!(relation.kind.token(), "PIERCE");
    assert_eq!(relation.entities, vec![point_id, line_id]);
    assert_eq!(relation.value, None);
    assert!(relation.fixed.is_empty());
    let (start, end) = line_of(&source, line_id);
    let at = point_of(&source, point_id);
    close(signed_distance((start, end), at), 0.0);
    assert!(
        (at[1] - 3.0).abs() > 1e-3,
        "the off-line point moves onto the solved line: {at:?}"
    );
    assert_eq!(
        undo_depth(&source),
        before_undo + 1,
        "one transaction / one undo step"
    );

    // Repeating the same pair (in the other selection order) is idempotent.
    select(&mut source, &[point_id, line_id]);
    let _ = pierce_once(&mut source).expect("repeating PIERCE succeeds");
    assert_eq!(source.session.constraint_relations.len(), 1);

    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["kind"], "pierce");
    assert_eq!(
        rows[0]["entities"],
        serde_json::json!([point_id.0, line_id.0])
    );
    assert!(rows[0].get("value").is_none());
    assert!(rows[0].get("fixed").is_none());

    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("pierce-line".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    let loaded = &reopened.session.constraint_relations[0];
    assert_eq!(loaded.kind, SketchConstraint::Pierce);
    assert_eq!(loaded.entities, vec![point_id, line_id]);
    let (start, end) = line_of(&reopened, line_id);
    let at = point_of(&reopened, point_id);
    close(signed_distance((start, end), at), 0.0);

    // Undo restores the geometry (the relation list is not part of the
    // drawing undo record, so it stays session-only). The idempotent repeat
    // above is its own transaction, so it takes two undos to return to the
    // geometry from before the first PIERCE.
    execute(&mut source, CommandId::Undo, CommandPayload::None);
    execute(&mut source, CommandId::Undo, CommandPayload::None);
    let (start, end) = line_of(&source, line_id);
    assert!(start[0].abs() < 1e-9 && start[1].abs() < 1e-9, "{start:?}");
    assert!(
        (end[0] - 10.0).abs() < 1e-9 && end[1].abs() < 1e-9,
        "{end:?}"
    );
    let restored = point_of(&source, point_id);
    assert!(
        (restored[0] - 5.0).abs() < 1e-9 && (restored[1] - 3.0).abs() < 1e-9,
        "{restored:?}"
    );
}

#[test]
pub(crate) fn pierce_point_onto_circle_moves_point_or_radius() {
    let mut source = controller();
    let circle_id = circle(&mut source, [0.0, 0.0], [5.0, 0.0]);
    let point_id = point(&mut source, [10.0, 0.0]);
    select(&mut source, &[point_id, circle_id]);
    constrain(&mut source, SketchConstraint::Pierce);

    assert_eq!(source.session.constraint_relations.len(), 1);
    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Pierce);
    assert_eq!(relation.entities, vec![point_id, circle_id]);
    assert_eq!(relation.value, None);
    let (center, radius) = radial_of(&source, circle_id);
    let at = point_of(&source, point_id);
    let distance = (at[0] - center[0]).hypot(at[1] - center[1]);
    close(distance, radius);
    assert!(radius > 0.0, "the solved radius stays positive: {radius}");
    assert!(
        (radius - 5.0).abs() > 1e-3
            || (at[0] - 10.0).abs() > 1e-3
            || center[0].abs() > 1e-3
            || center[1].abs() > 1e-3,
        "the projection moves the point, the center and/or the radius: \
         at={at:?} center={center:?} radius={radius}"
    );
}

#[test]
pub(crate) fn pierce_point_onto_arc_uses_the_arc_segment_and_keeps_the_span() {
    let mut source = controller();
    // Three-point ARC through (0, 0), (5, 5) and (10, 0): center (5, 0),
    // radius 5, upper semicircle (start pi, sweep -pi). The POINT at
    // center + 3 * radius on +X has angle 0, which is the arc's stored end
    // point (endpoints are included), so the arc-segment solver lands it on
    // the endpoint (10, 0). The old supporting-circle mapping would also have
    // accepted that point, but would have accepted a point anywhere else on
    // the full circle too — the assertion below checks the solved point
    // actually lies inside the arc's own signed sweep.
    let arc_id = arc(&mut source, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
    let (center, radius) = radial_of(&source, arc_id);
    let span = arc_span(&source, arc_id);
    let point_id = point(&mut source, [center[0] + 3.0 * radius, center[1]]);
    select(&mut source, &[arc_id, point_id]);
    constrain(&mut source, SketchConstraint::Pierce);

    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Pierce);
    assert_eq!(relation.entities, vec![point_id, arc_id]);
    let (solved_center, solved_radius) = radial_of(&source, arc_id);
    let at = point_of(&source, point_id);
    let distance = (at[0] - solved_center[0]).hypot(at[1] - solved_center[1]);
    close(distance, solved_radius);
    assert!(solved_radius > 0.0, "{solved_radius}");
    let (start_after, sweep_after) = arc_span(&source, arc_id);
    let phi = (at[1] - solved_center[1]).atan2(at[0] - solved_center[0]);
    let wrap = |angle: f64| {
        let tau = std::f64::consts::TAU;
        let mut delta = angle % tau;
        if delta < 0.0 {
            delta += tau;
        }
        delta
    };
    let inside = if sweep_after >= 0.0 {
        wrap(phi - start_after) <= sweep_after + 1e-6
    } else {
        wrap(start_after - phi) <= -sweep_after + 1e-6
    };
    assert!(
        inside,
        "the point angle {phi} must lie in the solved arc sweep start {start_after} sweep \
         {sweep_after}: {at:?}"
    );
    assert_eq!(
        arc_span(&source, arc_id),
        span,
        "PIERCE (minor 96) solves on the arc segment but preserves the arc span"
    );
}

#[test]
pub(crate) fn pierce_refuses_wrong_selections_by_name() {
    let mut source = controller();
    let first_line = line(&mut source, [0.0, 0.0], [2.0, 0.0]);
    let second_line = line(&mut source, [0.0, 3.0], [2.0, 3.0]);
    let circle_id = circle(&mut source, [5.0, 5.0], [7.0, 5.0]);
    let point_id = point(&mut source, [1.0, 1.0]);
    let second_point = point(&mut source, [2.0, 2.0]);
    let ellipse_id = ellipse(&mut source);
    let second_ellipse = ellipse(&mut source);
    let before_undo = undo_depth(&source);

    for (ids, expected) in [
        (vec![], "constraint.selection_required"),
        (vec![point_id], "constraint.pierce_entities"),
        (vec![first_line], "constraint.pierce_entities"),
        (
            vec![point_id, first_line, circle_id],
            "constraint.pierce_entities",
        ),
        (vec![first_line, second_line], "constraint.pierce_entities"),
        (vec![point_id, second_point], "constraint.pierce_entities"),
        (
            vec![ellipse_id, second_ellipse],
            "constraint.pierce_entities",
        ),
    ] {
        let error = pierce_error(&mut source, &ids);
        let text = format!("{error:?}");
        assert!(text.contains(expected), "PIERCE {expected}: {text}");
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
        entity: point_id,
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let error = pierce_once(&mut source).expect_err("a foreign reference is refused");
    let text = format!("{error:?}");
    assert!(text.contains("constraint.foreign_document"), "{text}");

    // A sub-element reference is refused by name.
    source.session.selection = SelectionSet::from_refs(vec![SelectionRef {
        document,
        entity: point_id,
        instance: InstancePath::default(),
        sub_element: Some(cad_domain::SubElementId {
            source_key: "edge:1".into(),
            topology_revision: cad_domain::Revision(0),
        }),
    }]);
    let error = pierce_once(&mut source).expect_err("a sub-element reference is refused");
    let text = format!("{error:?}");
    assert!(text.contains("constraint.not_addressable"), "{text}");

    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(undo_depth(&source), before_undo);
}

#[test]
pub(crate) fn pierce_is_refused_in_viewer_mode_without_writing() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let point_id = point(&mut source, [5.0, 5.0]);
    let before_point = point_of(&source, point_id);
    let before_line = line_of(&source, line_id);
    source
        .session
        .switch_mode(cad_app::AppMode::Viewer)
        .expect("viewer");

    let error = pierce_error(&mut source, &[point_id, line_id]);
    assert!(
        matches!(error, cad_domain::CadError::PermissionDenied),
        "{error:?}"
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(point_of(&source, point_id), before_point);
    assert_eq!(line_of(&source, line_id), before_line);
}

#[test]
pub(crate) fn fixed_off_line_point_conflicts_with_pierce_without_writing() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let point_id = point(&mut source, [5.0, 5.0]);
    select(&mut source, &[point_id]);
    constrain(&mut source, SketchConstraint::Fix);
    // The line is fixed too: with only the point pinned the free line could
    // move through the pinned point, which would make PIERCE satisfiable.
    select(&mut source, &[line_id]);
    constrain(&mut source, SketchConstraint::Fix);
    assert_eq!(source.session.constraint_relations.len(), 2);
    assert!(source
        .session
        .constraint_relations
        .iter()
        .all(|relation| relation.kind == SketchConstraint::Fix));
    let relations_before = source.session.constraint_relations.clone();
    let point_before = point_of(&source, point_id);
    let line_before = line_of(&source, line_id);
    let undo_before = undo_depth(&source);

    let error = pierce_error(&mut source, &[point_id, line_id]);
    let text = format!("{error:?}");
    assert!(
        text.contains("constraint.conflict"),
        "a pinned off-line point cannot also pierce the line: {text}"
    );
    assert_eq!(source.session.constraint_relations, relations_before);
    assert_eq!(point_of(&source, point_id), point_before);
    assert_eq!(line_of(&source, line_id), line_before);
    assert_eq!(undo_depth(&source), undo_before);
}

#[test]
pub(crate) fn delconstraint_drops_pierce_and_frees_the_point() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let point_id = point(&mut source, [5.0, 3.0]);
    select(&mut source, &[point_id, line_id]);
    constrain(&mut source, SketchConstraint::Pierce);
    assert_eq!(source.session.constraint_relations.len(), 1);
    let line_before = line_of(&source, line_id);
    let point_before = point_of(&source, point_id);
    let undo_before = undo_depth(&source);

    select(&mut source, &[point_id]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DelConstraint),
        CommandPayload::None,
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(line_of(&source, line_id), line_before);
    assert_eq!(point_of(&source, point_id), point_before);
    assert_eq!(undo_depth(&source), undo_before);
    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(
        snapshot
            .tables
            .get(cad_db::TableKind::Constraints)
            .is_none(),
        "a deleted pierce leaves no constraint table behind"
    );

    // With the relation gone a Y drive moves the point off the line again.
    select(&mut source, &[point_id]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::CoordinateYPoint, 7.0),
    );
    close(point_of(&source, point_id)[1], 7.0);
}
