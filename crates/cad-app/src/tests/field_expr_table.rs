//! `UPDATEFIELD` with `AcExpr` fields: formula evaluation on TEXT/MTEXT,
//! ATTDEF, TABLE cells and INSERT attributes, and table-cell formula refresh in
//! dependency order inside one transaction.
//!
//! The formula subset comes from acadrust 0.7.0's AcExpr parser (see
//! `cad_connector_acadrust::field_eval::field_expr`); every failure keeps the
//! cached display text: `updatefield.unsupported` for malformed/unsupported
//! formulas, `updatefield.not_evaluated` for a missing child/table source or a
//! circular cell reference.

use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    AttributeDefinition, AttributeFlags, AttributeText, AttributeValue, BlockId, DatabaseId,
    DocumentId, EntityId, FieldHostKind, FieldRow, FieldSpan, LayerId, ObjectId, Revision,
    SemanticGeometry, SpaceId, StyleId, TableCellAlignment, TableCellBorders, TableCellFormat,
    TableCellGeometry, TableCellState, TableColumnGeometry, TableFrame, TableGeometry, TableParts,
    TableRowGeometry, TextAlignH, TextAlignV, Transform3,
};

const CELL_TEMPLATE: &str = "%<\\_FldIdx 0>%";

fn field_row(
    entity: EntityId,
    host: FieldHostKind,
    template: &str,
    mtext: bool,
    fields: &[(&str, &str, &str)],
) -> FieldRow {
    let spans = fields
        .iter()
        .map(|(evaluator, code, display)| FieldSpan {
            start: 0,
            end: 0,
            evaluator: (*evaluator).into(),
            code: (*code).into(),
            format: String::new(),
            evaluation_option: 63,
            display: (*display).into(),
            children: Vec::new(),
            object_refs: Vec::new(),
        })
        .collect();
    FieldRow::from_parts_at(entity, host, template.to_string(), mtext, spans)
        .expect("the field row is valid")
}

fn cell_row(table: EntityId, row: usize, column: usize, code: &str, display: &str) -> FieldRow {
    field_row(
        table,
        FieldHostKind::TableCell { row, column },
        CELL_TEMPLATE,
        false,
        &[("AcExpr", code, display)],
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

fn database_with(entity: DbEntity, rows: Vec<FieldRow>) -> cad_db::DrawingDatabase {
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
    builder.insert_entity(entity).unwrap();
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

fn set_title(app: &mut Application, title: &str) {
    let document = app
        .workspace
        .documents
        .get_mut(&DocumentId(1))
        .expect("document is open");
    let drawing = Arc::make_mut(&mut document.drawing);
    let mut metadata = cad_db::DocumentMetadata::default();
    metadata.title = Some(title.into());
    let _ = drawing.set_document_metadata(metadata, cad_domain::TransactionId(1), "test title");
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

fn attdef_value(app: &Application, id: EntityId) -> String {
    match &drawing(app).entity(id).expect("the ATTDEF exists").geometry {
        SemanticGeometry::AttributeDefinition(definition) => definition.default_value.clone(),
        other => panic!("entity {id:?} is not an ATTDEF: {other:?}"),
    }
}

fn attribute_value(app: &Application, id: EntityId) -> String {
    match &drawing(app).entity(id).expect("the INSERT exists").geometry {
        SemanticGeometry::Insert { attributes, .. } => attributes[0].value.clone(),
        other => panic!("entity {id:?} is not an INSERT: {other:?}"),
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

fn cell_row_at(app: &Application, id: EntityId, row: usize, column: usize) -> FieldRow {
    drawing(app)
        .field_row_at(id, FieldHostKind::TableCell { row, column })
        .expect("the cell field row survives")
        .clone()
}

fn diagnostic_message<'a>(outcome: &'a CommandOutcome, code: &str) -> Vec<&'a str> {
    outcome
        .diagnostics
        .iter()
        .filter(|row| row.code == code)
        .map(|row| row.message.as_str())
        .collect()
}

#[test]
fn updatefield_evaluates_an_acexpr_text_field_in_one_undo_step() {
    let id = EntityId(20);
    let row = field_row(
        id,
        FieldHostKind::Entity,
        CELL_TEMPLATE,
        false,
        &[("AcExpr", "\\AcExpr (2+3*4)", "old value")],
    );
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(
            entity(20, "AcDbText", text_geometry("old value")),
            vec![row],
        ),
    );
    select(&mut session, &[20]);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_some(), "a real transaction");
    assert_eq!(outcome.objects, vec![ObjectId(20)]);
    assert_eq!(drawing(&app).revision().0, before.0 + 1, "one revision");
    assert_eq!(text_of(&app, id), "14");
    let updated = drawing(&app).field_row(id).expect("the TEXT field row");
    assert_eq!(updated.fields[0].display, "14");
    assert!(updated.validate_against_text("14"));

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("one undo restores the cached text");
    assert_eq!(text_of(&app, id), "old value");
    assert!(!app.can_undo(&DocumentId(1)));
    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("one redo restores the evaluated text");
    assert_eq!(text_of(&app, id), "14");
}

#[test]
fn updatefield_evaluates_acexpr_on_attdef_and_insert_attributes() {
    let attdef_id = EntityId(21);
    let attdef_row = field_row(
        attdef_id,
        FieldHostKind::AttributeDefinition,
        CELL_TEMPLATE,
        false,
        &[("AcExpr", "\\AcExpr ((1+2)*3)", "old default")],
    );
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(
            entity(
                21,
                "AcDbAttributeDefinition",
                attdef_geometry("old default"),
            ),
            vec![attdef_row],
        ),
    );
    select(&mut session, &[21]);
    update_field(&mut app, &mut session);
    assert_eq!(attdef_value(&app, attdef_id), "9");
    let updated = drawing(&app)
        .field_row_at(attdef_id, FieldHostKind::AttributeDefinition)
        .expect("the ATTDEF row");
    assert_eq!(updated.fields[0].display, "9");
    assert!(updated.validate_against_text("9"));

    let insert_id = EntityId(22);
    let insert_row = field_row(
        insert_id,
        FieldHostKind::Attribute { index: 0 },
        CELL_TEMPLATE,
        false,
        &[("AcExpr", "\\AcExpr (10/4)", "old value")],
    );
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(
            entity(22, "AcDbInsert", insert_geometry("old value")),
            vec![insert_row],
        ),
    );
    select(&mut session, &[22]);
    update_field(&mut app, &mut session);
    assert_eq!(attribute_value(&app, insert_id), "2.500000");
    let updated = drawing(&app)
        .field_row_at(insert_id, FieldHostKind::Attribute { index: 0 })
        .expect("the attribute row");
    assert_eq!(updated.fields[0].display, "2.500000");
    assert!(updated.validate_against_text("2.500000"));
}

