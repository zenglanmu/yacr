//! Bounded engine event trace ring (P4).
//!
//! The ring is a UI-independent, owner-thread structure shared by the host and
//! its adapters. It stores one shared `Arc<EventEnvelope>` per record: clones
//! are shallow and never deep-copy a `ChangeSet`. Subscribers are cursors into
//! the same shared records, so a lagging subscriber is normal ring overwrite,
//! never a business failure.
//!
//! Sequence numbers and subscription ids are allocated with checked arithmetic.
//! The sequence space is bounded by a reservation ("permit") model: a request
//! reserves the maximum number of trace events it may publish up front, so the
//! ring can never oversell headroom and never truncates a committed batch.

#![allow(unused_imports, unused_macros)]
use crate::protocol::{RequestError, RequestId, RequestOrigin, SharedRequestResult};
use cad_app::{CommandId, CommandOutcome};
use cad_db::ChangeSet;
use cad_domain::{CadError, CadResult, DocumentId, Revision, SelectionRef, TransactionId};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::Arc;

mod default_ring_capacity;
#[cfg(test)]
mod tests;
pub(crate) use default_ring_capacity::{exhausted_error, RingCore, Subscription};
pub use default_ring_capacity::{
    EngineEvent, EventEnvelope, EventPoll, EventRing, EventWatermark, RequestKind, SubscriptionId,
    ToolKind, TracePermit, DEFAULT_RING_CAPACITY, MAX_POLL, MAX_SUBSCRIBERS, TRACE_ALLOWANCE,
};
