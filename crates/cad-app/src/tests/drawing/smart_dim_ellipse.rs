//! `DRAWSMARTDIM` on a selected full model ELLIPSE: major-axis diameter
//! `Ø` text plus one leader line from the projected major-axis endpoint.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{Layout, PaperViewport};
use cad_domain::{Completeness, LayoutId, Transform3};

const TAU: f64 = std::f64::consts::TAU;

fn rectangle(id: u128) -> Vec<DbEntity> {
    let p = |x: f64, y: f64| p3(x, y, 0.0);
    vec![
        ent(
            id,
            SemanticGeometry::Line {
                start: p(0.0, 0.0),
                end: p(100.0, 0.0),
            },
            id as i64,
        ),
        ent(
            id + 1,
            SemanticGeometry::Line {
                start: p(100.0, 0.0),
                end: p(100.0, 60.0),
            },
            id as i64 + 1,
        ),
        ent(
            id + 2,
            SemanticGeometry::Line {
                start: p(100.0, 60.0),
                end: p(0.0, 60.0),
            },
            id as i64 + 2,
        ),
        ent(
            id + 3,
            SemanticGeometry::Line {
                start: p(0.0, 60.0),
                end: p(0.0, 0.0),
            },
            id as i64 + 3,
        ),
    ]
}

fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(b);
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
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
}

fn paper_viewport(
    app: &Application,
    session: &SessionState,
) -> cad_representation::layout::ViewportTransform {
    let SpaceId::Paper(layout) = session.active_space else {
        panic!("the active space must be a paper sheet");
    };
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
    center: (f64, f64),
    normal: (f64, f64, f64),
    major_axis: (f64, f64, f64),
    ratio: f64,
    start: f64,
    sweep: f64,
) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Ellipse {
            center: p3(center.0, center.1, 0.0),
            normal: p3(normal.0, normal.1, normal.2),
            major_axis: p3(major_axis.0, major_axis.1, major_axis.2),
            ratio,
            start,
            sweep,
        },
        id as i64,
    )
}

/// Assert the two entities of one ellipse major-diameter dimension: a layer-0
/// leader LINE from `paper_major` to the anchor, and the expected `Ø` TEXT at
/// the anchor (4 mm outward along the paper major-axis direction).
fn check_major_dimension(
    app: &Application,
    outcome: &CommandOutcome,
    paper_center: (f64, f64),
    paper_major: (f64, f64),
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
    let dx = paper_major.0 - paper_center.0;
    let dy = paper_major.1 - paper_center.1;
    let length = dx.hypot(dy);
    assert!(length > 1e-9, "the fixture major axis projects to zero");
    let anchor = (
        paper_major.0 + dx / length * 4.0,
        paper_major.1 + dy / length * 4.0,
    );
    let mut saw_text = false;
    let mut saw_line = false;
    for entity in drawing.entities() {
        if !outcome.objects.iter().any(|object| object.0 == entity.id.0) {
            continue;
        }
        match &entity.geometry {
            SemanticGeometry::Text {
                text,
                position,
                height,
                ..
            } => {
                assert_eq!(text, expected_text);
                assert!((*height - 3.5).abs() < 1e-9);
                assert!(
                    (position.x - anchor.0).abs() < 1e-6,
                    "{} vs {}",
                    position.x,
                    anchor.0
                );
                assert!((position.y - anchor.1).abs() < 1e-6);
                assert_eq!(entity.draw_order, 101);
                saw_text = true;
            }
            SemanticGeometry::Line { start, end } => {
                assert!((start.x - paper_major.0).abs() < 1e-6);
                assert!((start.y - paper_major.1).abs() < 1e-6);
                assert!((end.x - anchor.0).abs() < 1e-6);
                assert!((end.y - anchor.1).abs() < 1e-6);
                assert_eq!(entity.draw_order, 100);
                saw_line = true;
            }
            _ => panic!("unexpected dimension geometry"),
        }
        assert_eq!(entity.layer, LayerId(0));
        assert!(matches!(entity.space, SpaceId::Paper(_)));
    }
    assert!(saw_text && saw_line);
}

