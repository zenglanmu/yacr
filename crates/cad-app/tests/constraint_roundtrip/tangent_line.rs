
fn at(value: [f64; 2]) -> Point3 {
    Point3 {
        x: value[0],
        y: value[1],
        z: 0.0,
    }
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

/// Author an ELLIPSE in a vertical plane (`normal = +X`), which TANGENT refuses.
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

fn line_of(controller: &HostController, id: EntityId) -> ([f64; 2], [f64; 2]) {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(id).expect("line");
    match &entity.geometry {
        cad_domain::SemanticGeometry::Line { start, end } => ([start.x, start.y], [end.x, end.y]),
        other => panic!("not a LINE: {other:?}"),
    }
}

fn ellipse_geometry(controller: &HostController, id: EntityId) -> cad_domain::SemanticGeometry {
    let drawing = controller.drawing().expect("drawing");
    drawing.entity(id).expect("ellipse").geometry.clone()
}

/// `(center, major_axis, ratio)` of one ELLIPSE.
fn ellipse_frame(controller: &HostController, id: EntityId) -> ([f64; 2], [f64; 2], f64) {
    match ellipse_geometry(controller, id) {
        cad_domain::SemanticGeometry::Ellipse {
            center,
            major_axis,
            ratio,
            ..
        } => ([center.x, center.y], [major_axis.x, major_axis.y], ratio),
        other => panic!("not an ELLIPSE: {other:?}"),
    }
}

/// Signed distance of the ellipse center from the line and the ellipse
/// support half-width along the line normal, recomputed from the current
/// geometry. The tangency is `signed = side * half_width`.
fn signed_and_half_width(
    controller: &HostController,
    line_id: EntityId,
    ellipse_id: EntityId,
    side: f64,
) -> (f64, f64) {
    let (start, end) = line_of(controller, line_id);
    let (center, major, ratio) = ellipse_frame(controller, ellipse_id);
    let ux = end[0] - start[0];
    let uy = end[1] - start[1];
    let length = ux.hypot(uy);
    let u = [ux / length, uy / length];
    let n = [-u[1], u[0]];
    let signed = n[0] * (center[0] - start[0]) + n[1] * (center[1] - start[1]);
    let a = major[0].hypot(major[1]);
    let b = a * ratio;
    let e1 = [major[0] / a, major[1] / a];
    let e2 = [-e1[1], e1[0]];
    let along_major = n[0] * e1[0] + n[1] * e1[1];
    let along_minor = n[0] * e2[0] + n[1] * e2[1];
    let half_width = (a * along_major).hypot(b * along_minor);
    assert_eq!(side, side.signum(), "side must be +1 or -1: {side}");
    (signed, half_width)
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

fn tangent_once(controller: &mut HostController) -> cad_domain::CadResult<cad_app::CommandOutcome> {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller.application.execute(
        &mut controller.session,
        Command {
            schema_version: 1,
            id: CommandId::Extended(ExtendedCommandId::GeomConstraint),
            document,
            viewport,
            payload: CommandPayload::SketchConstraint(SketchConstraint::Tangent),
        },
    )
}

fn tangent_error(controller: &mut HostController, ids: &[EntityId]) -> cad_domain::CadError {
    select(controller, ids);
    tangent_once(controller).expect_err("the tangent selection or solve is refused")
}

fn constraint_rows(snapshot: &cad_db::DocumentSnapshot) -> Vec<serde_json::Value> {
    snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint rows")
        .to_vec()
}

#[test]
pub(crate) fn tangent_line_and_ellipse_solves_line_first_and_persists() {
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
    let before_undo = undo_depth(&source);

    // Curve first: the stored row is still normalized line-first.
    select(&mut source, &[ellipse_id, line_id]);
    let outcome = tangent_once(&mut source).expect("TANGENT applies");
    assert!(
        outcome.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "constraint.applied"
                && diagnostic.message.contains("1 line(s)")
                && diagnostic.message.contains("0 radial(s)")
        }),
        "the LINE is part of the solved model and written back: {:?}",
        outcome.diagnostics
    );
    assert_eq!(
        undo_depth(&source),
        before_undo + 1,
        "one transaction / one undo step"
    );
    assert_eq!(source.session.constraint_relations.len(), 1);
    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Tangent);
    assert_eq!(relation.kind.token(), "TANGENT");
    assert_eq!(relation.entities, vec![line_id, ellipse_id]);
    assert_eq!(
        relation.value,
        Some(1.0),
        "the ellipse center above the line stores the +side"
    );
    assert!(relation.fixed.is_empty());
    let (signed, half_width) = signed_and_half_width(&source, line_id, ellipse_id, 1.0);
    close(signed, half_width);
    assert!(
        signed > 0.0,
        "the ellipse center stays on the +side: {signed}"
    );
    assert_ne!(
        line_of(&source, line_id),
        line_before,
        "the line endpoints were written back to the tangency"
    );
    assert_eq!(
        ellipse_geometry(&source, ellipse_id),
        ellipse_before,
        "the ELLIPSE is a solver constant and is never rewritten"
    );

    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(snapshot.has_tangent_ellipse_constraint());
    let rows = constraint_rows(&snapshot);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["kind"], "tangent");
    assert_eq!(
        rows[0]["entities"],
        serde_json::json!([line_id.0, ellipse_id.0])
    );
    assert_eq!(rows[0]["value"], 1.0);
    assert!(rows[0].get("fixed").is_none());

    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("tangent-ellipse".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    let loaded = &reopened.session.constraint_relations[0];
    assert_eq!(loaded.kind, SketchConstraint::Tangent);
    assert_eq!(loaded.entities, vec![line_id, ellipse_id]);
    assert_eq!(loaded.value, Some(1.0), "the stored +side is restored");
    let (signed, half_width) = signed_and_half_width(&reopened, line_id, ellipse_id, 1.0);
    close(signed, half_width);
    assert!(signed > 0.0, "{signed}");
    assert_eq!(ellipse_geometry(&reopened, ellipse_id), ellipse_before);

    // Undo restores the pre-constraint line endpoints; the ellipse is untouched.
    execute(&mut source, CommandId::Undo, CommandPayload::None);
    assert_eq!(line_of(&source, line_id), line_before);
    assert_eq!(ellipse_geometry(&source, ellipse_id), ellipse_before);
}

