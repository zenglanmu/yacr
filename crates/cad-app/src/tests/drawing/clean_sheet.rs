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
/// Layer 1 exists so non-template layer filtering can be exercised.
pub(super) fn layout_app(segments: &[Seg]) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(1), "OTHER")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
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

pub(super) fn execute(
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

pub(super) fn sheetformat(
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

pub(super) fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

pub(super) fn revision(app: &Application) -> Revision {
    drawing(app).revision()
}

pub(super) fn undo_depth(app: &Application) -> usize {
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
pub(super) fn template(format: SheetFormat) -> Vec<Seg> {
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
    lines_on(app, layout, LayerId(0))
}

fn lines_on(app: &Application, layout: LayoutId, layer: LayerId) -> Vec<Seg> {
    drawing(app)
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout) && entity.layer == layer)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some(((start.x, start.y), (end.x, end.y))),
            _ => None,
        })
        .collect()
}

/// Every model-space LINE of the document.
fn model_lines(app: &Application) -> Vec<Seg> {
    drawing(app)
        .entities()
        .filter(|entity| entity.space == SpaceId::Model)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some(((start.x, start.y), (end.x, end.y))),
            _ => None,
        })
        .collect()
}

fn count_segment(app: &Application, layout: LayoutId, expected: Seg) -> usize {
    paper_lines(app, layout)
        .into_iter()
        .filter(|actual| seg_eq(*actual, expected))
        .count()
}

fn has_segment(app: &Application, layout: LayoutId, expected: Seg) -> bool {
    count_segment(app, layout, expected) > 0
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

/// Exactly the 14 target template lines (each once), no other standard
/// format's template line, and no other layer-0 paper line at all.
pub(super) fn assert_only_template(app: &Application, layout: LayoutId, format: SheetFormat) {
    let target = template(format);
    all_present(app, layout, &target);
    for seg in &target {
        assert_eq!(
            count_segment(app, layout, *seg),
            1,
            "target template line {seg:?} must exist exactly once"
        );
    }
    for other in SheetFormat::ALL {
        if other != format {
            none_present(app, layout, &template(other));
        }
    }
    assert_eq!(
        paper_lines(app, layout).len(),
        14,
        "exactly the 14 target template lines"
    );
}

pub(super) fn texts_of(app: &Application, layout: LayoutId) -> Vec<(f64, f64, String)> {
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

pub(super) fn text_at(app: &Application, layout: LayoutId, x: f64, y: f64) -> Option<String> {
    texts_of(app, layout)
        .into_iter()
        .find(|(px, py, _)| (px - x).abs() <= 1e-9 && (py - y).abs() <= 1e-9)
        .map(|(_, _, text)| text)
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

fn insert_fixture_entity(app: &mut Application, build: impl FnOnce(EntityId) -> DbEntity) {
    let document = app
        .workspace
        .documents
        .get_mut(&DocumentId(1))
        .expect("document");
    let drawing = Arc::make_mut(&mut document.drawing);
    let id = drawing.allocate_entity_id();
    let entity = build(id);
    let transaction = TransactionId(drawing.entity_count() as u128 + 950);
    let mut staged = drawing
        .begin_drawing_transaction("fixture entity", transaction)
        .expect("fixture transaction");
    staged.insert_entity(entity).expect("fixture insert");
    staged.commit().expect("fixture commit");
}

fn add_line(app: &mut Application, layer: u128, space: SpaceId, segment: Seg) {
    let (start, end) = segment;
    insert_fixture_entity(app, |id| DbEntity {
        object: DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(layer),
        space,
        geometry: SemanticGeometry::Line {
            start: p3(start.0, start.1, 0.0),
            end: p3(end.0, end.1, 0.0),
        },
        draw_order: 50,
    });
}

pub(super) fn add_title_text(
    app: &mut Application,
    layout: LayoutId,
    field: DrawingTitleField,
    width: f64,
    text: &str,
) {
    let owned = text.to_string();
    insert_fixture_entity(app, |id| {
        paper_text(id, layout, field.anchor_on(width), owned, 4.0, 101)
    });
}

fn add_text_at(app: &mut Application, layout: LayoutId, x: f64, y: f64, text: &str) {
    let owned = text.to_string();
    insert_fixture_entity(app, |id| {
        paper_text(id, layout, p3(x, y, 0.0), owned, 4.0, 101)
    });
}

pub(super) fn add_titles(
    app: &mut Application,
    layout: LayoutId,
    format: SheetFormat,
    values: [&str; 3],
) {
    for (field, value) in DrawingTitleField::ALL.into_iter().zip(values) {
        add_title_text(app, layout, field, format.width(), value);
    }
}

pub(super) fn assert_titles_at(
    app: &Application,
    layout: LayoutId,
    format: SheetFormat,
    values: [&str; 3],
) {
    for (field, value) in DrawingTitleField::ALL.into_iter().zip(values) {
        let anchor = field.anchor_on(format.width());
        assert_eq!(
            text_at(app, layout, anchor.x, anchor.y).as_deref(),
            Some(value),
            "{} field at the {} anchor",
            field.token(),
            format.token()
        );
    }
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

pub(super) fn assert_unchanged_noop(
    outcome: &CommandOutcome,
    app: &Application,
    format: SheetFormat,
    before_revision: Revision,
    before_undo: usize,
    before_entities: usize,
) {
    assert!(outcome.changes.is_none(), "no revision is fabricated");
    assert!(outcome.objects.is_empty());
    assert_eq!(revision(app), before_revision, "zero writes");
    assert_eq!(undo_depth(app), before_undo, "no undo record");
    assert_eq!(drawing(app).entity_count(), before_entities);
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format_unchanged"
            && diagnostic.message.contains("already")
            && diagnostic
                .message
                .contains(&format!("already {}", format.token()))
    }));
}

#[test]
fn clean_sheet_of_every_format_is_unchanged_with_zero_writes() {
    for format in SheetFormat::ALL {
        let (mut app, mut session) = sheet_app(rectangle(10));
        make_with_format(&mut app, &mut session, format);
        let layout = active_layout(&session);
        let before_revision = revision(&app);
        let before_undo = undo_depth(&app);
        let before_entities = drawing(&app).entity_count();
        assert_eq!(
            crate::current_sheet_format(drawing(&app), layout),
            Some(format),
            "{} complete frame",
            format.token()
        );

        let outcome = sheetformat(&mut app, &mut session, format).expect("unchanged");

        assert_unchanged_noop(
            &outcome,
            &app,
            format,
            before_revision,
            before_undo,
            before_entities,
        );
        assert_only_template(&app, layout, format);
    }
}
