//! Contract tests for the desktop SQL console's exact statements.
//!
//! These live beside `tests.rs` so the main SQL suite stays under the code-size
//! gate; the shared drawing/read/run helpers stay in the parent module.

use cad_domain::{DocumentId, EntityId, SemanticGeometry};

use super::tests::{database, read, run};
use super::{SqlParams, SqlSession, SqlStatus, SqlValue};

#[test]
fn the_sql_console_catalog_and_cell_update_statements_work() {
    // These are the exact statements `desktop-ui`'s table browser and editable
    // grid build. Quoted identifiers, named bindings and the staged UPDATE are
    // part of the console contract, not an implementation detail.
    let drawing = database();
    let tables = read(
        &drawing,
        "SELECT name, domain, writable, columns FROM sql_tables ORDER BY name",
        &SqlParams::empty(),
    )
    .unwrap();
    assert_eq!(tables.columns, ["name", "domain", "writable", "columns"]);
    assert!(tables
        .rows
        .iter()
        .any(|row| row[0] == SqlValue::Text("entities".into())));

    let mut table_param = SqlParams::default();
    table_param
        .positional
        .push(SqlValue::Text("entities".into()));
    let columns = read(
        &drawing,
        "SELECT \"column\", type, nullable, update, insert, generated, primary_key \
         FROM sql_columns WHERE table_name = ? ORDER BY \"column\"",
        &table_param,
    )
    .unwrap();
    assert!(columns
        .rows
        .iter()
        .any(|row| { row[0] == SqlValue::Text("id".into()) && row[6] == SqlValue::Bool(true) }));

    let mut session = SqlSession::begin(DocumentId(7), &drawing);
    let mut update = SqlParams::default();
    update
        .named
        .insert("value".into(), SqlValue::Text("#ff0000".into()));
    update.named.insert("key".into(), SqlValue::Integer(1));
    let staged = run(
        &mut session,
        "UPDATE \"entities\" SET \"color\" = :value WHERE \"id\" = :key",
        &update,
    )
    .expect("the console's cell update stages");
    assert_eq!(staged.status, SqlStatus::Staged);
    assert_eq!(staged.rows_affected, 1);
    let refreshed = run(
        &mut session,
        "SELECT color FROM entities WHERE id = 1",
        &SqlParams::empty(),
    )
    .expect("the staged row is visible to the refresh SELECT");
    assert_eq!(refreshed.rows, vec![vec![SqlValue::Text("#ff0000".into())]]);
}

#[test]
fn update_positional_parameters_follow_set_then_where() {
    // The editable grid uses named bindings, but the engine must still number
    // `?` in the order the statement writes them: SET value first, then WHERE.
    let drawing = database();
    let mut session = SqlSession::begin(DocumentId(7), &drawing);
    let mut params = SqlParams::default();
    params.positional.push(SqlValue::Real(9.0));
    params.positional.push(SqlValue::Integer(2));
    let staged = run(
        &mut session,
        "UPDATE entities SET radius = ? WHERE id = ?",
        &params,
    )
    .expect("positional update stages");
    assert_eq!(staged.rows_affected, 1);
    let entity = session.scratch().entity(EntityId(2)).unwrap();
    match &entity.geometry {
        SemanticGeometry::Circle { radius, .. } => assert_eq!(*radius, 9.0),
        other => panic!("unexpected geometry {other:?}"),
    }
}
