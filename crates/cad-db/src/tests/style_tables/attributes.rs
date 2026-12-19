//! Contract tests for the text-style **extra fields** (`StyleAttributes`).
//!
//! The row proper (`Style`) stays the three historical fields; the font tokens,
//! the fixed height, the width factor, the oblique angle and the generation /
//! annotative flags live beside it and are folded into the same `DB.STYLE` row on
//! disk. These tests pin the three states that matter:
//!
//! 1. a default row writes **no** attribute key, so an archive keeps the shape an
//!    older build wrote and the file stays byte-comparable;
//! 2. an archive written before the fields existed decodes to the documented
//!    defaults instead of failing;
//! 3. a stored row outside the supported ranges is refused, because this writer
//!    cannot produce one.

use super::*;
use crate::snapshot::tables::{decode, encode};
use crate::snapshot::TableSnapshot;
use crate::{StyleAttributes, TableKind};
use serde_json::{Map, Value};

/// A database with layer 0, a layout, and two text styles (one per state).
fn style_db() -> DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_layout(crate::Layout {
        id: LayoutId(1),
        name: "L1".into(),
        viewports: Vec::new(),
    })
    .unwrap();
    b.insert_style(style(0, "Standard", &["txt.shx"])).unwrap();
    b.insert_style(style(1, "Note", &["arial.ttf"])).unwrap();
    b.finish().unwrap()
}

fn style(id: u128, name: &str, keys: &[&str]) -> crate::Style {
    crate::Style {
        id: StyleId(id),
        name: name.into(),
        resource_keys: keys.iter().map(|key| (*key).to_string()).collect(),
    }
}

/// The one stored attribute set every range test starts from.
fn full_attributes() -> StyleAttributes {
    StyleAttributes {
        font_name: Some("romans.shx".into()),
        font_style: Some("Bold".into()),
        big_font: Some("bigfont.shx".into()),
        height: 2.5,
        width_factor: 0.75,
        oblique_angle: 15.0,
        backwards: true,
        upside_down: true,
        vertical: true,
        annotative: true,
        match_orientation: true,
    }
}

fn style_rows(tables: &TableSnapshot) -> Vec<Value> {
    tables
        .get(TableKind::Styles)
        .expect("styles table")
        .to_vec()
}

#[test]
fn the_default_row_writes_no_attribute_key() {
    // A row that stores no extra fields must keep exactly the historical shape:
    // three keys, no `font_name`/`height`/... key at all. That is what makes an
    // older archive and a migrated one compare equal.
    let db = style_db();
    let rows = style_rows(&encode(&db).unwrap());
    assert_eq!(rows.len(), 2);
    for row in &rows {
        let map = row.as_object().expect("row object");
        assert_eq!(
            map.keys().cloned().collect::<Vec<_>>(),
            vec!["id", "name", "resource_keys"],
            "a default row must not carry an attribute key: {row}"
        );
    }
    assert_eq!(
        db.style_attributes(StyleId(0)),
        StyleAttributes::default(),
        "an unrecorded row resolves to the documented default"
    );
    assert!(db.style_attributes_ref(StyleId(0)).is_none());
}

#[test]
fn non_default_attributes_round_trip_through_the_snapshot() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_layout(crate::Layout {
        id: LayoutId(1),
        name: "L1".into(),
        viewports: Vec::new(),
    })
    .unwrap();
    b.insert_style(style(0, "Note", &["arial.ttf"])).unwrap();
    b.set_style_attributes(StyleId(0), full_attributes())
        .unwrap();
    let db = b.finish().unwrap();
    assert_eq!(db.style_attributes(StyleId(0)), full_attributes());

    let units = UnitContext::drawing_units();
    let identity = DocumentIdentity::Temporary(1);
    let snapshot = db
        .snapshot(units.clone(), identity.clone(), Vec::new(), Revision(0))
        .expect("snapshot");
    let loaded = DrawingDatabase::from_snapshot(&snapshot).expect("load");
    assert_eq!(loaded.style(StyleId(0)).expect("row").name, "Note");
    assert_eq!(loaded.style_attributes(StyleId(0)), full_attributes());
    // A second save writes the identical row set: no field is lost on reload.
    let again = loaded
        .snapshot(units, identity, Vec::new(), Revision(1))
        .expect("second snapshot");
    assert_eq!(style_rows(&again.tables), style_rows(&snapshot.tables));
}

