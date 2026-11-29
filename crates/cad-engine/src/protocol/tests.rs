#![allow(unused_imports, unused_macros)]
use super::*;

use super::*;
use cad_domain::{DocumentId, ViewportId};
use std::cell::RefCell;

struct MockEngineClient {
    updates: RefCell<HostUpdates>,
    session: RenderSessionHandle,
    /// Last user-preference JSON applied through this client; `None` is a
    /// genuinely empty store, exactly what a real clear leaves behind.
    user_preference: RefCell<Option<String>>,
}

impl EngineClient for MockEngineClient {
    fn dispatch(&self, _request: EngineRequest) -> Result<RequestResult, RequestError> {
        Err(RequestError::Busy)
    }

    fn request_context(&self) -> RequestContext {
        RequestContext {
            document: DocumentId(1),
            document_generation: 2,
            viewport: ViewportId(3),
            tool_generation: Some(4),
            metrics_revision: Some(5),
            config_revision: 6,
        }
    }

    fn take_updates(&self) -> CadResult<HostUpdates> {
        Ok(std::mem::take(&mut *self.updates.borrow_mut()))
    }

    fn set_canvas_metrics(&self, metrics: CanvasMetrics) -> CadResult<()> {
        if metrics.is_valid() {
            Ok(())
        } else {
            Err(CadError::InvalidInput("invalid canvas metrics".into()))
        }
    }

    fn render_session(&self) -> RenderSessionHandle {
        self.session.clone()
    }

    fn config_snapshot(&self) -> ConfigSnapshot {
        ConfigSnapshot {
            effective: ViewerConfig::default(),
            revision: 0,
            preset: cad_app::viewer_config::Preset::Full,
            effective_json: "{}".into(),
        }
    }

    fn set_config_json(&self, _json: &str) -> CadResult<()> {
        Ok(())
    }

    fn update_config_json(&self, _json: &str) -> CadResult<()> {
        Ok(())
    }

    fn apply_user_preference_json(&self, json: &str) -> CadResult<()> {
        *self.user_preference.borrow_mut() = Some(json.to_string());
        Ok(())
    }

    fn clear_user_preference(&self) -> CadResult<()> {
        *self.user_preference.borrow_mut() = None;
        Ok(())
    }

    // The mock owns no queue: it refuses admission rather than pretending
    // to accept work, reports an accurate empty pump, and holds no waker.
    fn submit(
        &self,
        _context: RequestContext,
        _request: EngineRequest,
    ) -> Result<SubmissionReceipt, RequestError> {
        Err(RequestError::Busy)
    }

    fn pump(&self) -> Result<PumpReport, RequestError> {
        Ok(PumpReport::default())
    }

    fn poll_completions(&self, _limit: usize) -> Vec<RequestCompletion> {
        Vec::new()
    }

    fn set_request_waker(&self, _waker: Option<Rc<dyn Fn()>>) {}

    fn dispatch_with_origin(
        &self,
        _origin: RequestOrigin,
        _request: EngineRequest,
    ) -> Result<RequestCompletion, RequestError> {
        Err(RequestError::Busy)
    }

    fn submit_with_origin(
        &self,
        _origin: RequestOrigin,
        _context: RequestContext,
        _request: EngineRequest,
    ) -> Result<SubmissionReceipt, RequestError> {
        Err(RequestError::Busy)
    }

    fn subscribe(&self) -> CadResult<SubscriptionId> {
        Err(CadError::Unsupported(
            "mock engine client has no event ring".into(),
        ))
    }

    fn poll_events(&self, _id: SubscriptionId, _limit: usize) -> CadResult<EventPoll> {
        Err(CadError::Unsupported(
            "mock engine client has no event ring".into(),
        ))
    }

    fn unsubscribe(&self, _id: SubscriptionId) -> CadResult<()> {
        Err(CadError::Unsupported(
            "mock engine client has no event ring".into(),
        ))
    }

    fn event_watermark(&self) -> EventWatermark {
        EventWatermark::default()
    }
}

#[test]
fn synthetic_envelope_keeps_request_identity_and_context_typed() {
    let envelope = RequestEnvelope {
        id: RequestId(42),
        origin: RequestOrigin::Ui,
        context: RequestContext {
            document: DocumentId(1),
            document_generation: 4,
            viewport: ViewportId(2),
            tool_generation: Some(9),
            metrics_revision: Some(3),
            config_revision: 0,
        },
        request: EngineRequest::Interaction(InteractionRequest::BeginDraw(
            cad_app::DrawToolKind::Line,
        )),
    };
    assert_eq!(envelope.id, RequestId(42));
    assert_eq!(envelope.context.document_generation, 4);
    assert!(matches!(envelope.request, EngineRequest::Interaction(_)));
}

