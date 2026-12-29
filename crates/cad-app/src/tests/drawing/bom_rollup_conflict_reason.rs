//! `BOMROLLUP`: each `drawing.bom_rollup_conflict` entry names why the cell was
//! left blank: `values differ` (different non-empty values), `column missing`
//! (a source row has no entry for the column) or `blank cell` (a source row has
//! the column but its text is whitespace-only).

#![allow(unused_imports, unused_macros)]
use super::*;

use super::bom::{bom_app, column, derived, edit, execute, rollup};
include!("bomrollup_reason.rs");
include!("bomrollup_reason_sources.rs");
