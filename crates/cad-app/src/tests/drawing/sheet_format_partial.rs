//! `current_sheet_format` / `SHEETFORMAT` on a sheet with an incomplete border.
//!
//! A complete four-line border still wins first in `SheetFormat::ALL` order.
//! Without one, the format is recognised from whichever standard border edges
//! remain (a single edge is already unique among the twenty template border
//! segments); a tie between formats or no border line at all stays unrecognised
//! (`drawing.sheet_frame_missing`). `SHEETFORMAT` then replaces every remaining
//! old template line with the target's fourteen lines, keeps every non-template
//! row, and moves only the title texts still at their old anchors.

use super::*;
use crate::app_drawing_sheet::sheet_size;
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

#[test]
fn a_partial_border_still_identifies_the_a3_format() {
    let a3 = border(SheetFormat::A3);
    for missing in 0..4 {
        let (mut app, mut session) = sheet_app(rectangle(10));
        make_with_format(&mut app, &mut session, SheetFormat::A3);
        let layout = active_layout(&session);
        delete_lines(&mut app, layout, &[a3[missing]]);
        assert_eq!(
            crate::current_sheet_format(drawing(&app), layout),
            Some(SheetFormat::A3),
            "A3 missing border {missing}"
        );
        assert_eq!(
            sheet_size(drawing(&app), layout),
            (420.0, 297.0),
            "A3 missing border {missing}"
        );
        let kept: Vec<Seg> = a3
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != missing)
            .map(|(_, seg)| *seg)
            .collect();
        all_present(&app, layout, &kept);
        none_present(&app, layout, &[a3[missing]]);
    }
    for first in 0..4 {
        for second in (first + 1)..4 {
            let (mut app, mut session) = sheet_app(rectangle(10));
            make_with_format(&mut app, &mut session, SheetFormat::A3);
            let layout = active_layout(&session);
            delete_lines(&mut app, layout, &[a3[first], a3[second]]);
            assert_eq!(
                crate::current_sheet_format(drawing(&app), layout),
                Some(SheetFormat::A3),
                "A3 missing borders {first} and {second}"
            );
            assert_eq!(
                sheet_size(drawing(&app), layout),
                (420.0, 297.0),
                "A3 missing borders {first} and {second}"
            );
        }
    }
    for kept in 0..4 {
        let (mut app, mut session) = sheet_app(rectangle(10));
        make_with_format(&mut app, &mut session, SheetFormat::A3);
        let layout = active_layout(&session);
        let removed: Vec<Seg> = (0..4)
            .filter(|index| *index != kept)
            .map(|index| a3[index])
            .collect();
        delete_lines(&mut app, layout, &removed);
        assert_eq!(
            crate::current_sheet_format(drawing(&app), layout),
            Some(SheetFormat::A3),
            "A3 with only border {kept}"
        );
        assert!(has_segment(&app, layout, a3[kept]));
        none_present(&app, layout, &removed);
    }
    // Two A3 border edges beat one A4 border edge: the unique maximum wins.
    let (app, _) = layout_app(&[
        border(SheetFormat::A3)[0],
        border(SheetFormat::A3)[2],
        border(SheetFormat::A4)[3],
    ]);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), LayoutId(1)),
        Some(SheetFormat::A3),
        "two A3 border edges beat one A4 border edge"
    );
}

#[test]
fn every_single_template_border_edge_identifies_its_format_in_either_direction() {
    for format in SheetFormat::ALL {
        for edge in border(format) {
            let (app, _) = layout_app(&[(edge.1, edge.0)]);
            assert_eq!(
                crate::current_sheet_format(drawing(&app), LayoutId(1)),
                Some(format),
                "reversed edge {edge:?} is only a {} border",
                format.token()
            );
        }
    }
}

