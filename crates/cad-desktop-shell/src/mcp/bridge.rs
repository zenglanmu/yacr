//! Request/response bridge between the MCP HTTP listener and the WebView plugin.
//!
//! Long-poll queue (`cad_mcp_poll`) plus per-request response slots
//! (`cad_mcp_respond`). One `Mutex<Inner>` + two condvars; HTTP caller threads
//! wait on their own reply slot, never holding the shared shell lock.

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde::Serialize;

/// Status projected by `cad_mcp_status`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpStatusFrame {
    pub supported: bool,
    pub running: bool,
    pub url: Option<String>,
    pub bind_addr: Option<String>,
    pub port: Option<u16>,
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
    server_thread: Option<JoinHandle<()>>,
}

fn unsupported_status_frame() -> McpStatusFrame {
    McpStatusFrame {
        supported: false,
        running: false,
        url: None,
        bind_addr: None,
        port: None,
        diagnostics: vec!["unsupported-runtime: mcp".to_string()],
    }
}

fn stopped_status_frame() -> McpStatusFrame {
    McpStatusFrame {
        supported: true,
        running: false,
        url: None,
        bind_addr: None,
        port: None,
        diagnostics: Vec::new(),
    }
}

impl Default for Inner {
    fn default() -> Self {
        Self {
            queue: VecDeque::new(),
            replies: HashMap::new(),
            next_id: 1,
            status: unsupported_status_frame(),
            plugin_connected: false,
            stopped: true,
            server_stop: None,
            server_thread: None,
        }
    }
}

impl Inner {
    /// Halt the listener/bridge state: wake every waiter, clear pending work
    /// and take ownership of the accept thread handle.
    fn halt(&mut self) -> (Vec<Arc<ReplySlot>>, Option<JoinHandle<()>>) {
        self.stopped = true;
        self.plugin_connected = false;
        if let Some(stop) = self.server_stop.take() {
            stop.store(true, Ordering::Relaxed);
        }
        let thread = self.server_thread.take();
        self.queue.clear();
        let replies: Vec<Arc<ReplySlot>> = self.replies.drain().map(|(_, slot)| slot).collect();
        if self.status.supported {
            self.status = stopped_status_frame();
        } else {
            let diagnostics = std::mem::take(&mut self.status.diagnostics);
            self.status = McpStatusFrame {
                supported: false,
                running: false,
                url: None,
                bind_addr: None,
                port: None,
                diagnostics,
            };
        }
        (replies, thread)
    }
}

/// Shared MCP bridge handle stored on [`crate::state::Shared`].
#[derive(Clone, Default)]
pub struct McpBridge {
    inner: Arc<Mutex<Inner>>,
    request_ready: Arc<Condvar>,
    connect_ready: Arc<Condvar>,
    /// Serializes start/stop/join so a restart cannot race the listener close.
    lifecycle: Arc<Mutex<()>>,
}

impl McpBridge {
    /// Current status snapshot.
    pub fn status(&self) -> McpStatusFrame {
        self.inner.lock().unwrap().status.clone()
    }

    /// Capability lock held across listener start and stop.
    pub(super) fn lifecycle_lock(&self) -> Arc<Mutex<()>> {
        self.lifecycle.clone()
    }

    /// Mark this carrier as MCP-capable without starting the listener.
    ///
    /// The listener only starts on an explicit `cad_mcp_start` call.
    pub fn mark_supported(&self) {
        let mut inner = self.inner.lock().unwrap();
        if inner.status.running {
            inner.status.supported = true;
            return;
        }
        inner.status = stopped_status_frame();
        inner.stopped = true;
    }

    /// Record a successful start (listener bound).
    pub(crate) fn mark_ready(
        &self,
        url: String,
        bind_addr: String,
        port: u16,
        diagnostics: Vec<String>,
        server_stop: Arc<AtomicBool>,
        server_thread: JoinHandle<()>,
    ) {
        let mut inner = self.inner.lock().unwrap();
        inner.status = McpStatusFrame {
            supported: true,
            running: true,
            url: Some(url),
            bind_addr: Some(bind_addr),
            port: Some(port),
            diagnostics,
        };
        inner.server_stop = Some(server_stop);
        inner.server_thread = Some(server_thread);
        inner.stopped = false;
        inner.plugin_connected = false;
    }

