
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

/// The 100×60 footprint in z = 0 plus one vertical model edge so the FRONT
/// projection has a real height (the footprint lines collapse in FRONT).
fn model_entities() -> Vec<DbEntity> {
    let mut entities: Vec<DbEntity> = [
        (1u128, (0.0, 0.0), (100.0, 0.0)),
        (2, (100.0, 0.0), (100.0, 60.0)),
        (3, (100.0, 60.0), (0.0, 60.0)),
        (4, (0.0, 60.0), (0.0, 0.0)),
    ]
    .into_iter()
    .map(|(id, a, b)| {
        ent(
            id,
            SemanticGeometry::Line {
                start: p3(a.0, a.1, 0.0),
                end: p3(b.0, b.1, 0.0),
            },
            id as i64,
        )
    })
    .collect();
    entities.push(ent(
        5,
        SemanticGeometry::Line {
            start: p3(0.0, 0.0, 0.0),
            end: p3(0.0, 0.0, 40.0),
        },
        5,
    ));
    entities
}

fn section_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for entity in model_entities() {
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

fn drawview(app: &mut Application, session: &mut SessionState, direction: &str) {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::DrawView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DrawingView(crate::DrawingViewInput {
                direction: direction.into(),
                scale: 1.0,
                rotate: None,
                hidden: false,
            }),
        },
    )
    .expect("DRAWVIEW");
}

#[allow(clippy::too_many_arguments)]
fn cut_with(
    app: &mut Application,
    session: &mut SessionState,
    start: [f64; 2],
    end: [f64; 2],
    hatch_angle_deg: Option<f64>,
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
                hatch_angle_deg,
                hatch_scale,
                view_scale,
                pattern: None,
            }),
        },
    )
}

fn cut(
    app: &mut Application,
    session: &mut SessionState,
    start: [f64; 2],
    end: [f64; 2],
) -> CadResult<CommandOutcome> {
    cut_with(app, session, start, end, None, None, None)
}

fn layout_id(app: &Application) -> LayoutId {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .expect("sheet")
        .id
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

fn assert_near(actual: f64, expected: f64, label: &str) {
    assert!(
        (actual - expected).abs() < 1e-6,
        "{label}: got {actual}, expected {expected}"
    );
}

fn layer_id(drawing: &cad_db::DrawingDatabase, prefix: &str) -> LayerId {
    drawing
        .layers()
        .find(|layer| layer.name.starts_with(prefix))
        .unwrap_or_else(|| panic!("missing layer with prefix {prefix}"))
        .id
}

/// Every LINE on the `SECTION_<n>` layer in model space, sorted by draw order.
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

fn section_label(app: &Application) -> Point3 {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, position, .. } if text == "SECTION A-A" => {
                Some(*position)
            }
            _ => None,
        })
        .expect("SECTION A-A label")
}

