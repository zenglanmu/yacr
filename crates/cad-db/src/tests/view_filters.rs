//! Document-level view filters (`tables/view-filters.json`, minor 108 for
//! category-only rows and minor 110 with parameter conditions).
//!
//! One whole-slot write is one revision with only `TableKind::ViewFilters`
//! dirty; an identical write is refused as `viewfilters.no_change`; the
//! snapshot writes the table only when a table exists; and the strict row-array
//! codec refuses malformed, extra, unsorted, duplicate or empty rows instead of
//! dropping the filters.

use cad_domain::{DatabaseId, DocumentIdentity, Revision, TransactionId, UnitContext};

use super::*;

fn empty_db() -> DrawingDatabase {
    DrawingDatabaseBuilder::new(DatabaseId(1))
        .finish()
        .expect("an empty database")
}

fn filter(name: &str, category: &str) -> ViewFilter {
    ViewFilter::new(name, category).expect("valid filter")
}

fn param_filter(name: &str, category: &str, parameter: &str, value: &str) -> ViewFilter {
    ViewFilter::with_parameter(name, category, parameter, value).expect("valid filter")
}

fn table(filters: Vec<ViewFilter>) -> ViewFilters {
    ViewFilters::new(filters).expect("valid table")
}

fn snapshot(db: &DrawingDatabase) -> DocumentSnapshot {
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        db.revision(),
    )
    .expect("snapshot")
}

#[test]
fn an_empty_document_has_no_view_filter_table() {
    let db = empty_db();
    assert_eq!(db.view_filters(), None);
    let snapshot = snapshot(&db);
    assert!(!snapshot.has_view_filters());
    assert!(snapshot.tables.get(TableKind::ViewFilters).is_none());
}

#[test]
fn a_view_filter_write_is_one_revision_and_one_table_dirty_mark() {
    let mut db = empty_db();
    let before = db.revision();
    let next = table(vec![filter("Walls only", "IfcWall")]);
    let changes = db
        .apply_view_filters(next.clone(), TransactionId(1), "VIEWFILTER ADD")
        .expect("apply");
    assert_eq!(db.revision(), Revision(before.0 + 1));
    assert_eq!(changes.before, before);
    assert_eq!(changes.after, db.revision());
    assert!(changes.changes.is_empty(), "no geometry row moved");
    assert!(changes.scope.tables.contains(&TableKind::ViewFilters));
    assert!(!changes.scope.header);
    assert_eq!(db.view_filters(), Some(next));
}

#[test]
fn a_view_filter_table_round_trips_through_the_snapshot() {
    let mut db = empty_db();
    let next = table(vec![
        filter("Walls only", "IfcWall"),
        filter("Everything", "*"),
    ]);
    db.apply_view_filters(next.clone(), TransactionId(1), "VIEWFILTER ADD")
        .unwrap();
    let snapshot = snapshot(&db);
    assert!(snapshot.has_view_filters());
    let rows = snapshot
        .tables
        .get(TableKind::ViewFilters)
        .expect("table entry");
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0],
        serde_json::json!({ "name": "Everything", "category": "*" })
    );
    assert_eq!(
        rows[1],
        serde_json::json!({ "name": "Walls only", "category": "IfcWall" })
    );
    let loaded = DrawingDatabase::from_snapshot(&snapshot).unwrap();
    assert_eq!(loaded.view_filters(), Some(next));
}

#[test]
fn a_view_filter_table_is_sorted_by_name() {
    let table = table(vec![filter("Zeta", "IfcWall"), filter("Alpha", "*")]);
    let names: Vec<&str> = table.filters.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["Alpha", "Zeta"]);
}

