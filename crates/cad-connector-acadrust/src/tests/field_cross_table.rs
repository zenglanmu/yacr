//! Cross-table `AcExpr` references (`table(%<\_ObjIdx n>%).evaluate(...)`)
//! contract tests: FIELD referenced-object import modeling, bounded evaluation
//! through the drawing-wide table engine, named unresolved sources, and the
//! DXF/DWG self-roundtrip of the referenced-object handle list.

use super::*;
use crate::field_eval::{
    evaluate_field_code_with_context, AcExprCell, AcExprContext, AcExprTableSource,
    FieldEvalOutcome, FieldEvalSource, FieldTableEngine,
};
use cad_db::DocumentMetadata;
use cad_domain::{EntityId, FieldChild, FieldObjectRef, FieldRow};

fn dxf_bytes(doc: &acadrust::CadDocument) -> Vec<u8> {
    acadrust::DxfWriter::new(doc)
        .write_to_vec()
        .expect("the synthetic field DXF writes")
}

fn import(bytes: Vec<u8>) -> ImportedDrawing {
    AcadrustImporter::default()
        .import(&request(bytes), &|| false)
        .expect("the synthetic field drawing imports")
}

fn has_code(diagnostics: &[Diagnostic], code: &str) -> bool {
    diagnostics.iter().any(|diagnostic| diagnostic.code == code)
}

fn table_handle(doc: &mut acadrust::CadDocument, text: &str, x: f64) -> acadrust::Handle {
    let mut table =
        acadrust::entities::Table::new(acadrust::types::Vector3::new(x, 0.0, 0.0), 1, 1);
    table.set_column_width(0, 4.0);
    table.set_row_height(0, 3.0);
    table.set_cell_text(0, 0, text);
    doc.add_entity(EntityType::Table(Box::new(table)))
        .expect("add a 1x1 TABLE")
}

fn add_text_host(
    doc: &mut acadrust::CadDocument,
    template: &str,
    children: Vec<acadrust::fields::NewField>,
) -> acadrust::Handle {
    let mut text = acadrust::entities::Text::new();
    text.height = 2.5;
    let host = doc.add_entity(EntityType::Text(text)).expect("add TEXT");
    doc.set_text_field(host, template, children)
        .expect("attach the field to the TEXT");
    host
}

const CROSS_CODE: &str = "\\AcExpr (table(%<\\_ObjIdx 0>%).evaluate(A1))";
const COMBINED_CODE: &str =
    "\\AcExpr (table(%<\\_ObjIdx 0>%).evaluate(A1)+table(%<\\_ObjIdx 1>%).evaluate(A1))";
const NESTED_CODE: &str = "\\AcExpr (0+%<\\AcExpr (table(%<\\_ObjIdx 0>%).evaluate(A1))>%)";

/// Two 1x1 TABLEs and two TEXT hosts:
/// * TABLE 1 is the target, A1 = `5`;
/// * TABLE 2 is a formula cell reading TABLE 1's A1 and doubling it (cached
///   display `10`);
/// * TEXT 1 combines both tables cross-table (`5 + 10`);
/// * TEXT 2 carries a nested AcExpr operand that reads TABLE 1 cross-table.
fn two_table_text_doc() -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();
    let a = table_handle(&mut doc, "5", 0.0);
    let b = table_handle(&mut doc, "", 20.0);
    let mut formula =
        acadrust::fields::NewField::new("\\AcExpr (table(%<\\_ObjIdx 0>%).evaluate(A1)*2)", "10");
    formula.objects = vec![a];
    doc.set_table_cell_field(b, 0, 0, "%<\\_FldIdx 0>%", vec![formula])
        .expect("attach the formula cell to TABLE 2");

    let mut combined = acadrust::fields::NewField::new(COMBINED_CODE, "15");
    combined.objects = vec![a, b];
    add_text_host(&mut doc, "%<\\_FldIdx 0>%", vec![combined]);

    let mut nested = acadrust::fields::NewField::new(NESTED_CODE, "5");
    nested.objects = vec![a];
    add_text_host(&mut doc, "%<\\_FldIdx 0>%", vec![nested]);
    doc
}

fn table_with_cell_text(database: &cad_db::DrawingDatabase, text: &str) -> Option<EntityId> {
    database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Table(table)
                if table.cell(0, 0).map(|cell| cell.text.as_str()) == Some(text) =>
            {
                Some(entity.id)
            }
            _ => None,
        })
}

fn table_with_cell_field_row(database: &cad_db::DrawingDatabase) -> Option<EntityId> {
    database.entities().find_map(|entity| {
        if matches!(entity.geometry, SemanticGeometry::Table(_))
            && !database.table_cell_field_rows(entity.id).is_empty()
        {
            Some(entity.id)
        } else {
            None
        }
    })
}

