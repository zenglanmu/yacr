#![allow(unused_imports, unused_macros)]
use super::*;

/// Capacity of the in-process event ring.
///
/// The ring is a *replay window for in-process subscribers*, not the webview
/// queue (the webview is never replayed). Overflow drops the oldest event and
/// emits one [`CadEventKind::EventsDropped`] marker per push that overflowed.
pub const EVENT_RING_CAPACITY: usize = 256;
/// A serialized `canvasSession` descriptor, embedded as raw JSON.
///
/// The descriptor lives in the host crates (`app-linux`, `app-web`), so this
/// layer stores the host's own serialization instead of defining a look-alike
/// type. Keeping the **raw** bytes (rather than a `serde_json::Value`, which
/// would sort keys) is what makes `status-changed.status` byte-identical to
/// `cad_status`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanvasJson(String);
impl CanvasJson {
    /// Take an already serialized descriptor object.
    pub fn new(json: String) -> Self {
        Self(json)
    }

    /// The raw JSON text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl Serialize for CanvasJson {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match serde_json::value::RawValue::from_string(self.0.clone()) {
            Ok(raw) => raw.serialize(serializer),
            Err(error) => Err(S::Error::custom(error)),
        }
    }
}
/// The `status` payload of `status-changed`: the `WireStatus` envelope.
///
/// `CadStatus` is flattened **first**, so its frozen field order is unchanged;
/// then `hostProfile`, then the optional `canvasSession`. This is the exact
/// serialization `cad_status` performs, without a `Value` round-trip.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StatusFrame {
    /// The frozen status fields, first and in order.
    #[serde(flatten)]
    pub status: CadStatus,
    /// The always-present typed carrier description.
    #[serde(rename = "hostProfile")]
    pub profile: HostProfile,
    /// The wasm/`dom-canvas` session descriptor, or absent when undeclared.
    #[serde(rename = "canvasSession", skip_serializing_if = "Option::is_none")]
    pub canvas: Option<CanvasJson>,
}
impl StatusFrame {
    /// A frame with no `canvasSession` key.
    pub fn new(status: CadStatus, profile: HostProfile) -> Self {
        Self {
            status,
            profile,
            canvas: None,
        }
    }

