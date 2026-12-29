//! `DRAWVIEW` on a sheet that already has a projected view: further
//! directions append their own `VIEW_<direction>` copy layer and paper
//! viewport up to four side views (`top + 4`). `VIEW_TOP` is never duplicated;
//! each viewport only leaves its own copy layer unfrozen; a repeated direction
//! stays `drawing.view_exists` and a fifth side view is `drawing.view_limit`.
//! A later side view can also be rotated (`DRAWVIEW ... ROTATE`) without
//! touching the top or the earlier side view, and its layer stays selectable
//! for `DRAWMODELITEMS`/`DRAWSMARTDIM`.

use super::view_curves_helpers::*;
use super::*;

fn run_view(
    app: &mut Application,
    session: &mut SessionState,
    direction: &str,
    rotate: Option<f64>,
) -> CadResult<CommandOutcome> {
    run(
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
}

fn active_layout(session: &SessionState) -> cad_domain::LayoutId {
    match session.active_space {
        SpaceId::Paper(layout) => layout,
        _ => panic!("the active space must be a paper sheet"),
    }
}

fn layer_id(app: &Application, name: &str) -> LayerId {
    drawing(app)
        .layers()
        .find(|layer| layer.name == name)
        .unwrap_or_else(|| panic!("missing layer {name}"))
        .id
}

fn clip_bounds(clip: &[cad_domain::Point3]) -> ((f64, f64), (f64, f64)) {
    let mut min = (f64::INFINITY, f64::INFINITY);
    let mut max = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for point in clip {
        min.0 = min.0.min(point.x);
        min.1 = min.1.min(point.y);
        max.0 = max.0.max(point.x);
        max.1 = max.1.max(point.y);
    }
    (min, max)
}

fn select_entity(session: &mut SessionState, entity: u128) {
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
}

fn box_wireframe() -> Vec<DbEntity> {
    let edges = [
        ((0.0, 0.0, 0.0), (100.0, 0.0, 0.0)),
        ((100.0, 0.0, 0.0), (100.0, 60.0, 0.0)),
        ((100.0, 60.0, 0.0), (0.0, 60.0, 0.0)),
        ((0.0, 60.0, 0.0), (0.0, 0.0, 0.0)),
        ((0.0, 0.0, 40.0), (100.0, 0.0, 40.0)),
        ((100.0, 0.0, 40.0), (100.0, 60.0, 40.0)),
        ((100.0, 60.0, 40.0), (0.0, 60.0, 40.0)),
        ((0.0, 60.0, 40.0), (0.0, 0.0, 40.0)),
        ((0.0, 0.0, 0.0), (0.0, 0.0, 40.0)),
        ((100.0, 0.0, 0.0), (100.0, 0.0, 40.0)),
        ((100.0, 60.0, 0.0), (100.0, 60.0, 40.0)),
        ((0.0, 60.0, 0.0), (0.0, 60.0, 40.0)),
    ];
    edges
        .iter()
        .enumerate()
        .map(|(index, (start, end))| {
            entity(
                index as u128 + 1,
                "AcDbLine",
                line_geometry(*start, *end),
                index as i64 + 1,
            )
        })
        .collect()
}

/// An X line of length 100, a Y line of length 60 and a Z line of length 20:
/// every orthographic side view keeps two non-degenerate edges.
fn three_axis_lines() -> Vec<DbEntity> {
    vec![
        entity(
            10,
            "AcDbLine",
            line_geometry((-50.0, -30.0, 10.0), (50.0, -30.0, 10.0)),
            10,
        ),
        entity(
            11,
            "AcDbLine",
            line_geometry((-50.0, -30.0, 0.0), (-50.0, 30.0, 0.0)),
            11,
        ),
        entity(
            12,
            "AcDbLine",
            line_geometry((0.0, 0.0, 0.0), (0.0, 0.0, 20.0)),
            12,
        ),
    ]
}

fn annotation_texts(app: &Application) -> Vec<String> {
    let mut texts: Vec<String> = drawing(app)
        .entities()
        .filter(|entity| matches!(entity.space, SpaceId::Paper(_)) && entity.draw_order >= 100)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    texts.sort();
    texts
}

fn paper_texts(app: &Application) -> Vec<String> {
    drawing(app)
        .entities()
        .filter(|entity| matches!(entity.space, SpaceId::Paper(_)))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn assert_inside_viewport(
    app: &Application,
    session: &SessionState,
    outcome: &CommandOutcome,
    index: usize,
) {
    let layout = active_layout(session);
    let row = drawing(app).layout(layout).expect("layout");
    let ((min_x, min_y), (max_x, max_y)) = clip_bounds(&row.viewports[index].clip);
    for object in &outcome.objects {
        let entity = drawing(app)
            .entity(EntityId(object.0))
            .expect("written entity exists");
        let points: Vec<(f64, f64)> = match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                vec![(start.x, start.y), (end.x, end.y)]
            }
            SemanticGeometry::Text { position, .. } => vec![(position.x, position.y)],
            other => panic!("unexpected written geometry: {other:?}"),
        };
        for (x, y) in points {
            assert!(
                x >= min_x - 1e-6 && x <= max_x + 1e-6 && y >= min_y - 1e-6 && y <= max_y + 1e-6,
                "written point ({x}, {y}) must stay inside viewport {index} \
                 [{min_x}, {max_x}] x [{min_y}, {max_y}]"
            );
        }
    }
}