#[test]
fn sheetformat_migrates_a_sheet_whose_border_is_incomplete() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make_with_format(&mut app, &mut session, SheetFormat::A3);
    let layout = active_layout(&session);
    set_title(&mut app, &mut session, "PARTIAL");
    set_scale(&mut app, &mut session, "SCALE 2:1");
    execute(
        &mut app,
        &mut session,
        CommandId::DrawView,
        CommandPayload::DrawingView(crate::DrawingViewInput {
            direction: "FRONT".into(),
            scale: 1.0,
            rotate: None,
            hidden: false,
        }),
    )
    .expect("DRAWVIEW FRONT");
    let custom: Seg = ((60.0, 120.0), (100.0, 140.0));
    add_paper_line(&mut app, layout, custom);
    let view_layer = drawing(&app)
        .layers()
        .find(|layer| layer.name == "VIEW_FRONT")
        .expect("VIEW_FRONT layer")
        .id;
    let view_lines_before = front_view_lines(&app, view_layer);
    assert!(!view_lines_before.is_empty());
    let viewports_before = viewport_clips(&app, layout);
    assert_eq!(viewports_before.len(), 2, "MAKEDRAWING + DRAWVIEW FRONT");
    let a3_border = border(SheetFormat::A3);
    delete_lines(&mut app, layout, &[a3_border[0], a3_border[2]]);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A3),
        "A3 with its bottom and top borders missing"
    );
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A2).expect("SHEETFORMAT A2");
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "one revision"
    );
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");
    assert_eq!(
        outcome.objects.len(),
        17,
        "14 target template lines plus the 3 title texts"
    );
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A3 -> A2")
            && diagnostic
                .message
                .contains("14 border, view-frame and title-block lines replaced")
    }));

    let a2 = template(SheetFormat::A2);
    let a3 = template(SheetFormat::A3);
    none_present(&app, layout, &a3);
    all_present(&app, layout, &a2);
    assert_eq!(
        paper_lines(&app, layout).len(),
        15,
        "14 target template lines plus the custom layer-0 paper line"
    );
    for (index, (seg, expected_order)) in a2.iter().zip(0i64..14).enumerate() {
        let entity = line_entity_at(&app, layout, *seg);
        assert_eq!(entity.layer, LayerId(0), "line {index}");
        assert_eq!(entity.space, SpaceId::Paper(layout), "line {index}");
        assert_eq!(entity.object.type_key, "AcDbLine", "line {index}");
        assert_eq!(entity.draw_order, expected_order, "line {index}");
    }
    assert!(has_segment(&app, layout, custom), "non-template line kept");
    assert_eq!(
        front_view_lines(&app, view_layer),
        view_lines_before,
        "projected view lines keep their coordinates"
    );
    assert_eq!(
        viewport_clips(&app, layout),
        viewports_before,
        "viewports keep their coordinates"
    );
    let fields = crate::drawing_title_fields(drawing(&app), layout);
    assert_eq!(
        fields
            .iter()
            .map(|field| (field.field.as_str(), field.value.as_str()))
            .collect::<Vec<_>>(),
        vec![
            ("title", "PARTIAL"),
            ("sheet", "SHEET 1/1"),
            ("scale", "SCALE 2:1")
        ]
    );
    assert_eq!(
        text_at(&app, layout, 467.0, 33.0).as_deref(),
        Some("PARTIAL")
    );
    assert_eq!(
        text_at(&app, layout, 530.0, 33.0).as_deref(),
        Some("SHEET 1/1")
    );
    assert_eq!(
        text_at(&app, layout, 467.0, 15.0).as_deref(),
        Some("SCALE 2:1")
    );
    assert_eq!(text_at(&app, layout, 293.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 356.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 293.0, 15.0), None);
    assert_eq!(sheet_size(drawing(&app), layout), (594.0, 420.0));
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A2)
    );

    // One undo restores the old partial A3 frame (still missing its two
    // borders), the custom line, the views/viewports and the title positions.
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
    let kept_a3: Vec<Seg> = a3
        .iter()
        .copied()
        .filter(|seg| *seg != a3_border[0] && *seg != a3_border[2])
        .collect();
    all_present(&app, layout, &kept_a3);
    none_present(&app, layout, &[a3_border[0], a3_border[2]]);
    none_present(&app, layout, &a2);
    assert_eq!(
        paper_lines(&app, layout).len(),
        13,
        "12 restored template lines plus the custom line"
    );
    assert!(has_segment(&app, layout, custom));
    assert_eq!(sheet_size(drawing(&app), layout), (420.0, 297.0));
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A3)
    );
    assert_eq!(
        text_at(&app, layout, 293.0, 33.0).as_deref(),
        Some("PARTIAL")
    );
    assert_eq!(
        text_at(&app, layout, 356.0, 33.0).as_deref(),
        Some("SHEET 1/1")
    );
    assert_eq!(
        text_at(&app, layout, 293.0, 15.0).as_deref(),
        Some("SCALE 2:1")
    );
    assert_eq!(text_at(&app, layout, 467.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 530.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 467.0, 15.0), None);
    assert_eq!(front_view_lines(&app, view_layer), view_lines_before);
    assert_eq!(viewport_clips(&app, layout), viewports_before);
}