#[test]
fn synthetic_submission_receipt_is_distinct_from_completion() {
    let receipt = SubmissionReceipt {
        id: RequestId(5),
        status: SubmissionStatus::Queued,
    };
    let completion = RequestCompletion {
        id: RequestId(5),
        result: Err(RequestError::Execution(cad_domain::CadError::InvalidInput(
            "synthetic cause".into(),
        ))),
    };
    assert_eq!(receipt.id, completion.id);
    assert_eq!(receipt.status, SubmissionStatus::Queued);
    assert!(matches!(
        completion.result,
        Err(RequestError::Execution(cad_domain::CadError::InvalidInput(cause)))
            if cause == "synthetic cause"
    ));
}

#[test]
fn mock_engine_client_implements_the_owner_thread_surface() {
    let client: &dyn EngineClient = &MockEngineClient {
        updates: RefCell::new(HostUpdates::default()),
        session: RenderSessionHandle::default(),
        user_preference: RefCell::new(None),
    };
    assert_eq!(client.request_context().viewport, ViewportId(3));
    assert!(matches!(
        client.dispatch(EngineRequest::Interaction(InteractionRequest::Cancel)),
        Err(RequestError::Busy)
    ));
    assert!(client.take_updates().unwrap().full.is_none());
    assert_eq!(client.config_snapshot().revision, 0);
    assert!(client.set_config_json("{}").is_ok());
    assert!(client.update_config_json("{}").is_ok());
    assert!(client.apply_user_preference_json("{}").is_ok());
    assert!(client.clear_user_preference().is_ok());
    assert!(client
        .set_canvas_metrics(CanvasMetrics::new([0.0; 2], [640.0, 480.0], 2.0))
        .is_ok());
}

#[test]
fn mock_queue_surface_is_honestly_empty() {
    let client = MockEngineClient {
        updates: RefCell::new(HostUpdates::default()),
        session: RenderSessionHandle::default(),
        user_preference: RefCell::new(None),
    };
    let context = client.request_context();
    assert!(matches!(
        client.submit(
            context,
            EngineRequest::Interaction(InteractionRequest::Cancel)
        ),
        Err(RequestError::Busy)
    ));
    let report = client.pump().unwrap();
    assert_eq!((report.processed, report.pending), (0, false));
    assert!(client.poll_completions(8).is_empty());
    client.set_request_waker(Some(Rc::new(|| {})));
    client.set_request_waker(None);
}

