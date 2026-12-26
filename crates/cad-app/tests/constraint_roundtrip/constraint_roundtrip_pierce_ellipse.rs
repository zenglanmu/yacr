#![allow(unused_imports, unused_macros)]
use super::*;

fn at(value: [f64; 2]) -> Point3 {
    Point3 {
        x: value[0],
        y: value[1],
        z: 0.0,
    }
}

fn create_point(controller: &mut HostController, position: [f64; 2]) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreatePoint,
        CommandPayload::Points(vec![at(position)]),
    );
    EntityId(outcome.objects[0].0)
}

/// Author a full or partial ELLIPSE through the programmatic geometry payload.
fn create_ellipse(
    controller: &mut HostController,
    center: [f64; 2],
    major_axis: [f64; 2],
    ratio: f64,
    start: f64,
    sweep: f64,
) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreateEllipse,
        CommandPayload::Geometry(Box::new(cad_domain::SemanticGeometry::Ellipse {
            center: at(center),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            major_axis: Point3 {
                x: major_axis[0],
                y: major_axis[1],
                z: 0.0,
            },
            ratio,
            start,
            sweep,
        })),
    );
    EntityId(outcome.objects[0].0)
}

/// Author an ELLIPSE in a vertical plane (`normal = +X`), which PIERCE refuses.
fn create_vertical_ellipse(controller: &mut HostController) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreateEllipse,
        CommandPayload::Geometry(Box::new(cad_domain::SemanticGeometry::Ellipse {
            center: at([0.0, 0.0]),
            normal: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            major_axis: Point3 {
                x: 0.0,
                y: 5.0,
                z: 0.0,
            },
            ratio: 0.5,
            start: 0.0,
            sweep: std::f64::consts::TAU,
        })),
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

/// `(center, major_axis, ratio, start, sweep)` of one ELLIPSE.
fn ellipse_frame(controller: &HostController, id: EntityId) -> ([f64; 2], [f64; 2], f64, f64, f64) {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(id).expect("ellipse");
    match &entity.geometry {
        cad_domain::SemanticGeometry::Ellipse {
            center,
            major_axis,
            ratio,
            start,
            sweep,
            ..
        } => (
            [center.x, center.y],
            [major_axis.x, major_axis.y],
            *ratio,
            *start,
            *sweep,
        ),
        other => panic!("not an ELLIPSE: {other:?}"),
    }
}

/// `(dot(d, e1) / a)^2 + (dot(d, e2) / b)^2 - 1`, zero on the support ellipse.
fn ellipse_residual(controller: &HostController, point_id: EntityId, ellipse_id: EntityId) -> f64 {
    let at = point_of(controller, point_id);
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(ellipse_id).expect("ellipse");
    let cad_domain::SemanticGeometry::Ellipse {
        center,
        major_axis,
        ratio,
        ..
    } = &entity.geometry
    else {
        panic!("not an ELLIPSE");
    };
    let a = major_axis.x.hypot(major_axis.y).hypot(major_axis.z);
    let b = a * ratio;
    let e1 = [major_axis.x / a, major_axis.y / a];
    let e2 = [-e1[1], e1[0]];
    let d = [at[0] - center.x, at[1] - center.y];
    let u = (d[0] * e1[0] + d[1] * e1[1]) / a;
    let v = (d[0] * e2[0] + d[1] * e2[1]) / b;
    u * u + v * v - 1.0
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-5,
        "{actual} != {expected} (within 1e-5)"
    );
}

fn close_frame(
    actual: ([f64; 2], [f64; 2], f64, f64, f64),
    expected: ([f64; 2], [f64; 2], f64, f64, f64),
) {
    let values = [
        actual.0[0],
        actual.0[1],
        actual.1[0],
        actual.1[1],
        actual.2,
        actual.3,
        actual.4,
    ];
    let wanted = [
        expected.0[0],
        expected.0[1],
        expected.1[0],
        expected.1[1],
        expected.2,
        expected.3,
        expected.4,
    ];
    for (value, target) in values.into_iter().zip(wanted) {
        assert!(
            (value - target).abs() < 1e-9,
            "{value} != {target} (within 1e-9)"
        );
    }
}

