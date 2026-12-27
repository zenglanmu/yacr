//! `DETAILVIEW ... [SCALE <factor>]`: the optional scale factor enlarges the
//! detail viewport transform about its paper centre; the clipped geometry,
//! border, label, parent marker, layer overrides and clipping boundary stay
//! identical. Omitted and `1.0` keep the historical transform bit for bit.

use super::*;
use crate::tests::inquiry::app_from_builder;

fn scale_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (id, a, c) in [
        (1u128, (0.0, 0.0), (100.0, 0.0)),
        (2, (100.0, 0.0), (100.0, 60.0)),
        (3, (100.0, 60.0), (0.0, 60.0)),
        (4, (0.0, 60.0), (0.0, 0.0)),
        (5, (70.0, 35.0), (80.0, 35.0)),
        (6, (80.0, 35.0), (80.0, 45.0)),
        (7, (80.0, 45.0), (70.0, 45.0)),
        (8, (70.0, 45.0), (70.0, 35.0)),
        (9, (0.0, 45.0), (100.0, 45.0)),
    ] {
        b.insert_entity(ent(
            id,
            SemanticGeometry::Line {
                start: point(a.0, a.1),
                end: point(c.0, c.1),
            },
            id as i64,
        ))
        .unwrap();
    }
    let (app, session, _) = app_from_builder(b);
    (app, session)
}

fn execute(app: &mut Application, session: &mut SessionState, id: CommandId) {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("command");
}

fn sheet(app: &Application) -> LayoutId {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .expect("sheet")
        .id
}

fn circle() -> crate::DetailViewInput {
    crate::DetailViewInput::Circle {
        center: [75.0, 40.0],
        radius: 18.0,
        scale: None,
    }
}

fn rect() -> crate::DetailViewInput {
    crate::DetailViewInput::Rect {
        min: [65.0, 30.0],
        max: [85.0, 50.0],
        scale: None,
    }
}

fn poly() -> crate::DetailViewInput {
    crate::DetailViewInput::Poly {
        vertices: vec![
            [65.0, 30.0],
            [90.0, 30.0],
            [90.0, 50.0],
            [80.0, 50.0],
            [80.0, 40.0],
            [65.0, 40.0],
        ],
        scale: None,
    }
}

fn ellipse() -> crate::DetailViewInput {
    crate::DetailViewInput::Ellipse {
        center: [75.0, 40.0],
        rx: 18.0,
        ry: 14.0,
        angle_deg: 30.0,
        scale: None,
    }
}

fn scaled(input: &crate::DetailViewInput, scale: Option<f64>) -> crate::DetailViewInput {
    match input {
        crate::DetailViewInput::Circle { center, radius, .. } => {
            crate::DetailViewInput::Circle {
                center: *center,
                radius: *radius,
                scale,
            }
        }
        crate::DetailViewInput::Rect { min, max, .. } => crate::DetailViewInput::Rect {
            min: *min,
            max: *max,
            scale,
        },
        crate::DetailViewInput::Poly { vertices, .. } => crate::DetailViewInput::Poly {
            vertices: vertices.clone(),
            scale,
        },
        crate::DetailViewInput::Ellipse {
            center,
            rx,
            ry,
            angle_deg,
            ..
        } => crate::DetailViewInput::Ellipse {
            center: *center,
            rx: *rx,
            ry: *ry,
            angle_deg: *angle_deg,
            scale,
        },
    }
}

fn detail(
    app: &mut Application,
    session: &mut SessionState,
    input: crate::DetailViewInput,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::DetailView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DetailView(input),
        },
    )
}

fn with_detail(
    boundary: &crate::DetailViewInput,
    scale: Option<f64>,
) -> (Application, SessionState, LayoutId, CommandOutcome) {
    let (mut app, mut session) = scale_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let layout_id = sheet(&app);
    let outcome = detail(&mut app, &mut session, scaled(boundary, scale)).expect("detail view");
    (app, session, layout_id, outcome)
}

