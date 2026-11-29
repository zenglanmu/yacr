#![allow(unused_imports, unused_macros)]
use super::*;

/// The CAD-enabled, no-modal-popup gate inputs of a live host.
pub(crate) const LIVE: (bool, bool) = (true, false);
/// Probe mode (`--probe`): the CAD path is disabled.
pub(crate) const PROBE: (bool, bool) = (false, false);
/// A modal popup owns input.
pub(crate) const MODAL: (bool, bool) = (true, true);
