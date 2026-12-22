//! `SETVAR` writes for the Layer Settings variables:
//!
//! * the four stored-only drawing values (`LAYEREVAL`, `LAYERNOTIFY`,
//!   `VISRETAIN`, `XREFOVERRIDE`) go through the typed
//!   [`cad_app::CommandPayload::LayerSettings`] payload and the existing
//!   `CommandId::SetVar` handler; the host's file-settings sync marks the
//!   drawing header dirty;
//! * the three preferences (`LAYEREVALCTL`, `SHOWLAYERUSAGE`, `VISRETAINMODE`)
//!   go through the same persisted root-preference write path
//!   `SETVAR HPASSOC`/`ZOOMWHEEL` use.
//!
//! Every value is one strict integer in its closed domain; a Viewer session
//! may report but not set them (`setvar.viewer_write`), and an out-of-domain
//! value is refused without writing anything.

#![allow(unused_imports, unused_macros)]
use super::*;

impl CadSession {
    /// Write one stored-only Layer Settings drawing value through the typed
    /// payload and `CommandId::SetVar`.
    pub(super) fn setvar_layer_setting(&self, name: &str, value: &str) -> Result<(), String> {
        let expected = match name {
            "LAYEREVAL" => "one integer in 0..=2",
            "LAYERNOTIFY" => "one integer in 0..=63",
            _ => "0 or 1",
        };
        let write = match name {
            "LAYEREVAL" => match cad_app::SessionState::parse_layereval(value) {
                Some(value) => cad_app::CommandPayload::LayerSettings(
                    cad_app::LayerSettingsWrite::LayerEval(value),
                ),
                None => {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: LAYEREVAL needs {expected}, got '{value}'; \
                         nothing was written"
                    ))
                }
            },
            "LAYERNOTIFY" => match cad_app::SessionState::parse_layernotify(value) {
                Some(value) => cad_app::CommandPayload::LayerSettings(
                    cad_app::LayerSettingsWrite::LayerNotify(value),
                ),
                None => {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: LAYERNOTIFY needs {expected}, got '{value}'; \
                         nothing was written"
                    ))
                }
            },
            "VISRETAIN" => match cad_app::SessionState::parse_visretain(value) {
                Some(retain) => cad_app::CommandPayload::LayerSettings(
                    cad_app::LayerSettingsWrite::Visretain(retain),
                ),
                None => {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: VISRETAIN needs {expected}, got '{value}'; \
                         nothing was written"
                    ))
                }
            },
            "XREFOVERRIDE" => match cad_app::SessionState::parse_xrefoverride(value) {
                Some(enabled) => cad_app::CommandPayload::LayerSettings(
                    cad_app::LayerSettingsWrite::XrefOverride(enabled),
                ),
                None => {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: XREFOVERRIDE needs {expected}, got '{value}'; \
                         nothing was written"
                    ))
                }
            },
            _ => return self.refuse_argument(format!("setvar.unknown_variable: '{name}'")),
        };
        if self.core.controller.borrow().session.app_mode() == cad_app::AppMode::Viewer {
            return self.refuse_argument(format!(
                "setvar.viewer_write: {name} is a drawn-file setting; Viewer mode may report it \
                 but not set it"
            ));
        }
        self.dispatch_typed_argument(SETVAR_SELECTOR, CommandId::SetVar, write)
    }

    /// Write one persisted Layer Settings preference (`LAYEREVALCTL` /
    /// `SHOWLAYERUSAGE` / `VISRETAINMODE`) through the host's validated
    /// root-preference path.
    pub(super) fn setvar_layer_preference(&self, name: &str, value: &str) -> Result<(), String> {
        if name == "VISRETAINMODE" {
            let Some(mode) = cad_app::SessionState::parse_vis_retain_mode(value) else {
                return self.refuse_argument(format!(
                    "setvar.invalid_value: VISRETAINMODE needs one integer in 0..=2047, got \
                     '{value}'; nothing was written"
                ));
            };
            if self.core.controller.borrow().session.app_mode() == cad_app::AppMode::Viewer {
                return self.refuse_argument(format!(
                    "setvar.viewer_write: {name} is a persisted preference; Viewer mode may \
                     report it but not set it"
                ));
            }
            return self.write_vis_retain_mode(SETVAR_SELECTOR, mode);
        }
        let enabled = match name {
            "LAYEREVALCTL" => match cad_app::SessionState::parse_layer_eval_ctl(value) {
                Some(enabled) => enabled,
                None => {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: LAYEREVALCTL needs 0 or 1, got '{value}'; nothing \
                         was written"
                    ))
                }
            },
            "SHOWLAYERUSAGE" => match cad_app::SessionState::parse_show_layer_usage(value) {
                Some(enabled) => enabled,
                None => {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: SHOWLAYERUSAGE needs 0 or 1, got '{value}'; \
                         nothing was written"
                    ))
                }
            },
            _ => return self.refuse_argument(format!("setvar.unknown_variable: '{name}'")),
        };
        if self.core.controller.borrow().session.app_mode() == cad_app::AppMode::Viewer {
            return self.refuse_argument(format!(
                "setvar.viewer_write: {name} is a persisted preference; Viewer mode may report \
                 it but not set it"
            ));
        }
        match name {
            "LAYEREVALCTL" => self.write_layer_eval_ctl(SETVAR_SELECTOR, enabled),
            "SHOWLAYERUSAGE" => self.write_show_layer_usage(SETVAR_SELECTOR, enabled),
            _ => return self.refuse_argument(format!("setvar.unknown_variable: '{name}'")),
        }
    }
}