fn assert_same_matrix(actual: [[f64; 4]; 4], expected: [[f64; 4]; 4]) {
    for (row, (actual_row, expected_row)) in actual.iter().zip(&expected).enumerate() {
        for (column, (a, e)) in actual_row.iter().zip(expected_row).enumerate() {
            assert_eq!(
                a.to_bits(),
                e.to_bits(),
                "matrix[{row}][{column}]: got {a}, expected {e}"
            );
        }
    }
}

fn clip_center(viewport: &cad_db::PaperViewport) -> (f64, f64) {
    let min_x = viewport
        .clip
        .iter()
        .map(|p| p.x)
        .fold(f64::INFINITY, f64::min);
    let max_x = viewport
        .clip
        .iter()
        .map(|p| p.x)
        .fold(f64::NEG_INFINITY, f64::max);
    let min_y = viewport
        .clip
        .iter()
        .map(|p| p.y)
        .fold(f64::INFINITY, f64::min);
    let max_y = viewport
        .clip
        .iter()
        .map(|p| p.y)
        .fold(f64::NEG_INFINITY, f64::max);
    ((min_x + max_x) * 0.5, (min_y + max_y) * 0.5)
}

fn layer_keys(drawing: &cad_db::DrawingDatabase) -> Vec<(LayerId, String, bool)> {
    drawing
        .layers()
        .map(|layer| (layer.id, layer.name.clone(), layer.visible))
        .collect()
}

#[test]
fn omitted_scale_and_unit_scale_keep_the_historical_transform_bit_for_bit() {
    // Compute the historical circle fit from the same sheet layout.
    let (mut setup_app, mut setup_session) = scale_app();
    execute(&mut setup_app, &mut setup_session, CommandId::MakeDrawing);
    let setup_layout = sheet(&setup_app);
    let drawing_before = setup_app.workspace.documents[&DocumentId(1)]
        .drawing
        .clone();
    let region = crate::app_drawing_sheet::layout_view_region(&drawing_before, setup_layout);
    let ((min_x, min_y), (max_x, max_y)) = region;
    let (_, right_min) = crate::app_drawing_sheet::two_band_split(region);
    let expected = crate::app_drawing_view::fit_transform(
        point(75.0 - 18.0, 40.0 - 18.0),
        point(75.0 + 18.0, 40.0 + 18.0),
        (right_min, min_y),
        (max_x, max_y),
    );

    let (app_none, _, layout_none, outcome_none) = with_detail(&circle(), None);
    let matrix_none = app_none.workspace.documents[&DocumentId(1)]
        .drawing
        .layout(layout_none)
        .expect("sheet")
        .viewports[1]
        .model_to_paper
        .matrix;
    assert_same_matrix(matrix_none, expected.matrix);

    let (app_one, _, layout_one, outcome_one) = with_detail(&circle(), Some(1.0));
    let drawing_one = app_one.workspace.documents[&DocumentId(1)].drawing.clone();
    let layout = drawing_one.layout(layout_one).expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "base + detail viewports");
    assert_same_matrix(layout.viewports[1].model_to_paper.matrix, expected.matrix);
    assert_same_matrix(matrix_none, layout.viewports[1].model_to_paper.matrix);

    let drawing_none = app_none.workspace.documents[&DocumentId(1)]
        .drawing
        .clone();
    let layout_none_row = drawing_none.layout(layout_none).expect("sheet");
    assert_eq!(layout.viewports[0], layout_none_row.viewports[0]);
    let mut detail_none = layout_none_row.viewports[1].clone();
    let mut detail_one = layout.viewports[1].clone();
    detail_none.model_to_paper = Transform3::identity();
    detail_one.model_to_paper = Transform3::identity();
    assert_eq!(detail_none, detail_one, "unit scale changes nothing else");
    assert_eq!(layer_keys(&drawing_one), layer_keys(&drawing_none));
    let entities_none: Vec<DbEntity> = drawing_none.entities().cloned().collect();
    let entities_one: Vec<DbEntity> = drawing_one.entities().cloned().collect();
    assert_eq!(entities_one, entities_none);

    let diagnostic = &outcome_none.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.detail_created");
    assert_eq!(diagnostic.message, outcome_one.diagnostics[0].message);
    assert!(
        !diagnostic.message.to_ascii_lowercase().contains("scale"),
        "the historical diagnostic message is unchanged: {}",
        diagnostic.message
    );
}