    /// Attach a host-serialized `canvasSession` descriptor.
    pub fn with_canvas(mut self, canvas: Option<CanvasJson>) -> Self {
        self.canvas = canvas;
        self
    }
}
/// The kind of one host event (the flattened body of [`CadEvent`]).
///
/// Internally tagged by `type`, kebab-case. `#[non_exhaustive]`: consumers must
/// ignore unknown variants.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
#[non_exhaustive]
pub enum CadEventKind {
    /// One rendered frame / flush: the **complete** status envelope.
    StatusChanged {
        /// The `WireStatus`-shaped status (flattened `CadStatus` + `hostProfile`
        /// + optional `canvasSession`).
        status: Box<StatusFrame>,
    },
    /// The two per-frame volatile fields changed (`cursorWorld` / `frameCount`).
    ///
    /// Emitted after the first full status and **instead of** a `status-changed`
    /// when nothing semantic changed. Consumers update their leaf stores (cursor
    /// readout / FPS sampler); it never pumps a frame and never replaces the shell
    /// status. Never produced by [`derive_batch`].
    CursorChanged {
        /// The pointer's world position, or `null` when it is off the surface.
        #[serde(rename = "cursorWorld")]
        cursor_world: Option<[f64; 3]>,
        /// The renderer's monotonic frame counter.
        #[serde(rename = "frameCount")]
        frame_count: u64,
        /// The current view orientation (see [`CadViewOrientation`]), or `null`.
        ///
        /// An orbit is a **volatile** view change: it must reach a consumer per
        /// frame without re-rendering the whole shell, so it rides this event
        /// instead of a full `status-changed`. `null` is the same honest "no
        /// authoritative camera" the status reports.
        view: Option<CadViewOrientation>,
    },
    /// A named selector was admitted (recorded in the host command log).
    ///
    /// Admission is not completion: this says the log recorded the selector, not
    /// that its operation finished.
    CommandAdmitted {
        /// The stable selector name (`LINE`, `DIST`, …).
        command: String,
    },
    /// A command was refused; `code` is the host's stable diagnostic code.
    ///
    /// Emitted only when the refusal `Error` entry and the admitted `Command`
    /// entry it directly follows are both in the same appended batch; see the
    /// module docs for the exact rule.
    CommandRejected {
        /// The admitted selector the refusal directly follows (never empty).
        command: String,
        /// The stable machine diagnostic code (never empty).
        code: String,
    },
    /// The selection count/emptiness changed.
    SelectionChanged {
        /// Real selected-object count.
        count: u64,
        /// Whether nothing is selected (`count == 0`).
        empty: bool,
    },
    /// The active tool or its captured-point step changed.
    ToolStep {
        /// The tool's stable machine key (`draw.line`, `measure.distance`, …).
        tool: String,
        /// Points captured so far.
        step: u32,
    },
    /// A document label was installed (a real label change).
    DocumentOpened {
        /// The newly open document's label.
        label: String,
    },
    /// The document was closed (label became `null`).
    DocumentClosed,
    /// A new non-null host error appeared.
    ErrorRaised {
        /// The host's verbatim technical error string.
        error: String,
    },
    /// The open modal popup changed (`null` = none open).
    PopupChanged {
        /// The projected popup, or `null`.
        popup: Option<CadPopup>,
    },
    /// A vendor-decoding pass was armed for the newly opened document.
    ///
    /// The frontend fetches the binary records with `cad_vendor_records(token)`,
    /// decodes them in the WebView plugin, and posts the result with
    /// `cad_vendor_apply`. `entities` is the number of vendor records the host
    /// found (zero while the record extractor is not wired).
    VendorPending {
        /// Monotonic pass token; a newer document always gets a new token.
        token: u64,
        /// The document epoch the pass belongs to (echoed by the result frame).
        generation: u64,
        /// Vendor records available (bounded by the host).
        entities: u32,
    },
    /// A vendor pass settled (accepted or rejected) and is ready for the chrome.
    VendorSettled {
        /// The pass token this result belongs to.
        token: u64,
        /// Primitives the host actually wrote (zero until geometry insertion is
        /// wired; a non-zero claim is rejected before this event).
        applied: u32,
        /// Stable diagnostics, bounded by the host.
        diagnostics: Vec<String>,
    },
    /// The in-process ring dropped events (bounded-buffer marker).
    EventsDropped {
        /// How many events were dropped since the previous marker.
        count: u32,
    },
    /// The open pipeline for a newly installed document finished (ADR-0030 D9).
    ///
    /// Emitted at most once per successfully installed document. It is **not**
    /// part of [`derive_batch`]: the carrier calls [`derive_open_ready`] itself
    /// **after** the vendor events (`vendor-pending`/`vendor-settled`) of the same
    /// flush, so the pipeline order stays the carrier's knowledge. Wire type:
    /// `document-ready`.
    ///
    /// `document-opened` means the label was installed; `document-ready` means
    /// the whole open pipeline settled (vendor pass finished, derived snapshot
    /// installed). It is not a GPU first-frame or pixel acceptance claim.
    DocumentReady {
        /// The installed document label.
        label: String,
        /// Real entity count of the installed document.
        entities: u64,
        /// The terminal vendor outcome that finished this open.
        vendor: DocumentReadyVendor,
    },
}
/// The vendor block of a [`CadEventKind::DocumentReady`] payload.
///
/// `status` is one of [`CadVendorOpenStatus`]'s terminal values, `applied` the
/// primitives the host actually wrote and `diagnostics` the bounded stable
/// reasons. Field names are already the wire names (no camelCase difference).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DocumentReadyVendor {
    /// One of [`CadVendorOpenStatus`]'s terminal value strings.
    pub status: String,
    /// Primitives the host actually wrote (never an invented count).
    pub applied: u32,
    /// Bounded stable diagnostics.
    pub diagnostics: Vec<String>,
}
/// One revisioned event on the wire.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CadEvent {
    /// Per-host monotonic revision, incremented by exactly 1 per emitted event.
    pub revision: u64,
    /// The event body; flattened so `type` sits beside `revision`.
    #[serde(flatten)]
    pub kind: CadEventKind,
}
/// A transport-side event consumer.
///
/// `cad-ui-core` is Tauri/platform-free, so the trait only says "deliver this
/// event". The desktop shell plugs in a `tauri::Emitter` implementation and the
/// wasm carrier plugs in its JS callback; neither type appears here.
pub trait EventSink: Send + Sync {
    /// Deliver one event. Implementations must not block or re-enter the bus.
    fn deliver(&self, event: &CadEvent);
}
/// The revision-assigning event bus plus the bounded in-process ring.
///
/// * [`Self::push`] assigns the next revision, stores the event in a
///   [`EVENT_RING_CAPACITY`]-entry ring and delivers it to every registered
///   [`EventSink`]. When the ring overflows it drops the oldest event and emits
///   one `events-dropped` marker (which is itself revisioned and delivered).
/// * [`Self::subscribers`] counts registered sinks.
/// * The bus is `Send + Sync` whenever its sinks are; the desktop shell keeps it
///   inside `Shared`.
#[derive(Default)]
pub struct EventBus {
    next_revision: u64,
    ring: VecDeque<CadEvent>,
    dropped: u32,
    sinks: Vec<Arc<dyn EventSink>>,
}
impl std::fmt::Debug for EventBus {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EventBus")
            .field("next_revision", &self.next_revision)
            .field("ring_len", &self.ring.len())
            .field("dropped", &self.dropped)
            .field("subscribers", &self.sinks.len())
            .finish()
    }
}
impl EventBus {
    /// A bus with no events, no sinks and revision `0` (the first event is `1`).
    pub fn new() -> Self {
        Self::default()
    }

