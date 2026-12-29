//! `BOMROLLUP`: a `drawing.bom_rollup_conflict` diagnostic lists the extra-column
//! cells left blank because source rows disagree (values differ, column missing
//! or blank cell), each annotated with its reason.

#![allow(unused_imports, unused_macros)]
use super::*;

use super::bom::{bom_app, column, derived, edit, execute, rollup};
include!("bomrollup_agreed.rs");
include!("bomrollup_repeated.rs");
