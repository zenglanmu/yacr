#![allow(unused_imports, unused_macros)]
use super::*;

fn circle(controller: &mut HostController, center: [f64; 2], rim: [f64; 2]) -> EntityId {
    let at = |value: [f64; 2]| Point3 {
        x: value[0],
        y: value[1],
        z: 0.0,
    };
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
    let at = |value: [f64; 2]| Point3 {
        x: value[0],
        y: value[1],
        z: 0.0,
    };
    let outcome = execute(
        controller,
        CommandId::CreateArc,
        CommandPayload::Points(vec![at(first), at(second), at(third)]),
    );
    EntityId(outcome.objects[0].0)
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
/// Signed distance of a center from the infinite line start -> end, positive
/// on the left of the segment.
fn signed_distance(line: ([f64; 2], [f64; 2]), center: [f64; 2]) -> f64 {
    let (start, end) = line;
    let ux = end[0] - start[0];
    let uy = end[1] - start[1];
    (ux * (center[1] - start[1]) - uy * (center[0] - start[0])) / ux.hypot(uy)
}

fn undo_depth(controller: &HostController) -> usize {
    controller
        .application
        .history
        .get(&controller.document_id)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn tangent_error(controller: &mut HostController, ids: &[EntityId]) -> cad_domain::CadError {
    select(controller, ids);
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Extended(ExtendedCommandId::GeomConstraint),
                document,
                viewport,
                payload: CommandPayload::SketchConstraint(SketchConstraint::Tangent),
            },
        )
        .expect_err("the tangent selection or solve is refused")
}

#[test]
pub(crate) fn tangent_line_and_circle_solves_line_first_and_persists() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let circle_id = circle(&mut source, [5.0, 5.0], [7.0, 5.0]);
    let before_undo = undo_depth(&source);

    // Select the circle first: the stored row is still normalized line-first.
    select(&mut source, &[circle_id, line_id]);
    constrain(&mut source, SketchConstraint::Tangent);

    assert_eq!(source.session.constraint_relations.len(), 1);
    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Tangent);
    assert_eq!(relation.entities, vec![line_id, circle_id]);
    assert_eq!(
        relation.value,
        Some(1.0),
        "the circle above the line stores the +side"
    );

    let (center, radius) = radial_of(&source, circle_id);
    let distance = signed_distance(line_of(&source, line_id), center);
    assert!(
        (distance - radius).abs() < 1e-6,
        "signed distance {distance} must equal radius {radius}"
    );
    assert!(distance > 0.0, "the center stays on its side: {distance}");
    assert_eq!(
        undo_depth(&source),
        before_undo + 1,
        "one transaction / one undo step"
    );

    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["kind"], "tangent");
    assert_eq!(rows[0]["entities"].as_array().map(Vec::len), Some(2));
    assert_eq!(
        rows[0]["value"], 1.0,
        "the tangent row persists the stored side"
    );

    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("tangent".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    assert_eq!(
        reopened.session.constraint_relations[0].kind,
        SketchConstraint::Tangent
    );
    let (center, radius) = radial_of(&reopened, circle_id);
    let distance = signed_distance(line_of(&reopened, line_id), center);
    assert!(
        (distance - radius).abs() < 1e-6,
        "the loaded graph re-solves the tangency: {distance} vs {radius}"
    );

    // Undo restores the geometry (the relation list is not part of the
    // drawing undo record, so it stays session-only).
    execute(&mut source, CommandId::Undo, CommandPayload::None);
    let (start, end) = line_of(&source, line_id);
    let (center, radius) = radial_of(&source, circle_id);
    assert!(
        (start[0]).abs() < 1e-9 && (start[1]).abs() < 1e-9,
        "{start:?}"
    );
    assert!(
        (end[0] - 10.0).abs() < 1e-9 && (end[1]).abs() < 1e-9,
        "{end:?}"
    );
    assert!(
        (center[0] - 5.0).abs() < 1e-9 && (center[1] - 5.0).abs() < 1e-9,
        "{center:?}"
    );
    assert!((radius - 2.0).abs() < 1e-9, "{radius}");
}

