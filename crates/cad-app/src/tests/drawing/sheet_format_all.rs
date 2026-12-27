//! `SHEETFORMAT <format> ALL`: migrate every drawing layout in one transaction.
//!
//! Each layout is recognised from its own drawn frame (`current_sheet_format`),
//! cleaned by the r162 rule and migrated to the target format; a layout already
//! clean at the target is skipped. A layout without any recognisable standard
//! frame refuses the whole command before any write. All migrated layouts share
//! one revision and one undo step, and the active space is left unchanged.

use super::*;
use crate::app_drawing_sheet::sheet_size;
use crate::drawing_title::{paper_text, DrawingTitleField};
use crate::tests::inquiry::app_from_builder;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Layout};
use cad_domain::{
    DatabaseId, EntityId, LayerId, LayoutId, ObjectId, Revision, SemanticGeometry, SpaceId,
};

pub(super) type Seg = ((f64, f64), (f64, f64));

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

/// Every layer-0 paper-space LINE of the layout.
pub(super) fn paper_lines(app: &Application, layout: LayoutId) -> Vec<Seg> {
    lines_on(app, layout, LayerId(0))
}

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

/// Exactly the 14 target template lines (each once) and no other standard
/// format's template line; custom layer-0 paper lines are not counted.
pub(super) fn assert_template_no_residue(app: &Application, layout: LayoutId, format: SheetFormat) {
    for seg in template(format) {
        assert_eq!(
            count_segment(app, layout, seg),
            1,
            "layout {} target line {seg:?} must exist exactly once",
            layout.0
        );
    }
    for other in SheetFormat::ALL {
        if other != format {
            for seg in template(other) {
                assert_eq!(
                    count_segment(app, layout, seg),
                    0,
                    "layout {} must keep no {} residue",
                    layout.0,
                    other.token()
                );
            }
        }
    }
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

pub(super) fn text_at(app: &Application, layout: LayoutId, x: f64, y: f64) -> Option<String> {
    texts_of(app, layout)
        .into_iter()
        .find(|(px, py, _)| (px - x).abs() <= 1e-9 && (py - y).abs() <= 1e-9)
        .map(|(_, _, text)| text)
}

fn assert_titles_at(app: &Application, layout: LayoutId, format: SheetFormat, values: [&str; 3]) {
    for (field, value) in DrawingTitleField::ALL.into_iter().zip(values) {
        let anchor = field.anchor_on(format.width());
        assert_eq!(
            text_at(app, layout, anchor.x, anchor.y).as_deref(),
            Some(value),
            "layout {} {} field at the {} anchor",
            layout.0,
            field.token(),
            format.token()
        );
    }
}

/// An app over the given manual layouts (id, name, layer-0 paper LINE
/// segments); the active space is the first layout's paper sheet. Layer 1
/// exists so non-template layer filtering can be exercised.
pub(super) fn multi_layout_app(layouts: &[(u128, &str, Vec<Seg>)]) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(1), "OTHER")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    for (layout_id, name, _) in layouts {
        b.insert_layout(Layout {
            id: LayoutId(*layout_id),
            name: (*name).into(),
            viewports: Vec::new(),
        })
        .unwrap();
    }
    let mut next_id = 1u128;
    for (layout_id, _, segments) in layouts {
        for (index, (a, c)) in segments.iter().enumerate() {
            let id = EntityId(next_id);
            next_id += 1;
            b.insert_entity(DbEntity {
                object: DbObject {
                    id: ObjectId(id.0),
                    type_key: "AcDbLine".into(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id,
                layer: LayerId(0),
                space: SpaceId::Paper(LayoutId(*layout_id)),
                geometry: SemanticGeometry::Line {
                    start: p3(a.0, a.1, 0.0),
                    end: p3(c.0, c.1, 0.0),
                },
                draw_order: index as i64,
            })
            .unwrap();
        }
    }
    let (app, mut session, _) = app_from_builder(b);
    if let Some((first, _, _)) = layouts.first() {
        session.active_space = SpaceId::Paper(LayoutId(*first));
    }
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

pub(super) fn sheetformat_all(
    app: &mut Application,
    session: &mut SessionState,
    format: SheetFormat,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::SheetFormat,
        CommandPayload::SheetFormatAll(format),
    )
}

pub(super) fn make_with_format(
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

pub(super) fn viewport_clips(app: &Application, layout: LayoutId) -> Vec<Vec<(f64, f64)>> {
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

fn add_titles(app: &mut Application, layout: LayoutId, format: SheetFormat, values: [&str; 3]) {
    for (field, value) in DrawingTitleField::ALL.into_iter().zip(values) {
        add_title_text(app, layout, field, format.width(), value);
    }
}

pub(super) fn rectangle(id: u128) -> Vec<DbEntity> {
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

pub(super) fn sheet_app(entities: Vec<DbEntity>) -> (Application, SessionState) {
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

#[test]
fn all_migrates_two_layouts_to_a2_and_one_undo_restores_both() {
    let layout1 = LayoutId(1);
    let layout2 = LayoutId(2);
    let custom1: Seg = ((60.0, 120.0), (100.0, 140.0));
    let custom2: Seg = ((80.0, 150.0), (120.0, 170.0));
    let mut lines1 = template(SheetFormat::A4);
    lines1.push(custom1);
    let mut lines2 = template(SheetFormat::A3);
    lines2.push(custom2);
    let (mut app, mut session) = multi_layout_app(&[(1, "Sheet1", lines1), (2, "Sheet2", lines2)]);
    add_titles(
        &mut app,
        layout1,
        SheetFormat::A4,
        ["L1 TITLE", "SHEET 1/2", "SCALE 1:1"],
    );
    add_titles(
        &mut app,
        layout2,
        SheetFormat::A3,
        ["L2 TITLE", "SHEET 2/2", "SCALE 1:2"],
    );
    let layered: Seg = template(SheetFormat::A3)[0];
    add_line(&mut app, 1, SpaceId::Paper(layout1), layered);
    let model: Seg = template(SheetFormat::A4)[1];
    add_line(&mut app, 0, SpaceId::Model, model);
    let layered_before = lines_on(&app, layout1, LayerId(1));
    let model_before = model_lines(&app);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();
    let before_active = session.active_space.clone();

    let outcome = sheetformat_all(&mut app, &mut session, SheetFormat::A2).expect("ALL A2");

    assert!(outcome.changes.is_some(), "one validated transaction");
    assert_eq!(
        outcome.objects.len(),
        34,
        "2 x 14 target lines plus 2 x 3 moved title texts"
    );
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "one revision for both layouts"
    );
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");
    assert_eq!(outcome.diagnostics.len(), 1, "one summary diagnostic");
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.sheet_format");
    for part in [
        "SHEETFORMAT A2 ALL",
        "migrated 2 of 2 layout(s) to A2",
        "28 border, view-frame and title-block lines replaced",
        "6 title text rows moved",
        "layout 1 A4 -> A2",
        "layout 2 A3 -> A2",
    ] {
        assert!(
            diagnostic.message.contains(part),
            "missing {part:?} in {}",
            diagnostic.message
        );
    }
    assert_eq!(
        session.active_space, before_active,
        "the active layout is not switched"
    );

    for layout in [layout1, layout2] {
        assert_template_no_residue(&app, layout, SheetFormat::A2);
        assert_eq!(paper_lines(&app, layout).len(), 15, "14 lines plus custom");
        assert_eq!(
            crate::current_sheet_format(drawing(&app), layout),
            Some(SheetFormat::A2)
        );
        assert_eq!(sheet_size(drawing(&app), layout), (594.0, 420.0));
        assert_eq!(texts_of(&app, layout).len(), 3, "three title texts");
    }
    assert!(paper_lines(&app, layout1)
        .iter()
        .any(|actual| seg_eq(*actual, custom1)));
    assert!(paper_lines(&app, layout2)
        .iter()
        .any(|actual| seg_eq(*actual, custom2)));
    assert_eq!(lines_on(&app, layout1, LayerId(1)), layered_before);
    assert_eq!(model_lines(&app), model_before);
    assert_titles_at(
        &app,
        layout1,
        SheetFormat::A2,
        ["L1 TITLE", "SHEET 1/2", "SCALE 1:1"],
    );
    assert_titles_at(
        &app,
        layout2,
        SheetFormat::A2,
        ["L2 TITLE", "SHEET 2/2", "SCALE 1:2"],
    );
    assert_eq!(text_at(&app, layout1, 170.0, 33.0), None, "old A4 anchor");
    assert_eq!(text_at(&app, layout2, 293.0, 33.0), None, "old A3 anchor");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 2),
        "the command and its undo each advance the revision"
    );
    assert_eq!(drawing(&app).entity_count(), before_entities);
    assert_template_no_residue(&app, layout1, SheetFormat::A4);
    assert_template_no_residue(&app, layout2, SheetFormat::A3);
    assert_eq!(paper_lines(&app, layout1).len(), 15);
    assert_eq!(paper_lines(&app, layout2).len(), 15);
    assert!(paper_lines(&app, layout1)
        .iter()
        .any(|actual| seg_eq(*actual, custom1)));
    assert!(paper_lines(&app, layout2)
        .iter()
        .any(|actual| seg_eq(*actual, custom2)));
    assert_titles_at(
        &app,
        layout1,
        SheetFormat::A4,
        ["L1 TITLE", "SHEET 1/2", "SCALE 1:1"],
    );
    assert_titles_at(
        &app,
        layout2,
        SheetFormat::A3,
        ["L2 TITLE", "SHEET 2/2", "SCALE 1:2"],
    );
    assert_eq!(texts_of(&app, layout1).len(), 3);
    assert_eq!(texts_of(&app, layout2).len(), 3);
    assert_eq!(sheet_size(drawing(&app), layout1), (297.0, 210.0));
    assert_eq!(sheet_size(drawing(&app), layout2), (420.0, 297.0));
    assert_eq!(
        session.active_space, before_active,
        "undo does not switch the active layout"
    );
}

#[test]
fn all_migrates_partial_and_dirty_layouts_and_skips_the_clean_target_layout() {
    let clean = LayoutId(1);
    let partial = LayoutId(2);
    let overlay = LayoutId(3);
    let missing = border(SheetFormat::A3)[0];
    let partial_a3: Vec<Seg> = template(SheetFormat::A3)
        .into_iter()
        .filter(|seg| *seg != missing)
        .collect();
    let mut overlay_a4 = template(SheetFormat::A4);
    overlay_a4.extend(template(SheetFormat::A3));
    let (mut app, mut session) = multi_layout_app(&[
        (1, "Clean", template(SheetFormat::A4)),
        (2, "Partial", partial_a3),
        (3, "Overlay", overlay_a4),
    ]);
    add_titles(
        &mut app,
        clean,
        SheetFormat::A4,
        ["CLEAN", "SHEET 1/3", "SCALE 1:1"],
    );
    add_titles(
        &mut app,
        partial,
        SheetFormat::A3,
        ["PARTIAL", "SHEET 2/3", "SCALE 1:2"],
    );
    add_titles(
        &mut app,
        overlay,
        SheetFormat::A4,
        ["OVERLAY", "SHEET 3/3", "SCALE 1:3"],
    );
    add_titles(
        &mut app,
        overlay,
        SheetFormat::A3,
        ["STALE", "SHEET 0/3", "SCALE 9:9"],
    );
    let clean_lines_before = paper_lines(&app, clean);
    let clean_texts_before = texts_of(&app, clean);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();

    let outcome = sheetformat_all(&mut app, &mut session, SheetFormat::A4).expect("ALL A4");

    assert!(outcome.changes.is_some(), "one validated transaction");
    assert_eq!(
        outcome.objects.len(),
        31,
        "2 x 14 target lines plus 3 moved title texts"
    );
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(outcome.diagnostics.len(), 1);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.sheet_format");
    for part in [
        "SHEETFORMAT A4 ALL",
        "migrated 2 of 3 layout(s) to A4",
        "28 border, view-frame and title-block lines replaced",
        "3 title text rows moved",
        "layout 2 A3 -> A4",
        "layout 3 A4 -> A4",
    ] {
        assert!(
            diagnostic.message.contains(part),
            "missing {part:?} in {}",
            diagnostic.message
        );
    }
    assert!(
        !diagnostic.message.contains("layout 1 "),
        "the clean target layout is skipped: {}",
        diagnostic.message
    );

    assert_eq!(
        paper_lines(&app, clean),
        clean_lines_before,
        "the skipped layout's lines are untouched"
    );
    assert_eq!(
        texts_of(&app, clean),
        clean_texts_before,
        "the skipped layout's title texts are untouched"
    );
    assert_titles_at(
        &app,
        clean,
        SheetFormat::A4,
        ["CLEAN", "SHEET 1/3", "SCALE 1:1"],
    );
    assert_template_no_residue(&app, partial, SheetFormat::A4);
    assert_titles_at(
        &app,
        partial,
        SheetFormat::A4,
        ["PARTIAL", "SHEET 2/3", "SCALE 1:2"],
    );
    assert_eq!(text_at(&app, partial, 293.0, 33.0), None, "old A3 anchor");
    assert_template_no_residue(&app, overlay, SheetFormat::A4);
    assert_titles_at(
        &app,
        overlay,
        SheetFormat::A4,
        ["OVERLAY", "SHEET 3/3", "SCALE 1:3"],
    );
    assert_eq!(
        texts_of(&app, overlay).len(),
        3,
        "the stale A3 title texts are deleted"
    );
    assert_eq!(
        text_at(&app, overlay, 293.0, 33.0),
        None,
        "the stale A3 title anchor is cleaned"
    );
    assert_eq!(sheet_size(drawing(&app), partial), (297.0, 210.0));
    assert_eq!(sheet_size(drawing(&app), overlay), (297.0, 210.0));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 2),
        "the command and its undo each advance the revision"
    );
    assert_eq!(drawing(&app).entity_count(), before_entities);
    assert_eq!(paper_lines(&app, clean), clean_lines_before);
    assert_eq!(texts_of(&app, clean), clean_texts_before);
    assert_eq!(
        paper_lines(&app, partial).len(),
        13,
        "the partial A3 frame is restored"
    );
    assert!(!has_segment(&app, partial, missing));
    assert_titles_at(
        &app,
        partial,
        SheetFormat::A3,
        ["PARTIAL", "SHEET 2/3", "SCALE 1:2"],
    );
    assert_eq!(
        paper_lines(&app, overlay).len(),
        28,
        "both overlaid frames are restored"
    );
    assert_eq!(
        texts_of(&app, overlay).len(),
        6,
        "both title sets are restored"
    );
    assert_titles_at(
        &app,
        overlay,
        SheetFormat::A3,
        ["STALE", "SHEET 0/3", "SCALE 9:9"],
    );
    assert_eq!(sheet_size(drawing(&app), partial), (420.0, 297.0));
}

