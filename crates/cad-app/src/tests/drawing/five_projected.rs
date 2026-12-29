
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
