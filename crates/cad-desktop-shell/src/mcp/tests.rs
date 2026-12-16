use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cad_ui_core::launch::LaunchOptions;

use super::*;
use crate::state::{lock, new_shared, Shared};

fn http(
    port: u16,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> (u16, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    let mut request = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    for (name, value) in headers {
        request.push_str(&format!("{name}: {value}\r\n"));
    }
    request.push_str("\r\n");
    request.push_str(body);
    stream.write_all(request.as_bytes()).expect("write");
    let mut response = String::new();
    stream.read_to_string(&mut response).expect("read");
    let status = response
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .unwrap_or(0);
    let body = response
        .split_once("\r\n\r\n")
        .map(|(_, body)| body.to_string())
        .unwrap_or_default();
    (status, body)
}

fn start_test_server() -> (Arc<Mutex<Shared>>, u16) {
    let shared = new_shared(LaunchOptions::default());
    start_on_port(&shared, 0).expect("server starts");
    let status = cad_mcp_status_impl(&shared);
    assert!(
        status.supported,
        "status supported: {:?}",
        status.diagnostics
    );
    assert!(status.diagnostics.is_empty());
    let url = status.url.expect("url");
    assert!(url.starts_with("http://127.0.0.1:"));
    assert!(url.ends_with("/mcp"));
    let port: u16 = url
        .rsplit(':')
        .next()
        .and_then(|tail| tail.split('/').next())
        .and_then(|value| value.parse().ok())
        .expect("port in url");
    (shared, port)
}

#[test]
fn default_status_is_an_explicit_unsupported_refusal() {
    let shared = new_shared(LaunchOptions::default());
    let status = cad_mcp_status_impl(&shared);
    assert!(!status.supported);
    assert!(status.url.is_none());
    assert_eq!(
        status.diagnostics,
        vec!["unsupported-runtime: mcp".to_string()]
    );
    let poll = cad_mcp_poll_impl(&shared, Some(0)).expect_err("poll refuses");
    assert_eq!(poll, "unsupported-runtime: mcp");
    let value = serde_json::to_value(&status).expect("status json");
    assert!(value.get("token").is_none(), "no token on the wire");
    assert!(
        value.get("discoveryPath").is_none(),
        "no discovery file on the wire"
    );
}

#[test]
fn start_exposes_a_tokenless_loopback_endpoint_and_enforces_origin_and_method() {
    let (shared, port) = start_test_server();
    let request_body = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
    // No Authorization header is required: only loopback + Origin rejection.
    let (status, response_body) = http(
        port,
        "POST",
        "/mcp",
        &[],
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
    );
    assert_eq!(status, 202);
    assert!(response_body.is_empty());
    assert_eq!(
        http(
            port,
            "POST",
            "/mcp",
            &[("Origin", "http://evil.example")],
            request_body,
        )
        .0,
        403,
        "browser Origin is rejected"
    );
    assert_eq!(http(port, "GET", "/mcp", &[], "").0, 405);
    assert_eq!(http(port, "DELETE", "/mcp", &[], "").0, 204);
    assert_eq!(http(port, "POST", "/other", &[], request_body).0, 404);
    shutdown(&shared);
}

#[test]
fn requests_round_trip_through_the_plugin_long_poll_and_respond() {
    let (shared, port) = start_test_server();
    let poller_shared = shared.clone();
    let poller = std::thread::spawn(move || {
        let pending = cad_mcp_poll_impl(&poller_shared, Some(5_000))
            .expect("poll")
            .expect("queued request");
        assert!(pending.request.contains("\"ping\""), "{}", pending.request);
        cad_mcp_respond_impl(
            &poller_shared,
            pending.id,
            serde_json::json!({
                "jsonrpc": "2.0",
                "id": 7,
                "result": { "pong": true }
            })
            .to_string(),
        )
        .expect("respond");
    });
    let (status, body) = http(
        port,
        "POST",
        "/mcp",
        &[("Content-Type", "application/json")],
        r#"{"jsonrpc":"2.0","id":7,"method":"ping"}"#,
    );
    poller.join().expect("poller joined");
    assert_eq!(status, 200);
    let parsed: serde_json::Value = serde_json::from_str(&body).expect("json response");
    assert_eq!(parsed["id"], 7);
    assert_eq!(parsed["result"]["pong"], true);

    let unknown = cad_mcp_respond_impl(&shared, 999, "{}".to_string()).expect_err("unknown id");
    assert!(unknown.starts_with("mcp.unknown_request:"), "{unknown}");
    let invalid = {
        let bridge = { lock(&shared).mcp.clone() };
        bridge
            .respond(1, "not json".to_string())
            .expect_err("invalid response")
    };
    assert!(invalid.starts_with("mcp.invalid_response:"), "{invalid}");
    shutdown(&shared);
}

#[test]
fn an_absent_plugin_is_an_explicit_bridge_unavailable_error() {
    let (shared, port) = start_test_server();
    let (status, body) = http(
        port,
        "POST",
        "/mcp",
        &[],
        r#"{"jsonrpc":"2.0","id":3,"method":"ping"}"#,
    );
    assert_eq!(status, 200);
    let parsed: serde_json::Value = serde_json::from_str(&body).expect("json response");
    assert_eq!(parsed["id"], 3);
    assert!(parsed["error"]["message"]
        .as_str()
        .unwrap_or_default()
        .contains("mcp.bridge_unavailable"));
    shutdown(&shared);
}

#[test]
fn port_conflicts_fall_back_to_an_ephemeral_port_with_a_diagnostic() {
    let occupied = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("bind occupied");
    let occupied_port = occupied.local_addr().unwrap().port();
    let shared = new_shared(LaunchOptions::default());
    start_on_port(&shared, occupied_port).expect("start");
    let status = cad_mcp_status_impl(&shared);
    assert!(status.supported);
    assert!(status
        .diagnostics
        .iter()
        .any(|line| line.starts_with("mcp.port_fallback:")));
    let url = status.url.expect("url");
    assert!(!url.ends_with(&format!(":{occupied_port}/mcp")));
    drop(occupied);
    shutdown(&shared);
}

#[test]
fn shutdown_wakes_waiters_and_reports_stopped() {
    let (shared, _port) = start_test_server();
    let poller_shared = shared.clone();
    let poller = std::thread::spawn(move || {
        let bridge = { lock(&poller_shared).mcp.clone() };
        bridge.poll(Duration::from_secs(5))
    });
    std::thread::sleep(Duration::from_millis(50));
    shutdown(&shared);
    assert!(poller.join().unwrap().is_none());
}
