//! `SETVAR` writes for the four stored-only Layer Settings drawing values
//! (`LAYEREVAL`, `LAYERNOTIFY`, `VISRETAIN`, `XREFOVERRIDE`).
//!
//! The typed payload is re-validated here and written into the session mirror
//! of the drawing's `file_settings`; the host's file-settings sync marks the
//! document header dirty and the archive carries the values (minor 76). The
//! values are **stored only**: no new-layer evaluation, notification, xref
//! reload or ByLayer evaluation is run.

#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Write one stored-only Layer Settings drawing value through
    /// [`crate::CommandId::SetVar`] and the typed payload.
    ///
    /// Viewer mode may report the value but not set it (`PermissionDenied`).
    /// A value outside the closed domain is refused by the session setter and
    /// nothing is written.
    pub(crate) fn write_layer_setting_command(
        &mut self,
        session: &mut SessionState,
        _command: &Command,
        write: &LayerSettingsWrite,
    ) -> CadResult<CommandOutcome> {
        if session.app_mode() == AppMode::Viewer {
            return Err(CadError::PermissionDenied);
        }
        let (name, value) = match write {
            LayerSettingsWrite::LayerEval(value) => {
                session.set_layereval(*value)?;
                ("LAYEREVAL", value.to_string())
            }
            LayerSettingsWrite::LayerNotify(value) => {
                session.set_layernotify(*value)?;
                ("LAYERNOTIFY", value.to_string())
            }
            LayerSettingsWrite::Visretain(retain) => {
                session.set_visretain(*retain);
                ("VISRETAIN", if *retain { "1" } else { "0" }.to_string())
            }
            LayerSettingsWrite::XrefOverride(enabled) => {
                session.set_xrefoverride(*enabled);
                (
                    "XREFOVERRIDE",
                    if *enabled { "1" } else { "0" }.to_string(),
                )
            }
        };
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "layer.settings.value".into(),
                message: format!(
                    "SETVAR {name} = {value} (integer); stored in the drawing's file settings \
                     (stored only: no new-layer evaluation, notification, xref reload or ByLayer \
                     override behavior is run)"
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
