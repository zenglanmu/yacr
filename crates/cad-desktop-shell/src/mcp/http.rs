//! Minimal Streamable HTTP listener for the MCP bridge.
//!
//! One request per connection (`Connection: close`), loopback-bound, bearer
//! authenticated, Origin-rejected. JSON-RPC is not interpreted beyond deciding
//! request vs notification and extracting the request id for bridge failures.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};

use super::bridge::McpBridge;
use super::CAD_MCP_POLL_COMMAND;

const MAX_HEADER_BYTES: usize = 64 * 1024;
const MAX_BODY_BYTES: usize = 8 * 1024 * 1024;
const BRIDGE_TIMEOUT: Duration = Duration::from_secs(120);

/// Spawn the accept loop on a background thread.
pub(super) fn serve(
    listener: TcpListener,
    bridge: McpBridge,
    token: String,
    stop: Arc<AtomicBool>,
) {
    let _ = listener.set_nonblocking(true);
    std::thread::Builder::new()
        .name("yacr-mcp-http".to_string())
        .spawn(move || accept_loop(listener, bridge, token, stop))
        .ok();
}

fn accept_loop(listener: TcpListener, bridge: McpBridge, token: String, stop: Arc<AtomicBool>) {
    loop {
        if stop.load(Ordering::Relaxed) {
            return;
        }
        match listener.accept() {
            Ok((stream, _)) => {
                let bridge = bridge.clone();
                let token = token.clone();
                std::thread::spawn(move || {
                    let _ = handle_connection(stream, &bridge, &token);
                });
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(_) => std::thread::sleep(Duration::from_millis(10)),
        }
    }
}

struct Request {
    method: String,
    path: String,
    headers: std::collections::HashMap<String, String>,
    body: Vec<u8>,
}

fn find_header_end(buffer: &[u8]) -> Option<usize> {
    buffer.windows(4).position(|window| window == b"\r\n\r\n")
}

fn read_request(stream: &mut TcpStream) -> Result<Request, String> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 4096];
    let header_end = loop {
        if let Some(position) = find_header_end(&buffer) {
            break position;
        }
        if buffer.len() > MAX_HEADER_BYTES {
            return Err("mcp.http_header_too_large".to_string());
        }
        let read = stream
            .read(&mut chunk)
            .map_err(|error| format!("mcp.http_read_failed: {error}"))?;
        if read == 0 {
            return Err("mcp.http_closed".to_string());
        }
        buffer.extend_from_slice(&chunk[..read]);
    };
    let head = String::from_utf8_lossy(&buffer[..header_end]).to_string();
    let mut lines = head.split("\r\n");
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let raw_target = parts.next().unwrap_or("");
    let path = raw_target
        .split('?')
        .next()
        .unwrap_or(raw_target)
        .to_string();
    let mut headers = std::collections::HashMap::new();
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            headers.insert(name.trim().to_ascii_lowercase(), value.trim().to_string());
        }
    }
    let content_length = headers
        .get("content-length")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(0);
    if content_length > MAX_BODY_BYTES {
        return Err("mcp.http_body_too_large".to_string());
    }
    if headers
        .get("expect")
        .is_some_and(|value| value.eq_ignore_ascii_case("100-continue"))
    {
        let _ = stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n");
    }
    let body_start = header_end + 4;
    let mut body: Vec<u8> = buffer[body_start..].to_vec();
    while body.len() < content_length {
        let remaining = content_length - body.len();
        let want = remaining.min(chunk.len());
        let read = stream
            .read(&mut chunk[..want])
            .map_err(|error| format!("mcp.http_read_failed: {error}"))?;
        if read == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..read]);
    }
    body.truncate(content_length);
    Ok(Request {
        method,
        path,
        headers,
        body,
    })
}

fn write_response(
    stream: &mut TcpStream,
    status: &str,
    extra_headers: &[(&str, &str)],
    body: &[u8],
) {
    let mut out = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n",
        body.len()
    );
    for (name, value) in extra_headers {
        out.push_str(&format!("{name}: {value}\r\n"));
    }
    out.push_str("\r\n");
    let _ = stream.write_all(out.as_bytes());
    if !body.is_empty() {
        let _ = stream.write_all(body);
    }
    let _ = stream.flush();
}

fn json_response(stream: &mut TcpStream, status: &str, body: &Value) {
    let text = serde_json::to_string(body).unwrap_or_else(|_| "{}".to_string());
    write_response(
        stream,
        status,
        &[("Content-Type", "application/json")],
        text.as_bytes(),
    );
}

fn error_body(id: Value, code: i64, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": code, "message": message }
    })
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for (a, b) in left.iter().zip(right.iter()) {
        diff |= a ^ b;
    }
    diff == 0
}

