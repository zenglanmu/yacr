//! `SYSVDLG`: report, read one modelled variable, or apply a validated set.
//!
//! AutoCAD's `SYSVDLG` dialog views, edits, saves and restores system-variable
//! settings. The desktop React chrome opens the interactive System Variables
//! dialog from bare `SYSVDLG` over the projected modelled set; this host module
//! owns the representable forms:
//!
//! * the bare command reports every modelled variable (the existing read);
//! * `SYSVDLG <name>` reports one modelled variable and refuses an unmodelled
//!   name **by name** (nothing is invented);
//! * `SYSVDLG <name> <value>` applies one value through the same setter the
//!   ordinary command uses (one transaction);
//! * `SYSVDLG RESTORE <file.json>` applies a saved set in **one** command
//!   transaction (the header values together in one revision; session values
//!   after the same pre-validation);
//! * `SYSVDLG SAVE <file.json>` lives in `cad-ui-core`, which owns the host
//!   file bridge; it reads this module's one reader and never writes a second
//!   copy of a value.
//!
//! Every value is validated **before any write**, and an unknown or duplicate
//! name refuses the whole apply. A value outside the closed set is never
//! skipped silently.

use super::*;
use crate::app_extended_sysvar::{
    modelled_system_variable, ModelledValue, MODELLED_SYSTEM_VARIABLES,
};
use crate::app_reports_ext::{diagnostic, report_outcome};
use crate::app_utility::document_drawing;
include!("system_variable.rs");
include!("parse_invalid.rs");
