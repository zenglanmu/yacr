
fn line_entity(id: u128, a: (f64, f64), b: (f64, f64)) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Line {
            start: point(a.0, a.1),
            end: point(b.0, b.1),
        },
        id as i64,
    )
}

fn detail_builder() -> DrawingDatabaseBuilder {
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
        b.insert_entity(line_entity(id, a, c)).unwrap();
    }
    b
}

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

fn section_builder() -> DrawingDatabaseBuilder {
    let mut b = detail_builder();
    b.insert_entity(box_body(10)).unwrap();
    b
}

fn detail_app() -> (Application, SessionState) {
    let (app, session, _) = app_from_builder(detail_builder());
    (app, session)
}

fn section_app() -> (Application, SessionState) {
    let (app, session, _) = app_from_builder(section_builder());
    (app, session)
}

fn run(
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
    payload: CommandPayload,
) -> CommandOutcome {
    run(app, session, id, payload).expect("command")
}

fn make_drawing(app: &mut Application, session: &mut SessionState) {
    let outcome = execute(app, session, CommandId::MakeDrawing, CommandPayload::None);
    assert_eq!(outcome.diagnostics[0].code, "drawing.sheet_created");
}

fn create_layer(app: &mut Application, session: &mut SessionState, name: &str) -> LayerId {
    let outcome = execute(
        app,
        session,
        CommandId::CreateLayer,
        CommandPayload::CreateLayer(name.into()),
    );
    assert_eq!(outcome.diagnostics[0].code, "drawing.layer_created");
    current_drawing(app)
        .layers()
        .find(|layer| layer.name == name)
        .unwrap_or_else(|| panic!("layer {name}"))
        .id
}

fn rename_layer(app: &mut Application, session: &mut SessionState, from: &str, to: &str) {
    let outcome = execute(
        app,
        session,
        CommandId::RenameLayer,
        CommandPayload::RenameLayer {
            layer: from.into(),
            name: to.into(),
        },
    );
    assert!(!outcome.diagnostics.is_empty());
}

fn detail_circle(
    app: &mut Application,
    session: &mut SessionState,
    cx: f64,
    cy: f64,
    radius: f64,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::DetailView,
        CommandPayload::DetailView(crate::DetailViewInput::Circle {
            center: [cx, cy],
            radius,
            scale: None,
        }),
    )
}

fn detail_rect(
    app: &mut Application,
    session: &mut SessionState,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::DetailView,
        CommandPayload::DetailView(crate::DetailViewInput::Rect {
            min: [x1, y1],
            max: [x2, y2],
            scale: None,
        }),
    )
}

fn cut_middle(app: &mut Application, session: &mut SessionState) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::SectionView,
        CommandPayload::SectionView(crate::SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: None,
            hatch_scale: None,
            view_scale: None,
            pattern: None,
        }),
    )
}

fn current_drawing(app: &Application) -> DrawingDatabase {
    (*app.workspace.documents[&DocumentId(1)].drawing).clone()
}

fn sheet_id(app: &Application) -> LayoutId {
    current_drawing(app).layouts().next().expect("sheet").id
}

fn layout_by_name(app: &Application, name: &str) -> LayoutId {
    current_drawing(app)
        .layouts()
        .find(|layout| layout.name == name)
        .unwrap_or_else(|| panic!("layout {name}"))
        .id
}

fn paper_texts(drawing: &DrawingDatabase, layout_id: LayoutId) -> Vec<(String, LayerId)> {
    drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout_id))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some((text.clone(), entity.layer)),
            _ => None,
        })
        .collect()
}

fn detail_labels(drawing: &DrawingDatabase, layout_id: LayoutId) -> Vec<String> {
    let mut labels: Vec<String> = paper_texts(drawing, layout_id)
        .into_iter()
        .filter(|(_, layer)| *layer == LayerId(0))
        .map(|(text, _)| text)
        .filter(|text| text.starts_with("DETAIL "))
        .collect();
    labels.sort();
    labels
}

fn marker_labels(drawing: &DrawingDatabase, layout_id: LayoutId) -> Vec<String> {
    let mark_layers: Vec<LayerId> = drawing
        .layers()
        .filter(|layer| layer.name.starts_with("DETAILMARK_"))
        .map(|layer| layer.id)
        .collect();
    let mut labels: Vec<String> = paper_texts(drawing, layout_id)
        .into_iter()
        .filter(|(_, layer)| mark_layers.contains(layer))
        .map(|(text, _)| text)
        .collect();
    labels.sort();
    labels
}