fn text_field_rows(database: &cad_db::DrawingDatabase) -> Vec<(EntityId, FieldRow)> {
    database
        .entities()
        .filter_map(|entity| {
            if matches!(entity.geometry, SemanticGeometry::Text { .. }) {
                database
                    .field_row(entity.id)
                    .map(|row| (entity.id, row.clone()))
            } else {
                None
            }
        })
        .collect()
}

fn object_refs(refs: &[(usize, EntityId)]) -> Vec<FieldObjectRef> {
    refs.iter()
        .map(|(index, entity)| FieldObjectRef {
            index: *index,
            entity: *entity,
        })
        .collect()
}

fn eval_with_engine(
    drawing: &cad_db::DrawingDatabase,
    code: &str,
    refs: &[FieldObjectRef],
    nested: &[FieldChild],
    host_table: Option<EntityId>,
) -> FieldEvalOutcome {
    let metadata = DocumentMetadata::default();
    let source = FieldEvalSource::default();
    let engine = FieldTableEngine::new(drawing, &metadata, 0.0, &source);
    let engine_ref = &engine;
    let resolver = host_table
        .map(|table| move |column: usize, row: usize| engine_ref.cell_value(table, column, row));
    let cell = resolver
        .as_ref()
        .map(|f| f as &dyn Fn(usize, usize) -> AcExprCell);
    let context = AcExprContext {
        children: &[],
        self_index: None,
        in_table: host_table.is_some(),
        cell,
        nested,
        object_refs: refs,
        tables: Some(engine_ref as &dyn AcExprTableSource),
    };
    evaluate_field_code_with_context(code, &metadata, 0.0, &source, &context)
}

fn evaluated(outcome: FieldEvalOutcome) -> String {
    match outcome {
        FieldEvalOutcome::Evaluated(value) => value,
        other => panic!("expected an evaluated formula, got {other:?}"),
    }
}

fn unresolved(outcome: FieldEvalOutcome) -> String {
    match outcome {
        FieldEvalOutcome::NotEvaluated(reason) => reason,
        other => panic!("expected NotEvaluated, got {other:?}"),
    }
}

#[test]
fn import_models_resolved_table_object_refs_on_fields_cells_and_nested_children() {
    let imported = import(dxf_bytes(&two_table_text_doc()));
    let database = &imported.database;
    let table_a = table_with_cell_text(database, "5").expect("TABLE 1 (A1 = 5) imports");
    let table_b = table_with_cell_field_row(database).expect("TABLE 2's formula cell models");
    assert_ne!(table_a, table_b);

    let rows = text_field_rows(database);
    assert_eq!(rows.len(), 2, "both TEXT hosts model field rows");

    // The combined cross-table formula names TABLE 1 at index 0 and TABLE 2
    // (its formula cell) at index 1.
    let combined = rows
        .iter()
        .find(|(_, row)| row.fields[0].code.contains("+table("))
        .expect("the combined formula host");
    assert_eq!(
        combined.1.fields[0].object_refs,
        object_refs(&[(0, table_a), (1, table_b)])
    );

    // The formula cell on TABLE 2 names TABLE 1 at index 0.
    let cell_rows = database.table_cell_field_rows(table_b);
    assert_eq!(cell_rows.len(), 1);
    assert_eq!(
        cell_rows[0].1.fields[0].object_refs,
        object_refs(&[(0, table_a)])
    );

    // The nested operand child names TABLE 1 at index 0; the outer formula
    // itself names no object.
    let nested = rows
        .iter()
        .find(|(_, row)| !row.fields[0].children.is_empty())
        .expect("the nested formula host");
    assert!(nested.1.fields[0].object_refs.is_empty());
    assert_eq!(nested.1.fields[0].children.len(), 1);
    assert_eq!(
        nested.1.fields[0].children[0].object_refs,
        object_refs(&[(0, table_a)])
    );

    // Evaluation through the drawing-wide engine: plain target cell, target
    // formula cell (recursive) and the nested operand all resolve.
    assert_eq!(
        evaluated(eval_with_engine(
            database,
            COMBINED_CODE,
            &combined.1.fields[0].object_refs,
            &[],
            None
        )),
        "15.000000"
    );
    assert_eq!(
        evaluated(eval_with_engine(
            database,
            "\\AcExpr (table(%<\\_ObjIdx 1>%).evaluate(A1))",
            &combined.1.fields[0].object_refs,
            &[],
            None
        )),
        "10.000000"
    );
    assert_eq!(
        evaluated(eval_with_engine(
            database,
            &cell_rows[0].1.fields[0].code,
            &cell_rows[0].1.fields[0].object_refs,
            &[],
            Some(table_b)
        )),
        "10.000000"
    );
    assert_eq!(
        evaluated(eval_with_engine(
            database,
            &nested.1.fields[0].code,
            &nested.1.fields[0].object_refs,
            &nested.1.fields[0].children,
            None
        )),
        "5.000000"
    );
    // The alternate upstream form `table(...).A1` and an aggregate over a
    // target-table range read the same cell.
    assert_eq!(
        evaluated(eval_with_engine(
            database,
            "\\AcExpr (table(%<\\_ObjIdx 0>%).A1)",
            &object_refs(&[(0, table_a)]),
            &[],
            None
        )),
        "5.000000"
    );
    assert_eq!(
        evaluated(eval_with_engine(
            database,
            "\\AcExpr (table(%<\\_ObjIdx 0>%).evaluate(sum(A1:A1)))",
            &object_refs(&[(0, table_a)]),
            &[],
            None
        )),
        "5.000000"
    );
}

