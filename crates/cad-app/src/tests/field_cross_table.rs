//! `UPDATEFIELD` with cross-table `AcExpr` references
//! (`table(%<\_ObjIdx n>%).evaluate(...)`).
//!
//! A formula field's resolved `object_refs` name the imported target `TABLE`;
//! the connector's drawing-wide `FieldTableEngine` reads that table's cells
//! (plain numbers or formula cells, recursively through the same bounded
//! evaluator) with a `(table, row, column)` visiting set. These tests cover the
//! TEXT/ATTDEF/ATTRIB/TABLE-cell hosts, nested operand fields, one-transaction
//! undo, the cycle/cache rules and the named `NotEvaluated` sources.

use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    AttributeDefinition, AttributeFlags, AttributeText, AttributeValue, BlockId, DatabaseId,
    DocumentId, EntityId, FieldChild, FieldHostKind, FieldObjectRef, FieldRow, FieldSpan, LayerId,
    ObjectId, Revision, SemanticGeometry, SpaceId, StyleId, TableCellAlignment, TableCellBorders,
    TableCellFormat, TableCellGeometry, TableCellState, TableColumnGeometry, TableFrame,
    TableGeometry, TableParts, TableRowGeometry, TextAlignH, TextAlignV, Transform3,
};

const CELL_TEMPLATE: &str = "%<\\_FldIdx 0>%";

fn object_refs(refs: &[(usize, u128)]) -> Vec<FieldObjectRef> {
    refs.iter()
        .map(|(index, entity)| FieldObjectRef {
            index: *index,
            entity: EntityId(*entity),
        })
        .collect()
}

fn leaf_cross_child(code: &str, display: &str, target: u128) -> FieldChild {
    FieldChild {
        evaluator: "AcExpr".into(),
        code: code.into(),
        format: String::new(),
        evaluation_option: 63,
        display: display.into(),
        children: Vec::new(),
        object_refs: object_refs(&[(0, target)]),
    }
}

fn row_with_span(entity: EntityId, host: FieldHostKind, span: FieldSpan) -> FieldRow {
    FieldRow::from_parts_at(entity, host, CELL_TEMPLATE.to_string(), false, vec![span])
        .expect("the field row is valid")
}

fn span(evaluator: &str, code: &str, display: &str, refs: &[(usize, u128)]) -> FieldSpan {
    FieldSpan {
        start: 0,
        end: 0,
        evaluator: evaluator.into(),
        code: code.into(),
        format: String::new(),
        evaluation_option: 63,
        display: display.into(),
        children: Vec::new(),
        object_refs: object_refs(refs),
    }
}

fn cross_text_row(id: u128, code: &str, display: &str, refs: &[(usize, u128)]) -> FieldRow {
    row_with_span(
        EntityId(id),
        FieldHostKind::Entity,
        span("AcExpr", code, display, refs),
    )
}

fn cross_cell_row(id: u128, code: &str, display: &str, refs: &[(usize, u128)]) -> FieldRow {
    row_with_span(
        EntityId(id),
        FieldHostKind::TableCell { row: 0, column: 0 },
        span("AcExpr", code, display, refs),
    )
}

fn cell_geometry(text: &str) -> TableCellGeometry {
    TableCellGeometry {
        text: text.into(),
        text_height: 2.5,
        style_name: "Standard".into(),
        style: StyleId(0),
        font: None,
        alignment: TableCellAlignment::DEFAULT,
        rotation: 0.0,
        merge_width: 1,
        merge_height: 1,
        borders: TableCellBorders::default(),
        text_color: None,
        fill_color: None,
        format: TableCellFormat::default(),
        state: TableCellState::NONE,
    }
}

fn table_geometry(rows: usize, columns: usize, texts: &[&str]) -> TableGeometry {
    TableGeometry::new(TableParts {
        frame: TableFrame::default(),
        columns: (0..columns)
            .map(|column| TableColumnGeometry {
                width: 4.0,
                name: format!("C{column}"),
            })
            .collect(),
        rows: (0..rows)
            .map(|row| TableRowGeometry {
                height: 3.0,
                cells: (0..columns)
                    .map(|column| {
                        cell_geometry(texts.get(row * columns + column).copied().unwrap_or(""))
                    })
                    .collect(),
            })
            .collect(),
        style_name: "Standard".into(),
        name: String::new(),
        description: String::new(),
    })
    .expect("the table is valid")
}