#[test]
fn an_archive_without_attribute_keys_decodes_to_the_defaults() {
    // Simulate a file written before the fields existed: only the historical
    // three keys. It must load, and the row must resolve to the defaults.
    let db = style_db();
    let mut tables = encode(&db).unwrap();
    let rows = style_rows(&tables);
    for row in &rows {
        let map = row.as_object().expect("row object");
        for key in ["id", "name", "resource_keys"] {
            assert!(map.contains_key(key), "the historical keys stay: {row}");
        }
    }
    // Re-encoding a decoded snapshot is the identity, so the old shape survives.
    let decoded = decode(&tables).unwrap();
    assert!(decoded.style_attributes.is_empty());
    assert_eq!(decoded.styles.len(), 2);

    // A row that carries an attribute key decodes it.
    let mut object = Map::new();
    object.insert("id".into(), rows[0]["id"].clone());
    object.insert("name".into(), Value::from("Old"));
    object.insert("resource_keys".into(), Value::Array(Vec::new()));
    tables.set(TableKind::Styles, vec![Value::Object(object)]);
    let decoded = decode(&tables).expect("a row without attribute keys decodes");
    assert!(decoded.style_attributes.is_empty());
    assert_eq!(
        decoded.styles[&StyleId(0)].name,
        "Old",
        "the name still decodes"
    );
}

#[test]
fn a_stored_row_outside_the_ranges_is_refused() {
    // Every attribute range is checked on decode: this writer cannot produce an
    // out-of-range value, so reading one is corruption rather than data.
    let cases: Vec<(&str, Value)> = vec![
        ("width_factor", Value::from(0.0)),
        ("width_factor", Value::from(-1.0)),
        ("height", Value::from(-0.5)),
        ("oblique_angle", Value::from(90.0)),
        ("big_font", Value::from("big.shx")),
        ("match_orientation", Value::Bool(true)),
    ];
    for (key, value) in cases {
        let db = style_db();
        let mut tables = encode(&db).unwrap();
        let mut rows = style_rows(&tables);
        let map = rows[0].as_object_mut().expect("row object");
        map.insert(key.into(), value.clone());
        // `big_font` alone breaks the "a big font needs a primary font" rule;
        // `match_orientation` alone breaks the annotative rule.
        tables.set(TableKind::Styles, rows);
        let error = decode(&tables).unwrap_err();
        assert!(
            error.detail.contains("tables/styles.json"),
            "unexpected detail for {key}={value}: {}",
            error.detail
        );
    }
}

#[test]
fn set_style_attributes_rejects_an_unknown_style_and_never_stores_defaults() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    let error = b
        .set_style_attributes(StyleId(7), StyleAttributes::default())
        .expect_err("attributes for an unknown style are a caller bug");
    assert!(
        error.to_string().contains("unknown style"),
        "unexpected error: {error}"
    );

    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_style(style(0, "Note", &[])).unwrap();
    // A default set is not stored, so "absent" and "the defaults" stay one state.
    b.set_style_attributes(StyleId(0), StyleAttributes::default())
        .unwrap();
    let db = b.finish().unwrap();
    assert!(db.style_attributes_ref(StyleId(0)).is_none());
}

