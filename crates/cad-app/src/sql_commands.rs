//! `Application` entry points for the SQL console/plugin API.
//!
//! The SQL engine itself lives in [`crate::sql`]; this module owns the document
//! lifecycle: which transaction is open, the scratch-to-authoritative commit,
//! and the one undo record a commit creates.

use std::sync::Arc;

use cad_db::ChangeScope;
use cad_domain::{CadError, CadResult, DocumentId, Revision};
use cad_history::{DrawingPatch, DrawingUndoRecord};

use crate::sql::{self, EntityDiff, SqlParams, SqlResult, SqlStatus};

/// One SQL script execution: the per-statement answers plus the dirty scope the
/// host accumulates for the next `SAVE`.
#[derive(Debug, Clone, PartialEq)]
pub struct SqlExecution {
    pub results: Vec<SqlResult>,
    pub scope: ChangeScope,
}
use crate::Application;
use crate::SessionState;

impl Application {
    /// Execute one SQL script (one or more `;`-separated statements) against the
    /// open document.
    ///
    /// Reads are always allowed. A write is refused in Viewer mode through the
    /// same command authorization every drawing-edit command uses. `COMMIT`
    /// applies the staged diff as one revision and one undo step; it never
    /// writes an archive (`SAVE` is still the only writer).
    pub fn execute_sql(
        &mut self,
        session: &mut SessionState,
        database: Option<u128>,
        text: &str,
        params: &SqlParams,
    ) -> CadResult<SqlExecution> {
        let document_id = session.document;
        let document = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| sql::SqlError::NoDocument.refusal("no document is open"))?;
        if let Some(database) = database {
            if document.drawing.id().0 != database {
                return Err(sql::SqlError::Stale.refusal("the database id does not match"));
            }
        }
        let statements = sql::split_statements(text)?;
        if statements.is_empty() {
            return Err(sql::SqlError::Syntax.refusal("no statement"));
        }
        let mut results = Vec::new();
        let mut scope = ChangeScope::default();
        for statement in statements {
            let parsed = sql::parse(&statement)?;
            let result = match &parsed.kind {
                sql::ast::StatementKind::Begin(_) => {
                    let drawing = &self.workspace.documents[&document_id].drawing;
                    self.sql_sessions.begin(document_id, drawing)?;
                    SqlResult {
                        sql: statement.clone(),
                        status: SqlStatus::Begun,
                        columns: Vec::new(),
                        rows: Vec::new(),
                        rows_affected: 0,
                        affected_ids: Vec::new(),
                        revision: Some(drawing.revision().0),
                        message: "transaction begun".to_string(),
                    }
                }
                sql::ast::StatementKind::Rollback => {
                    if !self.sql_sessions.rollback(document_id) {
                        return Err(sql::SqlError::NoTransaction
                            .refusal("there is no open SQL transaction"));
                    }
                    let drawing = &self.workspace.documents[&document_id].drawing;
                    SqlResult {
                        sql: statement.clone(),
                        status: SqlStatus::RolledBack,
                        columns: Vec::new(),
                        rows: Vec::new(),
                        rows_affected: 0,
                        affected_ids: Vec::new(),
                        revision: Some(drawing.revision().0),
                        message: "transaction rolled back".to_string(),
                    }
                }
                sql::ast::StatementKind::Commit => {
                    let (result, committed_scope) = self.commit_sql(document_id, &statement)?;
                    scope.merge(&committed_scope);
                    result
                }
                other => {
                    let write = matches!(
                        other,
                        sql::ast::StatementKind::Update(_)
                            | sql::ast::StatementKind::Delete(_)
                            | sql::ast::StatementKind::Insert(_)
                    );
                    if write {
                        session.authorize(crate::CommandId::CreateLine)?;
                        if !self.sql_sessions.is_active(document_id) {
                            let drawing = &self.workspace.documents[&document_id].drawing;
                            self.sql_sessions.begin(document_id, drawing)?;
                        }
                    }
                    match self.sql_sessions.session_mut(document_id) {
                        Some(transaction) => transaction.execute(session, &statement, params)?,
                        None => {
                            let drawing = &self.workspace.documents[&document_id].drawing;
                            sql::execute_read(drawing, session, &statement, params)?
                        }
                    }
                }
            };
            results.push(result);
        }
        Ok(SqlExecution { results, scope })
    }

    fn commit_sql(
        &mut self,
        document_id: DocumentId,
        statement: &str,
    ) -> CadResult<(SqlResult, ChangeScope)> {
        let Some(transaction) = self.sql_sessions.take(document_id) else {
            return Err(sql::SqlError::NoTransaction.refusal("there is no open SQL transaction"));
        };
        let drawing = Arc::clone(&self.workspace.documents[&document_id].drawing);
        if drawing.revision() != transaction.base_revision() {
            return Err(sql::SqlError::Stale
                .refusal("the document changed while the SQL transaction was open"));
        }
        let diffs = transaction.diff();
        if diffs.is_empty() {
            return Ok((
                SqlResult {
                    sql: statement.to_string(),
                    status: SqlStatus::Committed,
                    columns: Vec::new(),
                    rows: Vec::new(),
                    rows_affected: 0,
                    affected_ids: Vec::new(),
                    revision: Some(drawing.revision().0),
                    message: "nothing to commit".to_string(),
                },
                ChangeScope::default(),
            ));
        }
        let mut scope = ChangeScope::default();
        let mut candidate = drawing.as_ref().clone();
        let transaction_id = crate::app_drawing::next_transaction_id();
        let mut patches = Vec::with_capacity(diffs.len());
        let mut affected_ids = Vec::with_capacity(diffs.len());
        let changes = {
            let mut tx = candidate.begin_drawing_transaction("SQL transaction", transaction_id)?;
            for diff in &diffs {
                match diff {
                    EntityDiff::Insert { entity, display } => {
                        tx.insert_entity(entity.clone())?;
                        tx.update_entity_display_state(entity.id, display)?;
                        patches.push(DrawingPatch {
                            id: entity.id,
                            before: None,
                            after: Some(entity.clone()),
                            before_state: None,
                            after_state: Some(display.clone()),
                        });
                        affected_ids.push(entity.id.0 as u64);
                        scope.element(&entity.space, entity.id.0);
                        scope.header();
                    }
                    EntityDiff::Update {
                        before,
                        before_display,
                        after,
                        after_display,
                    } => {
                        tx.update_entity(after.clone())?;
                        tx.update_entity_display_state(after.id, after_display)?;
                        patches.push(DrawingPatch {
                            id: after.id,
                            before: Some(before.clone()),
                            after: Some(after.clone()),
                            before_state: Some(before_display.clone()),
                            after_state: Some(after_display.clone()),
                        });
                        affected_ids.push(after.id.0 as u64);
                        scope.prev_element(&before.space, before.id.0);
                        scope.element(&after.space, after.id.0);
                    }
                    EntityDiff::Delete { entity, display } => {
                        tx.delete_entity(entity.id)?;
                        patches.push(DrawingPatch {
                            id: entity.id,
                            before: Some(entity.clone()),
                            after: None,
                            before_state: Some(display.clone()),
                            after_state: None,
                        });
                        affected_ids.push(entity.id.0 as u64);
                        scope.prev_element(&entity.space, entity.id.0);
                    }
                }
            }
            tx.commit()?
        };
        // The shared transaction commit may have rebuilt/degraded dependent
        // HATCH rows in the same revision; carry their shards and undo patches.
        scope.merge(&changes.scope);
        let mut record = DrawingUndoRecord {
            transaction: changes.transaction,
            label: "SQL transaction".to_string(),
            patches,
            block_patches: Vec::new(),
            layer_patches: Vec::new(),
            style_patches: Vec::new(),
            dim_style_patches: Vec::new(),
            mleader_style_patches: Vec::new(),
            layout_patches: Vec::new(),
            merge_key: None,
        };
        crate::app_drawing::hatch_rebind::append_undo_patches(
            drawing.as_ref(),
            &candidate,
            &mut record,
        );
        crate::app_drawing::dimension_rebind::append_undo_patches(
            drawing.as_ref(),
            &candidate,
            &mut record,
        );
        self.history
            .entry(document_id)
            .or_default()
            .record_drawing(record)?;
        self.workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| sql::SqlError::NoDocument.refusal("no document is open"))?
            .drawing = Arc::new(candidate);
        Ok((
            SqlResult {
                sql: statement.to_string(),
                status: SqlStatus::Committed,
                columns: Vec::new(),
                rows: Vec::new(),
                rows_affected: diffs.len(),
                affected_ids,
                revision: Some(changes.after.0),
                message: format!("committed as revision {}", changes.after.0),
            },
            scope,
        ))
    }
}

/// Whether a revision names the same document state (used by tests).
#[allow(dead_code)]
pub(crate) fn same_revision(left: Revision, right: Revision) -> bool {
    left == right
}

/// The stable `sql.stale` marker, exposed for the host's mapping tests.
#[allow(dead_code)]
pub(crate) fn stale_error() -> CadError {
    sql::SqlError::Stale.refusal("document replaced")
}
