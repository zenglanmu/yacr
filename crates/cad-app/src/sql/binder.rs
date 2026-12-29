//! Name resolution, type assignment and parameter numbering (ADR 0117).
//!
//! The binder turns the schema-free AST into a plan-shaped [`BoundQuery`] whose
//! column references are global indices into the concatenated source row. It is
//! the only place that knows the catalog, so the parser and executor stay free
//! of table names.

use std::collections::{BTreeMap, BTreeSet};

use cad_domain::CadResult;

use super::ast::*;
pub(crate) use super::bound::*;
use super::catalog::{self, SqlType, TableSchema};
use super::{SqlError, SqlParams, SqlValue};
include!("binder_source.rs");
include!("non_aggregate.rs");