#[test]
fn mock_clear_user_preference_really_empties_the_store() {
    let client = MockEngineClient {
        updates: RefCell::new(HostUpdates::default()),
        session: RenderSessionHandle::default(),
        user_preference: RefCell::new(None),
    };
    assert!(client.user_preference.borrow().is_none());
    client.apply_user_preference_json(r#"{"ui":{}}"#).unwrap();
    assert_eq!(
        client.user_preference.borrow().as_deref(),
        Some(r#"{"ui":{}}"#)
    );
    client.clear_user_preference().unwrap();
    assert!(client.user_preference.borrow().is_none());
    // Clearing an already-empty store is a real no-op, never a fake success
    // that leaves stale state behind.
    client.clear_user_preference().unwrap();
    assert!(client.user_preference.borrow().is_none());
}

/// Minimal implementer that deliberately omits `clear_user_preference`, so
/// the trait default is exercised rather than the mock override.
struct NoStoreClient;

impl EngineClient for NoStoreClient {
    fn dispatch(&self, _request: EngineRequest) -> Result<RequestResult, RequestError> {
        Err(RequestError::Busy)
    }
    fn request_context(&self) -> RequestContext {
        RequestContext {
            document: DocumentId(0),
            document_generation: 0,
            viewport: ViewportId(0),
            tool_generation: None,
            metrics_revision: None,
            config_revision: 0,
        }
    }
    fn take_updates(&self) -> CadResult<HostUpdates> {
        Ok(HostUpdates::default())
    }
    fn set_canvas_metrics(&self, _metrics: CanvasMetrics) -> CadResult<()> {
        Ok(())
    }
    fn render_session(&self) -> RenderSessionHandle {
        RenderSessionHandle::default()
    }
    fn config_snapshot(&self) -> ConfigSnapshot {
        ConfigSnapshot {
            effective: ViewerConfig::default(),
            revision: 0,
            preset: cad_app::viewer_config::Preset::Full,
            effective_json: "{}".into(),
        }
    }
    fn set_config_json(&self, _json: &str) -> CadResult<()> {
        Ok(())
    }
    fn update_config_json(&self, _json: &str) -> CadResult<()> {
        Ok(())
    }
    fn apply_user_preference_json(&self, _json: &str) -> CadResult<()> {
        Ok(())
    }
    fn submit(
        &self,
        _context: RequestContext,
        _request: EngineRequest,
    ) -> Result<SubmissionReceipt, RequestError> {
        Err(RequestError::Busy)
    }
    fn pump(&self) -> Result<PumpReport, RequestError> {
        Ok(PumpReport::default())
    }
    fn poll_completions(&self, _limit: usize) -> Vec<RequestCompletion> {
        Vec::new()
    }
    fn set_request_waker(&self, _waker: Option<Rc<dyn Fn()>>) {}

    fn dispatch_with_origin(
        &self,
        _origin: RequestOrigin,
        _request: EngineRequest,
    ) -> Result<RequestCompletion, RequestError> {
        Err(RequestError::Busy)
    }

    fn submit_with_origin(
        &self,
        _origin: RequestOrigin,
        _context: RequestContext,
        _request: EngineRequest,
    ) -> Result<SubmissionReceipt, RequestError> {
        Err(RequestError::Busy)
    }

    fn subscribe(&self) -> CadResult<SubscriptionId> {
        Err(CadError::Unsupported(
            "mock engine client has no event ring".into(),
        ))
    }

    fn poll_events(&self, _id: SubscriptionId, _limit: usize) -> CadResult<EventPoll> {
        Err(CadError::Unsupported(
            "mock engine client has no event ring".into(),
        ))
    }

    fn unsubscribe(&self, _id: SubscriptionId) -> CadResult<()> {
        Err(CadError::Unsupported(
            "mock engine client has no event ring".into(),
        ))
    }

    fn event_watermark(&self) -> EventWatermark {
        EventWatermark::default()
    }
}

#[test]
fn default_clear_user_preference_refuses_instead_of_faking_success() {
    let client = NoStoreClient;
    assert!(matches!(
        client.clear_user_preference(),
        Err(CadError::Unsupported(reason))
            if reason.contains("clear_user_preference")
    ));
}

#[test]
fn backend_updates_carry_raw_state_without_a_full_derivation() {
    use cad_app::recovery::ActiveBackendKind;
    use cad_app::BackendChoice;

    // A forced WebGL2 preference that actually ran on WebGPU: the raw `api`
    // label must follow the device, not the preference.
    let updates = HostUpdates {
        backend: Some(RenderBackendState {
            outcome: Some(BackendOutcome::Initialized {
                preference: BackendChoice::WebGl2,
                actual: ActiveBackendKind::WebGpu,
            }),
            api: Some("webgpu".into()),
        }),
        ..HostUpdates::default()
    };
    assert!(
        updates.full.is_none(),
        "backend delta must not force full state"
    );
    let backend = updates.backend.as_ref().unwrap();
    assert_eq!(backend.api.as_deref(), Some("webgpu"));
    assert!(backend.outcome.as_ref().unwrap().is_live());
    assert_eq!(
        backend.outcome.as_ref().unwrap().actual(),
        Some(ActiveBackendKind::WebGpu)
    );

    // Default (no device yet): both fields absent, and equality is structural.
    assert_eq!(
        RenderBackendState::default(),
        RenderBackendState {
            outcome: None,
            api: None,
        }
    );
}

fn idle_host_state() -> HostState {
    HostState {
        capabilities: HostCapabilitiesState::default(),
        document_name: "untitled".into(),
        mode: AppMode::Viewer,
        history: HistoryAvailability::default(),
        layer_rows: Vec::new(),
        selection_properties: SelectionProperties::default(),
        layouts: Vec::new(),
        active_space: SpaceId::Model,
        draw_preview: None,
        selected_draw_kind: None,
        measurement_preview: None,
        selected_measurement_kind: MeasurementToolKind::Distance,
        units: None,
        import_progress: None,
        diagnostics: Vec::new(),
        import: None,
        resources: ResourceState::default(),
    }
}

#[test]
fn idle_draw_kind_is_none_and_only_a_capture_produces_some() {
    let idle = idle_host_state();
    assert_eq!(idle.selected_draw_kind, None);
    assert!(idle.units.is_none());
    let capturing = HostState {
        selected_draw_kind: Some(DrawToolKind::Line),
        ..idle.clone()
    };
    assert_ne!(
        idle.selected_draw_kind, capturing.selected_draw_kind,
        "idle must stay distinct from an active Line capture"
    );
    assert_eq!(capturing.selected_draw_kind, Some(DrawToolKind::Line));
}

#[test]
fn catalog_status_preserves_key_and_every_raw_argument() {
    let status = StatusMessage::Catalog {
        key: "command.failed".into(),
        args: vec![
            StatusArgument {
                key: "error".into(),
                value: "unsupported source operation".into(),
            },
            StatusArgument {
                key: "source".into(),
                value: "drawing.dwg".into(),
            },
        ],
    };
    let StatusMessage::Catalog { key, args } = status else {
        panic!("catalog message expected");
    };
    assert_eq!(key, "command.failed");
    assert_eq!(args.len(), 2);
    assert_eq!(args[0].key, "error");
    assert_eq!(args[0].value, "unsupported source operation");
    assert_eq!(args[1].key, "source");
    assert_eq!(args[1].value, "drawing.dwg");
}
