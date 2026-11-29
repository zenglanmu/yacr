#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_real_is_compared_with_an_integer() {
    let db = database_with(
        0,
        vec![
            (
                1,
                element(
                    "real-two",
                    None,
                    None,
                    None,
                    None,
                    None,
                    vec![property_set("Pset_Q", vec![("Count", real(2.0))])],
                ),
            ),
            (
                2,
                element(
                    "int-two",
                    None,
                    None,
                    None,
                    None,
                    None,
                    vec![property_set(
                        "Pset_Q",
                        vec![("Count", BimValue::Integer(2))],
                    )],
                ),
            ),
            (
                3,
                element(
                    "real-fraction",
                    None,
                    None,
                    None,
                    None,
                    None,
                    vec![property_set("Pset_Q", vec![("Count", real(2.5))])],
                ),
            ),
        ],
    );
    let index = BimIndex::build(&db);

    let integer_two = BimFilter {
        property: Some(BimPropertyFilter::new(
            "Pset_Q",
            "Count",
            BimPropertyOp::Eq,
            BimScalar::Integer(2),
        )),
        ..BimFilter::default()
    };
    assert_eq!(
        row_keys(&index.rows(&integer_two).expect("rows")),
        keys_of(&["real-two", "int-two"])
    );

    let real_two = BimFilter {
        property: Some(BimPropertyFilter::new(
            "Pset_Q",
            "Count",
            BimPropertyOp::Eq,
            BimScalar::real(2.0),
        )),
        ..BimFilter::default()
    };
    assert_eq!(
        row_keys(&index.rows(&real_two).expect("rows")),
        keys_of(&["real-two", "int-two"])
    );

    let integer_three = BimFilter {
        property: Some(BimPropertyFilter::new(
            "Pset_Q",
            "Count",
            BimPropertyOp::Eq,
            BimScalar::Integer(3),
        )),
        ..BimFilter::default()
    };
    assert!(index.rows(&integer_three).expect("rows").is_empty());

    let not_two = BimFilter {
        property: Some(BimPropertyFilter::new(
            "Pset_Q",
            "Count",
            BimPropertyOp::Ne,
            BimScalar::Integer(2),
        )),
        ..BimFilter::default()
    };
    assert_eq!(
        row_keys(&index.rows(&not_two).expect("rows")),
        keys_of(&["real-fraction"])
    );
}
#[test]
pub(crate) fn level_filter_accepts_definition_id_or_display_name() {
    let db = database_with(
        0,
        vec![
            (1, wall("wall-l1", "Wall L1", LEVEL_1)),
            (2, wall("wall-l2", "Wall L2", LEVEL_2)),
        ],
    );
    let index = BimIndex::build(&db);

    let by_id = BimFilter {
        levels: vec![LEVEL_1.to_string()],
        ..BimFilter::default()
    };
    let by_name = BimFilter {
        levels: vec!["Level 1".to_string()],
        ..BimFilter::default()
    };
    let by_folded_name = BimFilter {
        levels: vec!["level 1".to_string()],
        ..BimFilter::default()
    };

    let expected = keys_of(&["wall-l1"]);
    assert_eq!(row_keys(&index.rows(&by_id).expect("rows")), expected);
    assert_eq!(row_keys(&index.rows(&by_name).expect("rows")), expected);
    assert_eq!(
        row_keys(&index.rows(&by_folded_name).expect("rows")),
        expected
    );
}

// -------------------------------------------------------------------- stats ---
#[test]
pub(crate) fn summary_counts_each_source_element_once() {
    let db = database_with(
        0,
        vec![
            (1, wall("wall-1", "Wall", LEVEL_1)),
            (2, wall("wall-1", "Wall", LEVEL_1)),
            (3, wall("wall-1", "Wall", LEVEL_1)),
            (
                4,
                element(
                    "slab-1",
                    Some("IfcSlab"),
                    Some("Slab"),
                    Some(LEVEL_2),
                    None,
                    None,
                    Vec::new(),
                ),
            ),
        ],
    );
    let index = BimIndex::build(&db);
    let summary = index.summary(&BimFilter::default()).expect("summary");

    assert_eq!(summary.total, 2);
    assert_eq!(
        summary.by_category,
        vec![
            BimFacetCount {
                key: "ifcslab".to_string(),
                name: "IfcSlab".to_string(),
                count: 1,
            },
            BimFacetCount {
                key: "ifcwall".to_string(),
                name: "IfcWall".to_string(),
                count: 1,
            },
        ]
    );
    assert_eq!(
        summary.by_level,
        vec![
            BimFacetCount {
                key: LEVEL_1.to_string(),
                name: "Level 1".to_string(),
                count: 1,
            },
            BimFacetCount {
                key: LEVEL_2.to_string(),
                name: "Level 2".to_string(),
                count: 1,
            },
        ]
    );

    let rows = index.rows(&BimFilter::default()).expect("rows");
    let wall = rows
        .iter()
        .find(|row| row.object == key("wall-1"))
        .expect("wall row");
    assert_eq!(wall.entity_ids, vec![EntityId(1), EntityId(2), EntityId(3)]);
}