fn copy_line_by_length(app: &Application, layer_name: &str, length: f64) -> u128 {
    let layer = layer_id(app, layer_name);
    drawing(app)
        .entities()
        .find(|entity| {
            entity.layer == layer
                && entity.space == SpaceId::Model
                && matches!(
                    &entity.geometry,
                    SemanticGeometry::Line { start, end }
                        if ((end.x - start.x)
                            .hypot(end.y - start.y)
                            .hypot(end.z - start.z)
                            - length)
                            .abs()
                            <= 1e-6
                )
        })
        .unwrap_or_else(|| panic!("missing {length} line copy on {layer_name}"))
        .id
        .0
}

fn right_view_app() -> (Application, SessionState) {
    let (mut app, mut session) = sheet_app(three_axis_lines());
    make_sheet(&mut app, &mut session);
    run_view(&mut app, &mut session, "FRONT", None).expect("DRAWVIEW FRONT");
    run_view(&mut app, &mut session, "RIGHT", None).expect("DRAWVIEW RIGHT");
    (app, session)
}

#[test]
fn second_and_third_side_views_share_the_sheet_without_duplicating_top() {
    let (mut app, mut session) = sheet_app(box_wireframe());
    make_sheet(&mut app, &mut session);
    let layout_id = active_layout(&session);
    run_view(&mut app, &mut session, "FRONT", None).expect("first DRAWVIEW FRONT");
    let top_count = layer_entities(drawing(&app), "VIEW_TOP").len();
    let front_count = layer_entities(drawing(&app), "VIEW_FRONT").len();
    assert!(top_count > 0 && front_count > 0);
    assert_eq!(
        drawing(&app)
            .layout(layout_id)
            .expect("sheet")
            .viewports
            .len(),
        2
    );

    let right = run_view(&mut app, &mut session, "RIGHT", None).expect("second side view");
    assert_eq!(right.diagnostics[0].code, "drawing.view_created");
    assert!(
        right.diagnostics[0].message.contains("VIEW_RIGHT"),
        "{}",
        right.diagnostics[0].message
    );
    let iso = run_view(&mut app, &mut session, "ISO", None).expect("third side view");
    assert_eq!(iso.diagnostics[0].code, "drawing.view_created");
    assert!(
        iso.diagnostics[0].message.contains("VIEW_ISO"),
        "{}",
        iso.diagnostics[0].message
    );

    let drawing_ref = drawing(&app);
    let layout = drawing_ref.layout(layout_id).expect("sheet");
    assert_eq!(layout.viewports.len(), 4, "top + three side views");
    assert_eq!(
        drawing_ref
            .layers()
            .filter(|layer| layer.name.eq_ignore_ascii_case("VIEW_TOP"))
            .count(),
        1,
        "top has exactly one copy layer"
    );
    assert_eq!(
        layer_entities(drawing_ref, "VIEW_TOP").len(),
        top_count,
        "a later DRAWVIEW never writes another top copy"
    );
    assert_eq!(
        layer_entities(drawing_ref, "VIEW_FRONT").len(),
        front_count,
        "the first side view keeps its copies"
    );
    assert_eq!(
        right.objects.len(),
        layer_entities(drawing_ref, "VIEW_RIGHT").len(),
        "the RIGHT call returns its own copy rows"
    );
    assert_eq!(
        iso.objects.len(),
        layer_entities(drawing_ref, "VIEW_ISO").len(),
        "the ISO call returns its own copy rows"
    );
    assert!(!layer_entities(drawing_ref, "VIEW_RIGHT").is_empty());
    assert!(!layer_entities(drawing_ref, "VIEW_ISO").is_empty());

    // Deterministic 4-band layout on an A4 sheet: top/front left, the second
    // side view right upper and the third side view right lower.
    let expected = [
        ((30.0, 118.0), (150.0, 190.0)),
        ((30.0, 60.0), (150.0, 110.0)),
        ((160.0, 129.0), (277.0, 190.0)),
        ((160.0, 60.0), (277.0, 121.0)),
    ];
    let all_bounds: Vec<_> = layout
        .viewports
        .iter()
        .map(|viewport| clip_bounds(&viewport.clip))
        .collect();
    assert_eq!(all_bounds, expected);
    for (index, rect) in all_bounds.iter().enumerate() {
        assert!(
            rect.0 .0 >= 0.0 && rect.0 .1 >= 0.0 && rect.1 .0 <= 297.0 && rect.1 .1 <= 210.0,
            "viewport {index} must stay inside the sheet: {rect:?}"
        );
        for other in all_bounds.iter().skip(index + 1) {
            let overlap = rect.0 .0 < other.1 .0
                && other.0 .0 < rect.1 .0
                && rect.0 .1 < other.1 .1
                && other.0 .1 < rect.1 .1;
            assert!(!overlap, "viewports must not overlap: {rect:?} {other:?}");
        }
    }

    // Each viewport leaves exactly its own copy layer unfrozen; the other copy
    // layers (including later additions) and the model layer are frozen.
    let names = ["VIEW_TOP", "VIEW_FRONT", "VIEW_RIGHT", "VIEW_ISO"];
    let ids: Vec<LayerId> = names.iter().map(|name| layer_id(&app, name)).collect();
    for (index, viewport) in layout.viewports.iter().enumerate() {
        for (other_index, id) in ids.iter().enumerate() {
            let expected = if other_index == index {
                None
            } else {
                Some(&true)
            };
            assert_eq!(
                viewport.layer_overrides.get(id),
                expected,
                "viewport {index} override for {}",
                names[other_index]
            );
        }
        assert_eq!(
            viewport.layer_overrides.get(&LayerId(0)),
            Some(&true),
            "viewport {index} freezes the model layer"
        );
    }

    // A repeated direction stays refused; a fourth side view still fits, and
    // the fifth names the new cap; STANDARD keeps its own single-extra-view
    // limit.
    let revision = drawing(&app).revision();
    let error = run_view(&mut app, &mut session, "RIGHT", None)
        .expect_err("duplicate direction is refused");
    assert!(
        format!("{error}").contains("drawing.view_exists"),
        "{error}"
    );
    assert_eq!(drawing(&app).revision(), revision, "refusals write nothing");
    let left = run_view(&mut app, &mut session, "LEFT", None).expect("fourth side view fits");
    assert_eq!(left.diagnostics[0].code, "drawing.view_created");
    assert!(
        left.diagnostics[0].message.contains("VIEW_LEFT"),
        "{}",
        left.diagnostics[0].message
    );
    let drawing_ref = drawing(&app);
    let layout = drawing_ref.layout(layout_id).expect("sheet");
    assert_eq!(layout.viewports.len(), 5, "top + four side views");
    let five_bands: Vec<_> = layout
        .viewports
        .iter()
        .map(|viewport| clip_bounds(&viewport.clip))
        .collect();
    assert_eq!(
        five_bands,
        [
            ((30.0, 118.0), (150.0, 190.0)),
            ((30.0, 60.0), (150.0, 110.0)),
            ((160.0, 152.0), (277.0, 190.0)),
            ((160.0, 106.0), (277.0, 144.0)),
            ((160.0, 60.0), (277.0, 98.0)),
        ],
        "five projected views split the right column into three equal bands"
    );
    let revision = drawing(&app).revision();
    let error =
        run_view(&mut app, &mut session, "BOTTOM", None).expect_err("a fifth side view is refused");
    let text = format!("{error}");
    assert!(text.contains("drawing.view_limit"), "{text}");
    assert!(
        text.contains("at most four projected side views per sheet"),
        "{text}"
    );
    assert_eq!(drawing(&app).revision(), revision, "refusals write nothing");
    let error = run_view(&mut app, &mut session, "STANDARD", None)
        .expect_err("STANDARD after extra views keeps the old limit");
    assert!(format!("{error}").contains("drawing.view_limit"), "{error}");
    assert_eq!(
        drawing(&app)
            .layout(layout_id)
            .expect("sheet")
            .viewports
            .len(),
        5
    );

    // Each appended view is its own undo step.
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo LEFT");
    let drawing_ref = drawing(&app);
    assert_eq!(
        drawing_ref
            .layout(layout_id)
            .expect("sheet")
            .viewports
            .len(),
        4
    );
    assert!(!drawing_ref.layers().any(|layer| layer.name == "VIEW_LEFT"));
    assert!(drawing_ref.layers().any(|layer| layer.name == "VIEW_ISO"));
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo ISO");
    let drawing_ref = drawing(&app);
    assert_eq!(
        drawing_ref
            .layout(layout_id)
            .expect("sheet")
            .viewports
            .len(),
        3
    );
    assert!(!drawing_ref.layers().any(|layer| layer.name == "VIEW_ISO"));
    assert!(drawing_ref.layers().any(|layer| layer.name == "VIEW_RIGHT"));
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo RIGHT");
    let drawing_ref = drawing(&app);
    assert_eq!(
        drawing_ref
            .layout(layout_id)
            .expect("sheet")
            .viewports
            .len(),
        2
    );
    assert!(!drawing_ref.layers().any(|layer| layer.name == "VIEW_RIGHT"));
    assert!(drawing_ref.layers().any(|layer| layer.name == "VIEW_FRONT"));
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo FRONT");
    let drawing_ref = drawing(&app);
    assert_eq!(
        drawing_ref
            .layout(layout_id)
            .expect("sheet")
            .viewports
            .len(),
        1
    );
    assert!(!drawing_ref
        .layers()
        .any(|layer| layer.name.starts_with("VIEW_")));
}

