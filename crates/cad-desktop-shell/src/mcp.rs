//! Local MCP (Model Context Protocol) bridge for external agents.
//!
//! The AI Agent plugin already owns the model-facing CAD capabilities. This
//! module exposes the **same** tools over MCP so third-party agents (OpenCode,
//! Codex, …) can drive the running application without using the built-in chat.
//!
//! Transport: one **Streamable HTTP** endpoint (`POST /mcp`), no token and no
//! discovery file (the endpoint URL is shown in the AI Agent settings page).
//! Browser `Origin` headers are still refused for DNS-rebinding protection.
//! Request bodies are forwarded verbatim to the WebView plugin through the
//! `cad_mcp_poll` / `cad_mcp_respond` long-poll pair, so JSON-RPC/MCP semantics
//! and tool execution live in one place (the plugin) and never fork a second
//! implementation in Rust. Notifications get `202 Accepted` here without
//! entering the plugin queue; `GET /mcp` is `405` (no server-initiated SSE
//! stream); `DELETE /mcp` is `204`.
//!
//! Carrier gate: a `native-below` host marks the capability supported with
//! [`configure_supported`] (Linux does this at startup) but the listener only
//! starts on an explicit [`cad_mcp_start_impl`] call (`cad_mcp_start` from the
//! plugin UI) and stops with [`cad_mcp_stop_impl`]. Every other carrier keeps
//! the default `supported: false` status (`unsupported-runtime: mcp`), and the
//! plugin never starts polling when status is unsupported. The Web read-only
//! viewer never loads the plugin and refuses the commands by name.

mod bridge;
mod http;
#[cfg(test)]
mod tests;

use std::net::{IpAddr, SocketAddr, TcpListener};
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
/// `cad_mcp_start`: explicitly start the local MCP listener.
pub const CAD_MCP_START_COMMAND: &str = "cad_mcp_start";
/// `cad_mcp_stop`: explicitly stop the local MCP listener.
pub const CAD_MCP_STOP_COMMAND: &str = "cad_mcp_stop";

/// Default fixed loopback bind address.
pub const DEFAULT_MCP_BIND_ADDR: &str = "127.0.0.1";

/// Default fixed loopback port. Stable across launches so the endpoint shown in
/// the AI Agent settings stays valid for external agents; `YACR_MCP_PORT`
/// overrides it (0 picks an ephemeral port). If the preferred port is taken, the
/// host falls back to an ephemeral port and records `mcp.port_fallback` in the
/// status diagnostics (the settings page shows the actual URL).
pub const DEFAULT_MCP_PORT: u16 = 47653;

/// Whether `name` is one of this module's five shell commands.
pub fn is_mcp_command(name: &str) -> bool {
    matches!(
        name,
        CAD_MCP_STATUS_COMMAND
            | CAD_MCP_POLL_COMMAND
            | CAD_MCP_RESPOND_COMMAND
            | CAD_MCP_START_COMMAND
            | CAD_MCP_STOP_COMMAND
    )
}

/// Mark the MCP capability supported on this carrier **without** starting the
/// listener. The listener only starts on an explicit `cad_mcp_start`.
pub fn configure_supported(shared: &Arc<Mutex<Shared>>) {
    let bridge = { lock(shared).mcp.clone() };
    bridge.mark_supported();
}

/// Start the local MCP HTTP server with default bind address and port.
///
/// Kept for programmatic callers/tests; the Tauri command path is
/// [`cad_mcp_start_impl`].
pub fn start(shared: &Arc<Mutex<Shared>>) -> Result<(), String> {
    start_with_options(shared, None, None).map(|_| ())
}

/// Start on an explicit port with the default loopback bind address (tests use
/// `0`).
pub fn start_on_port(shared: &Arc<Mutex<Shared>>, preferred_port: u16) -> Result<(), String> {
    start_with_options(shared, None, Some(preferred_port)).map(|_| ())
}

fn resolve_port(port: Option<u16>) -> u16 {
    if let Some(port) = port {
        return port;
    }
    std::env::var("YACR_MCP_PORT")
        .ok()
        .and_then(|value| value.trim().parse::<u16>().ok())
        .unwrap_or(DEFAULT_MCP_PORT)
}

fn parse_bind_addr(bind_addr: Option<String>) -> Result<IpAddr, String> {
    let raw = bind_addr.unwrap_or_else(|| DEFAULT_MCP_BIND_ADDR.to_string());
    raw.trim()
        .parse::<IpAddr>()
        .map_err(|error| format!("mcp.invalid_bind: {raw:?} is not an IP address ({error})"))
}

fn endpoint_url(ip: IpAddr, port: u16) -> String {
    let host = if ip.is_ipv6() {
        format!("[{ip}]")
    } else {
        ip.to_string()
    };
    format!("http://{host}:{port}/mcp")
}