fn section_labels(drawing: &DrawingDatabase, layout_id: LayoutId) -> Vec<String> {
    let mut labels: Vec<String> = drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout_id))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } if text.starts_with("SECTION ") => {
                Some(text.clone())
            }
            _ => None,
        })
        .collect();
    labels.sort();
    labels
}

fn cutmark_labels(drawing: &DrawingDatabase, layout_id: LayoutId) -> Vec<(String, i64)> {
    let mark_layers: Vec<LayerId> = drawing
        .layers()
        .filter(|layer| layer.name.starts_with("CUTMARK_"))
        .map(|layer| layer.id)
        .collect();
    let mut labels: Vec<(String, i64)> = drawing
        .entities()
        .filter(|entity| {
            entity.space == SpaceId::Paper(layout_id) && mark_layers.contains(&entity.layer)
        })
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some((text.clone(), entity.draw_order)),
            _ => None,
        })
        .collect();
    labels.sort_by_key(|(_, order)| *order);
    labels
}

#[test]
fn visible_user_detail_layers_do_not_consume_the_next_detail_letter() {
    let (mut app, mut session) = detail_app();
    make_drawing(&mut app, &mut session);
    let user_99 = create_layer(&mut app, &mut session, "DETAIL_99");
    let layout_id = sheet_id(&app);
    {
        let drawing = current_drawing(&app);
        let layer = drawing.layer(user_99).expect("user layer");
        assert!(layer.visible, "the user layer is globally visible");
        assert!(
            !drawing.layout(layout_id).expect("sheet").viewports[0]
                .layer_overrides
                .contains_key(&user_99),
            "the unfrozen user layer is absent from the base viewport overrides"
        );
    }
    let first = detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("first detail");
    assert_eq!(first.diagnostics[0].code, "drawing.detail_created");
    assert!(
        first.diagnostics[0]
            .message
            .contains("boundary circle and A label"),
        "a visible user DETAIL_99 layer does not shift the first detail: {}",
        first.diagnostics[0].message
    );
    assert!(!first.diagnostics[0].message.contains("B label"));
    let drawing = current_drawing(&app);
    assert_eq!(detail_labels(&drawing, layout_id), vec!["DETAIL A"]);
    assert_eq!(marker_labels(&drawing, layout_id), vec!["A"]);
    assert!(
        drawing.layer(user_99).expect("user layer").visible,
        "the user layer stays untouched"
    );

    // A second same-prefix user layer created after the first detail (while
    // the sheet has the base + detail viewports) still does not consume `B`.
    let user_98 = create_layer(&mut app, &mut session, "DETAIL_98");
    let second =
        detail_rect(&mut app, &mut session, 60.0, 30.0, 90.0, 50.0).expect("second detail");
    assert_eq!(second.diagnostics[0].code, "drawing.detail_created");
    assert!(
        second.diagnostics[0]
            .message
            .contains("boundary rectangle and B label"),
        "{}",
        second.diagnostics[0].message
    );
    assert!(!second.diagnostics[0].message.contains("A label"));
    let drawing = current_drawing(&app);
    assert_eq!(
        detail_labels(&drawing, layout_id),
        vec!["DETAIL A", "DETAIL B"]
    );
    assert_eq!(marker_labels(&drawing, layout_id), vec!["A", "B"]);
    assert_eq!(
        drawing.layout(layout_id).expect("sheet").viewports.len(),
        3,
        "base + two detail viewports"
    );
    assert_eq!(
        drawing
            .layers()
            .filter(|layer| layer.name.starts_with("DETAIL_")
                && layer.id != user_99
                && layer.id != user_98)
            .count(),
        2,
        "only the two generated detail copy layers exist"
    );
    assert_eq!(
        drawing
            .layers()
            .filter(|layer| layer.name.starts_with("DETAILMARK_"))
            .count(),
        2
    );
    for layer_id in [user_99, user_98] {
        assert!(drawing.layer(layer_id).expect("user layer").visible);
        assert!(
            !drawing
                .layout(layout_id)
                .expect("sheet")
                .viewports
                .iter()
                .all(|viewport| viewport.layer_overrides.get(&layer_id) == Some(&true)),
            "the user layer was never made a viewport target"
        );
    }
}