fn undo_depth(controller: &HostController) -> usize {
    controller
        .application
        .history
        .get(&controller.document_id)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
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
pub(crate) fn pierce_point_onto_ellipse_solves_writes_back_and_persists() {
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
    let frame_before = ellipse_frame(&source, ellipse_id);
    // Curve first: the stored row is still normalized point-first.
    select(&mut source, &[ellipse_id, point_id]);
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
    assert_eq!(relation.entities, vec![point_id, ellipse_id]);
    assert_eq!(relation.value, None);
    assert!(relation.fixed.is_empty());
    let solved = point_of(&source, point_id);
    close(solved[0], 10.0);
    close(solved[1], 0.0);
    assert!(ellipse_residual(&source, point_id, ellipse_id).abs() < 1e-6);
    assert_eq!(
        ellipse_frame(&source, ellipse_id),
        frame_before,
        "the ELLIPSE is a solver constant and is never rewritten"
    );
    assert_eq!(
        undo_depth(&source),
        before_undo + 1,
        "one transaction / one undo step"
    );

    // Repeating the same pair (in the other selection order) is idempotent.
    select(&mut source, &[point_id, ellipse_id]);
    let _ = pierce_once(&mut source).expect("repeating PIERCE succeeds");
    assert_eq!(source.session.constraint_relations.len(), 1);

    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(snapshot.has_pierce_ellipse_constraint());
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["kind"], "pierce");
    assert_eq!(
        rows[0]["entities"],
        serde_json::json!([point_id.0, ellipse_id.0])
    );
    assert!(rows[0].get("value").is_none());
    assert!(rows[0].get("fixed").is_none());

    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("pierce-ellipse".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    let loaded = &reopened.session.constraint_relations[0];
    assert_eq!(loaded.kind, SketchConstraint::Pierce);
    assert_eq!(loaded.entities, vec![point_id, ellipse_id]);
    let at = point_of(&reopened, point_id);
    close(at[0], 10.0);
    close(at[1], 0.0);
    assert!(ellipse_residual(&reopened, point_id, ellipse_id).abs() < 1e-6);
    close_frame(ellipse_frame(&reopened, ellipse_id), frame_before);

    // Undo restores the geometry (the idempotent repeat is its own
    // transaction, so two undos return to the geometry from before PIERCE).
    execute(&mut source, CommandId::Undo, CommandPayload::None);
    execute(&mut source, CommandId::Undo, CommandPayload::None);
    let restored = point_of(&source, point_id);
    close(restored[0], 14.0);
    close(restored[1], 0.0);
    assert_eq!(ellipse_frame(&source, ellipse_id), frame_before);
}

#[test]
pub(crate) fn pierce_point_onto_partial_ellipse_uses_the_ellipse_segment() {
    let mut source = controller();
    // A half ellipse (sweep = pi) on the upper side. PIERCE uses the ellipse
    // arc segment (minor 97), so the lower half is NOT part of the curve any
    // more: the endpoints are (10, 0) and (-10, 0), and the point (0, -8) is
    // equidistant from them (sqrt(164)) and farther from every interior arc
    // point ((0, 5) is 13 away), so it clamps to the nearer endpoint. The old
    // supporting-ellipse semantics would have landed it at (0, -5) on the
    // lower half.
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 0.0],
        [10.0, 0.0],
        0.5,
        0.0,
        std::f64::consts::PI,
    );
    let frame_before = ellipse_frame(&source, ellipse_id);
    let point_id = create_point(&mut source, [0.0, -8.0]);
    select(&mut source, &[point_id, ellipse_id]);
    constrain(&mut source, SketchConstraint::Pierce);

    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Pierce);
    assert_eq!(relation.entities, vec![point_id, ellipse_id]);
    let at = point_of(&source, point_id);
    close(at[0], 10.0);
    close(at[1], 0.0);
    assert!(ellipse_residual(&source, point_id, ellipse_id).abs() < 1e-6);
    assert_eq!(
        ellipse_frame(&source, ellipse_id),
        frame_before,
        "the ellipse sweep is clamped to the arc segment and the ellipse is not rewritten"
    );
}

