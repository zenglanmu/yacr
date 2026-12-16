use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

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
    configure_supported(&shared);
    start_on_port(&shared, 0).expect("server starts");
    let status = cad_mcp_status_impl(&shared);
    assert!(
        status.supported,
        "status supported: {:?}",
        status.diagnostics
    );
    assert!(status.running);
    assert!(status.diagnostics.is_empty());
    assert_eq!(status.bind_addr.as_deref(), Some("127.0.0.1"));
    let url = status.url.clone().expect("url");
    let port = status.port.expect("port");
    assert!(url.starts_with("http://127.0.0.1:"));
    assert_eq!(url, format!("http://127.0.0.1:{port}/mcp"));
    (shared, port)
}

fn assert_status_shape(value: &serde_json::Value) {
    let object = value.as_object().expect("status object");
    for key in [
        "supported",
        "running",
        "url",
        "bindAddr",
        "port",
        "diagnostics",
    ] {
        assert!(object.contains_key(key), "missing key {key}: {value}");
    }
    assert!(value.get("token").is_none(), "no token on the wire");
    assert!(
        value.get("discoveryPath").is_none(),
        "no discovery file on the wire"
    );
}

#[test]
fn default_status_is_an_explicit_unsupported_refusal() {
    let shared = new_shared(LaunchOptions::default());
    let status = cad_mcp_status_impl(&shared);
    assert!(!status.supported);
    assert!(!status.running);
    assert!(status.url.is_none());
    assert!(status.bind_addr.is_none());
    assert!(status.port.is_none());
    assert_eq!(
        status.diagnostics,
        vec!["unsupported-runtime: mcp".to_string()]
    );
    let poll = cad_mcp_poll_impl(&shared, Some(0)).expect_err("poll refuses");
    assert_eq!(poll, "unsupported-runtime: mcp");
    let start = cad_mcp_start_impl(&shared, None, Some(0)).expect_err("start refuses");
    assert_eq!(start, "unsupported-runtime: mcp");
    let stop = cad_mcp_stop_impl(&shared).expect_err("stop refuses");
    assert_eq!(stop, "unsupported-runtime: mcp");
    assert!(!cad_mcp_status_impl(&shared).supported);
    let value = serde_json::to_value(&status).expect("status json");
    assert_status_shape(&value);
    assert_eq!(value["supported"], false);
    assert_eq!(value["running"], false);
    assert!(value["url"].is_null());
    assert!(value["bindAddr"].is_null());
    assert!(value["port"].is_null());
}