fn text_geometry(text: &str) -> SemanticGeometry {
    SemanticGeometry::Text {
        text: text.into(),
        position: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        style: StyleId(0),
        height: 2.5,
        rotation: 0.0,
        font: None,
        h_align: TextAlignH::Left,
        v_align: TextAlignV::Baseline,
        wrap_width: None,
        width_factor: 1.0,
        line_spacing: cad_domain::TextLineSpacing::default(),
        mirrored: false,
    }
}

fn entity(id: u128, type_key: &str, geometry: SemanticGeometry) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: type_key.into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry,
        draw_order: 0,
    }
}

fn table_entity(id: u128, text: &str) -> DbEntity {
    entity(
        id,
        "AcDbTable",
        SemanticGeometry::Table(Box::new(table_geometry(1, 1, &[text]))),
    )
}

fn attdef_geometry(default_value: &str) -> SemanticGeometry {
    SemanticGeometry::AttributeDefinition(Box::new(AttributeDefinition {
        tag: "TAG".into(),
        prompt: String::new(),
        default_value: default_value.into(),
        flags: AttributeFlags::default(),
        order: 0,
        text: AttributeText::default(),
        single_line_value: None,
        source_handle: None,
    }))
}

fn insert_geometry(value: &str) -> SemanticGeometry {
    let definition = AttributeDefinition {
        tag: "TAG".into(),
        prompt: String::new(),
        default_value: value.into(),
        flags: AttributeFlags::default(),
        order: 0,
        text: AttributeText::default(),
        single_line_value: None,
        source_handle: None,
    };
    let attribute = AttributeValue::from_definition(&definition, LayerId(0));
    SemanticGeometry::Insert {
        block: BlockId(1),
        transform: Transform3::identity(),
        attributes: vec![attribute],
    }
}

fn database(entities: Vec<DbEntity>, rows: Vec<FieldRow>) -> cad_db::DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_style(cad_db::Style {
            id: StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    builder
        .insert_block(cad_db::BlockDefinition {
            id: BlockId(1),
            entities: Vec::new(),
            dynamic_visibility: None,
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    if !rows.is_empty() {
        builder.set_field_rows(rows);
    }
    builder.finish().unwrap()
}

fn install(app: &mut Application, drawing: cad_db::DrawingDatabase) {
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
}

fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document: DocumentId(1),
        entity: EntityId(*id),
        instance: InstancePath::default(),
        sub_element: None,
    }));
}

fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    app.workspace.documents[&DocumentId(1)].drawing.as_ref()
}

fn update_field(app: &mut Application, session: &mut SessionState) -> CommandOutcome {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::UpdateField),
            CommandPayload::None,
        ),
    )
    .expect("UPDATEFIELD runs")
}

fn text_of(app: &Application, id: EntityId) -> String {
    match &drawing(app).entity(id).expect("the TEXT exists").geometry {
        SemanticGeometry::Text { text, .. } => text.clone(),
        other => panic!("entity {id:?} is not text: {other:?}"),
    }
}

fn cell_text(app: &Application, id: EntityId, row: usize, column: usize) -> String {
    match &drawing(app).entity(id).expect("the table exists").geometry {
        SemanticGeometry::Table(table) => table
            .cell(row, column)
            .expect("the cell exists")
            .text
            .clone(),
        other => panic!("entity {id:?} is not a table: {other:?}"),
    }
}

fn diagnostic_messages<'a>(outcome: &'a CommandOutcome, code: &str) -> Vec<&'a str> {
    outcome
        .diagnostics
        .iter()
        .filter(|row| row.code == code)
        .map(|row| row.message.as_str())
        .collect()
}

