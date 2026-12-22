//! The external-reference path-type tier (`.ymodel` minor 75).
//!
//! An xref row that stores an explicit `path_type` stamps minor 75 and reads
//! back verbatim; a legacy/imported row without one keeps the plain minor and
//! omits the key; a minor-74 archive carrying the key is refused while a
//! minor-74 archive without it still opens.

mod common;

use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

use cad_db::{
    ChangeScope, DocumentSnapshot, DocumentStore, DrawingDatabase, DrawingDatabaseBuilder,
    ExternalReference, ExternalReferenceStatus, Layer, MemorySink, MemorySource, XrefPathType,
};
use cad_domain::{DatabaseId, DocumentIdentity, LayerId, UnitContext};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

use common::with_manifest;

fn database(path_type: Option<XrefPathType>) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_external_reference(ExternalReference {
            name: "SITE".into(),
            raw_path: "refs/site.dxf".into(),
            resolved_path: Some("/drawings/refs/site.dxf".into()),
            block: None,
            overlay: false,
            depth: 0,
            status: ExternalReferenceStatus::Loaded,
            reason: None,
            path_type,
        })
        .unwrap();
    builder.finish().unwrap()
}

fn snapshot(path_type: Option<XrefPathType>) -> DocumentSnapshot {
    let db = database(path_type);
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
        .expect_err("a lower minor carrying the minor-75 path type is refused")
}

#[test]
fn an_xref_with_a_path_type_round_trips_at_minor_seventy_five() {
    for path_type in XrefPathType::ALL {
        let bytes = write_bytes(&snapshot(Some(path_type)));
        assert_eq!(minor_of(&bytes), 75, "the path-type tier for {path_type:?}");
        let loaded = read_bytes(&bytes);
        assert!(loaded.snapshot.has_xref_path_type());
        let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
        assert_eq!(
            reopened
                .external_reference("SITE")
                .expect("row kept")
                .path_type,
            Some(path_type),
            "{path_type:?} round-trips with the key omitted at no default"
        );
    }
}

#[test]
fn an_xref_without_a_path_type_keeps_the_plain_minor_and_omits_the_key() {
    let bytes = write_bytes(&snapshot(None));
    assert_eq!(minor_of(&bytes), 4, "no path type keeps the plain tier");
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_xref_path_type());
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    let row = reopened.external_reference("SITE").expect("row kept");
    assert_eq!(row.path_type, None, "a legacy/imported row reads as Full");
    assert_eq!(row.effective_path_type(), XrefPathType::Full);
}

#[test]
fn a_legacy_minor_seventy_four_archive_without_a_path_type_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot(None)), 74);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_xref_path_type());
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    assert_eq!(
        reopened
            .external_reference("SITE")
            .expect("row kept")
            .path_type,
        None
    );
}

#[test]
fn a_minor_seventy_four_archive_with_a_path_type_is_refused() {
    for path_type in XrefPathType::ALL {
        let bytes = with_minor(&write_bytes(&snapshot(Some(path_type))), 74);
        let error = refused_as_lower_minor(&bytes);
        assert_eq!(
            error.marker,
            cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
            "{error}"
        );
    }
}