#[test]
fn all_clean_target_layouts_are_unchanged_with_zero_writes_and_idempotent() {
    let layout1 = LayoutId(1);
    let layout2 = LayoutId(2);
    let (mut app, mut session) = multi_layout_app(&[
        (1, "Sheet1", template(SheetFormat::A4)),
        (2, "Sheet2", template(SheetFormat::A4)),
    ]);
    add_titles(
        &mut app,
        layout1,
        SheetFormat::A4,
        ["ONE", "SHEET 1/2", "SCALE 1:1"],
    );
    add_titles(
        &mut app,
        layout2,
        SheetFormat::A4,
        ["TWO", "SHEET 2/2", "SCALE 1:2"],
    );
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();

    for round in 0..2 {
        let outcome =
            sheetformat_all(&mut app, &mut session, SheetFormat::A4).expect("unchanged ALL A4");
        assert!(outcome.changes.is_none(), "no revision is fabricated");
        assert!(outcome.objects.is_empty());
        assert_eq!(outcome.diagnostics.len(), 1);
        let diagnostic = &outcome.diagnostics[0];
        assert_eq!(diagnostic.code, "drawing.sheet_format_unchanged");
        assert!(
            diagnostic
                .message
                .contains("all 2 layout(s) are already A4"),
            "round {round}: {}",
            diagnostic.message
        );
        assert_eq!(revision(&app), before_revision, "zero writes");
        assert_eq!(undo_depth(&app), before_undo, "no undo record");
        assert_eq!(drawing(&app).entity_count(), before_entities);
        assert_template_no_residue(&app, layout1, SheetFormat::A4);
        assert_template_no_residue(&app, layout2, SheetFormat::A4);
    }
}

