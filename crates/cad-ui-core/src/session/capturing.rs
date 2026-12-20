#![allow(unused_imports, unused_macros)]
use super::*;

impl CadSession {
    /// Whether a draw/measurement capture currently owns pointer input.
    pub(crate) fn capturing(&self) -> bool {
        matches!(
            self.core.tool_snapshot(),
            ToolSnapshot::Drawing(_) | ToolSnapshot::Measuring(_)
        )
    }

    /// What a primary click means right now.
    ///
    /// A capture waiting for its **pre-selection** (`HATCH`, `DIVIDE`,
    /// `SCALETEXT`) routes the click as an additive selection, so the user can
    /// pick boundary/object entities after starting the command. A live
    /// point/entity capture routes it as a capture point, and every other state
    /// keeps the ordinary replace/add selection rule. `capturing()` stays true
    /// for the waiting capture, so cancel/host semantics are unchanged.
    pub(crate) fn click_intent(&self) -> ClickIntent {
        match self.core.tool_snapshot() {
            ToolSnapshot::Drawing(preview) if preview.awaits_selection() => ClickIntent::SelectAdd,
            ToolSnapshot::Drawing(_) | ToolSnapshot::Measuring(_) => ClickIntent::CapturePoint,
            ToolSnapshot::Idle | ToolSnapshot::Selecting | ToolSnapshot::Panning => {
                // `PICKADD` (User-settings / session token, initial 2): an
                // ordinary click adds to the selection set for `1`/`2` and
                // replaces it for `0`/`3`. `SelectAdd` also carries the Shift
                // removes rule; `SelectReplace` carries the Shift adds rule, so
                // Shift keeps its existing modifier role in both modes.
                if self.core.controller.borrow().session.pickadd_adds() {
                    ClickIntent::SelectAdd
                } else {
                    ClickIntent::SelectReplace
                }
            }
        }
    }

    /// Dispatch a non-interactive command through the host funnel.
    pub(crate) fn dispatch_command(&self, id: CommandId) -> Result<(), String> {
        self.dispatch_payload(id, CommandPayload::None)
    }

    /// Dispatch one command and payload, recording the refusal for `cad_status`.
    pub(crate) fn dispatch_payload(
        &self,
        id: CommandId,
        payload: CommandPayload,
    ) -> Result<(), String> {
        match self.core.command(id, payload) {
            Ok(()) => {
                *self.error.borrow_mut() = None;
                Ok(())
            }
            Err(error) => {
                let text = cad_error_text(&error);
                *self.error.borrow_mut() = Some(text.clone());
                Err(text)
            }
        }
    }

    /// Apply one frontend input through the typed engine interaction path.
    ///
    /// Pointer phases map to a typed [`InteractionRequest::Pointer`] with the
    /// **pressed button carried through** (the DOM `MouseEvent.button` numbers,
    /// see [`crate::protocol::ProbeInput::button`]), and a wheel maps to
    /// [`InteractionRequest::Scroll`] with the DOM deltaY sign inverted to the
    /// host's wheel-up-zooms-in convention.
    ///
    /// A press/release without an intervening drag is a **click**: outside a
    /// capture it emits the typed [`InteractionRequest::SelectAt`] at the
    /// release position (Replace normally, Add while Shift is held); inside a draw or
    /// measurement capture the same click is a typed
    /// [`InteractionRequest::CapturePoint`] instead. Both are tagged with the
    /// **current** canvas metrics revision and both follow the ordinary release
    /// [`InteractionRequest::Pointer`] so the host's gesture life is closed. Any
    /// drag beyond [`cad_app::input::DRAG_THRESHOLD_LOGICAL_PX`] (or a release of a different
    /// button) keeps the plain pointer mapping: this layer emits no `SelectAt` /
    /// `CapturePoint` for a drag, and the host arbitrates from its own
    /// press/move/release state. Outside a capture, a 2D primary drag is a box
    /// selection (`SelectInBox` + `CommandPayload::BoxSelect`) — unless a modal
    /// pan owns the pointer — a middle drag pans, and a 3D primary drag orbits;
    /// a drag never captures a point, and this layer holds no box-gesture state.
    ///
    /// `Enter` (`CONFIRM`) confirms a capture and `Esc`/`CANCEL` cancels it
    /// through the command funnel; this method only routes the pointer stream.
    ///
    /// The request(s) are admitted through the engine queue (`submit`), the
    /// queue is advanced (`pump`) and its terminal completions are consumed
    /// (`poll_completions`), which frees queue quota. The database is never
    /// mutated here directly. Input sequence ordering is already enforced by the
    /// frontend gate, so it is not duplicated.
    ///
    /// **Return semantics:** `Ok` means the input was *admitted* (and possibly
    /// already completed); it is not a claim that CAD work executed. `Err` means
    /// the input was malformed/unsupported (an undefined button is refused with
    /// a stable reason), admission was refused, or a terminal completion failed.
    /// The actual completion outcome is reflected in [`CadStatus::error`] from
    /// the next [`CadSession::snapshot`].
    pub fn handle_input(&self, input: &ProbeInput) -> Result<(), String> {
        self.handle_input_impl(input)
    }

