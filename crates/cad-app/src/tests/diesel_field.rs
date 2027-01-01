//! `UPDATEFIELD` with `AcDiesel` fields (Round 60).
//!
//! One transaction re-evaluates the bounded DIESEL subset on TEXT/MTEXT,
//! ATTDEF, TABLE cells and INSERT attribute values; an unavailable DIESEL
//! variable keeps the cached text with `updatefield.not_evaluated`, a
//! malformed/bounded expression keeps it with `updatefield.unsupported`. A
//! nested `AcDiesel` child of an `AcExpr` field is evaluated and its cached
//! display refreshed beside the formula's.

use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    AttributeDefinition, AttributeFlags, AttributeText, AttributeValue, BlockId, DatabaseId,
    DocumentId, EntityId, FieldChild, FieldHostKind, FieldRow, FieldSpan, LayerId, ObjectId,
    Revision, SemanticGeometry, SpaceId, StyleId, TableCellAlignment, TableCellBorders,
    TableCellFormat, TableCellGeometry, TableCellState, TableColumnGeometry, TableFrame,
    TableGeometry, TableParts, TableRowGeometry, TextAlignH, TextAlignV, Transform3,
};

const CELL_TEMPLATE: &str = "%<\\_FldIdx 0>%";
const TITLE_CODE: &str = "\\AcDiesel $(getvar,title)";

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
            name: "C0".into(),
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

fn database_with_many(entities: Vec<DbEntity>, rows: Vec<FieldRow>) -> cad_db::DrawingDatabase {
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

fn database_with(entity: DbEntity, rows: Vec<FieldRow>) -> cad_db::DrawingDatabase {
    database_with_many(vec![entity], rows)
}

fn install(app: &mut Application, drawing: cad_db::DrawingDatabase) {
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
}

fn document_metadata(
    title: &str,
    author: Option<&str>,
    custom: Option<(&str, &str)>,
) -> cad_db::DocumentMetadata {
    let mut metadata = cad_db::DocumentMetadata::default();
    metadata.title = Some(title.into());
    metadata.author = author.map(str::to_string);
    if let Some((name, value)) = custom {
        metadata.custom.insert(name.into(), value.into());
    }
    metadata
}

fn apply_metadata(app: &mut Application, metadata: cad_db::DocumentMetadata) {
    let document = app
        .workspace
        .documents
        .get_mut(&DocumentId(1))
        .expect("document is open");
    let drawing = Arc::make_mut(&mut document.drawing);
    let _ = drawing.set_document_metadata(metadata, cad_domain::TransactionId(1), "test metadata");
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

fn diagnostic_codes(outcome: &CommandOutcome) -> Vec<&str> {
    outcome
        .diagnostics
        .iter()
        .map(|row| row.code.as_str())
        .collect()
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
fn updatefield_evaluates_acdiesel_on_text_and_mtext_in_one_undo_step() {
    let text_id = EntityId(20);
    let mtext_id = EntityId(21);
    let mtext_code = "\\AcDiesel $(edtime, 2452257.345, YYYY-MO-DD)";
    let rows = vec![
        field_row(
            text_id,
            FieldHostKind::Entity,
            CELL_TEMPLATE,
            false,
            &[("AcDiesel", TITLE_CODE, "old title")],
        ),
        field_row(
            mtext_id,
            FieldHostKind::Entity,
            CELL_TEMPLATE,
            true,
            &[("AcDiesel", mtext_code, "old date")],
        ),
    ];
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with_many(
            vec![
                entity(20, "AcDbText", text_geometry("old title")),
                entity(21, "AcDbMText", text_geometry("old date")),
            ],
            rows,
        ),
    );
    apply_metadata(
        &mut app,
        document_metadata("Pump Station", Some("Lin"), None),
    );
    select(&mut session, &[20, 21]);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_some(), "a real transaction");
    assert_eq!(drawing(&app).revision().0, before.0 + 1, "one revision");
    assert_eq!(text_of(&app, text_id), "Pump Station");
    assert_eq!(text_of(&app, mtext_id), "2001-12-13");
    let updated = drawing(&app)
        .field_row(text_id)
        .expect("the TEXT field row");
    assert_eq!(updated.fields[0].display, "Pump Station");
    assert!(updated.validate_against_text("Pump Station"));
    assert_eq!(
        drawing(&app)
            .field_row(mtext_id)
            .expect("the MTEXT field row")
            .fields[0]
            .display,
        "2001-12-13"
    );

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("one undo restores the cached text");
    assert_eq!(text_of(&app, text_id), "old title");
    assert_eq!(text_of(&app, mtext_id), "old date");
    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("one redo restores the evaluated text");
    assert_eq!(text_of(&app, text_id), "Pump Station");
    assert_eq!(text_of(&app, mtext_id), "2001-12-13");
}

#[test]
fn updatefield_evaluates_acdiesel_on_attdef_table_cell_and_insert_attribute() {
    let attdef_id = EntityId(21);
    let table_id = EntityId(22);
    let insert_id = EntityId(23);
    let rows = vec![
        field_row(
            attdef_id,
            FieldHostKind::AttributeDefinition,
            CELL_TEMPLATE,
            false,
            &[("AcDiesel", "\\AcDiesel $(+, 2, 3)", "old default")],
        ),
        field_row(
            table_id,
            FieldHostKind::TableCell { row: 0, column: 0 },
            CELL_TEMPLATE,
            false,
            &[(
                "AcDiesel",
                "\\AcDiesel $(getvar,customdp.Project)",
                "old cell",
            )],
        ),
        field_row(
            insert_id,
            FieldHostKind::Attribute { index: 0 },
            CELL_TEMPLATE,
            false,
            &[(
                "AcDiesel",
                "\\AcDiesel $(upper,$(getvar,author))",
                "old attr",
            )],
        ),
    ];
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with_many(
            vec![
                entity(
                    21,
                    "AcDbAttributeDefinition",
                    attdef_geometry("old default"),
                ),
                entity(
                    22,
                    "AcDbTable",
                    SemanticGeometry::Table(Box::new(table_geometry("old cell"))),
                ),
                entity(23, "AcDbInsert", insert_geometry("old attr")),
            ],
            rows,
        ),
    );
    apply_metadata(
        &mut app,
        document_metadata("Pump Station", Some("Lin"), Some(("Project", "P-42"))),
    );
    select(&mut session, &[21, 22, 23]);

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_some(), "a real transaction");
    assert_eq!(attdef_value(&app, attdef_id), "5");
    assert_eq!(cell_text(&app, table_id, 0, 0), "P-42");
    assert_eq!(attribute_value(&app, insert_id), "LIN");
    assert_eq!(
        drawing(&app)
            .field_row_at(table_id, FieldHostKind::TableCell { row: 0, column: 0 })
            .expect("the cell field row survives")
            .fields[0]
            .display,
        "P-42"
    );
    assert!(diagnostic_codes(&outcome).contains(&"drawing.updatefield"));

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("one undo restores all three hosts");
    assert_eq!(attdef_value(&app, attdef_id), "old default");
    assert_eq!(cell_text(&app, table_id, 0, 0), "old cell");
    assert_eq!(attribute_value(&app, insert_id), "old attr");
}