#[test]
fn an_identical_write_is_refused_and_writes_nothing() {
    let mut db = empty_db();
    let next = table(vec![filter("Walls only", "IfcWall")]);
    db.apply_view_filters(next.clone(), TransactionId(1), "VIEWFILTER ADD")
        .unwrap();
    let revision = db.revision();
    let error = db
        .apply_view_filters(next, TransactionId(2), "same")
        .expect_err("the table is already this table");
    assert!(
        format!("{error:?}").contains("viewfilters.no_change"),
        "{error:?}"
    );
    assert_eq!(db.revision(), revision);
}

#[test]
fn a_patch_replays_the_whole_slot_with_its_sides_swapped() {
    let mut db = empty_db();
    let next = table(vec![filter("Walls only", "IfcWall")]);
    let patch = ViewFiltersPatch {
        before: None,
        after: Some(next.clone()),
    };
    db.apply_view_filters_patches(
        std::slice::from_ref(&patch),
        TransactionId(1),
        "VIEWFILTER ADD",
    )
    .expect("forward");
    assert_eq!(db.view_filters(), Some(next.clone()));
    let after_forward = db.revision();
    db.apply_view_filters_patches(
        std::slice::from_ref(&patch.inverse()),
        TransactionId(2),
        "undo",
    )
    .expect("inverse");
    assert_eq!(db.view_filters(), None);
    assert_eq!(db.revision(), Revision(after_forward.0 + 1));
    // Redo is the ordinary forward replay: before (None) is the current slot.
    db.apply_view_filters_patches(std::slice::from_ref(&patch), TransactionId(3), "redo")
        .expect("redo");
    assert_eq!(db.view_filters(), Some(next.clone()));
    // Replaying the same forward patch now that the slot already holds its
    // after side is stale: before (None) no longer matches the table.
    let revision = db.revision();
    let stale = db
        .apply_view_filters_patches(
            std::slice::from_ref(&patch),
            TransactionId(4),
            "already applied",
        )
        .expect_err("stale before slot");
    assert!(
        format!("{stale:?}").contains("viewfilters.stale_patch"),
        "{stale:?}"
    );
    assert_eq!(db.revision(), revision);
    assert_eq!(db.view_filters(), Some(next));
}

#[test]
fn the_builder_installs_a_decoded_table() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    let next = table(vec![filter("Walls only", "IfcWall")]);
    builder
        .set_view_filters(Some(next.clone()))
        .expect("builder setter");
    let db = builder.finish().expect("finish");
    assert_eq!(db.view_filters(), Some(next));
}

#[test]
fn a_filter_matches_its_category_case_insensitively_and_wildcard_matches_all() {
    let walls = filter("Walls only", "IfcWall");
    assert!(walls.matches_category(Some("IfcWall")));
    assert!(walls.matches_category(Some("ifcwall")));
    assert!(walls.matches_category(Some("IFCWALL")));
    assert!(!walls.matches_category(Some("IfcDoor")));
    assert!(!walls.matches_category(None));

    let everything = filter("Everything", "*");
    assert!(everything.matches_category(Some("IfcWall")));
    assert!(everything.matches_category(None));
}

fn element(category: Option<&str>, psets: Vec<BimPropertySet>) -> BimElement {
    BimElement {
        category: category.map(str::to_string),
        name: None,
        source: BimSource {
            connector: "native".into(),
            document_id: None,
            id: None,
            native_id: None,
        },
        level: None,
        element_type: None,
        material: None,
        psets,
        evidence: BimEvidence::Declared,
    }
}

fn pset(name: &str, properties: Vec<(&str, BimValue)>) -> BimPropertySet {
    BimPropertySet {
        name: name.into(),
        properties: properties
            .into_iter()
            .map(|(name, value)| BimProperty {
                name: name.into(),
                value,
            })
            .collect(),
    }
}

