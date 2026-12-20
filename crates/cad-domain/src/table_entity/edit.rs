//! Table cell/merge/style edits: the derivation-preserving writers.
//!
//! Every writer returns a **new** [`TableGeometry`] whose `display` was rebuilt
//! from the edited definition; no caller can store a display that disagrees with
//! the grid. A refusal leaves the receiver untouched (the writers clone first),
//! which is what makes "a refused command writes nothing" true at the model
//! layer too.
//!
//! The stable refusal codes (`table.*`) are the model's own structural codes;
//! the command layer adds the command-specific ones (`tabledit.*`,
//! `matchcell.*`, `tablestyle.*`) after checking its own preconditions (one
//! selected table, 1-based addressing).

#![allow(unused_imports, unused_macros)]
use std::collections::HashSet;

use crate::{
    CadError, CadResult, StyleId, TableCellAlignment, TableCellFormat, TableCellState,
    TableGeometry, TableStyleValues,
};

use super::{TableCellAppearanceEdit, TableCellMargins, TableCellMarginsEdit};

mod merge_anchor;
mod merge_coverage;
pub(crate) use merge_coverage::{merge_coverage, out_of_range, span};
