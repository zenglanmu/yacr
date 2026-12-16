//! Request/response bridge between the MCP HTTP listener and the WebView plugin.
//!
//! Long-poll queue (`cad_mcp_poll`) plus per-request response slots
//! (`cad_mcp_respond`). One `Mutex<Inner>` + two condvars; HTTP caller threads
//! wait on their own reply slot, never holding the shared shell lock.

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;

/// Status projected by `cad_mcp_status`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpStatusFrame {
    pub supported: bool,
    pub url: Option<String>,
    pub token: Option<String>,
    pub discovery_path: Option<String>,
    pub diagnostics: Vec<String>,
}

/// One pending JSON-RPC request handed to the plugin by `cad_mcp_poll`.
#[derive(Debug, Clone, Serialize)]
pub struct McpPendingRequest {
    pub id: u64,
    pub request: String,
}

#[derive(Default)]
struct ReplySlot {
    value: Mutex<Option<String>>,
    ready: Condvar,
}

struct Inner {
    queue: VecDeque<McpPendingRequest>,
    replies: HashMap<u64, Arc<ReplySlot>>,
    next_id: u64,
    status: McpStatusFrame,
    plugin_connected: bool,
    stopped: bool,
    server_stop: Option<Arc<AtomicBool>>,
}

impl Default for Inner {
    fn default() -> Self {
        Self {
            queue: VecDeque::new(),
            replies: HashMap::new(),
            next_id: 1,
            status: McpStatusFrame {
                supported: false,
                url: None,
                token: None,
                discovery_path: None,
                diagnostics: vec!["unsupported-runtime: mcp".to_string()],
            },
            plugin_connected: false,
            stopped: false,
            server_stop: None,
        }
    }
}

/// Shared MCP bridge handle stored on [`crate::state::Shared`].
#[derive(Clone, Default)]
pub struct McpBridge {
    inner: Arc<Mutex<Inner>>,
    request_ready: Arc<Condvar>,
    connect_ready: Arc<Condvar>,
}

impl McpBridge {
    /// Current status snapshot.
    pub fn status(&self) -> McpStatusFrame {
        self.inner.lock().unwrap().status.clone()
    }

    /// Record a successful start (listener bound, discovery file written).
    pub(crate) fn mark_ready(
        &self,
        url: String,
        token: String,
        discovery_path: String,
        diagnostics: Vec<String>,
        server_stop: Arc<AtomicBool>,
    ) {
        let mut inner = self.inner.lock().unwrap();
        inner.status = McpStatusFrame {
            supported: true,
            url: Some(url),
            token: Some(token),
            discovery_path: Some(discovery_path),
            diagnostics,
        };
        inner.server_stop = Some(server_stop);
        inner.stopped = false;
    }

    /// Record a failed start: the capability stays explicitly unsupported.
    pub(crate) fn mark_failed(&self, reason: String) {
        let mut inner = self.inner.lock().unwrap();
        inner.status = McpStatusFrame {
            supported: false,
            url: None,
            token: None,
            discovery_path: None,
            diagnostics: vec![reason],
        };
    }

    /// Stop accepting work (host exit).
    pub fn shutdown(&self) {
        let mut inner = self.inner.lock().unwrap();
        inner.stopped = true;
        inner.plugin_connected = false;
        if let Some(stop) = inner.server_stop.as_ref() {
            stop.store(true, Ordering::Relaxed);
        }
        inner.queue.clear();
        let replies: Vec<Arc<ReplySlot>> = inner.replies.drain().map(|(_, slot)| slot).collect();
        drop(inner);
        self.request_ready.notify_all();
        self.connect_ready.notify_all();
        for slot in replies {
            slot.ready.notify_all();
        }
    }

    /// Long-poll one queued request for the plugin (blocks up to `wait`).
    pub fn poll(&self, wait: Duration) -> Option<McpPendingRequest> {
        let deadline = Instant::now() + wait;
        let mut inner = self.inner.lock().unwrap();
        if !inner.stopped {
            inner.plugin_connected = true;
            self.connect_ready.notify_all();
        }
        loop {
            if let Some(request) = inner.queue.pop_front() {
                self.connect_ready.notify_all();
                return Some(request);
            }
            if inner.stopped || Instant::now() >= deadline {
                return None;
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return None;
            }
            let (guard, _) = self.request_ready.wait_timeout(inner, remaining).unwrap();
            inner = guard;
        }
    }

    /// Queue one JSON-RPC request and wait for the plugin's response.
    pub fn call(&self, body: String, wait: Duration) -> Result<String, String> {
        let slot = Arc::new(ReplySlot::default());
        let id = {
            let mut inner = self.inner.lock().unwrap();
            if inner.stopped {
                return Err("mcp.bridge_unavailable: server stopped".to_string());
            }
            // Give a just-loading WebView plugin a short window to attach; an
            // absent plugin is an explicit refusal, not a 90 s hang.
            let attach_deadline = Instant::now() + Duration::from_secs(3);
            while !inner.plugin_connected {
                let now = Instant::now();
                if now >= attach_deadline {
                    return Err(
                        "mcp.bridge_unavailable: the ai-agent plugin is not connected".to_string(),
                    );
                }
                let (guard, _) = self
                    .connect_ready
                    .wait_timeout(inner, attach_deadline - now)
                    .unwrap();
                inner = guard;
            }
            let id = inner.next_id;
            inner.next_id = inner.next_id.wrapping_add(1).max(1);
            inner
                .queue
                .push_back(McpPendingRequest { id, request: body });
            inner.replies.insert(id, slot.clone());
            id
        };
        self.request_ready.notify_all();

        let deadline = Instant::now() + wait;
        let mut guard = slot.value.lock().unwrap();
        loop {
            if let Some(response) = guard.take() {
                return Ok(response);
            }
            let now = Instant::now();
            if now >= deadline || self.inner.lock().unwrap().stopped {
                break;
            }
            let (next, _) = slot
                .ready
                .wait_timeout(guard, deadline.saturating_duration_since(now))
                .unwrap();
            guard = next;
        }
        drop(guard);
        let mut inner = self.inner.lock().unwrap();
        inner.replies.remove(&id);
        inner.queue.retain(|request| request.id != id);
        Err("mcp.bridge_timeout: the ai-agent plugin did not answer".to_string())
    }

    /// Deliver the plugin's JSON-RPC response for `id`.
    pub fn respond(&self, id: u64, response: String) -> Result<(), String> {
        serde_json::from_str::<serde_json::Value>(&response)
            .map_err(|error| format!("mcp.invalid_response: {error}"))?;
        let slot = {
            let mut inner = self.inner.lock().unwrap();
            inner
                .replies
                .remove(&id)
                .ok_or_else(|| format!("mcp.unknown_request: {id}"))?
        };
        *slot.value.lock().unwrap() = Some(response);
        slot.ready.notify_all();
        Ok(())
    }
}
