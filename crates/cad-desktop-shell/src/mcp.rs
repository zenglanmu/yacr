//! Local MCP (Model Context Protocol) bridge for external agents.
//!
//! The AI Agent plugin already owns the model-facing CAD capabilities. This
//! module exposes the **same** tools over MCP so third-party agents (OpenCode,
//! Codex, …) can drive the running application without using the built-in chat.
//!
//! Transport: one **Streamable HTTP** endpoint on `127.0.0.1` (`POST /mcp`),
//! no token and no discovery file (the endpoint URL is fixed and shown in the
//! AI Agent settings page). Browser `Origin` headers are still refused for
//! DNS-rebinding protection. Request bodies are forwarded verbatim to the
//! WebView plugin through the `cad_mcp_poll` / `cad_mcp_respond` long-poll pair,
//! so JSON-RPC/MCP semantics and tool execution live in one place (the plugin)
//! and never fork a second implementation in Rust. Notifications get `202
//! Accepted` here without entering the plugin queue; `GET /mcp` is `405` (no
//! server-initiated SSE stream); `DELETE /mcp` is `204`.
//!
//! Carrier gate: only `native-below` hosts that explicitly call [`start`] run
//! the listener. Every other carrier keeps the default `supported: false`
//! status (`unsupported-runtime: mcp`), and the plugin never starts polling when
//! status is unsupported. The Web read-only viewer never loads the plugin and
//! refuses the commands by name.

mod bridge;
mod http;
#[cfg(test)]
mod tests;

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use tauri::ipc::Invoke;

use crate::state::{lock, ProbeShared, Shared};
pub use bridge::McpBridge;
pub use bridge::{McpPendingRequest, McpStatusFrame};

/// `cad_mcp_status`: read the MCP bridge status (endpoint, diagnostics).
pub const CAD_MCP_STATUS_COMMAND: &str = "cad_mcp_status";
/// `cad_mcp_poll`: long-poll one pending JSON-RPC request for the plugin.
pub const CAD_MCP_POLL_COMMAND: &str = "cad_mcp_poll";
/// `cad_mcp_respond`: hand one JSON-RPC response back to the waiting HTTP caller.
pub const CAD_MCP_RESPOND_COMMAND: &str = "cad_mcp_respond";

/// Default fixed loopback port. Stable across launches so the endpoint shown in
/// the AI Agent settings stays valid for external agents; `YACR_MCP_PORT`
/// overrides it (0 picks an ephemeral port). If the preferred port is taken, the
/// host falls back to an ephemeral port and records `mcp.port_fallback` in the
/// status diagnostics (the settings page shows the actual URL).
pub const DEFAULT_MCP_PORT: u16 = 47653;

/// Whether `name` is one of this module's three shell commands.
pub fn is_mcp_command(name: &str) -> bool {
    matches!(
        name,
        CAD_MCP_STATUS_COMMAND | CAD_MCP_POLL_COMMAND | CAD_MCP_RESPOND_COMMAND
    )
}

/// Start the local MCP HTTP server.
///
/// Called once during startup by a `native-below` host. Binds `127.0.0.1` and
/// spawns the accept loop; no token or discovery file is written (the fixed
/// loopback URL is shown in the AI Agent settings page). Failures are recorded
/// in the status diagnostics and returned as `Err`; the commands then answer
/// `supported: false` with the named refusal.
pub fn start(shared: &Arc<Mutex<Shared>>) -> Result<(), String> {
    let preferred = std::env::var("YACR_MCP_PORT")
        .ok()
        .and_then(|value| value.trim().parse::<u16>().ok())
        .unwrap_or(DEFAULT_MCP_PORT);
    start_on_port(shared, preferred)
}