#[test]
pub(crate) fn tangent_ellipse_side_minus_drives_the_other_side_and_persists() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 12.0], [10.0, 12.0]);
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 6.0],
        [10.0, 0.0],
        0.5,
        0.0,
        std::f64::consts::TAU,
    );
    let ellipse_before = ellipse_geometry(&source, ellipse_id);
    // The center is below the line, so the current geometry stores the -side.
    select(&mut source, &[line_id, ellipse_id]);
    constrain(&mut source, SketchConstraint::Tangent);

    assert_eq!(source.session.constraint_relations.len(), 1);
    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.entities, vec![line_id, ellipse_id]);
    assert_eq!(relation.value, Some(-1.0), "the -side is stored");
    let (signed, half_width) = signed_and_half_width(&source, line_id, ellipse_id, -1.0);
    close(signed, -half_width);
    assert!(signed < 0.0, "the ellipse center stays below: {signed}");
    assert_eq!(ellipse_geometry(&source, ellipse_id), ellipse_before);

    let snapshot = source.snapshot_document().expect("snapshot");
    assert_eq!(constraint_rows(&snapshot)[0]["value"], -1.0);
    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("tangent-ellipse-side".into()),
        )
        .expect("install");
    assert_eq!(
        reopened.session.constraint_relations[0].value,
        Some(-1.0),
        "the -side is restored from the row"
    );
    let (signed, half_width) = signed_and_half_width(&reopened, line_id, ellipse_id, -1.0);
    close(signed, -half_width);
    assert!(signed < 0.0, "{signed}");
}

