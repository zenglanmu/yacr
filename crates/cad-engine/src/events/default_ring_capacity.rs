#![allow(unused_imports, unused_macros)]
use super::*;

/// Default number of retained event records.
pub const DEFAULT_RING_CAPACITY: usize = 1024;
/// Maximum live subscriptions.
pub const MAX_SUBSCRIBERS: usize = 32;
/// Maximum events returned by one poll; larger limits are clamped.
pub const MAX_POLL: usize = 256;
/// Trace allowance reserved by each accepted request, in sequence slots. The
/// ring itself does not pre-reserve; a request owns its permit and returns
/// unused slots on finish.
pub const TRACE_ALLOWANCE: u64 = 16;
/// Monotonic, non-reused subscription identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SubscriptionId(pub u64);
/// Minimal request classification for `RequestStarted`; no business state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestKind {
    Command,
    Interaction,
    Api,
}
/// Minimal tool classification consistent with the app `ToolState`, without
/// exposing active business state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolKind {
    Idle,
    Selecting,
    Drawing,
    Measuring,
    Panning,
}
/// One engine trace event. Payloads are shared (`Arc`) so publishing and polling
/// never deep-copy a `ChangeSet` or command outcome.
#[derive(Debug)]
pub enum EngineEvent {
    RequestStarted {
        classification: RequestKind,
    },
    RequestFinished {
        result: SharedRequestResult,
    },
    CommandStarted {
        command: CommandId,
    },
    CommandFinished {
        command: CommandId,
        result: Arc<Result<Arc<CommandOutcome>, CadError>>,
    },
    EntitiesChanged {
        changes: Arc<ChangeSet>,
    },
    SelectionChanged {
        revision: u64,
        refs: Vec<SelectionRef>,
    },
    ToolChanged {
        generation: u64,
        kind: ToolKind,
    },
}
/// A published trace record. `sequence` is assigned by the ring on publish.
#[derive(Debug)]
pub struct EventEnvelope {
    pub sequence: u64,
    pub request_id: Option<RequestId>,
    pub origin: RequestOrigin,
    pub document: DocumentId,
    pub generation: u64,
    pub revision: Revision,
    pub transaction: Option<TransactionId>,
    pub event: EngineEvent,
}
/// Result of one subscription poll.
#[derive(Debug, Clone)]
pub enum EventPoll {
    Events(Vec<Arc<EventEnvelope>>),
    /// The cursor fell behind the retained window; it advances to `next_sequence`
    /// (the oldest retained sequence) and the next poll delivers real events.
    Lagged {
        missed: u64,
        next_sequence: u64,
    },
}
/// Host-facing ring watermark for snapshots and resync.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EventWatermark {
    pub oldest_sequence: Option<u64>,
    pub next_sequence: u64,
    pub records: usize,
    pub capacity: usize,
    pub exhausted: bool,
}
pub(crate) struct Subscription {
    id: SubscriptionId,
    next: u64,
}
pub(crate) struct RingCore {
    records: VecDeque<Arc<EventEnvelope>>,
    capacity: usize,
    pub(crate) next_sequence: u64,
    /// Sequence slots reserved by outstanding permits plus the startup reserve.
    pub(crate) reserved: u64,
    exhausted: bool,
    subscribers: Vec<Option<Subscription>>,
    next_subscription_id: u64,
}
pub(crate) fn exhausted_error() -> RequestError {
    RequestError::Execution(CadError::Invariant("event sequence space exhausted".into()))
}
impl RingCore {
    fn reserve(&mut self, count: u64) -> Result<(), RequestError> {
        if self.exhausted {
            return Err(exhausted_error());
        }
        let headroom = u64::MAX - self.next_sequence;
        let Some(reserved) = self.reserved.checked_add(count) else {
            // New admission cannot be fulfilled; close admissions permanently.
            self.exhausted = true;
            return Err(exhausted_error());
        };
        if reserved > headroom {
            // The reservation cannot be fulfilled; close new admissions. This
            // only refuses *new* requests: permits already reserved keep their
            // promised slots and must still publish.
            self.exhausted = true;
            return Err(exhausted_error());
        }
        self.reserved = reserved;
        Ok(())
    }

    fn release(&mut self, count: u64) {
        self.reserved = self.reserved.saturating_sub(count);
    }

