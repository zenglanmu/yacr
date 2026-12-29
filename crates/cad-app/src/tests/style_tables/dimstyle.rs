//! `DIMSTYLE` (and `-DIMSTYLE`) contract tests: the read-only reports, the
//! session-only `SET`, and the post-import `NEW`/`RENAME`/`DELETE`/`MODIFY`
//! table writes.
//!
//! Split out of `tests/style_tables.rs` for the 1000-line gate. Every write is
//! one revision / one undo step; every refusal is a stable named reason that
//! writes nothing; and a stored dimension keeps its resolved snapshot
//! (ADR 0017 non-retroactive).

use super::*;

use cad_connector_acadrust::export::{
    export, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportRequest, ExportSpace,
};
use cad_connector_acadrust::{AcadrustImporter, ImportLimits, ImportRequest, Importer};
include!("dimstyle_set.rs");
include!("dimstyle_modify.rs");
