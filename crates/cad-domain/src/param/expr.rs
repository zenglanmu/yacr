//! The P0 expression grammar, dimension rules and pure evaluation (ADR-0043 D5).

#![allow(unused_imports, unused_macros)]
use std::collections::BTreeSet;

use super::{invalid, ParamError, ParamKind, ParamSeq, ParamValues};
use super::{
    PARAM_BUDGET_EXCEEDED, PARAM_MAX_EXPR_DEPTH, PARAM_MAX_EXPR_NODES, PARAM_UNIT_MISMATCH,
    PARAM_UNKNOWN_REFERENCE,
};

// ---------------------------------------------------------------------------
// Expressions.
// ---------------------------------------------------------------------------

mod binary_op;
mod dimension;
pub use binary_op::{BinaryOp, Dimension, Expr, ParamConst, UnaryOp};
pub use dimension::{dimension, resolve};
pub(crate) use dimension::{eval, finite, unit_mismatch, unknown_reference};