#[test]
pub(crate) fn tangent_keeps_the_minus_side_for_a_below_line_circle() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let circle_id = circle(&mut source, [5.0, -4.0], [6.0, -4.0]);
    select(&mut source, &[line_id, circle_id]);
    constrain(&mut source, SketchConstraint::Tangent);

    let (center, radius) = radial_of(&source, circle_id);
    let distance = signed_distance(line_of(&source, line_id), center);
    assert!(
        distance < 0.0,
        "a circle below the line keeps the minus side: {distance}"
    );
    assert!(
        (distance + radius).abs() < 1e-6,
        "signed distance {distance} must equal -radius {radius}"
    );
    assert_eq!(
        source.session.constraint_relations[0].value,
        Some(-1.0),
        "the circle below the line stores the -side"
    );
}

#[test]
pub(crate) fn tangent_accepts_an_arc_and_preserves_its_span() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    // Three points on the circle centered at (5,5) with radius 2.
    let arc_id = arc(&mut source, [3.0, 5.0], [5.0, 7.0], [7.0, 5.0]);
    let before_span = arc_span(&source, arc_id);
    select(&mut source, &[arc_id, line_id]);
    constrain(&mut source, SketchConstraint::Tangent);

    assert_eq!(source.session.constraint_relations.len(), 1);
    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Tangent);
    assert_eq!(relation.entities, vec![line_id, arc_id]);
    assert_eq!(
        relation.value,
        Some(1.0),
        "the arc center above the line stores the +side"
    );

    let (center, radius) = radial_of(&source, arc_id);
    let distance = signed_distance(line_of(&source, line_id), center);
    assert!(
        (distance - radius).abs() < 1e-6,
        "the arc center is driven to radius distance: {distance} vs {radius}"
    );
    assert_eq!(
        arc_span(&source, arc_id),
        before_span,
        "the arc start/sweep are untouched by the solve"
    );
}

