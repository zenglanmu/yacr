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

fn fix(controller: &mut HostController, id: EntityId) {
    select(controller, &[id]);
    constrain(controller, SketchConstraint::Fix);
}

fn radius_dimension(controller: &mut HostController, id: EntityId, value: f64) {
    select(controller, &[id]);
    execute(
        controller,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Radius, value),
    );
}

fn constraint_rows(snapshot: &cad_db::DocumentSnapshot) -> Vec<serde_json::Value> {
    snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint rows")
        .to_vec()
}

#[test]
pub(crate) fn tangent_stores_the_current_side_in_the_relation_and_the_row() {
    let mut source = controller();
    let above_line = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let above_circle = circle(&mut source, [5.0, 5.0], [7.0, 5.0]);
    select(&mut source, &[above_circle, above_line]);
    constrain(&mut source, SketchConstraint::Tangent);

    let below_line = line(&mut source, [0.0, 20.0], [10.0, 20.0]);
    let below_circle = circle(&mut source, [5.0, 15.0], [7.0, 15.0]);
    select(&mut source, &[below_line, below_circle]);
    constrain(&mut source, SketchConstraint::Tangent);

    assert_eq!(source.session.constraint_relations.len(), 2);
    let above = &source.session.constraint_relations[0];
    assert_eq!(above.entities, vec![above_line, above_circle]);
    assert_eq!(
        above.value,
        Some(1.0),
        "a circle above the line stores the +side"
    );
    let below = &source.session.constraint_relations[1];
    assert_eq!(below.entities, vec![below_line, below_circle]);
    assert_eq!(
        below.value,
        Some(-1.0),
        "a circle below the line stores the -side"
    );

    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = constraint_rows(&snapshot);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["kind"], "tangent");
    assert_eq!(rows[0]["value"], 1.0);
    assert_eq!(rows[1]["kind"], "tangent");
    assert_eq!(rows[1]["value"], -1.0);
}

#[test]
pub(crate) fn tangent_side_survives_snapshot_install_and_keeps_the_side() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let circle_id = circle(&mut source, [5.0, 5.0], [7.0, 5.0]);
    select(&mut source, &[line_id, circle_id]);
    constrain(&mut source, SketchConstraint::Tangent);
    assert_eq!(source.session.constraint_relations[0].value, Some(1.0));

    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("tangent-side".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    let relation = &reopened.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Tangent);
    assert_eq!(relation.entities, vec![line_id, circle_id]);
    assert_eq!(
        relation.value,
        Some(1.0),
        "the stored +side is restored from the row"
    );
    let (center, radius) = radial_of(&reopened, circle_id);
    let distance = signed_distance(line_of(&reopened, line_id), center);
    assert!(
        (distance - radius).abs() < 1e-6,
        "the loaded graph still satisfies the tangency: {distance} vs {radius}"
    );
    assert!(distance > 0.0, "the +side placement is kept: {distance}");
}

#[test]
pub(crate) fn tangent_legacy_row_without_a_side_loads_and_keeps_the_current_side() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    // Center (5,-1), radius 1: already tangent on the -side of the line.
    let circle_id = circle(&mut source, [5.0, -1.0], [6.0, -1.0]);
    select(&mut source, &[line_id, circle_id]);
    constrain(&mut source, SketchConstraint::Tangent);
    assert_eq!(source.session.constraint_relations[0].value, Some(-1.0));

    // Strip the side key to build the legacy row shape.
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut rows = constraint_rows(&snapshot);
    rows[0].as_object_mut().expect("row").remove("value");
    let mut legacy = snapshot.clone();
    legacy.tables.set(cad_db::TableKind::Constraints, rows);

    let mut reopened = controller();
    reopened
        .install_snapshot(&legacy, PersistenceState::untitled(), Some("legacy".into()))
        .expect("a legacy row without a side still opens");
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    assert_eq!(
        reopened.session.constraint_relations[0].value, None,
        "a missing value stays None"
    );
    let (center, radius) = radial_of(&reopened, circle_id);
    let distance = signed_distance(line_of(&reopened, line_id), center);
    assert!(
        (distance + radius).abs() < 1e-6,
        "the legacy row keeps the current side: {distance} vs {radius}"
    );
    assert!(
        distance < 0.0,
        "the current -side placement is kept: {distance}"
    );

    // A no-op solve over the loaded graph derives the side from the current
    // geometry again (the pre-minor-90 behavior) and keeps the circle below.
    select(&mut reopened, &[line_id]);
    constrain(&mut reopened, SketchConstraint::Horizontal);
    let (center, radius) = radial_of(&reopened, circle_id);
    let distance = signed_distance(line_of(&reopened, line_id), center);
    assert!(
        (distance + radius).abs() < 1e-6,
        "the legacy relation still solves on the current side: {distance} vs {radius}"
    );
    assert!(distance < 0.0, "{distance}");
    assert_eq!(reopened.session.constraint_relations[1].value, None);
}

