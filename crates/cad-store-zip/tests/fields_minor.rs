//! The dynamic text field tier (`.ymodel` minor 72).
//!
//! A database with a field host row is stamped 72 and reads back with the row
//! and cached host text intact; an ordinary document keeps the plain minor and
//! omits `tables/fields.json`; an old minor-71 archive without fields still
//! opens; a lower-minor archive that carries the new table is refused instead
//! of silently dropping the field definitions.

mod common;

use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

use cad_db::{
    ChangeScope, DbEntity, DbObject, DocumentSnapshot, DocumentStore, DrawingDatabase,
    DrawingDatabaseBuilder, Layer, MemorySink, MemorySource, TableKind,
};
use cad_domain::{
    DatabaseId, DocumentIdentity, EntityId, FieldHostKind, FieldObjectRef, FieldRow, FieldSpan,
    LayerId, ObjectId, Point3, Revision, SemanticGeometry, StyleId, TableCellAlignment,
    TableCellBorders, TableCellFormat, TableCellGeometry, TableCellState, TableColumnGeometry,
    TableFrame, TableGeometry, TableParts, TableRowGeometry, TextAlignH, TextAlignV, UnitContext,
    DEFAULT_TEXT_WIDTH_FACTOR,
};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

use common::with_manifest;

fn date_field_row(text: &str) -> FieldRow {
    FieldRow::from_parts(
        EntityId(1),
        "%<\\_FldIdx 0>%".into(),
        false,
        vec![FieldSpan {
            start: 0,
            end: 0,
            evaluator: "AcVar".into(),
            code: "\\AcVar Date \\f \"yyyy-MM-dd\"".into(),
            format: "yyyy-MM-dd".into(),
            evaluation_option: 32,
            display: text.into(),
            children: Vec::new(),
            object_refs: Vec::new(),
        }],
    )
    .expect("the field row is structurally valid")
}

fn nested_expr_row(text: &str) -> FieldRow {
    let leaf = |code: &str| cad_domain::FieldChild {
        evaluator: "AcVar".into(),
        code: code.into(),
        format: String::new(),
        evaluation_option: 63,
        display: String::new(),
        children: Vec::new(),
        object_refs: Vec::new(),
    };
    FieldRow::from_parts(
        EntityId(1),
        "%<\\_FldIdx 0>%".into(),
        false,
        vec![FieldSpan {
            start: 0,
            end: 0,
            evaluator: "AcExpr".into(),
            code: "\\AcExpr (%<\\_FldIdx 0>%+%<\\_FldIdx 1>%)".into(),
            format: String::new(),
            evaluation_option: 63,
            display: text.into(),
            children: vec![leaf("\\AcVar Title"), leaf("\\AcVar Author")],
            object_refs: Vec::new(),
        }],
    )
    .expect("the nested field row is structurally valid")
}

fn text_entity(text: &str) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(1),
            type_key: "AcDbText".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(0),
        space: cad_domain::SpaceId::Model,
        geometry: SemanticGeometry::Text {
            text: text.into(),
            position: Point3::default(),
            style: StyleId(0),
            height: 2.5,
            rotation: 0.0,
            font: None,
            h_align: TextAlignH::default(),
            v_align: TextAlignV::default(),
            wrap_width: None,
            width_factor: DEFAULT_TEXT_WIDTH_FACTOR,
            line_spacing: Default::default(),
            mirrored: false,
        },
        draw_order: 0,
    }
}

fn table_entity(text: &str) -> DbEntity {
    let geometry = TableGeometry::new(TableParts {
        frame: TableFrame::default(),
        columns: vec![TableColumnGeometry {
            width: 4.0,
            name: "A".into(),
        }],
        rows: vec![TableRowGeometry {
            height: 3.0,
            cells: vec![TableCellGeometry {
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
            }],
        }],
        style_name: "Standard".into(),
        name: String::new(),
        description: String::new(),
    })
    .expect("the 1x1 table is valid");
    DbEntity {
        object: DbObject {
            id: ObjectId(1),
            type_key: "AcDbTable".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(0),
        space: cad_domain::SpaceId::Model,
        geometry: SemanticGeometry::Table(Box::new(geometry)),
        draw_order: 0,
    }
}

fn table_snapshot(text: &str, row: FieldRow) -> DocumentSnapshot {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    builder.insert_entity(table_entity(text)).expect("table");
    builder.set_field_rows(vec![row]);
    let db = builder.finish().expect("database");
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        db.revision(),
    )
    .expect("snapshot")
}

