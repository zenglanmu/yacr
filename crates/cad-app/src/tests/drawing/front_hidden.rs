
fn box_mesh() -> Mesh {
    let mut mesh = Mesh::default();
    for z in [0.0, 10.0] {
        for (x, y) in [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)] {
            mesh.vertices.push(point3(x, y, z));
        }
    }
    mesh.triangles = vec![
        [0, 2, 1],
        [0, 3, 2],
        [4, 5, 6],
        [4, 6, 7],
        [0, 4, 7],
        [0, 7, 3],
        [1, 2, 6],
        [1, 6, 5],
        [0, 1, 5],
        [0, 5, 4],
        [3, 7, 6],
        [3, 6, 2],
    ];
    mesh
}

fn box_mesh_entity(id: u128) -> DbEntity {
    entity(id, "AcDbEntity", SemanticGeometry::Mesh(box_mesh()), 1)
}

/// A copyable point keeps `VIEW_TOP` non-empty without contributing any HLR
/// edge or triangle (Points are not collected by `app_make2d::geom`).
fn marker_point(id: u128) -> DbEntity {
    entity(
        id,
        "AcDbEntity",
        SemanticGeometry::Point(point3(50.0, 50.0, 0.0)),
        2,
    )
}

fn hidden_fixture() -> Vec<DbEntity> {
    vec![box_mesh_entity(10), marker_point(20)]
}

fn hidden_input(direction: &str, scale: f64, rotate: Option<f64>) -> CommandPayload {
    CommandPayload::DrawingView(crate::DrawingViewInput {
        direction: direction.into(),
        scale,
        rotate,
        hidden: true,
    })
}

fn plain_input(direction: &str, scale: f64) -> CommandPayload {
    CommandPayload::DrawingView(crate::DrawingViewInput {
        direction: direction.into(),
        scale,
        rotate: None,
        hidden: false,
    })
}

fn run_hidden(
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
        hidden_input(direction, scale, rotate),
    )
}

fn run_plain(
    app: &mut Application,
    session: &mut SessionState,
    direction: &str,
    scale: f64,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::DrawView,
        plain_input(direction, scale),
    )
}

fn layer_id(app: &Application, name: &str) -> LayerId {
    drawing(app)
        .layers()
        .find(|layer| layer.name == name)
        .unwrap_or_else(|| panic!("missing layer {name}"))
        .id
}

fn layer_named(app: &Application, name: &str) -> bool {
    drawing(app).layers().any(|layer| layer.name == name)
}

fn active_layout(app: &Application) -> LayoutId {
    drawing(app).layouts().next().expect("sheet").id
}

fn sheet(app: &Application) -> cad_db::Layout {
    drawing(app)
        .layout(active_layout(app))
        .expect("layout")
        .clone()
}

fn frozen(viewport: &cad_db::PaperViewport, layer: LayerId) -> bool {
    viewport
        .layer_overrides
        .get(&layer)
        .copied()
        .unwrap_or(false)
}

fn clip_bounds(clip: &[Point3]) -> ((f64, f64), (f64, f64)) {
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

fn line_bounds(entities: &[DbEntity]) -> ((f64, f64), (f64, f64)) {
    let (min, max) = crate::app_drawing_view::bounds_of(entities).expect("line bounds");
    ((min.x, min.y), (max.x, max.y))
}

fn assert_bounds(entities: &[DbEntity], expected: ((f64, f64), (f64, f64)), what: &str) {
    let got = line_bounds(entities);
    assert!(
        close(got.0 .0, expected.0 .0)
            && close(got.0 .1, expected.0 .1)
            && close(got.1 .0, expected.1 .0)
            && close(got.1 .1, expected.1 .1),
        "{what}: got {got:?}, want {expected:?}"
    );
}

fn assert_flat_lines(entities: &[DbEntity], expected: usize, what: &str) {
    assert_eq!(entities.len(), expected, "{what}: row count");
    for entity in entities {
        let SemanticGeometry::Line { start, end } = &entity.geometry else {
            panic!("{what}: expected LINE, got {:?}", entity.geometry);
        };
        assert!(close(start.z, 0.0) && close(end.z, 0.0), "{what}: flat z");
        assert_eq!(entity.object.revision, Revision(0), "{what}: copy revision");
    }
}

fn assert_zero_write(app: &Application, revision: Revision, viewports: usize, layers: usize) {
    assert_eq!(drawing(app).revision(), revision, "refusal writes nothing");
    assert_eq!(sheet(app).viewports.len(), viewports, "viewport count");
    assert_eq!(drawing(app).layers().count(), layers, "layer count");
}

fn diagnostic<'a>(outcome: &'a CommandOutcome, code: &str) -> &'a Diagnostic {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == code)
        .unwrap_or_else(|| panic!("missing diagnostic {code}: {:?}", outcome.diagnostics))
}