#[test]
fn configure_supported_yields_supported_stopped_status_without_starting_a_listener() {
    let shared = new_shared(LaunchOptions::default());
    configure_supported(&shared);
    let status = cad_mcp_status_impl(&shared);
    assert!(status.supported);
    assert!(!status.running);
    assert!(status.url.is_none());
    assert!(status.bind_addr.is_none());
    assert!(status.port.is_none());
    assert!(status.diagnostics.is_empty());
    let poll = cad_mcp_poll_impl(&shared, Some(0)).expect_err("poll reports stopped");
    assert_eq!(poll, "mcp.stopped");
    let value = serde_json::to_value(&status).expect("status json");
    assert_status_shape(&value);
    assert_eq!(value["supported"], true);
    assert_eq!(value["running"], false);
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
    configure_supported(&shared);
    start_on_port(&shared, occupied_port).expect("start");
    let status = cad_mcp_status_impl(&shared);
    assert!(status.supported);
    assert!(status.running);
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
fn start_validates_bad_bind_and_rejects_already_running() {
    let shared = new_shared(LaunchOptions::default());
    configure_supported(&shared);
    let bad = cad_mcp_start_impl(&shared, Some("not-an-ip".to_string()), Some(0))
        .expect_err("bad bind is rejected");
    assert!(bad.starts_with("mcp.invalid_bind:"), "{bad}");
    let status = cad_mcp_status_impl(&shared);
    assert!(status.supported);
    assert!(!status.running);
    assert!(status.url.is_none());

    let started = cad_mcp_start_impl(&shared, None, Some(0)).expect("start");
    assert!(started.supported);
    assert!(started.running);
    assert_eq!(started.bind_addr.as_deref(), Some("127.0.0.1"));
    let port = started.port.expect("port");
    assert_eq!(
        started.url.as_deref(),
        Some(format!("http://127.0.0.1:{port}/mcp").as_str())
    );
    let again = cad_mcp_start_impl(&shared, None, Some(0)).expect_err("already running");
    assert!(again.starts_with("mcp.already_running"), "{again}");
    let still = cad_mcp_status_impl(&shared);
    assert!(still.running);
    assert_eq!(still.port, Some(port));
    assert_eq!(still.url, started.url);
    shutdown(&shared);
}

#[test]
fn stop_yields_stopped_status_and_poll_returns_stopped() {
    let (shared, _port) = start_test_server();
    let stopped = cad_mcp_stop_impl(&shared).expect("stop");
    assert!(stopped.supported);
    assert!(!stopped.running);
    assert!(stopped.url.is_none());
    assert!(stopped.bind_addr.is_none());
    assert!(stopped.port.is_none());
    assert!(stopped.diagnostics.is_empty());
    let status = cad_mcp_status_impl(&shared);
    assert_eq!(status.supported, stopped.supported);
    assert_eq!(status.running, stopped.running);
    assert_eq!(status.url, stopped.url);
    assert_eq!(status.bind_addr, stopped.bind_addr);
    assert_eq!(status.port, stopped.port);
    assert_eq!(status.diagnostics, stopped.diagnostics);
    let poll = cad_mcp_poll_impl(&shared, Some(0)).expect_err("poll reports stopped");
    assert_eq!(poll, "mcp.stopped");
    // Stopping an already stopped server is idempotent.
    let again = cad_mcp_stop_impl(&shared).expect("second stop");
    assert_eq!(again.running, false);
    assert!(again.supported);
}

#[test]
fn stop_then_immediate_restart_on_same_port_succeeds() {
    let shared = new_shared(LaunchOptions::default());
    configure_supported(&shared);
    let first =
        cad_mcp_start_impl(&shared, Some("127.0.0.1".to_string()), Some(0)).expect("first start");
    let port = first.port.expect("port");
    cad_mcp_stop_impl(&shared).expect("stop");
    let restarted = cad_mcp_start_impl(&shared, Some("127.0.0.1".to_string()), Some(port))
        .expect("immediate restart on same port");
    assert!(restarted.running);
    assert_eq!(restarted.port, Some(port));
    assert_eq!(restarted.bind_addr.as_deref(), Some("127.0.0.1"));
    assert!(
        restarted.diagnostics.is_empty(),
        "no fallback expected: {:?}",
        restarted.diagnostics
    );
    cad_mcp_stop_impl(&shared).expect("stop after restart");
}

#[test]
fn explicit_wildcard_bind_is_accepted() {
    let shared = new_shared(LaunchOptions::default());
    configure_supported(&shared);
    let status = cad_mcp_start_impl(&shared, Some("0.0.0.0".to_string()), Some(0))
        .expect("wildcard bind accepted");
    assert!(status.supported);
    assert!(status.running);
    assert_eq!(status.bind_addr.as_deref(), Some("0.0.0.0"));
    let port = status.port.expect("port");
    assert_eq!(
        status.url.as_deref(),
        Some(format!("http://0.0.0.0:{port}/mcp").as_str())
    );
    cad_mcp_stop_impl(&shared).expect("stop");
}

#[test]
fn endpoint_url_brackets_ipv6_addresses() {
    let ipv6: IpAddr = "::1".parse().expect("ipv6");
    assert_eq!(endpoint_url(ipv6, 47653), "http://[::1]:47653/mcp");
    let wildcard: IpAddr = "::".parse().expect("wildcard ipv6");
    assert_eq!(endpoint_url(wildcard, 1234), "http://[::]:1234/mcp");
    let ipv4: IpAddr = "127.0.0.1".parse().expect("ipv4");
    assert_eq!(endpoint_url(ipv4, 47653), "http://127.0.0.1:47653/mcp");
    let wildcard4: IpAddr = "0.0.0.0".parse().expect("wildcard ipv4");
    assert_eq!(endpoint_url(wildcard4, 47653), "http://0.0.0.0:47653/mcp");
}

#[test]
fn stop_wakes_in_flight_bridge_calls_promptly() {
    let (shared, _port) = start_test_server();
    // Mark the plugin as attached without waiting long.
    assert!(cad_mcp_poll_impl(&shared, Some(0)).expect("poll").is_none());
    let caller_shared = shared.clone();
    let caller = std::thread::spawn(move || {
        let bridge = { lock(&caller_shared).mcp.clone() };
        bridge.call(
            r#"{"jsonrpc":"2.0","id":9,"method":"ping"}"#.to_string(),
            Duration::from_secs(120),
        )
    });
    std::thread::sleep(Duration::from_millis(50));
    let started = Instant::now();
    cad_mcp_stop_impl(&shared).expect("stop");
    let result = caller.join().expect("caller joined");
    assert!(result.is_err(), "in-flight call must fail on stop");
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "stop interrupted the call promptly"
    );
}

#[test]
fn shutdown_wakes_waiters_and_reports_stopped() {
    let (shared, _port) = start_test_server();
    let poller_shared = shared.clone();
    let poller = std::thread::spawn(move || cad_mcp_poll_impl(&poller_shared, Some(5_000)));
    std::thread::sleep(Duration::from_millis(50));
    shutdown(&shared);
    let result = poller.join().unwrap();
    assert_eq!(result.expect_err("stopped poll"), "mcp.stopped");
}
