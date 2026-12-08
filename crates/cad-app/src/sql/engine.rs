//! The `yacr-sql` executor and in-memory transaction.
//!
//! Reads execute a [`binder::BoundQuery`] over the committed drawing or the
//! session's scratch clone. Writes mutate the scratch clone; `COMMIT` in the
//! host diffs scratch against the base and replays that diff through one real
//! `DrawingTransaction` (one revision, one undo step). See ADR 0117.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use cad_db::{DbEntity, DrawingDatabase, EntityDisplayState};
use cad_domain::{
    CadError, CadResult, DocumentId, EntityId, LayerId, Point3, Revision, SemanticGeometry,
    SpaceId, StyleId, TransactionId,
};

use super::ast::{
    BinaryOp, Delete, ExprKind, Insert, JoinKind, Literal, Query, ShowTarget, ShowWhat, Statement,
    StatementKind, TypeName, UnaryOp, Update,
};
use super::binder::{
    self, AggregateKind, BoundDelete, BoundExpr, BoundInsert, BoundOrderExpr, BoundQuery,
    BoundUpdate, ParameterRef,
};
use super::catalog;
use super::parser::parse;
use super::tables::{self, Table};
use super::{SqlError, SqlParams, SqlValue};
use crate::SessionState;

pub const SQL_MAX_RESULT_ROWS: usize = 10_000;