#[test]
pub(crate) fn tangent_ellipse_legacy_row_without_a_side_keeps_the_current_side() {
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

    // Strip the side key to build the legacy row shape.
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut rows = constraint_rows(&snapshot);
    rows[0].as_object_mut().expect("row").remove("value");
    let mut legacy = snapshot.clone();
    legacy.tables.set(cad_db::TableKind::Constraints, rows);
    assert!(legacy.has_tangent_ellipse_constraint());

    let mut reopened = controller();
    reopened
        .install_snapshot(&legacy, PersistenceState::untitled(), Some("legacy".into()))
        .expect("a legacy tangent row without a side still opens");
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    assert_eq!(
        reopened.session.constraint_relations[0].value, None,
        "a missing value stays None"
    );
    let (signed, half_width) = signed_and_half_width(&reopened, line_id, ellipse_id, 1.0);
    close(signed, half_width);
    assert!(signed > 0.0, "the current +side is kept: {signed}");

    // A no-op solve over the loaded graph derives the side from the current
    // geometry again and keeps the ellipse center above the line.
    select(&mut reopened, &[line_id]);
    constrain(&mut reopened, SketchConstraint::Horizontal);
    let (signed, half_width) = signed_and_half_width(&reopened, line_id, ellipse_id, 1.0);
    close(signed, half_width);
    assert!(signed > 0.0, "{signed}");
    let tangent = reopened
        .session
        .constraint_relations
        .iter()
        .find(|relation| relation.kind == SketchConstraint::Tangent)
        .expect("tangent relation");
    assert_eq!(tangent.value, None);
}

#[test]
pub(crate) fn tangent_ellipse_partial_and_rotated_use_the_supporting_ellipse() {
    let mut source = controller();
    // A half ellipse (sweep = pi) on the upper side; the support ellipse still
    // includes the lower half, exactly like an ARC's supporting circle.
    let partial_id = create_ellipse(
        &mut source,
        [0.0, 0.0],
        [10.0, 0.0],
        0.5,
        0.0,
        std::f64::consts::PI,
    );
    let partial_before = ellipse_geometry(&source, partial_id);
    let line_id = line(&mut source, [0.0, -8.0], [10.0, -8.0]);
    select(&mut source, &[line_id, partial_id]);
    constrain(&mut source, SketchConstraint::Tangent);
    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.entities, vec![line_id, partial_id]);
    assert_eq!(relation.value, Some(1.0), "the center is above the line");
    let (signed, half_width) = signed_and_half_width(&source, line_id, partial_id, 1.0);
    close(signed, half_width);
    let (start, end) = line_of(&source, line_id);
    assert!(
        start[1] < 0.0 && end[1] < 0.0,
        "the tangent line lands below the support ellipse's upper half, outside \
         the ARC-like sweep: {start:?} {end:?}"
    );
    assert_eq!(
        ellipse_geometry(&source, partial_id),
        partial_before,
        "the ellipse sweep is not clamped and the ellipse is not rewritten"
    );

    // A rotated ellipse (major axis at 45 degrees) keeps its frame and the
    // solved tangency satisfies signed = side * h with the recomputed support
    // half-width.
    let mut rotated = controller();
    let e1 = [
        std::f64::consts::FRAC_1_SQRT_2,
        std::f64::consts::FRAC_1_SQRT_2,
    ];
    let a = 10.0;
    let rotated_id = create_ellipse(
        &mut rotated,
        [0.0, 6.0],
        [a * e1[0], a * e1[1]],
        0.5,
        0.0,
        std::f64::consts::TAU,
    );
    let rotated_before = ellipse_geometry(&rotated, rotated_id);
    let rotated_line = line(&mut rotated, [0.0, 0.0], [10.0, 0.0]);
    select(&mut rotated, &[rotated_line, rotated_id]);
    constrain(&mut rotated, SketchConstraint::Tangent);
    let relation = &rotated.session.constraint_relations[0];
    assert_eq!(relation.entities, vec![rotated_line, rotated_id]);
    assert_eq!(relation.value, Some(1.0));
    let (signed, half_width) = signed_and_half_width(&rotated, rotated_line, rotated_id, 1.0);
    close(signed, half_width);
    assert!(
        half_width > 5.0 && half_width <= 10.0,
        "the support half-width stays within the semi-axes: {half_width}"
    );
    assert_eq!(ellipse_geometry(&rotated, rotated_id), rotated_before);
}
