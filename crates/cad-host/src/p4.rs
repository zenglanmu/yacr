//! P4: origin-tagged requests, controlled API routing and bounded event tracing.
//!
//! The host drives the engine's bounded event ring: each accepted request owns a
//! `TracePermit` (reserved before any id/queue mutation), executes through the
//! same synchronous funnel as P3, and publishes an ordered, bounded trace. The
//! ring never deep-copies a `ChangeSet`: every payload stays behind its `Arc`.
#![allow(unused_imports, unused_macros)]
use super::*;
use crate::input::admissible_for_submit;
use cad_db::ChangeSet;
use cad_domain::{Revision, TransactionId};
use cad_engine::events::{
    EngineEvent, EventEnvelope, EventPoll, EventWatermark, RequestKind, SubscriptionId, ToolKind,
    TracePermit, TRACE_ALLOWANCE,
};
use cad_engine::protocol::RequestId;
use std::collections::BTreeMap;

mod current_revision;
mod request_event_bound;
mod submit_with_origin_impl;
pub(crate) use request_event_bound::{
    tool_kind, EngineExecution, PermitEntry, TraceHeader, TraceState, REQUEST_EVENT_BOUND,
};
pub(crate) use submit_with_origin_impl::{request_error_to_cad, PermitMap};