#[test]
fn a_cross_table_cycle_through_two_tables_is_named_not_evaluated() {
    let mut doc = acadrust::CadDocument::new();
    let a = table_handle(&mut doc, "", 0.0);
    let b = table_handle(&mut doc, "", 20.0);
    let mut formula_a = acadrust::fields::NewField::new(CROSS_CODE, "0");
    formula_a.objects = vec![b];
    doc.set_table_cell_field(a, 0, 0, "%<\\_FldIdx 0>%", vec![formula_a])
        .expect("attach TABLE 1's formula cell");
    let mut formula_b = acadrust::fields::NewField::new(CROSS_CODE, "0");
    formula_b.objects = vec![a];
    doc.set_table_cell_field(b, 0, 0, "%<\\_FldIdx 0>%", vec![formula_b])
        .expect("attach TABLE 2's formula cell");
    let mut host = acadrust::fields::NewField::new(CROSS_CODE, "0");
    host.objects = vec![a];
    add_text_host(&mut doc, "%<\\_FldIdx 0>%", vec![host]);

    let imported = import(dxf_bytes(&doc));
    let database = &imported.database;
    let rows = text_field_rows(database);
    assert_eq!(rows.len(), 1);
    let reason = unresolved(eval_with_engine(
        database,
        CROSS_CODE,
        &rows[0].1.fields[0].object_refs,
        &[],
        None,
    ));
    assert!(
        reason.contains("circular cell reference"),
        "the A\u{2194}B cycle must be named: {reason}"
    );
}

#[test]
fn unresolvable_table_targets_are_import_diagnostics_and_not_evaluated() {
    let mut doc = acadrust::CadDocument::new();
    let line = doc
        .add_entity(EntityType::Line(acadrust::entities::Line::new()))
        .expect("add LINE");
    let mut not_table = acadrust::fields::NewField::new(CROSS_CODE, "0");
    not_table.objects = vec![line];
    add_text_host(&mut doc, "%<\\_FldIdx 0>%", vec![not_table]);
    let mut missing_entry =
        acadrust::fields::NewField::new("\\AcExpr (table(%<\\_ObjIdx 1>%).evaluate(A1))", "0");
    missing_entry.objects = vec![line];
    add_text_host(&mut doc, "%<\\_FldIdx 0>%", vec![missing_entry]);

    let imported = import(dxf_bytes(&doc));
    assert!(
        has_code(
            &imported.report.diagnostics,
            "import.field_object_ref_unsupported"
        ),
        "{:?}",
        imported.report.diagnostics
    );
    let database = &imported.database;
    let rows = text_field_rows(database);
    assert_eq!(rows.len(), 2);
    for (_, row) in &rows {
        assert!(row.fields[0].object_refs.is_empty(), "no guessed table");

        let reason = unresolved(eval_with_engine(
            database,
            &row.fields[0].code,
            &row.fields[0].object_refs,
            &[],
            None,
        ));
        assert!(
            reason.contains("no resolved object reference"),
            "the marker names no resolved table: {reason}"
        );
    }

    // The same doc's LINE entity is an existing entity: an explicitly
    // non-TABLE reference is named, never silently skipped.
    let line_entity = database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { .. } => None,
            _ => Some(entity.id),
        })
        .unwrap_or(EntityId(999));
    let reason = unresolved(eval_with_engine(
        database,
        CROSS_CODE,
        &object_refs(&[(0, line_entity)]),
        &[],
        None,
    ));
    assert!(
        reason.contains("not a TABLE") || reason.contains("does not exist"),
        "{reason}"
    );
}