    /// Publish a validated batch atomically.
    ///
    /// The whole batch is validated (checked sequence headroom for every event)
    /// before any mutation, so a rejected batch changes nothing. This never
    /// consults the admission-exhausted flag: permits that were already reserved
    /// must always be fulfilled. A genuine overflow is refused rather than
    /// wrapped.
    fn publish_batch(&mut self, envelopes: Vec<EventEnvelope>) -> Result<Vec<u64>, RequestError> {
        let count = envelopes.len() as u64;
        let Some(end) = self.next_sequence.checked_add(count) else {
            return Err(exhausted_error());
        };
        let start = self.next_sequence;
        let mut sequences = Vec::with_capacity(envelopes.len());
        for (offset, mut envelope) in envelopes.into_iter().enumerate() {
            let sequence = start + offset as u64;
            envelope.sequence = sequence;
            sequences.push(sequence);
            self.records.push_back(Arc::new(envelope));
        }
        while self.records.len() > self.capacity {
            self.records.pop_front();
        }
        self.next_sequence = end;
        self.reserved = self.reserved.saturating_sub(count);
        Ok(sequences)
    }

    fn subscribe(&mut self) -> CadResult<SubscriptionId> {
        let slot = match self.subscribers.iter().position(Option::is_none) {
            Some(slot) => slot,
            None if self.subscribers.len() < MAX_SUBSCRIBERS => {
                self.subscribers.push(None);
                self.subscribers.len() - 1
            }
            None => {
                return Err(CadError::ResourceMissing(
                    "event subscriber slots exhausted".into(),
                ))
            }
        };
        let Some(next_id) = self.next_subscription_id.checked_add(1) else {
            return Err(CadError::Invariant(
                "subscription id space exhausted".into(),
            ));
        };
        let id = SubscriptionId(self.next_subscription_id);
        self.next_subscription_id = next_id;
        self.subscribers[slot] = Some(Subscription {
            id,
            next: self.next_sequence,
        });
        Ok(id)
    }

    fn unsubscribe(&mut self, id: SubscriptionId) -> CadResult<()> {
        let slot = self
            .subscribers
            .iter_mut()
            .find(|slot| slot.as_ref().is_some_and(|sub| sub.id == id));
        match slot {
            Some(slot) => {
                *slot = None;
                Ok(())
            }
            None => Err(CadError::ResourceMissing(
                "unknown event subscription".into(),
            )),
        }
    }

    fn poll(&mut self, id: SubscriptionId, limit: usize) -> CadResult<EventPoll> {
        // 1. Validate the subscription first: an unknown id is always an explicit
        //    error, even when the ring is exhausted.
        let Some(slot) = self
            .subscribers
            .iter_mut()
            .find(|slot| slot.as_ref().is_some_and(|sub| sub.id == id))
        else {
            return Err(CadError::ResourceMissing(
                "unknown event subscription".into(),
            ));
        };
        let sub = slot.as_mut().expect("matched subscription slot");

        // 2. Lag takes precedence: advance the cursor to the oldest retained
        //    record and report the gap.
        let oldest = self.records.front().map(|record| record.sequence);
        if let Some(oldest) = oldest.filter(|oldest| sub.next < *oldest) {
            let missed = oldest - sub.next;
            sub.next = oldest;
            return Ok(EventPoll::Lagged {
                missed,
                next_sequence: oldest,
            });
        }

        // 3. Unread retained events are delivered normally. `limit == 0` yields an
        //    empty batch and leaves the cursor untouched.
        let events: Vec<Arc<EventEnvelope>> = self
            .records
            .iter()
            .filter(|record| record.sequence >= sub.next)
            .take(limit)
            .cloned()
            .collect();
        if let Some(last) = events.last() {
            sub.next = last.sequence.saturating_add(1);
        }

        // 4. Exhausted is reported only when this poll delivered no event and the
        //    actual cursor has reached the tail with no live permit. A non-empty
        //    batch (which may have advanced the cursor to the tail) is always
        //    returned first, so the final batch is never dropped; the caller sees
        //    Exhausted on the *next* poll. `limit == 0` never advances the cursor,
        //    so unread events are not mistaken for the tail. This marks admission
        //    closed only, never that the traced work did not execute.
        if events.is_empty()
            && self.exhausted
            && sub.next == self.next_sequence
            && self.reserved == 0
        {
            return Err(CadError::InvalidInput(
                "event ring exhausted: admission closed and all traces drained".into(),
            ));
        }
        Ok(EventPoll::Events(events))
    }

    fn watermark(&self) -> EventWatermark {
        EventWatermark {
            oldest_sequence: self.records.front().map(|record| record.sequence),
            next_sequence: self.next_sequence,
            records: self.records.len(),
            capacity: self.capacity,
            exhausted: self.exhausted,
        }
    }
}
/// Owned reservation of `remaining` sequence slots.
///
/// The permit borrows the ring interior only inside `publish`/`drop`; no borrow
/// is held across the caller's business execution. Unused reservation is
/// released on drop. A permit can never publish more events than reserved.
pub struct TracePermit {
    core: Rc<RefCell<RingCore>>,
    remaining: u64,
}
impl TracePermit {
    /// Sequence slots still reservable through this permit.
    pub fn remaining(&self) -> u64 {
        self.remaining
    }

