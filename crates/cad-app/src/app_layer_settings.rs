//! `SETVAR` writes for the four drawing Layer Settings values (`LAYEREVAL`,
//! `LAYERNOTIFY`, `VISRETAIN`, `XREFOVERRIDE`).
//!
//! The typed payload is re-validated here and written into the session mirror
//! of the drawing's `file_settings`; the host's file-settings sync marks the
//! document header dirty and the archive carries the values (minor 76).
//! `VISRETAIN` is consumed by the xref attach/reload merge (`1` keeps host
//! overrides, `0` replaces xref-dependent layer attributes from the source).
//! `XREFOVERRIDE` is consumed when referenced content is merged: `1` treats
//! each imported xref entity's colour, linetype, lineweight and transparency
//! as ByLayer. `LAYEREVAL`/`LAYERNOTIFY` run no evaluation or notification.

#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Write one Layer Settings drawing value through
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
        let (name, value, behavior) = match write {
            LayerSettingsWrite::LayerEval(value) => {
                session.set_layereval(*value)?;
                (
                    "LAYEREVAL",
                    value.to_string(),
                    "no new-layer evaluation is run",
                )
            }
            LayerSettingsWrite::LayerNotify(value) => {
                session.set_layernotify(*value)?;
                (
                    "LAYERNOTIFY",
                    value.to_string(),
                    "no new-layer notification is produced",
                )
            }
            LayerSettingsWrite::Visretain(retain) => {
                session.set_visretain(*retain);
                (
                    "VISRETAIN",
                    if *retain { "1" } else { "0" }.to_string(),
                    if *retain {
                        "reloading an external reference keeps xref-dependent layer \
                         overrides"
                    } else {
                        "reloading an external reference replaces xref-dependent layer \
                         properties from the referenced drawing"
                    },
                )
            }
            LayerSettingsWrite::XrefOverride(enabled) => {
                session.set_xrefoverride(*enabled);
                (
                    "XREFOVERRIDE",
                    if *enabled { "1" } else { "0" }.to_string(),
                    if *enabled {
                        "entities merged from referenced drawings are treated as ByLayer"
                    } else {
                        "entities merged from referenced drawings keep their own properties"
                    },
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
                     ({behavior})"
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
