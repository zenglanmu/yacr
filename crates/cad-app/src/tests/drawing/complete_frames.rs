use cad_domain::{
    DatabaseId, EntityId, LayerId, LayoutId, ObjectId, Revision, SemanticGeometry, SpaceId,
};

type Seg = ((f64, f64), (f64, f64));

fn rectangle(id: u128) -> Vec<DbEntity> {
    let mut entities = Vec::new();
    for (offset, start, end) in [
        (0u128, (0.0, 0.0), (100.0, 0.0)),
        (1, (100.0, 0.0), (100.0, 60.0)),
        (2, (100.0, 60.0), (0.0, 60.0)),
        (3, (0.0, 60.0), (0.0, 0.0)),
    ] {
        entities.push(ent(
            id + offset,
            SemanticGeometry::Line {
                start: p3(start.0, start.1, 0.0),
                end: p3(end.0, end.1, 0.0),
            },
            id as i64 + offset as i64,
        ));
    }
    entities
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

/// An app over a manual layout 1 whose layer-0 paper space carries `segments`.
fn layout_app(segments: &[Seg]) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_layout(Layout {
        id: LayoutId(1),
        name: "Manual".into(),
        viewports: Vec::new(),
    })
    .unwrap();
    for (index, (a, c)) in segments.iter().enumerate() {
        let id = EntityId(index as u128 + 1);
        b.insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(id.0),
                type_key: "AcDbLine".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id,
            layer: LayerId(0),
            space: SpaceId::Paper(LayoutId(1)),
            geometry: SemanticGeometry::Line {
                start: p3(a.0, a.1, 0.0),
                end: p3(c.0, c.1, 0.0),
            },
            draw_order: index as i64,
        })
        .unwrap();
    }
    let (app, mut session, _) = app_from_builder(b);
    session.active_space = SpaceId::Paper(LayoutId(1));
    (app, session)
}

fn command(id: CommandId, payload: CommandPayload) -> Command {
    Command {
        schema_version: 1,
        id,
        document: DocumentId(1),
        viewport: ViewportId(1),
        payload,
    }
}

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
}

fn make_with_format(
    app: &mut Application,
    session: &mut SessionState,
    format: SheetFormat,
) -> CommandOutcome {
    execute(
        app,
        session,
        CommandId::MakeDrawing,
        CommandPayload::SheetFormat(format),
    )
    .expect("MAKEDRAWING <format>")
}

fn sheetformat(
    app: &mut Application,
    session: &mut SessionState,
    format: SheetFormat,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::SheetFormat,
        CommandPayload::SheetFormat(format),
    )
}

fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn revision(app: &Application) -> Revision {
    drawing(app).revision()
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn active_layout(session: &SessionState) -> LayoutId {
    match &session.active_space {
        SpaceId::Paper(layout) => *layout,
        other => panic!("expected an active paper sheet, got {other:?}"),
    }
}

/// The four border lines `create_sheet` writes: bottom, right, top, left.
fn border(format: SheetFormat) -> [Seg; 4] {
    let (w, h) = (format.width(), format.height());
    [
        ((10.0, 10.0), (w - 10.0, 10.0)),
        ((w - 10.0, 10.0), (w - 10.0, h - 10.0)),
        ((w - 10.0, h - 10.0), (10.0, h - 10.0)),
        ((10.0, h - 10.0), (10.0, 10.0)),
    ]
}

/// The 14 template lines `create_sheet` writes for `format`.
fn template(format: SheetFormat) -> Vec<Seg> {
    let (w, h) = (format.width(), format.height());
    let view_min = (30.0, 60.0);
    let view_max = (w - 20.0, h - 20.0);
    let left = w - 130.0;
    let right = w - 10.0;
    let mut lines: Vec<Seg> = border(format).to_vec();
    lines.extend([
        (view_min, (view_max.0, view_min.1)),
        ((view_max.0, view_min.1), view_max),
        (view_max, (view_min.0, view_max.1)),
        ((view_min.0, view_max.1), view_min),
    ]);
    lines.extend([
        ((left, 10.0), (right, 10.0)),
        ((right, 10.0), (right, 48.0)),
        ((right, 48.0), (left, 48.0)),
        ((left, 48.0), (left, 10.0)),
        ((left, 29.0), (right, 29.0)),
        ((left + 63.0, 10.0), (left + 63.0, 48.0)),
    ]);
    lines
}

fn point_eq(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() <= 1e-9 && (a.1 - b.1).abs() <= 1e-9
}

fn seg_eq(actual: Seg, expected: Seg) -> bool {
    (point_eq(actual.0, expected.0) && point_eq(actual.1, expected.1))
        || (point_eq(actual.0, expected.1) && point_eq(actual.1, expected.0))
}

/// Every layer-0 paper-space LINE of the layout.
fn paper_lines(app: &Application, layout: LayoutId) -> Vec<Seg> {
    drawing(app)
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout) && entity.layer == LayerId(0))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some(((start.x, start.y), (end.x, end.y))),
            _ => None,
        })
        .collect()
}

fn has_segment(app: &Application, layout: LayoutId, expected: Seg) -> bool {
    paper_lines(app, layout)
        .iter()
        .any(|actual| seg_eq(*actual, expected))
}

fn all_present(app: &Application, layout: LayoutId, expected: &[Seg]) {
    for seg in expected {
        assert!(
            has_segment(app, layout, *seg),
            "missing template line {seg:?}"
        );
    }
}

fn none_present(app: &Application, layout: LayoutId, absent: &[Seg]) {
    for seg in absent {
        assert!(
            !has_segment(app, layout, *seg),
            "unexpected template line {seg:?}"
        );
    }
}

