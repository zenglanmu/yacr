//! `UPDATEFIELD` on TABLE cell fields and ATTDEF/ATTRIB fields.
//!
//! The importer models a TABLE cell `_text` field on the table entity (host
//! `table_cell`) and an attribute field on the ATTDEF entity (host `entity`) or
//! on the owning INSERT (host `attribute`). `UPDATEFIELD` re-evaluates those
//! rows through the same supported AcVar subset as TEXT/MTEXT hosts: one
//! transaction, one undo step, cached text kept when the evaluator is outside
//! the subset or its source is absent.

use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    AttributeDefinition, AttributeFlags, AttributeText, AttributeValue, BlockId, DatabaseId,
    DocumentId, EntityId, FieldHostKind, FieldRow, FieldSpan, LayerId, ObjectId, Revision,
    SemanticGeometry, SpaceId, StyleId, TableCellAlignment, TableCellBorders, TableCellFormat,
    TableCellGeometry, TableCellState, TableColumnGeometry, TableFrame, TableGeometry, TableParts,
    TableRowGeometry, Transform3,
};

fn field_row(entity: EntityId, host: FieldHostKind, code: &str, display: &str) -> FieldRow {
    FieldRow::from_parts_at(
        entity,
        host,
        "%<\\_FldIdx 0>%".into(),
        false,
        vec![FieldSpan {
            start: 0,
            end: 0,
            evaluator: "AcVar".into(),
            code: code.into(),
            format: String::new(),
            evaluation_option: 63,
            display: display.into(),
            children: Vec::new(),
            object_refs: Vec::new(),
        }],
    )
    .expect("the field row is valid")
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

fn table_geometry(text: &str) -> TableGeometry {
    TableGeometry::new(TableParts {
        frame: TableFrame::default(),
        columns: vec![TableColumnGeometry {
            width: 4.0,
            name: "A".into(),
        }],
        rows: vec![TableRowGeometry {
            height: 3.0,
            cells: vec![cell_geometry(text)],
        }],
        style_name: "Standard".into(),
        name: String::new(),
        description: String::new(),
    })
    .expect("the 1x1 table is valid")
}

fn table_entity(id: u128, text: &str) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbTable".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Table(Box::new(table_geometry(text))),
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

fn attdef_entity(id: u128, default_value: &str) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbAttributeDefinition".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: attdef_geometry(default_value),
        draw_order: 0,
    }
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

fn insert_entity(id: u128, value: &str) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbInsert".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: insert_geometry(value),
        draw_order: 0,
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

fn select(session: &mut SessionState, id: u128) {
    session.selection = SelectionSet::from_refs(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(id),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
}

fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    app.workspace.documents[&DocumentId(1)].drawing.as_ref()
}

