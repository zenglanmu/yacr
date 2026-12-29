//! `DRAWMODELITEMS`: a full model ELLIPSE in a tilted (non-facing, non-edge-on)
//! view is dimensioned at the major axis of its projected ellipse while the
//! value text keeps the true model major diameter `Ø<2·|major_axis|>`. The
//! projected major axis comes from the singular values of the view-plane
//! projection matrix `A = [u_view, w_view]`. Facing ellipses keep the old
//! major-axis path verbatim; edge-on, degenerate and partial elliptical arcs
//! are still skipped. `DRAWSMARTDIM` reuses the same projection for a tilted
//! single model ELLIPSE (see `smart_dim_tilted_ellipse.rs`), while facing
//! ellipses and edge-on refusals keep the old behavior.

use super::*;
use crate::tests::inquiry::app_from_builder;

const TAU: f64 = std::f64::consts::TAU;

fn app_with_model(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn run_command(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
) -> CadResult<CommandOutcome> {
    run_command(app, session, id, CommandPayload::None)
}

fn drawview_rotated(
    app: &mut Application,
    session: &mut SessionState,
    direction: &str,
    rotate: Option<f64>,
) {
    run_command(
        app,
        session,
        CommandId::DrawView,
        CommandPayload::DrawingView(crate::DrawingViewInput {
            direction: direction.into(),
            scale: 1.0,
            rotate,
            hidden: false,
        }),
    )
    .unwrap_or_else(|error| panic!("DRAWVIEW {direction} rotate {rotate:?}: {error}"));
}

fn drawview(app: &mut Application, session: &mut SessionState, direction: &str) {
    drawview_rotated(app, session, direction, None);
}

fn view_copy(app: &Application, layer_name: &str) -> u128 {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let layer = drawing
        .layers()
        .find(|layer| layer.name == layer_name)
        .unwrap_or_else(|| panic!("missing layer {layer_name}"))
        .id;
    drawing
        .entities()
        .find(|entity| entity.layer == layer && entity.space == SpaceId::Model)
        .unwrap_or_else(|| panic!("missing {layer_name} copy"))
        .id
        .0
}

fn select(app: &Application, session: &mut SessionState, layer_name: &str) {
    let copy = view_copy(app, layer_name);
    session.selection.replace([SelectionRef {
        document: DocumentId(1),
        entity: EntityId(copy),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
}

fn active_layout(session: &SessionState) -> cad_domain::LayoutId {
    match session.active_space {
        SpaceId::Paper(layout) => layout,
        _ => panic!("the active space must be a paper sheet"),
    }
}

fn viewport_transform(
    app: &Application,
    session: &SessionState,
    index: usize,
) -> cad_representation::layout::ViewportTransform {
    let layout = active_layout(session);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let row = drawing.layout(layout).expect("layout");
    match cad_representation::layout::viewport_transform(&row.viewports[index]) {
        cad_representation::layout::ViewportState::Supported(transform) => *transform,
        cad_representation::layout::ViewportState::Unsupported(reason) => {
            panic!("viewport {index} must be supported: {}", reason.message)
        }
    }
}

fn rotation_record(
    app: &Application,
    session: &SessionState,
    layer_name: &str,
) -> Option<(f64, (f64, f64))> {
    let layout = active_layout(session);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let layer = drawing.layers().find(|layer| layer.name == layer_name)?.id;
    app.drawing_view_rotations
        .get(&(DocumentId(1), layout, layer))
        .copied()
}

/// Rotate a model point into a `DRAWVIEW` direction's paper frame and drop
/// the depth, matching the flattened projected copy on `VIEW_<direction>`.
fn view_frame_point(direction: &str, point: Point3) -> Point3 {
    let rotation = crate::app_drawing_view_rotation::projection_rotation(direction)
        .expect("known DRAWVIEW direction");
    let rotated = rotation.apply_point(point);
    Point3 {
        x: rotated.x,
        y: rotated.y,
        z: 0.0,
    }
}

/// Rotate a model direction into the view frame, keeping its depth component.
fn view_frame_vector(direction: &str, vector: Point3) -> Point3 {
    let rotation = crate::app_drawing_view_rotation::projection_rotation(direction)
        .expect("known DRAWVIEW direction");
    rotation.apply_vector(vector)
}

/// The `DRAWVIEW ... ROTATE` paper-plane rotation about the recorded bounds
/// centre, applied to a projected point (the same formula as the copy).
fn rotate_view_point(point: Point3, extra: Option<(f64, (f64, f64))>) -> Point3 {
    let Some((degrees, (center_x, center_y))) = extra else {
        return point;
    };
    let (sin, cos) = degrees.to_radians().sin_cos();
    let dx = point.x - center_x;
    let dy = point.y - center_y;
    Point3 {
        x: center_x + cos * dx - sin * dy,
        y: center_y + sin * dx + cos * dy,
        z: point.z,
    }
}

fn rotate_view_vector(vector: Point3, extra: Option<(f64, (f64, f64))>) -> Point3 {
    let Some((degrees, _)) = extra else {
        return vector;
    };
    let (sin, cos) = degrees.to_radians().sin_cos();
    Point3 {
        x: cos * vector.x - sin * vector.y,
        y: sin * vector.x + cos * vector.y,
        z: vector.z,
    }
}

fn written_entities(app: &Application, outcome: &CommandOutcome) -> Vec<DbEntity> {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    outcome
        .objects
        .iter()
        .map(|object| {
            drawing
                .entity(EntityId(object.0))
                .expect("written entity exists")
                .clone()
        })
        .collect()
}

fn written_texts(entities: &[DbEntity]) -> Vec<String> {
    let mut texts: Vec<String> = entities
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    texts.sort();
    texts
}

fn paper_texts(app: &Application) -> Vec<String> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| matches!(entity.space, SpaceId::Paper(_)))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6
}

fn line_matches(entity: &DbEntity, a: (f64, f64), b: (f64, f64)) -> bool {
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        return false;
    };
    let forward =
        close(start.x, a.0) && close(start.y, a.1) && close(end.x, b.0) && close(end.y, b.1);
    let reverse =
        close(start.x, b.0) && close(start.y, b.1) && close(end.x, a.0) && close(end.y, a.1);
    forward || reverse
}

fn assert_has_line(entities: &[DbEntity], a: (f64, f64), b: (f64, f64), context: &str) {
    assert!(
        entities.iter().any(|entity| line_matches(entity, a, b)),
        "{context}: expected line ({a:?})-({b:?})"
    );
}

fn assert_has_text(entities: &[DbEntity], expected: &str, at: (f64, f64), context: &str) {
    let found = entities.iter().any(|entity| match &entity.geometry {
        SemanticGeometry::Text { text, position, .. } => {
            text == expected && close(position.x, at.0) && close(position.y, at.1)
        }
        _ => false,
    });
    assert!(found, "{context}: expected text {expected:?} at {at:?}");
}

fn ellipse(
    id: u128,
    center: Point3,
    normal: Point3,
    major_axis: Point3,
    ratio: f64,
    start: f64,
    sweep: f64,
) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        },
        id as i64,
    )
}

