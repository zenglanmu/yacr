//! `DRAWSMARTDIM` on a full model ELLIPSE whose plane is tilted relative to the
//! sheet's first supported (top) view: the leader sits at the major axis of the
//! projected ellipse (SVD of the projected axis matrix) while the `Ø` text
//! keeps the true model major diameter `2·|major_axis|`. Facing ellipses keep
//! the old path verbatim; edge-on, degenerate and partial elliptical arcs are
//! refused with the existing `drawsmartdim.*` error codes and zero writes.
//!
//! `DRAWSMARTDIM` projects model sources through the first supported viewport
//! of the sheet (the `MAKEDRAWING`/`DRAWVIEW` top view, identity rotation) and
//! never consults a `DRAWVIEW ... ROTATE` record for a model selection. The
//! FRONT/ISO/DIMETRIC/TRIMETRIC cases below therefore place the model ellipse
//! pre-rotated by that view's `projection_rotation`: the top-view projection of
//! the rotated geometry is exactly the paper projection the view itself would
//! produce (`drop_z(R·G)`), and the model major diameter is unchanged.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{Layout, PaperViewport};
use cad_domain::{Completeness, LayoutId, Transform3};

const TAU: f64 = std::f64::consts::TAU;

fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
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

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
) -> CadResult<CommandOutcome> {
    execute_with(app, session, id, CommandPayload::None)
}