    /// Admit a batch of typed interactions through the single engine path.
    ///
    /// Shared by [`CadSession::command`] (tool start/confirm/cancel) and
    /// [`CadSession::handle_input`] (pointer capture), so queue admission, the
    /// error funnel, pumping and completion draining exist exactly once. A
    /// refusal records the technical reason in [`CadSession::error`] and is
    /// returned; nothing is turned into an empty success.
    pub(crate) fn submit_interactions(
        &self,
        requests: Vec<InteractionRequest>,
    ) -> Result<(), String> {
        let context = self.core.request_context();
        for request in requests {
            match self
                .core
                .submit(context, EngineRequest::Interaction(request))
            {
                Ok(receipt) => self.track_receipt(receipt.id),
                Err(error) => {
                    let text = request_error_text(&error);
                    *self.error.borrow_mut() = Some(text.clone());
                    return Err(text);
                }
            }
        }
        let pump = self.pump();
        let completed = self.drain_completions();
        pump?;
        completed
    }
    /// Record the actual number of CAD frames the presenter has presented.
    ///
    /// The GPU lane reports its real present count here; the status never
    /// invents a frame, so a session that has presented nothing reports `0`.
    pub fn note_frame(&self, frame_count: u64) {
        self.frames.set(frame_count);
    }
    /// Advance the engine queue by one bounded pass.
    pub(crate) fn pump(&self) -> Result<(), String> {
        match self.core.pump() {
            Ok(_) => Ok(()),
            // A re-entrant pump (an active pass) is a no-op, not a failure: the
            // active pass is already advancing the queue. It never claims any
            // specific request executed.
            Err(RequestError::Busy) => Ok(()),
            Err(error) => Err(request_error_text(&error)),
        }
    }

    /// Remember an admitted request's receipt id until its terminal completion
    /// is observed. Bounded by the queue's absolute capacity.
    pub(crate) fn track_receipt(&self, id: RequestId) {
        let mut pending = self.pending.borrow_mut();
        if pending.len() >= PENDING_RECEIPT_LIMIT {
            pending.pop_front();
        }
        pending.push_back(id);
    }

    /// Drain every terminal completion (freeing queue quota) and propagate the
    /// outcomes of the requests this session admitted.
    ///
    /// A failed completion sets the session error and is returned; a successful
    /// completion clears the session error; a `Superseded` completion is a
    /// terminal non-error. A completion for a request that was never tracked is
    /// still drained (quota freed) but carries no session outcome.
    pub(crate) fn drain_completions(&self) -> Result<(), String> {
        let completions = self.core.poll_completions(COMPLETION_DRAIN);
        let mut failure: Option<String> = None;
        let mut success = false;
        for completion in completions {
            let tracked = {
                let mut pending = self.pending.borrow_mut();
                match pending.iter().position(|id| *id == completion.id) {
                    Some(index) => {
                        pending.remove(index);
                        true
                    }
                    None => false,
                }
            };
            if !tracked {
                continue;
            }
            match &completion.result {
                Ok(_) => success = true,
                // Displaced by a newer coalesced request: terminal, not an error.
                Err(RequestError::Superseded { .. }) => {}
                Err(error) => {
                    let text = request_error_text(error);
                    if failure.is_none() {
                        failure = Some(text);
                    }
                }
            }
        }
        match failure {
            Some(text) => {
                *self.error.borrow_mut() = Some(text.clone());
                Err(text)
            }
            None => {
                if success {
                    *self.error.borrow_mut() = None;
                }
                Ok(())
            }
        }
    }

