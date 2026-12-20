//! The table cell data-format/state tier (`.ymodel` minor 65).
//!
//! A table cell with a non-default format triple or a non-zero state byte is
//! stamped 65 and reads back with both fields; an ordinary table keeps the plain
//! minor and omits both keys, and a pre-65 archive still opens.

#![allow(unused_imports, unused_macros)]

mod common;

use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

use cad_db::{
    ChangeScope, DbEntity, DbObject, DocumentSnapshot, DocumentStore, DrawingDatabase,
    DrawingDatabaseBuilder, Layer, MemorySink, MemorySource,
};
use cad_domain::{
    DatabaseId, DocumentIdentity, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry,
    SpaceId, StyleId, TableBorder, TableCellAlignment, TableCellBorders, TableCellFormat,
    TableCellGeometry, TableCellState, TableColumnGeometry, TableFrame, TableGeometry, TableParts,
    TableRowGeometry, UnitContext,
};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

use common::with_manifest;

fn cell(format: TableCellFormat, state: TableCellState) -> TableCellGeometry {
    TableCellGeometry {
        text: "42".to_string(),
        text_height: 2.5,
        style_name: "Standard".into(),
        style: StyleId(0),
        font: None,
        alignment: TableCellAlignment::DEFAULT,
        rotation: 0.0,
        merge_width: 1,
        merge_height: 1,
        borders: TableCellBorders {
            top: TableBorder::VISIBLE,
            right: TableBorder::VISIBLE,
            bottom: TableBorder::VISIBLE,
            left: TableBorder::VISIBLE,
        },
        text_color: None,
        fill_color: None,
        format,
        state,
    }
}

fn table_entity(id: u128, format: TableCellFormat, state: TableCellState) -> DbEntity {
    let table = TableGeometry::new(TableParts {
        frame: TableFrame::default(),
        columns: vec![TableColumnGeometry {
            width: 4.0,
            name: "A".into(),
        }],
        rows: vec![TableRowGeometry {
            height: 3.0,
            cells: vec![cell(format, state)],
        }],
        style_name: "Standard".into(),
        name: String::new(),
        description: String::new(),
    })
    .expect("fixture table");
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
        geometry: SemanticGeometry::Table(Box::new(table)),
        draw_order: id as i64,
    }
}

fn database(format: TableCellFormat, state: TableCellState) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(table_entity(8, format, state))
        .unwrap();
    builder.finish().unwrap()
}

fn snapshot(format: TableCellFormat, state: TableCellState) -> DocumentSnapshot {
    let db = database(format, state);
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        db.revision(),
    )
    .unwrap()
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

fn non_default_format() -> TableCellFormat {
    TableCellFormat::new("Decimal Number", "Distance", "%lu2%pr2")
}

fn reopened_cell(snapshot: &DocumentSnapshot) -> TableCellGeometry {
    let reopened = DrawingDatabase::from_snapshot(snapshot).expect("reopen");
    match &reopened.entity(EntityId(8)).expect("table").geometry {
        SemanticGeometry::Table(table) => table.cell(0, 0).cloned().expect("cell"),
        other => panic!("expected a table, got {other:?}"),
    }
}

#[test]
fn a_formatted_or_locked_cell_is_written_at_minor_sixty_five_and_reads_back() {
    let state = TableCellState::CONTENT_LOCKED
        .union(TableCellState::FORMAT_LOCKED)
        .union(TableCellState::LINKED);
    let bytes = write_bytes(&snapshot(non_default_format(), state));
    assert_eq!(minor_of(&bytes), 65, "the cell format/state tier");
    assert_eq!(
        minor_of(&bytes),
        u64::from(cad_domain::ymodel::FORMAT_MINOR)
    );
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_table_cell_format_state());
    let cell = reopened_cell(&loaded.snapshot);
    assert_eq!(cell.format, non_default_format());
    assert_eq!(cell.state, state);
}

#[test]
fn a_state_only_cell_also_takes_minor_sixty_five() {
    let bytes = write_bytes(&snapshot(
        TableCellFormat::general(),
        TableCellState::FORMAT_LOCKED,
    ));
    assert_eq!(minor_of(&bytes), 65);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_table_cell_format_state());
    let cell = reopened_cell(&loaded.snapshot);
    assert_eq!(cell.format, TableCellFormat::general());
    assert_eq!(cell.state, TableCellState::FORMAT_LOCKED);
}

#[test]
fn a_default_table_keeps_the_plain_minor_and_omits_the_cell_keys() {
    let bytes = write_bytes(&snapshot(TableCellFormat::general(), TableCellState::NONE));
    assert_eq!(minor_of(&bytes), 4, "an ordinary table is plain");
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_table_cell_format_state());
    let cell = reopened_cell(&loaded.snapshot);
    assert_eq!(cell.format, TableCellFormat::general());
    assert_eq!(cell.state, TableCellState::NONE);
}

#[test]
fn a_minor_sixty_four_archive_still_opens_without_the_cell_fields() {
    let bytes = with_minor(
        &write_bytes(&snapshot(TableCellFormat::general(), TableCellState::NONE)),
        64,
    );
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_table_cell_format_state());
    assert_eq!(
        minor_of(&write_bytes(&snapshot(
            TableCellFormat::general(),
            TableCellState::NONE
        ))),
        4
    );
}

#[test]
fn a_minor_sixty_four_archive_with_cell_format_state_is_refused() {
    let bytes = with_minor(
        &write_bytes(&snapshot(
            non_default_format(),
            TableCellState::CONTENT_LOCKED,
        )),
        64,
    );
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a lower minor with the new cell fields is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}

#[test]
fn a_minor_above_the_ceiling_is_refused() {
    let bytes = with_minor(
        &write_bytes(&snapshot(TableCellFormat::general(), TableCellState::NONE)),
        u64::from(cad_domain::ymodel::FORMAT_MINOR) + 1,
    );
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a newer minor is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}