#[test]
pub(crate) fn tangent_refuses_selections_that_are_not_one_line_and_one_arc() {
    let mut source = controller();
    let first_line = line(&mut source, [0.0, 0.0], [2.0, 0.0]);
    let second_line = line(&mut source, [0.0, 3.0], [2.0, 3.0]);
    let first_circle = circle(&mut source, [5.0, 5.0], [7.0, 5.0]);
    let second_circle = circle(&mut source, [5.0, -4.0], [6.0, -4.0]);
    let a_point = point(&mut source, [1.0, 1.0]);
    let before_undo = undo_depth(&source);

    for (ids, expected) in [
        (vec![], "constraint.selection_required"),
        (vec![first_line], "constraint.tangent_entities"),
        (vec![first_line, second_line], "constraint.tangent_entities"),
        (
            vec![first_circle, second_circle],
            "constraint.tangent_entities",
        ),
        (vec![first_line, a_point], "constraint.tangent_entities"),
        (
            vec![first_line, first_circle, second_circle],
            "constraint.tangent_entities",
        ),
        (vec![a_point], "constraint.tangent_entities"),
    ] {
        let error = tangent_error(&mut source, &ids);
        let text = format!("{error:?}");
        assert!(text.contains(expected), "{expected}: {text}");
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
}

#[test]
pub(crate) fn tangent_conflict_leaves_geometry_and_relations_untouched() {
    let mut source = controller();
    let first_line = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let second_line = line(&mut source, [0.0, 3.0], [10.0, 3.0]);
    let circle_id = circle(&mut source, [5.0, 10.0], [7.0, 10.0]);

    // Pin both line heights and the circle radius so the two tangent relations
    // have no common center height: line1 wants y = 2, line2 wants y = 1.
    for (id, kind, value) in [
        (first_line, SketchDimensionKind::CoordinateY, 0.0),
        (first_line, SketchDimensionKind::CoordinateYEnd, 0.0),
        (second_line, SketchDimensionKind::CoordinateY, 3.0),
        (second_line, SketchDimensionKind::CoordinateYEnd, 3.0),
        (circle_id, SketchDimensionKind::Radius, 2.0),
    ] {
        select(&mut source, &[id]);
        execute(
            &mut source,
            CommandId::Extended(ExtendedCommandId::DimConstraint),
            CommandPayload::SketchDimension(kind, value),
        );
    }
    select(&mut source, &[first_line, circle_id]);
    constrain(&mut source, SketchConstraint::Tangent);

    let relations_before = source.session.constraint_relations.clone();
    let circle_before = radial_of(&source, circle_id);
    let line_before = line_of(&source, first_line);
    let undo_before = undo_depth(&source);

    let error = tangent_error(&mut source, &[second_line, circle_id]);
    let text = format!("{error:?}");
    assert!(
        text.contains("constraint.conflict"),
        "a pinned contradictory tangent pair is a conflict: {text}"
    );
    assert_eq!(
        source.session.constraint_relations, relations_before,
        "the conflicting relation is not kept"
    );
    assert_eq!(
        radial_of(&source, circle_id),
        circle_before,
        "the geometry is unchanged"
    );
    assert_eq!(
        line_of(&source, first_line),
        line_before,
        "the geometry is unchanged"
    );
    assert_eq!(
        undo_depth(&source),
        undo_before,
        "no transaction is written"
    );
}

#[test]
pub(crate) fn repeating_the_same_tangent_keeps_one_relation() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let circle_id = circle(&mut source, [5.0, 5.0], [7.0, 5.0]);
    for ids in [[line_id, circle_id], [circle_id, line_id]] {
        select(&mut source, &ids);
        constrain(&mut source, SketchConstraint::Tangent);
    }
    assert_eq!(
        source.session.constraint_relations.len(),
        1,
        "the same unordered pair is one relation"
    );
    assert_eq!(
        source.session.constraint_relations[0].entities,
        vec![line_id, circle_id]
    );
    assert_eq!(
        source.session.constraint_relations[0].value,
        Some(1.0),
        "repeating the same pair keeps one relation with its side"
    );
}

#[test]
pub(crate) fn delconstraint_drops_a_tangent_relation_without_moving_geometry() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let circle_id = circle(&mut source, [5.0, 5.0], [7.0, 5.0]);
    select(&mut source, &[line_id, circle_id]);
    constrain(&mut source, SketchConstraint::Tangent);
    let line_before = line_of(&source, line_id);
    let circle_before = radial_of(&source, circle_id);
    let undo_before = undo_depth(&source);

    select(&mut source, &[line_id]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DelConstraint),
        CommandPayload::None,
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(line_of(&source, line_id), line_before);
    assert_eq!(radial_of(&source, circle_id), circle_before);
    assert_eq!(
        undo_depth(&source),
        undo_before,
        "DELCONSTRAINT is session state only"
    );
    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(
        snapshot
            .tables
            .get(cad_db::TableKind::Constraints)
            .is_none(),
        "a deleted tangent leaves no table behind"
    );
}

#[test]
pub(crate) fn tangent_is_refused_in_viewer_mode_without_writing() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let circle_id = circle(&mut source, [5.0, 5.0], [7.0, 5.0]);
    let line_before = line_of(&source, line_id);
    let circle_before = radial_of(&source, circle_id);
    source
        .session
        .switch_mode(cad_app::AppMode::Viewer)
        .expect("viewer");
    let error = tangent_error(&mut source, &[line_id, circle_id]);
    assert!(
        matches!(error, cad_domain::CadError::PermissionDenied),
        "{error:?}"
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(line_of(&source, line_id), line_before);
    assert_eq!(radial_of(&source, circle_id), circle_before);
}
