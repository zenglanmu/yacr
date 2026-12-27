//! `SHEETFORMAT` clears every standard sheet-format template and stale
//! standard-anchor title text, not only the current format's.
//!
//! A sheet can carry more than one complete or residual standard frame (copied,
//! hand-drawn or left behind by earlier behaviour). The migration deletes every
//! layer-0 paper LINE matching any of the five standard templates (70 segments),
//! writes the target's 14 lines once, moves each field's first TEXT from the old
//! format's anchor to the target anchor, and deletes every other TEXT at a
//! standard format anchor for that field. A field without text at its old
//! anchor keeps the first TEXT already at the target anchor, else moves the
//! first TEXT at any other standard anchor to the target anchor; a field with
//! no standard-anchor text is left untouched. Non-template paper lines, other
//! layers, model-space rows, viewports and off-anchor text keep their
//! coordinates.

use super::*;
use crate::app_drawing_sheet::sheet_size;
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
fn layout_app(segments: &[Seg]) -> (Application, SessionState) {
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

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
}

fn make(app: &mut Application, session: &mut SessionState) -> CommandOutcome {
    execute(app, session, CommandId::MakeDrawing, CommandPayload::None).expect("MAKEDRAWING")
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

/// Exactly the 14 target template lines (each once) and no other standard
/// format's template line on layer-0 paper space.
fn assert_only_template(app: &Application, layout: LayoutId, format: SheetFormat) {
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

fn add_title_text(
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

fn add_titles(app: &mut Application, layout: LayoutId, format: SheetFormat, values: [&str; 3]) {
    for (field, value) in DrawingTitleField::ALL.into_iter().zip(values) {
        add_title_text(app, layout, field, format.width(), value);
    }
}

fn assert_titles_at(app: &Application, layout: LayoutId, format: SheetFormat, values: [&str; 3]) {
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

#[test]
fn single_frame_migration_is_unchanged_and_undo_restores_the_old_frame() {
    let (mut app, mut session) = layout_app(&template(SheetFormat::A4));
    let layout = LayoutId(1);
    add_titles(
        &mut app,
        layout,
        SheetFormat::A4,
        ["SINGLE TITLE", "SHEET 1/1", "SCALE 1:1"],
    );
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A3).expect("SHEETFORMAT A3");

    assert_eq!(outcome.objects.len(), 17, "14 lines plus 3 moved texts");
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A4 -> A3")
            && diagnostic
                .message
                .contains("14 border, view-frame and title-block lines replaced")
            && diagnostic.message.contains("3 title text rows moved")
    }));
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "one revision"
    );
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");
    assert_only_template(&app, layout, SheetFormat::A3);
    for (seg, order) in template(SheetFormat::A3).into_iter().zip(0i64..14) {
        let entity = line_entity_at(&app, layout, seg);
        assert_eq!(entity.layer, LayerId(0), "{seg:?}");
        assert_eq!(entity.space, SpaceId::Paper(layout), "{seg:?}");
        assert_eq!(entity.draw_order, order, "{seg:?}");
    }
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A3,
        ["SINGLE TITLE", "SHEET 1/1", "SCALE 1:1"],
    );
    assert_eq!(texts_of(&app, layout).len(), 3);
    assert_eq!(text_at(&app, layout, 170.0, 33.0), None);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");

    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 2),
        "SHEETFORMAT and its undo each advance the revision"
    );
    assert_only_template(&app, layout, SheetFormat::A4);
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A4,
        ["SINGLE TITLE", "SHEET 1/1", "SCALE 1:1"],
    );
    assert_eq!(texts_of(&app, layout).len(), 3);
}

#[test]
fn overlapping_complete_frames_migrate_to_one_target_frame_and_undo_restores_both() {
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
    assert_eq!(paper_lines(&app, layout).len(), 28);
    assert_eq!(texts_of(&app, layout).len(), 6);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A4),
        "A4 is first in SheetFormat::ALL"
    );
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A3).expect("SHEETFORMAT A3");

    assert_eq!(
        outcome.objects.len(),
        17,
        "14 target lines plus 3 moved texts"
    );
    assert!(outcome.changes.is_some(), "one validated transaction");
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "one revision"
    );
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A4 -> A3")
            && diagnostic
                .message
                .contains("14 border, view-frame and title-block lines replaced")
            && diagnostic.message.contains("3 title text rows moved")
    }));
    // Every standard frame line is cleared and only the target's 14 remain,
    // each once: no A4 residue, no duplicate target line, no other format.
    assert_only_template(&app, layout, SheetFormat::A3);
    assert_eq!(sheet_size(drawing(&app), layout), (420.0, 297.0));
    // The old-anchor A4 texts moved to the A3 anchors; the A3 stale texts were
    // deleted, so each field has exactly one text at the target anchor.
    assert_eq!(texts_of(&app, layout).len(), 3);
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A3,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );
    assert_eq!(text_at(&app, layout, 170.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 233.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 170.0, 15.0), None);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");

    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 2),
        "SHEETFORMAT and its undo each advance the revision"
    );
    assert_eq!(paper_lines(&app, layout).len(), 28, "both frames restored");
    all_present(&app, layout, &template(SheetFormat::A4));
    all_present(&app, layout, &template(SheetFormat::A3));
    assert_eq!(texts_of(&app, layout).len(), 6, "both title sets restored");
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A4,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A3,
        ["A3 TITLE", "A3 SHEET", "A3 SCALE"],
    );
}

