#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn at_most_64_dynamic_rows_per_element() {
    let element = wall_with(
        BimEvidence::Declared,
        "IfcWall",
        vec![property_set("Pset_Big", MAX_DYNAMIC_BIM_ROWS + 6)],
    );
    let database = bim_database(&[(ENTITY, Some(element))]);
    let properties = extract(&database, &[ENTITY]);

    let rows = dynamic_rows(&properties);
    assert_eq!(rows.len(), MAX_DYNAMIC_BIM_ROWS);
    assert_eq!(rows.first().unwrap().key.as_ref(), "bim.pset.0.0");
    assert_eq!(
        rows.last().unwrap().key.as_ref(),
        "bim.pset.0.63",
        "the cap keeps a stable prefix, not a silent reshuffle"
    );
    assert!(
        properties.rows.iter().all(|row| row.key != "bim.pset.0.64"),
        "rows beyond the cap are not emitted"
    );
}
#[test]
pub(crate) fn mismatched_labels_across_a_multi_selection_show_mixed() {
    // Same stored position (set 0, property 0) and even the same value, but the
    // source names differ: the slot no longer describes one property.
    let first = wall_with(
        BimEvidence::Declared,
        "IfcWall",
        vec![set(
            "Pset_WallCommon",
            vec![property("Width", BimValue::Integer(1))],
        )],
    );
    let second = wall_with(
        BimEvidence::Declared,
        "IfcWall",
        vec![set(
            "Pset_Revit_Type",
            vec![property("Height", BimValue::Integer(1))],
        )],
    );
    let database = bim_database(&[(ENTITY, Some(first)), (OTHER, Some(second))]);
    let properties = extract(&database, &[ENTITY, OTHER]);

    let merged = row(&properties, "bim.pset.0.0");
    assert!(
        merged.mixed,
        "different source names make the row a mixed slot"
    );
    assert_eq!(merged.value, None);
    assert_eq!(
        merged.label, None,
        "the label cannot name two different source properties"
    );
    assert!(properties
        .mixed_keys
        .iter()
        .any(|key| key == "bim.pset.0.0"));
}
#[test]
pub(crate) fn dynamic_rows_never_offer_picker_options() {
    let database = bim_database(&[(ENTITY, Some(wall(BimEvidence::Declared, "IfcWall")))]);
    let properties = extract(&database, &[ENTITY]);
    for row in dynamic_rows(&properties) {
        assert!(
            row.options.is_empty(),
            "a dynamic row has no picker: {}",
            row.key
        );
        assert!(!row.mixed);
    }
}
#[test]
pub(crate) fn a_bim_key_round_trips_through_key_and_parse() {
    for (set, property) in [(0usize, 0usize), (1, 4), (12, 63), (usize::MAX, 0)] {
        let key = BimPropertyKey { set, property };
        let text = key.key();
        assert_eq!(text, format!("bim.pset.{set}.{property}"));
        assert!(
            text.bytes().all(|byte| !byte.is_ascii_whitespace()),
            "a key carries no whitespace: {text:?}"
        );
        assert_eq!(BimPropertyKey::parse(&text), Some(key), "{text}");
        assert!(is_bim_property_key(&text), "{text}");
    }
    // Every key the panel emits parses back to its own stored position.
    let database = bim_database(&[(ENTITY, Some(wall(BimEvidence::Declared, "IfcWall")))]);
    let properties = extract(&database, &[ENTITY]);
    for row in dynamic_rows(&properties) {
        let parsed =
            BimPropertyKey::parse(&row.key).unwrap_or_else(|| panic!("{} does not parse", row.key));
        assert_eq!(parsed.key(), row.key.as_ref());
    }
}
#[test]
pub(crate) fn a_non_canonical_bim_key_is_not_a_bim_key() {
    for key in [
        "bim.pset.00.0",
        "bim.pset.0.00",
        "bim.pset.0",
        "bim.pset.0.0.1",
        "bim.pset.x",
        "bim.pset.",
        "bim.pset.0.",
        "bim.pset..0",
        "bim.pset.+1.0",
        "bim.pset.-1.0",
        "bim.pset. 0.0",
        "bim.pset.0. 0",
        " bim.pset.0.0",
        "bim.pset.0.0 ",
        "BIM.pset.0.0",
        "bim.pset.184467440737095516160.0",
        "",
    ] {
        assert_eq!(BimPropertyKey::parse(key), None, "{key:?}");
        assert!(!is_bim_property_key(key), "{key:?}");
    }
}
#[test]
pub(crate) fn dynamic_rows_are_editable_only_for_addressable_scalar_values() {
    let element = wall_with(
        BimEvidence::Declared,
        "IfcWall",
        vec![set(
            "Pset_WallCommon",
            vec![
                property(
                    "Width",
                    BimValue::Real {
                        value: 3.5,
                        ifc_type: None,
                        unit: Some("m".into()),
                    },
                ),
                property("Count", BimValue::Integer(2)),
                property("IsExternal", BimValue::Bool(true)),
                property("Name", BimValue::Text("wall".into())),
            ],
        )],
    );
    let database = bim_database(&[(ENTITY, Some(element))]);

    // Directly addressed top-level element: every emitted scalar row is writable.
    let direct = extract(&database, &[ENTITY]);
    let rows = dynamic_rows(&direct);
    assert_eq!(rows.len(), 4);
    for row in &rows {
        assert!(row.editable, "{} is a scalar at a direct address", row.key);
    }

    // A block-instance member and a sub-element reach the same entity through an
    // indirection no write path accepts, so the same rows are read-only.
    for reference in [
        SelectionRef {
            document: DocumentId(1),
            entity: ENTITY,
            instance: InstancePath(vec![EntityId(9)]),
            sub_element: None,
        },
        SelectionRef {
            document: DocumentId(1),
            entity: ENTITY,
            instance: InstancePath::default(),
            sub_element: Some(SubElementId {
                source_key: "face:0".into(),
                topology_revision: Revision(1),
            }),
        },
    ] {
        let properties =
            SelectionProperties::extract(&database, &SelectionSet::from_refs([reference]));
        let rows = dynamic_rows(&properties);
        assert_eq!(rows.len(), 4);
        for row in rows {
            assert!(
                !row.editable,
                "{} is not addressable through an indirect ref",
                row.key
            );
        }
    }
}
#[test]
pub(crate) fn a_mismatched_label_makes_the_row_not_editable() {
    // Same stored slot and even the same value, but different source names: the
    // slot no longer describes one property, so no single write addresses it.
    let first = wall_with(
        BimEvidence::Declared,
        "IfcWall",
        vec![set(
            "Pset_WallCommon",
            vec![property("Width", BimValue::Integer(1))],
        )],
    );
    let second = wall_with(
        BimEvidence::Declared,
        "IfcWall",
        vec![set(
            "Pset_Revit_Type",
            vec![property("Height", BimValue::Integer(1))],
        )],
    );
    let database = bim_database(&[(ENTITY, Some(first)), (OTHER, Some(second))]);
    let properties = extract(&database, &[ENTITY, OTHER]);

    let merged = row(&properties, "bim.pset.0.0");
    assert!(merged.mixed);
    assert!(
        !merged.editable,
        "the same slot of two different source properties cannot be written as one"
    );
}
#[test]
pub(crate) fn a_non_bim_element_has_no_bim_rows() {
    let database = bim_database(&[(ENTITY, None)]);
    let properties = extract(&database, &[ENTITY]);
    assert!(
        !properties.rows.is_empty(),
        "the entity rows themselves still exist"
    );
    assert!(
        properties
            .rows
            .iter()
            .all(|row| !row.key.starts_with("bim")),
        "an element with no bim block adds no BIM row and no placeholder"
    );
}
#[test]
pub(crate) fn bim_rows_do_not_duplicate_keys_under_multi_select() {
    let database = bim_database(&[
        (ENTITY, Some(wall(BimEvidence::Declared, "IfcWall"))),
        (OTHER, Some(wall(BimEvidence::Heuristic, "IfcSlab"))),
    ]);
    let properties = extract(&database, &[ENTITY, OTHER]);

    // The intersection keeps one row per key, and the differing values are
    // marked mixed instead of producing a second row.
    let bim_rows: Vec<&PropertyRow> = properties
        .rows
        .iter()
        .filter(|row| row.key.starts_with("bim_"))
        .collect();
    assert_eq!(
        bim_rows
            .iter()
            .map(|row| row.key.as_ref())
            .collect::<Vec<_>>(),
        BIM_KEYS
    );
    assert_eq!(unique_keys(&properties.rows).len(), properties.rows.len());
    assert!(row(&properties, "bim_category").mixed);
    assert!(properties
        .mixed_keys
        .iter()
        .any(|key| key == "bim_category"));
    assert!(row(&properties, "bim_evidence").mixed);
    // The shared definitions still agree.
    assert_eq!(
        row(&properties, "bim_level").value.as_deref(),
        Some("Level 1")
    );
    // The two elements declare identical PSet names and values, so the dynamic
    // slots agree and keep their labels — and stay writable, because both refs
    // address their element directly and agree on which property this is.
    let shared = row(&properties, "bim.pset.0.0");
    assert!(!shared.mixed);
    assert_eq!(shared.label.as_deref(), Some("Pset_WallCommon.P0"));
    assert!(shared.editable);

    // One BIM element plus one plain element: the intersection excludes every
    // BIM key, because the plain element does not report it.
    let mixed_database = bim_database(&[
        (ENTITY, Some(wall(BimEvidence::Declared, "IfcWall"))),
        (OTHER, None),
    ]);
    let mixed = extract(&mixed_database, &[ENTITY, OTHER]);
    assert!(mixed.rows.iter().all(|row| !row.key.starts_with("bim")));
}
#[test]
pub(crate) fn bim_evidence_is_localized_via_catalog() {
    // The row carries the persisted machine token, never a sentence. The human
    // copy lives in the one catalog (both languages) under
    // `properties.value.bim_evidence.<token>`.
    for evidence in [BimEvidence::Declared, BimEvidence::Heuristic] {
        let database = bim_database(&[(ENTITY, Some(wall(evidence, "IfcWall")))]);
        let properties = extract(&database, &[ENTITY]);
        let value = row(&properties, "bim_evidence")
            .value
            .clone()
            .expect("a BIM element always reports its evidence");
        assert_eq!(value, evidence.as_str());
        assert!(
            value.is_ascii(),
            "the row value is a machine token, not localized copy: {value:?}"
        );
        assert!(
            !value.contains(' '),
            "the row value is a token, not a sentence: {value:?}"
        );
        let key = format!("properties.value.bim_evidence.{value}");
        for catalog in [EN_CATALOG, ZH_CATALOG] {
            let copy = catalog_entry(catalog, &key);
            assert!(!copy.is_empty(), "missing {key}");
            assert_ne!(copy, key, "{key} must carry real copy");
        }
    }
}
/// The two shipped catalogs, read at compile time so the Rust side proves the
/// evidence tokens have copy in **both** languages without a runtime file read.
pub(crate) const EN_CATALOG: &str = include_str!("../../../cad-ui-core/i18n/en.json");
pub(crate) const ZH_CATALOG: &str = include_str!("../../../cad-ui-core/i18n/zh-CN.json");
/// The flat-JSON string value at `key`, or `""` when absent. Parsing the whole
/// catalog also proves both files stay flat JSON objects.
pub(crate) fn catalog_entry(catalog: &str, key: &str) -> String {
    let parsed: serde_json::Value =
        serde_json::from_str(catalog).expect("the catalog is a flat JSON object");
    parsed
        .get(key)
        .and_then(|value| value.as_str())
        .unwrap_or_default()
        .to_string()
}
pub(crate) fn unique_keys(rows: &[PropertyRow]) -> std::collections::BTreeSet<String> {
    rows.iter().map(|row| row.key.to_string()).collect()
}
