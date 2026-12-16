//! Linux MCP bridge startup: only `native-below` serves the local endpoint.

use std::sync::{Arc, Mutex};

use cad_desktop_shell::state::Shared;

use crate::backend::{surface_mode, SurfaceMode};

/// Start the loopback MCP listener on `native-below`, discovering the config
/// directory for `<config-dir>/mcp.json`. Other carriers leave the default
/// unsupported status in place.
pub(crate) fn start(shared: &Arc<Mutex<Shared>>) {
    if surface_mode() != SurfaceMode::NativeBelow {
        return;
    }
    let Some(path) = super::options::config_dir().map(|dir| dir.join("mcp.json")) else {
        eprintln!("[probe] mcp server skipped: no config directory is available");
        return;
    };
    if let Err(error) = cad_desktop_shell::mcp::start(shared, &path) {
        eprintln!("[probe] mcp server failed: {error}");
    } else {
        eprintln!("[probe] mcp server discovery: {}", path.display());
    }
}
