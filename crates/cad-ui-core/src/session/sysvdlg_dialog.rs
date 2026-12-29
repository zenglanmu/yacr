//! The typed `SYSVDLG` line: read one variable, apply values, save/restore a
//! session-variable file.
//!
//! The bare `SYSVDLG` stays the application's read-only report. This module owns
//! the three forms the dark command line can express without a dialog:
//!
//! * `SYSVDLG <name>` — one modelled value, dispatched as
//!   [`cad_app::SysVarDialogCommand::Read`];
//! * `SYSVDLG <name> <value>` — one edit, dispatched as a one-entry
//!   [`cad_app::SysVarDialogCommand::Apply`]. The application re-validates and
//!   writes through the existing setter for the variable;
//! * `SYSVDLG SAVE <file.json>` / `SYSVDLG RESTORE <file.json>` — a versioned
//!   session-settings file. The host's named-file bridge owns the bytes
//!   (`cad_platform::write_named_file`, exactly like the action recorder); the
//!   values come from the **one** reader in `cad-app`, and a restore dispatches
//!   one validate-then-apply command so the header values land in one revision.
//!
//! # The file is not AutoCAD `.svf`
//!
//! The persisted format is a small tagged JSON document
//! (`{"format":"yacr.sysvar","version":1,"variables":{…}}`), because this build
//! has no `.svf` codec. Saving to a non-`.json` target is refused rather than
//! writing a file whose name suggests a format it cannot read. Assigned values
//! with no stored value at save time (for example `CVPORT` in model space) are
//! omitted; a restore leaves those values alone instead of inventing a clear.
//!
//! Bare `SYSVDLG` opens the desktop React chrome's System Variables dialog over
//! the projected modelled set; this host module owns the typed forms above. The
//! editable domain is the `cad-app` closed set and every name outside it is
//! refused by name, never skipped.

use std::collections::BTreeMap;
use std::path::Path;

use cad_app::{
    modelled_system_variable, AppMode, CommandId, ExtendedCommandId, ModelledValue,
    SysVarAssignment, SysVarDialogCommand, MODELLED_SYSTEM_VARIABLES,
};
use cad_platform::NamedFileError;
use serde::{Deserialize, Serialize};

use super::commands::split_quoted_tokens;
use super::CadSession;
use super::{CadSettingKey, CadSettingValue};
include!("sysvdlg_selector.rs");