#[test]
fn sheetformat_same_format_repairs_a_partial_frame_and_another_run_is_unchanged() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make_with_format(&mut app, &mut session, SheetFormat::A3);
    let layout = active_layout(&session);
    let missing = border(SheetFormat::A3)[0];
    delete_lines(&mut app, layout, &[missing]);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();
    assert_eq!(paper_lines(&app, layout).len(), 13);

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A3).expect("repair A3");
    assert!(
        outcome.changes.is_some(),
        "the partial same-format sheet is cleaned and completed"
    );
    assert_eq!(
        outcome.objects.len(),
        14,
        "14 target lines; the three default title texts already sit at the A3 anchors"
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
    all_present(&app, layout, &template(SheetFormat::A3));
    assert_eq!(paper_lines(&app, layout).len(), 14);
    assert_eq!(drawing(&app).entity_count(), before_entities + 1);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A3)
    );

    // Once repaired the sheet is clean: another same-format command is a
    // zero-write no-op.
    let clean_revision = revision(&app);
    let clean_undo = undo_depth(&app);
    let clean_outcome = sheetformat(&mut app, &mut session, SheetFormat::A3).expect("unchanged A3");
    assert!(clean_outcome.changes.is_none());
    assert!(clean_outcome.objects.is_empty());
    assert_eq!(revision(&app), clean_revision);
    assert_eq!(undo_depth(&app), clean_undo);
    assert!(clean_outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format_unchanged"
            && diagnostic.message.contains("already A3")
    }));

    // One undo restores the partial frame and its original entity count.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(undo_depth(&app), before_undo);
    assert!(
        !has_segment(&app, layout, missing),
        "undo restores the partial frame"
    );
    assert_eq!(paper_lines(&app, layout).len(), 13);
    assert_eq!(drawing(&app).entity_count(), before_entities);
}

#[test]
fn sheetformat_refuses_a_sheet_with_only_non_border_lines() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make_with_format(&mut app, &mut session, SheetFormat::A3);
    let layout = active_layout(&session);
    let custom: Seg = ((60.0, 120.0), (100.0, 140.0));
    add_paper_line(&mut app, layout, custom);
    delete_lines(&mut app, layout, &border(SheetFormat::A3));
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        None,
        "no border template line remains"
    );
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();

    let error = sheetformat(&mut app, &mut session, SheetFormat::A2).expect_err("no border line");
    let text = format!("{error}");
    assert!(text.contains("drawing.sheet_frame_missing"), "{text}");
    assert_eq!(revision(&app), before_revision, "zero writes");
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(drawing(&app).entity_count(), before_entities);
    assert_eq!(
        paper_lines(&app, layout).len(),
        11,
        "10 remaining template lines plus the custom line"
    );
    assert!(has_segment(&app, layout, custom));
    let non_border: Vec<Seg> = template(SheetFormat::A3)[4..14].to_vec();
    all_present(&app, layout, &non_border);
}