#[test]
fn front_hidden_creates_visible_and_hidden_layers_with_paired_overrides() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    let revision_before = drawing(&app).revision();
    let layers_before = drawing(&app).layers().count();
    let outcome = run_hidden(&mut app, &mut session, "FRONT", 1.0, None).expect("FRONT HIDDEN");
    assert_eq!(drawing(&app).revision(), Revision(revision_before.0 + 1));
    assert_eq!(drawing(&app).layers().count(), layers_before + 3);
    let hidden_diag = diagnostic(&outcome, "drawing.view_hidden_created");
    assert!(hidden_diag.message.contains("DRAWVIEW FRONT HIDDEN"));
    assert!(hidden_diag.message.contains("4 visible + 4 hidden rows"));
    assert!(hidden_diag.message.contains("VIEW_FRONT/VIEW_HIDDEN_FRONT"));
    assert!(
        !outcome
            .diagnostics
            .iter()
            .any(|d| d.code == "drawing.view_created"),
        "the hidden view reports its own diagnostic code"
    );

    assert!(layer_named(&app, "VIEW_TOP"));
    assert!(layer_named(&app, "VIEW_FRONT"));
    assert!(layer_named(&app, "VIEW_HIDDEN_FRONT"));
    let hidden_layer = layer_id(&app, "VIEW_HIDDEN_FRONT");
    let dashed: Vec<&cad_db::LineType> = drawing(&app)
        .linetypes()
        .filter(|linetype| linetype.name.eq_ignore_ascii_case("DASHED"))
        .collect();
    assert_eq!(
        dashed.len(),
        1,
        "the hidden view creates one DASHED linetype row"
    );
    assert_eq!(dashed[0].name, "DASHED");
    assert_eq!(dashed[0].pattern.elements, vec![0.5, -0.25]);
    assert_eq!(dashed[0].pattern.cycle, 0.75);
    assert!(
        !dashed[0].complex,
        "the created row is a simple dash pattern"
    );
    assert_eq!(
        drawing(&app).layer_attributes(hidden_layer).linetype,
        "DASHED",
        "the hidden layer references the DASHED row created in the same transaction"
    );
    let visible_layer = layer_id(&app, "VIEW_FRONT");
    assert_eq!(
        drawing(&app).layer_attributes(visible_layer).linetype,
        "Continuous",
        "the visible layer keeps the drawing default"
    );

    let top = layer_entities(drawing(&app), "VIEW_TOP");
    assert_eq!(top.len(), 1, "top projection still copies the point source");
    assert!(matches!(top[0].geometry, SemanticGeometry::Point(_)));
    let visible = layer_entities(drawing(&app), "VIEW_FRONT");
    let hidden = layer_entities(drawing(&app), "VIEW_HIDDEN_FRONT");
    assert_flat_lines(&visible, 4, "VIEW_FRONT");
    assert_flat_lines(&hidden, 4, "VIEW_HIDDEN_FRONT");
    assert_bounds(&visible, ((0.0, 0.0), (10.0, 10.0)), "visible FRONT bounds");
    assert_bounds(&hidden, ((0.0, 0.0), (10.0, 10.0)), "hidden FRONT bounds");
    let visible_orders: Vec<i64> = visible.iter().map(|entity| entity.draw_order).collect();
    let hidden_orders: Vec<i64> = hidden.iter().map(|entity| entity.draw_order).collect();
    assert_eq!(visible_orders, vec![1000, 1001, 1002, 1003]);
    assert_eq!(hidden_orders, vec![900, 901, 902, 903]);
    assert_eq!(outcome.objects.len(), 1 + 4 + 4);

    let layout = sheet(&app);
    assert_eq!(layout.viewports.len(), 2);
    let top_id = layer_id(&app, "VIEW_TOP");
    let front_id = layer_id(&app, "VIEW_FRONT");
    let top_vp = &layout.viewports[0];
    assert!(!frozen(top_vp, top_id), "top viewport shows VIEW_TOP");
    assert!(frozen(top_vp, front_id), "top viewport freezes VIEW_FRONT");
    assert!(
        frozen(top_vp, hidden_layer),
        "top viewport freezes VIEW_HIDDEN_FRONT"
    );
    let front_vp = &layout.viewports[1];
    assert!(
        !frozen(front_vp, front_id),
        "front viewport shows VIEW_FRONT"
    );
    assert!(
        !frozen(front_vp, hidden_layer),
        "front viewport shows VIEW_HIDDEN_FRONT"
    );
    assert!(frozen(front_vp, top_id), "front viewport freezes VIEW_TOP");

    // One undo removes the whole hidden view; redo restores it exactly.
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(!layer_named(&app, "VIEW_FRONT"));
    assert!(!layer_named(&app, "VIEW_HIDDEN_FRONT"));
    assert_eq!(sheet(&app).viewports.len(), 1);
    assert!(
        drawing(&app)
            .linetypes()
            .all(|linetype| !linetype.name.eq_ignore_ascii_case("DASHED")),
        "one undo also removes the DASHED row created in the same step"
    );
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_eq!(layer_entities(drawing(&app), "VIEW_FRONT").len(), 4);
    assert_eq!(layer_entities(drawing(&app), "VIEW_HIDDEN_FRONT").len(), 4);
    assert_eq!(sheet(&app).viewports.len(), 2);
    let restored: Vec<&cad_db::LineType> = drawing(&app)
        .linetypes()
        .filter(|linetype| linetype.name.eq_ignore_ascii_case("DASHED"))
        .collect();
    assert_eq!(restored.len(), 1, "redo restores the DASHED row");
    assert_eq!(restored[0].pattern.elements, vec![0.5, -0.25]);
    assert_eq!(
        drawing(&app)
            .layer_attributes(layer_id(&app, "VIEW_HIDDEN_FRONT"))
            .linetype,
        "DASHED",
        "redo restores the hidden layer's linetype reference"
    );
}

