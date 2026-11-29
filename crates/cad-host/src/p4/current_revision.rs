#![allow(unused_imports, unused_macros)]
use super::*;

impl HostCore {
    fn current_revision(&self) -> Revision {
        self.controller
            .borrow()
            .drawing()
            .map(|drawing| drawing.revision())
            .unwrap_or(Revision(0))
    }

    /// Pre/post execution snapshot for one request.
    pub(crate) fn trace_state(&self) -> TraceState {
        TraceState {
            context: self.request_context(),
            revision: self.current_revision(),
        }
    }

    fn envelope(
        &self,
        context: &RequestContext,
        revision: Revision,
        request_id: Option<RequestId>,
        origin: RequestOrigin,
        transaction: Option<TransactionId>,
        event: EngineEvent,
    ) -> EventEnvelope {
        EventEnvelope {
            sequence: 0,
            request_id,
            origin,
            document: context.document,
            generation: context.document_generation,
            revision,
            transaction,
            event,
        }
    }

    /// Selection/tool diff events for the request that just ran, using the real
    /// session revisions (never fabricated).
    pub(crate) fn changed_events(&self) -> Vec<EngineEvent> {
        let mut events = Vec::new();
        let refs = self.controller.borrow().session.selection.refs().to_vec();
        {
            let mut last = self.last_selection.borrow_mut();
            if *last != refs {
                *last = refs.clone();
                let revision = self.selection_revision.get().saturating_add(1);
                self.selection_revision.set(revision);
                events.push(EngineEvent::SelectionChanged { revision, refs });
            }
        }
        let generation = self.controller.borrow().session.tool_generation;
        if generation != self.last_tool_generation.get() {
            self.last_tool_generation.set(generation);
            let kind = tool_kind(&self.controller.borrow().session.tool);
            events.push(EngineEvent::ToolChanged { generation, kind });
        }
        events
    }

    /// Route a controlled API request through the application's real transaction
    /// path (never a raw database write).
    fn run_api(&self, target: ApiTarget, request: ApiRequest) -> CadResult<ApiOutcome> {
        let mut guard = self.controller.borrow_mut();
        let HostController {
            application,
            session,
            ..
        } = &mut *guard;
        application.execute_api(session, target, request)
    }

    fn transaction_of(result: &Result<RequestResult, RequestError>) -> Option<TransactionId> {
        match result {
            Ok(RequestResult::Command(outcome)) => {
                outcome.changes.as_ref().map(|changes| changes.transaction)
            }
            Ok(RequestResult::Api(outcome)) => {
                outcome.changes.as_ref().map(|changes| changes.transaction)
            }
            _ => None,
        }
    }