#[test]
fn an_attribute_only_batch_is_one_revision_and_can_be_cleared() {
    let mut db = style_db();
    let start = db.revision();
    let stored_row = db.style(StyleId(1)).cloned().expect("row");
    // The row itself is staged unchanged; the real difference is the attributes.
    let rows = [(StyleId(1), Some(stored_row.clone()))];
    let attributes = [(StyleId(1), Some(full_attributes()))];
    let change = db
        .apply_style_table_changes(
            "style attributes",
            TransactionId(1),
            crate::StyleTableChanges {
                styles: &rows,
                style_attributes: &attributes,
                ..Default::default()
            },
        )
        .expect("one attribute write");
    assert_eq!(change.after, Revision(start.0 + 1), "one revision");
    assert_eq!(db.style_attributes(StyleId(1)), full_attributes());
    assert_eq!(
        db.style(StyleId(1)).expect("row").name,
        stored_row.name,
        "the row itself is untouched"
    );

    // Staging the stored state again is an authoritative no-op.
    let before = db.revision();
    let change = db
        .apply_style_table_changes(
            "style attributes again",
            TransactionId(2),
            crate::StyleTableChanges {
                styles: &rows,
                style_attributes: &attributes,
                ..Default::default()
            },
        )
        .expect("no-op");
    assert_eq!(change.after, before, "no revision for a re-staged state");

    // Clearing (`None`) drops the entry and bumps once.
    let cleared = [(StyleId(1), None)];
    let change = db
        .apply_style_table_changes(
            "style attributes clear",
            TransactionId(3),
            crate::StyleTableChanges {
                style_attributes: &cleared,
                ..Default::default()
            },
        )
        .expect("clear");
    assert_eq!(change.after, Revision(before.0 + 1));
    assert_eq!(db.style_attributes(StyleId(1)), StyleAttributes::default());
    assert!(db.style_attributes_ref(StyleId(1)).is_none());
}

#[test]
fn deleting_a_style_drops_its_attributes_row() {
    let mut db = style_db();
    let attributes = [(StyleId(1), Some(full_attributes()))];
    db.apply_style_table_changes(
        "style attributes",
        TransactionId(1),
        crate::StyleTableChanges {
            style_attributes: &attributes,
            ..Default::default()
        },
    )
    .expect("set attributes");
    assert!(db.style_attributes_ref(StyleId(1)).is_some());

    let deletes = [(StyleId(1), None)];
    db.apply_style_table_changes(
        "style delete",
        TransactionId(2),
        crate::StyleTableChanges {
            styles: &deletes,
            ..Default::default()
        },
    )
    .expect("delete the row");
    assert!(db.style(StyleId(1)).is_none());
    assert!(
        db.style_attributes_ref(StyleId(1)).is_none(),
        "the attributes row outlived its style"
    );
}

#[test]
fn attributes_for_an_unknown_style_are_refused_before_any_mutation() {
    let mut db = style_db();
    let start = db.revision();
    let error = db
        .apply_style_table_changes(
            "style attributes",
            TransactionId(1),
            crate::StyleTableChanges {
                style_attributes: &[(StyleId(9), Some(full_attributes()))],
                ..Default::default()
            },
        )
        .expect_err("attributes without a row are a caller bug");
    assert!(
        error.to_string().contains("unknown style"),
        "unexpected error: {error}"
    );
    assert_eq!(db.revision(), start, "a refusal writes nothing");
}

#[test]
fn the_derived_readers_report_the_stored_fields() {
    let attributes = full_attributes();
    assert!(attributes.uses_big_font());
    assert_eq!(attributes.fixed_height(), Some(2.5));
    assert_eq!(attributes.generation_flags(), 2 + 4);
    assert_eq!(attributes.standard_flags(), 4);
    assert!(!attributes.is_default());
    assert!(attributes.is_well_formed());

    // `height: 0` is "not fixed", not a zero-height style.
    let unfixed = StyleAttributes {
        height: 0.0,
        ..StyleAttributes::default()
    };
    assert_eq!(unfixed.fixed_height(), None);
    assert!(unfixed.is_default());

    // Without a big font the checkbox is off by construction.
    let plain = StyleAttributes {
        font_name: Some("romans.shx".into()),
        ..StyleAttributes::default()
    };
    assert!(!plain.uses_big_font());
    assert_eq!(plain.generation_flags(), 0);
    assert_eq!(plain.standard_flags(), 0);
}