#[test]
fn drawview_front_without_hidden_keeps_the_historical_copy_rows_and_diagnostic() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    let outcome = run_plain(&mut app, &mut session, "FRONT", 1.0).expect("DRAWVIEW FRONT");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_created");
    assert_eq!(
        outcome.diagnostics[0].message,
        "DRAWVIEW: added top/front views on layers VIEW_TOP/VIEW_FRONT (2 copied rows); the \
         copies do not update with the model, and section/detail views are NOT IMPLEMENTED"
    );
    assert!(!layer_named(&app, "VIEW_HIDDEN_FRONT"));
    assert!(!layer_named(&app, "VIEW_HIDDEN_BACK"));
    assert!(
        drawing(&app)
            .linetypes()
            .all(|linetype| !linetype.name.eq_ignore_ascii_case("DASHED")),
        "a plain DRAWVIEW never creates a DASHED linetype row"
    );
    let top = layer_entities(drawing(&app), "VIEW_TOP");
    let front = layer_entities(drawing(&app), "VIEW_FRONT");
    assert_eq!(top.len(), 1);
    assert_eq!(front.len(), 1);
    assert!(matches!(front[0].geometry, SemanticGeometry::Point(_)));
    let sheet = sheet(&app);
    assert_eq!(sheet.viewports.len(), 2);
    let top_id = layer_id(&app, "VIEW_TOP");
    let front_id = layer_id(&app, "VIEW_FRONT");
    assert!(!frozen(&sheet.viewports[0], top_id));
    assert!(frozen(&sheet.viewports[0], front_id));
    assert!(frozen(&sheet.viewports[1], top_id));
    assert!(!frozen(&sheet.viewports[1], front_id));
}

