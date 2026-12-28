//! Multi-sheet drawings: `NEWSHEET` appends another A4 sheet, and BOM/section
//! state stays per sheet.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{BlockDefinition, Layer};

fn rectangle_lines(b: &mut DrawingDatabaseBuilder) {
    for (id, a, c) in [
        (1u128, (0.0, 0.0), (100.0, 0.0)),
        (2, (100.0, 0.0), (100.0, 60.0)),
        (3, (100.0, 60.0), (0.0, 60.0)),
        (4, (0.0, 60.0), (0.0, 0.0)),
    ] {
        b.insert_entity(ent(
            id,
            SemanticGeometry::Line {
                start: point(a.0, a.1),
                end: point(c.0, c.1),
            },
            id as i64,
        ))
        .unwrap();
    }
}

fn base_builder() -> DrawingDatabaseBuilder {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    rectangle_lines(&mut b);
    b
}

fn bom_builder() -> DrawingDatabaseBuilder {
    let mut b = base_builder();
    b.insert_block(BlockDefinition {
        id: cad_domain::BlockId(10),
        entities: vec![EntityId(20)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(cad_domain::BlockId(10), "PART_A", point(0.0, 0.0))
        .unwrap();
    let mut child = ent(
        20,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(10.0, 0.0),
        },
        20,
    );
    child.space = SpaceId::Block(cad_domain::BlockId(10));
    b.insert_entity(child).unwrap();
    for (id, at) in [(30u128, 0.0), (31, 20.0)] {
        b.insert_entity(ent(
            id,
            SemanticGeometry::Insert {
                block: cad_domain::BlockId(10),
                transform: cad_domain::Transform3::translation(point(at, 0.0)),
                attributes: Vec::new(),
            },
            id as i64,
        ))
        .unwrap();
    }
    b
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

fn layouts(app: &Application) -> Vec<(LayoutId, String, usize)> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .map(|layout| (layout.id, layout.name.clone(), layout.viewports.len()))
        .collect()
}

#[test]
fn newsheet_appends_named_a4_sheets_and_switches_to_the_new_one() {
    let (mut app, mut session, _) = app_from_builder(base_builder());
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("first sheet");
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("second sheet");
    let sheets = layouts(&app);
    assert_eq!(sheets.len(), 2);
    assert_eq!(sheets[0].1, "Sheet1");
    assert_eq!(sheets[1].1, "Sheet2");
    assert_eq!(sheets[1].2, 1, "one model viewport");
    assert!(matches!(
        session.active_space,
        SpaceId::Paper(id) if id == sheets[1].0
    ));
    let paper_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(sheets[1].0))
        .count();
    assert_eq!(paper_entities, 17, "frame + title block + three TEXT rows");
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("third sheet");
    assert_eq!(layouts(&app).len(), 3);
    assert_eq!(layouts(&app)[2].1, "Sheet3");
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(
        layouts(&app).len(),
        2,
        "one undo removes the appended sheet"
    );
}

#[test]
fn bom_rows_and_templates_stay_per_sheet() {
    let (mut app, mut session, _) = app_from_builder(bom_builder());
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("sheet 1");
    run(
        &mut app,
        &mut session,
        CommandId::DrawBom,
        CommandPayload::None,
    )
    .expect("bom 1");
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("sheet 2");
    run(
        &mut app,
        &mut session,
        CommandId::DrawBom,
        CommandPayload::None,
    )
    .expect("bom 2");
    let sheets: Vec<LayoutId> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .map(|layout| layout.id)
        .collect();
    assert_eq!(session.drawing_bom.len(), 2, "one table per sheet");
    assert_eq!(session.drawing_bom[0].sheet, sheets[0]);
    assert_eq!(session.drawing_bom[1].sheet, sheets[1]);
    // Edit the second sheet's table only.
    run(
        &mut app,
        &mut session,
        CommandId::BomSet,
        CommandPayload::BomSet(crate::BomSetInput {
            item: 1,
            field: "QTY".into(),
            value: "5".into(),
        }),
    )
    .expect("edit sheet 2");
    run(
        &mut app,
        &mut session,
        CommandId::BomTemplate,
        CommandPayload::BomTemplate(crate::BomTemplateInput {
            field: "HEADER".into(),
            slot: Some("PART".into()),
            value: "PART NAME".into(),
        }),
    )
    .expect("template sheet 2");
    let first = session
        .drawing_bom
        .iter()
        .find(|table| table.sheet == sheets[0])
        .expect("sheet 1 table");
    let second = session
        .drawing_bom
        .iter()
        .find(|table| table.sheet == sheets[1])
        .expect("sheet 2 table");
    assert_eq!(first.rows[0].quantity, 2, "sheet 1 keeps the derived count");
    assert_eq!(
        first.template.headers[1], "PART",
        "sheet 1 keeps the default header"
    );
    assert_eq!(second.rows[0].quantity, 5);
    assert_eq!(second.template.headers[1], "PART NAME");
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

#[test]
fn section_and_detail_layers_stay_on_their_own_sheet() {
    let mut b = base_builder();
    b.insert_entity(box_body(10)).unwrap();
    // A real model LINE inside the sheet-2 detail boundary: the detail view
    // copies top-model geometry only, never another sheet's section copies.
    b.insert_entity(ent(
        55,
        SemanticGeometry::Line {
            start: point(15.0, 15.0),
            end: point(25.0, 25.0),
        },
        55,
    ))
    .unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("sheet 1");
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
    .expect("section on sheet 1");
    let section_1 = app.workspace.documents[&DocumentId(1)]
        .drawing
        .layers()
        .find(|layer| layer.name.starts_with("SECTION_"))
        .expect("section layer")
        .id;
    let cutmark_1 = app.workspace.documents[&DocumentId(1)]
        .drawing
        .layers()
        .find(|layer| layer.name.starts_with("CUTMARK_"))
        .expect("cut marker layer")
        .id;
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("sheet 2");
    let sheets: Vec<LayoutId> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .map(|layout| layout.id)
        .collect();
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let sheet_2 = drawing.layout(sheets[1]).expect("sheet 2");
    assert_eq!(
        sheet_2.viewports[0].layer_overrides.get(&section_1),
        Some(&true),
        "sheet 2 freezes sheet 1's section copies"
    );
    assert_eq!(
        sheet_2.viewports[0].layer_overrides.get(&cutmark_1),
        Some(&true),
        "sheet 2 hides sheet 1's cut marker"
    );
    // A section on the second sheet is allowed and cross-frozen on the first.
    run(
        &mut app,
        &mut session,
        CommandId::SectionView,
        CommandPayload::SectionView(crate::SectionViewInput {
            start: [0.0, 10.0],
            end: [100.0, 10.0],
            hatch_angle_deg: None,
            hatch_scale: None,
            view_scale: None,
            pattern: None,
        }),
    )
    .expect("section on sheet 2");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let sections: Vec<LayerId> = drawing
        .layers()
        .filter(|layer| layer.name.starts_with("SECTION_"))
        .map(|layer| layer.id)
        .collect();
    assert_eq!(sections.len(), 2);
    let cutmarks: Vec<LayerId> = sections
        .iter()
        .map(|section| LayerId(section.0 + 1))
        .collect();
    for mark in &cutmarks {
        assert!(
            drawing
                .layers()
                .any(|layer| layer.id == *mark && layer.name == format!("CUTMARK_{}", mark.0)),
            "each section layer owns its cut marker layer"
        );
    }
    for sheet in [sheets[0], sheets[1]] {
        let layout = drawing.layout(sheet).expect("sheet");
        for section in &sections {
            let shown_here = layout
                .viewports
                .iter()
                .any(|viewport| !viewport.layer_overrides.contains_key(section));
            let own = if sheet == sheets[0] {
                *section == sections[0]
            } else {
                *section == sections[1]
            };
            assert_eq!(
                shown_here, own,
                "sheet {sheet:?} shows only its own section"
            );
        }
        for (index, mark) in cutmarks.iter().enumerate() {
            let shown_here = layout
                .viewports
                .iter()
                .any(|viewport| !viewport.layer_overrides.contains_key(mark));
            let own = if sheet == sheets[0] {
                index == 0
            } else {
                index == 1
            };
            assert_eq!(
                shown_here, own,
                "sheet {sheet:?} shows only its own cut marker"
            );
        }
    }
    // A detail on sheet 2 is frozen on sheet 1 too.
    run(
        &mut app,
        &mut session,
        CommandId::DetailView,
        CommandPayload::DetailView(crate::DetailViewInput::Circle {
            center: [20.0, 20.0],
            radius: 15.0,
            scale: None,
        }),
    )
    .expect("detail on sheet 2");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let detail = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("detail layer")
        .id;
    let detailmark = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAILMARK_"))
        .expect("detail marker layer")
        .id;
    let sheet_1 = drawing.layout(sheets[0]).expect("sheet 1");
    assert!(sheet_1
        .viewports
        .iter()
        .all(|viewport| viewport.layer_overrides.get(&detail) == Some(&true)));
    assert!(sheet_1
        .viewports
        .iter()
        .all(|viewport| viewport.layer_overrides.get(&detailmark) == Some(&true)));
}

#[test]
fn bomcolumn_rerenders_every_sheet_table() {
    let (mut app, mut session, _) = app_from_builder(bom_builder());
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("sheet 1");
    run(
        &mut app,
        &mut session,
        CommandId::DrawBom,
        CommandPayload::None,
    )
    .expect("bom 1");
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("sheet 2");
    run(
        &mut app,
        &mut session,
        CommandId::DrawBom,
        CommandPayload::None,
    )
    .expect("bom 2");
    run(
        &mut app,
        &mut session,
        CommandId::BomColumn,
        CommandPayload::BomColumn(crate::BomColumnInput {
            action: "ADD".into(),
            key: "DESCRIPTION".into(),
            header: "DESCRIPTION".into(),
        }),
    )
    .expect("column");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    for layout in drawing.layouts() {
        let has_header = drawing.entities().any(|entity| {
            entity.space == SpaceId::Paper(layout.id)
                && matches!(&entity.geometry, SemanticGeometry::Text { text, .. } if text == "DESCRIPTION")
        });
        assert!(
            has_header,
            "sheet {:?} re-rendered with the new column",
            layout.id
        );
    }
}

#[test]
fn newsheet_accepts_a_sheet_format_and_bare_newsheet_stays_a4() {
    let (mut app, mut session, _) = app_from_builder(base_builder());
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("first sheet");
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::SheetFormat(crate::SheetFormat::A2),
    )
    .expect("A2 sheet");
    let sheets = layouts(&app);
    assert_eq!(sheets.len(), 2);
    assert_eq!(sheets[0].1, "Sheet1");
    assert_eq!(sheets[1].1, "Sheet2");
    assert_eq!(sheets[1].2, 1, "one model viewport");
    assert!(matches!(
        session.active_space,
        SpaceId::Paper(id) if id == sheets[1].0
    ));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let sheet2 = sheets[1].0;
    let segments: Vec<((f64, f64), (f64, f64))> = drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(sheet2))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some(((start.x, start.y), (end.x, end.y))),
            _ => None,
        })
        .collect();
    // A2 is 594 x 420: outer border 10..584 by 10..410; the view frame grows
    // with the sheet to (30,60)-(574,400). Title block left = 594 - 130 = 464.
    for (a, b) in [
        ((10.0, 10.0), (584.0, 10.0)),
        ((584.0, 10.0), (584.0, 410.0)),
        ((584.0, 410.0), (10.0, 410.0)),
        ((10.0, 410.0), (10.0, 10.0)),
        ((30.0, 60.0), (574.0, 60.0)),
        ((574.0, 60.0), (574.0, 400.0)),
        ((574.0, 400.0), (30.0, 400.0)),
        ((30.0, 400.0), (30.0, 60.0)),
        ((464.0, 10.0), (584.0, 10.0)),
        ((584.0, 10.0), (584.0, 48.0)),
        ((584.0, 48.0), (464.0, 48.0)),
        ((464.0, 48.0), (464.0, 10.0)),
        ((464.0, 29.0), (584.0, 29.0)),
        ((527.0, 10.0), (527.0, 48.0)),
    ] {
        assert!(segments.contains(&(a, b)), "missing A2 line {a:?}->{b:?}");
    }
    let texts: Vec<(f64, f64, String)> = drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(sheet2))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { position, text, .. } => {
                Some((position.x, position.y, text.clone()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(texts.len(), 3);
    assert_eq!(texts[0], (467.0, 33.0, "YACR DRAWING".to_string()));
    assert_eq!(texts[1], (530.0, 33.0, "SHEET 2/2".to_string()));
    assert_eq!((texts[2].0, texts[2].1), (467.0, 15.0));
    assert!(texts[2].2.starts_with("SCALE 1:"), "{}", texts[2].2);
    let paper_entities = drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(sheet2))
        .count();
    assert_eq!(paper_entities, 17, "frame + title block + three TEXT rows");
    let clip = &drawing.layout(sheet2).expect("A2 sheet").viewports[0].clip;
    assert_eq!((clip[0].x, clip[0].y), (30.0, 60.0));
    assert_eq!((clip[2].x, clip[2].y), (574.0, 400.0));

    // A bare NEWSHEET keeps the historical A4 sheet.
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("third sheet");
    let sheets = layouts(&app);
    assert_eq!(sheets.len(), 3);
    assert_eq!(sheets[2].1, "Sheet3");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let sheet3 = sheets[2].0;
    let a4_segments: Vec<((f64, f64), (f64, f64))> = drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(sheet3))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some(((start.x, start.y), (end.x, end.y))),
            _ => None,
        })
        .collect();
    for (a, b) in [
        ((10.0, 10.0), (287.0, 10.0)),
        ((287.0, 10.0), (287.0, 200.0)),
        ((287.0, 200.0), (10.0, 200.0)),
        ((10.0, 200.0), (10.0, 10.0)),
        ((167.0, 10.0), (287.0, 10.0)),
        ((230.0, 10.0), (230.0, 48.0)),
    ] {
        assert!(
            a4_segments.contains(&(a, b)),
            "missing A4 line {a:?}->{b:?}"
        );
    }
}

#[test]
fn newsheet_refuses_a_payload_other_than_none_or_sheet_format() {
    let (mut app, mut session, _) = app_from_builder(base_builder());
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("first sheet");
    let error = run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::Points(vec![point(0.0, 0.0)]),
    )
    .expect_err("wrong payload");
    let text = format!("{error}");
    assert!(text.contains("drawing.sheet_payload"), "{text}");
    assert!(
        text.contains("NEWSHEET takes an optional sheet format A4, A3, A2, A1 or A0"),
        "{text}"
    );
    assert_eq!(layouts(&app).len(), 1, "no sheet appended on refusal");
}
