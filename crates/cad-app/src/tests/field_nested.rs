//! `UPDATEFIELD` with modeled nested child fields (an `AcExpr` field's own
//! operand fields, `.ymodel` minor 125).
//!
//! The row is built with `FieldSpan::children`; `%<\_FldIdx N>%` resolves the
//! formula's nested children (evaluated recursively, bounded to 8 levels)
//! instead of the row's flat slots, the cached child displays are refreshed
//! beside the formula's display, and one transaction/undo step still covers it.

use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    AttributeDefinition, AttributeFlags, AttributeText, AttributeValue, BlockId, DatabaseId,
    DocumentId, EntityId, FieldChild, FieldHostKind, FieldRow, FieldSpan, LayerId, ObjectId,
    Revision, SemanticGeometry, SpaceId, StyleId, TableCellAlignment, TableCellBorders,
    TableCellFormat, TableCellGeometry, TableCellState, TableColumnGeometry, TableFrame,
    TableGeometry, TableParts, TableRowGeometry, TextAlignH, TextAlignV, Transform3,
};

const NESTED_TEMPLATE: &str = "%<\\_FldIdx 0>%";
const NESTED_CODE: &str = "\\AcExpr (%<\\_FldIdx 0>%+%<\\_FldIdx 1>%)";

fn leaf(evaluator: &str, code: &str, display: &str) -> FieldChild {
    FieldChild {
        evaluator: evaluator.into(),
        code: code.into(),
        format: String::new(),
        evaluation_option: 63,
        display: display.into(),
        children: Vec::new(),
        object_refs: Vec::new(),
    }
}

fn nested_titles() -> Vec<FieldChild> {
    vec![
        leaf("AcVar", "\\AcVar Title", "old-title"),
        leaf("AcVar", "\\AcVar Author", "old-author"),
    ]
}

fn nested_row(
    entity: EntityId,
    host: FieldHostKind,
    mtext: bool,
    code: &str,
    display: &str,
) -> FieldRow {
    FieldRow::from_parts_at(
        entity,
        host,
        NESTED_TEMPLATE.to_string(),
        mtext,
        vec![FieldSpan {
            start: 0,
            end: 0,
            evaluator: "AcExpr".into(),
            code: code.into(),
            format: String::new(),
            evaluation_option: 63,
            display: display.into(),
            children: nested_titles(),
            object_refs: Vec::new(),
        }],
    )
    .expect("the nested field row is valid")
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

fn database_with(entity: DbEntity, row: FieldRow) -> cad_db::DrawingDatabase {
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
    builder.set_field_rows(vec![row]);
    builder.finish().unwrap()
}

fn install(app: &mut Application, drawing: cad_db::DrawingDatabase) {
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
}

fn set_metadata(app: &mut Application, title: &str, author: &str) {
    let document = app
        .workspace
        .documents
        .get_mut(&DocumentId(1))
        .expect("document is open");
    let drawing = Arc::make_mut(&mut document.drawing);
    let mut metadata = cad_db::DocumentMetadata::default();
    metadata.title = Some(title.into());
    metadata.author = Some(author.into());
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

fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    app.workspace.documents[&DocumentId(1)].drawing.as_ref()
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

fn diagnostic_message<'a>(outcome: &'a CommandOutcome, code: &str) -> Vec<&'a str> {
    outcome
        .diagnostics
        .iter()
        .filter(|row| row.code == code)
        .map(|row| row.message.as_str())
        .collect()
}

#[test]
fn updatefield_evaluates_nested_acexpr_on_text_and_mtext_hosts() {
    for (id, type_key, mtext) in [(30u128, "AcDbText", false), (31u128, "AcDbMText", true)] {
        let row = nested_row(
            EntityId(id),
            FieldHostKind::Entity,
            mtext,
            NESTED_CODE,
            "old value",
        );
        let (mut app, mut session) = application_with_document();
        install(
            &mut app,
            database_with(entity(id, type_key, text_geometry("old value")), row),
        );
        set_metadata(&mut app, "21", "3");
        select(&mut session, &[id]);
        let before = drawing(&app).revision();

        let outcome = update_field(&mut app, &mut session);
        assert!(outcome.changes.is_some(), "a real transaction");
        assert_eq!(drawing(&app).revision().0, before.0 + 1, "one revision");
        assert_eq!(text_of(&app, EntityId(id)), "24.000000");
        let updated = drawing(&app).field_row(EntityId(id)).expect("the TEXT row");
        assert_eq!(updated.fields[0].display, "24.000000");
        assert_eq!(updated.fields[0].children.len(), 2);
        assert_eq!(updated.fields[0].children[0].display, "21");
        assert_eq!(updated.fields[0].children[1].display, "3");
        assert!(updated.validate_against_text("24.000000"));

        // One undo restores the cached text (and the row's previous child
        // caches stay the imported ones).
        app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
            .expect("one undo restores the cached text");
        assert_eq!(text_of(&app, EntityId(id)), "old value");
    }
}

