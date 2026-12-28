//! `SECTIONVIEW ... VIEWSCALE <factor>`: the optional view scale enlarges the
//! section viewport transform about its paper centre; the section rectangle,
//! hatch, label, parent cut marker, layer overrides and clipping boundary stay
//! identical. Omitted and `1.0` keep the historical transform bit for bit.

use super::*;
use crate::tests::inquiry::app_from_builder;

fn box_body(id: u128) -> DbEntity {
    let mut mesh = Mesh::default();
    for x in [0.0, 100.0] {
        for y in [0.0, 60.0] {
            for z in [0.0, 40.0] {
                mesh.vertices.push(p3(x, y, z));
            }
        }
    }
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Unknown,
            exact: BodyExact::Unavailable {
                reason: "display-only section fixture".into(),
            },
            display: BodyDisplay {
                mesh,
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Approximate { error_bound: None },
                completeness: Completeness::Partial(vec!["display-only section fixture".into()]),
            },
        })),
        draw_order: id as i64,
    }
}

fn section_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for entity in [
        ent(
            1,
            SemanticGeometry::Line {
                start: point(0.0, 0.0),
                end: point(100.0, 0.0),
            },
            1,
        ),
        ent(
            2,
            SemanticGeometry::Line {
                start: point(100.0, 0.0),
                end: point(100.0, 60.0),
            },
            2,
        ),
        ent(
            3,
            SemanticGeometry::Line {
                start: point(100.0, 60.0),
                end: point(0.0, 60.0),
            },
            3,
        ),
        ent(
            4,
            SemanticGeometry::Line {
                start: point(0.0, 60.0),
                end: point(0.0, 0.0),
            },
            4,
        ),
    ] {
        b.insert_entity(entity).unwrap();
    }
    b.insert_entity(box_body(10)).unwrap();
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

fn cut_with_view_scale(
    app: &mut Application,
    session: &mut SessionState,
    start: [f64; 2],
    end: [f64; 2],
    angle: Option<f64>,
    hatch_scale: Option<f64>,
    view_scale: Option<f64>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::SectionView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::SectionView(crate::SectionViewInput {
                start,
                end,
                hatch_angle_deg: angle,
                hatch_scale,
                view_scale,
                pattern: None,
            }),
        },
    )
}

fn make_section(
    angle: Option<f64>,
    hatch_scale: Option<f64>,
    view_scale: Option<f64>,
) -> (Application, SessionState, CommandOutcome) {
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = cut_with_view_scale(
        &mut app,
        &mut session,
        [0.0, 30.0],
        [100.0, 30.0],
        angle,
        hatch_scale,
        view_scale,
    )
    .expect("section");
    (app, session, outcome)
}

/// Every LINE on the `SECTION_<n>` layer as `(x1, y1, x2, y2, draw_order)`,
/// sorted by draw order. The first four are the outline; the rest are hatch.
fn section_rows(app: &Application) -> Vec<(f64, f64, f64, f64, i64)> {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("SECTION_"))
        .expect("section layer");
    let mut rows: Vec<(f64, f64, f64, f64, i64)> = drawing
        .entities()
        .filter(|entity| entity.layer == layer.id && entity.space == SpaceId::Model)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                Some((start.x, start.y, end.x, end.y, entity.draw_order))
            }
            _ => None,
        })
        .collect();
    rows.sort_by_key(|row| row.4);
    rows
}

fn label_position(app: &Application) -> (f64, f64) {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    drawing
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, position, .. } if text == "SECTION A-A" => {
                Some((position.x, position.y))
            }
            _ => None,
        })
        .expect("SECTION A-A label")
}

fn cutmark_rows(app: &Application) -> Vec<(f64, f64, f64, f64, i64)> {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let mark = drawing
        .layers()
        .find(|layer| layer.name.starts_with("CUTMARK_"))
        .expect("cutmark layer");
    let mut rows: Vec<_> = drawing
        .entities()
        .filter(|entity| entity.layer == mark.id)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                Some((start.x, start.y, end.x, end.y, entity.draw_order))
            }
            _ => None,
        })
        .collect();
    rows.sort_by_key(|row| row.4);
    rows
}