#[test]
fn all_refuses_every_layout_when_one_layout_has_no_standard_frame() {
    let good = LayoutId(1);
    let frameless = LayoutId(2);
    let mut title_lines: Vec<Seg> = template(SheetFormat::A4)[8..14].to_vec();
    let custom: Seg = ((200.0, 100.0), (220.0, 120.0));
    title_lines.push(custom);
    let (mut app, mut session) = multi_layout_app(&[
        (1, "Good", template(SheetFormat::A4)),
        (2, "Frameless", title_lines),
    ]);
    add_titles(
        &mut app,
        good,
        SheetFormat::A4,
        ["GOOD", "SHEET 1/2", "SCALE 1:1"],
    );
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();

    let error = sheetformat_all(&mut app, &mut session, SheetFormat::A2).expect_err("no frame");
    let text = format!("{error}");
    assert!(text.contains("drawing.sheet_frame_missing"), "{text}");
    assert!(text.contains("layout 2 has no standard frame"), "{text}");
    assert_eq!(revision(&app), before_revision, "zero writes");
    assert_eq!(undo_depth(&app), before_undo, "no undo record");
    assert_eq!(drawing(&app).entity_count(), before_entities);
    assert_template_no_residue(&app, good, SheetFormat::A4);
    assert_titles_at(
        &app,
        good,
        SheetFormat::A4,
        ["GOOD", "SHEET 1/2", "SCALE 1:1"],
    );
    assert_eq!(paper_lines(&app, frameless).len(), 7);
    assert!(has_segment(&app, frameless, custom));
}

