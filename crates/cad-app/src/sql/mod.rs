//! A bounded SQL engine over the in-memory `cad-db` document (the `.ymodel`
//! model), modelled on iTwin/iModel ECSQL.
//!
//! # Scope
//!
//! The engine parses and executes `SELECT`, `INSERT`, `UPDATE`, `DELETE`,
//! `BEGIN`, `COMMIT` and `ROLLBACK` over a small, explicit table projection:
//!
//! | table | read | write |
//! | --- | --- | --- |
//! | `entities` | yes | `UPDATE`, `DELETE`, `INSERT` |
//! | `layers` | yes | no (named refusal) |
//! | `blocks` | yes | no (named refusal) |
//! | `layouts` | yes | no (named refusal) |
//!
//! `entities` is the broad drawing table: `type`, `layer`, `space`,
//! `draw_order`, `color`, `linetype`, `lineweight`, `transparency` plus the
//! geometry columns for lines/circles/arcs/ellipses/points/text. A bulk paint is
//! therefore one statement:
//!
//! ```sql
//! UPDATE entities SET color = '#ff0000' WHERE type = 'circle';
//! ```
//!
//! # Transaction semantics
//!
//! SQL has the database transaction shape, not the file shape. The first write
//! opens a session transaction automatically (`BEGIN` is accepted too) and all
//! statements in that transaction run against a private scratch clone; a later
//! `SELECT` sees the staged rows. `COMMIT` replays the whole diff through one
//! real `DrawingTransaction`: one revision, one undo step, one `ChangeSet`.
//! `ROLLBACK` drops the scratch copy. **`COMMIT` never writes a file** — `SAVE`
//! remains the only archive writer (ADR-0037/0041).
//!
//! A statement failure never half-applies: `DrawingTransaction` is staged and
//! dropped on error, so the scratch copy is unchanged for that statement.
//!
//! # Refusals
//!
//! Every failure is `CadError::Unsupported("sql.<kind>: …")`; the stable markers
//! live in [`SqlError`]. The plugin API maps them to the call's error code
//! verbatim.

pub(crate) mod ast;
mod binder;
mod bound;
mod catalog;
mod catalog_domain;
mod domain_tables;
mod engine;
mod error;
mod executor;
mod lexer;
mod mutate;
mod parser;
mod parser_show;
mod tables;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_console;
mod value;

use std::collections::BTreeMap;

use cad_domain::{CadResult, DocumentId};

pub use ast::Statement;
pub use binder::bind_query;
pub use bound::{BoundExpr, BoundQuery};
pub use catalog::{ColumnSchema, SqlType, TableSchema, Writability};
pub use engine::{execute_read, EntityDiff, SqlResult, SqlSession, SqlStatus, SQL_MAX_RESULT_ROWS};
pub use error::SqlError;
pub use lexer::split_statements;
pub use parser::parse;
pub use value::{SqlParams, SqlValue};

/// Open SQL transactions, one per document.
#[derive(Debug, Default)]
pub struct SqlSessions {
    sessions: BTreeMap<DocumentId, SqlSession>,
}

impl SqlSessions {
    pub fn is_active(&self, document: DocumentId) -> bool {
        self.sessions.contains_key(&document)
    }

    pub fn session(&self, document: DocumentId) -> Option<&SqlSession> {
        self.sessions.get(&document)
    }

    pub fn session_mut(&mut self, document: DocumentId) -> Option<&mut SqlSession> {
        self.sessions.get_mut(&document)
    }

    /// Open a transaction. An already-active one is a stable refusal.
    pub fn begin(
        &mut self,
        document: DocumentId,
        drawing: &cad_db::DrawingDatabase,
    ) -> CadResult<()> {
        if self.sessions.contains_key(&document) {
            return Err(SqlError::TransactionActive.refusal("a SQL transaction is already open"));
        }
        self.sessions
            .insert(document, SqlSession::begin(document, drawing));
        Ok(())
    }

    pub fn take(&mut self, document: DocumentId) -> Option<SqlSession> {
        self.sessions.remove(&document)
    }

    /// Drop one transaction (`ROLLBACK`).
    pub fn rollback(&mut self, document: DocumentId) -> bool {
        self.sessions.remove(&document).is_some()
    }

    /// Drop transactions that no longer address the live document.
    ///
    /// A replacement document (open/new/close, or a save-as that mints a new
    /// database id) makes the scratch base stale. Dropping it is the honest
    /// answer: the caller is told `sql.stale`, never silently replaying a diff
    /// against a different drawing.
    pub fn retain_document(&mut self, document: DocumentId) {
        self.sessions.retain(|id, _| *id == document);
    }
}