#[test]
fn an_acexpr_child_reads_the_rows_other_children() {
    let id = EntityId(23);
    let template = "%<\\_FldIdx 0>% / %<\\_FldIdx 1>%";
    let row = field_row(
        id,
        FieldHostKind::Entity,
        template,
        false,
        &[
            ("AcExpr", "\\AcExpr (%<\\_FldIdx 1>%*2)", "old-formula"),
            ("AcVar", "\\AcVar Title", "old-title"),
        ],
    );
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(
            entity(23, "AcDbText", text_geometry("old-formula / old-title")),
            vec![row],
        ),
    );
    set_title(&mut app, "21");
    select(&mut session, &[23]);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_some());
    assert_eq!(drawing(&app).revision().0, before.0 + 1, "one revision");
    assert_eq!(text_of(&app, id), "42.000000 / 21");
    let updated = drawing(&app).field_row(id).expect("the TEXT row");
    assert_eq!(updated.fields[0].display, "42.000000");
    assert_eq!(updated.fields[1].display, "21");
    assert!(updated.validate_against_text("42.000000 / 21"));

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("one undo restores the cached text");
    assert_eq!(text_of(&app, id), "old-formula / old-title");
}

#[test]
fn an_acexpr_text_field_referencing_a_table_cell_keeps_its_cache() {
    let id = EntityId(24);
    let row = field_row(
        id,
        FieldHostKind::Entity,
        CELL_TEMPLATE,
        false,
        &[("AcExpr", "\\AcExpr (A1+1)", "cache")],
    );
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(entity(24, "AcDbText", text_geometry("cache")), vec![row]),
    );
    select(&mut session, &[24]);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_none(), "nothing is written");
    let messages = diagnostic_message(&outcome, "updatefield.not_evaluated");
    assert!(
        messages
            .iter()
            .any(|message| message.contains("needs a host table")),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(text_of(&app, id), "cache");
    assert_eq!(drawing(&app).revision(), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn malformed_and_unsupported_acexpr_fields_keep_their_cache() {
    let malformed_id = EntityId(25);
    let malformed = field_row(
        malformed_id,
        FieldHostKind::Entity,
        CELL_TEMPLATE,
        false,
        &[("AcExpr", "\\AcExpr (2+)", "cache-a")],
    );
    let unsupported_id = EntityId(26);
    let unsupported = field_row(
        unsupported_id,
        FieldHostKind::Entity,
        CELL_TEMPLATE,
        false,
        &[("AcExpr", "\\AcExpr (sin(1))", "cache-b")],
    );
    let (mut app, mut session) = application_with_document();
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
    builder
        .insert_entity(entity(25, "AcDbText", text_geometry("cache-a")))
        .unwrap();
    builder
        .insert_entity(entity(26, "AcDbText", text_geometry("cache-b")))
        .unwrap();
    builder.set_field_rows(vec![malformed, unsupported]);
    install(&mut app, builder.finish().unwrap());
    select(&mut session, &[25, 26]);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_none(), "nothing is written");
    let unsupported_messages = diagnostic_message(&outcome, "updatefield.unsupported");
    assert_eq!(unsupported_messages.len(), 2, "{:?}", outcome.diagnostics);
    assert!(
        unsupported_messages
            .iter()
            .any(|message| message.contains("outside the supported UPDATEFIELD subset or invalid")),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(text_of(&app, malformed_id), "cache-a");
    assert_eq!(text_of(&app, unsupported_id), "cache-b");
    assert_eq!(drawing(&app).revision(), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn updatefield_refreshes_a_table_cell_formula_in_one_undo_step() {
    let table_id = EntityId(30);
    let row = cell_row(table_id, 0, 2, "\\AcExpr (A1+B1)", "old");
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(
            entity(
                30,
                "AcDbTable",
                SemanticGeometry::Table(Box::new(table_geometry(1, 3, &["2", "3", "old"]))),
            ),
            vec![row],
        ),
    );
    select(&mut session, &[30]);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_some(), "a real transaction");
    assert_eq!(outcome.objects, vec![ObjectId(30)]);
    assert_eq!(drawing(&app).revision().0, before.0 + 1, "one revision");
    assert_eq!(cell_text(&app, table_id, 0, 2), "5");
    assert_eq!(
        cell_text(&app, table_id, 0, 0),
        "2",
        "plain cells are untouched"
    );
    let updated = cell_row_at(&app, table_id, 0, 2);
    assert_eq!(updated.fields[0].display, "5");
    assert!(updated.validate_against_text("5"));

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("one undo restores the cached cell text");
    assert_eq!(cell_text(&app, table_id, 0, 2), "old");
    assert!(!app.can_undo(&DocumentId(1)));
    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("one redo restores the evaluated cell text");
    assert_eq!(cell_text(&app, table_id, 0, 2), "5");
}

#[test]
fn table_formula_dependencies_resolve_regardless_of_cell_order() {
    let table_id = EntityId(31);
    let rows = vec![
        cell_row(table_id, 0, 1, "\\AcExpr (C1*2)", "old-b"),
        cell_row(table_id, 0, 2, "\\AcExpr (A1+1)", "old-c"),
    ];
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(
            entity(
                31,
                "AcDbTable",
                SemanticGeometry::Table(Box::new(table_geometry(1, 3, &["2", "old-b", "old-c"]))),
            ),
            rows,
        ),
    );
    select(&mut session, &[31]);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_some());
    assert_eq!(drawing(&app).revision().0, before.0 + 1, "one revision");
    assert_eq!(cell_text(&app, table_id, 0, 1), "6");
    assert_eq!(cell_text(&app, table_id, 0, 2), "3");
    assert_eq!(cell_row_at(&app, table_id, 0, 1).fields[0].display, "6");
    assert_eq!(cell_row_at(&app, table_id, 0, 2).fields[0].display, "3");

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("one undo restores both cached cells");
    assert_eq!(cell_text(&app, table_id, 0, 1), "old-b");
    assert_eq!(cell_text(&app, table_id, 0, 2), "old-c");
    assert!(!app.can_undo(&DocumentId(1)));
    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("one redo restores both evaluated cells");
    assert_eq!(cell_text(&app, table_id, 0, 1), "6");
    assert_eq!(cell_text(&app, table_id, 0, 2), "3");
}

