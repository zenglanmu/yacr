//! Contract tests for the desktop command transport.
//!
//! These call the `*_impl` bodies (re-exported by [`super`]) so the admission
//! gates, seam refusals and wire shapes are the ones the IPC path runs.

use super::*;
use cad_ui_core::session::{CadRecentFiles, CadRecoveryFiles, CadYmodelResources, RecoveryEntry};
use std::sync::{Arc, Mutex};

use crate::state::{lock, Shared};
include!("recent_commands.rs");
include!("invalid_file.rs");