/// The paper leader and text anchor of one tilted ellipse dimension, computed
/// independently through the documented SVD formula: `A = [u_view, w_view]`,
/// `C = A Aᵀ`, its larger eigenvalue/eigenvector give `σ1` and the paper
/// major direction; the leader runs from the projected positive major
/// endpoint to the 4 mm outward text anchor.
fn expected_tilted_ellipse_leader(
    direction: &str,
    transform: &cad_representation::layout::ViewportTransform,
    center: Point3,
    normal: Point3,
    major_axis: Point3,
    ratio: f64,
    extra: Option<(f64, (f64, f64))>,
) -> ((f64, f64), (f64, f64)) {
    let rotation = crate::app_drawing_view_rotation::projection_rotation(direction)
        .expect("known DRAWVIEW direction");
    let view_normal = rotate_view_vector(rotation.apply_vector(normal), extra);
    let normal_len = view_normal.x.hypot(view_normal.y).hypot(view_normal.z);
    let nz = (view_normal.z / normal_len).abs();
    assert!(
        nz > 1e-9 && nz < 1.0 - 1e-9,
        "the fixture ellipse must be tilted, not facing or edge-on"
    );
    let u = major_axis;
    let u_len = u.x.hypot(u.y).hypot(u.z);
    let cross = Point3 {
        x: normal.y * u.z - normal.z * u.y,
        y: normal.z * u.x - normal.x * u.z,
        z: normal.x * u.y - normal.y * u.x,
    };
    let cross_len = cross.x.hypot(cross.y).hypot(cross.z);
    assert!(
        cross_len > 1e-9,
        "the fixture ellipse normal is parallel to its major axis"
    );
    let w_scale = ratio * u_len / cross_len;
    let minor = Point3 {
        x: cross.x * w_scale,
        y: cross.y * w_scale,
        z: cross.z * w_scale,
    };
    let project_axis = |axis: Point3| {
        let rotated = rotation.apply_vector(axis);
        let flattened = Point3 {
            x: rotated.x,
            y: rotated.y,
            z: 0.0,
        };
        rotate_view_vector(flattened, extra)
    };
    let u_view = project_axis(u);
    let w_view = project_axis(minor);
    let (a11, a21, a12, a22) = (u_view.x, u_view.y, w_view.x, w_view.y);
    let c11 = a11 * a11 + a12 * a12;
    let c22 = a21 * a21 + a22 * a22;
    let c12 = a11 * a21 + a12 * a22;
    let discriminant = ((c11 - c22) * (c11 - c22) + 4.0 * c12 * c12).sqrt();
    let lambda1 = (c11 + c22 + discriminant) / 2.0;
    assert!(
        lambda1 > 1e-9,
        "the fixture projected major axis must be non-degenerate"
    );
    let (mut ex, mut ey) = if c12.abs() > 1e-12 {
        let candidate_a = (c12, lambda1 - c11);
        let candidate_b = (lambda1 - c22, c12);
        if candidate_a.0.hypot(candidate_a.1) >= candidate_b.0.hypot(candidate_b.1) {
            candidate_a
        } else {
            candidate_b
        }
    } else if c11 >= c22 {
        (1.0, 0.0)
    } else {
        (0.0, 1.0)
    };
    let eigen_len = ex.hypot(ey);
    assert!(eigen_len > 1e-12);
    ex /= eigen_len;
    ey /= eigen_len;
    let sigma1 = lambda1.sqrt();
    let view_major = Point3 {
        x: sigma1 * ex,
        y: sigma1 * ey,
        z: 0.0,
    };
    let view_center = rotate_view_point(view_frame_point(direction, center), extra);
    let paper_center = transform.model_to_paper(view_center);
    let paper_plus = transform.model_to_paper(Point3 {
        x: view_center.x + view_major.x,
        y: view_center.y + view_major.y,
        z: 0.0,
    });
    let dx = paper_plus.x - paper_center.x;
    let dy = paper_plus.y - paper_center.y;
    let length = dx.hypot(dy);
    assert!(
        length > 1e-9,
        "the fixture projected major axis must map to paper"
    );
    let anchor = (
        paper_plus.x + dx / length * 4.0,
        paper_plus.y + dy / length * 4.0,
    );
    ((paper_plus.x, paper_plus.y), anchor)
}