fn cell_field_row(text: &str) -> FieldRow {
    FieldRow::from_parts_at(
        EntityId(1),
        FieldHostKind::TableCell { row: 0, column: 0 },
        "%<\\_FldIdx 0>%".into(),
        false,
        vec![FieldSpan {
            start: 0,
            end: 0,
            evaluator: "AcVar".into(),
            code: "\\AcVar Date \\f \"yyyy-MM-dd\"".into(),
            format: "yyyy-MM-dd".into(),
            evaluation_option: 32,
            display: text.into(),
            children: Vec::new(),
            object_refs: Vec::new(),
        }],
    )
    .expect("the cell field row is structurally valid")
}

fn snapshot(text: &str, row: Option<FieldRow>) -> DocumentSnapshot {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    builder.insert_entity(text_entity(text)).expect("text");
    if let Some(row) = row {
        builder.set_field_rows(vec![row]);
    }
    let db = builder.finish().expect("database");
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        db.revision(),
    )
    .expect("snapshot")
}

fn write_bytes(snapshot: &DocumentSnapshot) -> Vec<u8> {
    let mut sink = MemorySink::new();
    ZipDocumentStore::new()
        .write(snapshot, &ChangeScope::default(), &mut sink)
        .expect("write");
    sink.committed_bytes().expect("committed").to_vec()
}

fn read_bytes(bytes: &[u8]) -> cad_db::LoadedDocument {
    let mut source = MemorySource::new(bytes.to_vec());
    ZipDocumentStore::new().read(&mut source).expect("read")
}

fn read_error(bytes: &[u8]) -> cad_db::StoreError {
    let mut source = MemorySource::new(bytes.to_vec());
    ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("the archive must be refused")
}

fn minor_of(bytes: &[u8]) -> u64 {
    let mut archive = ZipArchive::new(Cursor::new(bytes.to_vec())).expect("zip");
    let mut file = archive.by_name(MANIFEST_ENTRY).expect("manifest");
    let mut body = Vec::new();
    file.read_to_end(&mut body).expect("manifest body");
    let manifest: Value = serde_json::from_slice(&body).expect("manifest json");
    manifest["format"]["minor"].as_u64().expect("minor")
}

fn with_minor(bytes: &[u8], minor: u64) -> Vec<u8> {
    with_manifest(bytes, |manifest| {
        manifest["format"]["read"] = Value::from(2);
        manifest["format"]["minor"] = Value::from(minor);
    })
}

#[test]
fn field_rows_are_written_at_minor_seventy_two_and_read_back() {
    let bytes = write_bytes(&snapshot("2026-12-21", Some(date_field_row("2026-12-21"))));
    assert_eq!(minor_of(&bytes), 72);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_fields());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Fields)
        .expect("the field table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["entity"], Value::from(1));
    assert_eq!(rows[0]["fields"][0]["display"], "2026-12-21");
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    let row = reopened.field_row(EntityId(1)).expect("the field row");
    assert_eq!(row.fields[0].evaluator, "AcVar");
    assert_eq!(row.fields[0].code, "\\AcVar Date \\f \"yyyy-MM-dd\"");
    assert_eq!(row.fields[0].evaluation_option, 32);
    let Some(DbEntity {
        geometry: SemanticGeometry::Text { text, .. },
        ..
    }) = reopened.entity(EntityId(1))
    else {
        panic!("the host text must survive");
    };
    assert_eq!(text, "2026-12-21");
}

