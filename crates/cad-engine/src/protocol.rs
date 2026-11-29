//! Typed request and completion contracts for the engine boundary.
//!
//! This is an in-process semantic contract, not a stable serialized schema or
//! an implementation of request scheduling.

#![allow(unused_imports, unused_macros)]
use crate::events::{EventPoll, EventWatermark, RequestKind, SubscriptionId};
use crate::render::RenderSessionHandle;
use cad_app::api::{ApiOutcome, ApiRequest, ApiTarget};
use cad_app::{
    interaction::InteractionRequest, recovery::BackendOutcome, viewer_config::ViewerConfig,
    AppMode, Camera, CanvasMetrics, Command, CommandOutcome, DrawPreview, DrawToolKind,
    HistoryAvailability, MeasurementPreview, MeasurementToolKind, ProjectionKind,
    SelectionProperties,
};
use cad_domain::{
    CadError, CadResult, Completeness, Diagnostic, DocumentId, DocumentIdentity, ObjectId, Point3,
    Precision, SpaceId, ViewportId,
};
use cad_representation::LayoutDescriptor;
use std::rc::Rc;
use std::sync::Arc;

mod request_id;
#[cfg(test)]
mod tests;
pub use request_id::{
    ConfigSnapshot, DiagnosticSeverity, EngineClient, EngineRequest, FontResourceState,
    HostCapabilitiesState, HostState, HostUpdates, ImageResourceState, ImportState,
    InteractionOutcome, NavigationState, ProxyResourceState, PumpReport, RawDiagnostic,
    RawDiagnosticParameter, RawEntityCapability, RenderBackendState, RequestCompletion,
    RequestContext, RequestEnvelope, RequestError, RequestId, RequestOrigin, RequestResult,
    ResourceState, SharedRequestResult, SnapHint, StatusArgument, StatusMessage, SubmissionReceipt,
    SubmissionStatus, UnsupportedProxyState,
};