fn line_entity_at(app: &Application, layout: LayoutId, expected: Seg) -> &DbEntity {
    drawing(app)
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout) && entity.layer == LayerId(0))
        .find(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                seg_eq(((start.x, start.y), (end.x, end.y)), expected)
            }
            _ => false,
        })
        .unwrap_or_else(|| panic!("no layer-0 paper line at {expected:?}"))
}

fn texts_of(app: &Application, layout: LayoutId) -> Vec<(f64, f64, String)> {
    drawing(app)
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { position, text, .. } => {
                Some((position.x, position.y, text.clone()))
            }
            _ => None,
        })
        .collect()
}

fn text_at(app: &Application, layout: LayoutId, x: f64, y: f64) -> Option<String> {
    texts_of(app, layout)
        .into_iter()
        .find(|(px, py, _)| (px - x).abs() <= 1e-9 && (py - y).abs() <= 1e-9)
        .map(|(_, _, text)| text)
}

fn set_title(app: &mut Application, session: &mut SessionState, value: &str) {
    execute(
        app,
        session,
        CommandId::DrawTitle,
        CommandPayload::DrawingTitle(crate::DrawingTitleInput {
            field: "title".into(),
            value: value.into(),
        }),
    )
    .expect("DRAWTITLE title");
}

fn set_scale(app: &mut Application, session: &mut SessionState, value: &str) {
    execute(
        app,
        session,
        CommandId::DrawTitle,
        CommandPayload::DrawingTitle(crate::DrawingTitleInput {
            field: "scale".into(),
            value: value.into(),
        }),
    )
    .expect("DRAWTITLE scale");
}

fn delete_lines(app: &mut Application, layout: LayoutId, targets: &[Seg]) {
    let document = app
        .workspace
        .documents
        .get_mut(&DocumentId(1))
        .expect("document");
    let drawing = Arc::make_mut(&mut document.drawing);
    let ids: Vec<EntityId> = drawing
        .entities()
        .filter_map(|entity| {
            if entity.space != SpaceId::Paper(layout) || entity.layer != LayerId(0) {
                return None;
            }
            match &entity.geometry {
                SemanticGeometry::Line { start, end } => {
                    let actual = ((start.x, start.y), (end.x, end.y));
                    targets
                        .iter()
                        .any(|target| seg_eq(actual, *target))
                        .then_some(entity.id)
                }
                _ => None,
            }
        })
        .collect();
    assert_eq!(
        ids.len(),
        targets.len(),
        "each fixture line exists exactly once"
    );
    let mut staged = drawing
        .begin_drawing_transaction("fixture remove", TransactionId(930))
        .expect("fixture transaction");
    for id in ids {
        staged.delete_entity(id).expect("fixture delete");
    }
    staged.commit().expect("fixture commit");
}

fn add_paper_line(app: &mut Application, layout: LayoutId, segment: Seg) {
    let (start, end) = segment;
    let document = app
        .workspace
        .documents
        .get_mut(&DocumentId(1))
        .expect("document");
    let drawing = Arc::make_mut(&mut document.drawing);
    let id = drawing.allocate_entity_id();
    let entity = DbEntity {
        object: DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(0),
        space: SpaceId::Paper(layout),
        geometry: SemanticGeometry::Line {
            start: p3(start.0, start.1, 0.0),
            end: p3(end.0, end.1, 0.0),
        },
        draw_order: 50,
    };
    let mut staged = drawing
        .begin_drawing_transaction("fixture line", TransactionId(931))
        .expect("fixture transaction");
    staged.insert_entity(entity).expect("fixture insert");
    staged.commit().expect("fixture commit");
}

fn front_view_lines(app: &Application, layer: LayerId) -> Vec<Seg> {
    drawing(app)
        .entities()
        .filter(|entity| entity.layer == layer)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some(((start.x, start.y), (end.x, end.y))),
            _ => None,
        })
        .collect()
}

fn viewport_clips(app: &Application, layout: LayoutId) -> Vec<Vec<(f64, f64)>> {
    drawing(app)
        .layout(layout)
        .expect("sheet")
        .viewports
        .iter()
        .map(|viewport| {
            viewport
                .clip
                .iter()
                .map(|point| (point.x, point.y))
                .collect()
        })
        .collect()
}

#[test]
fn complete_frames_are_recognized_and_migrate_as_before() {
    for format in SheetFormat::ALL {
        let (mut app, mut session) = sheet_app(rectangle(10));
        make_with_format(&mut app, &mut session, format);
        let layout = active_layout(&session);
        assert_eq!(
            crate::current_sheet_format(drawing(&app), layout),
            Some(format),
            "complete {} frame",
            format.token()
        );
        assert_eq!(
            sheet_size(drawing(&app), layout),
            (format.width(), format.height()),
            "{} size",
            format.token()
        );
        assert_eq!(
            paper_lines(&app, layout).len(),
            14,
            "{} template lines",
            format.token()
        );
        all_present(&app, layout, &template(format));
    }

    let (mut app, mut session) = sheet_app(rectangle(10));
    make_with_format(&mut app, &mut session, SheetFormat::A3);
    let layout = active_layout(&session);
    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("complete A3 -> A4");
    assert_eq!(outcome.objects.len(), 17);
    assert_eq!(paper_lines(&app, layout).len(), 14);
    all_present(&app, layout, &template(SheetFormat::A4));
    none_present(&app, layout, &template(SheetFormat::A3));
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A4)
    );
}
