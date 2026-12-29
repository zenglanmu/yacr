//! Recent-drawings host contracts: recording, the durable root array, the
//! clear, and the reopen funnel.
//!
//! These are synthetic platform contracts (no real dialog, no GPU): the fake
//! platform delivers bytes exactly as the real open funnel does.

use super::*;

use crate::recent::{record_success, RecentEntry, RECENT_FILES_CAP};
use cad_platform::FilePurpose;
use std::cell::Cell;
include!("recent_files_chunks/successful_open.rs");
include!("recent_files_chunks/pinning_persists.rs");