    /// The last assigned revision (`0` before the first event).
    pub fn revision(&self) -> u64 {
        self.next_revision
    }

    /// Number of registered transport sinks.
    pub fn subscribers(&self) -> usize {
        self.sinks.len()
    }

    /// Register a transport sink. Delivery is synchronous, in registration order.
    pub fn add_sink(&mut self, sink: Box<dyn EventSink>) {
        self.sinks.push(Arc::from(sink));
    }

    /// A snapshot of the registered sinks for **out-of-lock** delivery.
    ///
    /// Used by [`Self::push_quiet`] callers: the handles are cheap clones, and
    /// delivering through them after the owner lock is released keeps a transport
    /// `emit` off the lock path.
    pub fn sink_handles(&self) -> Vec<Arc<dyn EventSink>> {
        self.sinks.clone()
    }

    /// Remove every registered sink (the ring keeps its replay window).
    pub fn clear_sinks(&mut self) {
        self.sinks.clear();
    }

    /// The retained ring, oldest first.
    pub fn events(&self) -> impl DoubleEndedIterator<Item = &CadEvent> {
        self.ring.iter()
    }

    /// Number of retained events (at most [`EVENT_RING_CAPACITY`]).
    pub fn len(&self) -> usize {
        self.ring.len()
    }

    /// Whether the ring is empty.
    pub fn is_empty(&self) -> bool {
        self.ring.is_empty()
    }

    /// Assign a revision to `kind`, retain and deliver it.
    ///
    /// Returns every event this call emitted: the event itself, plus an
    /// `events-dropped` marker when the ring overflowed. Revisions strictly
    /// increase by 1 across the returned sequence.
    pub fn push(&mut self, kind: CadEventKind) -> Vec<CadEvent> {
        let mut emitted = vec![self.emit(kind)];
        if self.dropped > 0 {
            let count = std::mem::take(&mut self.dropped);
            // The marker is delivered but not retained: retaining it would drop
            // another data event merely to record a drop. A subscriber that reads
            // the ring later (instead of receiving the delivery) sees the gap
            // through the revision numbers.
            emitted.push(self.emit_unretained(CadEventKind::EventsDropped { count }));
        }
        emitted
    }

    /// Push one `status-changed` carrying `status`.
    pub fn push_status(&mut self, status: StatusFrame) -> Vec<CadEvent> {
        self.push(CadEventKind::StatusChanged {
            status: Box::new(status),
        })
    }

    /// Assign a revision and retain `kind`, but do **not** deliver it.
    ///
    /// Returns exactly what [`Self::push`] would return (the event plus any
    /// `events-dropped` marker). The caller must deliver the sequence after it
    /// releases its own lock, through [`Self::sink_handles`]. The desktop flush
    /// uses this so a transport `emit` never runs with `Shared` locked; ring and
    /// revision behaviour are identical.
    pub fn push_quiet(&mut self, kind: CadEventKind) -> Vec<CadEvent> {
        let mut emitted = vec![self.emit_quiet(kind, true)];
        if self.dropped > 0 {
            let count = std::mem::take(&mut self.dropped);
            emitted.push(self.emit_quiet(CadEventKind::EventsDropped { count }, false));
        }
        emitted
    }

    fn emit_quiet(&mut self, kind: CadEventKind, retain: bool) -> CadEvent {
        let event = self.assemble(kind);
        if retain {
            if self.ring.len() >= EVENT_RING_CAPACITY {
                self.ring.pop_front();
                self.dropped = self.dropped.saturating_add(1);
            }
            self.ring.push_back(event.clone());
        }
        event
    }

    fn emit(&mut self, kind: CadEventKind) -> CadEvent {
        let event = self.assemble(kind);
        if self.ring.len() >= EVENT_RING_CAPACITY {
            self.ring.pop_front();
            self.dropped = self.dropped.saturating_add(1);
        }
        self.ring.push_back(event.clone());
        self.deliver(&event);
        event
    }

    /// Deliver an event without retaining it (the drop marker).
    fn emit_unretained(&mut self, kind: CadEventKind) -> CadEvent {
        let event = self.assemble(kind);
        self.deliver(&event);
        event
    }

    fn assemble(&mut self, kind: CadEventKind) -> CadEvent {
        self.next_revision = self.next_revision.saturating_add(1);
        CadEvent {
            revision: self.next_revision,
            kind,
        }
    }

    fn deliver(&self, event: &CadEvent) {
        for sink in &self.sinks {
            sink.deliver(event);
        }
    }
}