#[test]
fn ambiguous_residual_borders_are_not_recognized_and_sheetformat_refuses() {
    // A3 top border plus A4 bottom border: one matched border segment each.
    let (mut app, mut session) =
        layout_app(&[border(SheetFormat::A3)[2], border(SheetFormat::A4)[0]]);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), LayoutId(1)),
        None,
        "one A3 edge plus one A4 edge ties"
    );
    let before_revision = revision(&app);
    let before_entities = drawing(&app).entity_count();
    let error = sheetformat(&mut app, &mut session, SheetFormat::A2).expect_err("ambiguous");
    let text = format!("{error}");
    assert!(text.contains("drawing.sheet_frame_missing"), "{text}");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(drawing(&app).entity_count(), before_entities);
    assert_eq!(paper_lines(&app, LayoutId(1)).len(), 2);

    // Two border edges of A3 and two of A4 tie as well; A4 view-frame and
    // title-block lines present in the layout never break the tie.
    let a4 = template(SheetFormat::A4);
    let mut segments = vec![
        border(SheetFormat::A3)[0],
        border(SheetFormat::A3)[2],
        border(SheetFormat::A4)[1],
        border(SheetFormat::A4)[3],
    ];
    segments.extend_from_slice(&a4[4..14]);
    let (app, _) = layout_app(&segments);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), LayoutId(1)),
        None,
        "two A3 edges plus two A4 edges tie even with A4 non-border lines"
    );
}

#[test]
fn multiple_complete_frames_report_the_first_format_in_all_order() {
    let mut segments: Vec<Seg> = border(SheetFormat::A3).to_vec();
    segments.extend(border(SheetFormat::A4));
    let (app, _) = layout_app(&segments);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), LayoutId(1)),
        Some(SheetFormat::A4),
        "A4 is first in SheetFormat::ALL even when the A3 frame was drawn first"
    );

    let mut segments: Vec<Seg> = border(SheetFormat::A2).to_vec();
    segments.extend(border(SheetFormat::A3));
    let (app, _) = layout_app(&segments);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), LayoutId(1)),
        Some(SheetFormat::A3),
        "A3 is first in SheetFormat::ALL when A4 is absent"
    );

    let mut segments: Vec<Seg> = border(SheetFormat::A3).to_vec();
    segments.extend(border(SheetFormat::A4));
    let (mut app, mut session) = layout_app(&segments);
    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("repair A4");
    // Recognised as A4 (first complete frame in ALL order) but not clean: only
    // the two borders are drawn and the A3 border is residue, so the migration
    // replaces them with the complete A4 template.
    assert!(outcome.changes.is_some(), "one validated transaction");
    assert_eq!(
        outcome.objects.len(),
        14,
        "the complete A4 template lines; the fixture has no title texts"
    );
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A4 -> A4")
            && diagnostic.message.contains("0 title text rows moved")
    }));
    assert_eq!(paper_lines(&app, LayoutId(1)).len(), 14);
    all_present(&app, LayoutId(1), &template(SheetFormat::A4));
    none_present(&app, LayoutId(1), &border(SheetFormat::A3));
}

#[test]
fn partial_border_recognition_agrees_with_the_derived_sheet_width() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make_with_format(&mut app, &mut session, SheetFormat::A3);
    let layout = active_layout(&session);
    delete_lines(&mut app, layout, &[border(SheetFormat::A3)[0]]);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A3)
    );
    assert_eq!(sheet_size(drawing(&app), layout), (420.0, 297.0));
    assert_eq!(
        crate::drawing_title::sheet_width(drawing(&app), layout),
        420.0,
        "the r156 sheet_size drives the title anchor width"
    );
    let fields = crate::drawing_title_fields(drawing(&app), layout);
    assert_eq!(
        fields
            .iter()
            .map(|field| field.field.as_str())
            .collect::<Vec<_>>(),
        vec!["title", "sheet", "scale"]
    );
}