#[test]
pub(crate) fn pierce_point_onto_rotated_ellipse_keeps_the_axis_direction() {
    let mut source = controller();
    let a = 8.0;
    let e1 = [
        std::f64::consts::FRAC_1_SQRT_2,
        std::f64::consts::FRAC_1_SQRT_2,
    ];
    let major = [a * e1[0], a * e1[1]];
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 0.0],
        major,
        0.5,
        0.0,
        std::f64::consts::TAU,
    );
    let frame_before = ellipse_frame(&source, ellipse_id);
    let point_id = create_point(&mut source, [12.0 * e1[0], 12.0 * e1[1]]);
    select(&mut source, &[point_id, ellipse_id]);
    constrain(&mut source, SketchConstraint::Pierce);

    let at = point_of(&source, point_id);
    let residual = ellipse_residual(&source, point_id, ellipse_id);
    assert!(
        residual.abs() < 1e-6,
        "rotated residual {residual} at {at:?}"
    );
    // Starting on the major axis and moving along its gradient keeps the
    // minor coordinate zero: the point lands on the major vertex.
    close(at[0], major[0]);
    close(at[1], major[1]);
    assert_eq!(ellipse_frame(&source, ellipse_id), frame_before);
}

#[test]
pub(crate) fn pierce_ellipse_refuses_wrong_selections_and_tilted_plane_by_name() {
    let mut source = controller();
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 0.0],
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
    let tilted_id = create_vertical_ellipse(&mut source);
    let point_id = create_point(&mut source, [14.0, 0.0]);
    let second_point = create_point(&mut source, [1.0, 1.0]);
    let frame_before = ellipse_frame(&source, ellipse_id);
    let tilted_frame_before = ellipse_frame(&source, tilted_id);
    let before_undo = undo_depth(&source);

    for (ids, detail) in [
        (vec![point_id, second_point], "POINT and one"),
        (vec![ellipse_id, second_ellipse], "POINT and one"),
        (vec![point_id, tilted_id], "XY-parallel"),
    ] {
        let error = pierce_error(&mut source, &ids);
        let text = format!("{error:?}");
        assert!(
            text.contains("constraint.pierce_entities"),
            "PIERCE pierce_entities: {text}"
        );
        assert!(text.contains(detail), "PIERCE detail {detail}: {text}");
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
    assert_eq!(ellipse_frame(&source, ellipse_id), frame_before);
    assert_eq!(ellipse_frame(&source, tilted_id), tilted_frame_before);
    assert_eq!(point_of(&source, point_id), [14.0, 0.0]);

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
pub(crate) fn fixed_off_ellipse_point_conflicts_with_pierce_without_writing() {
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
    select(&mut source, &[point_id]);
    constrain(&mut source, SketchConstraint::Fix);
    assert_eq!(source.session.constraint_relations.len(), 1);
    assert_eq!(
        source.session.constraint_relations[0].kind,
        SketchConstraint::Fix
    );
    let relations_before = source.session.constraint_relations.clone();
    let frame_before = ellipse_frame(&source, ellipse_id);
    let undo_before = undo_depth(&source);

    let error = pierce_error(&mut source, &[point_id, ellipse_id]);
    let text = format!("{error:?}");
    assert!(
        text.contains("constraint.conflict"),
        "a pinned off-ellipse point cannot also pierce the constant ellipse: {text}"
    );
    assert_eq!(source.session.constraint_relations, relations_before);
    assert_eq!(point_of(&source, point_id), [14.0, 0.0]);
    assert_eq!(ellipse_frame(&source, ellipse_id), frame_before);
    assert_eq!(undo_depth(&source), undo_before);
}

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
