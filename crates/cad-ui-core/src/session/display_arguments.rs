//! `SHADOWS`/`FOG`: the SketchUp display-settings typed lines.
//!
//! The session parses the line and dispatches the corresponding payload; the
//! application owns the document write, the undo step and every semantic
//! refusal, so the typed line and a direct payload caller agree.

use cad_app::{CommandId, CommandPayload, DisplayCommand};

use super::commands::{
    invalid_fog_argument_reason, invalid_shadows_argument_reason, parse_fog_argument,
    parse_shadows_argument, FOG_SELECTOR, SHADOWS_SELECTOR,
};
use super::HostSurfaceMode;

/// A `dom-canvas` carrier has no cast-shadow pass in this slice: the request is
/// refused by name rather than persisted as a flag nothing can draw.
pub const UNSUPPORTED_CAST_SHADOWS: &str = "unsupported-runtime: shadows.cast";

impl super::CadSession {
    /// Apply one typed `SHADOWS <option>` line.
    pub(super) fn shadows_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(option) = parse_shadows_argument(argument) else {
            return self.refuse_argument(invalid_shadows_argument_reason(text));
        };
        // `CAST OFF` is always accepted (it is the default). `CAST ON` needs a
        // renderer that can honor it; the wasm/WebGL carrier cannot yet, and
        // refusing keeps the document from recording a request no pass draws.
        if matches!(option, DisplayCommand::Cast(true))
            && self.surface_mode() == HostSurfaceMode::DomCanvas
        {
            return self.refuse_argument(format!(
                "{UNSUPPORTED_CAST_SHADOWS}: this dom-canvas carrier has no cast-shadow \
                 pass; SHADOWS CAST ON was refused and nothing was written"
            ));
        }
        self.dispatch_typed_argument(
            SHADOWS_SELECTOR,
            CommandId::Shadows,
            CommandPayload::Display(option),
        )
    }

    /// Apply one typed `FOG <option>` line.
    pub(super) fn fog_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(option) = parse_fog_argument(argument) else {
            return self.refuse_argument(invalid_fog_argument_reason(text));
        };
        self.dispatch_typed_argument(
            FOG_SELECTOR,
            CommandId::Fog,
            CommandPayload::Display(option),
        )
    }
}