/// The old facing-ellipse leader: the projected positive major-axis endpoint
/// and the 4 mm text offset along the paper major direction.
fn expected_facing_ellipse_leader(
    direction: Option<&str>,
    transform: &cad_representation::layout::ViewportTransform,
    center: Point3,
    major_axis: Point3,
    extra: Option<(f64, (f64, f64))>,
) -> ((f64, f64), (f64, f64)) {
    let (view_center, view_major) = match direction {
        Some(direction) => (
            rotate_view_point(view_frame_point(direction, center), extra),
            rotate_view_vector(view_frame_vector(direction, major_axis), extra),
        ),
        None => (
            rotate_view_point(
                Point3 {
                    x: center.x,
                    y: center.y,
                    z: 0.0,
                },
                extra,
            ),
            rotate_view_vector(major_axis, extra),
        ),
    };
    let paper_center = transform.model_to_paper(view_center);
    let paper_plus = transform.model_to_paper(Point3 {
        x: view_center.x + view_major.x,
        y: view_center.y + view_major.y,
        z: view_center.z + view_major.z,
    });
    let dx = paper_plus.x - paper_center.x;
    let dy = paper_plus.y - paper_center.y;
    let length = dx.hypot(dy);
    assert!(length > 1e-9, "the fixture major axis must project");
    let anchor = (
        paper_plus.x + dx / length * 4.0,
        paper_plus.y + dy / length * 4.0,
    );
    ((paper_plus.x, paper_plus.y), anchor)
}

