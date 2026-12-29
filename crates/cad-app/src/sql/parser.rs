//! Recursive-descent parser for `yacr-sql/1`.
//!
//! The parser builds spans but never resolves a table/column name; that is the
//! binder's job (ADR 0117). Supported statements and expressions are listed in
//! ADR 0117. `JOIN`, `GROUP BY` and `HAVING` are real v1 syntax; subqueries,
//! CTEs and set operations are reserved and refused with `sql.unsupported`.

use cad_domain::CadResult;

use super::ast::*;
use super::lexer::{syntax, tokenize, ParameterToken, Token, TokenKind};
use super::SqlError;
include!("parse_parser.rs");

impl Parser<'_> {}
include!("peek_span.rs");
include!("insert_expr.rs");
include!("type_name.rs");
