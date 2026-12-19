//! The named layer-state header block (`document.json` →
//! `variables.layer_states`): round trip, opt-in default and strict decoding.
//!
//! Split into its own `#[path]` module so `snapshot/build.rs` stays inside the
//! code-size gate; the fixture is local because these contracts are about the
//! header codec, not the wider table fixture.

use super::*;
use crate::tables::{Layer, LayerAttributes, LayerColor, LayerLineWeight};
use cad_domain::{DatabaseId, LayerId};
use serde_json::Value;
use std::collections::BTreeMap;

/// A two-layer database carrying one named layer state.
fn fixture_with_layer_states() -> (DrawingDatabase, crate::DocumentLayerStates) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(7));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_layer(Layer {
        id: LayerId(1),
        name: "Walls".into(),
        visible: true,
    })
    .unwrap();
    let walls = LayerAttributes {
        locked: true,
        off: true,
        color: LayerColor {
            aci: Some(1),
            rgb: [255, 0, 0],
        },
        linetype: "DASHED".into(),
        lineweight: LayerLineWeight::Hundredths(35),
        opacity: 0.5,
        plot_style: Some("Normal".into()),
        ..LayerAttributes::default()
    };
    b.set_layer_attributes(LayerId(1), walls.clone()).unwrap();
    let mut captured = BTreeMap::new();
    captured.insert(LayerId(0), LayerAttributes::default());
    captured.insert(LayerId(1), walls);
    let block = crate::DocumentLayerStates::new(vec![crate::NamedLayerStateRecord {
        name: "Plan A".into(),
        attributes: captured,
        active_layer: LayerId(1),
        overrides: BTreeMap::from([(LayerId(0), false)]),
    }])
    .unwrap();
    b.set_layer_states(block.clone()).unwrap();
    (b.finish().unwrap(), block)
}

fn snapshot_of(db: &DrawingDatabase) -> DocumentSnapshot {
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        Revision(7),
    )
    .expect("snapshot")
}

#[test]
fn named_layer_states_round_trip_through_the_header_block() {
    let (db, block) = fixture_with_layer_states();
    let snapshot = snapshot_of(&db);
    let rows = snapshot.header.variables["layer_states"]
        .as_array()
        .expect("layer_states block written");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["name"], Value::from("Plan A"));
    assert_eq!(
        rows[0]["active_layer"],
        crate::snapshot::tables::pid(&LayerId(1))
    );
    assert_eq!(
        rows[0]["layers"]
            .as_array()
            .expect("captured layer rows")
            .len(),
        2
    );
    assert_eq!(rows[0]["overrides"][0]["visible"], Value::Bool(false));

    let loaded = DrawingDatabase::from_snapshot(&snapshot).expect("hydrate");
    assert_eq!(
        loaded.layer_states(),
        &block,
        "every captured attribute, the active layer and the overrides survive"
    );
    // Re-saving decodes to the same block, so a reopened document is stable.
    let resaved = snapshot_of(&loaded);
    assert_eq!(
        resaved.header.variables["layer_states"],
        snapshot.header.variables["layer_states"]
    );
}

#[test]
fn a_document_without_layer_states_writes_no_block_and_decodes_empty() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(7));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    let snapshot = snapshot_of(&b.finish().unwrap());
    assert!(
        !snapshot
            .header
            .variables
            .as_object()
            .expect("variables object")
            .contains_key("layer_states"),
        "an empty store writes no layer_states block"
    );
    let loaded = DrawingDatabase::from_snapshot(&snapshot).expect("hydrate");
    assert!(loaded.layer_states().is_empty());
    assert!(loaded.layer_states().is_default());
}

#[test]
fn layer_states_decode_strictly() {
    let (db, _) = fixture_with_layer_states();
    let snapshot = snapshot_of(&db);

    // An unknown key inside a state row is refused, naming the key.
    let mut unknown = snapshot.clone();
    unknown.header.variables["layer_states"][0]["future_field"] = Value::from(1);
    let error = DrawingDatabase::from_snapshot(&unknown).expect_err("unknown key");
    assert!(error.detail.contains("future_field"), "{}", error.detail);

    // A duplicate name (case-insensitively) is refused.
    let mut duplicate = snapshot.clone();
    let mut second = duplicate.header.variables["layer_states"][0].clone();
    second["name"] = Value::from("plan a");
    duplicate.header.variables["layer_states"]
        .as_array_mut()
        .expect("array")
        .push(second);
    let error = DrawingDatabase::from_snapshot(&duplicate).expect_err("duplicate name");
    assert!(error.detail.contains("name_duplicate"), "{}", error.detail);

    // An active layer the state does not capture is refused.
    let mut dangling = snapshot.clone();
    dangling.header.variables["layer_states"][0]["active_layer"] =
        crate::snapshot::tables::pid(&LayerId(9));
    let error = DrawingDatabase::from_snapshot(&dangling).expect_err("active layer");
    assert!(
        error.detail.contains("active_layer_missing"),
        "{}",
        error.detail
    );

    // An override naming an uncaptured layer is refused.
    let mut override_outside = snapshot.clone();
    override_outside.header.variables["layer_states"][0]["overrides"][0]["layer"] =
        crate::snapshot::tables::pid(&LayerId(9));
    let error = DrawingDatabase::from_snapshot(&override_outside).expect_err("override");
    assert!(
        error.detail.contains("override_missing"),
        "{}",
        error.detail
    );

    // A bare sequence is not a persistent layer reference.
    let mut bare = snapshot.clone();
    bare.header.variables["layer_states"][0]["active_layer"] = Value::from(1);
    let error = DrawingDatabase::from_snapshot(&bare).expect_err("bare id");
    assert!(error.detail.contains("persistent id"), "{}", error.detail);

    // More states than the cap is refused rather than trimmed.
    let mut too_many = snapshot.clone();
    let rows = too_many.header.variables["layer_states"]
        .as_array()
        .expect("array")
        .clone();
    let out = too_many.header.variables["layer_states"]
        .as_array_mut()
        .expect("array");
    for index in 0..=crate::LAYER_STATE_CAP {
        let mut row = rows[0].clone();
        row["name"] = Value::from(format!("State {index}"));
        out.push(row);
    }
    let error = DrawingDatabase::from_snapshot(&too_many).expect_err("cap");
    assert!(error.detail.contains("capacity"), "{}", error.detail);
}