/// Start on an explicit port (tests use `0`; `start` resolves the default/env).
pub fn start_on_port(shared: &Arc<Mutex<Shared>>, preferred_port: u16) -> Result<(), String> {
    let bridge = { lock(shared).mcp.clone() };
    let mut diagnostics: Vec<String> = Vec::new();
    let listener = match std::net::TcpListener::bind(("127.0.0.1", preferred_port)) {
        Ok(listener) => listener,
        Err(error) if preferred_port != 0 => {
            diagnostics.push(format!(
                "mcp.port_fallback: {} unavailable ({error}); using an ephemeral port",
                preferred_port
            ));
            std::net::TcpListener::bind(("127.0.0.1", 0))
                .map_err(|fallback| format!("mcp.bind_failed: {fallback}"))?
        }
        Err(error) => return Err(fail_start(&bridge, format!("mcp.bind_failed: {error}"))),
    };
    let port = listener
        .local_addr()
        .map_err(|error| fail_start(&bridge, format!("mcp.bind_failed: {error}")))?
        .port();
    let url = format!("http://127.0.0.1:{port}/mcp");
    let stop = Arc::new(AtomicBool::new(false));
    http::serve(listener, bridge.clone(), stop.clone());
    bridge.mark_ready(url, diagnostics, stop);
    Ok(())
}

fn fail_start(bridge: &McpBridge, reason: String) -> String {
    bridge.mark_failed(reason.clone());
    reason
}

/// Stop the server (process exit).
pub fn shutdown(shared: &Arc<Mutex<Shared>>) {
    let bridge = { lock(shared).mcp.clone() };
    bridge.shutdown();
}

/// `cad_mcp_status` implementation.
pub fn cad_mcp_status_impl(shared: &Arc<Mutex<Shared>>) -> McpStatusFrame {
    lock(shared).mcp.status()
}

/// `cad_mcp_status`: read the bridge status.
#[tauri::command]
pub fn cad_mcp_status(shared: tauri::State<'_, ProbeShared>) -> McpStatusFrame {
    cad_mcp_status_impl(&shared.0)
}

/// `cad_mcp_poll` implementation (blocking up to `wait_ms`).
pub fn cad_mcp_poll_impl(
    shared: &Arc<Mutex<Shared>>,
    wait_ms: Option<u32>,
) -> Result<Option<McpPendingRequest>, String> {
    let bridge = { lock(shared).mcp.clone() };
    let status = bridge.status();
    if !status.supported {
        return Err(status
            .diagnostics
            .first()
            .cloned()
            .unwrap_or_else(|| "unsupported-runtime: mcp".to_string()));
    }
    let wait = std::time::Duration::from_millis(u64::from(wait_ms.unwrap_or(20_000).min(30_000)));
    Ok(bridge.poll(wait))
}

/// `cad_mcp_poll`: long-poll one pending JSON-RPC request for the plugin.
///
/// Async + `spawn_blocking`: a synchronous Tauri command runs on the GTK main
/// thread and would freeze the frame loop while waiting for a request.
#[tauri::command]
pub async fn cad_mcp_poll(
    shared: tauri::State<'_, ProbeShared>,
    wait_ms: Option<u32>,
) -> Result<Option<McpPendingRequest>, String> {
    let bridge = { lock(&shared.0).mcp.clone() };
    let status = bridge.status();
    if !status.supported {
        return Err(status
            .diagnostics
            .first()
            .cloned()
            .unwrap_or_else(|| "unsupported-runtime: mcp".to_string()));
    }
    let wait = std::time::Duration::from_millis(u64::from(wait_ms.unwrap_or(20_000).min(30_000)));
    tauri::async_runtime::spawn_blocking(move || bridge.poll(wait))
        .await
        .map_err(|error| format!("mcp.poll_failed: {error}"))
}

/// `cad_mcp_respond` implementation.
pub fn cad_mcp_respond_impl(
    shared: &Arc<Mutex<Shared>>,
    id: u64,
    response: String,
) -> Result<(), String> {
    let bridge = { lock(shared).mcp.clone() };
    bridge.respond(id, response)
}

/// `cad_mcp_respond`: hand one JSON-RPC response back to the waiting caller.
#[tauri::command]
pub fn cad_mcp_respond(
    shared: tauri::State<'_, ProbeShared>,
    id: u64,
    response: String,
) -> Result<(), String> {
    cad_mcp_respond_impl(&shared.0, id, response)
}

/// The three MCP commands as one typed handler.
pub fn register_mcp_commands<R: tauri::Runtime>(
) -> impl Fn(Invoke<R>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![cad_mcp_status, cad_mcp_poll, cad_mcp_respond]
}