#[test]
fn all_cleans_a_same_format_overlay_and_a_second_run_is_unchanged() {
    let layout = LayoutId(1);
    let mut segments = template(SheetFormat::A4);
    segments.extend(template(SheetFormat::A3));
    let (mut app, mut session) = multi_layout_app(&[(1, "Overlay", segments)]);
    add_titles(
        &mut app,
        layout,
        SheetFormat::A4,
        ["A4 TITLE", "SHEET 1/1", "SCALE 1:1"],
    );
    add_titles(
        &mut app,
        layout,
        SheetFormat::A3,
        ["A3 TITLE", "SHEET 0/1", "SCALE 1:2"],
    );
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    assert_eq!(paper_lines(&app, layout).len(), 28);
    assert_eq!(texts_of(&app, layout).len(), 6);

    let outcome = sheetformat_all(&mut app, &mut session, SheetFormat::A4).expect("ALL A4");

    assert!(outcome.changes.is_some(), "the overlay is cleaned");
    assert_eq!(
        outcome.objects.len(),
        14,
        "14 target lines; the A4 source texts already sit at the target anchors"
    );
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(drawing(&app).entity_count(), 17);
    assert_eq!(outcome.diagnostics.len(), 1);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.sheet_format");
    for part in [
        "SHEETFORMAT A4 ALL",
        "migrated 1 of 1 layout(s) to A4",
        "14 border, view-frame and title-block lines replaced",
        "0 title text rows moved",
        "layout 1 A4 -> A4",
    ] {
        assert!(
            diagnostic.message.contains(part),
            "missing {part:?} in {}",
            diagnostic.message
        );
    }
    assert_template_no_residue(&app, layout, SheetFormat::A4);
    assert_eq!(paper_lines(&app, layout).len(), 14);
    assert_eq!(texts_of(&app, layout).len(), 3);
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A4,
        ["A4 TITLE", "SHEET 1/1", "SCALE 1:1"],
    );
    assert_eq!(text_at(&app, layout, 293.0, 33.0), None);

    let clean_revision = revision(&app);
    let clean_undo = undo_depth(&app);
    let clean_entities = drawing(&app).entity_count();
    let clean = sheetformat_all(&mut app, &mut session, SheetFormat::A4).expect("unchanged ALL");
    assert!(clean.changes.is_none());
    assert!(clean.objects.is_empty());
    assert_eq!(revision(&app), clean_revision);
    assert_eq!(undo_depth(&app), clean_undo);
    assert_eq!(drawing(&app).entity_count(), clean_entities);
    assert!(clean.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format_unchanged"
            && diagnostic
                .message
                .contains("all 1 layout(s) are already A4")
    }));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(
        paper_lines(&app, layout).len(),
        28,
        "the overlay is restored"
    );
    assert_eq!(texts_of(&app, layout).len(), 6, "both title sets restored");
    assert_eq!(undo_depth(&app), before_undo);
}