    /// Execute one request through the host funnel and collect its trace.
    ///
    /// The returned [`EngineExecution`] carries the ordered events plus the
    /// pre/post snapshots. Entity changes are harvested from **every** successful
    /// raw command trace (so Confirm via the outer `Interaction` still surfaces
    /// its `ChangeSet`) as well as the outer command/API outcome, de-duplicated by
    /// `TransactionId` with the original `Arc` preserved (never re-created).
    pub(crate) fn execute_engine_request(&self, request: EngineRequest) -> EngineExecution {
        let pre = self.trace_state();
        self.pending_trace.borrow_mut().clear();
        let result = match request {
            EngineRequest::Command(command) => self
                .execute_with_outcome(command)
                .map(|outcome| {
                    RequestResult::Command(
                        outcome.unwrap_or_else(|| Arc::new(CommandOutcome::none())),
                    )
                })
                .map_err(RequestError::Execution),
            EngineRequest::Interaction(request) => self
                .dispatch_interaction(request)
                .map(RequestResult::Interaction)
                .map_err(RequestError::Execution),
            EngineRequest::Api { target, request } => self
                .run_api(target, request)
                .map(|outcome| RequestResult::Api(Arc::new(outcome)))
                .map_err(RequestError::Execution),
        };
        let traces = std::mem::take(&mut *self.pending_trace.borrow_mut());

        let mut events = Vec::new();
        let mut changes: Vec<Arc<ChangeSet>> = Vec::new();
        for trace in &traces {
            events.push(EngineEvent::CommandStarted {
                command: trace.command,
            });
            // The trace's own `Arc<CommandOutcome>` (same Arc the outer completion
            // shares when the command is the outer request).
            events.push(EngineEvent::CommandFinished {
                command: trace.command,
                result: Arc::new(trace.result.clone()),
            });
            if let Ok(outcome) = &trace.result {
                if let Some(change_set) = &outcome.changes {
                    changes.push(change_set.clone());
                }
            }
        }
        match &result {
            Ok(RequestResult::Command(outcome)) => {
                if let Some(change_set) = &outcome.changes {
                    changes.push(change_set.clone());
                }
            }
            Ok(RequestResult::Api(outcome)) => {
                if let Some(change_set) = &outcome.changes {
                    changes.push(change_set.clone());
                }
            }
            _ => {}
        }
        let mut seen: Vec<TransactionId> = Vec::new();
        for change_set in changes {
            if !seen.contains(&change_set.transaction) {
                seen.push(change_set.transaction);
                // The host's accumulated dirty scope must cover every commit
                // that reaches the document, including the API path (`run_api`
                // bypasses the controller wrappers) and `Interaction` traces
                // (ADR-0037 D8/D12 Phase 2). Merge is a union, so a commit the
                // wrappers already noted is counted once.
                self.controller
                    .borrow_mut()
                    .note_change_scope(&change_set.scope);
                events.push(EngineEvent::EntitiesChanged {
                    changes: change_set,
                });
            }
        }
        // A committed edit can introduce the drawing's **first** text after the
        // open funnel already ran its install (a pasted Dimension/Text, an undone
        // erase, a command-built dimension): the file was opened text-less, so no
        // shaping engine exists and the new text would stay unshaped. This is the
        // one funnel every edit passes through — command, interaction and API
        // request alike — so the install belongs here, not only on the draw
        // confirm. `seen` non-empty means at least one real transaction committed;
        // a read-only request (zoom, select, diagnostics) keeps the open funnel's
        // result. The call is cheap when an engine is already installed.
        if !seen.is_empty() {
            if let Err(error) = self.ensure_fonts_for_text() {
                self.note_post_commit_error(&error);
            }
            // A committed edit may have added/removed/retargeted a raster image
            // (IMAGEATTACH, ERASE, UNDO). The open funnel installed the cache
            // once; reinstall only when the referenced key set actually changed,
            // so an unchanged drawing never re-decodes on every command.
            if let Err(error) = self.sync_images_if_changed() {
                self.note_post_commit_error(&error);
            }
        }
        events.extend(self.changed_events());
        let post = self.trace_state();
        EngineExecution {
            result,
            events,
            pre,
            post,
        }
    }

    fn report_event_failure(&self, error: &RequestError) {
        // Never silent: a trace publish anomaly is surfaced as an explicit
        // diagnostic while the already-executed completion is preserved.
        let _ = self.set_external_status(format!("event trace publish failed: {error:?}"));
    }

    /// Publish the ordered trace for one executed request through `permit`.
    ///
    /// `RequestStarted`/`CommandStarted` carry the pre-execution document state;
    /// `EntitiesChanged` its real `changes.after`/transaction; every other
    /// terminal event (and `RequestFinished`) the post-execution state.
    pub(crate) fn publish_request(
        &self,
        permit: &mut TracePermit,
        header: &TraceHeader,
        exec: EngineExecution,
    ) {
        let transaction = Self::transaction_of(&exec.result);
        let mut envelopes = Vec::with_capacity(exec.events.len() + 2);
        envelopes.push(self.envelope(
            &exec.pre.context,
            exec.pre.revision,
            Some(header.id),
            header.origin,
            transaction,
            EngineEvent::RequestStarted {
                classification: header.kind,
            },
        ));
        for event in exec.events {
            let (context, revision, event_transaction) = match &event {
                EngineEvent::CommandStarted { .. } => {
                    (&exec.pre.context, exec.pre.revision, transaction)
                }
                EngineEvent::EntitiesChanged { changes } => {
                    (&exec.post.context, changes.after, Some(changes.transaction))
                }
                _ => (&exec.post.context, exec.post.revision, transaction),
            };
            envelopes.push(self.envelope(
                context,
                revision,
                Some(header.id),
                header.origin,
                event_transaction,
                event,
            ));
        }
        let shared: SharedRequestResult = Arc::new(exec.result.clone());
        envelopes.push(self.envelope(
            &exec.post.context,
            exec.post.revision,
            Some(header.id),
            header.origin,
            transaction,
            EngineEvent::RequestFinished { result: shared },
        ));
        if let Err(error) = permit.publish_batch(envelopes) {
            self.report_event_failure(&error);
        }
    }