#[test]
fn a_parameter_condition_encodes_both_extra_keys_and_round_trips() {
    let walls = param_filter("Walls only", "IfcWall", "FireRating", "2h");
    assert_eq!(
        walls.to_json(),
        serde_json::json!({
            "name": "Walls only",
            "category": "IfcWall",
            "parameter": "FireRating",
            "value": "2h"
        })
    );
    let decoded = ViewFilter::from_json(&walls.to_json()).expect("decode");
    assert_eq!(decoded, walls);
    assert_eq!(decoded.parameter.as_deref(), Some("FireRating"));
    assert_eq!(decoded.value.as_deref(), Some("2h"));
    // A category-only row keeps the two-key shape.
    assert_eq!(
        filter("Walls only", "IfcWall").to_json(),
        serde_json::json!({ "name": "Walls only", "category": "IfcWall" })
    );
}

#[test]
fn a_parameter_table_is_sorted_round_trips_and_carries_the_param_predicate() {
    let mut db = empty_db();
    let next = table(vec![
        param_filter("Zeta", "IfcDoor", "FireRating", "1h"),
        filter("Alpha", "*"),
    ]);
    db.apply_view_filters(next.clone(), TransactionId(1), "VIEWFILTER ADD")
        .unwrap();
    let roundtrip = snapshot(&db);
    assert!(roundtrip.has_view_filters());
    assert!(roundtrip.has_view_filter_params());
    let rows = roundtrip
        .tables
        .get(TableKind::ViewFilters)
        .expect("table entry");
    assert_eq!(
        rows[0],
        serde_json::json!({ "name": "Alpha", "category": "*" })
    );
    assert_eq!(
        rows[1],
        serde_json::json!({
            "name": "Zeta",
            "category": "IfcDoor",
            "parameter": "FireRating",
            "value": "1h"
        })
    );
    let loaded = DrawingDatabase::from_snapshot(&roundtrip).unwrap();
    assert_eq!(loaded.view_filters(), Some(next));
    // A category-only table does not carry the parameter predicate.
    let mut plain = empty_db();
    plain
        .apply_view_filters(
            table(vec![filter("Alpha", "*")]),
            TransactionId(1),
            "VIEWFILTER ADD",
        )
        .unwrap();
    assert!(!snapshot(&plain).has_view_filter_params());
}

#[test]
fn a_parameter_condition_write_is_still_one_revision_and_refuses_an_identical_write() {
    let mut db = empty_db();
    let next = table(vec![param_filter("Walls", "IfcWall", "FireRating", "2h")]);
    let before = db.revision();
    let changes = db
        .apply_view_filters(next.clone(), TransactionId(1), "VIEWFILTER ADD")
        .expect("apply");
    assert_eq!(db.revision(), Revision(before.0 + 1));
    assert_eq!(changes.before, before);
    assert!(changes.scope.tables.contains(&TableKind::ViewFilters));
    let revision = db.revision();
    let error = db
        .apply_view_filters(next, TransactionId(2), "same")
        .expect_err("identical parameter table is refused");
    assert!(
        format!("{error:?}").contains("viewfilters.no_change"),
        "{error:?}"
    );
    assert_eq!(db.revision(), revision);
}

#[test]
fn a_parameter_patch_replays_forward_and_inverse() {
    let mut db = empty_db();
    let next = table(vec![param_filter("Walls", "IfcWall", "FireRating", "2h")]);
    let patch = ViewFiltersPatch {
        before: None,
        after: Some(next.clone()),
    };
    db.apply_view_filters_patches(
        std::slice::from_ref(&patch),
        TransactionId(1),
        "VIEWFILTER ADD",
    )
    .expect("forward");
    assert_eq!(db.view_filters(), Some(next.clone()));
    db.apply_view_filters_patches(
        std::slice::from_ref(&patch.inverse()),
        TransactionId(2),
        "undo",
    )
    .expect("inverse");
    assert_eq!(db.view_filters(), None);
    db.apply_view_filters_patches(std::slice::from_ref(&patch), TransactionId(3), "redo")
        .expect("redo");
    assert_eq!(db.view_filters(), Some(next));
}