#[test]
fn sectionview_after_a_side_view_shares_the_right_column_in_three_bands() {
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    drawview(&mut app, &mut session, "FRONT");
    let layout = layout_id(&app);
    let before = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let before_sheet = before.layout(layout).expect("sheet").clone();
    assert_eq!(
        before_sheet.viewports.len(),
        2,
        "base + projected side view"
    );

    let outcome = cut(&mut app, &mut session, [0.0, 30.0], [100.0, 30.0]).expect("SECTIONVIEW");
    assert_eq!(outcome.diagnostics[0].code, "drawing.section_created");

    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let sheet = drawing.layout(layout).expect("sheet");
    assert_eq!(
        sheet.viewports.len(),
        3,
        "base + projected side + section viewports"
    );

    // A4 bands: parent top view on the left, existing side view right-top,
    // section right-bottom (same 60/8 split as a detail sharing the column).
    assert_eq!(
        clip_bounds(&sheet.viewports[0].clip),
        ((30.0, 60.0), (150.0, 190.0))
    );
    assert_eq!(
        clip_bounds(&sheet.viewports[1].clip),
        ((160.0, 128.0), (277.0, 190.0))
    );
    assert_eq!(
        clip_bounds(&sheet.viewports[2].clip),
        ((160.0, 60.0), (277.0, 120.0))
    );

    // The side view is re-fitted from its own VIEW_FRONT copies (100×40) into
    // the right-top band: 0.9 × min(117/100, 62/40) = 1.053 paper/model.
    let second = &sheet.viewports[1];
    let second_scale = 0.9 * (117.0_f64 / 100.0).min(62.0 / 40.0);
    assert_near(
        second.model_to_paper.matrix[0][0],
        1.0 / second_scale,
        "side view scale",
    );
    let second_inverse = second
        .model_to_paper
        .inverse()
        .expect("invertible side transform");
    let low = second_inverse.apply_point(p3(0.0, 0.0, 0.0));
    let high = second_inverse.apply_point(p3(100.0, 40.0, 0.0));
    assert_near(low.x, 218.5 - 50.0 * second_scale, "side view min x");
    assert_near(low.y, 159.0 - 20.0 * second_scale, "side view min y");
    assert_near(high.x, 218.5 + 50.0 * second_scale, "side view max x");
    assert_near(high.y, 159.0 + 20.0 * second_scale, "side view max y");

    // The section view fits the cut rectangle (100×40) into the right-bottom
    // band: 0.9 × min(117/100, 60/40) = 1.053 paper/model about its centre.
    let section = &sheet.viewports[2];
    let section_scale = 0.9 * (117.0_f64 / 100.0).min(60.0 / 40.0);
    assert_near(
        section.model_to_paper.matrix[0][0],
        1.0 / section_scale,
        "section view scale",
    );
    let section_center = section.model_to_paper.apply_point(p3(218.5, 90.0, 0.0));
    assert_near(section_center.x, 50.0, "section band centre model x");
    assert_near(section_center.y, 20.0, "section band centre model z");

    // The section rectangle + hatch keeps the body cut extents in model space.
    let section_layer = layer_id(&drawing, "SECTION_");
    let rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == section_layer)
        .collect();
    assert!(rows.len() >= 8, "outline + hatch, got {}", rows.len());
    assert!(rows.len() <= 44, "hatch stays bounded, got {}", rows.len());
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    );
    for entity in &rows {
        let SemanticGeometry::Line { start, end } = &entity.geometry else {
            panic!("section geometry must be lines");
        };
        for point in [start, end] {
            min_x = min_x.min(point.x);
            min_y = min_y.min(point.y);
            max_x = max_x.max(point.x);
            max_y = max_y.max(point.y);
        }
    }
    assert_near(min_x, 0.0, "section min x");
    assert_near(min_y, 0.0, "section min z");
    assert_near(max_x, 100.0, "section max x");
    assert_near(max_y, 40.0, "section max z");

    // The label moves with the section band: 3 mm above its top edge, inside
    // the right column and clear of the side view's upper band.
    let label = section_label(&app);
    assert_near(label.x, 164.0, "section label x");
    assert_near(label.y, 123.0, "section label y");
    assert!((160.0..=277.0).contains(&label.x), "{label:?}");
    assert!(
        (120.0..128.0).contains(&label.y),
        "label sits in the gutter above the lower section band: {label:?}"
    );

    let mark_layer = layer_id(&drawing, "CUTMARK_");
    assert_eq!(
        drawing
            .entities()
            .filter(|entity| entity.layer == mark_layer)
            .count(),
        7,
        "cut line + 4 arrow legs + 2 A labels"
    );

    let view_top = layer_id(&drawing, "VIEW_TOP");
    let view_front = layer_id(&drawing, "VIEW_FRONT");

    // Parent top view: its own copy + the cut marker; freezes the side copy
    // and the section layer.
    assert_eq!(
        sheet.viewports[0].layer_overrides.get(&section_layer),
        Some(&true)
    );
    assert_eq!(sheet.viewports[0].layer_overrides.get(&mark_layer), None);
    assert_eq!(sheet.viewports[0].layer_overrides.get(&view_top), None);
    assert_eq!(
        sheet.viewports[0].layer_overrides.get(&view_front),
        Some(&true)
    );

    // The projected side view keeps its overrides and only freezes more: the
    // new section layer and the parent cut marker.
    for (layer, value) in &before_sheet.viewports[1].layer_overrides {
        assert_eq!(
            sheet.viewports[1].layer_overrides.get(layer),
            Some(value),
            "side viewport override for layer {} must survive",
            layer.0
        );
    }
    assert_eq!(
        sheet.viewports[1].layer_overrides.get(&section_layer),
        Some(&true)
    );
    assert_eq!(
        sheet.viewports[1].layer_overrides.get(&mark_layer),
        Some(&true)
    );
    assert_eq!(sheet.viewports[1].layer_overrides.get(&view_front), None);
    assert_eq!(
        sheet.viewports[1].layer_overrides.get(&view_top),
        Some(&true)
    );

    // The section viewport freezes every existing layer and the marker; its
    // own SECTION_ layer is the only visible one.
    for layer in drawing.layers() {
        if layer.id == section_layer {
            assert_ne!(
                sheet.viewports[2].layer_overrides.get(&layer.id),
                Some(&true),
                "section layer stays visible in the section viewport"
            );
        } else {
            assert_eq!(
                sheet.viewports[2].layer_overrides.get(&layer.id),
                Some(&true),
                "section viewport freezes {}",
                layer.name
            );
        }
    }
    let visible: Vec<&str> = drawing
        .layers()
        .filter(|layer| sheet.viewports[2].layer_overrides.get(&layer.id) != Some(&true))
        .map(|layer| layer.name.as_str())
        .collect();
    let section_name = drawing
        .layers()
        .find(|layer| layer.id == section_layer)
        .expect("section layer row")
        .name
        .clone();
    assert_eq!(visible, vec![section_name.as_str()]);
}

#[test]
fn sectionview_beside_a_side_view_is_still_one_section_and_three_views_are_refused() {
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    drawview(&mut app, &mut session, "FRONT");
    cut(&mut app, &mut session, [0.0, 30.0], [100.0, 30.0]).expect("first section");
    let error = cut(&mut app, &mut session, [0.0, 10.0], [100.0, 10.0]).expect_err("second");
    let message = format!("{error}");
    assert!(message.contains("drawing.section_exists"), "{message}");

    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    drawview(&mut app, &mut session, "STANDARD");
    let error = cut(&mut app, &mut session, [0.0, 30.0], [100.0, 30.0]).expect_err("three views");
    let message = format!("{error}");
    assert!(message.contains("drawing.section_limit"), "{message}");
    assert!(
        message.contains("this build places a section view beside at most one projected view"),
        "{message}"
    );
    assert!(!message.contains("one extra view per sheet"), "{message}");
}
