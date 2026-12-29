//! `.ymodel` persistence of the file-level drawing settings and named UCS.
//!
//! AutoCAD 2024 saves `SNAPUNIT`/`GRID`/`SNAP`/`ORTHO`/`TEXTSIZE`/
//! `WIPEOUTFRAME`/`CVPORT`/`ELEV`/`CECOLOR`/`CELTYPE`/`CELWEIGHT`/
//! `CETRANSPARENCY`/`TEXTSTYLE` and the named UCS table **in the drawing**.
//! The session owns them while a document is open; these contracts cover the
//! header-only dirty mark, the snapshot override and the open restore.

use super::*;
use crate::{Command, CommandId, CommandPayload, ExtendedCommandId, ToolParameter, ToolValue};
use cad_domain::{LayoutId, WorkPlane, WorldAxis};
include!("persisted_settings_chunks/settings_change.rs");
include!("persisted_settings_chunks/layer_state.rs");
