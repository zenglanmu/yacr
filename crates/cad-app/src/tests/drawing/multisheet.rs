//! Multi-sheet drawings: `NEWSHEET` appends another A4 sheet, and BOM/section
//! state stays per sheet.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{BlockDefinition, Layer};
include!("newsheet_appends.rs");
include!("newsheet_accepts.rs");
