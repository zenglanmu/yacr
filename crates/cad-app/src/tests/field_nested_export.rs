//! End-to-end: a nested `AcExpr` field row exported to DXF with its real FIELD
//! child tree, re-imported and then updated by `UPDATEFIELD`.
//!
//! The connector export/import round trip of the nested FIELD tree is covered
//! in `cad-connector-acadrust`; this test covers the host step on the other
//! side: the re-imported row still resolves its nested operands, so the
//! formula evaluates instead of falling back to the flat slots or the cache.

use super::*;

use crate::import::{FormatImporter, ImportLimits, ImportRequest, Importer};
use cad_connector_acadrust::export::{
    export as export_document, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportRequest,
    ExportSpace,
};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    DatabaseId, DocumentId, EntityId, FieldChild, FieldHostKind, FieldRow, FieldSpan, LayerId,
    ObjectId, Point3, Revision, SemanticGeometry, SpaceId, StyleId, TextAlignH, TextAlignV,
};
use std::sync::Arc;

const NESTED_TEMPLATE: &str = "%<\\_FldIdx 0>%";
const NESTED_CODE: &str = "\\AcExpr (%<\\_FldIdx 0>%+%<\\_FldIdx 1>%)";
const CACHED_TEXT: &str = "old value";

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

fn nested_row() -> FieldRow {
    FieldRow::from_parts_at(
        EntityId(30),
        FieldHostKind::Entity,
        NESTED_TEMPLATE.to_string(),
        false,
        vec![FieldSpan {
            start: 0,
            end: 0,
            evaluator: "AcExpr".into(),
            code: NESTED_CODE.into(),
            format: String::new(),
            evaluation_option: 63,
            display: CACHED_TEXT.into(),
            children: vec![
                leaf("AcVar", "\\AcVar Title", "old-title"),
                leaf("AcVar", "\\AcVar Author", "old-author"),
            ],
            object_refs: Vec::new(),
        }],
    )
    .expect("the nested row is valid")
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

/// A TEXT host whose text is the row's cached display and its nested `AcExpr`
/// row (Title + Author operands).
fn source_database() -> cad_db::DrawingDatabase {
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
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(30),
                type_key: "AcDbText".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(30),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: text_geometry(CACHED_TEXT),
            draw_order: 0,
        })
        .unwrap();
    builder.set_field_rows(vec![nested_row()]);
    builder.finish().unwrap()
}

fn install(app: &mut Application, drawing: cad_db::DrawingDatabase) {
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .expect("document is open")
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

fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    app.workspace.documents[&DocumentId(1)].drawing.as_ref()
}

#[test]
fn exported_nested_field_row_reimports_and_updates_a_nested_acexpr_end_to_end() {
    let source = source_database();
    let (bytes, report) = export_document(&ExportRequest {
        database: &source,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        acis_version: AcisVersion::default(),
        dxf_target: DxfTarget::default(),
        limits: ExportLimits::default(),
        units: None,
    })
    .expect("the nested field drawing exports");
    assert!(
        !report
            .notes
            .iter()
            .any(|note| note.code.starts_with("export.field_")),
        "{:?}",
        report.notes
    );
    let note = report
        .notes
        .iter()
        .find(|note| note.code == "export.note.fields_written")
        .expect("the fields note");
    assert!(
        note.message.contains("nested child field(s)"),
        "{}",
        note.message
    );

    let round = FormatImporter::new()
        .import(
            &ImportRequest {
                document: DocumentId(1),
                database: DatabaseId(1),
                bytes: Arc::from(bytes.into_boxed_slice()),
                limits: ImportLimits::default(),
                generation: 0,
                xref: None,
            },
            &|| false,
        )
        .expect("the exported nested field drawing re-imports");
    assert_eq!(round.database.field_rows().len(), 1);
    let ((host, _host_kind), round_row) = round
        .database
        .field_rows()
        .into_iter()
        .next()
        .expect("the nested row survives the export/import round trip");
    assert_eq!(round_row.fields.len(), 1);
    assert_eq!(round_row.fields[0].evaluator, "AcExpr");
    assert_eq!(round_row.fields[0].code, NESTED_CODE);
    assert_eq!(round_row.fields[0].children.len(), 2);
    assert_eq!(round_row.fields[0].children[0].code, "\\AcVar Title");
    assert_eq!(round_row.fields[0].children[1].code, "\\AcVar Author");
    assert_eq!(round_row.fields[0].children[0].display, "old-title");
    assert_eq!(round_row.fields[0].children[1].display, "old-author");

    let (mut app, mut session) = application_with_document();
    install(&mut app, round.database);
    set_metadata(&mut app, "21", "3");
    select(&mut session, &[host.0]);

    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::UpdateField),
                CommandPayload::None,
            ),
        )
        .expect("UPDATEFIELD runs");
    assert!(outcome.changes.is_some(), "a real transaction");
    let text = match &drawing(&app)
        .entity(host)
        .expect("the TEXT host exists")
        .geometry
    {
        SemanticGeometry::Text { text, .. } => text.clone(),
        other => panic!("the host is not text: {other:?}"),
    };
    assert_eq!(text, "24.000000");
    let updated = drawing(&app)
        .field_row(host)
        .expect("the nested row is still modeled")
        .clone();
    assert_eq!(updated.fields[0].display, "24.000000");
    assert_eq!(updated.fields[0].children.len(), 2);
    assert_eq!(updated.fields[0].children[0].display, "21");
    assert_eq!(updated.fields[0].children[1].display, "3");
    assert!(updated.validate_against_text("24.000000"));
}
