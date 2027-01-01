//! The persisted georeference table tier (`.ymodel` minor 117): a snapshot
//! with a georeference is stamped 117, an ordinary document stays at 4, the
//! object row round-trips unchanged, a minor-115/minor-116 archive carrying the
//! table is refused instead of silently dropping the georeference, and a
//! minor-116 archive without it still opens.

mod common;

use std::io::{Cursor, Read};

use serde_json::{json, Value};
use zip::ZipArchive;

use cad_db::{ChangeScope, DocumentSnapshot, DocumentStore, MemorySink, MemorySource, TableKind};
use cad_domain::ymodel::{DocumentHeader, IdCounters};
use cad_domain::{
    DatabaseId, DocumentIdentity, GeoReference, GeoReferenceAxis, GeoReferenceKind, Revision, Unit,
    UnitContext,
};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

use common::with_manifest;

fn header() -> DocumentHeader {
    DocumentHeader {
        database: DatabaseId(9),
        units: UnitContext {
            source: Unit::Millimeter,
            display: Unit::Millimeter,
            display_per_source: Some(1.0),
            decimal_places: 2,
        },
        identity: DocumentIdentity::Temporary(4),
        resource_keys: Vec::new(),
        embed_resources: false,
        application_domain: None,
        variables: json!({}),
        next: IdCounters {
            entity: 1,
            block: 1,
            layer: 1,
            layout: 1,
            style: 1,
            dim_style: 1,
            mleader_style: 1,
            linetype: 1,
            scale: 1,
        },
    }
}

fn empty_snapshot() -> DocumentSnapshot {
    DocumentSnapshot {
        header: header(),
        revision: Revision(1),
        models: Vec::new(),
        shards: Vec::new(),
        tables: Default::default(),
        textures: Default::default(),
        resources: Default::default(),
        resource_names: Default::default(),
        resource_sources: Default::default(),
    }
}

fn snapshot(rows: Vec<Value>) -> DocumentSnapshot {
    let mut document = empty_snapshot();
    document.tables.set(TableKind::Georeference, rows);
    document
}

fn write_bytes(snapshot: &DocumentSnapshot) -> Vec<u8> {
    let mut sink = MemorySink::new();
    ZipDocumentStore::new()
        .write(snapshot, &ChangeScope::default(), &mut sink)
        .expect("write archive");
    sink.committed_bytes().expect("bytes").to_vec()
}

fn manifest(bytes: &[u8]) -> Value {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).expect("zip");
    let mut entry = archive.by_name(MANIFEST_ENTRY).expect("manifest");
    let mut text = String::new();
    entry.read_to_string(&mut text).expect("manifest text");
    serde_json::from_str(&text).expect("manifest json")
}

fn with_minor(bytes: &[u8], minor: u64) -> Vec<u8> {
    with_manifest(bytes, |manifest| {
        manifest["format"]["read"] = Value::from(2);
        manifest["format"]["minor"] = Value::from(minor);
    })
}

fn sample_georeference() -> GeoReference {
    GeoReference {
        is_georeferenced: true,
        kind: Some(GeoReferenceKind::Projected),
        crs_name: Some("S-JTSK / Krovak East North".into()),
        epsg: Some(5514),
        unit: Some("m".into()),
        axes: Some([GeoReferenceAxis::East, GeoReferenceAxis::North]),
        wkt: None,
        definition: "<Dictionary/>".into(),
        design_point: [-742_925.25, -1_043_020.5, 0.0],
        reference_point: [-742_900.0, -1_043_000.0, 0.0],
        north_direction: [0.0, 1.0],
        up_direction: [0.0, 0.0, 1.0],
        horizontal_unit_scale: 1.0,
        vertical_unit_scale: 1.0,
        horizontal_units: 6,
        vertical_units: 6,
        scale_estimation_method: 1,
        user_scale_factor: 1.0,
        sea_level_correction: false,
        sea_level_elevation: 0.0,
        coordinate_projection_radius: 0.0,
    }
}

fn georeference_rows() -> Vec<Value> {
    vec![sample_georeference().to_json()]
}

#[test]
fn a_document_with_georeference_is_minor_one_hundred_seventeen() {
    assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 131);
    let rows = georeference_rows();
    let bytes = write_bytes(&snapshot(rows.clone()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 117);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_georeference());
    let stored = loaded
        .snapshot
        .tables
        .get(TableKind::Georeference)
        .expect("georeference row");
    assert_eq!(stored, rows.as_slice());
    assert_eq!(stored[0]["epsg"], json!(5514));
    assert_eq!(stored[0]["kind"], json!("projected"));
}

#[test]
fn an_ordinary_document_keeps_the_lower_tier() {
    let bytes = write_bytes(&empty_snapshot());
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_georeference());
    assert!(loaded
        .snapshot
        .tables
        .get(TableKind::Georeference)
        .is_none());
}

#[test]
fn an_empty_georeference_table_does_not_raise_the_tier() {
    let bytes = write_bytes(&snapshot(Vec::new()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_georeference());
}

#[test]
fn a_minor_one_hundred_sixteen_archive_with_georeference_is_refused() {
    for minor in [115u64, 116] {
        let bytes = with_minor(&write_bytes(&snapshot(georeference_rows())), minor);
        let mut source = MemorySource::new(bytes);
        let error = ZipDocumentStore::new()
            .read(&mut source)
            .expect_err("a pre-117 archive carrying a georeference is refused");
        assert_eq!(
            error.marker,
            cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
            "{error}"
        );
        let message = format!("{error}");
        assert!(
            message.contains("georeference.json"),
            "the refusal names the table: {message}"
        );
        assert!(
            message.contains("117"),
            "the refusal names the minor-117 tier: {message}"
        );
    }
}

#[test]
fn a_minor_one_hundred_sixteen_archive_without_georeference_still_opens() {
    let mut document = empty_snapshot();
    document.tables.set(
        TableKind::ProjectInfo,
        vec![json!({ "name": "Tower", "number": "A-100" })],
    );
    let bytes = with_minor(&write_bytes(&document), 116);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_georeference());
    assert!(loaded.snapshot.has_project_info());
}
