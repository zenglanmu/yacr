
/// The A3 view-region left-band maximum: A4's `120 / 237` left-band ratio on
/// the 360 mm available A3 width.
fn a3_left_max() -> f64 {
    30.0 + 360.0 * 120.0 / 237.0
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

fn assert_close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "{what}: {actual} vs {expected}"
    );
}

fn sheet_app(entities: Vec<DbEntity>) -> (Application, SessionState) {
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

fn only_layout(app: &Application) -> LayoutId {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .expect("sheet")
        .id
}

fn rectangle_entities() -> Vec<DbEntity> {
    let p = |x: f64, y: f64| p3(x, y, 0.0);
    vec![
        ent(
            10,
            SemanticGeometry::Line {
                start: p(0.0, 0.0),
                end: p(100.0, 0.0),
            },
            10,
        ),
        ent(
            11,
            SemanticGeometry::Line {
                start: p(100.0, 0.0),
                end: p(100.0, 60.0),
            },
            11,
        ),
        ent(
            12,
            SemanticGeometry::Line {
                start: p(100.0, 60.0),
                end: p(0.0, 60.0),
            },
            12,
        ),
        ent(
            13,
            SemanticGeometry::Line {
                start: p(0.0, 60.0),
                end: p(0.0, 0.0),
            },
            13,
        ),
    ]
}

/// A 100 x 60 x 40 wireframe box, so projected copies have non-zero extents.
fn box_wireframe() -> Vec<DbEntity> {
    [
        ([0.0, 0.0, 0.0], [100.0, 0.0, 0.0]),
        ([100.0, 0.0, 0.0], [100.0, 60.0, 0.0]),
        ([100.0, 60.0, 0.0], [0.0, 60.0, 0.0]),
        ([0.0, 60.0, 0.0], [0.0, 0.0, 0.0]),
        ([0.0, 0.0, 40.0], [100.0, 0.0, 40.0]),
        ([100.0, 0.0, 40.0], [100.0, 60.0, 40.0]),
        ([100.0, 60.0, 40.0], [0.0, 60.0, 40.0]),
        ([0.0, 60.0, 40.0], [0.0, 0.0, 40.0]),
        ([0.0, 0.0, 0.0], [0.0, 0.0, 40.0]),
        ([100.0, 0.0, 0.0], [100.0, 0.0, 40.0]),
        ([100.0, 60.0, 0.0], [100.0, 60.0, 40.0]),
        ([0.0, 60.0, 0.0], [0.0, 60.0, 40.0]),
    ]
    .iter()
    .enumerate()
    .map(|(index, (a, b))| {
        ent(
            index as u128 + 1,
            SemanticGeometry::Line {
                start: p3(a[0], a[1], a[2]),
                end: p3(b[0], b[1], b[2]),
            },
            index as i64,
        )
    })
    .collect()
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

fn make_sheet(
    app: &mut Application,
    session: &mut SessionState,
    format: Option<crate::SheetFormat>,
) {
    let payload = match format {
        Some(format) => CommandPayload::SheetFormat(format),
        None => CommandPayload::None,
    };
    run(app, session, CommandId::MakeDrawing, payload).expect("MAKEDRAWING");
}

fn drawview(direction: &str) -> CommandPayload {
    CommandPayload::DrawingView(crate::DrawingViewInput {
        direction: direction.into(),
        scale: 1.0,
        rotate: None,
        hidden: false,
    })
}

#[test]
fn makedrawing_a3_clips_and_fits_the_larger_region_while_a4_is_unchanged() {
    let (mut app, mut session) = sheet_app(rectangle_entities());
    make_sheet(&mut app, &mut session, Some(crate::SheetFormat::A3));
    let layout = only_layout(&app);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let viewport = &drawing.layout(layout).expect("sheet").viewports[0];
    assert_eq!(
        clip_bounds(&viewport.clip),
        ((30.0, 60.0), (400.0, 277.0)),
        "A3 uses the larger view region"
    );
    // The model fit is solved on the A3 region 370 x 217, not the A4 247 x 130.
    let expected = 1.0 / ((370.0_f64 / 100.0).min(217.0 / 60.0) * 0.9);
    assert_close(viewport.model_to_paper.matrix[0][0], expected, "A3 fit");

    let (mut a4_app, mut a4_session) = sheet_app(rectangle_entities());
    make_sheet(&mut a4_app, &mut a4_session, None);
    let layout = only_layout(&a4_app);
    let drawing = &a4_app.workspace.documents[&DocumentId(1)].drawing;
    let viewport = &drawing.layout(layout).expect("sheet").viewports[0];
    assert_eq!(
        clip_bounds(&viewport.clip),
        ((30.0, 60.0), (277.0, 190.0)),
        "bare A4 keeps the historical clip"
    );
    let expected = 1.0 / ((247.0_f64 / 100.0).min(130.0 / 60.0) * 0.9);
    assert_close(viewport.model_to_paper.matrix[0][0], expected, "A4 fit");
}

#[test]
fn drawview_front_on_a3_uses_the_larger_two_band_region_and_keeps_a4_unchanged() {
    let left_max = a3_left_max();
    let right_min = left_max + 10.0;

    // A3.
    let (mut app, mut session) = sheet_app(box_wireframe());
    make_sheet(&mut app, &mut session, Some(crate::SheetFormat::A3));
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW A3");
    let layout = only_layout(&app);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let sheet = drawing.layout(layout).expect("sheet");
    assert_eq!(sheet.viewports.len(), 2);
    assert_eq!(
        clip_bounds(&sheet.viewports[0].clip),
        ((30.0, 60.0), (left_max, 277.0)),
        "the main view takes the larger left band"
    );
    assert_eq!(
        clip_bounds(&sheet.viewports[1].clip),
        ((right_min, 60.0), (400.0, 277.0)),
        "the projected view takes the larger right band"
    );
    // The projected copies map through the right-band fit and land inside it.
    let front_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_FRONT")
        .expect("front layer");
    let transform = match cad_representation::layout::viewport_transform(&sheet.viewports[1]) {
        cad_representation::layout::ViewportState::Supported(transform) => *transform,
        cad_representation::layout::ViewportState::Unsupported(reason) => {
            panic!("front viewport must be supported: {}", reason.message)
        }
    };
    let mut min = (f64::INFINITY, f64::INFINITY);
    let mut max = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for entity in drawing
        .entities()
        .filter(|entity| entity.layer == front_layer.id)
    {
        let SemanticGeometry::Line { start, end } = &entity.geometry else {
            continue;
        };
        for point in [start, end] {
            let paper = transform.model_to_paper(*point);
            min.0 = min.0.min(paper.x);
            min.1 = min.1.min(paper.y);
            max.0 = max.0.max(paper.x);
            max.1 = max.1.max(paper.y);
        }
    }
    assert!(
        min.0 >= right_min - 1e-6
            && max.0 <= 400.0 + 1e-6
            && min.1 >= 60.0 - 1e-6
            && max.1 <= 277.0 + 1e-6,
        "front copies must sit inside the A3 right band: {min:?}..{max:?}"
    );
    assert!(
        max.0 - min.0 > 117.0,
        "the A3 right band fits the copies wider than the A4 band: {:?}",
        max.0 - min.0
    );

    // A4 keeps the historical two-band clips.
    let (mut a4_app, mut a4_session) = sheet_app(box_wireframe());
    make_sheet(&mut a4_app, &mut a4_session, None);
    run(
        &mut a4_app,
        &mut a4_session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW A4");
    let layout = only_layout(&a4_app);
    let drawing = &a4_app.workspace.documents[&DocumentId(1)].drawing;
    let sheet = drawing.layout(layout).expect("sheet");
    assert_eq!(
        clip_bounds(&sheet.viewports[0].clip),
        ((30.0, 60.0), (150.0, 190.0))
    );
    assert_eq!(
        clip_bounds(&sheet.viewports[1].clip),
        ((160.0, 60.0), (277.0, 190.0))
    );
}

#[test]
fn drawview_standard_on_a3_splits_the_larger_region_and_keeps_a4_unchanged() {
    let left_max = a3_left_max();
    let right_min = left_max + 10.0;
    let top_min_y = 60.0 + 217.0 * 58.0 / 130.0;
    let front_max_y = 60.0 + 217.0 * 50.0 / 130.0;

    let (mut app, mut session) = sheet_app(box_wireframe());
    make_sheet(&mut app, &mut session, Some(crate::SheetFormat::A3));
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("STANDARD"),
    )
    .expect("DRAWVIEW STANDARD A3");
    let layout = only_layout(&app);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let sheet = drawing.layout(layout).expect("sheet");
    assert_eq!(sheet.viewports.len(), 3);
    assert_eq!(
        clip_bounds(&sheet.viewports[0].clip),
        ((30.0, top_min_y), (left_max, 277.0)),
        "top view upper-left band"
    );
    assert_eq!(
        clip_bounds(&sheet.viewports[1].clip),
        ((30.0, 60.0), (left_max, front_max_y)),
        "front view lower-left band"
    );
    assert_eq!(
        clip_bounds(&sheet.viewports[2].clip),
        ((right_min, 60.0), (400.0, 277.0)),
        "right view full-height right band"
    );

    let (mut a4_app, mut a4_session) = sheet_app(box_wireframe());
    make_sheet(&mut a4_app, &mut a4_session, None);
    run(
        &mut a4_app,
        &mut a4_session,
        CommandId::DrawView,
        drawview("STANDARD"),
    )
    .expect("DRAWVIEW STANDARD A4");
    let layout = only_layout(&a4_app);
    let drawing = &a4_app.workspace.documents[&DocumentId(1)].drawing;
    let sheet = drawing.layout(layout).expect("sheet");
    assert_eq!(
        clip_bounds(&sheet.viewports[0].clip),
        ((30.0, 118.0), (150.0, 190.0))
    );
    assert_eq!(
        clip_bounds(&sheet.viewports[1].clip),
        ((30.0, 60.0), (150.0, 110.0))
    );
    assert_eq!(
        clip_bounds(&sheet.viewports[2].clip),
        ((160.0, 60.0), (277.0, 190.0))
    );
}

#[test]
fn sectionview_on_a3_uses_the_larger_region_for_both_viewports_and_label() {
    let left_max = a3_left_max();
    let right_min = left_max + 10.0;
    let mut entities = rectangle_entities();
    entities.push(box_body(20));
    let (mut app, mut session) = sheet_app(entities);
    make_sheet(&mut app, &mut session, Some(crate::SheetFormat::A3));
    run(
        &mut app,
        &mut session,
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
    .expect("SECTIONVIEW A3");
    let layout = only_layout(&app);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let sheet = drawing.layout(layout).expect("sheet");
    assert_eq!(sheet.viewports.len(), 2);
    assert_eq!(
        clip_bounds(&sheet.viewports[0].clip),
        ((30.0, 60.0), (left_max, 277.0))
    );
    assert_eq!(
        clip_bounds(&sheet.viewports[1].clip),
        ((right_min, 60.0), (400.0, 277.0)),
        "the section view takes the larger right band"
    );
    let label = drawing
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, position, .. } if text == "SECTION A-A" => {
                Some(*position)
            }
            _ => None,
        })
        .expect("section label");
    assert_close(label.x, left_max + 14.0, "section label x");
    assert_close(label.y, 280.0, "section label y");
}
