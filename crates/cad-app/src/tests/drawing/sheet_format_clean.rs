//! `SHEETFORMAT <current format>`: zero-write unchanged only when the sheet is
//! clean; an overlapping, duplicated, partial or stale-title sheet of the same
//! recognised format is cleaned by the same migration.
//!
//! Cleanliness (r162): the layer-0 paper template lines matching any of the 70
//! standard template segments (5 formats x 14) must be exactly the target's 14
//! segments, each once; every title field must have zero or exactly one TEXT on
//! its standard anchors (the 5 format widths), and when present it must sit at
//! the target anchor. Non-template lines, other layers, model-space rows,
//! viewports and off-anchor text do not affect the check and are kept.
//!
//! The title migration keeps idempotency: source is the first TEXT at the old
//! format's anchor, else the first already at the target anchor, else the first
//! at any standard anchor; every other standard-anchor TEXT for that field is
//! deleted as stale. A field with no standard-anchor text is left alone.

use super::*;
use crate::drawing_title::{paper_text, DrawingTitleField};
use crate::tests::inquiry::app_from_builder;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Layout};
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

#[test]
fn clean_sheet_with_missing_title_fields_or_off_anchor_text_is_unchanged() {
    let layout = LayoutId(1);
    // No title text at all: a clean frame, missing fields are allowed.
    let (mut app, mut session) = layout_app(&template(SheetFormat::A4));
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();
    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("clean A4");
    assert_unchanged_noop(
        &outcome,
        &app,
        SheetFormat::A4,
        before_revision,
        before_undo,
        before_entities,
    );
    assert!(texts_of(&app, layout).is_empty());
    assert_only_template(&app, layout, SheetFormat::A4);

    // One title field present at the target anchor and a note dragged off every
    // standard anchor: still clean.
    add_title_text(
        &mut app,
        layout,
        DrawingTitleField::Title,
        297.0,
        "ONLY TITLE",
    );
    add_text_at(&mut app, layout, 20.0, 20.0, "NOTE");
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();
    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("clean A4");
    assert_unchanged_noop(
        &outcome,
        &app,
        SheetFormat::A4,
        before_revision,
        before_undo,
        before_entities,
    );
    assert_eq!(texts_of(&app, layout).len(), 2);
    assert_eq!(
        text_at(&app, layout, 170.0, 33.0).as_deref(),
        Some("ONLY TITLE")
    );
    assert_eq!(text_at(&app, layout, 20.0, 20.0).as_deref(), Some("NOTE"));
    assert_only_template(&app, layout, SheetFormat::A4);
}

#[test]
fn overlapping_same_format_frame_is_cleaned_preserving_custom_geometry() {
    let mut lines = template(SheetFormat::A4);
    lines.extend(template(SheetFormat::A3));
    let (mut app, mut session) = layout_app(&lines);
    let layout = LayoutId(1);
    add_titles(
        &mut app,
        layout,
        SheetFormat::A4,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );
    add_titles(
        &mut app,
        layout,
        SheetFormat::A3,
        ["A3 TITLE", "A3 SHEET", "A3 SCALE"],
    );
    let custom: Seg = ((60.0, 120.0), (100.0, 140.0));
    add_line(&mut app, 0, SpaceId::Paper(layout), custom);
    let layered: Seg = template(SheetFormat::A3)[0];
    add_line(&mut app, 1, SpaceId::Paper(layout), layered);
    let model: Seg = template(SheetFormat::A3)[1];
    add_line(&mut app, 0, SpaceId::Model, model);
    add_text_at(&mut app, layout, 20.0, 20.0, "NOTE");
    let model_before = model_lines(&app);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A4),
        "A4 is first in SheetFormat::ALL"
    );
    assert_eq!(
        paper_lines(&app, layout).len(),
        29,
        "28 plus the custom line"
    );
    assert_eq!(
        texts_of(&app, layout).len(),
        7,
        "6 title texts plus the note"
    );
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("clean A4");

    assert!(outcome.changes.is_some(), "one validated transaction");
    assert_eq!(
        outcome.objects.len(),
        14,
        "14 target lines; the A4 source texts already sit at the target anchors"
    );
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "one revision"
    );
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A4 -> A4")
            && diagnostic
                .message
                .contains("14 border, view-frame and title-block lines replaced")
            && diagnostic.message.contains("0 title text rows moved")
    }));

    let target = template(SheetFormat::A4);
    all_present(&app, layout, &target);
    for seg in &target {
        assert_eq!(count_segment(&app, layout, *seg), 1, "{seg:?}");
    }
    for other in SheetFormat::ALL {
        if other != SheetFormat::A4 {
            none_present(&app, layout, &template(other));
        }
    }
    assert_eq!(
        paper_lines(&app, layout).len(),
        15,
        "14 target lines plus the custom layer-0 paper line"
    );
    assert!(has_segment(&app, layout, custom), "custom paper line kept");
    assert_eq!(
        lines_on(&app, layout, LayerId(1)),
        vec![layered],
        "the non-layer-0 line at a template coordinate is untouched"
    );
    assert_eq!(
        model_lines(&app),
        model_before,
        "model-space lines at template coordinates are untouched"
    );
    assert_eq!(
        texts_of(&app, layout).len(),
        4,
        "3 A4 title texts plus the off-anchor note"
    );
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A4,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );
    assert_eq!(text_at(&app, layout, 20.0, 20.0).as_deref(), Some("NOTE"));
    assert_eq!(text_at(&app, layout, 293.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 356.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 293.0, 15.0), None);

    // Repeating the command after the cleanup is a zero-write no-op.
    let clean_revision = revision(&app);
    let clean_undo = undo_depth(&app);
    let clean_entities = drawing(&app).entity_count();
    let clean = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("unchanged A4");
    assert_unchanged_noop(
        &clean,
        &app,
        SheetFormat::A4,
        clean_revision,
        clean_undo,
        clean_entities,
    );
    assert_eq!(texts_of(&app, layout).len(), 4);
}

