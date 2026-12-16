use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use cad_ui_core::launch::LaunchOptions;

use super::*;
use crate::state::{new_shared, Shared};

fn temp_discovery(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir()
        .join(format!("yacr-mcp-test-{}-{nanos}", std::process::id()))
        .join(name)
}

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

fn start_test_server(name: &str) -> (std::sync::Arc<Mutex<Shared>>, PathBuf, u16, String) {
    let path = temp_discovery(name);
    let shared = new_shared(LaunchOptions::default());
    start_on_port(&shared, &path, 0).expect("server starts");
    let status = cad_mcp_status_impl(&shared);
    assert!(
        status.supported,
        "status supported: {:?}",
        status.diagnostics
    );
    let url = status.url.expect("url");
    let port: u16 = url
        .rsplit(':')
        .next()
        .and_then(|tail| tail.split('/').next())
        .and_then(|value| value.parse().ok())
        .expect("port in url");
    let token = status.token.expect("token");
    (shared, path, port, token)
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
}

#[test]
fn start_writes_a_private_discovery_file_and_enforces_auth_origin_and_method() {
    let (shared, path, port, token) = start_test_server("http");
    let discovery = std::fs::read_to_string(&path).expect("discovery file");
    let value: serde_json::Value = serde_json::from_str(&discovery).expect("json");
    assert_eq!(value["version"], 1);
    assert_eq!(value["url"], format!("http://127.0.0.1:{port}/mcp"));
    assert_eq!(value["token"], token.as_str());
    assert_eq!(value["pid"], std::process::id());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "token-bearing discovery is owner-only");
    }

    let body = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
    assert_eq!(
        http(port, "POST", "/mcp", &[], body).0,
        401,
        "missing bearer token"
    );
    assert_eq!(
        http(
            port,
            "POST",
            "/mcp",
            &[("Authorization", "Bearer wrong")],
            body
        )
        .0,
        401
    );
    assert_eq!(
        http(
            port,
            "POST",
            "/mcp",
            &[
                ("Authorization", &format!("Bearer {token}")),
                ("Origin", "http://evil.example"),
            ],
            body
        )
        .0,
        403,
        "browser Origin is rejected"
    );
    assert_eq!(
        http(
            port,
            "GET",
            "/mcp",
            &[("Authorization", &format!("Bearer {token}"))],
            ""
        )
        .0,
        405
    );
    let (status, body) = http(
        port,
        "POST",
        "/mcp",
        &[("Authorization", &format!("Bearer {token}"))],
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
    );
    assert_eq!(status, 202);
    assert!(body.is_empty());
    shutdown(&shared);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn requests_round_trip_through_the_plugin_long_poll_and_respond() {
    let (shared, path, port, token) = start_test_server("roundtrip");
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
        &[
            ("Authorization", &format!("Bearer {token}")),
            ("Content-Type", "application/json"),
        ],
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
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn an_absent_plugin_is_an_explicit_bridge_unavailable_error() {
    let (shared, path, port, token) = start_test_server("absent");
    let (status, body) = http(
        port,
        "POST",
        "/mcp",
        &[("Authorization", &format!("Bearer {token}"))],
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
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn token_is_stable_across_restarts_and_port_conflicts_are_reported() {
    let path = temp_discovery("restart");
    let first_shared = new_shared(LaunchOptions::default());
    start_on_port(&first_shared, &path, 0).expect("first start");
    let first_token = cad_mcp_status_impl(&first_shared).token.expect("token");
    shutdown(&first_shared);

    // Occupy a concrete port, then ask the next start to prefer it.
    let occupied = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("bind occupied");
    let occupied_port = occupied.local_addr().unwrap().port();
    let second_shared = new_shared(LaunchOptions::default());
    start_on_port(&second_shared, &path, occupied_port).expect("second start");
    let second = cad_mcp_status_impl(&second_shared);
    assert_eq!(second.token.as_deref(), Some(first_token.as_str()));
    assert!(second
        .diagnostics
        .iter()
        .any(|line| line.starts_with("mcp.port_fallback:")));
    let url = second.url.expect("url");
    assert!(!url.ends_with(&format!(":{occupied_port}/mcp")));
    drop(occupied);
    shutdown(&second_shared);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn shutdown_wakes_waiters_and_reports_stopped() {
    let (shared, path, _port, _token) = start_test_server("shutdown");
    let poller_shared = shared.clone();
    let poller = std::thread::spawn(move || {
        let bridge = { lock(&poller_shared).mcp.clone() };
        bridge.poll(Duration::from_secs(5))
    });
    std::thread::sleep(Duration::from_millis(50));
    shutdown(&shared);
    assert!(poller.join().unwrap().is_none());
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}