#[test]
fn second_view_is_selectable_for_model_items_and_smart_dim() {
    let (mut app, mut session) = right_view_app();
    let right_copy = copy_line_by_length(&app, "VIEW_RIGHT", 60.0);
    select_entity(&mut session, right_copy);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawModelItems,
        CommandPayload::None,
    )
    .expect("DRAWMODELITEMS through the selected right viewport");
    assert_eq!(
        outcome.objects.len(),
        8,
        "the right view dimensions the Y (60) and Z (20) model lines"
    );
    let texts = annotation_texts(&app);
    assert!(
        texts.contains(&"60.00".to_string()) && texts.contains(&"20.00".to_string()),
        "the right view measures its projected lines: {texts:?}"
    );
    assert!(
        !texts.contains(&"100.00".to_string()),
        "the selected right view must not fall back to the top view: {texts:?}"
    );
    assert_inside_viewport(&app, &session, &outcome, 2);

    let (mut app, mut session) = right_view_app();
    let right_copy = copy_line_by_length(&app, "VIEW_RIGHT", 60.0);
    select_entity(&mut session, right_copy);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawSmartDim,
        CommandPayload::None,
    )
    .expect("DRAWSMARTDIM on the right view copy");
    assert_eq!(outcome.objects.len(), 4, "one linear dimension row set");
    assert_eq!(outcome.diagnostics[0].code, "drawing.smart_dimension");
    assert!(
        outcome.diagnostics[0].message.contains("measured 60.00"),
        "{}",
        outcome.diagnostics[0].message
    );
    let texts = paper_texts(&app);
    assert!(
        texts.iter().any(|text| text == "60.00"),
        "the copy length is measured: {texts:?}"
    );
    assert_inside_viewport(&app, &session, &outcome, 2);
}