/// Start the local MCP HTTP server on an explicit bind address/port.
///
/// `bind_addr` defaults to `127.0.0.1` and `port` to `YACR_MCP_PORT` (or
/// [`DEFAULT_MCP_PORT`]). Any valid IP address is accepted (including wildcard
/// `0.0.0.0` / `::`); the caller warns, and there is no backend auth. A busy
/// non-zero port falls back to an ephemeral port with `mcp.port_fallback`.
pub fn start_with_options(
    shared: &Arc<Mutex<Shared>>,
    bind_addr: Option<String>,
    port: Option<u16>,
) -> Result<McpStatusFrame, String> {
    let bridge = { lock(shared).mcp.clone() };
    let lifecycle = bridge.lifecycle_lock();
    let _guard = lifecycle
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let status = bridge.status();
    if !status.supported {
        return Err(status
            .diagnostics
            .first()
            .cloned()
            .unwrap_or_else(|| "unsupported-runtime: mcp".to_string()));
    }
    if status.running {
        return Err(format!(
            "mcp.already_running: {}",
            status
                .url
                .as_deref()
                .unwrap_or("the server is already listening")
        ));
    }
    let ip = parse_bind_addr(bind_addr)?;
    let requested_port = resolve_port(port);
    let mut diagnostics: Vec<String> = Vec::new();
    let listener = match TcpListener::bind(SocketAddr::new(ip, requested_port)) {
        Ok(listener) => listener,
        Err(error) if requested_port != 0 => {
            diagnostics.push(format!(
                "mcp.port_fallback: {requested_port} unavailable ({error}); using an ephemeral port"
            ));
            TcpListener::bind(SocketAddr::new(ip, 0))
                .map_err(|fallback| fail_start(&bridge, format!("mcp.bind_failed: {fallback}")))?
        }
        Err(error) => return Err(fail_start(&bridge, format!("mcp.bind_failed: {error}"))),
    };
    let local = listener
        .local_addr()
        .map_err(|error| fail_start(&bridge, format!("mcp.bind_failed: {error}")))?;
    let actual_port = local.port();
    let bind_ip = local.ip();
    let url = endpoint_url(bind_ip, actual_port);
    let stop = Arc::new(AtomicBool::new(false));
    let handle = http::serve(listener, bridge.clone(), stop.clone())
        .map_err(|error| fail_start(&bridge, format!("mcp.listen_failed: {error}")))?;
    bridge.mark_ready(
        url,
        bind_ip.to_string(),
        actual_port,
        diagnostics,
        stop,
        handle,
    );
    Ok(bridge.status())
}

fn fail_start(bridge: &McpBridge, reason: String) -> String {
    bridge.mark_failed(reason.clone());
    reason
}

/// Stop the listener promptly and reset the status to "supported, not running".
///
/// Joins the accept thread so the listening socket is closed before returning
/// (an immediate restart on the same port succeeds).
pub fn cad_mcp_stop_impl(shared: &Arc<Mutex<Shared>>) -> Result<McpStatusFrame, String> {
    let bridge = { lock(shared).mcp.clone() };
    let lifecycle = bridge.lifecycle_lock();
    let _guard = lifecycle
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let status = bridge.status();
    if !status.supported {
        return Err(status
            .diagnostics
            .first()
            .cloned()
            .unwrap_or_else(|| "unsupported-runtime: mcp".to_string()));
    }
    if let Some(handle) = bridge.stop() {
        let _ = handle.join();
    }
    Ok(bridge.status())
}

/// `cad_mcp_start` implementation.
pub fn cad_mcp_start_impl(
    shared: &Arc<Mutex<Shared>>,
    bind_addr: Option<String>,
    port: Option<u16>,
) -> Result<McpStatusFrame, String> {
    start_with_options(shared, bind_addr, port)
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

/// `cad_mcp_start`: explicitly start the local MCP listener.
#[tauri::command]
pub fn cad_mcp_start(
    shared: tauri::State<'_, ProbeShared>,
    bind_addr: Option<String>,
    port: Option<u16>,
) -> Result<McpStatusFrame, String> {
    cad_mcp_start_impl(&shared.0, bind_addr, port)
}

/// `cad_mcp_stop`: explicitly stop the local MCP listener.
#[tauri::command]
pub fn cad_mcp_stop(shared: tauri::State<'_, ProbeShared>) -> Result<McpStatusFrame, String> {
    cad_mcp_stop_impl(&shared.0)
}

/// `cad_mcp_poll` implementation (blocking up to `wait_ms`).
pub fn cad_mcp_poll_impl(
    shared: &Arc<Mutex<Shared>>,
    wait_ms: Option<u32>,
) -> Result<Option<McpPendingRequest>, String> {
    let bridge = { lock(shared).mcp.clone() };
    let wait = std::time::Duration::from_millis(u64::from(wait_ms.unwrap_or(20_000).min(30_000)));
    bridge.poll(wait)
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
    let wait = std::time::Duration::from_millis(u64::from(wait_ms.unwrap_or(20_000).min(30_000)));
    tauri::async_runtime::spawn_blocking(move || bridge.poll(wait))
        .await
        .map_err(|error| format!("mcp.poll_failed: {error}"))?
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

/// The five MCP commands as one typed handler.
pub fn register_mcp_commands<R: tauri::Runtime>(
) -> impl Fn(Invoke<R>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        cad_mcp_status,
        cad_mcp_start,
        cad_mcp_stop,
        cad_mcp_poll,
        cad_mcp_respond
    ]
}
