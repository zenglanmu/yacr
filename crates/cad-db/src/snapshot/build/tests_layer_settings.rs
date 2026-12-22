//! The stored-only Layer Settings file-settings keys (minor 76):
//! `layereval`, `layernotify`, `visretain` and `xrefoverride` round-trip, are
//! omitted at their defaults, validate strictly and feed the tier predicate.
//!
//! Split into its own `#[path]` module so `snapshot/build.rs` stays inside the
//! code-size gate; the fixture is local because these contracts are about the
//! header codec, not the wider table fixture.

use super::*;
use cad_domain::{DatabaseId, Revision};
use serde_json::Value;

fn snapshot_of(db: &DrawingDatabase) -> DocumentSnapshot {
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        Revision(7),
    )
    .expect("snapshot")
}

fn snapshot_with(settings: crate::DocumentFileSettings) -> DocumentSnapshot {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(9));
    builder.set_file_settings(settings).expect("settings seed");
    let database = builder.finish().expect("database");
    snapshot_of(&database)
}

fn settings_block(snapshot: &DocumentSnapshot) -> serde_json::Map<String, Value> {
    snapshot
        .header
        .variables
        .get("file_settings")
        .and_then(Value::as_object)
        .expect("file_settings block")
        .clone()
}

#[test]
fn default_layer_settings_are_omitted_and_decode_to_the_documented_defaults() {
    let snapshot = snapshot_with(crate::DocumentFileSettings::default());
    let variables = snapshot
        .header
        .variables
        .as_object()
        .expect("variables object");
    assert!(
        !variables.contains_key("file_settings"),
        "an all-default document writes no file_settings block"
    );
    assert!(!snapshot.has_layer_settings());

    let loaded = DrawingDatabase::from_snapshot(&snapshot).expect("default decode");
    let settings = loaded.file_settings();
    assert_eq!(settings.layereval, 0);
    assert_eq!(settings.layernotify, 0);
    assert!(settings.visretain, "VISRETAIN defaults to true");
    assert!(!settings.xrefoverride);
}

#[test]
fn layer_settings_round_trip_at_minor_seventy_six_visibility() {
    let settings = crate::DocumentFileSettings {
        layereval: 2,
        layernotify: 63,
        visretain: false,
        xrefoverride: true,
        ..crate::DocumentFileSettings::default()
    };
    let snapshot = snapshot_with(settings.clone());
    let block = settings_block(&snapshot);
    assert_eq!(block["layereval"], Value::from(2u8));
    assert_eq!(block["layernotify"], Value::from(63u8));
    assert_eq!(block["visretain"], Value::Bool(false));
    assert_eq!(block["xrefoverride"], Value::Bool(true));
    assert!(snapshot.has_layer_settings());

    let loaded = DrawingDatabase::from_snapshot(&snapshot).expect("hydrate");
    assert_eq!(loaded.file_settings(), &settings);
}

#[test]
fn non_default_layer_keys_are_written_individually_and_defaults_are_omitted() {
    // Only LAYEREVAL off its default: the block carries that one key, and the
    // default VISRETAIN=true / LAYERNOTIFY=0 / XREFOVERRIDE=false are omitted.
    let snapshot = snapshot_with(crate::DocumentFileSettings {
        layereval: 1,
        ..crate::DocumentFileSettings::default()
    });
    let block = settings_block(&snapshot);
    assert_eq!(block["layereval"], Value::from(1u8));
    assert!(block.get("layernotify").is_none());
    assert!(block.get("visretain").is_none());
    assert!(block.get("xrefoverride").is_none());
    assert!(snapshot.has_layer_settings());

    // Only VISRETAIN=false: the true default is never written.
    let snapshot = snapshot_with(crate::DocumentFileSettings {
        visretain: false,
        ..crate::DocumentFileSettings::default()
    });
    let block = settings_block(&snapshot);
    assert_eq!(block["visretain"], Value::Bool(false));
    assert!(block.get("layereval").is_none());
    assert!(block.get("layernotify").is_none());
    assert!(block.get("xrefoverride").is_none());
    assert!(snapshot.has_layer_settings());
}

#[test]
fn invalid_layereval_and_layernotify_are_refused_in_both_directions() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(9));
    let error = builder
        .set_file_settings(crate::DocumentFileSettings {
            layereval: 3,
            ..crate::DocumentFileSettings::default()
        })
        .expect_err("LAYEREVAL=3 is outside 0..=2");
    assert!(
        error
            .to_string()
            .contains("file_settings.invalid_layereval"),
        "{error}"
    );
    let error = builder
        .set_file_settings(crate::DocumentFileSettings {
            layernotify: 64,
            ..crate::DocumentFileSettings::default()
        })
        .expect_err("LAYERNOTIFY=64 is outside 0..=63");
    assert!(
        error
            .to_string()
            .contains("file_settings.invalid_layernotify"),
        "{error}"
    );

    let base = snapshot_with(crate::DocumentFileSettings::default());
    for (field, raw, code) in [
        ("layereval", 3, "file_settings.invalid_layereval"),
        ("layereval", -1, "layereval: -1 is out of range"),
        ("layernotify", 64, "file_settings.invalid_layernotify"),
        ("layernotify", -1, "layernotify: -1 is out of range"),
    ] {
        let mut snapshot = base.clone();
        let mut block = serde_json::Map::new();
        block.insert(field.to_string(), Value::from(raw));
        snapshot.header.variables["file_settings"] = Value::Object(block);
        let error = DrawingDatabase::from_snapshot(&snapshot)
            .expect_err(&format!("{field}={raw} must be refused"));
        assert_eq!(error.marker, cad_domain::ymodel::markers::INVALID_DOCUMENT);
        assert!(
            error.detail.contains(code),
            "{field}={raw}: {}",
            error.detail
        );
    }
}

#[test]
fn unknown_file_settings_key_is_still_refused() {
    let mut snapshot = snapshot_with(crate::DocumentFileSettings {
        layereval: 1,
        ..crate::DocumentFileSettings::default()
    });
    snapshot.header.variables["file_settings"]["future_layer_key"] = Value::from(1);
    let error = DrawingDatabase::from_snapshot(&snapshot)
        .expect_err("an unknown file_settings key is refused");
    assert_eq!(error.marker, cad_domain::ymodel::markers::INVALID_DOCUMENT);
    assert!(
        error.detail.contains("future_layer_key"),
        "{}",
        error.detail
    );
}

#[test]
fn has_layer_settings_detects_each_key_and_ignores_null_and_default_documents() {
    let base = snapshot_with(crate::DocumentFileSettings::default());
    assert!(!base.has_layer_settings());
    for (key, value) in [
        ("layereval", serde_json::json!(1)),
        ("layernotify", serde_json::json!(2)),
        ("visretain", serde_json::json!(false)),
        ("xrefoverride", serde_json::json!(true)),
    ] {
        let mut snapshot = base.clone();
        let mut block = serde_json::Map::new();
        block.insert(key.to_string(), value);
        snapshot.header.variables["file_settings"] = Value::Object(block);
        assert!(snapshot.has_layer_settings(), "{key} raises the tier");
    }
    // A null value is not evidence of the tier; neither is a non-layer key.
    for block in [
        serde_json::json!({"layereval": null, "visretain": null}),
        serde_json::json!({"grid": true}),
    ] {
        let mut snapshot = base.clone();
        snapshot.header.variables["file_settings"] = block;
        assert!(!snapshot.has_layer_settings());
    }
}