#[test]
fn rotate_on_a_later_side_view_rotates_only_that_layer() {
    let (mut app, mut session) = sheet_app(three_axis_lines());
    make_sheet(&mut app, &mut session);
    run_view(&mut app, &mut session, "FRONT", None).expect("DRAWVIEW FRONT");
    let layout_id = active_layout(&session);
    let before_top: Vec<_> = layer_entities(drawing(&app), "VIEW_TOP")
        .into_iter()
        .map(|entity| (entity.id, entity.geometry))
        .collect();
    let before_front: Vec<_> = layer_entities(drawing(&app), "VIEW_FRONT")
        .into_iter()
        .map(|entity| (entity.id, entity.geometry))
        .collect();

    let outcome =
        run_view(&mut app, &mut session, "RIGHT", Some(90.0)).expect("DRAWVIEW RIGHT ROTATE 90");
    assert_eq!(outcome.objects.len(), 2, "Y and Z line copies");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("VIEW_RIGHT rotated 90 deg about its projected bounds centre"),
        "{}",
        outcome.diagnostics[0].message
    );
    let drawing_ref = drawing(&app);
    let after_top: Vec<_> = layer_entities(drawing_ref, "VIEW_TOP")
        .into_iter()
        .map(|entity| (entity.id, entity.geometry))
        .collect();
    let after_front: Vec<_> = layer_entities(drawing_ref, "VIEW_FRONT")
        .into_iter()
        .map(|entity| (entity.id, entity.geometry))
        .collect();
    assert_eq!(before_top, after_top, "VIEW_TOP copies stay untouched");
    assert_eq!(
        before_front, after_front,
        "VIEW_FRONT copies stay untouched"
    );

    // RIGHT projects (x, y, z) to (y, z): the Y line copy is (-30,0)-(30,0),
    // the Z line copy is (0,0)-(0,20); their combined bounds centre is (0,10).
    // +90 deg about that centre gives the vertical (10,-20)-(10,40) and the
    // horizontal (-10,10)-(10,10).
    let right = layer_entities(drawing_ref, "VIEW_RIGHT");
    assert_eq!(right.len(), 2);
    // Identify by the rotated geometry instead of the pre-rotation length.
    let segments: Vec<_> = right
        .iter()
        .map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                let mut points = [(start.x, start.y), (end.x, end.y)];
                points.sort_by(|a, b| {
                    a.0.partial_cmp(&b.0)
                        .unwrap()
                        .then(a.1.partial_cmp(&b.1).unwrap())
                });
                points
            }
            other => panic!("expected line copy, got {other:?}"),
        })
        .collect();
    assert!(
        segments
            .iter()
            .any(|points| (points[0].0 - 10.0).abs() < 1e-9
                && (points[0].1 + 20.0).abs() < 1e-9
                && (points[1].0 - 10.0).abs() < 1e-9
                && (points[1].1 - 40.0).abs() < 1e-9),
        "the Y line copy is rotated: {segments:?}"
    );
    assert!(
        segments
            .iter()
            .any(|points| (points[0].0 + 10.0).abs() < 1e-9
                && (points[0].1 - 10.0).abs() < 1e-9
                && (points[1].0 - 10.0).abs() < 1e-9
                && (points[1].1 - 10.0).abs() < 1e-9),
        "the Z line copy is rotated: {segments:?}"
    );

    let right_layer = layer_id(&app, "VIEW_RIGHT");
    assert_eq!(
        app.drawing_view_rotations
            .get(&(DocumentId(1), layout_id, right_layer)),
        Some(&(90.0, (0.0, 10.0))),
        "the rotation record is keyed by the new copy layer"
    );
    assert_eq!(app.drawing_view_rotations.len(), 1);
    for name in ["VIEW_TOP", "VIEW_FRONT"] {
        let layer = layer_id(&app, name);
        assert!(
            !app.drawing_view_rotations
                .contains_key(&(DocumentId(1), layout_id, layer)),
            "{name} has no rotation record"
        );
    }

    let layout = drawing_ref.layout(layout_id).expect("sheet");
    assert_eq!(layout.viewports.len(), 3);
    let region = crate::app_drawing_sheet::layout_view_region(drawing_ref, layout_id);
    let clips = crate::app_drawing_sheet::projected_view_clips(region, 3);
    for (index, viewport) in layout.viewports.iter().enumerate() {
        assert_eq!(
            clip_bounds(&viewport.clip),
            clips[index],
            "viewport {index} uses its deterministic band"
        );
    }
    let expected = crate::app_drawing_view::fit_transform_scaled(
        point3(-10.0, -20.0, 0.0),
        point3(10.0, 40.0, 0.0),
        clips[2].0,
        clips[2].1,
        1.0,
    );
    assert_same_matrix(
        layout.viewports[2].model_to_paper.matrix,
        expected.matrix,
        "the new side viewport fits the rotated bounds",
    );
}

fn assert_same_matrix(matrix: [[f64; 4]; 4], expected: [[f64; 4]; 4], what: &str) {
    for (row, expected_row) in matrix.iter().zip(expected.iter()) {
        for (column, (got, want)) in row.iter().zip(expected_row.iter()).enumerate() {
            assert!(
                close(*got, *want),
                "{what}: column {column} got {got} vs {want}"
            );
        }
    }
}