#[test]
fn parameter_rows_refuse_half_pairs_unknown_keys_and_bad_spellings() {
    for (label, rows) in [
        (
            "parameter without value",
            vec![serde_json::json!({
                "name": "Plan", "category": "IfcWall", "parameter": "FireRating"
            })],
        ),
        (
            "value without parameter",
            vec![serde_json::json!({
                "name": "Plan", "category": "IfcWall", "value": "2h"
            })],
        ),
        (
            "non-string parameter",
            vec![serde_json::json!({
                "name": "Plan", "category": "IfcWall", "parameter": 1, "value": "2h"
            })],
        ),
        (
            "non-string value",
            vec![serde_json::json!({
                "name": "Plan", "category": "IfcWall", "parameter": "FireRating", "value": null
            })],
        ),
        (
            "blank parameter",
            vec![serde_json::json!({
                "name": "Plan", "category": "IfcWall", "parameter": "", "value": "2h"
            })],
        ),
        (
            "untrimmed parameter",
            vec![serde_json::json!({
                "name": "Plan", "category": "IfcWall", "parameter": " FireRating", "value": "2h"
            })],
        ),
        (
            "control character in parameter",
            vec![serde_json::json!({
                "name": "Plan", "category": "IfcWall",
                "parameter": "Fire\u{0007}Rating", "value": "2h"
            })],
        ),
        (
            "over-long parameter",
            vec![serde_json::json!({
                "name": "Plan", "category": "IfcWall",
                "parameter": "p".repeat(65), "value": "2h"
            })],
        ),
        (
            "blank value",
            vec![serde_json::json!({
                "name": "Plan", "category": "IfcWall", "parameter": "FireRating", "value": ""
            })],
        ),
        (
            "untrimmed value",
            vec![serde_json::json!({
                "name": "Plan", "category": "IfcWall", "parameter": "FireRating", "value": "2h "
            })],
        ),
        (
            "control character in value",
            vec![serde_json::json!({
                "name": "Plan", "category": "IfcWall",
                "parameter": "FireRating", "value": "2\u{0007}h"
            })],
        ),
        (
            "over-long value",
            vec![serde_json::json!({
                "name": "Plan", "category": "IfcWall",
                "parameter": "FireRating", "value": "v".repeat(129)
            })],
        ),
    ] {
        let mut bad_snapshot = snapshot(&empty_db());
        bad_snapshot.tables.set(TableKind::ViewFilters, rows);
        let error = DrawingDatabase::from_snapshot(&bad_snapshot)
            .expect_err(&format!("{label} is refused"));
        assert!(
            format!("{error:?}").contains("tables/view-filters.json"),
            "{label}: {error:?}"
        );
    }
    // The full boundary lengths are accepted.
    let parameter = "p".repeat(VIEW_FILTERS_PARAMETER_MAX_CHARS);
    let value = "v".repeat(VIEW_FILTERS_VALUE_MAX_CHARS);
    let ok = param_filter("Plan", "IfcWall", parameter.as_str(), value.as_str());
    assert_eq!(ok.parameter.as_deref(), Some(parameter.as_str()));
    assert_eq!(ok.value.as_deref(), Some(value.as_str()));
}

