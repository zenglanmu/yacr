//! The stored-only Layer Settings file-settings keys tier (`.ymodel` minor 76).
//!
//! A document with any of `layereval`, `layernotify`, `visretain` or
//! `xrefoverride` off its default is stamped 76 and reads back with every
//! value; an ordinary document keeps its lower minor and omits the keys; a
//! minor-75 archive without them still opens, and a minor-75 archive that
//! carries one is refused rather than silently losing it.

mod common;

use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

use cad_db::{
    ChangeScope, DocumentFileSettings, DocumentSnapshot, DocumentStore, DrawingDatabase,
    DrawingDatabaseBuilder, Layer, MemorySink, MemorySource,
};
use cad_domain::{DatabaseId, DocumentIdentity, LayerId, UnitContext};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

use common::with_manifest;

fn snapshot(settings: DocumentFileSettings) -> DocumentSnapshot {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.set_file_settings(settings).unwrap();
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

fn non_default_layer_settings() -> DocumentFileSettings {
    DocumentFileSettings {
        layereval: 2,
        layernotify: 63,
        visretain: false,
        xrefoverride: true,
        ..DocumentFileSettings::default()
    }
}

#[test]
fn layer_settings_round_trip_at_minor_seventy_six() {
    let bytes = write_bytes(&snapshot(non_default_layer_settings()));
    assert_eq!(minor_of(&bytes), 76);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_layer_settings());
    assert!(!loaded.snapshot.has_page_setup_binding());
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    assert_eq!(reopened.file_settings(), &non_default_layer_settings());
}

#[test]
fn a_single_non_default_layer_key_raises_the_tier() {
    let cases: [fn(&mut DocumentFileSettings); 4] = [
        |settings| settings.layereval = 1,
        |settings| settings.layernotify = 2,
        |settings| settings.visretain = false,
        |settings| settings.xrefoverride = true,
    ];
    for apply in cases {
        let mut settings = DocumentFileSettings::default();
        apply(&mut settings);
        let bytes = write_bytes(&snapshot(settings));
        assert_eq!(minor_of(&bytes), 76);
        assert!(read_bytes(&bytes).snapshot.has_layer_settings());
    }
}

#[test]
fn a_default_document_keeps_the_plain_minor_and_omits_the_layer_keys() {
    let bytes = write_bytes(&snapshot(DocumentFileSettings::default()));
    assert_eq!(minor_of(&bytes), 4);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_layer_settings());
    let variables = loaded
        .snapshot
        .header
        .variables
        .as_object()
        .expect("variables object");
    assert!(
        !variables.contains_key("file_settings"),
        "an all-default document writes no file_settings block"
    );
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    let settings = reopened.file_settings();
    assert_eq!(settings.layereval, 0);
    assert_eq!(settings.layernotify, 0);
    assert!(settings.visretain);
    assert!(!settings.xrefoverride);
}

#[test]
fn a_non_layer_file_setting_does_not_inherit_the_layer_minor() {
    // GRID is non-default but carries no Layer Settings key: the block is
    // written at the ordinary file-settings tier, not 76.
    let settings = DocumentFileSettings {
        grid: true,
        ..DocumentFileSettings::default()
    };
    let bytes = write_bytes(&snapshot(settings));
    assert_eq!(minor_of(&bytes), 4);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_layer_settings());
    assert!(loaded.snapshot.header.variables["file_settings"]["grid"]
        .as_bool()
        .expect("grid key"));
}

#[test]
fn a_minor_seventy_five_archive_without_layer_keys_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot(DocumentFileSettings::default())), 75);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_layer_settings());
}

#[test]
fn a_lower_minor_archive_with_a_layer_key_is_refused() {
    let cases: [fn(&mut DocumentFileSettings); 4] = [
        |settings| settings.layereval = 2,
        |settings| settings.layernotify = 2,
        |settings| settings.visretain = false,
        |settings| settings.xrefoverride = true,
    ];
    for apply in cases {
        let mut settings = DocumentFileSettings::default();
        apply(&mut settings);
        let bytes = with_minor(&write_bytes(&snapshot(settings)), 75);
        let mut source = MemorySource::new(bytes);
        let error = ZipDocumentStore::new()
            .read(&mut source)
            .expect_err("a minor-75 archive carrying a Layer Settings key is refused");
        assert_eq!(
            error.marker,
            cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
            "{error}"
        );
    }
}

#[test]
fn a_minor_seventy_six_archive_is_accepted_and_a_newer_minor_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(DocumentFileSettings::default())), 76);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_layer_settings());

    let newer = with_minor(
        &write_bytes(&snapshot(DocumentFileSettings::default())),
        u64::from(cad_domain::ymodel::FORMAT_MINOR) + 1,
    );
    let mut source = MemorySource::new(newer);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a newer minor is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}