fn authorized(headers: &std::collections::HashMap<String, String>, token: &str) -> bool {
    let Some(value) = headers.get("authorization") else {
        return false;
    };
    let Some(provided) = value.strip_prefix("Bearer ") else {
        return false;
    };
    constant_time_eq(provided.trim().as_bytes(), token.as_bytes())
}

fn handle_connection(mut stream: TcpStream, bridge: &McpBridge, token: &str) -> Result<(), String> {
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
    let request = match read_request(&mut stream) {
        Ok(request) => request,
        Err(reason) => {
            json_response(
                &mut stream,
                "400 Bad Request",
                &error_body(Value::Null, -32700, &reason),
            );
            return Ok(());
        }
    };
    if request.headers.contains_key("origin") {
        json_response(
            &mut stream,
            "403 Forbidden",
            &error_body(
                Value::Null,
                -32001,
                "mcp.origin_rejected: browser origins are refused",
            ),
        );
        return Ok(());
    }
    if request.path != "/mcp" {
        json_response(
            &mut stream,
            "404 Not Found",
            &error_body(Value::Null, -32004, "mcp.not_found: use /mcp"),
        );
        return Ok(());
    }
    if !authorized(&request.headers, token) {
        write_response(
            &mut stream,
            "401 Unauthorized",
            &[
                ("Content-Type", "application/json"),
                ("WWW-Authenticate", "Bearer"),
            ],
            serde_json::to_string(&error_body(
                Value::Null,
                -32001,
                "mcp.unauthorized: missing or invalid bearer token",
            ))
            .unwrap_or_default()
            .as_bytes(),
        );
        return Ok(());
    }
    match request.method.as_str() {
        "GET" => {
            json_response(
                &mut stream,
                "405 Method Not Allowed",
                &error_body(
                    Value::Null,
                    -32000,
                    "mcp.method_not_allowed: POST /mcp only (no server-initiated SSE stream)",
                ),
            );
            Ok(())
        }
        "DELETE" => {
            write_response(&mut stream, "204 No Content", &[], &[]);
            Ok(())
        }
        "POST" => handle_post(&mut stream, bridge, request),
        _ => {
            json_response(
                &mut stream,
                "405 Method Not Allowed",
                &error_body(
                    Value::Null,
                    -32000,
                    "mcp.method_not_allowed: POST /mcp only",
                ),
            );
            Ok(())
        }
    }
}

fn handle_post(stream: &mut TcpStream, bridge: &McpBridge, request: Request) -> Result<(), String> {
    let Ok(body_text) = String::from_utf8(request.body.clone()) else {
        json_response(
            stream,
            "400 Bad Request",
            &error_body(Value::Null, -32700, "mcp.invalid_utf8"),
        );
        return Ok(());
    };
    let parsed: Value = match serde_json::from_str(&body_text) {
        Ok(value) => value,
        Err(error) => {
            json_response(
                stream,
                "400 Bad Request",
                &error_body(Value::Null, -32700, &format!("mcp.parse_error: {error}")),
            );
            return Ok(());
        }
    };
    let Some(object) = parsed.as_object() else {
        json_response(
            stream,
            "400 Bad Request",
            &error_body(Value::Null, -32600, "mcp.invalid_request"),
        );
        return Ok(());
    };
    let method = object.get("method").and_then(|value| value.as_str());
    if method.is_none() || object.get("jsonrpc").and_then(|value| value.as_str()) != Some("2.0") {
        let id = object.get("id").cloned().unwrap_or(Value::Null);
        json_response(
            stream,
            "400 Bad Request",
            &error_body(id, -32600, "mcp.invalid_request"),
        );
        return Ok(());
    }
    let id = object.get("id").cloned().unwrap_or(Value::Null);
    let is_notification = object.get("id").is_none() || id.is_null();
    if is_notification {
        // Notifications are accepted without entering the plugin queue.
        // `notifications/initialized` is the normal one; anything else is still
        // a notification by JSON-RPC.
        write_response(stream, "202 Accepted", &[], &[]);
        return Ok(());
    }
    match bridge.call(body_text, BRIDGE_TIMEOUT) {
        Ok(response) => {
            write_response(
                stream,
                "200 OK",
                &[("Content-Type", "application/json")],
                response.as_bytes(),
            );
            Ok(())
        }
        Err(reason) => {
            let message = if reason.starts_with("mcp.bridge_timeout") {
                format!("{reason} (plugin poll: {CAD_MCP_POLL_COMMAND})")
            } else {
                reason
            };
            json_response(stream, "200 OK", &error_body(id, -32603, &message));
            Ok(())
        }
    }
}