#[test]
fn a_parameter_filter_matches_key_exactly_and_value_after_trim() {
    let walls = param_filter("Walls", "IfcWall", "FireRating", "2h");
    let with_text = element(
        Some("IfcWall"),
        vec![pset(
            "Pset_WallCommon",
            vec![("FireRating", BimValue::Text("2h".into()))],
        )],
    );
    assert!(walls.matches(&with_text));
    // The value text is trimmed before comparing.
    let with_padded_text = element(
        Some("IfcWall"),
        vec![pset(
            "Pset_WallCommon",
            vec![("FireRating", BimValue::Text("  2h  ".into()))],
        )],
    );
    assert!(walls.matches(&with_padded_text));
    // The parameter key is case-sensitive.
    let wrong_key_case = element(
        Some("IfcWall"),
        vec![pset(
            "Pset_WallCommon",
            vec![("firerating", BimValue::Text("2h".into()))],
        )],
    );
    assert!(!walls.matches(&wrong_key_case));
    // The value is case-sensitive.
    let wrong_value = element(
        Some("IfcWall"),
        vec![pset(
            "Pset_WallCommon",
            vec![("FireRating", BimValue::Text("2H".into()))],
        )],
    );
    assert!(!walls.matches(&wrong_value));
    // An element with no psets or no matching key does not match.
    assert!(!walls.matches(&element(Some("IfcWall"), Vec::new())));
    assert!(!walls.matches(&element(
        Some("IfcWall"),
        vec![pset(
            "Pset_WallCommon",
            vec![("Other", BimValue::Text("2h".into()))]
        )],
    )));
    // The category still has to match.
    assert!(!walls.matches(&element(
        Some("IfcDoor"),
        vec![pset(
            "Pset_WallCommon",
            vec![("FireRating", BimValue::Text("2h".into()))]
        )],
    )));
    // Any pset is searched, and the condition matches if at least one property
    // satisfies it.
    let second_set = element(
        Some("IfcWall"),
        vec![
            pset(
                "Pset_WallCommon",
                vec![("Other", BimValue::Text("x".into()))],
            ),
            pset(
                "Pset_Arch",
                vec![("FireRating", BimValue::Text("2h".into()))],
            ),
        ],
    );
    assert!(walls.matches(&second_set));
}

#[test]
fn a_parameter_filter_matches_integer_and_real_value_text() {
    let storeys = param_filter("Two storeys", "IfcBuilding", "Storeys", "2");
    assert!(storeys.matches(&element(
        Some("IfcBuilding"),
        vec![pset(
            "Pset_Building",
            vec![("Storeys", BimValue::Integer(2))]
        )],
    )));
    assert!(!storeys.matches(&element(
        Some("IfcBuilding"),
        vec![pset(
            "Pset_Building",
            vec![("Storeys", BimValue::Integer(3))]
        )],
    )));
    let area = param_filter("Area", "IfcSpace", "Area", "3.5");
    assert!(area.matches(&element(
        Some("IfcSpace"),
        vec![pset(
            "Pset_Space",
            vec![(
                "Area",
                BimValue::Real {
                    value: 3.5,
                    ifc_type: Some("IfcAreaMeasure".into()),
                    unit: Some("m2".into()),
                },
            )],
        )],
    )));
    assert!(!area.matches(&element(
        Some("IfcSpace"),
        vec![pset(
            "Pset_Space",
            vec![(
                "Area",
                BimValue::Real {
                    value: 3.25,
                    ifc_type: None,
                    unit: None,
                },
            )],
        )],
    )));
    // An integer and a real with the same shortest spelling both match "2".
    let two = param_filter("Two", "IfcSlab", "Count", "2");
    let real_two = element(
        Some("IfcSlab"),
        vec![pset(
            "Pset_Slab",
            vec![(
                "Count",
                BimValue::Real {
                    value: 2.0,
                    ifc_type: None,
                    unit: None,
                },
            )],
        )],
    );
    assert!(two.matches(&real_two));
    // A null value never matches.
    assert!(!two.matches(&element(
        Some("IfcSlab"),
        vec![pset("Pset_Slab", vec![("Count", BimValue::Null)])],
    )));
}

#[test]
fn a_wildcard_category_with_a_parameter_condition_still_requires_the_property() {
    let any_fire = param_filter("Any fire", "*", "FireRating", "2h");
    assert!(any_fire.matches(&element(
        Some("IfcDoor"),
        vec![pset(
            "Pset_Door",
            vec![("FireRating", BimValue::Text("2h".into()))]
        )],
    )));
    // The wildcard matches an element with no category, but the condition
    // still needs the property.
    assert!(any_fire.matches(&element(
        None,
        vec![pset(
            "Pset",
            vec![("FireRating", BimValue::Text("2h".into()))]
        )],
    )));
    assert!(!any_fire.matches(&element(Some("IfcDoor"), Vec::new())));
    assert!(!any_fire.matches(&element(None, Vec::new())));
}

