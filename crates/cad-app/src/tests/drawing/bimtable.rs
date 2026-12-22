//! `BIMTABLE <x> <y>`: one static paper schedule derived from the document's
//! real BIM components (the same full component projection as `cad_bim_query`).
//!
//! The table owns `draw_order = 930` on the active sheet, so a re-run replaces
//! exactly its own rows, one undo removes them, and the other static paper-table
//! bands are never touched. The query is read-only: BIM rows and definitions
//! stay untouched.

use super::*;
use crate::app_drawing_paper_tables::{BIM_TABLE_ORDER, SHEET_LIST_ORDER};
use crate::tests::inquiry::app_from_builder;
use cad_db::{BimDefinition, BimDefinitions, BimElement, BimEvidence, BimSource};

fn source(id: &str) -> BimSource {
    BimSource {
        connector: "ifc".into(),
        document_id: Some("doc-1".into()),
        id: Some(id.into()),
        native_id: None,
    }
}

fn definitions() -> BimDefinitions {
    let mut definitions = BimDefinitions::new();
    definitions
        .insert(BimDefinition::Level {
            id: "level:ifc:doc-1:L1".into(),
            name: "Level 1".into(),
            elevation: Some(0.0),
            source: source("level-1"),
            evidence: BimEvidence::Declared,
        })
        .expect("level definition");
    definitions
        .insert(BimDefinition::Type {
            id: "type:ifc:doc-1:T1".into(),
            name: "Basic Wall".into(),
            class: Some("IfcWallType".into()),
            category: Some("IfcWall".into()),
            psets: Vec::new(),
            source: source("type-1"),
            evidence: BimEvidence::Declared,
        })
        .expect("type definition");
    definitions
        .insert(BimDefinition::Material {
            id: "material:ifc:doc-1:M1".into(),
            name: "Concrete".into(),
            source: source("material-1"),
            evidence: BimEvidence::Declared,
        })
        .expect("material definition");
    definitions
}

fn element(source_id: &str, category: Option<&str>, name: Option<&str>) -> BimElement {
    BimElement {
        category: category.map(str::to_string),
        name: name.map(str::to_string),
        source: source(source_id),
        level: Some("level:ifc:doc-1:L1".into()),
        element_type: Some("type:ifc:doc-1:T1".into()),
        material: Some("material:ifc:doc-1:M1".into()),
        psets: Vec::new(),
        evidence: BimEvidence::Declared,
    }
}

/// One paper sheet whose model space carries `elements` as line entities with
/// real BIM blocks. The session starts in paper space on Sheet1.
fn bim_table_app(elements: Vec<(u128, BimElement)>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder.set_bim_definitions(definitions()).unwrap();
    for (id, element) in elements {
        builder
            .insert_entity(ent(
                id,
                SemanticGeometry::Line {
                    start: p3(0.0, 0.0, 0.0),
                    end: p3(1.0, 0.0, 0.0),
                },
                id as i64,
            ))
            .unwrap();
        builder
            .set_entity_bim(EntityId(id), element)
            .expect("the entity was inserted first");
    }
    let (app, mut session, _) = app_from_builder(builder);
    session.active_space = SpaceId::Paper(LayoutId(1));
    (app, session)
}

