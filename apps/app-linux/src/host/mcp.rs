//! Linux MCP bridge capability: only `native-below` may serve the local endpoint.
//!
//! Startup only marks the capability supported; the listener starts when the
//! plugin UI explicitly calls `cad_mcp_start` (no auto-start at app launch).

use std::sync::{Arc, Mutex};

use cad_desktop_shell::state::Shared;

use crate::backend::{surface_mode, SurfaceMode};

/// Mark the local MCP capability supported on `native-below` (no token, no
/// discovery file; the endpoint URL comes from `cad_mcp_status`). The listener
/// is not started here. Other carriers leave the default unsupported status in
/// place.
pub(crate) fn configure(shared: &Arc<Mutex<Shared>>) {
    if surface_mode() != SurfaceMode::NativeBelow {
        return;
    }
    cad_desktop_shell::mcp::configure_supported(shared);
}
