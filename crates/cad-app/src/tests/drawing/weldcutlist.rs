//! `WELDCUTLIST <x> <y>`: one static paper cut-list table derived from the
//! weldment member rows.
//!
//! The table owns `draw_order = 900` on the active sheet, so a re-run replaces
//! exactly its own rows and one undo removes them.

use super::*;
use crate::tests::inquiry::app_from_builder;

fn line(id: u128, a: (f64, f64), b: (f64, f64)) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Line {
            start: p3(a.0, a.1, 0.0),
            end: p3(b.0, b.1, 0.0),
        },
        id as i64,
    )
}

/// One sheet with two square members of the same section.
fn cut_list_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_layout(Layout {
        id: LayoutId(1),
        name: "Sheet1".into(),
        viewports: Vec::new(),
    })
    .unwrap();
    b.insert_entity(line(10, (0.0, 0.0), (100.0, 0.0))).unwrap();
    b.insert_entity(line(11, (0.0, 0.0), (50.0, 0.0))).unwrap();
    let (app, mut session, _) = app_from_builder(b);
    session.weldment_members = vec![
        crate::WeldmentMember {
            entity: EntityId(100),
            line: EntityId(10),
            size: 5.0,
            profile: None,
            end_trim: None,
        },
        crate::WeldmentMember {
            entity: EntityId(101),
            line: EntityId(11),
            size: 5.0,
            profile: None,
            end_trim: None,
        },
    ];
    session.active_space = SpaceId::Paper(LayoutId(1));
    (app, session)
}

fn exec(
    app: &mut Application,
    session: &mut SessionState,
    x: f64,
    y: f64,
) -> CadResult<CommandOutcome> {
    exec_named(
        app,
        session,
        CommandId::WeldCutList,
        CommandPayload::PaperTable(crate::PaperTablePayload::WeldCutList(
            crate::PaperTableInput { x, y },
        )),
    )
}

fn exec_named(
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

fn table(app: &Application) -> Vec<DbEntity> {
    table_for(app, crate::app_drawing_paper_tables::WELD_CUTLIST_ORDER)
}

fn table_for(app: &Application, order: i64) -> Vec<DbEntity> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .layout_entities(LayoutId(1))
        .into_iter()
        .filter(|entity| entity.draw_order == order)
        .cloned()
        .collect()
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(cad_history::History::undo_depth)
        .unwrap_or(0)
}

#[test]
fn weldcutlist_writes_the_grouped_table_and_undo_removes_it() {
    let (mut app, mut session) = cut_list_app();
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = exec(&mut app, &mut session, 10.0, 10.0).expect("WELDCUTLIST");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "drawing.tables.written"),
        "{:?}",
        outcome.diagnostics
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(drawing.revision().0, before_revision.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    let rows = table(&app);
    assert!(rows.iter().any(|entity| matches!(
        &entity.geometry,
        SemanticGeometry::Text { text, .. } if text == "SQUARE 5"
    )));
    assert!(rows.iter().any(|entity| matches!(
        &entity.geometry,
        SemanticGeometry::Text { text, .. } if text == "2"
    )));
    assert!(rows.iter().any(|entity| matches!(
        &entity.geometry,
        SemanticGeometry::Text { text, .. } if text == "150.000"
    )));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(table(&app).is_empty(), "one undo removes the table");
}

#[test]
fn weldcutlist_rerun_replaces_its_own_band() {
    let (mut app, mut session) = cut_list_app();
    exec(&mut app, &mut session, 10.0, 10.0).expect("first");
    let first = table(&app);
    assert!(!first.is_empty());
    exec(&mut app, &mut session, 20.0, 30.0).expect("second");
    let second = table(&app);
    assert_eq!(second.len(), first.len(), "the table is stable in size");
    for old in &first {
        assert!(
            second.iter().all(|current| current.id != old.id),
            "the previous entity {} is gone",
            old.id.0
        );
    }
}