#[test]
fn smart_dim_writes_a_major_diameter_dimension_for_the_selected_ellipse_and_undoes() {
    let mut entities = rectangle(10);
    entities.push(ellipse(
        20,
        (60.0, 35.0),
        (0.0, 0.0, 1.0),
        (30.0, 0.0, 0.0),
        0.5,
        0.0,
        TAU,
    ));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    select(&mut session, 20);
    let viewport = paper_viewport(&app, &session);
    let center = viewport.model_to_paper(p3(60.0, 35.0, 0.0));
    let major_end = viewport.model_to_paper(p3(90.0, 35.0, 0.0));
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before_revision.0 + 1)
    );
    check_major_dimension(
        &app,
        &outcome,
        (center.x, center.y),
        (major_end.x, major_end.y),
        "Ø60.00",
    );
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.smart_dimension");
    assert!(
        diagnostic.message.contains("major diameter 60.00"),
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
fn smart_dim_measures_the_rotated_major_axis_of_an_ellipse() {
    let mut entities = rectangle(10);
    entities.push(ellipse(
        20,
        (60.0, 35.0),
        (0.0, 0.0, 1.0),
        (0.0, 20.0, 0.0),
        0.5,
        0.0,
        TAU,
    ));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    select(&mut session, 20);
    let viewport = paper_viewport(&app, &session);
    let center = viewport.model_to_paper(p3(60.0, 35.0, 0.0));
    let major_end = viewport.model_to_paper(p3(60.0, 55.0, 0.0));
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    check_major_dimension(
        &app,
        &outcome,
        (center.x, center.y),
        (major_end.x, major_end.y),
        "Ø40.00",
    );
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("major diameter 40.00"),
        "{}",
        outcome.diagnostics[0].message
    );
}

#[test]
fn smart_dim_refuses_an_ellipse_off_the_view_plane_and_accepts_the_opposite_normal() {
    for normal in [(1.0, 0.0, 0.0), (0.0, 1.0, 0.0)] {
        let mut entities = rectangle(10);
        entities.push(ellipse(
            20,
            (60.0, 35.0),
            normal,
            (30.0, 0.0, 0.0),
            0.5,
            0.0,
            TAU,
        ));
        let (mut app, mut session) = app_with(entities);
        execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
        select(&mut session, 20);
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("an off-plane ellipse does not face the view");
        assert!(
            format!("{error}").contains("drawsmartdim.not_in_view"),
            "{normal:?}: {error}"
        );
    }

    let mut entities = rectangle(10);
    entities.push(ellipse(
        20,
        (60.0, 35.0),
        (0.0, 0.0, -1.0),
        (30.0, 0.0, 0.0),
        0.5,
        0.0,
        TAU,
    ));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    select(&mut session, 20);
    let viewport = paper_viewport(&app, &session);
    let center = viewport.model_to_paper(p3(60.0, 35.0, 0.0));
    let major_end = viewport.model_to_paper(p3(90.0, 35.0, 0.0));
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect("an ellipse with a -Z normal faces the view");
    check_major_dimension(
        &app,
        &outcome,
        (center.x, center.y),
        (major_end.x, major_end.y),
        "Ø60.00",
    );
}

#[test]
fn smart_dim_refuses_an_ellipse_on_a_hidden_layer_and_keeps_a_viewport_frozen_layer() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(1),
            name: "HIDDEN".into(),
            visible: false,
        })
        .unwrap();
    for entity in rectangle(10) {
        builder.insert_entity(entity).unwrap();
    }
    let mut hidden = ellipse(
        20,
        (60.0, 35.0),
        (0.0, 0.0, 1.0),
        (30.0, 0.0, 0.0),
        0.5,
        0.0,
        TAU,
    );
    hidden.layer = LayerId(1);
    builder.insert_entity(hidden).unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    select(&mut session, 20);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("an ellipse on a hidden layer is not in view");
    assert!(
        format!("{error}").contains("drawsmartdim.not_in_view"),
        "{error}"
    );

    let mut entities = rectangle(10);
    entities.push(ellipse(
        20,
        (60.0, 35.0),
        (0.0, 0.0, 1.0),
        (30.0, 0.0, 0.0),
        0.5,
        0.0,
        TAU,
    ));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    execute_with(
        &mut app,
        &mut session,
        CommandId::LayVpi,
        CommandPayload::Layout(Box::new(crate::LayoutPayload::FreezeViewportLayersIn {
            layers: vec!["0".into()],
            viewport: 0,
        })),
    )
    .expect("LAYVPI freezes the viewport layer");
    select(&mut session, 20);
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect("a model ellipse on a viewport-frozen layer is still dimensioned");
    let viewport = paper_viewport(&app, &session);
    let center = viewport.model_to_paper(p3(60.0, 35.0, 0.0));
    let major_end = viewport.model_to_paper(p3(90.0, 35.0, 0.0));
    check_major_dimension(
        &app,
        &outcome,
        (center.x, center.y),
        (major_end.x, major_end.y),
        "Ø60.00",
    );
}