fn assert_scaled_preserves_geometry(boundary: &crate::DetailViewInput, factor: f64) {
    let (base_app, _, base_layout_id, base_outcome) = with_detail(boundary, None);
    let base_drawing = base_app.workspace.documents[&DocumentId(1)]
        .drawing
        .clone();
    let base_layout = base_drawing.layout(base_layout_id).expect("sheet").clone();
    assert_eq!(base_layout.viewports.len(), 2);

    let (app, _, layout_id, outcome) = with_detail(boundary, Some(factor));
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layout = drawing.layout(layout_id).expect("sheet").clone();
    assert_eq!(layout.viewports.len(), 2, "base + detail viewports");
    assert_eq!(layout.viewports[0], base_layout.viewports[0]);

    let mut base_detail = base_layout.viewports[1].clone();
    let mut scaled_detail = layout.viewports[1].clone();
    let base_transform = base_detail.model_to_paper;
    let scaled_transform = scaled_detail.model_to_paper;
    base_detail.model_to_paper = Transform3::identity();
    scaled_detail.model_to_paper = Transform3::identity();
    assert_eq!(
        scaled_detail, base_detail,
        "clip, layer overrides and completeness are unchanged by SCALE"
    );

    // Geometry, border, labels, marker and the parent viewport are untouched.
    assert_eq!(layer_keys(&drawing), layer_keys(&base_drawing));
    let base_entities: Vec<DbEntity> = base_drawing.entities().cloned().collect();
    let entities: Vec<DbEntity> = drawing.entities().cloned().collect();
    assert_eq!(entities, base_entities);
    assert_eq!(drawing.revision(), base_drawing.revision());
    assert!(
        entities
            .iter()
            .any(|entity| matches!(
                &entity.geometry,
                SemanticGeometry::Text { text, .. } if text == "DETAIL A"
            )),
        "the DETAIL A label is unchanged"
    );
    assert!(
        entities.iter().any(|entity| {
            drawing
                .layer(entity.layer)
                .is_some_and(|layer| layer.name.starts_with("DETAILMARK_"))
        }),
        "the parent detail marker is unchanged"
    );
    assert_eq!(outcome.objects.len(), base_outcome.objects.len());
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.detail_created");
    assert_eq!(diagnostic.message, base_outcome.diagnostics[0].message);
    assert!(
        !diagnostic.message.to_ascii_lowercase().contains("scale"),
        "the diagnostic does not spell the scale: {}",
        diagnostic.message
    );

    // The paper centre maps to the same model anchor; the stored paper->model
    // linear part is divided by the factor (the model->paper map is multiplied
    // by it) and the model->paper offsets from the paper centre grow by it.
    let center = clip_center(&layout.viewports[1]);
    let center_point = point(center.0, center.1);
    let base_anchor = base_transform.apply_point(center_point);
    let scaled_anchor = scaled_transform.apply_point(center_point);
    assert!((base_anchor.x - scaled_anchor.x).abs() < 1e-9, "{base_anchor:?} vs {scaled_anchor:?}");
    assert!((base_anchor.y - scaled_anchor.y).abs() < 1e-9, "{base_anchor:?} vs {scaled_anchor:?}");
    let inverse = 1.0 / factor;
    for row in 0..2 {
        for column in 0..2 {
            let expected = base_transform.matrix[row][column] * inverse;
            assert!(
                (scaled_transform.matrix[row][column] - expected).abs() < 1e-12,
                "linear matrix[{row}][{column}]: got {}, expected {expected}",
                scaled_transform.matrix[row][column]
            );
        }
    }
    assert_eq!(scaled_transform.matrix[2], base_transform.matrix[2]);
    assert_eq!(scaled_transform.matrix[3], base_transform.matrix[3]);

    let probe = point(80.0, 42.0);
    let base_paper = base_transform.inverse().expect("invertible").apply_point(probe);
    let scaled_paper = scaled_transform
        .inverse()
        .expect("invertible")
        .apply_point(probe);
    let base_dx = base_paper.x - center.0;
    let base_dy = base_paper.y - center.1;
    assert!(
        base_dx.abs().max(base_dy.abs()) > 1e-6,
        "the probe must be off the paper centre"
    );
    assert!(
        ((scaled_paper.x - center.0) - factor * base_dx).abs() < 1e-9,
        "paper x offset: got {}, expected {}",
        scaled_paper.x - center.0,
        factor * base_dx
    );
    assert!(
        ((scaled_paper.y - center.1) - factor * base_dy).abs() < 1e-9,
        "paper y offset: got {}, expected {}",
        scaled_paper.y - center.1,
        factor * base_dy
    );
}