fn execute_with(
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

fn select(session: &mut SessionState, entity: u128) {
    session.selection.replace([SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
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

fn paper_viewport(
    app: &Application,
    session: &SessionState,
) -> cad_representation::layout::ViewportTransform {
    let layout = active_layout(session);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let row = drawing.layout(layout).expect("layout");
    let viewport = row.viewports.first().expect("viewport");
    match cad_representation::layout::viewport_transform(viewport) {
        cad_representation::layout::ViewportState::Supported(transform) => *transform,
        cad_representation::layout::ViewportState::Unsupported(reason) => {
            panic!("the fixture view must be supported: {}", reason.message)
        }
    }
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

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6
}

/// The expected leader and text anchor of a tilted ellipse dimension in the
/// identity (top) view, computed independently through the documented SVD
/// formula: `A = [u_view, w_view]`, `C = A Aᵀ`; its larger eigenvalue/eigenvector
/// give `σ1` and the paper major direction, and the leader runs from the
/// projected positive major endpoint to the 4 mm outward text anchor.
fn expected_tilted_leader(
    viewport: &cad_representation::layout::ViewportTransform,
    center: Point3,
    normal: Point3,
    major_axis: Point3,
    ratio: f64,
) -> ((f64, f64), (f64, f64)) {
    let u_len = major_axis.x.hypot(major_axis.y).hypot(major_axis.z);
    assert!(u_len > 1e-9, "test major axis must be non-degenerate");
    let cross = Point3 {
        x: normal.y * major_axis.z - normal.z * major_axis.y,
        y: normal.z * major_axis.x - normal.x * major_axis.z,
        z: normal.x * major_axis.y - normal.y * major_axis.x,
    };
    let cross_len = cross.x.hypot(cross.y).hypot(cross.z);
    assert!(
        cross_len > 1e-12,
        "test normal must not parallel the major axis"
    );
    let w_scale = ratio * u_len / cross_len;
    let minor = Point3 {
        x: cross.x * w_scale,
        y: cross.y * w_scale,
        z: cross.z * w_scale,
    };
    // Identity (top) view: flatten the rotated axes onto the paper plane.
    let u_view = Point3 {
        x: major_axis.x,
        y: major_axis.y,
        z: 0.0,
    };
    let w_view = Point3 {
        x: minor.x,
        y: minor.y,
        z: 0.0,
    };
    let (a11, a21, a12, a22) = (u_view.x, u_view.y, w_view.x, w_view.y);
    let c11 = a11 * a11 + a12 * a12;
    let c22 = a21 * a21 + a22 * a22;
    let c12 = a11 * a21 + a12 * a22;
    let discriminant = ((c11 - c22) * (c11 - c22) + 4.0 * c12 * c12).sqrt();
    let lambda1 = (c11 + c22 + discriminant) / 2.0;
    let lambda2 = (c11 + c22 - discriminant) / 2.0;
    let sigma1 = lambda1.max(0.0).sqrt();
    let projected_ratio = (lambda2.max(0.0).sqrt() / sigma1).min(1.0);
    assert!(
        sigma1 > 1e-9 && projected_ratio > 0.0,
        "test projection must stay non-degenerate"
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
    let view_major = Point3 {
        x: sigma1 * ex,
        y: sigma1 * ey,
        z: 0.0,
    };
    let view_center = Point3 {
        x: center.x,
        y: center.y,
        z: 0.0,
    };
    let paper_center = viewport.model_to_paper(view_center);
    let paper_plus = viewport.model_to_paper(Point3 {
        x: view_center.x + view_major.x,
        y: view_center.y + view_major.y,
        z: 0.0,
    });
    let dx = paper_plus.x - paper_center.x;
    let dy = paper_plus.y - paper_center.y;
    let length = dx.hypot(dy);
    assert!(length > 1e-9, "test projected major axis must map to paper");
    let anchor = (
        paper_plus.x + dx / length * 4.0,
        paper_plus.y + dy / length * 4.0,
    );
    ((paper_plus.x, paper_plus.y), anchor)
}

/// Assert the two entities of one tilted ellipse major-diameter dimension:
/// a layer-0 leader LINE (draw order 100) from `paper_major` to `anchor`, then
/// the `Ø` TEXT (draw order 101, height 3.5) at `anchor`, both in paper space.
fn check_dimension(
    app: &Application,
    outcome: &CommandOutcome,
    paper_major: (f64, f64),
    anchor: (f64, f64),
    expected_text: &str,
) {
    assert_eq!(
        outcome.objects.len(),
        2,
        "leader line and major-diameter text"
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let first = drawing
        .entity(EntityId(outcome.objects[0].0))
        .expect("the first object exists");
    let second = drawing
        .entity(EntityId(outcome.objects[1].0))
        .expect("the second object exists");
    assert!(
        matches!(&first.geometry, SemanticGeometry::Line { .. }),
        "the leader line comes first"
    );
    assert!(
        matches!(&second.geometry, SemanticGeometry::Text { .. }),
        "the value text comes second"
    );
    assert_eq!(first.layer, LayerId(0));
    assert_eq!(second.layer, LayerId(0));
    assert!(matches!(first.space, SpaceId::Paper(_)));
    assert!(matches!(second.space, SpaceId::Paper(_)));
    if let SemanticGeometry::Line { start, end } = &first.geometry {
        assert!(
            close(start.x, paper_major.0),
            "{} vs {}",
            start.x,
            paper_major.0
        );
        assert!(
            close(start.y, paper_major.1),
            "{} vs {}",
            start.y,
            paper_major.1
        );
        assert!(close(end.x, anchor.0), "{} vs {}", end.x, anchor.0);
        assert!(close(end.y, anchor.1), "{} vs {}", end.y, anchor.1);
    }
    assert_eq!(first.draw_order, 100);
    if let SemanticGeometry::Text {
        text,
        position,
        height,
        ..
    } = &second.geometry
    {
        assert_eq!(text, expected_text);
        assert!((*height - 3.5).abs() < 1e-9);
        assert!(
            close(position.x, anchor.0),
            "{} vs {}",
            position.x,
            anchor.0
        );
        assert!(
            close(position.y, anchor.1),
            "{} vs {}",
            position.y,
            anchor.1
        );
    }
    assert_eq!(second.draw_order, 101);
}

#[test]
fn smart_dim_tilted_ellipse_writes_true_diameter_at_svd_position_and_undoes() {
    let center = p3(60.0, 35.0, 0.0);
    let normal = p3(0.0, 1.0, 1.0);
    let major = p3(30.0, 0.0, 0.0);
    let (mut app, mut session) = app_with(vec![ellipse(20, center, normal, major, 0.5, 0.0, TAU)]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    select(&mut session, 20);
    let viewport = paper_viewport(&app, &session);
    let (paper_major, anchor) = expected_tilted_leader(&viewport, center, normal, major, 0.5);
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect("DRAWSMARTDIM on a tilted full ellipse");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before_revision.0 + 1),
        "one transaction"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities + 2,
        "leader line and value text"
    );
    check_dimension(&app, &outcome, paper_major, anchor, "Ø60.00");
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.smart_dimension");
    assert!(
        diagnostic
            .message
            .contains("major diameter 60.00 model units"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic
            .message
            .contains("paper-space major-diameter annotation"),
        "{}",
        diagnostic.message
    );

    execute(&mut app, &mut session, CommandId::Undo).expect("undo");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(drawing.entity_count(), before_entities);
    for object in &outcome.objects {
        assert!(
            drawing.entity(EntityId(object.0)).is_none(),
            "object {} must disappear on undo",
            object.0
        );
    }
}

#[test]
fn smart_dim_tilted_ellipse_matches_iso_dimetric_and_trimetric_xy_projections() {
    for direction in ["ISO", "DIMETRIC", "TRIMETRIC"] {
        let rotation = crate::app_drawing_view_rotation::projection_rotation(direction)
            .expect("known DRAWVIEW direction");
        let center = rotation.apply_point(p3(60.0, 35.0, 0.0));
        let normal = rotation.apply_vector(p3(0.0, 0.0, 1.0));
        let major = rotation.apply_vector(p3(30.0, 0.0, 0.0));
        let (mut app, mut session) =
            app_with(vec![ellipse(20, center, normal, major, 0.5, 0.0, TAU)]);
        execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
        select(&mut session, 20);
        let viewport = paper_viewport(&app, &session);
        let (paper_major, anchor) = expected_tilted_leader(&viewport, center, normal, major, 0.5);
        let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .unwrap_or_else(|error| panic!("{direction}: {error}"));
        check_dimension(&app, &outcome, paper_major, anchor, "Ø60.00");
        assert!(
            outcome.diagnostics[0]
                .message
                .contains("major diameter 60.00 model units"),
            "{direction}: {}",
            outcome.diagnostics[0].message
        );
    }
}

#[test]
fn smart_dim_tilted_ellipse_matches_non_xy_plane_projections() {
    // XZ-plane ellipse (normal +Y, major X) pre-rotated by each view: the
    // top-view projection equals that view's projection and remains tilted
    // (non-facing, non-edge-on) for ISO/DIMETRIC/TRIMETRIC.
    for direction in ["ISO", "DIMETRIC", "TRIMETRIC"] {
        let rotation = crate::app_drawing_view_rotation::projection_rotation(direction)
            .expect("known DRAWVIEW direction");
        let center = rotation.apply_point(p3(60.0, 35.0, 0.0));
        let normal = rotation.apply_vector(p3(0.0, 1.0, 0.0));
        let major = rotation.apply_vector(p3(30.0, 0.0, 0.0));
        let (mut app, mut session) =
            app_with(vec![ellipse(20, center, normal, major, 0.5, 0.0, TAU)]);
        execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
        select(&mut session, 20);
        let viewport = paper_viewport(&app, &session);
        let (paper_major, anchor) = expected_tilted_leader(&viewport, center, normal, major, 0.5);
        let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .unwrap_or_else(|error| panic!("{direction}: {error}"));
        check_dimension(&app, &outcome, paper_major, anchor, "Ø60.00");
    }
}

#[test]
fn smart_dim_pre_rotated_front_xz_ellipse_takes_the_old_facing_path() {
    // FRONT of an XZ-plane ellipse faces that view, so the pre-rotated model
    // geometry is an XY-facing ellipse in the first (top) view and the old
    // facing path keeps its projected positive major endpoint and `Ø60.00`.
    let rotation = crate::app_drawing_view_rotation::projection_rotation("FRONT")
        .expect("known DRAWVIEW direction");
    let center = rotation.apply_point(p3(60.0, 35.0, 0.0));
    let normal = rotation.apply_vector(p3(0.0, 1.0, 0.0));
    let major = rotation.apply_vector(p3(30.0, 0.0, 0.0));
    let (mut app, mut session) = app_with(vec![ellipse(20, center, normal, major, 0.5, 0.0, TAU)]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    select(&mut session, 20);
    let viewport = paper_viewport(&app, &session);
    let paper_center = viewport.model_to_paper(p3(center.x, center.y, 0.0));
    let paper_plus = viewport.model_to_paper(p3(center.x + major.x, center.y + major.y, 0.0));
    let dx = paper_plus.x - paper_center.x;
    let dy = paper_plus.y - paper_center.y;
    let length = dx.hypot(dy);
    assert!(length > 1e-9);
    let anchor = (
        paper_plus.x + dx / length * 4.0,
        paper_plus.y + dy / length * 4.0,
    );
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect("a pre-rotated FRONT-facing ellipse keeps the old path");
    check_dimension(
        &app,
        &outcome,
        (paper_plus.x, paper_plus.y),
        anchor,
        "Ø60.00",
    );
}

#[test]
fn smart_dim_tilted_ellipse_refuses_edge_on_planes_with_zero_writes() {
    for direction in ["FRONT", "RIGHT", "LEFT", "BACK"] {
        let rotation = crate::app_drawing_view_rotation::projection_rotation(direction)
            .expect("known DRAWVIEW direction");
        let center = rotation.apply_point(p3(60.0, 35.0, 0.0));
        let normal = rotation.apply_vector(p3(0.0, 0.0, 1.0));
        let major = rotation.apply_vector(p3(30.0, 0.0, 0.0));
        let (mut app, mut session) =
            manual_view_app(vec![ellipse(20, center, normal, major, 0.5, 0.0, TAU)]);
        select(&mut session, 20);
        let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
        let before_entities = app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count();
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("an XY ellipse viewed edge-on has no ellipse to dimension");
        let text = format!("{error}");
        assert!(
            text.contains("drawsmartdim.not_in_view"),
            "{direction}: {text}"
        );
        assert_eq!(
            app.workspace.documents[&DocumentId(1)].drawing.revision(),
            before_revision,
            "{direction}: no write"
        );
        assert_eq!(
            app.workspace.documents[&DocumentId(1)]
                .drawing
                .entity_count(),
            before_entities,
            "{direction}: no write"
        );
    }
}

fn manual_view_app(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: vec![PaperViewport {
                clip: vec![
                    p3(0.0, 0.0, 0.0),
                    p3(100.0, 0.0, 0.0),
                    p3(100.0, 100.0, 0.0),
                    p3(0.0, 100.0, 0.0),
                ],
                model_to_paper: Transform3::identity(),
                completeness: Completeness::Complete,
                layer_overrides: std::collections::BTreeMap::new(),
                frame: None,
                source_handle: None,
                locked: false,
                hide_plot: false,
                off: false,
            }],
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, mut session, _) = app_from_builder(builder);
    session.active_space = SpaceId::Paper(LayoutId(1));
    (app, session)
}

#[test]
fn smart_dim_tilted_ellipse_refuses_out_of_view_centre_and_major_endpoints() {
    for (center, major) in [
        ((200.0, 200.0, 0.0), (10.0, 0.0, 0.0)),
        ((85.0, 50.0, 0.0), (30.0, 0.0, 0.0)),
        ((5.0, 50.0, 0.0), (30.0, 0.0, 0.0)),
    ] {
        let (mut app, mut session) = manual_view_app(vec![ellipse(
            20,
            p3(center.0, center.1, center.2),
            p3(0.0, 1.0, 1.0),
            p3(major.0, major.1, major.2),
            0.5,
            0.0,
            TAU,
        )]);
        select(&mut session, 20);
        let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
        let before_entities = app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count();
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("a tilted ellipse outside the view is refused");
        let text = format!("{error}");
        assert!(
            text.contains("drawsmartdim.outside_view"),
            "{center:?}: {text}"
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
    }
}

#[test]
fn smart_dim_tilted_ellipse_keeps_the_old_unchecked_text_anchor_rule() {
    // The old single-ellipse rule bounds-checks only the centre and the two
    // projected major-axis endpoints; the 4 mm text anchor is not separately
    // viewport-checked. A tilted ellipse with the anchor past x = 100 keeps
    // that behaviour (centre 85, major endpoint 96.5, anchor 100.5).
    let center = p3(85.0, 50.0, 0.0);
    let normal = p3(0.0, 1.0, 1.0);
    let major = p3(11.5, 0.0, 0.0);
    let (mut app, mut session) =
        manual_view_app(vec![ellipse(20, center, normal, major, 0.5, 0.0, TAU)]);
    select(&mut session, 20);
    let viewport = paper_viewport(&app, &session);
    let (paper_major, anchor) = expected_tilted_leader(&viewport, center, normal, major, 0.5);
    assert!(
        anchor.0 > 100.0,
        "precondition: the text anchor is off-view"
    );
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect("the old rule does not bounds-check the text anchor");
    check_dimension(&app, &outcome, paper_major, anchor, "Ø23.00");
}

#[test]
fn smart_dim_tilted_ellipse_refuses_degenerate_and_partial_ellipses_zero_writes() {
    for (major_axis, ratio, start, sweep) in [
        ((0.0, 0.0, 0.0), 0.5, 0.0, TAU),
        ((f64::NAN, 0.0, 0.0), 0.5, 0.0, TAU),
        ((f64::INFINITY, 0.0, 0.0), 0.5, 0.0, TAU),
        ((30.0, 0.0, 0.0), 0.0, 0.0, TAU),
        ((30.0, 0.0, 0.0), -0.5, 0.0, TAU),
        ((30.0, 0.0, 0.0), 1.5, 0.0, TAU),
        ((30.0, 0.0, 0.0), f64::NAN, 0.0, TAU),
        ((30.0, 0.0, 0.0), f64::INFINITY, 0.0, TAU),
        ((30.0, 0.0, 0.0), 0.5, f64::NAN, TAU),
        ((30.0, 0.0, 0.0), 0.5, 0.0, f64::INFINITY),
    ] {
        let (mut app, mut session) = manual_view_app(vec![ellipse(
            20,
            p3(60.0, 35.0, 0.0),
            p3(0.0, 1.0, 1.0),
            p3(major_axis.0, major_axis.1, major_axis.2),
            ratio,
            start,
            sweep,
        )]);
        select(&mut session, 20);
        let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
        let before_entities = app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count();
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("a degenerate tilted ellipse is refused");
        assert!(
            format!("{error}").contains("drawsmartdim.degenerate"),
            "major {major_axis:?} ratio {ratio} start {start} sweep {sweep}: {error}"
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
    }

    for sweep in [
        0.0,
        std::f64::consts::FRAC_PI_2,
        -std::f64::consts::FRAC_PI_2,
    ] {
        let (mut app, mut session) = manual_view_app(vec![ellipse(
            20,
            p3(60.0, 35.0, 0.0),
            p3(0.0, 1.0, 1.0),
            p3(30.0, 0.0, 0.0),
            0.5,
            0.0,
            sweep,
        )]);
        select(&mut session, 20);
        let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
        let before_entities = app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count();
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("a tilted elliptical arc is refused");
        let text = format!("{error}");
        assert!(
            text.contains("drawsmartdim.ellipse_partial"),
            "sweep {sweep}: {text}"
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
    }
}

#[test]
fn smart_dim_model_ellipse_ignores_a_drawview_rotate_record_for_the_first_view() {
    let center = p3(60.0, 35.0, 0.0);
    let normal = p3(0.0, 1.0, 1.0);
    let major = p3(30.0, 0.0, 0.0);
    let (mut app, mut session) = app_with(vec![ellipse(20, center, normal, major, 0.5, 0.0, TAU)]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    execute_with(
        &mut app,
        &mut session,
        CommandId::DrawView,
        CommandPayload::DrawingView(crate::DrawingViewInput {
            direction: "ISO".into(),
            scale: 1.0,
            rotate: Some(30.0),
            hidden: false,
        }),
    )
    .expect("DRAWVIEW ISO ROTATE 30");
    let layout = active_layout(&session);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let iso_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_ISO")
        .expect("VIEW_ISO layer")
        .id;
    let record = app
        .drawing_view_rotations
        .get(&(DocumentId(1), layout, iso_layer))
        .copied()
        .expect("the VIEW_ISO rotation record");
    assert_eq!(record.0, 30.0);

    select(&mut session, 20);
    let viewport = paper_viewport(&app, &session);
    let (paper_major, anchor) = expected_tilted_leader(&viewport, center, normal, major, 0.5);
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect("model selection still uses the first (top) view");
    check_dimension(&app, &outcome, paper_major, anchor, "Ø60.00");

    // If the record had been applied to the model selection, the anchor would
    // have been spun 30 degrees about the record centre.
    let (degrees, (cx, cy)) = record;
    let (sin, cos) = degrees.to_radians().sin_cos();
    let dx = anchor.0 - cx;
    let dy = anchor.1 - cy;
    let rotated = (cx + cos * dx - sin * dy, cy + sin * dx + cos * dy);
    assert!(
        (rotated.0 - anchor.0).hypot(rotated.1 - anchor.1) > 1e-6,
        "precondition: the record would move this anchor"
    );
}