#[test]
fn smart_dim_refuses_an_ellipse_whose_centre_or_major_endpoint_is_outside_the_view() {
    for (center, major) in [
        ((200.0, 200.0), (10.0, 0.0)),
        ((95.0, 50.0), (10.0, 0.0)),
        ((5.0, 50.0), (10.0, 0.0)),
    ] {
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
        builder
            .insert_entity(ellipse(
                20,
                center,
                (0.0, 0.0, 1.0),
                (major.0, major.1, 0.0),
                0.5,
                0.0,
                TAU,
            ))
            .unwrap();
        let (mut app, mut session, _) = app_from_builder(builder);
        session.active_space = SpaceId::Paper(LayoutId(1));
        select(&mut session, 20);
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("an ellipse outside the view is refused");
        assert!(
            format!("{error}").contains("drawsmartdim.outside_view"),
            "{center:?}: {error}"
        );
    }
}

#[test]
fn smart_dim_refuses_a_degenerate_ellipse() {
    for (major_axis, ratio) in [
        ((0.0, 0.0, 0.0), 0.5),
        ((f64::NAN, 0.0, 0.0), 0.5),
        ((f64::INFINITY, 0.0, 0.0), 0.5),
        ((30.0, 0.0, 0.0), 0.0),
        ((30.0, 0.0, 0.0), -0.5),
        ((30.0, 0.0, 0.0), 1.5),
        ((30.0, 0.0, 0.0), f64::NAN),
        ((30.0, 0.0, 0.0), f64::INFINITY),
    ] {
        let mut entities = rectangle(10);
        entities.push(ellipse(
            20,
            (60.0, 35.0),
            (0.0, 0.0, 1.0),
            major_axis,
            ratio,
            0.0,
            TAU,
        ));
        let (mut app, mut session) = app_with(entities);
        execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
        select(&mut session, 20);
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("a degenerate ellipse is refused");
        assert!(
            format!("{error}").contains("drawsmartdim.degenerate"),
            "major {major_axis:?} ratio {ratio}: {error}"
        );
    }
    for (start, sweep) in [(f64::NAN, TAU), (0.0, f64::INFINITY)] {
        let mut entities = rectangle(10);
        entities.push(ellipse(
            20,
            (60.0, 35.0),
            (0.0, 0.0, 1.0),
            (30.0, 0.0, 0.0),
            0.5,
            start,
            sweep,
        ));
        let (mut app, mut session) = app_with(entities);
        execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
        select(&mut session, 20);
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("a non-finite ellipse parameter is refused");
        assert!(
            format!("{error}").contains("drawsmartdim.degenerate"),
            "start {start} sweep {sweep}: {error}"
        );
    }
}

#[test]
fn smart_dim_refuses_an_elliptical_arc() {
    for sweep in [0.0, std::f64::consts::PI, -std::f64::consts::FRAC_PI_2] {
        let mut entities = rectangle(10);
        entities.push(ellipse(
            20,
            (60.0, 35.0),
            (0.0, 0.0, 1.0),
            (30.0, 0.0, 0.0),
            0.5,
            0.0,
            sweep,
        ));
        let (mut app, mut session) = app_with(entities);
        execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
        select(&mut session, 20);
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("an elliptical arc is not a full ellipse");
        let message = format!("{error}");
        assert!(
            message.contains("drawsmartdim.ellipse_partial"),
            "sweep {sweep}: {message}"
        );
        assert!(message.contains("full ELLIPSE"), "sweep {sweep}: {message}");
    }
}