fn cell_text(app: &Application, id: EntityId) -> String {
    match &drawing(app).entity(id).expect("the table exists").geometry {
        SemanticGeometry::Table(table) => table.cell(0, 0).expect("cell 0,0").text.clone(),
        other => panic!("entity {id:?} is not a table: {other:?}"),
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

#[test]
fn updatefield_refreshes_a_table_cell_field_in_one_undo_step() {
    let table_id = EntityId(5);
    let row = field_row(
        table_id,
        FieldHostKind::TableCell { row: 0, column: 0 },
        "\\AcVar Title",
        "old title",
    );
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(table_entity(5, "old title"), vec![row]),
    );
    set_title(&mut app, "Pump Station");
    select(&mut session, 5);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(
        outcome.changes.is_some(),
        "the update is a real transaction"
    );
    assert_eq!(outcome.objects, vec![ObjectId(5)]);
    assert_eq!(drawing(&app).revision().0, before.0 + 1, "one revision");
    assert!(app.can_undo(&DocumentId(1)), "one undo step");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "drawing.updatefield"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(cell_text(&app, table_id), "Pump Station");
    let updated = drawing(&app)
        .field_row_at(table_id, FieldHostKind::TableCell { row: 0, column: 0 })
        .expect("the cell field row survives");
    assert_eq!(updated.fields[0].display, "Pump Station");
    assert!(updated.validate_against_text("Pump Station"));

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("one undo restores the cached cell text");
    assert_eq!(cell_text(&app, table_id), "old title");
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(
        drawing(&app)
            .field_row_at(table_id, FieldHostKind::TableCell { row: 0, column: 0 })
            .is_some(),
        "the field definitions stay on the cell; only the cache is re-derived"
    );
    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("one redo restores the evaluated text");
    assert_eq!(cell_text(&app, table_id), "Pump Station");
}

#[test]
fn updatefield_refreshes_an_attdef_field_in_one_undo_step() {
    let attdef_id = EntityId(6);
    let row = field_row(
        attdef_id,
        FieldHostKind::AttributeDefinition,
        "\\AcVar Title",
        "old title",
    );
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(attdef_entity(6, "old title"), vec![row]),
    );
    set_title(&mut app, "Pump Station");
    select(&mut session, 6);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(
        outcome.changes.is_some(),
        "the update is a real transaction"
    );
    assert_eq!(outcome.objects, vec![ObjectId(6)]);
    assert_eq!(drawing(&app).revision().0, before.0 + 1, "one revision");
    assert!(app.can_undo(&DocumentId(1)));
    assert_eq!(attdef_value(&app, attdef_id), "Pump Station");
    let updated = drawing(&app)
        .field_row_at(attdef_id, FieldHostKind::AttributeDefinition)
        .expect("the ATTDEF row");
    assert_eq!(updated.fields[0].display, "Pump Station");
    assert!(updated.validate_against_text("Pump Station"));

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("one undo restores the cached default value");
    assert_eq!(attdef_value(&app, attdef_id), "old title");
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn updatefield_refreshes_an_insert_attribute_field_in_one_undo_step() {
    let insert_id = EntityId(7);
    let row = field_row(
        insert_id,
        FieldHostKind::Attribute { index: 0 },
        "\\AcVar Title",
        "old title",
    );
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(insert_entity(7, "old title"), vec![row]),
    );
    set_title(&mut app, "Pump Station");
    select(&mut session, 7);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(
        outcome.changes.is_some(),
        "the update is a real transaction"
    );
    assert_eq!(outcome.objects, vec![ObjectId(7)]);
    assert_eq!(drawing(&app).revision().0, before.0 + 1, "one revision");
    assert!(app.can_undo(&DocumentId(1)));
    assert_eq!(attribute_value(&app, insert_id), "Pump Station");
    let updated = drawing(&app)
        .field_row_at(insert_id, FieldHostKind::Attribute { index: 0 })
        .expect("the attribute row");
    assert_eq!(updated.fields[0].display, "Pump Station");
    assert!(updated.validate_against_text("Pump Station"));

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("one undo restores the cached attribute value");
    assert_eq!(attribute_value(&app, insert_id), "old title");
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn an_unsupported_table_cell_evaluator_keeps_its_cache_and_reports_unsupported() {
    let table_id = EntityId(8);
    let row = field_row(
        table_id,
        FieldHostKind::TableCell { row: 0, column: 0 },
        "\\AcBogus Value",
        "cached",
    );
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(table_entity(8, "cached"), vec![row]),
    );
    select(&mut session, 8);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_none(), "nothing is written");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "updatefield.unsupported"),
        "{:?}",
        outcome.diagnostics
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "updatefield.unchanged"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(cell_text(&app, table_id), "cached");
    assert_eq!(drawing(&app).revision(), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn a_table_cell_field_with_no_source_keeps_its_cache_and_reports_not_evaluated() {
    let table_id = EntityId(9);
    let row = field_row(
        table_id,
        FieldHostKind::TableCell { row: 0, column: 0 },
        "\\AcVar AnnotationScale",
        "1:100",
    );
    let (mut app, mut session) = application_with_document();
    install(&mut app, database_with(table_entity(9, "1:100"), vec![row]));
    select(&mut session, 9);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_none(), "nothing is written");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "updatefield.not_evaluated"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(cell_text(&app, table_id), "1:100");
    assert_eq!(drawing(&app).revision(), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn plain_tables_and_attributes_have_no_fields_and_keep_the_old_no_fields_error() {
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(table_entity(10, "plain cell"), Vec::new()),
    );
    select(&mut session, 10);
    let before = drawing(&app).revision();
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::UpdateField),
                CommandPayload::None,
            ),
        )
        .expect_err("a plain table has no modeled field");
    match error {
        CadError::InvalidInput(reason) => {
            assert!(reason.starts_with("updatefield.no_fields:"), "{reason}")
        }
        other => panic!("plain table must be InvalidInput, got {other:?}"),
    }
    assert_eq!(drawing(&app).revision(), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert_eq!(cell_text(&app, EntityId(10)), "plain cell");

    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(attdef_entity(11, "plain default"), Vec::new()),
    );
    select(&mut session, 11);
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::UpdateField),
                CommandPayload::None,
            ),
        )
        .expect_err("a plain ATTDEF has no modeled field");
    match error {
        CadError::InvalidInput(reason) => {
            assert!(reason.starts_with("updatefield.no_fields:"), "{reason}")
        }
        other => panic!("plain ATTDEF must be InvalidInput, got {other:?}"),
    }
    assert_eq!(attdef_value(&app, EntityId(11)), "plain default");
}