#[test]
fn an_ordinary_document_keeps_the_lower_minor_and_omits_the_table() {
    let bytes = write_bytes(&snapshot("ordinary text", None));
    assert_eq!(minor_of(&bytes), 4);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_fields());
    assert!(loaded.snapshot.tables.get(TableKind::Fields).is_none());
}

#[test]
fn an_old_minor_seventy_one_archive_still_opens() {
    let bytes = write_bytes(&snapshot("ordinary text", None));
    let old = with_minor(&bytes, 71);
    let loaded = read_bytes(&old);
    assert!(!loaded.snapshot.has_fields());
}

#[test]
fn a_minor_seventy_one_archive_carrying_the_field_table_is_refused() {
    let bytes = write_bytes(&snapshot("2026-12-21", Some(date_field_row("2026-12-21"))));
    let lowered = with_minor(&bytes, 71);
    let error = read_error(&lowered);
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{}",
        error.detail
    );
    assert!(
        error.detail.contains("tables/fields.json"),
        "{}",
        error.detail
    );
}

#[test]
fn a_text_edit_that_no_longer_matches_the_template_drops_the_field_row() {
    let row = FieldRow::from_parts(
        EntityId(1),
        "Date: %<\\_FldIdx 0>%".into(),
        false,
        vec![FieldSpan {
            start: 0,
            end: 0,
            evaluator: "AcVar".into(),
            code: "\\AcVar Date \\f \"yyyy-MM-dd\"".into(),
            format: "yyyy-MM-dd".into(),
            evaluation_option: 32,
            display: "2026-12-21".into(),
            children: Vec::new(),
            object_refs: Vec::new(),
        }],
    )
    .expect("row");
    let bytes = write_bytes(&snapshot("no date here", Some(row)));
    assert_eq!(
        minor_of(&bytes),
        4,
        "a stale row must not earn the field tier"
    );
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.tables.get(TableKind::Fields).is_none());
}

#[test]
fn a_row_whose_cache_disagrees_with_the_host_text_is_refused_on_load() {
    let bytes = write_bytes(&snapshot("2026-12-21", Some(date_field_row("2026-12-21"))));
    let mut loaded = read_bytes(&bytes);
    let rows = loaded
        .snapshot
        .tables
        .rows
        .get_mut(&TableKind::Fields)
        .expect("field table");
    rows[0]["fields"][0]["display"] = Value::from("2026-12-22");
    let error = DrawingDatabase::from_snapshot(&loaded.snapshot).expect_err("mismatch refused");
    assert_eq!(error.marker, cad_domain::ymodel::markers::INVALID_DOCUMENT);
    assert!(
        error.detail.contains("do not reconstruct its text"),
        "{}",
        error.detail
    );
}

#[test]
fn a_row_with_an_unknown_key_is_refused_on_load() {
    let bytes = write_bytes(&snapshot("2026-12-21", Some(date_field_row("2026-12-21"))));
    let mut loaded = read_bytes(&bytes);
    let rows = loaded
        .snapshot
        .tables
        .rows
        .get_mut(&TableKind::Fields)
        .expect("field table");
    rows[0]["made_up"] = Value::from(true);
    let error = DrawingDatabase::from_snapshot(&loaded.snapshot).expect_err("unknown key refused");
    assert_eq!(error.marker, cad_domain::ymodel::markers::INVALID_DOCUMENT);
    assert!(error.detail.contains("unknown key"), "{}", error.detail);
}

#[test]
fn table_cell_field_rows_are_written_at_minor_120_and_read_back() {
    let bytes = write_bytes(&table_snapshot("2026-12-21", cell_field_row("2026-12-21")));
    assert_eq!(minor_of(&bytes), 120);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_fields());
    assert!(loaded.snapshot.has_field_host_rows());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Fields)
        .expect("the field table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["entity"], Value::from(1));
    assert_eq!(rows[0]["host"]["kind"], Value::from("table_cell"));
    assert_eq!(rows[0]["host"]["row"], Value::from(0));
    assert_eq!(rows[0]["host"]["column"], Value::from(0));
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    let row = reopened
        .field_row_at(EntityId(1), FieldHostKind::TableCell { row: 0, column: 0 })
        .expect("the cell field row survives");
    assert_eq!(row.fields[0].code, "\\AcVar Date \\f \"yyyy-MM-dd\"");
    assert_eq!(row.fields[0].display, "2026-12-21");
    assert!(row.validate_against_text("2026-12-21"));
}