#[test]
fn overlapping_frames_can_migrate_to_a_third_format() {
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

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A2).expect("SHEETFORMAT A2");

    assert_eq!(
        outcome.objects.len(),
        17,
        "14 target lines plus 3 moved texts"
    );
    assert_only_template(&app, layout, SheetFormat::A2);
    assert_eq!(sheet_size(drawing(&app), layout), (594.0, 420.0));
    assert_eq!(texts_of(&app, layout).len(), 3);
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A2,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );
    assert_eq!(text_at(&app, layout, 293.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 356.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 293.0, 15.0), None);
}

#[test]
fn draw_order_of_the_overlapping_frames_does_not_change_the_result() {
    // A3 lines and texts are added first; A4 still wins recognition because it
    // is first in SheetFormat::ALL.
    let mut lines = template(SheetFormat::A3);
    lines.extend(template(SheetFormat::A4));
    let (mut app, mut session) = layout_app(&lines);
    let layout = LayoutId(1);
    add_titles(
        &mut app,
        layout,
        SheetFormat::A3,
        ["A3 TITLE", "A3 SHEET", "A3 SCALE"],
    );
    add_titles(
        &mut app,
        layout,
        SheetFormat::A4,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A4)
    );

    sheetformat(&mut app, &mut session, SheetFormat::A3).expect("SHEETFORMAT A3");

    assert_only_template(&app, layout, SheetFormat::A3);
    assert_eq!(texts_of(&app, layout).len(), 3);
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A3,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );
}

#[test]
fn same_format_overlap_is_cleaned_to_one_target_frame() {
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
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("clean A4");

    // The sheet is recognised as A4 but is not clean: the overlaid A3 frame is
    // residue and the A3 title texts are stale, so the same migration runs.
    assert!(outcome.changes.is_some(), "one validated transaction");
    assert_eq!(
        outcome.objects.len(),
        14,
        "14 target lines plus 3 source texts already at the A4 anchors"
    );
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "one revision"
    );
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");
    assert_only_template(&app, layout, SheetFormat::A4);
    assert_eq!(texts_of(&app, layout).len(), 3);
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A4,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );
    assert_eq!(text_at(&app, layout, 293.0, 33.0), None);
}

#[test]
fn complete_frame_plus_a_partial_target_edge_migrates_to_one_target_frame() {
    let mut lines = template(SheetFormat::A4);
    // Only the top border edge of A3 is already drawn (a partial frame).
    lines.push(template(SheetFormat::A3)[2]);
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
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A4)
    );
    assert!(
        has_segment(&app, layout, template(SheetFormat::A3)[2]),
        "the partial A3 target edge is present before migration"
    );
    assert_eq!(paper_lines(&app, layout).len(), 15);

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A3).expect("SHEETFORMAT A3");

    assert_eq!(
        outcome.objects.len(),
        17,
        "14 target lines plus 3 moved texts"
    );
    // The A4 frame, the partial A3 edge and the stale A3 texts are all gone;
    // the target writes 14 non-duplicated A3 lines.
    assert_only_template(&app, layout, SheetFormat::A3);
    assert_eq!(texts_of(&app, layout).len(), 3);
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A3,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );
}

#[test]
fn a_field_without_old_anchor_source_moves_its_standard_anchor_text_to_the_target() {
    let (mut app, mut session) = layout_app(&template(SheetFormat::A4));
    let layout = LayoutId(1);
    // Title and Scale have A4 sources; Sheet has no A4 anchor text, only a
    // hand-placed A2-anchor text (a standard anchor, so not clean and moved).
    add_title_text(&mut app, layout, DrawingTitleField::Title, 297.0, "T");
    add_title_text(&mut app, layout, DrawingTitleField::Scale, 297.0, "S");
    add_title_text(
        &mut app,
        layout,
        DrawingTitleField::Sheet,
        594.0,
        "A2 SHEET",
    );
    assert_eq!(
        text_at(&app, layout, 530.0, 33.0).as_deref(),
        Some("A2 SHEET")
    );

    sheetformat(&mut app, &mut session, SheetFormat::A3).expect("SHEETFORMAT A3");

    assert_only_template(&app, layout, SheetFormat::A3);
    assert_eq!(
        texts_of(&app, layout).len(),
        3,
        "no text deleted or invented at the target anchors"
    );
    assert_eq!(text_at(&app, layout, 293.0, 33.0).as_deref(), Some("T"));
    assert_eq!(text_at(&app, layout, 293.0, 15.0).as_deref(), Some("S"));
    assert_eq!(
        text_at(&app, layout, 356.0, 33.0).as_deref(),
        Some("A2 SHEET"),
        "the field with no old-anchor source moves its standard-anchor text"
    );
    assert_eq!(text_at(&app, layout, 530.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 233.0, 33.0), None);
    let fields = crate::drawing_title_fields(drawing(&app), layout);
    assert_eq!(
        fields
            .iter()
            .map(|field| (field.field.as_str(), field.value.as_str()))
            .collect::<Vec<_>>(),
        vec![("title", "T"), ("sheet", "A2 SHEET"), ("scale", "S")],
        "the Sheet field now has its text at the new anchor"
    );
}