#[test]
fn a_cell_field_row_round_trips_through_the_snapshot_codec() {
    let table_id = EntityId(12);
    let row = field_row(
        table_id,
        FieldHostKind::TableCell { row: 0, column: 0 },
        "\\AcVar Title",
        "Pump Station",
    );
    let (mut app, _) = application_with_document();
    install(
        &mut app,
        database_with(table_entity(12, "Pump Station"), vec![row]),
    );
    set_title(&mut app, "Ignored");
    let snapshot = {
        let document = &app.workspace.documents[&DocumentId(1)];
        document
            .drawing
            .snapshot(
                document.units.clone(),
                document.identity.clone(),
                document.resource_keys.clone(),
                document.drawing.revision(),
            )
            .expect("snapshot")
    };
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Fields)
        .expect("tables/fields.json is present");
    assert_eq!(rows.len(), 1);
    assert!(rows[0].get("host").is_some(), "the cell host is persisted");
    let reopened = cad_db::DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    let row = reopened
        .field_row_at(table_id, FieldHostKind::TableCell { row: 0, column: 0 })
        .expect("the cell field row survives");
    assert_eq!(row.fields[0].code, "\\AcVar Title");
    assert_eq!(row.fields[0].display, "Pump Station");
}

#[test]
fn a_stale_table_cell_field_row_is_reported_and_the_cell_text_kept() {
    let table_id = EntityId(13);
    let row = FieldRow::from_parts_at(
        table_id,
        FieldHostKind::TableCell { row: 0, column: 0 },
        "Title: %<\\_FldIdx 0>%".into(),
        false,
        vec![FieldSpan {
            start: 0,
            end: 0,
            evaluator: "AcVar".into(),
            code: "\\AcVar Title".into(),
            format: String::new(),
            evaluation_option: 63,
            display: "old title".into(),
            children: Vec::new(),
            object_refs: Vec::new(),
        }],
    )
    .expect("the row is valid");
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(table_entity(13, "typed over"), vec![row]),
    );
    set_title(&mut app, "Pump Station");
    select(&mut session, 13);
    let before = drawing(&app).revision();
    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_none());
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "updatefield.stale"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(cell_text(&app, table_id), "typed over");
    assert_eq!(drawing(&app).revision(), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
