//! The layout-viewport P2 tier (`.ymodel` minor 67): a viewport `off` flag or
//! a non-default drawing-header `$MAXACTVP` stamps 67 and reads back verbatim;
//! an ordinary document keeps its lower minor and omits both keys; a pre-67
//! archive that carries either is refused.

#![allow(unused_imports, unused_macros)]

mod common;

use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

use cad_db::{
    ChangeScope, DocumentSnapshot, DocumentStore, DrawingDatabase, DrawingDatabaseBuilder, Layer,
    Layout, MemorySink, MemorySource, PaperViewport, TableKind,
};
use cad_domain::{
    Completeness, DatabaseId, DocumentIdentity, LayerId, LayoutId, Point3, Transform3, UnitContext,
};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

use common::with_manifest;

fn viewport(off: bool) -> PaperViewport {
    PaperViewport {
        clip: vec![
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 100.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 100.0,
                y: 50.0,
                z: 0.0,
            },
            Point3 {
                x: 0.0,
                y: 50.0,
                z: 0.0,
            },
        ],
        model_to_paper: Transform3::identity(),
        completeness: Completeness::Complete,
        layer_overrides: std::collections::BTreeMap::new(),
        frame: None,
        source_handle: None,
        locked: false,
        hide_plot: false,
        off,
    }
}

fn snapshot(off: bool, maxactvp: Option<u16>) -> DocumentSnapshot {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Layout1".into(),
            viewports: vec![viewport(off)],
        })
        .unwrap();
    if let Some(value) = maxactvp {
        builder.set_max_act_viewports(value).unwrap();
    }
    let db = builder.finish().unwrap();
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

fn refused_as_lower_minor(bytes: &[u8]) -> cad_db::StoreError {
    let mut source = MemorySource::new(bytes.to_vec());
    ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a lower minor carrying a minor-67 field is refused")
}

#[test]
fn an_off_viewport_is_written_at_minor_sixty_seven_and_reads_back() {
    let bytes = write_bytes(&snapshot(true, None));
    assert_eq!(minor_of(&bytes), 67, "the viewport P2 tier");
    assert!(
        u64::from(cad_domain::ymodel::FORMAT_MINOR) >= 67,
        "the build ceiling includes the viewport P2 tier; newer feature tiers may sit above it"
    );
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_viewport_p2());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Layouts)
        .expect("layouts table");
    assert_eq!(rows[0]["viewports"][0]["off"], Value::Bool(true));
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    assert!(reopened.layout(LayoutId(1)).expect("layout").viewports[0].off);
}

#[test]
fn a_non_default_maxactvp_is_written_at_minor_sixty_seven_and_reads_back() {
    let bytes = write_bytes(&snapshot(false, Some(32)));
    assert_eq!(minor_of(&bytes), 67);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_viewport_p2());
    assert_eq!(loaded.snapshot.header.variables["maxactvp"], 32);
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    assert_eq!(reopened.max_act_viewports(), 32);
}

#[test]
fn an_ordinary_document_keeps_the_plain_minor_and_omits_both_keys() {
    let bytes = write_bytes(&snapshot(false, None));
    assert_eq!(minor_of(&bytes), 4, "an ordinary document is plain");
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_viewport_p2());
    let rows = loaded.snapshot.tables.get(TableKind::Layouts).unwrap();
    assert!(rows[0]["viewports"][0].get("off").is_none());
    assert!(loaded.snapshot.header.variables.get("maxactvp").is_none());
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    assert!(!reopened.layout(LayoutId(1)).unwrap().viewports[0].off);
    assert_eq!(reopened.max_act_viewports(), 64);
}

#[test]
fn a_minor_sixty_six_archive_still_opens_without_the_new_fields() {
    let bytes = with_minor(&write_bytes(&snapshot(false, None)), 66);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_viewport_p2());
}

#[test]
fn a_pre_sixty_seven_archive_with_off_or_maxactvp_is_refused() {
    let off_error = refused_as_lower_minor(&with_minor(&write_bytes(&snapshot(true, None)), 66));
    assert_eq!(
        off_error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{off_error}"
    );
    let max_error =
        refused_as_lower_minor(&with_minor(&write_bytes(&snapshot(false, Some(32))), 66));
    assert_eq!(
        max_error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{max_error}"
    );
}

#[test]
fn a_minor_above_the_ceiling_is_refused() {
    let bytes = with_minor(
        &write_bytes(&snapshot(false, None)),
        u64::from(cad_domain::ymodel::FORMAT_MINOR) + 1,
    );
    let error = refused_as_lower_minor(&bytes);
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}