#[test]
fn same_format_overlap_of_a_makedrawing_sheet_keeps_its_viewport() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make_with_format(&mut app, &mut session, SheetFormat::A4);
    let layout = active_layout(&session);
    for seg in template(SheetFormat::A3) {
        add_line(&mut app, 0, SpaceId::Paper(layout), seg);
    }
    add_titles(
        &mut app,
        layout,
        SheetFormat::A3,
        ["A3 TITLE", "A3 SHEET", "A3 SCALE"],
    );
    let viewports_before = viewport_clips(&app, layout);
    assert_eq!(viewports_before.len(), 1, "MAKEDRAWING writes one viewport");
    assert_eq!(paper_lines(&app, layout).len(), 28);
    assert_eq!(texts_of(&app, layout).len(), 6);

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("clean A4");

    assert_eq!(
        outcome.objects.len(),
        14,
        "14 target lines; the default A4 title texts already sit at the target anchors"
    );
    assert!(outcome.changes.is_some(), "one validated transaction");
    assert_only_template(&app, layout, SheetFormat::A4);
    assert_eq!(
        viewport_clips(&app, layout),
        viewports_before,
        "viewports keep their coordinates"
    );
    assert_eq!(texts_of(&app, layout).len(), 3);
    assert_eq!(
        text_at(&app, layout, 170.0, 33.0).as_deref(),
        Some("YACR DRAWING"),
        "the A4 default title is kept"
    );
    assert_eq!(
        text_at(&app, layout, 233.0, 33.0).as_deref(),
        Some("SHEET 1/1"),
        "the maintained page number is kept"
    );
    assert!(text_at(&app, layout, 170.0, 15.0)
        .as_deref()
        .is_some_and(|text| text.starts_with("SCALE 1:")));
    assert_eq!(text_at(&app, layout, 293.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 356.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 293.0, 15.0), None);

    let before_undo_of_cleanup = undo_depth(&app);
    let clean_revision = revision(&app);
    let clean_entities = drawing(&app).entity_count();
    let clean = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("unchanged A4");
    assert_unchanged_noop(
        &clean,
        &app,
        SheetFormat::A4,
        clean_revision,
        before_undo_of_cleanup,
        clean_entities,
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(paper_lines(&app, layout).len(), 28, "both frames restored");
    assert_eq!(texts_of(&app, layout).len(), 6, "both title sets restored");
    assert_eq!(
        text_at(&app, layout, 170.0, 33.0).as_deref(),
        Some("YACR DRAWING")
    );
    assert_eq!(
        text_at(&app, layout, 233.0, 33.0).as_deref(),
        Some("SHEET 1/1")
    );
    assert!(text_at(&app, layout, 170.0, 15.0)
        .as_deref()
        .is_some_and(|text| text.starts_with("SCALE 1:")));
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A3,
        ["A3 TITLE", "A3 SHEET", "A3 SCALE"],
    );
}