    /// Publish one event; delegates to [`TracePermit::publish_batch`].
    pub fn publish(&mut self, envelope: EventEnvelope) -> Result<u64, RequestError> {
        let mut sequences = self.publish_batch(vec![envelope])?;
        Ok(sequences.pop().expect("one published sequence"))
    }

    /// Publish a whole batch under a single ring borrow.
    ///
    /// The batch is validated up front: `count <= remaining` and enough checked
    /// sequence headroom for the entire batch. Only after validation are the
    /// records, sequence and reservation updated, so a rejected batch (for
    /// example 17 events against a 16-event allowance) changes nothing and can
    /// never partially commit. Payloads stay behind `Arc` (shallow, with no deep
    /// `ChangeSet` copy).
    pub fn publish_batch(
        &mut self,
        envelopes: Vec<EventEnvelope>,
    ) -> Result<Vec<u64>, RequestError> {
        let count = envelopes.len() as u64;
        if count > self.remaining {
            return Err(RequestError::Execution(CadError::Invariant(
                "trace batch exceeds permit reservation".into(),
            )));
        }
        let sequences = self.core.borrow_mut().publish_batch(envelopes)?;
        self.remaining -= count;
        Ok(sequences)
    }
}
impl Drop for TracePermit {
    fn drop(&mut self) {
        if self.remaining > 0 {
            self.core.borrow_mut().release(self.remaining);
        }
    }
}
/// Bounded, owner-thread event ring shared with adapters.
pub struct EventRing {
    pub(crate) core: Rc<RefCell<RingCore>>,
}
impl Default for EventRing {
    fn default() -> Self {
        Self::new()
    }
}
impl EventRing {
    /// A ring with the default capacity. `reserved` starts at zero: the ring
    /// holds no startup reservation; each accepted request reserves its own
    /// `TRACE_ALLOWANCE` permit.
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_RING_CAPACITY)
    }

    /// A ring with an explicit retained-record capacity. Capacity is at least 1.
    pub fn with_capacity(capacity: usize) -> Self {
        assert!(capacity >= 1, "event ring capacity must be at least 1");
        Self {
            core: Rc::new(RefCell::new(RingCore {
                records: VecDeque::new(),
                capacity,
                next_sequence: 0,
                reserved: 0,
                exhausted: false,
                subscribers: Vec::new(),
                next_subscription_id: 0,
            })),
        }
    }

    /// Reserve `count` sequence slots for a request's trace. Reserving does not
    /// advance the sequence; only publishing does (checked).
    pub fn reserve_trace(&self, count: u64) -> Result<TracePermit, RequestError> {
        self.core.borrow_mut().reserve(count)?;
        Ok(TracePermit {
            core: Rc::clone(&self.core),
            remaining: count,
        })
    }

    pub fn subscribe(&self) -> CadResult<SubscriptionId> {
        self.core.borrow_mut().subscribe()
    }

    /// Poll at most `limit` (clamped to `MAX_POLL`) events for a subscription.
    ///
    /// Order: unknown id is an explicit error; lag is reported before retained
    /// events; unread retained events are delivered normally. When admissions
    /// are permanently closed, an explicit `Err` is returned only once the
    /// actual cursor has reached the tail and no live permit remains (`reserved
    /// == 0`); a live permit or unread event still yields events. This marks
    /// admission closed only and never implies the traced work did not execute.
    pub fn poll_events(&self, id: SubscriptionId, limit: usize) -> CadResult<EventPoll> {
        self.core.borrow_mut().poll(id, limit.min(MAX_POLL))
    }

    pub fn unsubscribe(&self, id: SubscriptionId) -> CadResult<()> {
        self.core.borrow_mut().unsubscribe(id)
    }

    /// Current watermark for host snapshots/resync.
    pub fn watermark(&self) -> EventWatermark {
        self.core.borrow().watermark()
    }

    pub fn is_exhausted(&self) -> bool {
        self.core.borrow().exhausted
    }

    /// Sequence slots currently reserved (startup reserve plus live permits).
    pub fn outstanding_reserved(&self) -> u64 {
        self.core.borrow().reserved
    }

    /// Next sequence number the ring would assign.
    pub fn next_sequence(&self) -> u64 {
        self.core.borrow().next_sequence
    }
}
