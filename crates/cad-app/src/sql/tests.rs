use cad_db::{
    BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource, BimValue, DbEntity, DbObject,
    DrawingDatabase, DrawingDatabaseBuilder, Layer, Layout,
};
use cad_domain::{
    DatabaseId, DocumentId, EntityColor, EntityId, LayerId, LayoutId, ObjectId, Point3, Revision,
    SemanticGeometry, SpaceId,
};

use cad_domain::CadResult;

use super::ast::{ExprKind, Parameter, StatementKind};
use super::engine::execute_read;
use super::engine::SqlResult;
use super::{parse, split_statements, SqlParams, SqlSession, SqlValue};

fn test_state() -> crate::SessionState {
    crate::SessionState::new(DocumentId(7), crate::AppMode::Work)
}

pub(super) fn run(session: &mut SqlSession, sql: &str, params: &SqlParams) -> CadResult<SqlResult> {
    let state = test_state();
    session.execute(&state, sql, params)
}

pub(super) fn read(
    drawing: &DrawingDatabase,
    sql: &str,
    params: &SqlParams,
) -> CadResult<SqlResult> {
    let state = test_state();
    super::engine::execute_read(drawing, &state, sql, params)
}

fn point(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn entity(id: u128, geometry: SemanticGeometry) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: match geometry {
                SemanticGeometry::Line { .. } => "AcDbLine",
                SemanticGeometry::Circle { .. } => "AcDbCircle",
                _ => "AcDbEntity",
            }
            .to_string(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry,
        draw_order: id as i64,
    }
}

fn db_entity_on_layer(id: u128, layer: u128, geometry: SemanticGeometry) -> DbEntity {
    let mut entity = entity(id, geometry);
    entity.layer = LayerId(layer);
    entity
}

pub(super) fn database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(1),
            name: "Walls".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Layout1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder
        .insert_entity(entity(
            1,
            SemanticGeometry::Circle {
                center: point(0.0, 0.0, 0.0),
                normal: point(0.0, 0.0, 1.0),
                radius: 5.0,
            },
        ))
        .unwrap();
    builder
        .insert_entity(db_entity_on_layer(
            2,
            1,
            SemanticGeometry::Circle {
                center: point(20.0, 0.0, 0.0),
                normal: point(0.0, 0.0, 1.0),
                radius: 2.0,
            },
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            3,
            SemanticGeometry::Line {
                start: point(0.0, 0.0, 0.0),
                end: point(10.0, 0.0, 0.0),
            },
        ))
        .unwrap();
    builder.finish().unwrap()
}

#[test]
fn a_bulk_update_stages_every_circle_as_one_diff() {
    let drawing = database();
    let mut session = SqlSession::begin(DocumentId(7), &drawing);
    let result = run(
        &mut session,
        "UPDATE entities SET color = '#ff0000' WHERE type = 'circle'",
        &SqlParams::empty(),
    )
    .expect("the update stages");
    assert_eq!(result.rows_affected, 2);
    assert_eq!(result.affected_ids, vec![1, 2]);
    for id in [1u128, 2] {
        let state = session.scratch().entity_display_state(EntityId(id));
        assert_eq!(state.attributes.color, EntityColor::Explicit([255, 0, 0]));
    }
    let line = session.scratch().entity_display_state(EntityId(3));
    assert_eq!(line.attributes.color, EntityColor::ByLayer);
    // The staged rows are visible to a later SELECT in the same transaction.
    let read = run(
        &mut session,
        "SELECT id, color FROM entities WHERE type = 'circle' ORDER BY id",
        &SqlParams::empty(),
    )
    .expect("the staged rows are readable");
    assert_eq!(read.columns, ["id", "color"]);
    assert_eq!(read.rows.len(), 2);
    assert_eq!(read.rows[0][1], SqlValue::Text("#ff0000".to_string()));
    // The committed database is untouched until COMMIT.
    assert_eq!(
        drawing.entity_display_state(EntityId(1)).attributes.color,
        EntityColor::ByLayer
    );
    let diffs = session.diff();
    assert_eq!(diffs.len(), 2, "two display-state updates");
}