#[test]
fn missing_same_format_border_is_repaired_and_idempotent() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make_with_format(&mut app, &mut session, SheetFormat::A3);
    let layout = active_layout(&session);
    let missing = border(SheetFormat::A3)[0];
    delete_lines(&mut app, layout, &[missing]);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A3),
        "the remaining A3 border edges still identify A3"
    );
    assert_eq!(paper_lines(&app, layout).len(), 13);

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A3).expect("repair A3");

    assert!(outcome.changes.is_some(), "the partial frame is completed");
    assert_eq!(
        outcome.objects.len(),
        14,
        "14 target lines; the three title texts already sit at the A3 anchors"
    );
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "one revision"
    );
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A3 -> A3")
            && diagnostic
                .message
                .contains("14 border, view-frame and title-block lines replaced")
            && diagnostic.message.contains("0 title text rows moved")
    }));
    assert!(
        has_segment(&app, layout, missing),
        "the missing border line is restored"
    );
    assert_only_template(&app, layout, SheetFormat::A3);
    assert_eq!(texts_of(&app, layout).len(), 3);
    assert_eq!(
        text_at(&app, layout, 293.0, 33.0).as_deref(),
        Some("YACR DRAWING")
    );
    assert_eq!(drawing(&app).entity_count(), before_entities + 1);

    let clean_revision = revision(&app);
    let clean_undo = undo_depth(&app);
    let clean_entities = drawing(&app).entity_count();
    let clean = sheetformat(&mut app, &mut session, SheetFormat::A3).expect("unchanged A3");
    assert_unchanged_noop(
        &clean,
        &app,
        SheetFormat::A3,
        clean_revision,
        clean_undo,
        clean_entities,
    );
    assert_only_template(&app, layout, SheetFormat::A3);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(
        !has_segment(&app, layout, missing),
        "undo restores the partial frame"
    );
    assert_eq!(paper_lines(&app, layout).len(), 13);
    assert_eq!(drawing(&app).entity_count(), before_entities);
    assert_eq!(texts_of(&app, layout).len(), 3);
}

#[test]
fn duplicate_template_line_and_duplicate_title_are_cleaned() {
    let (mut app, mut session) = layout_app(&template(SheetFormat::A4));
    let layout = LayoutId(1);
    add_titles(
        &mut app,
        layout,
        SheetFormat::A4,
        ["TITLE", "SHEET 1/1", "SCALE 1:1"],
    );
    let duplicated = template(SheetFormat::A4)[0];
    add_line(&mut app, 0, SpaceId::Paper(layout), duplicated);
    add_title_text(
        &mut app,
        layout,
        DrawingTitleField::Title,
        297.0,
        "DUP TITLE",
    );
    assert_eq!(paper_lines(&app, layout).len(), 15, "one duplicated line");
    assert_eq!(count_segment(&app, layout, duplicated), 2);
    assert_eq!(texts_of(&app, layout).len(), 4, "one duplicated title text");
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("clean A4");

    assert!(outcome.changes.is_some());
    assert_eq!(
        outcome.objects.len(),
        14,
        "14 target lines; the first title copy already sits at the target anchor"
    );
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A4 -> A4")
            && diagnostic.message.contains("0 title text rows moved")
    }));
    assert_only_template(&app, layout, SheetFormat::A4);
    assert_eq!(count_segment(&app, layout, duplicated), 1);
    assert_eq!(texts_of(&app, layout).len(), 3);
    assert_eq!(
        text_at(&app, layout, 170.0, 33.0).as_deref(),
        Some("TITLE"),
        "the first title text is the kept source"
    );
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A4,
        ["TITLE", "SHEET 1/1", "SCALE 1:1"],
    );

    let clean_revision = revision(&app);
    let clean_undo = undo_depth(&app);
    let clean_entities = drawing(&app).entity_count();
    let clean = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("unchanged A4");
    assert_unchanged_noop(
        &clean,
        &app,
        SheetFormat::A4,
        clean_revision,
        clean_undo,
        clean_entities,
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(
        paper_lines(&app, layout).len(),
        15,
        "duplicate line restored"
    );
    assert_eq!(texts_of(&app, layout).len(), 4, "duplicate title restored");
    assert_eq!(drawing(&app).entity_count(), before_entities);
}