#[test]
fn updatefield_keeps_the_cache_for_unavailable_variables_and_bounded_expressions() {
    let unavailable_id = EntityId(20);
    let malformed_id = EntityId(21);
    let rows = vec![
        field_row(
            unavailable_id,
            FieldHostKind::Entity,
            CELL_TEMPLATE,
            false,
            &[("AcDiesel", "\\AcDiesel $(getvar,ctab)", "old tab")],
        ),
        field_row(
            malformed_id,
            FieldHostKind::Entity,
            CELL_TEMPLATE,
            false,
            &[(
                "AcDiesel",
                "\\AcDiesel $(+,1,2,3,4,5,6,7,8,9,10)",
                "old bad",
            )],
        ),
    ];
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with_many(
            vec![
                entity(20, "AcDbText", text_geometry("old tab")),
                entity(21, "AcDbText", text_geometry("old bad")),
            ],
            rows,
        ),
    );
    apply_metadata(
        &mut app,
        document_metadata("Pump Station", Some("Lin"), None),
    );
    select(&mut session, &[20, 21]);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_none(), "nothing was rewritten");
    assert_eq!(drawing(&app).revision().0, before.0, "no revision");
    assert_eq!(text_of(&app, unavailable_id), "old tab");
    assert_eq!(text_of(&app, malformed_id), "old bad");
    let not_evaluated = diagnostic_messages(&outcome, "updatefield.not_evaluated");
    assert_eq!(not_evaluated.len(), 1, "{:?}", outcome.diagnostics);
    assert!(not_evaluated[0].contains("ctab"), "{}", not_evaluated[0]);
    let unsupported = diagnostic_messages(&outcome, "updatefield.unsupported");
    assert_eq!(unsupported.len(), 1, "{:?}", outcome.diagnostics);
    assert!(unsupported[0].contains("at most 9"), "{}", unsupported[0]);
    assert!(diagnostic_codes(&outcome).contains(&"updatefield.unchanged"));
}

#[test]
fn updatefield_refreshes_a_nested_diesel_child_beside_its_acexpr_parent() {
    let id = EntityId(20);
    let nested = vec![FieldChild {
        evaluator: "AcDiesel".into(),
        code: "\\AcDiesel $(+, 20, 1)".into(),
        format: String::new(),
        evaluation_option: 63,
        display: "old child".into(),
        children: Vec::new(),
        object_refs: Vec::new(),
    }];
    let row = FieldRow::from_parts_at(
        id,
        FieldHostKind::Entity,
        CELL_TEMPLATE.to_string(),
        false,
        vec![FieldSpan {
            start: 0,
            end: 0,
            evaluator: "AcExpr".into(),
            code: "\\AcExpr (%<\\_FldIdx 0>%+1)".into(),
            format: String::new(),
            evaluation_option: 63,
            display: "old parent".into(),
            children: nested,
            object_refs: Vec::new(),
        }],
    )
    .expect("the nested field row is valid");
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(
            entity(20, "AcDbText", text_geometry("old parent")),
            vec![row],
        ),
    );
    select(&mut session, &[20]);

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_some(), "a real transaction");
    assert_eq!(text_of(&app, id), "22.000000");
    let updated = drawing(&app).field_row(id).expect("the TEXT field row");
    assert_eq!(updated.fields[0].display, "22.000000");
    assert_eq!(updated.fields[0].children.len(), 1);
    assert_eq!(updated.fields[0].children[0].evaluator, "AcDiesel");
    assert_eq!(updated.fields[0].children[0].display, "21");
}
