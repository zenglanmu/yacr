//! The typed argument lines of the 2026-11-07 utility/named-object batch:
//! `PURGE`, `RENAME`, `SETVAR`, `MREDO` and `MULTIPLE`.
//!
//! These are argument forms of their own canonical selectors, not new commands
//! and not a second IPC. `SETVAR` writes are deliberately **not** a second write
//! path: each writable variable is parsed here and then dispatched to the
//! existing `PDMODE`/`PDSIZE`/`LTSCALE`/`SNAPUNIT`/`GRID`/`SNAP`/`ORTHO`
//! `CommandId`, or to the existing session `set_tool_parameter` API for
//! `TEXTSIZE`. `SETVAR <name>` (no value) dispatches the read-only report.
//!
//! `MULTIPLE <command>` resolves the name against the one command vocabulary
//! before dispatching, so an unknown command is a named refusal rather than a
//! stored phantom.

#![allow(unused_imports, unused_macros)]
use cad_app::{CommandId, CommandPayload, ExtendedCommandId, ToolParameter, ToolValue};
use cad_domain::Point3;
use cad_host::{CadSettingKey, CadSettingValue};

use super::commands::{
    invalid_mredo_argument_reason, invalid_multiple_argument_reason, invalid_purge_argument_reason,
    invalid_rename_argument_reason, invalid_setvar_value_reason,
    invalid_sysvarmonitor_argument_reason, parse_dwgprops_argument, parse_mredo_argument,
    parse_multiple_argument, parse_purge_argument, parse_rename_argument, parse_setvar_argument,
    parse_sysvar_toggle, parse_sysvarmonitor_argument, parse_units_argument, DwgPropsArgumentError,
    DASH_UNITS_SELECTOR, DWGPROPS_SELECTOR, JULIAN_SELECTOR, MREDO_SELECTOR, MULTIPLE_SELECTOR,
    PURGE_SELECTOR, RENAME_SELECTOR, SETVAR_SELECTOR, SYSVARMONITOR_SELECTOR, UNITS_SELECTOR,
};
use super::shell_settings::parse_display_mask;
use super::CadSession;

mod layer_settings_setvar;
mod modelled_variables;
mod parse_sysvar_point;
mod utility_argument;
pub(crate) use modelled_variables::{MODELLED_VARIABLES, WRITE_ONLY_VARIABLES};
pub(crate) use parse_sysvar_point::parse_sysvar_point;