#[test]
fn delete_and_insert_are_one_statement_each() {
    let drawing = database();
    let mut session = SqlSession::begin(DocumentId(7), &drawing);
    let deleted = run(
        &mut session,
        "DELETE FROM entities WHERE type = 'line'",
        &SqlParams::empty(),
    )
    .expect("delete stages");
    assert_eq!(deleted.rows_affected, 1);
    assert!(session.scratch().entity(EntityId(3)).is_none());
    let inserted = run(
        &mut session,
        "INSERT INTO entities (type, layer, center_x, center_y, radius) \
             VALUES ('circle', '0', 3, 4, 1.5)",
        &SqlParams::empty(),
    )
    .expect("insert stages");
    assert_eq!(inserted.rows_affected, 1);
    let id = EntityId(inserted.affected_ids[0] as u128);
    match &session
        .scratch()
        .entity(id)
        .expect("the row exists")
        .geometry
    {
        SemanticGeometry::Circle { center, radius, .. } => {
            assert_eq!(*center, point(3.0, 4.0, 0.0));
            assert_eq!(*radius, 1.5);
        }
        other => panic!("unexpected geometry {other:?}"),
    }
    let diffs = session.diff();
    assert_eq!(diffs.len(), 2, "one delete and one insert");
}

#[test]
fn rollback_by_dropping_the_session_leaves_nothing() {
    let drawing = database();
    let mut session = SqlSession::begin(DocumentId(7), &drawing);
    run(&mut session, "DELETE FROM entities", &SqlParams::empty()).expect("delete stages");
    assert_eq!(session.scratch().entities().count(), 0);
    drop(session);
    assert_eq!(drawing.entities().count(), 3);
}