#[test]
fn a_minor_119_archive_carrying_a_cell_host_row_is_refused() {
    let bytes = write_bytes(&table_snapshot("2026-12-21", cell_field_row("2026-12-21")));
    let lowered = with_minor(&bytes, 119);
    let error = read_error(&lowered);
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{}",
        error.detail
    );
    assert!(
        error.detail.contains("tables/fields.json"),
        "{}",
        error.detail
    );
    assert!(error.detail.contains("TABLE cell"), "{}", error.detail);
}

#[test]
fn a_cell_host_row_whose_cache_disagrees_with_the_cell_text_is_refused_on_load() {
    let bytes = write_bytes(&table_snapshot("2026-12-21", cell_field_row("2026-12-21")));
    let mut loaded = read_bytes(&bytes);
    let rows = loaded
        .snapshot
        .tables
        .rows
        .get_mut(&TableKind::Fields)
        .expect("field table");
    rows[0]["fields"][0]["display"] = Value::from("2026-12-22");
    let error = DrawingDatabase::from_snapshot(&loaded.snapshot).expect_err("mismatch refused");
    assert_eq!(error.marker, cad_domain::ymodel::markers::INVALID_DOCUMENT);
    assert!(
        error.detail.contains("do not reconstruct its text"),
        "{}",
        error.detail
    );
}

#[test]
fn nested_child_fields_are_written_at_minor_125_and_read_back() {
    let bytes = write_bytes(&snapshot("5", Some(nested_expr_row("5"))));
    assert_eq!(minor_of(&bytes), 125);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_fields());
    assert!(loaded.snapshot.has_field_nested_children());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Fields)
        .expect("the field table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["fields"][0]["children"][0]["code"], "\\AcVar Title");
    assert_eq!(
        rows[0]["fields"][0]["children"][1]["code"],
        "\\AcVar Author"
    );
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    let row = reopened.field_row(EntityId(1)).expect("the field row");
    assert_eq!(row.fields[0].evaluator, "AcExpr");
    assert_eq!(row.fields[0].children.len(), 2);
    assert_eq!(row.fields[0].children[0].evaluator, "AcVar");
    assert_eq!(row.fields[0].children[1].code, "\\AcVar Author");
    assert!(row.validate_against_text("5"));
}

#[test]
fn a_flat_row_without_nested_children_keeps_the_lower_minor() {
    let bytes = write_bytes(&snapshot("2026-12-21", Some(date_field_row("2026-12-21"))));
    assert_eq!(minor_of(&bytes), 72);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_fields());
    assert!(
        !loaded.snapshot.has_field_nested_children(),
        "a flat row must not pay the minor-125 tier"
    );
}

#[test]
fn a_lower_minor_archive_carrying_nested_child_fields_is_refused() {
    let bytes = write_bytes(&snapshot("5", Some(nested_expr_row("5"))));
    for minor in [124_u64, 120, 72] {
        let lowered = with_minor(&bytes, minor);
        let error = read_error(&lowered);
        assert_eq!(
            error.marker,
            cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
            "minor {minor}: {}",
            error.detail
        );
        assert!(
            error.detail.contains("tables/fields.json")
                && error.detail.contains("nested child fields"),
            "minor {minor}: {}",
            error.detail
        );
    }
}

