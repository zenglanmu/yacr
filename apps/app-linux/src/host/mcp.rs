//! Linux MCP bridge startup: only `native-below` serves the local endpoint.

use std::sync::{Arc, Mutex};

use cad_desktop_shell::state::Shared;

use crate::backend::{surface_mode, SurfaceMode};

/// Start the loopback MCP listener on `native-below` (no token, no discovery
/// file; the endpoint URL comes from `cad_mcp_status`). Other carriers leave the
/// default unsupported status in place.
pub(crate) fn start(shared: &Arc<Mutex<Shared>>) {
    if surface_mode() != SurfaceMode::NativeBelow {
        return;
    }
    if let Err(error) = cad_desktop_shell::mcp::start(shared) {
        eprintln!("[probe] mcp server failed: {error}");
    } else if let Some(url) = cad_desktop_shell::mcp::cad_mcp_status_impl(shared).url {
        eprintln!("[probe] mcp endpoint: {url}");
    }
}