#[derive(Debug, Clone, PartialEq)]
pub struct SqlResult {
    pub sql: String,
    pub status: SqlStatus,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<SqlValue>>,
    pub rows_affected: usize,
    pub affected_ids: Vec<u64>,
    pub revision: Option<u64>,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqlStatus {
    Read,
    Staged,
    Committed,
    RolledBack,
    Begun,
}

impl SqlStatus {
    pub fn wire(self) -> &'static str {
        match self {
            SqlStatus::Read => "read",
            SqlStatus::Staged => "staged",
            SqlStatus::Committed => "committed",
            SqlStatus::RolledBack => "rolled_back",
            SqlStatus::Begun => "begun",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum EntityDiff {
    Insert {
        entity: DbEntity,
        display: EntityDisplayState,
    },
    Update {
        before: DbEntity,
        before_display: EntityDisplayState,
        after: DbEntity,
        after_display: EntityDisplayState,
    },
    Delete {
        entity: DbEntity,
        display: EntityDisplayState,
    },
}

impl EntityDiff {
    pub fn id(&self) -> EntityId {
        match self {
            EntityDiff::Insert { entity, .. } | EntityDiff::Delete { entity, .. } => entity.id,
            EntityDiff::Update { after, .. } => after.id,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SqlSession {
    document: DocumentId,
    pub base_revision: Revision,
    base: DrawingDatabase,
    scratch: DrawingDatabase,
}

impl SqlSession {
    pub fn begin(document: DocumentId, drawing: &DrawingDatabase) -> Self {
        SqlSession {
            document,
            base_revision: drawing.revision(),
            base: drawing.clone(),
            scratch: drawing.clone(),
        }
    }

    pub fn document(&self) -> DocumentId {
        self.document
    }

    pub fn scratch(&self) -> &DrawingDatabase {
        &self.scratch
    }

    pub fn execute(
        &mut self,
        session: &SessionState,
        statement: &str,
        params: &SqlParams,
    ) -> CadResult<SqlResult> {
        let parsed = parse(statement)?;
        if matches!(
            parsed.kind,
            StatementKind::Begin(_) | StatementKind::Commit | StatementKind::Rollback
        ) {
            return Err(SqlError::TransactionActive
                .refusal("use the transaction control path for BEGIN/COMMIT/ROLLBACK"));
        }
        let mut result = run_statement(&mut self.scratch, session, &parsed, params)?;
        result.sql = statement.trim().to_string();
        result.revision = Some(self.scratch.revision().0);
        Ok(result)
    }

    pub fn diff(&self) -> Vec<EntityDiff> {
        let mut ids = BTreeSet::new();
        ids.extend(self.base.entities().map(|entity| entity.id));
        ids.extend(self.scratch.entities().map(|entity| entity.id));
        let mut diffs = Vec::new();
        for id in ids {
            match (self.base.entity(id), self.scratch.entity(id)) {
                (None, Some(after)) => diffs.push(EntityDiff::Insert {
                    entity: after.clone(),
                    display: self.scratch.entity_display_state(id),
                }),
                (Some(before), None) => diffs.push(EntityDiff::Delete {
                    entity: before.clone(),
                    display: self.base.entity_display_state(id),
                }),
                (Some(before), Some(after)) => {
                    let before_display = self.base.entity_display_state(id);
                    let after_display = self.scratch.entity_display_state(id);
                    if before != after || before_display != after_display {
                        diffs.push(EntityDiff::Update {
                            before: before.clone(),
                            before_display,
                            after: after.clone(),
                            after_display,
                        });
                    }
                }
                (None, None) => {}
            }
        }
        diffs
    }

    pub fn base_revision(&self) -> Revision {
        self.base_revision
    }
}

/// Execute one statement outside a transaction (the read-only path).
pub fn execute_read(
    drawing: &DrawingDatabase,
    session: &SessionState,
    statement: &str,
    params: &SqlParams,
) -> CadResult<SqlResult> {
    let parsed = parse(statement)?;
    match &parsed.kind {
        StatementKind::Query(_)
        | StatementKind::Describe(_)
        | StatementKind::Show(_)
        | StatementKind::Explain(_) => {
            let mut result = run_read(drawing, session, &parsed, params)?;
            result.sql = statement.trim().to_string();
            Ok(result)
        }
        _ => Err(SqlError::NoTransaction.refusal(format!(
            "{} needs an open SQL transaction",
            statement_name(&parsed.kind)
        ))),
    }
}

fn statement_name(kind: &StatementKind) -> &'static str {
    match kind {
        StatementKind::Query(_) => "SELECT",
        StatementKind::Insert(_) => "INSERT",
        StatementKind::Update(_) => "UPDATE",
        StatementKind::Delete(_) => "DELETE",
        StatementKind::Begin(_) => "BEGIN",
        StatementKind::Commit => "COMMIT",
        StatementKind::Rollback => "ROLLBACK",
        StatementKind::Describe(_) => "DESCRIBE",
        StatementKind::Show(ShowTarget {
            what: ShowWhat::Databases,
            ..
        }) => "SHOW DATABASES",
        StatementKind::Show(ShowTarget {
            what: ShowWhat::Tables,
            ..
        }) => "SHOW TABLES",
        StatementKind::Explain(_) => "EXPLAIN",
    }
}

fn run_read(
    drawing: &DrawingDatabase,
    session: &SessionState,
    statement: &Statement,
    params: &SqlParams,
) -> CadResult<SqlResult> {
    match &statement.kind {
        StatementKind::Query(query) => super::executor::select_on(drawing, session, query, params),
        StatementKind::Describe(target) => describe(target),
        StatementKind::Show(target) => show(target, drawing, session),
        StatementKind::Explain(explain) => explain_statement(explain, params),
        _ => Err(SqlError::Unsupported.refusal("not a read statement")),
    }
}

fn run_statement(
    drawing: &mut DrawingDatabase,
    session: &SessionState,
    statement: &Statement,
    params: &SqlParams,
) -> CadResult<SqlResult> {
    match &statement.kind {
        StatementKind::Query(query) => super::executor::select_on(drawing, session, query, params),
        StatementKind::Update(update) => super::mutate::update_on(drawing, session, update, params),
        StatementKind::Delete(delete) => super::mutate::delete_on(drawing, session, delete, params),
        StatementKind::Insert(insert) => super::mutate::insert_on(drawing, session, insert, params),
        StatementKind::Describe(target) => describe(target),
        StatementKind::Show(target) => show(target, drawing, session),
        StatementKind::Explain(explain) => explain_statement(explain, params),
        StatementKind::Begin(_) | StatementKind::Commit | StatementKind::Rollback => {
            Err(SqlError::TransactionActive.refusal("transaction control is handled by the host"))
        }
    }
}

fn describe(target: &super::ast::DescribeTarget) -> CadResult<SqlResult> {
    let table = if target.table.quoted {
        catalog::TABLES
            .iter()
            .copied()
            .find(|table| table.name == target.table.name)
    } else {
        catalog::table(&target.table.name)
    }
    .ok_or_else(|| SqlError::UnknownTable.refusal(target.table.name.clone()))?;
    Ok(SqlResult {
        sql: String::new(),
        status: SqlStatus::Read,
        columns: binder::describe_columns(),
        rows: binder::describe(table),
        rows_affected: 0,
        affected_ids: Vec::new(),
        revision: None,
        message: format!("{} column(s)", table.columns.len()),
    })
}

fn show(
    target: &ShowTarget,
    drawing: &DrawingDatabase,
    session: &SessionState,
) -> CadResult<SqlResult> {
    let (columns, rows, message) = match target.what {
        ShowWhat::Databases => (
            vec![
                "id".to_string(),
                "document".to_string(),
                "revision".to_string(),
            ],
            vec![vec![
                SqlValue::Text(drawing.id().0.to_string()),
                SqlValue::Text(session.document.0.to_string()),
                SqlValue::Integer(drawing.revision().0 as i64),
            ]],
            "1 database".to_string(),
        ),
        ShowWhat::Tables => (
            vec![
                "name".to_string(),
                "domain".to_string(),
                "writable".to_string(),
                "columns".to_string(),
            ],
            catalog::TABLES
                .iter()
                .map(|table| {
                    vec![
                        SqlValue::Text(table.name.to_string()),
                        SqlValue::Text(table.domain.to_string()),
                        SqlValue::Bool(
                            table.writability == catalog::Writability::InsertUpdateDelete,
                        ),
                        SqlValue::Integer(table.columns.len() as i64),
                    ]
                })
                .collect(),
            format!("{} table(s)", catalog::TABLES.len()),
        ),
    };
    Ok(SqlResult {
        sql: String::new(),
        status: SqlStatus::Read,
        columns,
        rows,
        rows_affected: 0,
        affected_ids: Vec::new(),
        revision: None,
        message,
    })
}

fn explain_statement(explain: &super::ast::Explain, params: &SqlParams) -> CadResult<SqlResult> {
    let mut lines = Vec::new();
    match &explain.statement.kind {
        StatementKind::Query(query) => {
            let bound = binder::bind_query(query)?;
            if let Some(source) = bound.sources.first() {
                lines.push(format!("SCAN {}", source.schema.name));
            }
            for join in &bound.joins {
                lines.push(format!(
                    "{} JOIN {}",
                    match join.kind {
                        JoinKind::Inner => "INNER",
                        JoinKind::Left => "LEFT",
                        JoinKind::Cross => "CROSS",
                    },
                    join.source.schema.name
                ));
            }
            if bound.filter.is_some() {
                lines.push("FILTER expression".to_string());
            }
            if !bound.group_by.is_empty() {
                lines.push(format!("GROUP BY {} expression(s)", bound.group_by.len()));
            }
            if bound.having.is_some() {
                lines.push("HAVING expression".to_string());
            }
            if !bound.order_by.is_empty() {
                lines.push(format!("ORDER BY {} term(s)", bound.order_by.len()));
            }
            if bound.limit.is_some() || bound.offset.is_some() {
                lines.push("LIMIT/OFFSET".to_string());
            }
        }
        StatementKind::Update(update) => {
            let bound = binder::bind_update(update)?;
            lines.push(format!("UPDATE {}", bound.table.name));
            if bound.filter.is_some() {
                lines.push("FILTER expression".to_string());
            }
        }
        StatementKind::Delete(delete) => {
            let bound = binder::bind_delete(delete)?;
            lines.push(format!("DELETE FROM {}", bound.table.name));
            if bound.filter.is_some() {
                lines.push("FILTER expression".to_string());
            }
        }
        StatementKind::Insert(insert) => {
            let bound = binder::bind_insert(insert, params)?;
            lines.push(format!(
                "INSERT INTO {} ({} row(s))",
                bound.table.name,
                bound.rows.len()
            ));
        }
        StatementKind::Explain(_) => lines.push("EXPLAIN".to_string()),
        _ => {
            return Err(
                SqlError::Unsupported.refusal("EXPLAIN supports query and mutation statements")
            )
        }
    }
    Ok(SqlResult {
        sql: String::new(),
        status: SqlStatus::Read,
        columns: vec!["plan".to_string()],
        rows: lines
            .into_iter()
            .map(|line| vec![SqlValue::Text(line)])
            .collect(),
        rows_affected: 0,
        affected_ids: Vec::new(),
        revision: None,
        message: if explain.query_plan {
            "query plan".to_string()
        } else {
            "plan".to_string()
        },
    })
}