#[test]
fn updatefield_evaluates_cross_table_acexpr_on_text_and_table_cells() {
    // Table 50 is the target: A1 = "5" (a plain numeric cell). Table 52 holds a
    // formula cell that reads table 50's A1 and doubles it. TEXT 51 reads table
    // 50 directly; TEXT 53 reads table 52's formula cell.
    let text_code = "\\AcExpr (table(%<\\_ObjIdx 0>%).evaluate(A1))";
    let cell_code = "\\AcExpr (table(%<\\_ObjIdx 0>%).evaluate(A1)*2)";
    let rows = vec![
        cross_text_row(51, text_code, "old text", &[(0, 50)]),
        cross_cell_row(52, cell_code, "stale cell", &[(0, 50)]),
        cross_text_row(53, text_code, "old ref", &[(0, 52)]),
    ];
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database(
            vec![
                table_entity(50, "5"),
                entity(51, "AcDbText", text_geometry("old text")),
                table_entity(52, "stale cell"),
                entity(53, "AcDbText", text_geometry("old ref")),
            ],
            rows,
        ),
    );
    select(&mut session, &[51, 52, 53]);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_some(), "a real transaction");
    assert_eq!(drawing(&app).revision().0, before.0 + 1, "one revision");
    assert_eq!(text_of(&app, EntityId(51)), "5.000000");
    assert_eq!(cell_text(&app, EntityId(52), 0, 0), "10.000000");
    assert_eq!(text_of(&app, EntityId(53)), "10.000000");

    // The resolved object references travel with the persisted row.
    let text_row = drawing(&app).field_row(EntityId(51)).expect("the TEXT row");
    assert_eq!(text_row.fields[0].object_refs, object_refs(&[(0, 50)]));
    let cell_row = drawing(&app)
        .field_row_at(EntityId(52), FieldHostKind::TableCell { row: 0, column: 0 })
        .expect("the cell row");
    assert_eq!(cell_row.fields[0].object_refs, object_refs(&[(0, 50)]));

    // One undo restores every host's cached text.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("one undo restores the cached text");
    assert_eq!(text_of(&app, EntityId(51)), "old text");
    assert_eq!(cell_text(&app, EntityId(52), 0, 0), "stale cell");
    assert_eq!(text_of(&app, EntityId(53)), "old ref");
}

#[test]
fn updatefield_cross_table_references_work_on_attdef_attribute_and_nested_children() {
    let code = "\\AcExpr (table(%<\\_ObjIdx 0>%).evaluate(A1))";
    let attdef_row = row_with_span(
        EntityId(61),
        FieldHostKind::AttributeDefinition,
        span("AcExpr", code, "old default", &[(0, 60)]),
    );
    let attribute_row = row_with_span(
        EntityId(62),
        FieldHostKind::Attribute { index: 0 },
        span("AcExpr", code, "old value", &[(0, 60)]),
    );
    // TEXT 63's outer formula evaluates its nested operand (an AcExpr child
    // that reads table 60's A1) through the same shared path.
    let nested_row = row_with_span(
        EntityId(63),
        FieldHostKind::Entity,
        FieldSpan {
            start: 0,
            end: 0,
            evaluator: "AcExpr".into(),
            code: "\\AcExpr (0+%<\\_FldIdx 0>%)".into(),
            format: String::new(),
            evaluation_option: 63,
            display: "old nested".into(),
            children: vec![leaf_cross_child(code, "old operand", 60)],
            object_refs: Vec::new(),
        },
    );
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database(
            vec![
                table_entity(60, "5"),
                entity(
                    61,
                    "AcDbAttributeDefinition",
                    attdef_geometry("old default"),
                ),
                entity(62, "AcDbInsert", insert_geometry("old value")),
                entity(63, "AcDbText", text_geometry("old nested")),
            ],
            vec![attdef_row, attribute_row, nested_row],
        ),
    );
    select(&mut session, &[61, 62, 63]);
    update_field(&mut app, &mut session);

    let attdef = match &drawing(&app).entity(EntityId(61)).unwrap().geometry {
        SemanticGeometry::AttributeDefinition(definition) => definition.default_value.clone(),
        other => panic!("ATTRIBUTE definition expected: {other:?}"),
    };
    assert_eq!(attdef, "5.000000");
    let attribute = match &drawing(&app).entity(EntityId(62)).unwrap().geometry {
        SemanticGeometry::Insert { attributes, .. } => attributes[0].value.clone(),
        other => panic!("INSERT expected: {other:?}"),
    };
    assert_eq!(attribute, "5.000000");
    assert_eq!(text_of(&app, EntityId(63)), "5.000000");
    let nested = drawing(&app).field_row(EntityId(63)).expect("nested row");
    assert_eq!(nested.fields[0].children[0].display, "5.000000");
    assert_eq!(
        nested.fields[0].children[0].object_refs,
        object_refs(&[(0, 60)])
    );
}

