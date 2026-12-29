
#[test]
fn cross_and_left_join_shapes_are_supported() {
    let drawing = database();
    let cross = read(
        &drawing,
        "SELECT COUNT(*) FROM entities CROSS JOIN layers",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(cross.rows, vec![vec![SqlValue::Integer(6)]]);
    let left = read(
        &drawing,
        "SELECT e.id, l.name FROM entities e LEFT JOIN layers l ON e.layer = l.name AND e.id > 99",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(left.rows.len(), 3);
    assert!(left.rows.iter().all(|row| row[1].is_null()));
}

#[test]
fn describe_and_explain_are_read_only_answers() {
    let drawing = database();
    let described = read(&drawing, "DESCRIBE entities", &SqlParams::empty()).unwrap();
    assert!(described.columns.contains(&"name".to_string()));
    assert!(described
        .rows
        .iter()
        .any(|row| row[0] == SqlValue::Text("type".into())));
    let plan = read(
        &drawing,
        "EXPLAIN QUERY PLAN SELECT type, COUNT(*) FROM entities GROUP BY type",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(plan.columns, ["plan"]);
    assert!(plan
        .rows
        .iter()
        .any(|row| row[0] == SqlValue::Text("GROUP BY 1 expression(s)".into())));
}

#[test]
fn distinct_like_case_and_cast_work() {
    let drawing = database();
    let distinct = read(
        &drawing,
        "SELECT DISTINCT type FROM entities ORDER BY type",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(distinct.rows.len(), 2);
    let filtered = read(
        &drawing,
        "SELECT id FROM entities WHERE type LIKE 'ci%' AND CASE WHEN id > 1 THEN 1 ELSE 0 END = 1",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(filtered.rows, vec![vec![SqlValue::Integer(2)]]);
    let cast = read(
        &drawing,
        "SELECT CAST('12' AS INTEGER) + 1",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(cast.rows, vec![vec![SqlValue::Integer(13)]]);
}

#[test]
fn ambiguous_and_stray_group_columns_are_refused() {
    let drawing = database();
    let ambiguous = read(
        &drawing,
        "SELECT id FROM entities e JOIN layers l ON e.layer = l.name",
        &SqlParams::empty(),
    )
    .expect_err("both sources have an id");
    assert!(ambiguous
        .to_string()
        .contains("sql.schema.ambiguous_column"));
    let stray = read(
        &drawing,
        "SELECT id, COUNT(*) FROM entities GROUP BY type",
        &SqlParams::empty(),
    )
    .expect_err("id is not grouped");
    assert!(stray.to_string().contains("not in GROUP BY"));
}

#[test]
fn missing_parameter_is_refused_even_when_no_row_matches() {
    let drawing = database();
    let error = read(
        &drawing,
        "SELECT * FROM entities WHERE id = :missing AND id > 1000",
        &SqlParams::empty(),
    )
    .expect_err("the parameter is missing");
    assert!(error.to_string().contains("sql.parameter.missing"));
}

#[test]
fn ast_nodes_carry_spans_and_parameters() {
    let statement = parse("SELECT id FROM entities WHERE id = ?").unwrap();
    assert!(statement.span.end > statement.span.start);
    let StatementKind::Query(query) = statement.kind else {
        panic!("expected a query");
    };
    let filter = query.filter.expect("filter");
    assert!(filter.span.end > filter.span.start);
    let ExprKind::Binary { right, .. } = filter.kind else {
        panic!("expected binary");
    };
    match right.kind {
        ExprKind::Parameter(parameter) => {
            assert_eq!(
                parameter,
                Parameter::Positional {
                    index: None,
                    span: parameter.span()
                }
            );
        }
        other => panic!("unexpected node {other:?}"),
    }
}

#[test]
fn commit_is_one_revision_one_undo_step_and_never_a_file_save() {
    let mut controller = crate::host::HostController::with_demo_document([800.0, 600.0])
        .expect("the demo document opens");
    let database = controller.drawing().expect("a document").id().0;
    let before = controller.drawing().expect("a document").revision().0;
    let staged = controller
        .plugin_sql(
            Some(database),
            "UPDATE entities SET color = '#00ff00'",
            &SqlParams::empty(),
        )
        .expect("the update stages");
    assert_eq!(staged.results[0].status, super::SqlStatus::Staged);
    assert_eq!(
        controller.drawing().expect("a document").revision().0,
        before
    );
    let committed = controller
        .plugin_sql(Some(database), "COMMIT", &SqlParams::empty())
        .expect("the transaction commits");
    assert_eq!(committed.results[0].status, super::SqlStatus::Committed);
    assert_eq!(
        controller.drawing().expect("a document").revision().0,
        before + 1,
        "one commit is exactly one revision"
    );
    assert!(
        controller
            .application
            .history
            .values()
            .any(|history| history.can_undo()),
        "the commit is one undo step"
    );
}

#[test]
fn domain_tables_are_discoverable_and_read_only() {
    let drawing = database();
    let tables = read(
        &drawing,
        "SELECT name, domain, writable FROM sql_tables ORDER BY name",
        &SqlParams::empty(),
    )
    .unwrap();
    let names: Vec<String> = tables
        .rows
        .iter()
        .map(|row| match &row[0] {
            SqlValue::Text(name) => name.clone(),
            other => panic!("unexpected name {other:?}"),
        })
        .collect();
    for expected in [
        "bim_elements",
        "bim_definitions",
        "bim_relations",
        "constraints",
        "drawing_bom",
        "entities",
        "features",
        "groups",
        "guides",
        "materials",
        "mates",
        "named_views",
        "params",
        "scenes",
        "sections",
        "weldment_members",
    ] {
        assert!(names.contains(&expected.to_string()), "missing {expected}");
    }
    let cross_domain = read(
        &drawing,
        "SELECT COUNT(*) FROM entities e LEFT JOIN bim_elements b ON e.id = b.entity",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(cross_domain.rows, vec![vec![SqlValue::Integer(3)]]);
    let columns = read(
        &drawing,
        "SELECT column, primary_key FROM sql_columns \
         WHERE table_name = 'entities' AND primary_key = TRUE",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(
        columns.rows,
        vec![vec![SqlValue::Text("id".into()), SqlValue::Bool(true)]]
    );
    for table in [
        "bim_elements",
        "bim_definitions",
        "bim_relations",
        "params",
        "materials",
        "scenes",
        "groups",
        "named_views",
        "guides",
        "sections",
        "constraints",
        "mates",
        "features",
        "drawing_bom",
        "weldment_members",
        "weldment_caps",
        "weldment_gussets",
        "weldment_welds",
        "weld_profiles",
        "weld_symbols",
    ] {
        let count = read(
            &drawing,
            &format!("SELECT COUNT(*) FROM {table}"),
            &SqlParams::empty(),
        )
        .unwrap();
        assert_eq!(count.rows, vec![vec![SqlValue::Integer(0)]], "{table}");
    }
    let mut transaction = SqlSession::begin(DocumentId(7), &drawing);
    let error = run(
        &mut transaction,
        "UPDATE bim_elements SET name = 'x'",
        &SqlParams::empty(),
    )
    .expect_err("domain tables are read-only");
    assert!(error.to_string().contains("sql.schema.read_only_table"));
    let described = read(&drawing, "DESCRIBE bim_elements", &SqlParams::empty()).unwrap();
    assert!(described
        .rows
        .iter()
        .any(|row| row[0] == SqlValue::Text("psets".into())));
}

#[test]
fn bim_rows_are_projected_from_the_document() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(entity(
            1,
            SemanticGeometry::Circle {
                center: point(0.0, 0.0, 0.0),
                normal: point(0.0, 0.0, 1.0),
                radius: 1.0,
            },
        ))
        .unwrap();
    builder
        .set_entity_bim(
            EntityId(1),
            BimElement {
                category: Some("IfcWall".into()),
                name: Some("Wall 1".into()),
                source: BimSource {
                    connector: "ifc".into(),
                    document_id: Some("doc".into()),
                    id: Some("wall-1".into()),
                    native_id: None,
                },
                level: None,
                element_type: None,
                material: None,
                psets: vec![BimPropertySet {
                    name: "Pset_WallCommon".into(),
                    properties: vec![BimProperty {
                        name: "IsExternal".into(),
                        value: BimValue::Bool(true),
                    }],
                }],
                evidence: BimEvidence::Declared,
            },
        )
        .unwrap();
    let drawing = builder.finish().unwrap();
    let rows = read(
        &drawing,
        "SELECT entity, category, connector, evidence, psets FROM bim_elements",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(rows.rows.len(), 1);
    assert_eq!(rows.rows[0][0], SqlValue::Integer(1));
    assert_eq!(rows.rows[0][1], SqlValue::Text("IfcWall".into()));
    assert_eq!(rows.rows[0][2], SqlValue::Text("ifc".into()));
    assert_eq!(rows.rows[0][3], SqlValue::Text("declared".into()));
    match &rows.rows[0][4] {
        SqlValue::Text(psets) => assert!(psets.contains("IsExternal")),
        other => panic!("unexpected psets {other:?}"),
    }
}

#[test]
fn show_databases_and_tables_report_the_open_database_and_catalog() {
    let drawing = database();
    let databases = read(&drawing, "SHOW DATABASES", &SqlParams::empty()).unwrap();
    assert_eq!(databases.columns, ["id", "document", "revision"]);
    assert_eq!(databases.rows.len(), 1);
    assert_eq!(databases.rows[0][0], SqlValue::Text("1".into()));
    assert_eq!(databases.rows[0][1], SqlValue::Text("7".into()));
    assert_eq!(
        databases.rows[0][2],
        SqlValue::Integer(drawing.revision().0 as i64)
    );

    let tables = read(&drawing, "SHOW TABLES", &SqlParams::empty()).unwrap();
    assert_eq!(tables.columns, ["name", "domain", "writable", "columns"]);
    for expected in ["entities", "entity_bounds", "drawing_bounds", "sql_tables"] {
        assert!(
            tables
                .rows
                .iter()
                .any(|row| row[0] == SqlValue::Text(expected.to_string())),
            "missing {expected}"
        );
    }
}

#[test]
fn entity_bounds_joins_entities_by_foreign_key() {
    let drawing = database();
    let rows = read(
        &drawing,
        "SELECT e.id, b.bounded, b.min_x, b.max_x \
         FROM entities e JOIN entity_bounds b ON e.id = b.entity ORDER BY e.id",
        &SqlParams::empty(),
    )
    .unwrap();
    // Curved geometry uses the shared conservative transform scale (the
    // Frobenius norm, sqrt(3) for identity), exactly like `drawing_bounds`.
    let root3 = 3.0f64.sqrt();
    assert_eq!(
        rows.rows,
        vec![
            vec![
                SqlValue::Integer(1),
                SqlValue::Bool(true),
                SqlValue::Real(-5.0 * root3),
                SqlValue::Real(5.0 * root3),
            ],
            vec![
                SqlValue::Integer(2),
                SqlValue::Bool(true),
                SqlValue::Real(20.0 - 2.0 * root3),
                SqlValue::Real(20.0 + 2.0 * root3),
            ],
            vec![
                SqlValue::Integer(3),
                SqlValue::Bool(true),
                SqlValue::Real(0.0),
                SqlValue::Real(10.0),
            ],
        ]
    );
}

#[test]
fn drawing_bounds_reports_the_revision_tagged_cache() {
    let drawing = database();
    let first = read(
        &drawing,
        "SELECT bounded, cached, revision FROM drawing_bounds",
        &SqlParams::empty(),
    )
    .unwrap();
    // The first read scans the model space; the identical read then hits the
    // revision-tagged memo without touching geometry.
    assert_eq!(
        first.rows,
        vec![vec![
            SqlValue::Bool(true),
            SqlValue::Bool(false),
            SqlValue::Integer(drawing.revision().0 as i64),
        ]]
    );
    let second = read(
        &drawing,
        "SELECT bounded, cached, revision FROM drawing_bounds",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(
        second.rows,
        vec![vec![
            SqlValue::Bool(true),
            SqlValue::Bool(true),
            SqlValue::Integer(drawing.revision().0 as i64),
        ]]
    );
}
