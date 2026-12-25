//! Document parameters, bindings and pure evaluation (ADR-0043).
//!
//! A *parameter* is a named, typed expression owned by the document
//! (`tables/parameters.json`). An *element* binds some of its type's closed
//! **slots** to expressions (`"params"` block on the element row). Nothing here
//! stores a current value: values are derived by [`evaluate_table`] every time
//! they are needed, exactly like `DimensionGeometry` synthesises its display
//! (ADR-0017) instead of caching it (D3/D7).
//!
//! This module is deliberately pure: no database, no GPU, no clock, no I/O. It
//! owns three things and nothing else:
//!
//! * the expression grammar and its **dimension** rules (length/number/angle,
//!   canonical `mm`/`rad`, no silent conversion);
//! * the closed slot registry ([`param_slots`]) — a slot is a field the
//!   evaluator knows how to rewrite, never an arbitrary user key (D3);
//! * evaluation: dependency-ordered values, cycle detection and the budgets
//!   from D5.
//!
//! Failure markers (`param.*`) are stable strings, like `ymodel.*`: callers
//! match on them, not on [`ParamError`] variants. Every rejection is explicit —
//! there is no "evaluate what we can" mode (D5/D6).
//!
//! Persistence lives in `cad-db` (the table row codec and the element block);
//! this module never names a JSON field beyond its own grammar.

#![allow(unused_imports, unused_macros)]
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::EntityId;

mod config;
mod expr;
mod slots;

pub use config::{
    resolve_active, ConfigStatus, ParamConfig, ParamConfigTable, PARAM_CONFIG_ACTIVE,
    PARAM_CONFIG_CYCLE, PARAM_CONFIG_DESCRIPTION, PARAM_CONFIG_HAS_CHILDREN, PARAM_CONFIG_OVERRIDE,
    PARAM_MAX_CONFIG_DESCRIPTION_BYTES, PARAM_SUPPRESSED, PARAM_UNKNOWN_CONFIG,
};
use expr::unknown_reference;
pub use expr::{dimension, resolve, BinaryOp, Dimension, Expr, ParamConst, UnaryOp};
pub use slots::{apply_slot, geometry_type_key, param_slot, param_slots, ParamSlot};

// ---------------------------------------------------------------------------
// Stable markers (ADR-0043 D5/D6/D15).
// ---------------------------------------------------------------------------

mod new;
mod param_duplicate_name;
#[cfg(test)]
mod tests;
pub use new::{affected_entities, affected_params, evaluate_table};
pub(crate) use new::{visit, Visit};
pub(crate) use param_duplicate_name::invalid;
pub use param_duplicate_name::{
    ParamBindings, ParamError, ParamKind, ParamRow, ParamSeq, ParamTable, ParamUnit, ParamValue,
    ParamValues, PARAM_BLOCKED, PARAM_BUDGET_EXCEEDED, PARAM_CYCLE, PARAM_DUPLICATE_NAME,
    PARAM_GEOMETRY_FAILED, PARAM_INVALID_VALUE, PARAM_MAX_AFFECTED, PARAM_MAX_BINDINGS,
    PARAM_MAX_EXPR_DEPTH, PARAM_MAX_EXPR_NODES, PARAM_MAX_NAME_BYTES, PARAM_MAX_REF_CHAIN,
    PARAM_MAX_ROWS, PARAM_MIXED, PARAM_NO_EVALUATOR, PARAM_RECOMPUTED, PARAM_REFERENCED,
    PARAM_UNIT_MISMATCH, PARAM_UNKNOWN_NAME, PARAM_UNKNOWN_REFERENCE, PARAM_UNKNOWN_SLOT,
};