#[test]
pub(crate) fn stored_side_is_used_when_the_loaded_graph_is_solved_again() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let circle_id = circle(&mut source, [5.0, 5.0], [7.0, 5.0]);
    // Pin the radius to 2 so the stored side has to move the center rather
    // than flipping the radius variable's sign.
    radius_dimension(&mut source, circle_id, 2.0);
    select(&mut source, &[line_id, circle_id]);
    constrain(&mut source, SketchConstraint::Tangent);
    let tangent = source
        .session
        .constraint_relations
        .iter()
        .find(|relation| relation.kind == SketchConstraint::Tangent)
        .expect("tangent relation");
    assert_eq!(tangent.value, Some(1.0));

    // Flip the saved side to -1 without moving the saved geometry: the load
    // accepts a solvable graph, and the next solve must pull the circle to
    // the stored -side.
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut rows = constraint_rows(&snapshot);
    let tangent_row = rows
        .iter_mut()
        .find(|row| row["kind"] == "tangent")
        .expect("tangent row");
    tangent_row["value"] = serde_json::json!(-1.0);
    let mut flipped = snapshot.clone();
    flipped.tables.set(cad_db::TableKind::Constraints, rows);

    let mut reopened = controller();
    reopened
        .install_snapshot(
            &flipped,
            PersistenceState::untitled(),
            Some("flipped".into()),
        )
        .expect("the radius-pinned graph is solvable on the stored side");
    let loaded_tangent = reopened
        .session
        .constraint_relations
        .iter()
        .find(|relation| relation.kind == SketchConstraint::Tangent)
        .expect("tangent relation");
    assert_eq!(loaded_tangent.value, Some(-1.0));
    let (center, _) = radial_of(&reopened, circle_id);
    assert!(
        signed_distance(line_of(&reopened, line_id), center) > 0.0,
        "install validates without rewriting the saved geometry"
    );

    // Making the line horizontal re-solves the whole graph, including the
    // stored -side tangent: relation.value is the solver side.
    select(&mut reopened, &[line_id]);
    constrain(&mut reopened, SketchConstraint::Horizontal);
    let (center, radius) = radial_of(&reopened, circle_id);
    let distance = signed_distance(line_of(&reopened, line_id), center);
    assert!(
        (distance + radius).abs() < 1e-6,
        "the stored -side pulls the circle below the line: {distance} vs {radius}"
    );
    assert!(distance < 0.0, "{distance}");
    let resolved_tangent = reopened
        .session
        .constraint_relations
        .iter()
        .find(|relation| relation.kind == SketchConstraint::Tangent)
        .expect("tangent relation");
    assert_eq!(resolved_tangent.value, Some(-1.0));
}

#[test]
pub(crate) fn conflicting_stored_side_on_pinned_geometry_refuses_the_load() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    // Center (5,-1), radius 1: already tangent on the -side of the line.
    let circle_id = circle(&mut source, [5.0, -1.0], [6.0, -1.0]);
    fix(&mut source, line_id);
    fix(&mut source, circle_id);
    select(&mut source, &[line_id, circle_id]);
    constrain(&mut source, SketchConstraint::Tangent);
    assert_eq!(source.session.constraint_relations.len(), 3);
    let tangent = source
        .session
        .constraint_relations
        .iter()
        .find(|relation| relation.kind == SketchConstraint::Tangent)
        .expect("tangent relation");
    assert_eq!(
        tangent.value,
        Some(-1.0),
        "the pinned circle below the line stores the -side"
    );

    // Store the opposite side while both entities stay pinned: no geometry can
    // satisfy the graph.
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut rows = constraint_rows(&snapshot);
    let tangent_row = rows
        .iter_mut()
        .find(|row| row["kind"] == "tangent")
        .expect("tangent row");
    tangent_row["value"] = serde_json::json!(1.0);
    let mut conflicting = snapshot.clone();
    conflicting.tables.set(cad_db::TableKind::Constraints, rows);

    let mut reopened = controller();
    let undo_before = undo_depth(&reopened);
    let error = reopened
        .install_snapshot(
            &conflicting,
            PersistenceState::untitled(),
            Some("conflict".into()),
        )
        .expect_err("a stored side contradicting the pinned geometry is refused");
    let text = format!("{error:?}");
    assert!(
        text.contains("constraint.conflict_on_load"),
        "the load names the conflict: {text}"
    );
    assert!(
        reopened.session.constraint_relations.is_empty(),
        "the refused load installs no relation"
    );
    assert_eq!(
        undo_depth(&reopened),
        undo_before,
        "the refused load writes no transaction"
    );
}

#[test]
pub(crate) fn repeating_tangent_refreshes_the_stored_side_from_current_geometry() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let circle_id = circle(&mut source, [5.0, 5.0], [7.0, 5.0]);
    select(&mut source, &[line_id, circle_id]);
    constrain(&mut source, SketchConstraint::Tangent);
    assert_eq!(source.session.constraint_relations[0].value, Some(1.0));

    // Simulate a stale stored side: re-applying TANGENT recomputes the side
    // from the current geometry and replaces the value instead of adding a
    // second conflicting relation.
    source.session.constraint_relations[0].value = Some(-1.0);
    select(&mut source, &[circle_id, line_id]);
    constrain(&mut source, SketchConstraint::Tangent);

    assert_eq!(
        source.session.constraint_relations.len(),
        1,
        "one relation per unordered pair"
    );
    assert_eq!(
        source.session.constraint_relations[0].entities,
        vec![line_id, circle_id]
    );
    assert_eq!(
        source.session.constraint_relations[0].value,
        Some(1.0),
        "re-applying refreshes the side from the current geometry"
    );
    let (center, radius) = radial_of(&source, circle_id);
    let distance = signed_distance(line_of(&source, line_id), center);
    assert!(
        (distance - radius).abs() < 1e-6,
        "the refreshed +side keeps the circle above: {distance} vs {radius}"
    );
    assert!(distance > 0.0, "{distance}");
}