/// A `tables/fields.json` TEXT row whose `AcExpr` formula carries a resolved
/// cross-table object reference to the TABLE entity 1.
fn cross_table_snapshot() -> DocumentSnapshot {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    builder.insert_entity(table_entity("5")).expect("table");
    let mut text = text_entity("5");
    text.id = EntityId(2);
    text.object.id = ObjectId(2);
    builder.insert_entity(text).expect("text");
    let row = FieldRow::from_parts(
        EntityId(2),
        "%<\\_FldIdx 0>%".into(),
        false,
        vec![FieldSpan {
            start: 0,
            end: 0,
            evaluator: "AcExpr".into(),
            code: "\\AcExpr (table(%<\\_ObjIdx 0>%).evaluate(A1))".into(),
            format: String::new(),
            evaluation_option: 63,
            display: "5".into(),
            children: Vec::new(),
            object_refs: vec![FieldObjectRef {
                index: 0,
                entity: EntityId(1),
            }],
        }],
    )
    .expect("the cross-table field row is valid");
    builder.set_field_rows(vec![row]);
    let db = builder.finish().expect("database");
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        db.revision(),
    )
    .expect("snapshot")
}

/// A row whose only object references sit on its nested child field.
fn nested_cross_refs_row(text: &str) -> FieldRow {
    let child = cad_domain::FieldChild {
        evaluator: "AcExpr".into(),
        code: "\\AcExpr (table(%<\\_ObjIdx 0>%).evaluate(A1))".into(),
        format: String::new(),
        evaluation_option: 63,
        display: text.into(),
        children: Vec::new(),
        object_refs: vec![FieldObjectRef {
            index: 0,
            entity: EntityId(1),
        }],
    };
    FieldRow::from_parts(
        EntityId(1),
        "%<\\_FldIdx 0>%".into(),
        false,
        vec![FieldSpan {
            start: 0,
            end: 0,
            evaluator: "AcExpr".into(),
            code: "\\AcExpr (0+%<\\_FldIdx 0>%)".into(),
            format: String::new(),
            evaluation_option: 63,
            display: text.into(),
            children: vec![child],
            object_refs: Vec::new(),
        }],
    )
    .expect("the nested cross-table field row is valid")
}

#[test]
fn field_object_refs_are_written_at_minor_130_and_read_back() {
    let bytes = write_bytes(&cross_table_snapshot());
    assert_eq!(minor_of(&bytes), 130);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_fields());
    assert!(loaded.snapshot.has_field_object_refs());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Fields)
        .expect("the field table");
    assert_eq!(
        rows[0]["fields"][0]["object_refs"][0]["index"],
        Value::from(0)
    );
    assert_eq!(
        rows[0]["fields"][0]["object_refs"][0]["entity"],
        Value::from(1)
    );
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    let row = reopened.field_row(EntityId(2)).expect("the field row");
    assert_eq!(
        row.fields[0].object_refs,
        vec![FieldObjectRef {
            index: 0,
            entity: EntityId(1),
        }]
    );
    assert_eq!(
        row.fields[0].code,
        "\\AcExpr (table(%<\\_ObjIdx 0>%).evaluate(A1))"
    );
    assert!(row.validate_against_text("5"));
}

#[test]
fn nested_child_object_refs_are_written_at_minor_130_and_read_back() {
    let bytes = write_bytes(&snapshot("5", Some(nested_cross_refs_row("5"))));
    assert_eq!(minor_of(&bytes), 130);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_fields());
    assert!(loaded.snapshot.has_field_nested_children());
    assert!(loaded.snapshot.has_field_object_refs());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Fields)
        .expect("the field table");
    assert_eq!(
        rows[0]["fields"][0]["children"][0]["object_refs"][0]["entity"],
        Value::from(1)
    );
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    let row = reopened.field_row(EntityId(1)).expect("the field row");
    assert_eq!(
        row.fields[0].children[0].object_refs,
        vec![FieldObjectRef {
            index: 0,
            entity: EntityId(1),
        }]
    );
}

#[test]
fn a_lower_minor_archive_carrying_object_refs_is_refused() {
    let bytes = write_bytes(&cross_table_snapshot());
    for minor in [128_u64, 125, 120, 72] {
        let lowered = with_minor(&bytes, minor);
        let error = read_error(&lowered);
        assert_eq!(
            error.marker,
            cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
            "minor {minor}: {}",
            error.detail
        );
        assert!(
            error.detail.contains("tables/fields.json") && error.detail.contains("object_refs"),
            "minor {minor}: {}",
            error.detail
        );
    }
}
