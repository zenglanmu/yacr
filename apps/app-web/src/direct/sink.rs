//! The [`DirectSink`]: the [`AdmissionTarget`] of a host that owns its session on
//! the calling thread.

use cad_app::{StandardView, ToolParameter, ToolValue, ViewPlacement};
use cad_ui_core::session::{
    wire, AdmissionTarget, CadApiResults, CadApiSubmission, CadLayerWrite, CadSession,
    CadSettingKey, CadSettingValue, EntityId,
};

/// The [`AdmissionTarget`] of a host whose session is on the calling thread.
///
/// Every method applies the request through the session method the desktop owner
/// tick calls (`CadSession::command`, `CadLayerWrite::apply`, …), so the two hosts
/// resolve the same names, run the same tables and produce the same refusals.
///
/// `pending` is always `0`: a synchronous sink holds nothing between calls, so the
/// queue bound (which exists for the desktop's cross-thread buffer) is never
/// reached here. `cad_mode`/`modal_open` are the host's declared gate inputs — a
/// live wasm session means CAD is enabled, and `modal_open` is the projected popup
/// gate ([`crate::live::PopupSlot::modal_open`]), exactly like the desktop's.
pub struct DirectSink<'a> {
    session: &'a CadSession,
    cad_mode: bool,
    modal_open: bool,
    /// The last refusal an *apply* produced, so a caller can tell "the shared gate
    /// refused" from "the session refused" without re-running anything.
    refusal: Option<String>,
}

impl<'a> DirectSink<'a> {
    /// The production sink: CAD enabled, no modal popup.
    ///
    /// [`Self::with_gates`] is what the production entry uses (it passes the live
    /// popup gate); this constructor is the CAD-enabled/no-modal case on its own.
    pub fn new(session: &'a CadSession) -> Self {
        Self::with_gates(session, true, false)
    }

    /// A sink with explicit gate inputs, for the equivalence harness.
    ///
    /// The production entry always uses [`Self::new`].
    pub fn with_gates(session: &'a CadSession, cad_mode: bool, modal_open: bool) -> Self {
        Self {
            session,
            cad_mode,
            modal_open,
            refusal: None,
        }
    }

    /// Take the refusal the last apply produced (`None` when it succeeded).
    ///
    /// Diagnostic only: the same text was already returned by the failing call.
    pub fn take_refusal(&mut self) -> Option<String> {
        self.refusal.take()
    }

    /// Remember an apply outcome and hand it back unchanged.
    fn applied(&mut self, outcome: Result<(), String>) -> Result<(), String> {
        if let Err(error) = &outcome {
            self.refusal = Some(error.clone());
        }
        outcome
    }
}

impl AdmissionTarget for DirectSink<'_> {
    fn cad_mode(&self) -> bool {
        self.cad_mode
    }

    fn modal_open(&self) -> bool {
        self.modal_open
    }

    fn pending(&self, _channel: wire::Channel) -> usize {
        // A synchronous sink never holds a request: it applied it or refused it.
        0
    }

    fn command(&mut self, normalized: String) -> Result<(), String> {
        crate::platform::check_image_command(&normalized)?;
        let outcome = self.session.command(&normalized);
        self.applied(outcome)
    }

    fn runtime_aliases(&self) -> Vec<(String, String)> {
        self.session.runtime_command_aliases()
    }

    fn tool_parameter(&mut self, parameter: ToolParameter, value: ToolValue) -> Result<(), String> {
        let outcome = self.session.set_tool_parameter(parameter, value);
        self.applied(outcome)
    }

    fn tool_input(&mut self, request: wire::ToolInputRequest) -> Result<(), String> {
        let outcome = match request {
            wire::ToolInputRequest::Point { point, relative } => self
                .session
                .capture_tool_point(point.x, point.y, point.z, relative),
            wire::ToolInputRequest::Close => self.session.close_tool_capture(),
            wire::ToolInputRequest::Undo => self.session.undo_tool_point(),
            wire::ToolInputRequest::SlicePlane(plane) => {
                self.session.apply_slice_plane_option(plane)
            }
            wire::ToolInputRequest::Value { number } => self.session.apply_tool_value(number),
        };
        self.applied(outcome)
    }

    fn tool_text(&mut self, text: String) -> Result<(), String> {
        let outcome = self.session.set_tool_text(&text);
        self.applied(outcome)
    }

    fn selected_text(&mut self, text: String) -> Result<(), String> {
        let outcome = self.session.set_selected_text(&text);
        self.applied(outcome)
    }

    fn selected_property(&mut self, key: String, value: String) -> Result<(), String> {
        let outcome = self.session.set_selected_property(&key, &value);
        self.applied(outcome)
    }

    fn application_domain(&mut self, token: String) -> Result<(), String> {
        let outcome = self.session.set_application_domain(&token).map(|_| ());
        self.applied(outcome)
    }

    fn select_entities(&mut self, ids: Vec<EntityId>) -> Result<(), String> {
        // The session is on this thread, so the replacement applies inline through
        // the same `CadSession::select_entities` the desktop owner tick calls: the
        // ids are resolved against the open document and an unknown id refuses the
        // whole request (`selection.unknown_entity: <id>`), leaving the previous
        // selection untouched. Never an acknowledgement of a selection nobody made.
        let outcome = self.session.select_entities(&ids);
        self.applied(outcome)
    }

    fn standard_view(&mut self, view: StandardView) -> Result<(), String> {
        let outcome = self.session.standard_view(view);
        self.applied(outcome)
    }

    fn set_view(&mut self, placement: ViewPlacement) -> Result<(), String> {
        let outcome = self.session.set_view(placement);
        self.applied(outcome)
    }

    fn orbit(&mut self, delta: wire::OrbitDelta) -> Result<(), String> {
        // The shared rule lives on the session: `Begin`/`Update` rotate, `End`
        // closes the navigation step without rotating.
        let outcome = self.session.apply_orbit(delta);
        self.applied(outcome)
    }

    fn setting(&mut self, key: CadSettingKey, value: CadSettingValue) -> Result<(), String> {
        // The font directory is a local filesystem location, and this carrier has
        // none: a persisted path would be a value the page can never read (and a
        // silent success would hide that). Refused by name, like the image
        // commands.
        if key == CadSettingKey::FontsDir {
            return Err(crate::platform::UNSUPPORTED_FONTS_DIR.to_string());
        }
        let outcome = self.session.apply_setting(key, value).map(|_settings| ());
        self.applied(outcome)
    }

    fn layer_write(&mut self, write: CadLayerWrite) -> Result<(), String> {
        let outcome = write.apply(self.session);
        self.applied(outcome)
    }

    fn api_submit(&mut self, submission: CadApiSubmission) -> Result<(), String> {
        // Applied inline: this carrier's session is on the calling thread. The
        // answer is kept on the session, because the client polls later and the
        // sink is rebuilt for every dispatch call. A prompt that just started has
        // no answer yet; it arrives through `api_prompt_results`.
        if let Some(outcome) = self.session.submit_api_call(submission) {
            self.session.push_api_outcome(outcome);
        }
        Ok(())
    }

    fn api_results(&mut self) -> Result<CadApiResults, String> {
        // Settled submissions and completed prompts share one FIFO, exactly like
        // the desktop owner tick's shared queue.
        let mut results = self.session.take_api_outcomes();
        results.extend(self.session.api_prompt_results());
        Ok(CadApiResults { results })
    }
}