#[test]
fn updatefield_cross_table_cycle_is_not_evaluated_and_keeps_every_cache() {
    // Table 70's A1 formula reads table 71's A1; table 71's A1 formula reads
    // table 70's A1. TEXT 72 also reads table 70: every host is in the cycle.
    let code = "\\AcExpr (table(%<\\_ObjIdx 0>%).evaluate(A1))";
    let rows = vec![
        cross_cell_row(70, code, "old a", &[(0, 71)]),
        cross_cell_row(71, code, "old b", &[(0, 70)]),
        cross_text_row(72, code, "old c", &[(0, 70)]),
    ];
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database(
            vec![
                table_entity(70, "old a"),
                table_entity(71, "old b"),
                entity(72, "AcDbText", text_geometry("old c")),
            ],
            rows,
        ),
    );
    select(&mut session, &[70, 71, 72]);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_none(), "nothing is written");
    assert_eq!(drawing(&app).revision(), before, "no revision");
    let messages = diagnostic_messages(&outcome, "updatefield.not_evaluated");
    assert_eq!(messages.len(), 3, "{:?}", outcome.diagnostics);
    assert!(
        messages
            .iter()
            .all(|message| message.contains("circular cell reference")),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(cell_text(&app, EntityId(70), 0, 0), "old a");
    assert_eq!(cell_text(&app, EntityId(71), 0, 0), "old b");
    assert_eq!(text_of(&app, EntityId(72)), "old c");
}

#[test]
fn updatefield_cross_table_unresolvable_references_are_named_not_evaluated() {
    let code = "\\AcExpr (table(%<\\_ObjIdx 0>%).evaluate(A1))";
    let out_of_range = "\\AcExpr (table(%<\\_ObjIdx 0>%).evaluate(B2))";
    let rows = vec![
        // A target entity that does not exist.
        cross_text_row(81, code, "cache missing", &[(0, 999)]),
        // A target that exists but is not a TABLE.
        cross_text_row(82, code, "cache not table", &[(0, 85)]),
        // A row that carries no resolved object reference at all.
        cross_text_row(83, code, "cache no ref", &[]),
        // A cell outside the 1x1 target table's grid.
        cross_text_row(84, out_of_range, "cache outside", &[(0, 80)]),
    ];
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database(
            vec![
                table_entity(80, "5"),
                entity(81, "AcDbText", text_geometry("cache missing")),
                entity(82, "AcDbText", text_geometry("cache not table")),
                entity(83, "AcDbText", text_geometry("cache no ref")),
                entity(84, "AcDbText", text_geometry("cache outside")),
                entity(85, "AcDbText", text_geometry("not a table")),
            ],
            rows,
        ),
    );
    select(&mut session, &[81, 82, 83, 84]);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_none(), "nothing is written");
    assert_eq!(drawing(&app).revision(), before, "no revision");
    let messages = diagnostic_messages(&outcome, "updatefield.not_evaluated");
    assert_eq!(messages.len(), 4, "{:?}", outcome.diagnostics);
    assert!(
        messages.iter().any(|m| m.contains("does not exist")),
        "{messages:?}"
    );
    assert!(
        messages.iter().any(|m| m.contains("is not a TABLE")),
        "{messages:?}"
    );
    assert!(
        messages
            .iter()
            .any(|m| m.contains("no resolved object reference")),
        "{messages:?}"
    );
    assert!(
        messages
            .iter()
            .any(|m| m.contains("outside the referenced TABLE")),
        "{messages:?}"
    );
    assert_eq!(text_of(&app, EntityId(81)), "cache missing");
    assert_eq!(text_of(&app, EntityId(82)), "cache not table");
    assert_eq!(text_of(&app, EntityId(83)), "cache no ref");
    assert_eq!(text_of(&app, EntityId(84)), "cache outside");
}