#[test]
fn malformed_view_filter_rows_are_refused() {
    let mut db = empty_db();
    let next = table(vec![filter("Walls only", "IfcWall")]);
    db.apply_view_filters(next, TransactionId(1), "seed")
        .unwrap();
    let db_snapshot = snapshot(&db);
    let row = db_snapshot.tables.get(TableKind::ViewFilters).unwrap()[0].clone();

    let mut empty_table = snapshot(&db);
    empty_table.tables.set(TableKind::ViewFilters, Vec::new());
    let error = DrawingDatabase::from_snapshot(&empty_table).expect_err("empty table");
    assert!(
        format!("{error:?}").contains("tables/view-filters.json"),
        "{error:?}"
    );

    let mut extra = snapshot(&db);
    let mut bad_row = row.clone();
    bad_row
        .as_object_mut()
        .unwrap()
        .insert("extra".into(), serde_json::json!(1));
    extra.tables.set(TableKind::ViewFilters, vec![bad_row]);
    let error = DrawingDatabase::from_snapshot(&extra).expect_err("unknown field");
    assert!(
        format!("{error:?}").contains("tables/view-filters.json"),
        "{error:?}"
    );

    let good = serde_json::json!({ "name": "Plan", "category": "IfcWall" });
    for (label, bad) in [
        ("missing name", serde_json::json!({ "category": "IfcWall" })),
        ("missing category", serde_json::json!({ "name": "Plan" })),
        (
            "non-string name",
            serde_json::json!({ "name": 1, "category": "IfcWall" }),
        ),
        (
            "non-string category",
            serde_json::json!({ "name": "Plan", "category": null }),
        ),
        (
            "blank name",
            serde_json::json!({ "name": "", "category": "IfcWall" }),
        ),
        (
            "untrimmed name",
            serde_json::json!({ "name": " Plan", "category": "IfcWall" }),
        ),
        (
            "control character in name",
            serde_json::json!({ "name": "Pl\u{0007}an", "category": "IfcWall" }),
        ),
        (
            "over-long name",
            serde_json::json!({ "name": "x".repeat(65), "category": "IfcWall" }),
        ),
        (
            "blank category",
            serde_json::json!({ "name": "Plan", "category": "" }),
        ),
        (
            "untrimmed category",
            serde_json::json!({ "name": "Plan", "category": "IfcWall " }),
        ),
        (
            "control character in category",
            serde_json::json!({ "name": "Plan", "category": "Ifc\u{0007}Wall" }),
        ),
        (
            "over-long category",
            serde_json::json!({ "name": "Plan", "category": "c".repeat(65) }),
        ),
        (
            "row is not an object",
            serde_json::json!(["Plan", "IfcWall"]),
        ),
    ] {
        let mut bad_snapshot = snapshot(&db);
        bad_snapshot.tables.set(TableKind::ViewFilters, vec![bad]);
        let error = DrawingDatabase::from_snapshot(&bad_snapshot)
            .expect_err(&format!("{label} is refused"));
        assert!(
            format!("{error:?}").contains("tables/view-filters.json"),
            "{label}: {error:?}"
        );
    }

    for (label, rows) in [
        ("duplicate names", vec![good.clone(), good.clone()]),
        (
            "unsorted names",
            vec![
                serde_json::json!({ "name": "Zeta", "category": "*" }),
                good.clone(),
            ],
        ),
    ] {
        let mut bad_snapshot = snapshot(&db);
        bad_snapshot.tables.set(TableKind::ViewFilters, rows);
        let error = DrawingDatabase::from_snapshot(&bad_snapshot)
            .expect_err(&format!("{label} is refused"));
        assert!(
            format!("{error:?}").contains("tables/view-filters.json"),
            "{label}: {error:?}"
        );
    }
}