#[test]
fn weldcutlist_refuses_empty_members_model_space_and_bad_coordinates() {
    let (mut app, mut session) = cut_list_app();
    session.weldment_members.clear();
    let error = exec(&mut app, &mut session, 10.0, 10.0).expect_err("no members");
    assert!(
        format!("{error}").contains("drawing.tables.no_weldment"),
        "{error}"
    );
    assert!(table(&app).is_empty());
    assert_eq!(undo_depth(&app), 0);

    let (mut app, mut session) = cut_list_app();
    session.active_space = SpaceId::Model;
    let error = exec(&mut app, &mut session, 10.0, 10.0).expect_err("model space");
    assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");

    let (mut app, mut session) = cut_list_app();
    let error = exec(&mut app, &mut session, f64::NAN, 10.0).expect_err("non-finite");
    assert!(
        format!("{error}").contains("drawing.tables.coordinates"),
        "{error}"
    );
    assert!(table(&app).is_empty());
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn sheetlist_writes_the_layout_index() {
    let (mut app, mut session) = cut_list_app();
    let outcome = exec_named(
        &mut app,
        &mut session,
        CommandId::SheetList,
        CommandPayload::PaperTable(crate::PaperTablePayload::SheetList(
            crate::PaperTableInput { x: 10.0, y: 10.0 },
        )),
    )
    .expect("SHEETLIST");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "drawing.tables.written"),
        "{:?}",
        outcome.diagnostics
    );
    let rows = table_for(&app, crate::app_drawing_paper_tables::SHEET_LIST_ORDER);
    for expected in ["SHEET", "NAME", "ENTITIES", "FORMAT", "Sheet1", "0"] {
        assert!(
            rows.iter().any(|entity| matches!(
                &entity.geometry,
                SemanticGeometry::Text { text, .. } if text == expected
            )),
            "missing {expected}: {rows:?}"
        );
    }
    // The fixture layout draws no standard border: the FORMAT cell is written
    // as one empty TEXT cell, and four columns still give eight table lines.
    assert_eq!(
        rows.iter()
            .filter(|entity| matches!(
                &entity.geometry,
                SemanticGeometry::Text { text, .. } if text.is_empty()
            ))
            .count(),
        1,
        "one empty FORMAT cell"
    );
    assert_eq!(
        rows.iter()
            .filter(|entity| matches!(&entity.geometry, SemanticGeometry::Line { .. }))
            .count(),
        8,
        "three horizontal rules and five column dividers"
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(
        table_for(&app, crate::app_drawing_paper_tables::SHEET_LIST_ORDER).is_empty(),
        "one undo removes the sheet list"
    );
}

#[test]
fn matlist_writes_the_material_rows_and_refuses_an_empty_table() {
    let (mut app, mut session) = cut_list_app();
    let error = exec_named(
        &mut app,
        &mut session,
        CommandId::MatList,
        CommandPayload::PaperTable(crate::PaperTablePayload::MatList(crate::PaperTableInput {
            x: 10.0,
            y: 10.0,
        })),
    )
    .expect_err("no material rows");
    assert!(
        format!("{error}").contains("drawing.tables.no_materials"),
        "{error}"
    );
    assert!(table_for(&app, crate::app_drawing_paper_tables::MAT_LIST_ORDER).is_empty());

    let mut materials = cad_domain::material::MaterialDocument::new();
    materials.ensure("Red", [1, 2, 3], 0.25).expect("material");
    let document = app.workspace.documents.get_mut(&DocumentId(1)).unwrap();
    std::sync::Arc::make_mut(&mut document.drawing)
        .apply_material_document(materials, cad_domain::TransactionId(99), "fixture")
        .expect("apply materials");

    exec_named(
        &mut app,
        &mut session,
        CommandId::MatList,
        CommandPayload::PaperTable(crate::PaperTablePayload::MatList(crate::PaperTableInput {
            x: 10.0,
            y: 10.0,
        })),
    )
    .expect("MATLIST");
    let rows = table_for(&app, crate::app_drawing_paper_tables::MAT_LIST_ORDER);
    for expected in ["Red", "#010203", "25%", "MATERIAL", "TEXTURE"] {
        assert!(
            rows.iter().any(|entity| matches!(
                &entity.geometry,
                SemanticGeometry::Text { text, .. } if text == expected
            )),
            "missing {expected}: {rows:?}"
        );
    }
    assert_eq!(
        rows.iter()
            .filter(|entity| matches!(
                &entity.geometry,
                SemanticGeometry::Text { text, .. } if text.is_empty()
            ))
            .count(),
        1,
        "the textureless row writes one empty TEXTURE cell"
    );
}
