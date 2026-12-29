//! Document-level parameter list host reads (ADR-0043 P1).
//!
//! The host projects the base table plus the active configuration's status; these
//! contracts pin the row order, each status word, the suppressed-row base value,
//! the active name, and the no-document empty answer.

use super::*;

use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
include!("param_list_chunks/base_table.rs");
include!("param_list_chunks/suppressed_row.rs");