#[test]
fn a_formula_cycle_keeps_every_cache_and_reports_not_evaluated() {
    let table_id = EntityId(32);
    let rows = vec![
        cell_row(table_id, 0, 0, "\\AcExpr (B1+1)", "old-a"),
        cell_row(table_id, 0, 1, "\\AcExpr (A1+1)", "old-b"),
    ];
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(
            entity(
                32,
                "AcDbTable",
                SemanticGeometry::Table(Box::new(table_geometry(1, 2, &["old-a", "old-b"]))),
            ),
            rows,
        ),
    );
    select(&mut session, &[32]);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_none(), "nothing is written for a cycle");
    let messages = diagnostic_message(&outcome, "updatefield.not_evaluated");
    assert_eq!(messages.len(), 2, "{:?}", outcome.diagnostics);
    assert!(
        messages
            .iter()
            .all(|message| message.contains("circular cell reference")),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(cell_text(&app, table_id, 0, 0), "old-a");
    assert_eq!(cell_text(&app, table_id, 0, 1), "old-b");
    assert_eq!(drawing(&app).revision(), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn a_self_referencing_table_cell_formula_keeps_its_cache() {
    let table_id = EntityId(35);
    let row = cell_row(table_id, 0, 0, "\\AcExpr (A1+1)", "old");
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(
            entity(
                35,
                "AcDbTable",
                SemanticGeometry::Table(Box::new(table_geometry(1, 1, &["old"]))),
            ),
            vec![row],
        ),
    );
    select(&mut session, &[35]);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_none());
    let messages = diagnostic_message(&outcome, "updatefield.not_evaluated");
    assert!(
        messages
            .iter()
            .any(|message| message.contains("circular cell reference")),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(cell_text(&app, table_id, 0, 0), "old");
    assert_eq!(drawing(&app).revision(), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn a_formula_referencing_a_non_formula_field_cell_is_unresolved() {
    let table_id = EntityId(33);
    let rows = vec![
        field_row(
            table_id,
            FieldHostKind::TableCell { row: 0, column: 0 },
            CELL_TEMPLATE,
            false,
            &[("AcVar", "\\AcVar Title", "P")],
        ),
        cell_row(table_id, 0, 1, "\\AcExpr (A1+1)", "old-b"),
    ];
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(
            entity(
                33,
                "AcDbTable",
                SemanticGeometry::Table(Box::new(table_geometry(1, 2, &["P", "old-b"]))),
            ),
            rows,
        ),
    );
    set_title(&mut app, "P");
    select(&mut session, &[33]);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_none(), "nothing is written");
    let messages = diagnostic_message(&outcome, "updatefield.not_evaluated");
    assert!(
        messages
            .iter()
            .any(|message| message.contains("not a single AcExpr formula")),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(cell_text(&app, table_id, 0, 1), "old-b");
    assert_eq!(drawing(&app).revision(), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn a_table_formula_formats_its_number_and_an_unsupported_function_keeps_its_cache() {
    let table_id = EntityId(34);
    let rows = vec![
        cell_row(table_id, 0, 1, "\\AcExpr (A1/2) \\f \"%lu2%pr2\"", "old-b"),
        cell_row(table_id, 0, 2, "\\AcExpr (sin(A1))", "old-c"),
    ];
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(
            entity(
                34,
                "AcDbTable",
                SemanticGeometry::Table(Box::new(table_geometry(1, 3, &["5", "old-b", "old-c"]))),
            ),
            rows,
        ),
    );
    select(&mut session, &[34]);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_some(), "the supported cell is written");
    assert_eq!(drawing(&app).revision().0, before.0 + 1, "one revision");
    assert_eq!(cell_text(&app, table_id, 0, 1), "2.50");
    assert_eq!(
        cell_text(&app, table_id, 0, 2),
        "old-c",
        "the unsupported cell keeps its cache"
    );
    assert_eq!(cell_row_at(&app, table_id, 0, 1).fields[0].display, "2.50");
    assert!(
        diagnostic_message(&outcome, "updatefield.unsupported")
            .iter()
            .any(|message| message.contains("function 'sin'")),
        "{:?}",
        outcome.diagnostics
    );

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("one undo restores the formatted cell");
    assert_eq!(cell_text(&app, table_id, 0, 1), "old-b");
    assert_eq!(cell_text(&app, table_id, 0, 2), "old-c");
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn a_table_formula_ranges_skip_blank_cells_and_reject_a_blank_direct_operand() {
    let table_id = EntityId(36);
    let rows = vec![
        cell_row(table_id, 0, 2, "\\AcExpr (Sum(A1:B1))", "old-sum"),
        cell_row(table_id, 1, 1, "\\AcExpr (A2+1)", "old-direct"),
    ];
    // Row 0: A1 = 3, B1 = blank, C1 = Sum formula (the range excludes C1).
    // Row 1: A2 = blank, B2 = direct blank operand, C2 = blank.
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(
            entity(
                36,
                "AcDbTable",
                SemanticGeometry::Table(Box::new(table_geometry(
                    2,
                    3,
                    &["3", " ", "old-sum", " ", "old-direct", ""],
                ))),
            ),
            rows,
        ),
    );
    select(&mut session, &[36]);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_some(), "the range sum is written");
    assert_eq!(drawing(&app).revision().0, before.0 + 1);
    assert_eq!(cell_text(&app, table_id, 0, 2), "3");
    assert_eq!(
        cell_text(&app, table_id, 1, 1),
        "old-direct",
        "blank direct operand keeps cache"
    );
    assert!(
        diagnostic_message(&outcome, "updatefield.unsupported")
            .iter()
            .any(|message| message.contains("blank or not numeric")),
        "{:?}",
        outcome.diagnostics
    );
}