#[test]
fn appending_a_hidden_view_refits_the_old_viewports_and_freezes_the_new_layers() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    run_plain(&mut app, &mut session, "FRONT", 1.0).expect("plain FRONT");
    let outcome = run_hidden(&mut app, &mut session, "RIGHT", 1.0, None).expect("RIGHT HIDDEN");
    let hidden_diag = diagnostic(&outcome, "drawing.view_hidden_created");
    assert!(hidden_diag.message.contains("DRAWVIEW RIGHT HIDDEN"));
    assert!(hidden_diag.message.contains("4 visible + 4 hidden rows"));
    assert!(hidden_diag.message.contains("VIEW_RIGHT/VIEW_HIDDEN_RIGHT"));
    assert!(layer_named(&app, "VIEW_RIGHT"));
    assert!(layer_named(&app, "VIEW_HIDDEN_RIGHT"));
    let right_hidden_linetype_layer = layer_id(&app, "VIEW_HIDDEN_RIGHT");
    let right_plain_layer = layer_id(&app, "VIEW_RIGHT");
    let dashed: Vec<&cad_db::LineType> = drawing(&app)
        .linetypes()
        .filter(|linetype| linetype.name.eq_ignore_ascii_case("DASHED"))
        .collect();
    assert_eq!(dashed.len(), 1, "the hidden view creates one DASHED row");
    assert_eq!(
        drawing(&app)
            .layer_attributes(right_hidden_linetype_layer)
            .linetype,
        "DASHED",
        "the hidden layer references the created DASHED row"
    );
    assert_eq!(
        drawing(&app).layer_attributes(right_plain_layer).linetype,
        "Continuous",
        "the earlier plain DRAWVIEW layer stays Continuous"
    );
    assert_eq!(layer_entities(drawing(&app), "VIEW_RIGHT").len(), 4);
    assert_eq!(layer_entities(drawing(&app), "VIEW_HIDDEN_RIGHT").len(), 4);

    let sheet = sheet(&app);
    assert_eq!(sheet.viewports.len(), 3);
    let region = crate::app_drawing_sheet::layout_view_region(drawing(&app), active_layout(&app));
    let clips = crate::app_drawing_sheet::projected_view_clips(region, 3);
    for (viewport, clip) in sheet.viewports.iter().zip(clips.iter()) {
        assert_eq!(clip_bounds(&viewport.clip), *clip, "band clip");
    }
    let top_id = layer_id(&app, "VIEW_TOP");
    let front_id = layer_id(&app, "VIEW_FRONT");
    let right_id = layer_id(&app, "VIEW_RIGHT");
    let right_hidden = layer_id(&app, "VIEW_HIDDEN_RIGHT");
    assert!(!frozen(&sheet.viewports[0], top_id));
    assert!(frozen(&sheet.viewports[0], front_id));
    assert!(frozen(&sheet.viewports[0], right_id));
    assert!(frozen(&sheet.viewports[0], right_hidden));
    assert!(!frozen(&sheet.viewports[1], front_id));
    assert!(frozen(&sheet.viewports[1], top_id));
    assert!(frozen(&sheet.viewports[1], right_id));
    assert!(frozen(&sheet.viewports[1], right_hidden));
    assert!(!frozen(&sheet.viewports[2], right_id));
    assert!(!frozen(&sheet.viewports[2], right_hidden));
    assert!(frozen(&sheet.viewports[2], top_id));
    assert!(frozen(&sheet.viewports[2], front_id));
}

#[test]
fn appending_a_plain_view_after_a_hidden_view_keeps_both_pairs_visible() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    run_hidden(&mut app, &mut session, "FRONT", 1.0, None).expect("FRONT HIDDEN");
    let outcome = run_plain(&mut app, &mut session, "RIGHT", 1.0).expect("plain RIGHT");
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_created");
    assert!(outcome.diagnostics[0].message.contains("VIEW_RIGHT"));
    assert!(!layer_named(&app, "VIEW_HIDDEN_RIGHT"));
    assert_eq!(layer_entities(drawing(&app), "VIEW_RIGHT").len(), 1);
    let sheet = sheet(&app);
    assert_eq!(sheet.viewports.len(), 3);
    let top_id = layer_id(&app, "VIEW_TOP");
    let front_id = layer_id(&app, "VIEW_FRONT");
    let front_hidden = layer_id(&app, "VIEW_HIDDEN_FRONT");
    let right_id = layer_id(&app, "VIEW_RIGHT");
    assert!(!frozen(&sheet.viewports[1], front_id));
    assert!(!frozen(&sheet.viewports[1], front_hidden));
    assert!(frozen(&sheet.viewports[1], right_id));
    assert!(frozen(&sheet.viewports[2], top_id));
    assert!(frozen(&sheet.viewports[2], front_id));
    assert!(frozen(&sheet.viewports[2], front_hidden));
    assert!(!frozen(&sheet.viewports[2], right_id));
}