    /// Count a host-published successful-import transition exactly once.
    ///
    /// The counter is not a parsed-entity count and proves nothing about
    /// reparsing; it records that the authoritative document was replaced by a
    /// **successful import**. The discriminator is the pair
    /// `(document generation, import report identity)`, both import-only:
    /// `document generation` advances only when the host publishes a replacement
    /// authoritative drawing (`note_document_replaced` runs solely from the
    /// open/import/`NewDrawing` pipelines, never from an edit commit), and the
    /// identity comes from the successful import report — it is **not** the render
    /// session observing the incoming drawing.
    ///
    /// An edit commit swaps the controller's drawing `Arc` and the host re-syncs
    /// the render session every tick, so the render session's `incoming`
    /// database pointer changes on every plain edit; it is deliberately **not**
    /// part of the key so an edit can never re-count. A failed/pending open keeps
    /// the old report and generation, `NewDrawing` clears the report (the
    /// early-reset path below), and navigation touches neither, so none of them
    /// increments the counter.
    pub(crate) fn observe_import(&self) {
        let generation = self.core.request_context().document_generation;
        let identity = self
            .core
            .controller
            .borrow()
            .last_import_report
            .as_ref()
            .map(|report| report.identity.clone());
        let Some(identity) = identity else {
            // No import report (startup demo, or `NewDrawing`): reset so a later
            // successful import counts again.
            *self.last_import.borrow_mut() = None;
            return;
        };
        let key = (generation, identity);
        if self.last_import.borrow().as_ref() != Some(&key) {
            *self.last_import.borrow_mut() = Some(key);
            self.import_count
                .set(self.import_count.get().saturating_add(1));
        }
    }

    /// Project the host's resource state into a technical error when images are
    /// missing/partial, so a partial resource set is never reported as a silent
    /// complete. Uses the existing host `resources.images`/`resource.missing`
    /// data and severity; no UI prose is hardcoded.
    pub(crate) fn observe_resources(&self) {
        let Ok(updates) = self.core.take_updates() else {
            return;
        };
        let Some(full) = updates.full else {
            return;
        };
        let mut error: Option<String> = None;
        if let Some(images) = full.resources.images.as_ref() {
            if !images.unresolved.is_empty() || !images.failed.is_empty() {
                error = Some(resource_keys_error(
                    RESOURCE_MISSING_CODE,
                    images.unresolved.iter().chain(images.failed.iter()),
                ));
            }
        }
        if error.is_none() {
            if let Some(diagnostic) = full
                .diagnostics
                .iter()
                .find(|diagnostic| diagnostic.code == RESOURCE_MISSING_CODE)
            {
                error = Some(resource_diagnostic_text(diagnostic));
            }
        }
        *self.resource_error.borrow_mut() = error;
    }
    /// After a failed resource install on a new document, clear the previous
    /// document's font/image caches on the render session so stale resources are
    /// never presented as if the new document resolved them. The GPU device is
    /// untouched. Guarded once per document generation.
    pub(crate) fn guard_stale_resources(&self) {
        let failed = matches!(
            self.core.last_status(),
            Some(StatusMessage::Catalog { ref key, .. }) if key == RESOURCE_FAILED_STATUS
        );
        if !failed {
            return;
        }
        let generation = self.core.request_context().document_generation;
        if self.resource_guard.get() == Some(generation) {
            return;
        }
        self.core.render.set_fonts(None);
        self.core.render.set_images(None);
        self.resource_guard.set(Some(generation));
    }
    /// The host's current canvas metrics revision, for tagging canvas-local
    /// interaction coordinates.
    pub(crate) fn metrics_revision(&self) -> u64 {
        self.core.request_context().metrics_revision.unwrap_or(0)
    }
}
