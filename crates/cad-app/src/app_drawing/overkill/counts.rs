#![allow(unused_imports, unused_macros)]
use super::*;

/// The documented counters behind the `overkill.applied` report.
#[derive(Default)]
pub(crate) struct Counts {
    pub(crate) duplicates: usize,
    pub(crate) merged: usize,
    pub(crate) polylines_optimized: usize,
    pub(crate) polyline_collapsed: usize,
    pub(crate) polyline_layout_unsupported: usize,
    pub(crate) arcs_over_circles: usize,
    pub(crate) duplicate_segments: usize,
}
/// Read the optional typed settings; `None` means the declared dialog defaults.
pub(crate) fn overkill_settings(command: &Command) -> CadResult<OverkillSettings> {
    match &command.payload {
        CommandPayload::None => Ok(OverkillSettings::default()),
        CommandPayload::SelectionTool(payload) => match payload.as_ref() {
            SelectionToolPayload::Overkill(settings) => Ok((**settings).clone()),
            _ => Err(CadError::InvalidInput(
                "overkill.invalid_payload: OVERKILL accepts only its own settings".into(),
            )),
        },
        _ => Err(CadError::InvalidInput(
            "overkill.invalid_payload: OVERKILL takes no payload or its typed settings".into(),
        )),
    }
}