#[test]
fn select_reads_without_a_transaction() {
    let drawing = database();
    let result = read(
        &drawing,
        "SELECT COUNT(*) FROM entities",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(result.columns, ["count"]);
    assert_eq!(result.rows, vec![vec![SqlValue::Integer(3)]]);
}

#[test]
fn a_semicolon_inside_a_string_is_not_a_statement_split() {
    let statements = split_statements("UPDATE entities SET text = 'a;b'; SELECT * FROM entities")
        .expect("splits");
    assert_eq!(statements.len(), 2);
    assert_eq!(statements[0], "UPDATE entities SET text = 'a;b'");
}

#[test]
fn read_only_tables_refuse_writes_and_unknown_columns_refuse() {
    let drawing = database();
    let mut session = SqlSession::begin(DocumentId(7), &drawing);
    let error = run(
        &mut session,
        "UPDATE layers SET color = '#000000'",
        &SqlParams::empty(),
    )
    .expect_err("layers are read-only");
    assert!(error.to_string().contains("sql.schema.read_only_table"));
    let error = run(
        &mut session,
        "SELECT nope FROM entities",
        &SqlParams::empty(),
    )
    .expect_err("unknown column");
    assert!(error.to_string().contains("sql.schema.unknown_column"));
}

#[test]
fn parser_rejects_trailing_tokens_and_bad_limits() {
    assert!(parse("SELECT * FROM entities WHERE").is_err());
    assert!(parse("SELECT * FROM entities LIMIT").is_err());
    assert!(parse("UPDATE entities SET id = 4").is_ok());
}

#[test]
fn join_group_by_having_and_alias_order_work() {
    let drawing = database();
    let joined = read(
        &drawing,
        "SELECT e.type AS kind, l.name AS layer_name \
         FROM entities e JOIN layers l ON e.layer = l.name \
         ORDER BY kind, layer_name",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(joined.columns, ["kind", "layer_name"]);
    assert_eq!(joined.rows.len(), 3);
    assert_eq!(
        joined.rows[0],
        vec![SqlValue::Text("circle".into()), SqlValue::Text("0".into())]
    );
    assert_eq!(
        joined.rows[1],
        vec![
            SqlValue::Text("circle".into()),
            SqlValue::Text("Walls".into())
        ]
    );
    let grouped = read(
        &drawing,
        "SELECT type, COUNT(*) AS n FROM entities GROUP BY type HAVING COUNT(*) >= 1 ORDER BY n DESC, type",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(grouped.columns, ["type", "n"]);
    assert_eq!(grouped.rows.len(), 2);
    assert_eq!(grouped.rows[0][0], SqlValue::Text("circle".into()));
    assert_eq!(grouped.rows[0][1], SqlValue::Integer(2));
    assert_eq!(grouped.rows[1][0], SqlValue::Text("line".into()));
    assert_eq!(grouped.rows[1][1], SqlValue::Integer(1));
    let alias_grouped = read(
        &drawing,
        "SELECT type AS kind, COUNT(*) AS n FROM entities GROUP BY kind HAVING n > 0 ORDER BY kind",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(alias_grouped.columns, ["kind", "n"]);
    assert_eq!(alias_grouped.rows.len(), 2);
    let limited = read(
        &drawing,
        "SELECT id FROM entities ORDER BY id DESC LIMIT 1 OFFSET 1",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(limited.rows, vec![vec![SqlValue::Integer(2)]]);
}

#[test]
fn a_limited_plain_scan_stops_early_and_reports_the_returned_rows() {
    let drawing = database();
    let limited = read(
        &drawing,
        "SELECT id FROM entities LIMIT 2",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(
        limited.rows,
        vec![vec![SqlValue::Integer(1)], vec![SqlValue::Integer(2)]]
    );
    assert_eq!(limited.message, "2 row(s)");

    let offset = read(
        &drawing,
        "SELECT id FROM entities LIMIT 1 OFFSET 1",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(offset.rows, vec![vec![SqlValue::Integer(2)]]);
    assert_eq!(offset.message, "1 row(s)");
}

#[test]
fn the_position_aligned_entity_projection_matches_the_named_row() {
    let drawing = database();
    let rows = super::tables::entity_scan_rows(&drawing, usize::MAX, None, false);
    assert_eq!(rows.len(), 3);
    for (row, id) in rows.iter().zip([1u128, 2, 3]) {
        let entity = drawing.entity(EntityId(id)).unwrap();
        let attributes = drawing.entity_render_attributes(EntityId(id));
        let named = super::tables::entity_row(&drawing, entity, &attributes);
        for (index, column) in super::catalog::ENTITIES.columns.iter().enumerate() {
            assert_eq!(
                row[index],
                named.get(column.name).cloned().unwrap_or(SqlValue::Null),
                "column {}",
                column.name
            );
        }
    }
}

#[test]
fn a_masked_entity_projection_leaves_unread_columns_null() {
    let drawing = database();
    let mut mask = vec![false; super::catalog::ENTITIES.columns.len()];
    let id = super::catalog::ENTITIES.column_index("id").unwrap();
    let layer = super::catalog::ENTITIES.column_index("layer").unwrap();
    let color = super::catalog::ENTITIES.column_index("color").unwrap();
    mask[id] = true;
    mask[layer] = true;
    let rows = super::tables::entity_scan_rows(&drawing, 1, Some(&mask), false);
    assert_eq!(rows[0][id], SqlValue::Integer(1));
    assert_eq!(rows[0][layer], SqlValue::Text("0".into()));
    // The row stops at the highest selected column; the executor reads a
    // missing slot as NULL, so the unread colour is not materialised.
    assert_eq!(
        rows[0].get(color).cloned().unwrap_or(SqlValue::Null),
        SqlValue::Null
    );
}

#[test]
fn a_filtered_limit_scan_reports_the_returned_rows() {
    let drawing = database();
    let filtered = read(
        &drawing,
        "SELECT id FROM entities WHERE type = 'circle' LIMIT 1",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(filtered.rows.len(), 1);
    assert_eq!(filtered.message, "1 row(s)");
}

#[test]
fn a_streamed_filter_respects_offset_and_projects_after_matching() {
    let drawing = database();
    let result = read(
        &drawing,
        "SELECT id FROM entities WHERE type = 'circle' LIMIT 1 OFFSET 1",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(result.rows, vec![vec![SqlValue::Integer(2)]]);
    assert_eq!(result.message, "1 row(s)");
}

#[test]
fn order_by_id_uses_the_database_order_for_limits() {
    let drawing = database();
    let ascending = read(
        &drawing,
        "SELECT id FROM entities ORDER BY id LIMIT 2 OFFSET 1",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(
        ascending.rows,
        vec![vec![SqlValue::Integer(2)], vec![SqlValue::Integer(3)]]
    );
    assert_eq!(ascending.message, "2 row(s)");

    let descending = read(
        &drawing,
        "SELECT id FROM entities ORDER BY id DESC LIMIT 2",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(
        descending.rows,
        vec![vec![SqlValue::Integer(3)], vec![SqlValue::Integer(2)]]
    );
    assert_eq!(descending.message, "2 row(s)");

    // The order key need not be projected: the scan order is still the id order.
    let unprojected = read(
        &drawing,
        "SELECT type FROM entities ORDER BY id DESC LIMIT 1",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(unprojected.rows, vec![vec![SqlValue::Text("line".into())]]);
}

#[test]
fn a_filtered_id_order_streams_in_database_order() {
    let drawing = database();
    let result = read(
        &drawing,
        "SELECT id FROM entities WHERE type = 'circle' ORDER BY id DESC LIMIT 1",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(result.rows, vec![vec![SqlValue::Integer(2)]]);
    assert_eq!(result.message, "1 row(s)");
}

#[test]
fn parameters_are_bound_by_name_and_position() {
    let drawing = database();
    let mut session = SqlSession::begin(DocumentId(7), &drawing);
    let mut params = SqlParams::default();
    params.positional.push(SqlValue::Integer(2));
    params.named.insert("radius".into(), SqlValue::Real(9.0));
    let updated = run(
        &mut session,
        "UPDATE entities SET radius = :radius WHERE id = ?",
        &params,
    )
    .expect("parameter update stages");
    assert_eq!(updated.rows_affected, 1);
    let state = session.scratch().entity(EntityId(2)).unwrap();
    match &state.geometry {
        SemanticGeometry::Circle { radius, .. } => assert_eq!(*radius, 9.0),
        other => panic!("unexpected geometry {other:?}"),
    }
    let missing = run(
        &mut session,
        "SELECT * FROM entities WHERE id = :missing",
        &params,
    )
    .expect_err("missing parameter is refused");
    assert!(missing.to_string().contains("sql.parameter.missing"));
}

#[test]
fn sqlite_affinity_compares_a_numeric_id_with_text() {
    let drawing = database();
    let result = read(
        &drawing,
        "SELECT id FROM entities WHERE id = '1'",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(result.rows, vec![vec![SqlValue::Integer(1)]]);
    let text = read(&drawing, "SELECT '01' = '1', '01' = 1", &SqlParams::empty()).unwrap();
    assert_eq!(
        text.rows,
        vec![vec![SqlValue::Bool(false), SqlValue::Bool(true)]]
    );
}

#[test]
fn quoted_identifiers_and_expressions_keep_their_spelling() {
    let drawing = database();
    let result = read(
        &drawing,
        "SELECT \"id\", id + 1 AS next FROM entities WHERE id < 2",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(result.columns, ["id", "next"]);
    assert_eq!(
        result.rows,
        vec![vec![SqlValue::Integer(1), SqlValue::Integer(2)]]
    );
}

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