#[test]
fn updatefield_evaluates_nested_acexpr_on_attdef_and_insert_attributes() {
    let attdef_id = EntityId(32);
    let attdef_row = nested_row(
        attdef_id,
        FieldHostKind::AttributeDefinition,
        false,
        NESTED_CODE,
        "old default",
    );
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(
            entity(
                32,
                "AcDbAttributeDefinition",
                attdef_geometry("old default"),
            ),
            attdef_row,
        ),
    );
    set_metadata(&mut app, "21", "3");
    select(&mut session, &[32]);
    update_field(&mut app, &mut session);
    assert_eq!(attdef_value(&app, attdef_id), "24.000000");
    let updated = drawing(&app)
        .field_row_at(attdef_id, FieldHostKind::AttributeDefinition)
        .expect("the ATTDEF row");
    assert_eq!(updated.fields[0].children[0].display, "21");
    assert_eq!(updated.fields[0].children[1].display, "3");

    let insert_id = EntityId(33);
    let insert_row = nested_row(
        insert_id,
        FieldHostKind::Attribute { index: 0 },
        false,
        NESTED_CODE,
        "old value",
    );
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(
            entity(33, "AcDbInsert", insert_geometry("old value")),
            insert_row,
        ),
    );
    set_metadata(&mut app, "21", "3");
    select(&mut session, &[33]);
    update_field(&mut app, &mut session);
    assert_eq!(attribute_value(&app, insert_id), "24.000000");
    let updated = drawing(&app)
        .field_row_at(insert_id, FieldHostKind::Attribute { index: 0 })
        .expect("the attribute row");
    assert_eq!(updated.fields[0].display, "24.000000");
    assert_eq!(updated.fields[0].children[1].display, "3");
}

#[test]
fn updatefield_evaluates_nested_acexpr_in_a_table_cell_in_one_transaction() {
    let id = EntityId(34);
    let row = nested_row(
        id,
        FieldHostKind::TableCell { row: 0, column: 0 },
        false,
        "\\AcExpr (%<\\_FldIdx 0>%*%<\\_FldIdx 1>%)",
        "old",
    );
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(
            entity(
                34,
                "AcDbTable",
                SemanticGeometry::Table(Box::new(table_geometry("old"))),
            ),
            row,
        ),
    );
    set_metadata(&mut app, "21", "3");
    select(&mut session, &[34]);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_some(), "a real transaction");
    assert_eq!(drawing(&app).revision().0, before.0 + 1, "one revision");
    assert_eq!(cell_text(&app, id, 0, 0), "63.000000");
    let updated = drawing(&app)
        .field_row_at(id, FieldHostKind::TableCell { row: 0, column: 0 })
        .expect("the cell row");
    assert_eq!(updated.fields[0].display, "63.000000");
    assert_eq!(updated.fields[0].children[0].display, "21");
    assert_eq!(updated.fields[0].children[1].display, "3");

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("one undo restores the cell text");
    assert_eq!(cell_text(&app, id, 0, 0), "old");
}

#[test]
fn a_nested_formula_with_a_missing_operand_keeps_its_cache() {
    let id = EntityId(35);
    let row = nested_row(
        id,
        FieldHostKind::Entity,
        false,
        "\\AcExpr (%<\\_FldIdx 7>%+1)",
        "cache",
    );
    let (mut app, mut session) = application_with_document();
    install(
        &mut app,
        database_with(entity(35, "AcDbText", text_geometry("cache")), row),
    );
    select(&mut session, &[35]);
    let before = drawing(&app).revision();

    let outcome = update_field(&mut app, &mut session);
    assert!(outcome.changes.is_none(), "nothing is written");
    let messages = diagnostic_message(&outcome, "updatefield.not_evaluated");
    assert!(
        messages
            .iter()
            .any(|message| message.contains("modeled child fields")),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(text_of(&app, id), "cache");
    assert_eq!(drawing(&app).revision(), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
