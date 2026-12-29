//! `DRAWVIEW` five-projected-view sheet: after the first `DRAWVIEW` creates
//! `VIEW_TOP` plus one side view, further directions append up to four side
//! views (`top + 4`, five paper viewports). The historical two-, three- and
//! four-view bands are unchanged; the five-view sheet splits the right column
//! into three equal bands with the A4 `8 mm` gutter. A fifth side view is
//! refused by `drawing.view_limit` with the new four-side wording. The fourth
//! side view still honours `SCALE`/`ROTATE`, existing views re-fit at their own
//! scale, and `STANDARD`/`SECTIONVIEW`/`DETAILVIEW` keep their old limits.

use super::view_curves_helpers::*;
use super::*;

/// One viewport band as `((min_x, min_y), (max_x, max_y))`.
type Band = ((f64, f64), (f64, f64));

fn run_view(
    app: &mut Application,
    session: &mut SessionState,
    direction: &str,
    scale: f64,
    rotate: Option<f64>,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::DrawView,
        CommandPayload::DrawingView(crate::DrawingViewInput {
            direction: direction.into(),
            scale,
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

fn clip_bounds(clip: &[cad_domain::Point3]) -> Band {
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

fn viewport_bands(app: &Application, layout: cad_domain::LayoutId) -> Vec<Band> {
    drawing(app)
        .layout(layout)
        .expect("sheet")
        .viewports
        .iter()
        .map(|viewport| clip_bounds(&viewport.clip))
        .collect()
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

/// The paper bounds of every copy row on one `VIEW_<direction>` layer. The
/// fixtures only hold LINE copies, so the bounds are their endpoints.
fn layer_bounds(app: &Application, name: &str) -> (Point3, Point3) {
    let mut min = Point3 {
        x: f64::INFINITY,
        y: f64::INFINITY,
        z: f64::INFINITY,
    };
    let mut max = Point3 {
        x: f64::NEG_INFINITY,
        y: f64::NEG_INFINITY,
        z: f64::NEG_INFINITY,
    };
    for entity in layer_entities(drawing(app), name) {
        let SemanticGeometry::Line { start, end } = &entity.geometry else {
            panic!("expected a LINE copy on {name}, got {:?}", entity.geometry);
        };
        for point in [start, end] {
            min.x = min.x.min(point.x);
            min.y = min.y.min(point.y);
            min.z = min.z.min(point.z);
            max.x = max.x.max(point.x);
            max.y = max.y.max(point.y);
            max.z = max.z.max(point.z);
        }
    }
    assert!(min.x.is_finite(), "{name} has no copy rows");
    (min, max)
}

fn expected_fit(app: &Application, name: &str, clip: Band, scale: f64) -> [[f64; 4]; 4] {
    let (min, max) = layer_bounds(app, name);
    crate::app_drawing_view::fit_transform_scaled(min, max, clip.0, clip.1, scale).matrix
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

/// `top + 4` side views (`FRONT/RIGHT/ISO/BACK`) on a three-axis line model.
fn five_view_app() -> (Application, SessionState) {
    let (mut app, mut session) = sheet_app(three_axis_lines());
    make_sheet(&mut app, &mut session);
    for direction in ["FRONT", "RIGHT", "ISO", "BACK"] {
        run_view(&mut app, &mut session, direction, 1.0, None)
            .unwrap_or_else(|error| panic!("DRAWVIEW {direction}: {error}"));
    }
    (app, session)
}

#[test]
fn five_projected_views_use_three_right_column_bands() {
    let (mut app, mut session) = sheet_app(three_axis_lines());
    make_sheet(&mut app, &mut session);
    let layout_id = active_layout(&session);

    // First call: the historical two-view sheet (top + the first side view on
    // the full-height right band).
    let front = run_view(&mut app, &mut session, "FRONT", 1.0, None).expect("DRAWVIEW FRONT");
    assert_eq!(front.diagnostics.len(), 1, "no body expansion diagnostics");
    assert_eq!(front.diagnostics[0].code, "drawing.view_created");
    assert_eq!(
        front.diagnostics[0].message,
        "DRAWVIEW: added top/front views on layers VIEW_TOP/VIEW_FRONT (4 copied rows); \
         the copies do not update with the model, and section/detail views are NOT IMPLEMENTED"
    );
    assert_eq!(front.objects.len(), 4);
    let top_count = layer_entities(drawing(&app), "VIEW_TOP").len();
    let front_count = layer_entities(drawing(&app), "VIEW_FRONT").len();
    assert_eq!((top_count, front_count), (2, 2));
    assert_eq!(
        viewport_bands(&app, layout_id),
        [
            ((30.0, 60.0), (150.0, 190.0)),
            ((160.0, 60.0), (277.0, 190.0)),
        ],
        "two-view layout is unchanged"
    );

    let right = run_view(&mut app, &mut session, "RIGHT", 1.0, None).expect("DRAWVIEW RIGHT");
    assert_eq!(right.diagnostics[0].code, "drawing.view_created");
    assert_eq!(right.objects.len(), 2);
    assert_eq!(
        right.diagnostics[0].message,
        "DRAWVIEW: added side view VIEW_RIGHT (2 copied rows); the copies do not update \
         with the model, and section/detail views are NOT IMPLEMENTED"
    );
    assert_eq!(
        viewport_bands(&app, layout_id),
        [
            ((30.0, 118.0), (150.0, 190.0)),
            ((30.0, 60.0), (150.0, 110.0)),
            ((160.0, 60.0), (277.0, 190.0)),
        ],
        "three-view layout is unchanged"
    );

    let iso = run_view(&mut app, &mut session, "ISO", 1.0, None).expect("DRAWVIEW ISO");
    assert_eq!(iso.objects.len(), 3);
    assert_eq!(
        viewport_bands(&app, layout_id),
        [
            ((30.0, 118.0), (150.0, 190.0)),
            ((30.0, 60.0), (150.0, 110.0)),
            ((160.0, 129.0), (277.0, 190.0)),
            ((160.0, 60.0), (277.0, 121.0)),
        ],
        "four-view layout is unchanged"
    );

    // Fourth side view: the right column splits into three equal bands with an
    // A4 8 mm gutter between neighbours.
    let back = run_view(&mut app, &mut session, "BACK", 1.0, None).expect("DRAWVIEW BACK");
    assert_eq!(back.diagnostics.len(), 1);
    assert_eq!(back.diagnostics[0].code, "drawing.view_created");
    assert_eq!(
        back.diagnostics[0].message,
        "DRAWVIEW: added side view VIEW_BACK (2 copied rows); the copies do not update \
         with the model, and section/detail views are NOT IMPLEMENTED"
    );
    assert_eq!(
        back.objects.len(),
        2,
        "the BACK call returns its own copy rows"
    );

    let drawing_ref = drawing(&app);
    let layout = drawing_ref.layout(layout_id).expect("sheet");
    assert_eq!(layout.viewports.len(), 5, "top + four side views");
    let bands = viewport_bands(&app, layout_id);
    assert_eq!(
        bands,
        [
            ((30.0, 118.0), (150.0, 190.0)),
            ((30.0, 60.0), (150.0, 110.0)),
            ((160.0, 152.0), (277.0, 190.0)),
            ((160.0, 106.0), (277.0, 144.0)),
            ((160.0, 60.0), (277.0, 98.0)),
        ],
        "five-view layout uses three equal right-column bands"
    );
    for (index, rect) in bands.iter().enumerate() {
        assert!(
            rect.0 .0 >= 0.0 && rect.0 .1 >= 0.0 && rect.1 .0 <= 297.0 && rect.1 .1 <= 210.0,
            "viewport {index} must stay inside the sheet: {rect:?}"
        );
        for other in bands.iter().skip(index + 1) {
            let overlap = rect.0 .0 < other.1 .0
                && other.0 .0 < rect.1 .0
                && rect.0 .1 < other.1 .1
                && other.0 .1 < rect.1 .1;
            assert!(!overlap, "viewports must not overlap: {rect:?} {other:?}");
        }
    }
    // 8 mm gutters between the three right-column bands.
    assert!(close(bands[2].0 .1 - bands[3].1 .1 - 8.0, 0.0));
    assert!(close(bands[3].0 .1 - bands[4].1 .1 - 8.0, 0.0));
    assert!(close(bands[2].1 .1 - bands[2].0 .1 - 38.0, 0.0));
    assert!(close(bands[3].1 .1 - bands[3].0 .1 - 38.0, 0.0));
    assert!(close(bands[4].1 .1 - bands[4].0 .1 - 38.0, 0.0));

    // `VIEW_TOP` exists once and never grows; each side layer keeps its copies.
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
        "later DRAWVIEW calls never write another top copy"
    );
    let side_layers = ["VIEW_FRONT", "VIEW_RIGHT", "VIEW_ISO", "VIEW_BACK"];
    for name in side_layers {
        assert_eq!(
            drawing_ref
                .layers()
                .filter(|layer| layer.name == name)
                .count(),
            1,
            "{name} exists once"
        );
        assert!(
            !layer_entities(drawing_ref, name).is_empty(),
            "{name} has copies"
        );
    }
    assert_eq!(layer_entities(drawing_ref, "VIEW_FRONT").len(), front_count);
    assert_eq!(
        layer_entities(drawing_ref, "VIEW_ISO").len(),
        iso.objects.len()
    );
    assert_eq!(
        layer_entities(drawing_ref, "VIEW_BACK").len(),
        back.objects.len()
    );
    // The returned object ids are the copy rows of the new layer.
    let back_layer = layer_id(&app, "VIEW_BACK");
    for object in &back.objects {
        let entity = drawing_ref
            .entity(EntityId(object.0))
            .expect("written entity exists");
        assert_eq!(entity.layer, back_layer);
        assert_eq!(entity.space, SpaceId::Model);
    }

    // Each viewport leaves exactly its own copy layer unfrozen; the other four
    // copy layers and the model layer are frozen.
    let names = [
        "VIEW_TOP",
        "VIEW_FRONT",
        "VIEW_RIGHT",
        "VIEW_ISO",
        "VIEW_BACK",
    ];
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
}

#[test]
fn fifth_side_view_is_refused_with_new_limit_and_writes_nothing() {
    let (mut app, mut session) = five_view_app();
    let layout_id = active_layout(&session);
    let revision = drawing(&app).revision();
    let error = run_view(&mut app, &mut session, "LEFT", 1.0, None)
        .expect_err("a fifth side view is refused");
    let text = format!("{error}");
    assert!(text.contains("drawing.view_limit"), "{text}");
    assert!(
        text.contains("this build supports at most four projected side views per sheet"),
        "{text}"
    );
    assert!(
        !text.contains("at most three projected side views"),
        "the old three-side wording must be gone: {text}"
    );
    assert_eq!(
        drawing(&app).revision(),
        revision,
        "the refusal writes nothing"
    );
    assert!(!drawing(&app)
        .layers()
        .any(|layer| layer.name == "VIEW_LEFT"));
    assert_eq!(
        drawing(&app)
            .layout(layout_id)
            .expect("sheet")
            .viewports
            .len(),
        5,
        "the refused view adds no viewport"
    );
}

#[test]
fn repeated_directions_stay_view_exists_across_five_views() {
    let (mut app, mut session) = sheet_app(box_wireframe());
    make_sheet(&mut app, &mut session);
    let layout_id = active_layout(&session);
    for direction in ["FRONT", "RIGHT", "ISO"] {
        run_view(&mut app, &mut session, direction, 1.0, None)
            .unwrap_or_else(|error| panic!("DRAWVIEW {direction}: {error}"));
    }
    let revision = drawing(&app).revision();
    let error =
        run_view(&mut app, &mut session, "RIGHT", 1.0, None).expect_err("duplicate at four views");
    assert!(
        format!("{error}").contains("drawing.view_exists"),
        "{error}"
    );
    assert_eq!(drawing(&app).revision(), revision, "refusals write nothing");

    run_view(&mut app, &mut session, "BACK", 1.0, None).expect("fifth viewport");
    let revision = drawing(&app).revision();
    let top_count = layer_entities(drawing(&app), "VIEW_TOP").len();
    // Duplicate detection runs before the limit check, so even at five
    // viewports a repeated direction stays `drawing.view_exists`.
    let error =
        run_view(&mut app, &mut session, "ISO", 1.0, None).expect_err("duplicate at five views");
    assert!(
        format!("{error}").contains("drawing.view_exists"),
        "{error}"
    );
    assert_eq!(drawing(&app).revision(), revision, "refusals write nothing");
    assert_eq!(layer_entities(drawing(&app), "VIEW_TOP").len(), top_count);
    assert_eq!(
        drawing(&app)
            .layout(layout_id)
            .expect("sheet")
            .viewports
            .len(),
        5
    );
}

#[test]
fn fourth_side_view_scale_and_rotate_fit_the_three_band_column() {
    let (mut app, mut session) = sheet_app(three_axis_lines());
    make_sheet(&mut app, &mut session);
    let layout_id = active_layout(&session);
    run_view(&mut app, &mut session, "FRONT", 1.0, None).expect("DRAWVIEW FRONT");
    run_view(&mut app, &mut session, "RIGHT", 2.0, None).expect("DRAWVIEW RIGHT SCALE 2");
    run_view(&mut app, &mut session, "ISO", 1.0, None).expect("DRAWVIEW ISO");
    let outcome = run_view(&mut app, &mut session, "BACK", 2.0, Some(90.0))
        .expect("DRAWVIEW BACK SCALE 2 ROTATE 90");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("VIEW_BACK rotated 90 deg about its projected bounds centre"),
        "{}",
        outcome.diagnostics[0].message
    );

    let drawing_ref = drawing(&app);
    let layout = drawing_ref.layout(layout_id).expect("sheet");
    assert_eq!(layout.viewports.len(), 5);
    let bands = viewport_bands(&app, layout_id);
    let clips = crate::app_drawing_sheet::projected_view_clips(
        crate::app_drawing_sheet::layout_view_region(drawing_ref, layout_id),
        5,
    );
    assert_eq!(bands, clips.to_vec(), "five viewports use the five bands");

    // BACK copies before rotation: the X line is (-50,10)-(50,10), the Z line
    // is (0,0)-(0,20), bounds centre (0,10). A +90 deg in-paper rotation gives
    // the vertical (0,-40)-(0,60) and the horizontal (-10,10)-(10,10), bounds
    // (-10,-40)-(10,60).
    let back = layer_entities(drawing_ref, "VIEW_BACK");
    assert_eq!(back.len(), 2, "X and Z line copies");
    let segments: Vec<_> = back
        .iter()
        .map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => [(start.x, start.y), (end.x, end.y)],
            other => panic!("expected line copy, got {other:?}"),
        })
        .collect();
    let has_segment = |a: (f64, f64), b: (f64, f64)| {
        segments.iter().any(|points| {
            let close =
                |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).abs() < 1e-9 && (p.1 - q.1).abs() < 1e-9;
            (close(points[0], a) && close(points[1], b))
                || (close(points[0], b) && close(points[1], a))
        })
    };
    assert!(
        has_segment((0.0, -40.0), (0.0, 60.0)),
        "the X line copy is rotated: {segments:?}"
    );
    assert!(
        has_segment((-10.0, 10.0), (10.0, 10.0)),
        "the Z line copy is rotated: {segments:?}"
    );
    // The new viewport fits the rotated bounds at SCALE 2.
    assert_same_matrix(
        layout.viewports[4].model_to_paper.matrix,
        crate::app_drawing_view::fit_transform_scaled(
            point3(-10.0, -40.0, 0.0),
            point3(10.0, 60.0, 0.0),
            clips[4].0,
            clips[4].1,
            2.0,
        )
        .matrix,
        "the fourth side viewport fits the rotated bounds at its own scale",
    );
    // The rotation record is keyed by the new copy layer.
    let back_layer = layer_id(&app, "VIEW_BACK");
    assert_eq!(
        app.drawing_view_rotations
            .get(&(DocumentId(1), layout_id, back_layer)),
        Some(&(90.0, (0.0, 10.0))),
        "the rotation record is keyed by the new copy layer"
    );
    assert_eq!(app.drawing_view_rotations.len(), 1);

    // Existing projected viewports re-fit into the new bands at their own
    // scale: FRONT 1, RIGHT 2, ISO 1, and the unchanged top view.
    let expected_scales = [
        ("VIEW_TOP", 1.0),
        ("VIEW_FRONT", 1.0),
        ("VIEW_RIGHT", 2.0),
        ("VIEW_ISO", 1.0),
    ];
    for (index, (name, scale)) in expected_scales.iter().enumerate() {
        assert_same_matrix(
            layout.viewports[index].model_to_paper.matrix,
            expected_fit(&app, name, clips[index], *scale),
            &format!("viewport {index} ({name}) re-fits at scale {scale}"),
        );
    }
    // The RIGHT view's scale 2 survives both the ISO and BACK re-fits.
    let right_fit_scale_one = crate::app_drawing_view::fit_transform_scaled(
        layer_bounds(&app, "VIEW_RIGHT").0,
        layer_bounds(&app, "VIEW_RIGHT").1,
        clips[2].0,
        clips[2].1,
        1.0,
    );
    assert!(
        layout.viewports[2].model_to_paper.matrix[0][0] < right_fit_scale_one.matrix[0][0] - 1e-9,
        "a 2x scaled view stores a smaller paper-to-model diagonal"
    );
}

#[test]
fn undo_unwinds_five_views_one_step_at_a_time() {
    let (mut app, mut session) = five_view_app();
    let layout_id = active_layout(&session);
    let top_count = layer_entities(drawing(&app), "VIEW_TOP").len();

    let steps: [(&str, usize, Vec<Band>); 4] = [
        (
            "VIEW_BACK",
            4,
            vec![
                ((30.0, 118.0), (150.0, 190.0)),
                ((30.0, 60.0), (150.0, 110.0)),
                ((160.0, 129.0), (277.0, 190.0)),
                ((160.0, 60.0), (277.0, 121.0)),
            ],
        ),
        (
            "VIEW_ISO",
            3,
            vec![
                ((30.0, 118.0), (150.0, 190.0)),
                ((30.0, 60.0), (150.0, 110.0)),
                ((160.0, 60.0), (277.0, 190.0)),
            ],
        ),
        (
            "VIEW_RIGHT",
            2,
            vec![
                ((30.0, 60.0), (150.0, 190.0)),
                ((160.0, 60.0), (277.0, 190.0)),
            ],
        ),
        ("VIEW_FRONT", 1, vec![((30.0, 60.0), (277.0, 190.0))]),
    ];
    for (removed, viewports, bands) in steps {
        run(
            &mut app,
            &mut session,
            CommandId::Undo,
            CommandPayload::None,
        )
        .unwrap_or_else(|error| panic!("undo {removed}: {error}"));
        let drawing_ref = drawing(&app);
        assert_eq!(
            drawing_ref
                .layout(layout_id)
                .expect("sheet")
                .viewports
                .len(),
            viewports,
            "undo {removed}"
        );
        assert!(
            !drawing_ref.layers().any(|layer| layer.name == removed),
            "undo {removed} drops its copy layer"
        );
        if removed != "VIEW_FRONT" {
            assert_eq!(
                layer_entities(drawing_ref, "VIEW_TOP").len(),
                top_count,
                "undo {removed} leaves the top copies"
            );
        }
        assert_eq!(
            viewport_bands(&app, layout_id),
            bands,
            "undo {removed} restores the earlier bands"
        );
    }
    assert!(!drawing(&app)
        .layers()
        .any(|layer| layer.name.starts_with("VIEW_")));
}

#[test]
fn limits_after_five_views_and_standard_keep_old_refusals() {
    let (mut app, mut session) = five_view_app();
    let layout_id = active_layout(&session);
    let revision = drawing(&app).revision();
    let error = run_view(&mut app, &mut session, "STANDARD", 1.0, None)
        .expect_err("STANDARD after five views keeps the old limit");
    let text = format!("{error}");
    assert!(text.contains("drawing.view_limit"), "{text}");
    assert!(
        text.contains("this build supports one projected side view per sheet"),
        "{text}"
    );

    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::SectionView,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::SectionView(crate::SectionViewInput {
                    start: [-60.0, -40.0],
                    end: [60.0, 40.0],
                    hatch_angle_deg: None,
                    hatch_scale: None,
                    view_scale: None,
                    pattern: None,
                }),
            },
        )
        .expect_err("SECTIONVIEW limit unchanged");
    let text = format!("{error}");
    assert!(text.contains("drawing.section_limit"), "{text}");

    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::DetailView,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::DetailView(crate::DetailViewInput::Circle {
                    center: [0.0, 0.0],
                    radius: 18.0,
                    scale: None,
                }),
            },
        )
        .expect_err("DETAILVIEW limit unchanged");
    let text = format!("{error}");
    assert!(text.contains("drawing.detail_limit"), "{text}");

    let drawing_ref = drawing(&app);
    assert_eq!(
        drawing_ref.revision(),
        revision,
        "the refusals write nothing"
    );
    assert!(!drawing_ref
        .layers()
        .any(|layer| layer.name.starts_with("SECTION_")));
    assert!(!drawing_ref
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_")));
    assert_eq!(
        drawing_ref
            .layout(layout_id)
            .expect("sheet")
            .viewports
            .len(),
        5
    );
}
