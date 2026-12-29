//! `BOMROLLUP`: agreed extra-column values, shared-renderer derived columns and
//! row-value JSON persistence.

#![allow(unused_imports, unused_macros)]
use super::*;

use std::collections::BTreeMap;

use super::bom::{bom_app, column, derived, edit, execute, paper_texts, rollup};
include!("bomrollup_rolls.rs");
include!("bomrollup_stays.rs");