    /// Publish only the terminal `RequestFinished` (no `RequestStarted`).
    ///
    /// A stale queued request was never admitted for real execution and a
    /// superseded request never ran: both publish a lone `Finished` using their
    /// original permit and their captured (old) context.
    pub(crate) fn publish_finished_only(
        &self,
        permit: &mut TracePermit,
        origin: RequestOrigin,
        context: &RequestContext,
        id: RequestId,
        result: &Result<RequestResult, RequestError>,
    ) {
        let transaction = Self::transaction_of(result);
        let shared: SharedRequestResult = Arc::new(result.clone());
        let envelope = self.envelope(
            context,
            self.current_revision(),
            Some(id),
            origin,
            transaction,
            EngineEvent::RequestFinished { result: shared },
        );
        if let Err(error) = permit.publish(envelope) {
            self.report_event_failure(&error);
        }
    }

    // --- EngineClient P4 backends -------------------------------------------

    pub(crate) fn dispatch_with_origin_impl(
        &self,
        origin: RequestOrigin,
        request: EngineRequest,
    ) -> Result<RequestCompletion, RequestError> {
        let _guard = self.begin_sync_request()?;
        // Reserve the trace before allocating identity: a rejection releases the
        // permit with no id and no side effect.
        let mut permit = self.events.reserve_trace(TRACE_ALLOWANCE)?;
        self.require_request_event_headroom(&permit)?;
        let id = self.queue.allocate_sync_id()?;
        let header = TraceHeader {
            id,
            origin,
            kind: request.kind(),
        };
        let exec = self.execute_engine_request(request);
        let result = exec.result.clone();
        self.publish_request(&mut permit, &header, exec);
        Ok(RequestCompletion { id, result })
    }

    /// Prove the fixed per-request event bound fits the reserved allowance before
    /// any business runs, so a committed batch is never truncated.
    pub(crate) fn require_request_event_headroom(
        &self,
        permit: &TracePermit,
    ) -> Result<(), RequestError> {
        if permit.remaining() < REQUEST_EVENT_BOUND {
            return Err(RequestError::Execution(CadError::Invariant(
                "trace allowance is below the request event bound".into(),
            )));
        }
        Ok(())
    }

    /// Execute one already-admitted queued request: confirm its permit **before**
    /// business, run the traced business, then publish and complete.
    ///
    /// A missing permit is an explicit invariant refusal that never runs the
    /// business and never re-reserves after the fact.
    pub(crate) fn run_queued(
        &self,
        executing: cad_engine::queue::Executing<'_>,
        origin: RequestOrigin,
        request: EngineRequest,
    ) {
        let id = executing.id();
        let kind = request.kind();
        let Some(entry) = self.permits.borrow_mut().remove(&id) else {
            executing.complete(Err(RequestError::Execution(CadError::Invariant(
                "queued request had no reserved trace permit".into(),
            ))));
            return;
        };
        let mut permit = entry.permit;
        if let Err(error) = self.require_request_event_headroom(&permit) {
            executing.complete(Err(error));
            return;
        }
        let header = TraceHeader { id, origin, kind };
        let exec = self.execute_engine_request(request);
        let result = exec.result.clone();
        self.publish_request(&mut permit, &header, exec);
        executing.complete(result);
    }

    /// Complete a stale queued request: publish only its terminal `Finished`
    /// (no `RequestStarted`) with its old context and permit.
    pub(crate) fn finish_queued_stale(
        &self,
        executing: cad_engine::queue::Executing<'_>,
        origin: RequestOrigin,
        context: RequestContext,
    ) {
        let id = executing.id();
        if let Some(entry) = self.permits.borrow_mut().remove(&id) {
            let mut permit = entry.permit;
            self.publish_finished_only(
                &mut permit,
                origin,
                &context,
                id,
                &Err(RequestError::StaleContext),
            );
        }
        executing.complete(Err(RequestError::StaleContext));
    }
}