#[test]
fn missing_non_table_out_of_range_and_raw_handle_are_named_unresolved() {
    let imported = import(dxf_bytes(&two_table_text_doc()));
    let database = &imported.database;
    let table_a = table_with_cell_text(database, "5").expect("TABLE 1 imports");
    let text_host = text_field_rows(database)
        .into_iter()
        .find(|(_, row)| row.fields[0].code.contains("+table("))
        .map(|(id, _)| id)
        .expect("a TEXT host exists");

    // Missing target entity.
    let reason = unresolved(eval_with_engine(
        database,
        CROSS_CODE,
        &object_refs(&[(0, EntityId(9999))]),
        &[],
        None,
    ));
    assert!(reason.contains("does not exist"), "{reason}");

    // Existing entity that is not a TABLE.
    let reason = unresolved(eval_with_engine(
        database,
        CROSS_CODE,
        &object_refs(&[(0, text_host)]),
        &[],
        None,
    ));
    assert!(reason.contains("is not a TABLE"), "{reason}");

    // An A1 cell outside the 1x1 target table's grid.
    let reason = unresolved(eval_with_engine(
        database,
        "\\AcExpr (table(%<\\_ObjIdx 0>%).evaluate(B2))",
        &object_refs(&[(0, table_a)]),
        &[],
        None,
    ));
    assert!(reason.contains("outside the referenced TABLE"), "{reason}");

    // A raw %<\_ObjId N>% handle is outside the modeled subset.
    let reason = unresolved(eval_with_engine(
        database,
        "\\AcExpr (table(%<\\_ObjId 1>%).evaluate(A1))",
        &[],
        &[],
        None,
    ));
    assert!(reason.contains("_ObjId"), "{reason}");

    // No table source in the context at all.
    let outcome = evaluate_field_code_with_context(
        CROSS_CODE,
        &DocumentMetadata::default(),
        0.0,
        &FieldEvalSource::default(),
        &AcExprContext::empty(),
    );
    let reason = unresolved(outcome);
    assert!(reason.contains("object-reference resolver"), "{reason}");
}

#[test]
fn cross_table_field_objects_and_referenced_handles_roundtrip_through_dxf_and_dwg() {
    let first = import(dxf_bytes(&two_table_text_doc()));
    for format in [
        crate::export::ExportFormat::DxfText,
        crate::export::ExportFormat::Dwg,
    ] {
        let (bytes, report) = crate::export::export(&crate::export::ExportRequest {
            database: &first.database,
            document_id: cad_domain::DocumentId(1),
            space: crate::export::ExportSpace::Model,
            format,
            acis_version: crate::export::AcisVersion::default(),
            dxf_target: match format {
                crate::export::ExportFormat::DxfText => crate::export::DxfTarget::default(),
                crate::export::ExportFormat::Dwg => crate::export::DxfTarget::R2018,
            },
            limits: crate::export::ExportLimits::default(),
            units: None,
        })
        .expect("the field drawing exports");
        assert!(
            !report
                .notes
                .iter()
                .any(|note| note.code.starts_with("export.field_")),
            "{format:?}: {:?}",
            report.notes
        );
        let written = match format {
            crate::export::ExportFormat::DxfText => {
                acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes.clone()))
                    .expect("the written DXF parses")
                    .read()
                    .expect("the written DXF reads")
            }
            crate::export::ExportFormat::Dwg => {
                acadrust::DwgReader::from_stream(std::io::Cursor::new(bytes.clone()))
                    .read()
                    .expect("acadrust reads back its own DWG output")
            }
        };
        assert!(
            written.objects.values().any(|object| match object {
                acadrust::objects::ObjectType::Field(field) => {
                    field.referenced_objects.len() >= 2
                }
                _ => false,
            }),
            "{format:?}: the combined formula FIELD keeps its referenced-object handles"
        );

        let again = import(bytes);
        let database = &again.database;
        let table_a = table_with_cell_text(database, "5").expect("TABLE 1 re-imports");
        let table_b =
            table_with_cell_field_row(database).expect("TABLE 2's formula cell re-models");
        let rows = text_field_rows(database);
        let combined = rows
            .iter()
            .find(|(_, row)| row.fields[0].code.contains("+table("))
            .expect("the combined formula host re-imports");
        assert_eq!(
            combined.1.fields[0].object_refs,
            object_refs(&[(0, table_a), (1, table_b)]),
            "{format:?}"
        );
        let nested = rows
            .iter()
            .find(|(_, row)| !row.fields[0].children.is_empty())
            .expect("the nested formula host re-imports");
        assert_eq!(
            nested.1.fields[0].children[0].object_refs,
            object_refs(&[(0, table_a)]),
            "{format:?}"
        );
        assert_eq!(
            evaluated(eval_with_engine(
                database,
                &combined.1.fields[0].code,
                &combined.1.fields[0].object_refs,
                &[],
                None
            )),
            "15.000000",
            "{format:?}: the re-imported references still evaluate"
        );
    }
}