#[test]
fn source_text_moves_and_target_and_other_standard_anchor_texts_are_deleted() {
    let (mut app, mut session) = layout_app(&template(SheetFormat::A4));
    let layout = LayoutId(1);
    add_title_text(
        &mut app,
        layout,
        DrawingTitleField::Title,
        297.0,
        "SRC TITLE",
    );
    add_title_text(
        &mut app,
        layout,
        DrawingTitleField::Title,
        420.0,
        "STALE A3",
    );
    add_title_text(
        &mut app,
        layout,
        DrawingTitleField::Title,
        594.0,
        "STALE A2",
    );
    assert_eq!(texts_of(&app, layout).len(), 3);

    sheetformat(&mut app, &mut session, SheetFormat::A3).expect("SHEETFORMAT A3");

    assert_only_template(&app, layout, SheetFormat::A3);
    assert_eq!(
        texts_of(&app, layout).len(),
        1,
        "the source moved and both stale standard-anchor texts were deleted"
    );
    assert_eq!(
        text_at(&app, layout, 293.0, 33.0).as_deref(),
        Some("SRC TITLE")
    );
    assert_eq!(text_at(&app, layout, 170.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 356.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 467.0, 33.0), None);
}

#[test]
fn non_template_lines_other_layers_models_and_off_anchor_texts_are_kept() {
    let mut lines = template(SheetFormat::A4);
    lines.extend(template(SheetFormat::A3));
    let (mut app, mut session) = layout_app(&lines);
    let layout = LayoutId(1);
    let custom: Seg = ((60.0, 120.0), (100.0, 140.0));
    add_line(&mut app, 0, SpaceId::Paper(layout), custom);
    // A non-layer-0 paper line and a model-space line sitting exactly on target
    // template coordinates are not standard template rows and stay.
    let layered: Seg = template(SheetFormat::A3)[0];
    add_line(&mut app, 1, SpaceId::Paper(layout), layered);
    let model: Seg = template(SheetFormat::A3)[1];
    add_line(&mut app, 0, SpaceId::Model, model);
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
    add_text_at(&mut app, layout, 20.0, 20.0, "NOTE");
    let model_before = model_lines(&app);
    assert_eq!(model_before.len(), 1);

    sheetformat(&mut app, &mut session, SheetFormat::A3).expect("SHEETFORMAT A3");

    let target = template(SheetFormat::A3);
    all_present(&app, layout, &target);
    for seg in &target {
        assert_eq!(count_segment(&app, layout, *seg), 1, "{seg:?}");
    }
    for other in SheetFormat::ALL {
        if other != SheetFormat::A3 {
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
        "the non-layer-0 line at a template coordinate is not a standard template row"
    );
    assert_eq!(
        model_lines(&app),
        model_before,
        "model-space lines at template coordinates are untouched"
    );
    assert_eq!(
        texts_of(&app, layout).len(),
        4,
        "3 moved title texts plus the off-anchor note"
    );
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A3,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );
    assert_eq!(
        text_at(&app, layout, 20.0, 20.0).as_deref(),
        Some("NOTE"),
        "a text dragged off every standard anchor is left alone"
    );
}

#[test]
fn overlapping_frames_keep_viewports_and_default_title_texts() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make(&mut app, &mut session);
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

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A3).expect("SHEETFORMAT A3");

    assert_eq!(
        outcome.objects.len(),
        17,
        "14 target lines plus 3 moved texts"
    );
    assert_only_template(&app, layout, SheetFormat::A3);
    assert_eq!(
        viewport_clips(&app, layout),
        viewports_before,
        "viewports keep their coordinates"
    );
    assert_eq!(sheet_size(drawing(&app), layout), (420.0, 297.0));
    assert_eq!(texts_of(&app, layout).len(), 3);
    assert_eq!(
        text_at(&app, layout, 293.0, 33.0).as_deref(),
        Some("YACR DRAWING"),
        "the A4 default title moved to the A3 anchor"
    );
    assert_eq!(
        text_at(&app, layout, 356.0, 33.0).as_deref(),
        Some("SHEET 1/1"),
        "the maintained page number moved and the A3 stale text was deleted"
    );
    assert!(text_at(&app, layout, 293.0, 15.0)
        .as_deref()
        .is_some_and(|text| text.starts_with("SCALE 1:")));
}
