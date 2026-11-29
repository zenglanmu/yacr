#![allow(unused_imports, unused_macros)]
use super::*;

/// Maximum events one request may publish: RequestStarted + at most one
/// command pair + EntitiesChanged + SelectionChanged + ToolChanged + Finished.
pub(crate) const REQUEST_EVENT_BOUND: u64 = 7;
/// Identity of one traced request, grouped to keep signatures small.
pub(crate) struct TraceHeader {
    pub(crate) id: RequestId,
    pub(crate) origin: RequestOrigin,
    pub(crate) kind: RequestKind,
}
/// A pre- or post-execution snapshot: authoritative context plus the drawing
/// revision at that moment. `Started`/`CommandStarted` use the pre snapshot;
/// terminals and derived diffs use the post snapshot.
#[derive(Clone, Copy)]
pub(crate) struct TraceState {
    pub context: RequestContext,
    pub revision: Revision,
}
/// One executed request: its real result, its ordered events and the pre/post
/// snapshots used to place each event on the correct document state.
pub(crate) struct EngineExecution {
    pub result: Result<RequestResult, RequestError>,
    pub events: Vec<EngineEvent>,
    pub pre: TraceState,
    pub post: TraceState,
}
/// Reserved trace bookkeeping for one accepted (queued) request.
pub(crate) struct PermitEntry {
    pub permit: TracePermit,
    pub origin: RequestOrigin,
    /// The context captured at submit; a superseded request's terminal envelope
    /// must carry its own (old) context, not the current one.
    pub context: RequestContext,
}
/// Minimal tool classification consistent with the app tool state.
pub(crate) fn tool_kind(state: &ToolState) -> ToolKind {
    match state {
        ToolState::Idle => ToolKind::Idle,
        ToolState::Selecting => ToolKind::Selecting,
        ToolState::Drawing(_) => ToolKind::Drawing,
        ToolState::Measuring(_) => ToolKind::Measuring,
        ToolState::Panning => ToolKind::Panning,
    }
}