/// `MAKEDRAWING` + `DRAWVIEW` + select the projected copy layer, then
/// `DRAWMODELITEMS`; returns the app, session, outcome and the right-band
/// viewport of the selected view.
fn run_selected_view(
    direction: &str,
    entities: Vec<DbEntity>,
) -> (
    Application,
    SessionState,
    CommandOutcome,
    cad_representation::layout::ViewportTransform,
) {
    let (mut app, mut session) = app_with_model(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, direction);
    select(&app, &mut session, &format!("VIEW_{direction}"));
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    let viewport = viewport_transform(&app, &session, 1);
    (app, session, outcome, viewport)
}

fn assert_tilted_ellipse_dimension(direction: &str, entities: Vec<DbEntity>, expected_text: &str) {
    let (app, _session, outcome, viewport) = run_selected_view(direction, entities);
    assert_eq!(
        outcome.objects.len(),
        2,
        "{direction}: ellipse leader line and major-diameter text"
    );
    let written = written_entities(&app, &outcome);
    assert_eq!(
        written_texts(&written),
        vec![expected_text.to_string()],
        "{direction}: the projected ellipse still shows the true model major diameter"
    );
    let (rim, anchor) = expected_tilted_ellipse_leader(
        direction,
        &viewport,
        p3(0.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        p3(10.0, 0.0, 0.0),
        0.5,
        None,
    );
    assert_has_line(
        &written,
        rim,
        anchor,
        &format!("{direction} tilted ellipse leader"),
    );
    assert_has_text(
        &written,
        expected_text,
        anchor,
        &format!("{direction} tilted ellipse value"),
    );
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 1 dimension(s)"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("visible model geometry"),
        "{}",
        diagnostic.message
    );
}

#[test]
fn iso_tilted_ellipse_writes_true_major_diameter_at_projected_svd_position() {
    assert_tilted_ellipse_dimension(
        "ISO",
        vec![ellipse(
            10,
            p3(0.0, 0.0, 0.0),
            p3(0.0, 0.0, 1.0),
            p3(10.0, 0.0, 0.0),
            0.5,
            0.0,
            TAU,
        )],
        "Ø20.00",
    );
}

#[test]
fn dimetric_and_trimetric_tilted_ellipses_use_the_same_svd_rule() {
    for direction in ["DIMETRIC", "TRIMETRIC"] {
        assert_tilted_ellipse_dimension(
            direction,
            vec![ellipse(
                10,
                p3(0.0, 0.0, 0.0),
                p3(0.0, 0.0, 1.0),
                p3(10.0, 0.0, 0.0),
                0.5,
                0.0,
                TAU,
            )],
            "Ø20.00",
        );
    }
}

