#![allow(unused_imports, unused_macros)]
use super::*;

/// Map one DOM input to a typed interaction request (the stateless mapping).
///
/// `resize` is deliberately refused: the caller applies it through
/// [`CadSession::set_canvas_metrics`], so an input that is not a CAD interaction
/// is never silently accepted.
pub(crate) fn interaction_request(
    input: &ProbeInput,
    revision: u64,
) -> Result<InteractionRequest, String> {
    match input.kind {
        // A DOM dblclick: the first click already selected the face/body, so the
        // repeat uses the current selection and the click position as the seed.
        InputKind::PointerDouble => Ok(InteractionRequest::RepeatPressPull {
            point: canvas_point(input, revision, true)?,
        }),
        InputKind::PointerDown | InputKind::PointerMove | InputKind::PointerUp => {
            let phase = match input.kind {
                InputKind::PointerDown => PointerPhase::Down,
                InputKind::PointerMove => PointerPhase::Move,
                _ => PointerPhase::Up,
            };
            // The host owns the navigation decisions: a primary or middle drag
            // pans the 2D view (the primary button orbits a 3D one).
            pointer_request(input, revision, phase, Some(pointer_button(input.button)?))
        }
        // A cancel/blur is a terminal event and carries no coordinates: a zero
        // position is supplied only to satisfy the typed request; the host's
        // cancel path ignores it.
        InputKind::PointerCancel | InputKind::Blur => Ok(InteractionRequest::Pointer {
            id: POINTER_ID,
            kind: pointer_kind(input.device),
            phase: PointerPhase::Cancel,
            button: None,
            position: canvas_point(input, revision, false)?,
            modifiers: Modifiers::default(),
        }),
        InputKind::Wheel => {
            let dx = input.dx.unwrap_or(0.0);
            let dy = input.dy.unwrap_or(0.0);
            if !dx.is_finite() || !dy.is_finite() {
                return Err("wheel delta must be finite".to_string());
            }
            Ok(InteractionRequest::Scroll {
                delta_logical: scroll_delta(f64::from(dx), f64::from(dy)),
                position: canvas_point(input, revision, true)?,
                modifiers: Modifiers::default(),
            })
        }
        InputKind::Resize => Err("resize is applied through set_canvas_metrics".to_string()),
        // A pinch is continuous navigation: one typed `Pinch` carrying the
        // midpoint delta and the incremental zoom multiplier.
        InputKind::Pinch => pinch_request(input, revision),
        // A pointer leave is a non-terminal, coordinate-free event: it clears
        // the cursor overlay. Any coordinates it happens to carry are ignored
        // (exactly like cancel/blur), so it makes no metrics-revision demand.
        InputKind::PointerLeave => Ok(InteractionRequest::ClearCursor),
        // The keyboard-only selection-cycling step: no coordinates, no press
        // state (the host resolves the stack at its own live cursor).
        InputKind::CycleSelection => Ok(InteractionRequest::CycleSelection),
    }
}
/// A canvas-local position tagged with the current metrics revision.
///
/// `required` selects the pointer/wheel path (finite `x` and `y` mandatory) from
/// the cancel/blur path (coordinates absent, so the origin is used).
pub(crate) fn canvas_point(
    input: &ProbeInput,
    revision: u64,
    required: bool,
) -> Result<PointInput, String> {
    match (input.x, input.y) {
        (Some(x), Some(y)) => {
            if !x.is_finite() || !y.is_finite() {
                return Err("pointer position must be finite".to_string());
            }
            Ok(PointInput::CanvasLocal {
                logical_position: [f64::from(x), f64::from(y)],
                metrics_revision: revision,
            })
        }
        _ if required => Err("pointer position requires finite x and y".to_string()),
        _ => Ok(PointInput::CanvasLocal {
            logical_position: [0.0, 0.0],
            metrics_revision: revision,
        }),
    }
}
/// Invert the DOM wheel deltaY sign to the host convention.
///
/// The DOM reports a wheel-up as a negative `deltaY`; the host's scroll handler
/// zooms in on a positive `delta_logical[1]`, so the sign is flipped exactly
/// once (matching the web host's `normalized_scroll_delta`).
pub(crate) fn scroll_delta(dx: f64, dy: f64) -> [f64; 2] {
    [dx, -dy]
}
impl CadSession {
    /// Apply one input, publishing the derived render state before returning.
    ///
    /// This is the per-input body; [`CadSession::handle_input`] keeps the
    /// one-publication-per-input behaviour, while [`CadSession::handle_inputs`]
    /// brackets a whole tick's inputs and publishes once.
    pub(crate) fn handle_input_impl(&self, input: &ProbeInput) -> Result<(), String> {
        let click = self.click_intent();
        let (requests, next_press) = plan_input(
            self.press.borrow().as_ref().copied(),
            input,
            self.metrics_revision(),
            click,
        )?;
        self.submit_interactions(requests)?;
        *self.press.borrow_mut() = next_press;
        Ok(())
    }

    /// Apply an ordered tick's worth of inputs under one render publication.
    ///
    /// Every input is still admitted and executed in order (wheel deltas are
    /// never summed here, no pointer phase is dropped and no command ordering
    /// changes); only the derived render publication is deferred, so N inputs in
    /// one tick produce one `sync_render`/`request_preparation` instead of N.
    ///
    /// The first refusal is returned after the batch is closed, so a rejected
    /// input never leaves the batch depth set. If every input was admitted but
    /// the single flush failed, that flush error is returned instead (the next
    /// tick's `sync_view` retries the publication).
    pub fn handle_inputs(&self, inputs: &[ProbeInput]) -> Result<(), String> {
        self.core.begin_render_batch();
        let mut first_error = None;
        for input in inputs {
            if let Err(error) = self.handle_input_impl(input) {
                if first_error.is_none() {
                    first_error = Some(error);
                }
            }
        }
        let flush = self
            .core
            .end_render_batch()
            .map_err(|error| cad_error_text(&error));
        match first_error {
            Some(error) => Err(error),
            None => flush,
        }
    }
}