fn viewports(app: &Application) -> Vec<(Vec<Point3>, Transform3)> {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let sheet = drawing.layouts().next().expect("sheet");
    sheet
        .viewports
        .iter()
        .map(|viewport| (viewport.clip.clone(), viewport.model_to_paper))
        .collect()
}

fn layer_keys(drawing: &cad_db::DrawingDatabase) -> Vec<(LayerId, String, bool)> {
    drawing
        .layers()
        .map(|layer| (layer.id, layer.name.clone(), layer.visible))
        .collect()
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

/// The paper centre maps to the same model anchor; the stored paper->model
/// linear part is divided by the factor (the model->paper map is multiplied
/// by it) and the model->paper offsets from the paper centre grow by it.
fn assert_transform_scaled_by(
    base_transform: Transform3,
    scaled_transform: Transform3,
    center: (f64, f64),
    factor: f64,
) {
    let center_point = point(center.0, center.1);
    let base_anchor = base_transform.apply_point(center_point);
    let scaled_anchor = scaled_transform.apply_point(center_point);
    assert!(
        (base_anchor.x - scaled_anchor.x).abs() < 1e-9,
        "{base_anchor:?} vs {scaled_anchor:?}"
    );
    assert!(
        (base_anchor.y - scaled_anchor.y).abs() < 1e-9,
        "{base_anchor:?} vs {scaled_anchor:?}"
    );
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

    let probe = point(80.0, 32.0);
    let base_paper = base_transform
        .inverse()
        .expect("invertible")
        .apply_point(probe);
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
fn omitted_view_scale_and_unit_view_scale_keep_the_historical_transform_bit_for_bit() {
    let (mut setup_app, mut setup_session) = section_app();
    execute(&mut setup_app, &mut setup_session, CommandId::MakeDrawing);
    let setup_layout = sheet(&setup_app);
    let drawing_before = setup_app.workspace.documents[&DocumentId(1)]
        .drawing
        .clone();
    let region = crate::app_drawing_sheet::layout_view_region(&drawing_before, setup_layout);
    let ((_min_x, min_y), (max_x, max_y)) = region;
    let (_, right_min) = crate::app_drawing_sheet::two_band_split(region);
    let expected = crate::app_drawing_view::fit_transform(
        point(0.0, 0.0),
        point(100.0, 40.0),
        (right_min, min_y),
        (max_x, max_y),
    );

    let (default_app, _, default_outcome) = make_section(None, None, None);
    let default_drawing = default_app.workspace.documents[&DocumentId(1)]
        .drawing
        .clone();
    let default_layout = default_drawing.layouts().next().expect("sheet").clone();
    assert_eq!(
        default_layout.viewports.len(),
        2,
        "base + section viewports"
    );
    assert_same_matrix(
        default_layout.viewports[1].model_to_paper.matrix,
        expected.matrix,
    );

    let (unit_app, _, unit_outcome) = make_section(None, None, Some(1.0));
    let unit_drawing = unit_app.workspace.documents[&DocumentId(1)].drawing.clone();
    let unit_layout = unit_drawing.layouts().next().expect("sheet").clone();
    assert_eq!(unit_layout.viewports.len(), 2, "base + section viewports");
    assert_same_matrix(
        unit_layout.viewports[1].model_to_paper.matrix,
        expected.matrix,
    );
    assert_same_matrix(
        default_layout.viewports[1].model_to_paper.matrix,
        unit_layout.viewports[1].model_to_paper.matrix,
    );
    assert_eq!(
        unit_layout.viewports, default_layout.viewports,
        "unit view scale changes nothing else"
    );

    let default_entities: Vec<DbEntity> = default_drawing.entities().cloned().collect();
    let unit_entities: Vec<DbEntity> = unit_drawing.entities().cloned().collect();
    assert_eq!(unit_entities, default_entities);
    assert_eq!(layer_keys(&unit_drawing), layer_keys(&default_drawing));
    assert_eq!(unit_drawing.revision(), default_drawing.revision());

    let diagnostic = &default_outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.section_created");
    assert_eq!(diagnostic.message, unit_outcome.diagnostics[0].message);
    assert!(!diagnostic
        .message
        .to_ascii_lowercase()
        .contains("viewscale"));
}

fn assert_view_scaled_preserves_geometry(
    angle: Option<f64>,
    hatch_scale: Option<f64>,
    factor: f64,
) {
    let (base_app, _, base_outcome) = make_section(angle, hatch_scale, None);
    let base_drawing = base_app.workspace.documents[&DocumentId(1)].drawing.clone();
    let base_layout = base_drawing.layouts().next().expect("sheet").clone();
    assert_eq!(base_layout.viewports.len(), 2);

    let (app, _, outcome) = make_section(angle, hatch_scale, Some(factor));
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layout = drawing.layouts().next().expect("sheet").clone();
    assert_eq!(layout.viewports.len(), 2, "base + section viewports");
    assert_eq!(
        layout.viewports[0], base_layout.viewports[0],
        "the parent viewport is unchanged by VIEWSCALE"
    );

    let mut base_section = base_layout.viewports[1].clone();
    let mut scaled_section = layout.viewports[1].clone();
    let base_transform = base_section.model_to_paper;
    let scaled_transform = scaled_section.model_to_paper;
    base_section.model_to_paper = Transform3::identity();
    scaled_section.model_to_paper = Transform3::identity();
    assert_eq!(
        scaled_section, base_section,
        "clip, layer overrides and completeness are unchanged by VIEWSCALE"
    );

    assert_eq!(layer_keys(&drawing), layer_keys(&base_drawing));
    let base_entities: Vec<DbEntity> = base_drawing.entities().cloned().collect();
    let entities: Vec<DbEntity> = drawing.entities().cloned().collect();
    assert_eq!(
        entities, base_entities,
        "section rectangle, hatch, label and cut marker stay identical"
    );
    assert_eq!(drawing.revision(), base_drawing.revision());
    assert_eq!(section_rows(&app), section_rows(&base_app));
    assert_eq!(label_position(&app), label_position(&base_app));
    assert_eq!(cutmark_rows(&app), cutmark_rows(&base_app));
    assert_eq!(viewports(&app)[0], viewports(&base_app)[0]);
    assert_eq!(outcome.objects.len(), base_outcome.objects.len());
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.section_created");
    assert_eq!(diagnostic.message, base_outcome.diagnostics[0].message);
    assert!(!diagnostic
        .message
        .to_ascii_lowercase()
        .contains("viewscale"));

    let center = clip_center(&layout.viewports[1]);
    assert_transform_scaled_by(base_transform, scaled_transform, center, factor);
}

#[test]
fn view_scale_two_enlarges_the_section_viewport_about_its_paper_centre() {
    assert_view_scaled_preserves_geometry(None, None, 2.0);
}

#[test]
fn view_scale_half_shrinks_the_section_viewport_about_its_paper_centre() {
    assert_view_scaled_preserves_geometry(None, None, 0.5);
    assert_view_scaled_preserves_geometry(Some(30.0), Some(2.0), 0.5);
}

#[test]
fn angle_scale_and_viewscale_apply_together() {
    let (base_app, _, base_outcome) = make_section(Some(30.0), Some(2.0), None);
    let (combo_app, _, combo_outcome) = make_section(Some(30.0), Some(2.0), Some(0.5));
    let (angle_only_app, _, _) = make_section(Some(30.0), None, None);
    let (default_app, _, _) = make_section(None, None, None);

    assert_eq!(
        section_rows(&combo_app),
        section_rows(&base_app),
        "VIEWSCALE leaves the ANGLE 30 SCALE 2 hatch rows identical"
    );
    assert_ne!(
        section_rows(&base_app),
        section_rows(&angle_only_app),
        "SCALE 2 changes the ANGLE 30 hatch spacing"
    );
    assert_ne!(
        section_rows(&base_app),
        section_rows(&default_app),
        "ANGLE 30 changes the default 45 degree hatch"
    );
    assert_eq!(label_position(&combo_app), label_position(&base_app));
    assert_eq!(cutmark_rows(&combo_app), cutmark_rows(&base_app));
    assert_eq!(viewports(&combo_app)[0], viewports(&base_app)[0]);
    let diagnostic = &combo_outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.section_created");
    assert!(
        diagnostic.message.contains("hatch 30 deg, scale 2"),
        "{}",
        diagnostic.message
    );
    assert_eq!(diagnostic.message, base_outcome.diagnostics[0].message);

    let base_drawing = base_app.workspace.documents[&DocumentId(1)].drawing.clone();
    let combo_drawing = combo_app.workspace.documents[&DocumentId(1)]
        .drawing
        .clone();
    let base_layout = base_drawing.layouts().next().expect("sheet").clone();
    let combo_layout = combo_drawing.layouts().next().expect("sheet").clone();
    let center = clip_center(&combo_layout.viewports[1]);
    assert_transform_scaled_by(
        base_layout.viewports[1].model_to_paper,
        combo_layout.viewports[1].model_to_paper,
        center,
        0.5,
    );
}

#[test]
fn invalid_view_scale_factors_are_refused_without_writing() {
    for factor in [
        0.0,
        -0.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        1000.1,
    ] {
        let (mut app, mut session) = section_app();
        execute(&mut app, &mut session, CommandId::MakeDrawing);
        let layout_id = sheet(&app);
        let before = app.workspace.documents[&DocumentId(1)].drawing.clone();
        let error = cut_with_view_scale(
            &mut app,
            &mut session,
            [0.0, 30.0],
            [100.0, 30.0],
            None,
            None,
            Some(factor),
        )
        .expect_err("an invalid view scale is refused");
        assert!(
            format!("{error}").contains("drawing.section_argument"),
            "view scale {factor}: unexpected error {error}"
        );
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        assert_eq!(
            drawing.revision(),
            before.revision(),
            "no write for view scale {factor}"
        );
        assert_eq!(drawing.entities().count(), before.entities().count());
        assert_eq!(drawing.layers().count(), before.layers().count());
        assert_eq!(
            drawing.layout(layout_id).expect("sheet").viewports.len(),
            1,
            "no viewport added for view scale {factor}"
        );
        assert!(!drawing.layers().any(|layer| {
            layer.name.starts_with("SECTION_") || layer.name.starts_with("CUTMARK_")
        }));
        assert_eq!(layer_keys(drawing), layer_keys(&before));
    }
    // The inclusive upper bound is accepted by the host.
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    cut_with_view_scale(
        &mut app,
        &mut session,
        [0.0, 30.0],
        [100.0, 30.0],
        None,
        None,
        Some(1000.0),
    )
    .expect("the upper bound 1000 is accepted");
}

#[test]
fn a_view_scaled_section_undoes_in_one_step() {
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let layout_id = sheet(&app);
    let before_cut = app.workspace.documents[&DocumentId(1)].drawing.revision();
    cut_with_view_scale(
        &mut app,
        &mut session,
        [0.0, 30.0],
        [100.0, 30.0],
        None,
        None,
        Some(2.0),
    )
    .expect("section");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(
        drawing.revision(),
        Revision(before_cut.0 + 1),
        "one transaction"
    );
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 2);
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 1);
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("SECTION_")));
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("CUTMARK_")));
    assert_eq!(
        drawing.revision(),
        Revision(before_cut.0 + 2),
        "the section command and its undo each bump the revision"
    );
}
