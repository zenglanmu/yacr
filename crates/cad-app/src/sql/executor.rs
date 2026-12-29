//! Query execution: scan, joins, grouping, projection, ordering and scalar
//! evaluation. Split out of `engine.rs` for the code-size gate.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use cad_db::{DbEntity, DrawingDatabase};

use crate::SessionState;
use cad_domain::CadResult;

use super::ast::{BinaryOp, JoinKind, Query, StatementKind, TypeName, UnaryOp};
use super::binder::{
    self, AggregateKind, BoundExpr, BoundOrder, BoundOrderExpr, BoundQuery, ParameterRef,
};
use super::catalog;
use super::engine::{SqlResult, SqlStatus, SQL_MAX_RESULT_ROWS};
use super::tables::{self, Table};
use super::{SqlError, SqlParams, SqlValue};
include!("select_output.rs");
include!("compare_values.rs");