#[test]
fn detail_scale_two_enlarges_the_viewport_about_its_paper_centre() {
    assert_scaled_preserves_geometry(&circle(), 2.0);
}

#[test]
fn detail_scale_half_shrinks_the_viewport_about_its_paper_centre() {
    assert_scaled_preserves_geometry(&circle(), 0.5);
    assert_scaled_preserves_geometry(&ellipse(), 0.5);
}

#[test]
fn all_four_boundaries_accept_a_scale_factor() {
    for boundary in [circle(), rect(), poly(), ellipse()] {
        assert_scaled_preserves_geometry(&boundary, 2.0);
    }
}

#[test]
fn invalid_detail_scale_factors_are_refused_without_writing() {
    for scale in [
        0.0,
        -0.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        1000.1,
    ] {
        let (mut app, mut session) = scale_app();
        execute(&mut app, &mut session, CommandId::MakeDrawing);
        let layout_id = sheet(&app);
        let before = app.workspace.documents[&DocumentId(1)]
            .drawing
            .clone();
        let error = detail(&mut app, &mut session, scaled(&circle(), Some(scale)))
            .expect_err("an invalid scale is refused");
        assert!(
            format!("{error}").contains("drawing.detail_argument"),
            "scale {scale}: unexpected error {error}"
        );
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        assert_eq!(
            drawing.revision(),
            before.revision(),
            "no write for scale {scale}"
        );
        assert_eq!(drawing.entities().count(), before.entities().count());
        assert_eq!(drawing.layers().count(), before.layers().count());
        assert_eq!(
            drawing.layout(layout_id).expect("sheet").viewports.len(),
            1,
            "no viewport added for scale {scale}"
        );
        assert!(!drawing.layers().any(|layer| {
            layer.name.starts_with("DETAIL_") || layer.name.starts_with("DETAILMARK_")
        }));
        assert_eq!(layer_keys(drawing), layer_keys(&before));
    }
}

#[test]
fn scaled_detail_undoes_in_one_step() {
    let (mut app, mut session) = scale_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let layout_id = sheet(&app);
    let before = app.workspace.documents[&DocumentId(1)]
        .drawing
        .clone();
    detail(&mut app, &mut session, scaled(&circle(), Some(2.0))).expect("scaled detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(
        drawing.revision(),
        Revision(before.revision().0 + 1),
        "one transaction"
    );
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 2);
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(drawing.entities().count(), before.entities().count());
    assert_eq!(drawing.layers().count(), before.layers().count());
    let layout = drawing.layout(layout_id).expect("sheet");
    assert_eq!(layout.viewports.len(), 1, "the detail viewport is removed");
    assert_eq!(
        layout.viewports[0].model_to_paper.matrix,
        before
            .layout(layout_id)
            .expect("sheet")
            .viewports[0]
            .model_to_paper
            .matrix
    );
    assert!(!drawing.layers().any(|layer| {
        layer.name.starts_with("DETAIL_") || layer.name.starts_with("DETAILMARK_")
    }));
}
