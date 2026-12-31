//! The TableStyle direction / row format tier (`.ymodel` minor 69).
//!
//! A table whose style names a non-default direction (`up`) or a row-level
//! `format` is stamped 69 and reads back with both; an ordinary table keeps the
//! plain minor and omits the keys, a minor-68 archive still opens, and a
//! minor-68 archive that carries the new keys is refused rather than silently
//! losing them.

mod common;

use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

use cad_db::{
    ChangeScope, DbEntity, DbObject, DocumentSnapshot, DocumentStore, DrawingDatabase,
    DrawingDatabaseBuilder, Layer, MemorySink, MemorySource,
};
use cad_domain::{
    DatabaseId, DocumentIdentity, EntityId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId,
    StyleId, TableCellAlignment, TableCellBorders, TableCellFormat, TableCellGeometry,
    TableCellState, TableColumnGeometry, TableDirection, TableFrame, TableGeometry, TableParts,
    TableRowGeometry, TableRowKind, TableStyleValues, UnitContext,
};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

use common::with_manifest;

fn cell(text: &str) -> TableCellGeometry {
    TableCellGeometry {
        text: text.to_string(),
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
        format: TableCellFormat::general(),
        state: TableCellState::NONE,
    }
}

fn table(up: bool, row_format: bool) -> TableGeometry {
    let parts = TableParts {
        frame: TableFrame::default(),
        columns: vec![TableColumnGeometry {
            width: 4.0,
            name: "A".into(),
        }],
        rows: vec![TableRowGeometry {
            height: 3.0,
            cells: vec![cell("42")],
        }],
        style_name: "Standard".into(),
        name: String::new(),
        description: String::new(),
    };
    let base = TableGeometry::new(parts).expect("fixture table");
    if !up && !row_format {
        return base;
    }
    let mut style = TableStyleValues::standard();
    if up {
        style.direction = TableDirection::Up;
    }
    if row_format {
        style.data_row_format = TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr2");
        let mut title = style.data_row();
        title.format = TableCellFormat::new("Text", "Unitless", "");
        style.set_row_style(TableRowKind::Title, title);
    }
    base.with_style_resolved(style, |_| (StyleId(0), None))
        .expect("valid style")
}

/// A table whose style carries a row text angle and/or a border line-type name
/// (the minor-115 fields), independent of the direction/format flags above.
fn table_with_fidelity(rotation: bool, linetype: bool) -> TableGeometry {
    let parts = TableParts {
        frame: TableFrame::default(),
        columns: vec![TableColumnGeometry {
            width: 4.0,
            name: "A".into(),
        }],
        rows: vec![TableRowGeometry {
            height: 3.0,
            cells: vec![cell("42")],
        }],
        style_name: "Standard".into(),
        name: String::new(),
        description: String::new(),
    };
    let base = TableGeometry::new(parts).expect("fixture table");
    let mut style = TableStyleValues::standard();
    if rotation {
        style.data_row_rotation = 0.25;
        let mut title = style.data_row();
        title.rotation = 0.5;
        style.set_row_style(TableRowKind::Title, title);
    }
    if linetype {
        style.borders.top.linetype = Some("DASHED".into());
    }
    base.with_style_resolved(style, |_| (StyleId(0), None))
        .expect("valid style")
}

fn snapshot_with(table: TableGeometry) -> DocumentSnapshot {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "AcDbTable".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Table(Box::new(table)),
            draw_order: 0,
        })
        .unwrap();
    let db: DrawingDatabase = builder.finish().unwrap();
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        db.revision(),
    )
    .unwrap()
}

fn snapshot(up: bool, row_format: bool) -> DocumentSnapshot {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "AcDbTable".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Table(Box::new(table(up, row_format))),
            draw_order: 0,
        })
        .unwrap();
    let db: DrawingDatabase = builder.finish().unwrap();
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

#[test]
fn a_table_style_with_direction_or_row_format_is_written_at_minor_sixty_nine() {
    let bytes = write_bytes(&snapshot(true, true));
    assert_eq!(minor_of(&bytes), 69);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_table_style_fields());
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    let SemanticGeometry::Table(table) = &reopened.entity(EntityId(1)).expect("table").geometry
    else {
        panic!("entity 1 is a table");
    };
    assert_eq!(table.style().direction, TableDirection::Up);
    assert_eq!(
        table.style().data_row_format,
        TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr2")
    );
    assert_eq!(
        table.style().row_style(TableRowKind::Title).format,
        TableCellFormat::new("Text", "Unitless", "")
    );
}

#[test]
fn an_ordinary_table_keeps_the_plain_minor_and_omits_the_style_keys() {
    let bytes = write_bytes(&snapshot(false, false));
    assert_eq!(
        minor_of(&bytes),
        4,
        "an ordinary table stays at the plain minor"
    );
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_table_style_fields());
}

#[test]
fn a_minor_sixty_eight_archive_opens_when_it_carries_no_new_table_style_field() {
    let bytes = with_minor(&write_bytes(&snapshot(false, false)), 68);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_table_style_fields());
}

#[test]
fn a_minor_sixty_eight_archive_with_a_new_table_style_field_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(true, true)), 68);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a lower-minor archive carrying the new style keys is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}

#[test]
fn a_minor_above_the_ceiling_is_refused() {
    let bytes = with_minor(
        &write_bytes(&snapshot(false, false)),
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

#[test]
fn a_table_with_row_text_angle_or_border_linetype_is_written_at_minor_115() {
    for (rotation, linetype) in [(true, false), (false, true), (true, true)] {
        let bytes = write_bytes(&snapshot_with(table_with_fidelity(rotation, linetype)));
        assert_eq!(minor_of(&bytes), 115, "the table fidelity tier");
        let loaded = read_bytes(&bytes);
        assert_eq!(
            loaded.snapshot.has_table_row_rotation(),
            rotation,
            "row rotation presence"
        );
        assert_eq!(
            loaded.snapshot.has_table_border_linetype(),
            linetype,
            "border linetype presence"
        );
        let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
        let SemanticGeometry::Table(table) = &reopened.entity(EntityId(1)).expect("table").geometry
        else {
            panic!("entity 1 is a table");
        };
        if rotation {
            assert_eq!(table.style().data_row_rotation, 0.25);
            assert_eq!(table.style().row_style(TableRowKind::Title).rotation, 0.5);
        } else {
            assert_eq!(table.style().data_row_rotation, 0.0);
            assert_eq!(table.style().row_style(TableRowKind::Title).rotation, 0.0);
        }
        assert_eq!(
            table.style().borders.top.linetype.as_deref(),
            linetype.then_some("DASHED")
        );
    }
}

#[test]
fn an_ordinary_table_omits_the_minor_115_keys() {
    let bytes = write_bytes(&snapshot_with(table_with_fidelity(false, false)));
    assert_eq!(
        minor_of(&bytes),
        4,
        "no fidelity field keeps the plain minor"
    );
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_table_row_rotation());
    assert!(!loaded.snapshot.has_table_border_linetype());
}

#[test]
fn a_minor_114_archive_with_a_table_fidelity_field_is_refused() {
    for (rotation, linetype) in [(true, false), (false, true)] {
        let bytes = with_minor(
            &write_bytes(&snapshot_with(table_with_fidelity(rotation, linetype))),
            114,
        );
        let mut source = MemorySource::new(bytes);
        let error = ZipDocumentStore::new()
            .read(&mut source)
            .expect_err("a lower-minor archive carrying the fidelity keys is refused");
        assert_eq!(
            error.marker,
            cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
            "{error}"
        );
    }
}