fn exec_bimtable(
    app: &mut Application,
    session: &mut SessionState,
    x: f64,
    y: f64,
) -> CadResult<CommandOutcome> {
    exec_named(
        app,
        session,
        CommandId::BimTable,
        CommandPayload::PaperTable(crate::PaperTablePayload::BimTable(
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

fn table(app: &Application, order: i64) -> Vec<DbEntity> {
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

fn texts(rows: &[DbEntity]) -> Vec<&str> {
    rows.iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

fn ids(rows: &[DbEntity]) -> Vec<EntityId> {
    rows.iter().map(|entity| entity.id).collect()
}

fn two_component_app() -> (Application, SessionState) {
    let mut door = element("door-1", Some("IfcDoor"), Some("Door B"));
    door.level = None;
    door.element_type = None;
    door.material = None;
    bim_table_app(vec![
        (1, element("wall-1", Some("IfcWall"), Some("Wall A"))),
        (2, door),
    ])
}

#[test]
fn bimtable_writes_the_real_bim_rows_read_only_and_undo_removes_it() {
    let (mut app, mut session) = two_component_app();
    let document = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let outcome = exec_bimtable(&mut app, &mut session, 10.0, 10.0).expect("BIMTABLE");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "drawing.tables.written"),
        "{:?}",
        outcome.diagnostics
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(
        drawing.revision().0,
        document.revision().0 + 1,
        "one revision"
    );
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert_eq!(
        drawing.bim_elements(),
        document.bim_elements(),
        "the read-only BIM query leaves every element row untouched"
    );
    assert_eq!(
        drawing.bim_definitions(),
        document.bim_definitions(),
        "the definition table is untouched"
    );

    let rows = table(&app, BIM_TABLE_ORDER);
    assert!(!rows.is_empty());
    assert!(rows.iter().all(|entity| {
        entity.draw_order == BIM_TABLE_ORDER
            && entity.layer == LayerId(0)
            && entity.space == SpaceId::Paper(LayoutId(1))
    }));
    let values = texts(&rows);
    // Five headers + two components x five columns.
    assert_eq!(values.len(), 15, "{values:?}");
    for expected in [
        "CATEGORY",
        "NAME",
        "LEVEL",
        "TYPE",
        "MATERIAL",
        "IfcWall",
        "Wall A",
        "Level 1",
        "Basic Wall",
        "Concrete",
        "IfcDoor",
        "Door B",
    ] {
        assert!(values.contains(&expected), "missing {expected}: {values:?}");
    }
    // The door declares no level/type/material: three empty cells, not guesses.
    assert_eq!(
        values.iter().filter(|value| value.is_empty()).count(),
        3,
        "{values:?}"
    );
    // Three horizontal rules and six column dividers.
    let lines = rows
        .iter()
        .filter(|entity| matches!(&entity.geometry, SemanticGeometry::Line { .. }))
        .count();
    assert_eq!(lines, 9);
    assert!(rows.iter().any(|entity| matches!(
        &entity.geometry,
        SemanticGeometry::Line { start, end }
            if start.x == 10.0 && start.y == 10.0 && end.x == 280.0 && end.y == 10.0
    )));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(
        table(&app, BIM_TABLE_ORDER).is_empty(),
        "one undo removes the BIM table"
    );
}

#[test]
fn bimtable_rerun_replaces_only_its_own_band_and_keeps_the_other_tables() {
    let (mut app, mut session) = bim_table_app(vec![(
        1,
        element("wall-1", Some("IfcWall"), Some("Wall A")),
    )]);
    exec_named(
        &mut app,
        &mut session,
        CommandId::SheetList,
        CommandPayload::PaperTable(crate::PaperTablePayload::SheetList(crate::PaperTableInput {
            x: 40.0,
            y: 50.0,
        })),
    )
    .expect("SHEETLIST");
    let sheet_ids = ids(&table(&app, SHEET_LIST_ORDER));
    assert!(!sheet_ids.is_empty());

    exec_bimtable(&mut app, &mut session, 10.0, 10.0).expect("first");
    let first = ids(&table(&app, BIM_TABLE_ORDER));
    assert!(!first.is_empty());
    exec_bimtable(&mut app, &mut session, 20.0, 30.0).expect("second");
    let second_rows = table(&app, BIM_TABLE_ORDER);
    let second = ids(&second_rows);
    assert_eq!(second.len(), first.len(), "the table is stable in size");
    for old in &first {
        assert!(
            second.iter().all(|current| current != old),
            "the previous entity {} is gone",
            old.0
        );
    }
    assert_eq!(
        ids(&table(&app, SHEET_LIST_ORDER)),
        sheet_ids,
        "a re-run in the BIM band never deletes the sheet-list band"
    );

    // Undo of the second run restores the first table and removes only it.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo re-run");
    assert_eq!(
        ids(&table(&app, BIM_TABLE_ORDER)),
        first,
        "undo restores the previous BIM table"
    );
    assert_eq!(
        ids(&table(&app, SHEET_LIST_ORDER)),
        sheet_ids,
        "undo of the BIM table leaves the sheet list alone"
    );

    // The sheet list's own re-run in the 910 band leaves the 930 band alone.
    exec_named(
        &mut app,
        &mut session,
        CommandId::SheetList,
        CommandPayload::PaperTable(crate::PaperTablePayload::SheetList(crate::PaperTableInput {
            x: 1.0,
            y: 1.0,
        })),
    )
    .expect("SHEETLIST again");
    assert_eq!(
        ids(&table(&app, BIM_TABLE_ORDER)),
        first,
        "re-running another static table never deletes the BIM table"
    );
}

#[test]
fn bimtable_refuses_empty_model_space_bad_coordinates_and_the_row_cap() {
    let (mut app, mut session) = bim_table_app(Vec::new());
    let error = exec_bimtable(&mut app, &mut session, 10.0, 10.0).expect_err("no BIM rows");
    assert!(
        format!("{error}").contains("drawing.tables.no_bim"),
        "{error}"
    );
    assert!(table(&app, BIM_TABLE_ORDER).is_empty());
    assert_eq!(undo_depth(&app), 0);

    let (mut app, mut session) = bim_table_app(vec![(
        1,
        element("wall-1", Some("IfcWall"), Some("Wall A")),
    )]);
    session.active_space = SpaceId::Model;
    let error = exec_bimtable(&mut app, &mut session, 10.0, 10.0).expect_err("model space");
    assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");
    assert!(table(&app, BIM_TABLE_ORDER).is_empty());
    assert_eq!(undo_depth(&app), 0);

    let (mut app, mut session) = bim_table_app(vec![(
        1,
        element("wall-1", Some("IfcWall"), Some("Wall A")),
    )]);
    let error = exec_bimtable(&mut app, &mut session, f64::NAN, 10.0).expect_err("non-finite");
    assert!(
        format!("{error}").contains("drawing.tables.coordinates"),
        "{error}"
    );
    assert!(table(&app, BIM_TABLE_ORDER).is_empty());
    assert_eq!(undo_depth(&app), 0);

    let (mut app, mut session) = bim_table_app(vec![(
        1,
        element("wall-1", Some("IfcWall"), Some("Wall A")),
    )]);
    let error = exec_named(
        &mut app,
        &mut session,
        CommandId::BimTable,
        CommandPayload::None,
    )
    .expect_err("wrong payload");
    assert!(
        format!("{error}").contains("drawing.tables_payload"),
        "{error}"
    );

    let elements = |count: usize| -> Vec<(u128, BimElement)> {
        (0..count)
            .map(|index| {
                let name = format!("Wall {index}");
                let source_id = format!("wall-{index}");
                (
                    100 + index as u128,
                    element(&source_id, Some("IfcWall"), Some(name.as_str())),
                )
            })
            .collect()
    };
    // 25 components exceed the shared 24-row cap and are refused, not cut off.
    let (mut app, mut session) = bim_table_app(elements(25));
    let error = exec_bimtable(&mut app, &mut session, 10.0, 10.0).expect_err("25 rows");
    assert!(format!("{error}").contains("drawing.tables.cap"), "{error}");
    assert!(table(&app, BIM_TABLE_ORDER).is_empty());
    assert_eq!(undo_depth(&app), 0);

    // The cap is inclusive: 24 components are all written, with no pagination.
    let (mut app, mut session) = bim_table_app(elements(24));
    exec_bimtable(&mut app, &mut session, 10.0, 10.0).expect("24 rows");
    let rows = table(&app, BIM_TABLE_ORDER);
    let values = texts(&rows);
    assert_eq!(values.len(), 5 + 24 * 5, "header + all 24 rows");
    for index in 0..24 {
        let expected = format!("Wall {index}");
        assert!(
            values.contains(&expected.as_str()),
            "row {index} is missing from the table"
        );
    }
}