// ---------------------------------------------------------------- lifecycle ---
#[test]
pub(crate) fn an_empty_database_returns_an_empty_page() {
    let db = DrawingDatabaseBuilder::new(DatabaseId(1))
        .finish()
        .expect("database");
    let service = QueryService::new();

    let page = service
        .bim_query(&db, &BimFilter::default(), request())
        .expect("page");
    assert_eq!(page.total, 0);
    assert!(page.rows.is_empty());

    let summary = service
        .bim_summary(&db, &BimFilter::default(), request())
        .expect("summary page");
    assert_eq!(summary.total, 1);
    assert_eq!(summary.rows.len(), 1);
    assert_eq!(summary.rows[0].total, 0);
    assert!(summary.rows[0].by_category.is_empty());
}
#[test]
pub(crate) fn the_index_is_rebuilt_when_the_revision_changes() {
    let first = database_with(0, vec![(1, wall("wall-1", "Wall", LEVEL_1))]);
    let service = QueryService::new();
    let page = service
        .bim_query(&first, &BimFilter::default(), request())
        .expect("first page");
    assert_eq!(page.total, 1);
    assert_eq!(page.request.revision, Revision(0));

    let second = database_with(
        7,
        vec![
            (1, wall("wall-1", "Wall", LEVEL_1)),
            (2, wall("wall-2", "Wall 2", LEVEL_2)),
        ],
    );
    assert_eq!(
        BimIndex::build(&second).built_at(),
        (DatabaseId(1), Revision(7))
    );

    // Same DatabaseId, new revision: the cached revision-0 index must not be
    // reused.
    let page = service
        .bim_query(&second, &BimFilter::default(), request())
        .expect("second page");
    assert_eq!(page.total, 2);
    assert_eq!(page.request.revision, Revision(7));
    assert_eq!(row_keys(&page.rows), keys_of(&["wall-1", "wall-2"]));
}

// -------------------------------------------------------------- guard rails ---
#[test]
pub(crate) fn a_filter_over_64_terms_is_an_explicit_error() {
    let db = database_with(0, Vec::new());
    let service = QueryService::new();

    let mut filter = BimFilter {
        categories: (0..=BIM_MAX_FILTER_TERMS)
            .map(|index| format!("category-{index}"))
            .collect(),
        ..BimFilter::default()
    };
    assert_eq!(filter.term_count(), BIM_MAX_FILTER_TERMS + 1);

    let error = service
        .bim_query(&db, &filter, request())
        .expect_err("over budget");
    match error {
        CadError::InvalidInput(detail) => {
            assert!(
                detail.starts_with(BIM_FILTER_TOO_MANY_TERMS),
                "detail must carry the stable marker: {detail}"
            );
        }
        other => panic!("expected an explicit InvalidInput, got {other:?}"),
    }

    // Exactly the budget is accepted (nothing is truncated).
    filter.categories.truncate(BIM_MAX_FILTER_TERMS);
    assert_eq!(filter.term_count(), BIM_MAX_FILTER_TERMS);
    let page = service
        .bim_query(&db, &filter, request())
        .expect("at budget");
    assert_eq!(page.total, 0);
}
#[test]
pub(crate) fn rows_are_deterministically_ordered() {
    let rows = vec![
        (9, wall("z9", "Beta", LEVEL_1)),
        (3, wall("a1", "Beta", LEVEL_1)),
        (
            7,
            element(
                "s3",
                Some("IfcSlab"),
                Some("A slab"),
                Some(LEVEL_1),
                None,
                None,
                Vec::new(),
            ),
        ),
        (1, wall("a2", "Beta", LEVEL_1)),
        (5, wall("k5", "Alpha", LEVEL_1)),
    ];

    let mut reversed = rows.clone();
    reversed.reverse();
    let forward = BimIndex::build(&database_with(0, rows));
    let backward = BimIndex::build(&database_with(0, reversed));

    let forward_rows = forward.rows(&BimFilter::default()).expect("rows");
    let backward_rows = backward.rows(&BimFilter::default()).expect("rows");
    assert_eq!(forward_rows, backward_rows);

    let order: Vec<(Option<&str>, Option<&str>, String)> = forward_rows
        .iter()
        .map(|row| {
            let source_id = match &row.object {
                BimKey::Source { id, .. } => id.clone(),
                BimKey::Entity(entity) => entity.0.to_string(),
            };
            (row.category.as_deref(), row.name.as_deref(), source_id)
        })
        .collect();
    assert_eq!(
        order,
        vec![
            (Some("IfcSlab"), Some("A slab"), "s3".to_string()),
            (Some("IfcWall"), Some("Alpha"), "k5".to_string()),
            (Some("IfcWall"), Some("Beta"), "a1".to_string()),
            (Some("IfcWall"), Some("Beta"), "a2".to_string()),
            (Some("IfcWall"), Some("Beta"), "z9".to_string()),
        ]
    );
}
