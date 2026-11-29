#![allow(unused_imports, unused_macros)]
use super::*;

impl HostCore {
    pub(crate) fn submit_with_origin_impl(
        &self,
        origin: RequestOrigin,
        context: RequestContext,
        request: EngineRequest,
    ) -> Result<SubmissionReceipt, RequestError> {
        if self.request_engine_busy() {
            return Err(RequestError::Busy);
        }
        if !admissible_for_submit(&request) {
            return Err(RequestError::Execution(CadError::InvalidInput(
                "request requires the synchronous gesture path".into(),
            )));
        }
        // Reserve before the queue mutation; a rejected submission releases it
        // with no id and no mutation.
        let permit = self.events.reserve_trace(TRACE_ALLOWANCE)?;
        match self
            .queue
            .submit_with_origin_effects(origin, context, request)
        {
            Ok(effects) => {
                self.permits.borrow_mut().insert(
                    effects.receipt.id,
                    PermitEntry {
                        permit,
                        origin,
                        context,
                    },
                );
                // A coalesced/displaced request never executed: publish its lone
                // `Finished` immediately with its OLD context, then drop the
                // permit (the real `Superseded` completion stays in the queue,
                // unclaimed, never stolen).
                if let Some(displaced) = effects.superseded {
                    if let Some(entry) = self.permits.borrow_mut().remove(&displaced.id) {
                        let PermitEntry {
                            mut permit,
                            origin,
                            context,
                        } = entry;
                        self.publish_finished_only(
                            &mut permit,
                            origin,
                            &context,
                            displaced.id,
                            &Err(RequestError::Superseded { by: displaced.by }),
                        );
                    }
                }
                if self.queue.take_wake() {
                    self.invoke_request_waker();
                }
                Ok(effects.receipt)
            }
            Err(error) => {
                drop(permit);
                Err(error)
            }
        }
    }

    /// Take terminal completions, freeing quota. Executed requests removed their
    /// permit at completion and displaced requests published theirs at submit, so
    /// no trace work remains here (this never steals a completion).
    pub(crate) fn poll_completions_impl(&self, limit: usize) -> Vec<RequestCompletion> {
        self.queue.poll_completions(limit)
    }

    pub(crate) fn subscribe_impl(&self) -> CadResult<SubscriptionId> {
        self.events.subscribe()
    }

    pub(crate) fn poll_events_impl(
        &self,
        id: SubscriptionId,
        limit: usize,
    ) -> CadResult<EventPoll> {
        self.events.poll_events(id, limit)
    }

    pub(crate) fn unsubscribe_impl(&self, id: SubscriptionId) -> CadResult<()> {
        self.events.unsubscribe(id)
    }

    pub(crate) fn event_watermark_impl(&self) -> EventWatermark {
        self.events.watermark()
    }

    /// Bridge for an external backend action (Web) that must run as a real,
    /// traced `SwitchBackend` command.
    ///
    /// Preflight validates the variant/payload/document/viewport/permission with
    /// no side effect; only then does it take the sync guard, reserve a trace and
    /// allocate a shared id, release every borrow, and invoke `action`. The
    /// action's result becomes the request's real completion (same `Arc` on
    /// success, a real-id failure completion otherwise) and drives a real
    /// `CommandStarted`/`CommandFinished` pair. This is only for `SwitchBackend`;
    /// it is not a general external-request classification and never nests
    /// `with_sync_request`.
    pub fn dispatch_external_with_origin(
        &self,
        origin: RequestOrigin,
        request: EngineRequest,
        action: impl FnOnce() -> Result<Arc<CommandOutcome>, RequestError>,
    ) -> Result<RequestCompletion, RequestError> {
        let EngineRequest::Command(command) = &request else {
            return Err(RequestError::Execution(CadError::InvalidInput(
                "dispatch_external_with_origin accepts a SwitchBackend command only".into(),
            )));
        };
        if command.id != CommandId::SwitchBackend {
            return Err(RequestError::Execution(CadError::InvalidInput(
                "dispatch_external_with_origin accepts a SwitchBackend command only".into(),
            )));
        }
        if command.schema_version != 1 {
            return Err(RequestError::Execution(CadError::InvalidInput(
                "unsupported command schema version".into(),
            )));
        }
        // The real cross-layer request carries the backend choice; a `None`
        // compatibility shim is refused (no fake bypass).
        if !matches!(command.payload, CommandPayload::Backend(_)) {
            return Err(RequestError::Execution(CadError::InvalidInput(
                "SwitchBackend requires a Backend(choice) payload".into(),
            )));
        }
        let context = self.request_context();
        if command.document != context.document || command.viewport != context.viewport {
            return Err(RequestError::StaleContext);
        }
        // Host-authoritative permission, with the borrow released before action.
        {
            let c = self.controller.borrow();
            c.session
                .authorize(CommandId::SwitchBackend)
                .map_err(RequestError::Execution)?;
        }

        let _guard = self.begin_sync_request()?;
        let mut permit = self.events.reserve_trace(TRACE_ALLOWANCE)?;
        self.require_request_event_headroom(&permit)?;
        let id = self.queue.allocate_sync_id()?;
        let pre = self.trace_state();

        // No internal borrow is held here: the external action runs freely.
        let action_result = action();
        let mut events = vec![EngineEvent::CommandStarted {
            command: CommandId::SwitchBackend,
        }];
        let finished: Arc<Result<Arc<CommandOutcome>, CadError>> = match &action_result {
            Ok(outcome) => Arc::new(Ok(outcome.clone())),
            Err(error) => Arc::new(Err(request_error_to_cad(error.clone()))),
        };
        events.push(EngineEvent::CommandFinished {
            command: CommandId::SwitchBackend,
            result: finished,
        });
        if let Ok(outcome) = &action_result {
            if let Some(changes) = &outcome.changes {
                events.push(EngineEvent::EntitiesChanged {
                    changes: changes.clone(),
                });
            }
        }
        events.extend(self.changed_events());
        let result: Result<RequestResult, RequestError> = action_result.map(RequestResult::Command);
        let post = self.trace_state();
        let exec = EngineExecution {
            result,
            events,
            pre,
            post,
        };
        let result = exec.result.clone();
        let header = TraceHeader {
            id,
            origin,
            kind: RequestKind::Command,
        };
        self.publish_request(&mut permit, &header, exec);
        Ok(RequestCompletion { id, result })
    }
}
/// Map a refusal/failure back to a `CadError` for a command-event payload.
pub(crate) fn request_error_to_cad(error: RequestError) -> CadError {
    match error {
        RequestError::Execution(error) => error,
        RequestError::Cancelled => CadError::Cancelled,
        RequestError::StaleContext => CadError::StaleResult,
        RequestError::Busy => CadError::InvalidInput("engine is busy".into()),
        RequestError::QueueFull => CadError::InvalidInput("request queue is full".into()),
        RequestError::Superseded { .. } => CadError::Cancelled,
    }
}
/// Default-constructible permit map alias for the host field.
pub(crate) type PermitMap = BTreeMap<RequestId, PermitEntry>;