    /// Record a failed start: keep the carrier capability, report the reason.
    pub(crate) fn mark_failed(&self, reason: String) {
        let mut inner = self.inner.lock().unwrap();
        let supported = inner.status.supported;
        inner.status = McpStatusFrame {
            supported,
            running: false,
            url: None,
            bind_addr: None,
            port: None,
            diagnostics: vec![reason],
        };
        inner.stopped = true;
        inner.plugin_connected = false;
    }

    fn notify_waiters(&self, replies: Vec<Arc<ReplySlot>>) {
        self.request_ready.notify_all();
        self.connect_ready.notify_all();
        for slot in replies {
            slot.ready.notify_all();
        }
    }

    /// Stop accepting work and reset the status to "supported, not running".
    ///
    /// Returns the accept thread handle (already signalled to stop) so the
    /// caller can join it before allowing a restart on the same port.
    pub fn stop(&self) -> Option<JoinHandle<()>> {
        let (replies, thread) = {
            let mut inner = self.inner.lock().unwrap();
            inner.halt()
        };
        self.notify_waiters(replies);
        thread
    }

    /// Stop accepting work (host exit) and wait for the listener to close.
    pub fn shutdown(&self) {
        if let Some(thread) = self.stop() {
            let _ = thread.join();
        }
    }

    /// Long-poll one queued request for the plugin (blocks up to `wait`).
    ///
    /// Returns `Err("mcp.stopped")` when the listener is stopped, and the
    /// carrier refusal when the capability is unsupported.
    pub fn poll(&self, wait: Duration) -> Result<Option<McpPendingRequest>, String> {
        let deadline = Instant::now() + wait;
        let mut inner = self.inner.lock().unwrap();
        if !inner.status.supported {
            return Err(inner
                .status
                .diagnostics
                .first()
                .cloned()
                .unwrap_or_else(|| "unsupported-runtime: mcp".to_string()));
        }
        if inner.stopped || !inner.status.running {
            return Err("mcp.stopped".to_string());
        }
        inner.plugin_connected = true;
        self.connect_ready.notify_all();
        loop {
            if !inner.status.supported {
                return Err(inner
                    .status
                    .diagnostics
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "unsupported-runtime: mcp".to_string()));
            }
            if inner.stopped || !inner.status.running {
                return Err("mcp.stopped".to_string());
            }
            if let Some(request) = inner.queue.pop_front() {
                self.connect_ready.notify_all();
                return Ok(Some(request));
            }
            let now = Instant::now();
            if now >= deadline {
                return Ok(None);
            }
            let remaining = deadline.saturating_duration_since(now);
            if remaining.is_zero() {
                return Ok(None);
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
            if inner.stopped || !inner.status.running {
                return Err("mcp.bridge_unavailable: server stopped".to_string());
            }
            // Give a just-loading WebView plugin a short window to attach; an
            // absent plugin is an explicit refusal, not a 90 s hang.
            let attach_deadline = Instant::now() + Duration::from_secs(3);
            while !inner.plugin_connected {
                if inner.stopped || !inner.status.running {
                    return Err("mcp.bridge_unavailable: server stopped".to_string());
                }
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
            if self.inner.lock().unwrap().stopped {
                drop(guard);
                self.drop_pending(id);
                return Err("mcp.bridge_unavailable: server stopped".to_string());
            }
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            let (next, _) = slot
                .ready
                .wait_timeout(guard, deadline.saturating_duration_since(now))
                .unwrap();
            guard = next;
        }
        drop(guard);
        self.drop_pending(id);
        Err("mcp.bridge_timeout: the ai-agent plugin did not answer".to_string())
    }

    fn drop_pending(&self, id: u64) {
        let mut inner = self.inner.lock().unwrap();
        inner.replies.remove(&id);
        inner.queue.retain(|request| request.id != id);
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
