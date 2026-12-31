//! The current plot style header block tier (`.ymodel` minor 118).
//!
//! A document whose header carries a non-default current plot style
//! (`$PSTYLEMODE` named or `$CEPSNTYPE` ByBlock / dictionary default / named)
//! is stamped 118 and reads back with every value; an ordinary color-dependent
//! ByLayer document keeps its lower minor and omits the key; a minor-117
//! archive without the key still opens, and a lower-minor archive that carries
//! the key is refused rather than silently losing the stored selection.

mod common;

use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

use cad_db::{
    ChangeScope, CurrentPlotStyle, DocumentPlotStyle, DocumentSnapshot, DocumentStore,
    DrawingDatabase, DrawingDatabaseBuilder, Layer, MemorySink, MemorySource, PlotStyleMode,
};
use cad_domain::{DatabaseId, DocumentIdentity, LayerId, UnitContext};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

use common::with_manifest;

fn snapshot(plot_style: DocumentPlotStyle) -> DocumentSnapshot {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.set_plot_style(plot_style).unwrap();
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

fn named_current() -> DocumentPlotStyle {
    DocumentPlotStyle {
        mode: PlotStyleMode::Named,
        current: CurrentPlotStyle::Named {
            name: "StyleA".into(),
        },
    }
}

#[test]
fn the_current_named_plot_style_round_trips_at_minor_118() {
    let bytes = write_bytes(&snapshot(named_current()));
    assert_eq!(minor_of(&bytes), 118);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_current_plot_style());
    assert!(
        loaded.snapshot.header.variables["plot_style"]["current"]["name"]
            .as_str()
            .is_some_and(|name| name == "StyleA")
    );
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    assert_eq!(reopened.plot_style(), &named_current());
}

#[test]
fn any_non_default_plot_style_field_raises_the_tier() {
    let cases = [
        DocumentPlotStyle {
            mode: PlotStyleMode::Named,
            current: CurrentPlotStyle::ByLayer,
        },
        DocumentPlotStyle {
            mode: PlotStyleMode::ColorDependent,
            current: CurrentPlotStyle::ByBlock,
        },
        DocumentPlotStyle {
            mode: PlotStyleMode::ColorDependent,
            current: CurrentPlotStyle::DictionaryDefault {
                name: "Normal".into(),
            },
        },
    ];
    for style in cases {
        let bytes = write_bytes(&snapshot(style.clone()));
        assert_eq!(minor_of(&bytes), 118, "{style:?}");
        let loaded = read_bytes(&bytes);
        assert!(loaded.snapshot.has_current_plot_style());
        let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
        assert_eq!(reopened.plot_style(), &style);
    }
}

#[test]
fn a_default_document_keeps_the_plain_minor_and_omits_the_key() {
    let bytes = write_bytes(&snapshot(DocumentPlotStyle::default()));
    assert_eq!(minor_of(&bytes), 4);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_current_plot_style());
    let variables = loaded
        .snapshot
        .header
        .variables
        .as_object()
        .expect("variables object");
    assert!(
        !variables.contains_key("plot_style"),
        "a color-dependent ByLayer document writes no plot_style block"
    );
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    assert_eq!(reopened.plot_style(), &DocumentPlotStyle::default());
}

#[test]
fn a_minor_117_archive_without_the_key_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot(DocumentPlotStyle::default())), 117);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_current_plot_style());
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    assert_eq!(reopened.plot_style(), &DocumentPlotStyle::default());
}

#[test]
fn a_lower_minor_archive_with_the_plot_style_key_is_refused() {
    let bytes = write_bytes(&snapshot(named_current()));
    for minor in [4u64, 116, 117] {
        let bytes = with_minor(&bytes, minor);
        let mut source = MemorySource::new(bytes);
        let error = ZipDocumentStore::new()
            .read(&mut source)
            .expect_err("a lower-minor archive carrying plot_style is refused");
        assert_eq!(
            error.marker,
            cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
            "{error}"
        );
    }
}

#[test]
fn a_minor_118_archive_is_accepted_and_a_newer_minor_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(DocumentPlotStyle::default())), 118);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_current_plot_style());

    let newer = with_minor(
        &write_bytes(&snapshot(DocumentPlotStyle::default())),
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