#[test]
fn facing_ellipse_keeps_the_old_major_axis_path() {
    // Top view (first supported viewport, identity rotation): an XY ellipse
    // faces the view.
    let (mut app, mut session) = app_with_model(vec![ellipse(
        10,
        p3(50.0, 40.0, 0.0),
        p3(0.0, 0.0, 1.0),
        p3(10.0, 0.0, 0.0),
        0.5,
        0.0,
        TAU,
    )]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let top = viewport_transform(&app, &session, 0);
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(outcome.objects.len(), 2);
    let written = written_entities(&app, &outcome);
    assert_eq!(written_texts(&written), vec!["Ø20.00".to_string()]);
    let (rim, anchor) =
        expected_facing_ellipse_leader(None, &top, p3(50.0, 40.0, 0.0), p3(10.0, 0.0, 0.0), None);
    assert_has_line(&written, rim, anchor, "facing top ellipse leader");
    assert_has_text(&written, "Ø20.00", anchor, "facing top ellipse value");

    // FRONT view: an XZ ellipse (normal ±Y) faces the view.
    let (mut app, mut session) = app_with_model(vec![ellipse(
        10,
        p3(0.0, 0.0, 10.0),
        p3(0.0, 1.0, 0.0),
        p3(10.0, 0.0, 0.0),
        0.5,
        0.0,
        TAU,
    )]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    select(&app, &mut session, "VIEW_FRONT");
    let front = viewport_transform(&app, &session, 1);
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(outcome.objects.len(), 2);
    let written = written_entities(&app, &outcome);
    assert_eq!(written_texts(&written), vec!["Ø20.00".to_string()]);
    let (rim, anchor) = expected_facing_ellipse_leader(
        Some("FRONT"),
        &front,
        p3(0.0, 0.0, 10.0),
        p3(10.0, 0.0, 0.0),
        None,
    );
    assert_has_line(&written, rim, anchor, "facing front ellipse leader");
    assert_has_text(&written, "Ø20.00", anchor, "facing front ellipse value");
}

#[test]
fn iso_skips_partial_elliptical_arc_but_keeps_the_full_ellipse() {
    let (mut app, mut session) = app_with_model(vec![
        ellipse(
            10,
            p3(0.0, 0.0, 0.0),
            p3(0.0, 0.0, 1.0),
            p3(10.0, 0.0, 0.0),
            0.5,
            0.0,
            TAU,
        ),
        ellipse(
            11,
            p3(20.0, 0.0, 0.0),
            p3(0.0, 0.0, 1.0),
            p3(10.0, 0.0, 0.0),
            0.5,
            0.0,
            std::f64::consts::FRAC_PI_2,
        ),
    ]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "ISO");
    select(&app, &mut session, "VIEW_ISO");
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(
        outcome.objects.len(),
        2,
        "only the full ellipse yields a leader line and value text"
    );
    let written = written_entities(&app, &outcome);
    assert_eq!(written_texts(&written), vec!["Ø20.00".to_string()]);
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("wrote 1 dimension(s)"),
        "{}",
        outcome.diagnostics[0].message
    );

    // A lone partial arc in a tilted view leaves nothing to dimension.
    let (mut app, mut session) = app_with_model(vec![ellipse(
        11,
        p3(0.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        p3(10.0, 0.0, 0.0),
        0.5,
        0.0,
        std::f64::consts::FRAC_PI_2,
    )]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "ISO");
    select(&app, &mut session, "VIEW_ISO");
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let error = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect_err("a partial elliptical arc in a tilted view is skipped");
    let text = format!("{error}");
    assert!(text.contains("drawitem.nothing"), "{text}");
    assert!(
        text.contains("no visible model geometry to dimension"),
        "{text}"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before_revision
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
    assert!(
        !paper_texts(&app).iter().any(|text| text.starts_with('Ø')),
        "no major-diameter text for a partial elliptical arc"
    );
}

#[test]
fn side_on_ellipse_is_skipped_and_degenerate_tilted_ones_do_not_write() {
    // FRONT view of an XY full ellipse: its normal has no view-depth
    // component, so the projected image is a line segment and the ellipse is
    // skipped.
    let (mut app, mut session) = app_with_model(vec![ellipse(
        10,
        p3(0.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        p3(10.0, 0.0, 0.0),
        0.5,
        0.0,
        TAU,
    )]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    select(&app, &mut session, "VIEW_FRONT");
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let error = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect_err("an edge-on XY ellipse leaves nothing to dimension");
    let text = format!("{error}");
    assert!(text.contains("drawitem.nothing"), "{text}");
    assert!(
        text.contains("no visible model geometry to dimension"),
        "{text}"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before_revision
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );

    // ISO view: only the valid full ellipse is dimensioned; the zero-ratio,
    // out-of-range-ratio and non-finite-ratio ellipses are skipped item by
    // item without aborting the command.
    let (mut app, mut session) = app_with_model(vec![
        ellipse(
            10,
            p3(0.0, 0.0, 0.0),
            p3(0.0, 0.0, 1.0),
            p3(10.0, 0.0, 0.0),
            0.5,
            0.0,
            TAU,
        ),
        ellipse(
            11,
            p3(30.0, 0.0, 0.0),
            p3(0.0, 0.0, 1.0),
            p3(10.0, 0.0, 0.0),
            0.0,
            0.0,
            TAU,
        ),
        ellipse(
            12,
            p3(0.0, 30.0, 0.0),
            p3(0.0, 0.0, 1.0),
            p3(10.0, 0.0, 0.0),
            1.5,
            0.0,
            TAU,
        ),
        ellipse(
            13,
            p3(-30.0, 0.0, 0.0),
            p3(0.0, 0.0, 1.0),
            p3(10.0, 0.0, 0.0),
            f64::NAN,
            0.0,
            TAU,
        ),
    ]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "ISO");
    select(&app, &mut session, "VIEW_ISO");
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(outcome.objects.len(), 2, "only the valid full ellipse");
    let written = written_entities(&app, &outcome);
    assert_eq!(written_texts(&written), vec!["Ø20.00".to_string()]);
}

#[test]
fn iso_rotated_tilted_ellipse_with_extra_view_rotation_aligns() {
    let (mut app, mut session) = app_with_model(vec![ellipse(
        10,
        p3(0.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        p3(10.0, 0.0, 0.0),
        0.5,
        0.0,
        TAU,
    )]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview_rotated(&mut app, &mut session, "ISO", Some(30.0));
    let extra = rotation_record(&app, &session, "VIEW_ISO").expect("rotation record");
    assert_eq!(extra.0, 30.0);
    select(&app, &mut session, "VIEW_ISO");
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(outcome.objects.len(), 2, "ellipse leader + text");
    let written = written_entities(&app, &outcome);
    assert_eq!(written_texts(&written), vec!["Ø20.00".to_string()]);
    let iso = viewport_transform(&app, &session, 1);
    let (rim, anchor) = expected_tilted_ellipse_leader(
        "ISO",
        &iso,
        p3(0.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        p3(10.0, 0.0, 0.0),
        0.5,
        Some(extra),
    );
    assert_has_line(&written, rim, anchor, "rotated iso tilted ellipse leader");
    assert_has_text(
        &written,
        "Ø20.00",
        anchor,
        "rotated iso tilted ellipse value",
    );
    let (unrotated_rim, unrotated_anchor) = expected_tilted_ellipse_leader(
        "ISO",
        &iso,
        p3(0.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        p3(10.0, 0.0, 0.0),
        0.5,
        None,
    );
    assert!(
        !written
            .iter()
            .any(|entity| line_matches(entity, unrotated_rim, unrotated_anchor)),
        "the rotated output must not use the unrotated projection"
    );
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 1 dimension(s)"),
        "{}",
        diagnostic.message
    );
}

#[test]
fn drawsmartdim_facing_ellipse_keeps_old_output_and_off_plane_error() {
    // Facing model ellipse: the old major-axis path and diameter text.
    let (mut app, mut session) = app_with_model(vec![ellipse(
        20,
        p3(60.0, 35.0, 0.0),
        p3(0.0, 0.0, 1.0),
        p3(30.0, 0.0, 0.0),
        0.5,
        0.0,
        TAU,
    )]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    session.selection.replace([SelectionRef {
        document: DocumentId(1),
        entity: EntityId(20),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let viewport = viewport_transform(&app, &session, 0);
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    assert_eq!(outcome.objects.len(), 2);
    let written = written_entities(&app, &outcome);
    assert_eq!(written_texts(&written), vec!["Ø60.00".to_string()]);
    let (rim, anchor) = expected_facing_ellipse_leader(
        None,
        &viewport,
        p3(60.0, 35.0, 0.0),
        p3(30.0, 0.0, 0.0),
        None,
    );
    assert_has_line(&written, rim, anchor, "smart dim facing ellipse leader");
    assert_has_text(&written, "Ø60.00", anchor, "smart dim facing ellipse value");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("major diameter 60.00"),
        "{}",
        outcome.diagnostics[0].message
    );

    // Edge-on model ellipse (normal +X in the top view): the old
    // `drawsmartdim.not_in_view` refusal is unchanged; a non-edge-on tilted
    // ellipse now takes the projected SVD path (see
    // `smart_dim_tilted_ellipse.rs`).
    let (mut app, mut session) = app_with_model(vec![ellipse(
        20,
        p3(60.0, 35.0, 0.0),
        p3(1.0, 0.0, 0.0),
        p3(30.0, 0.0, 0.0),
        0.5,
        0.0,
        TAU,
    )]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    session.selection.replace([SelectionRef {
        document: DocumentId(1),
        entity: EntityId(20),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("an off-plane ellipse does not face the view");
    assert!(
        format!("{error}").contains("drawsmartdim.not_in_view"),
        "{error}"
    );
}
