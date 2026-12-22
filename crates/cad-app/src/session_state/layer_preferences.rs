//! The `LAYEREVALCTL`, `SHOWLAYERUSAGE` and `VISRETAINMODE` preference mirrors.
//!
//! All three are user/registry-level preferences, persisted in the host's
//! `preference.json` as the root `layerEvalCtl` (default `true` = `1`) and
//! `showLayerUsage` (default `false` = `0`) and `visRetainMode` (default `0`)
//! leaves. The session keeps a mirror
//! seeded on startup and after a document replacement; `SETVAR`/`SYSVDLG` write
//! back through the host's validated preference path.
//!
//! `SHOWLAYERUSAGE` is consumed by the Layers palette (empty-layer indicator);
//! `LAYEREVALCTL` has no behavior consumer in this build (there is no
//! unreconciled-layer filter or new-layer notification), so it is stored and
//! reported only — the mapping to the Layer Settings group checkbox is an
//! implementation inference, not a claim that filtering runs.

use cad_domain::{CadError, CadResult};

use super::SessionState;

/// The documented `LAYEREVALCTL` initial value (`1`: new-layer evaluation
/// control enabled).
pub const DEFAULT_LAYER_EVAL_CTL: bool = true;
/// The documented `SHOWLAYERUSAGE` initial value (`0`: do not indicate unused
/// layers).
pub const DEFAULT_SHOW_LAYER_USAGE: bool = false;
/// The documented `VISRETAINMODE` initial value (`0`: no xref layer property
/// is synchronized/reloaded from the referenced drawing).
pub const DEFAULT_VIS_RETAIN_MODE: u16 = 0;

impl SessionState {
    /// `LAYEREVALCTL` (`1` default): stored preference mirror only.
    pub fn layer_eval_ctl(&self) -> bool {
        self.layer_eval_ctl
    }

    /// Set the `LAYEREVALCTL` session mirror (host seeding and rollback).
    pub fn set_layer_eval_ctl(&mut self, enabled: bool) {
        self.layer_eval_ctl = enabled;
    }

    /// Parse `LAYEREVALCTL`: one strict `0` or `1` integer.
    pub fn parse_layer_eval_ctl(text: &str) -> Option<bool> {
        parse_flag(text)
    }

    /// `SHOWLAYERUSAGE` (`0` default): whether the Layers palette indicates
    /// unused layers.
    pub fn show_layer_usage(&self) -> bool {
        self.show_layer_usage
    }

    /// Set the `SHOWLAYERUSAGE` session mirror (host seeding and rollback).
    pub fn set_show_layer_usage(&mut self, enabled: bool) {
        self.show_layer_usage = enabled;
    }

    /// Parse `SHOWLAYERUSAGE`: one strict `0` or `1` integer.
    pub fn parse_show_layer_usage(text: &str) -> Option<bool> {
        parse_flag(text)
    }

    /// `VISRETAINMODE` (`0` default): the bitcode of xref layer properties
    /// reloaded from the referenced drawing when `VISRETAIN` is `1`.
    pub fn vis_retain_mode(&self) -> u16 {
        self.vis_retain_mode
    }

    /// Set the `VISRETAINMODE` session mirror; a value above `2047` is refused,
    /// never clamped.
    pub fn set_vis_retain_mode(&mut self, mode: u16) -> CadResult<()> {
        if mode > cad_db::VISRETAINMODE_MAX {
            return Err(CadError::InvalidInput(format!(
                "layer.visretainmode_invalid: VISRETAINMODE needs one integer in 0..=2047, got \
                 {mode}"
            )));
        }
        self.vis_retain_mode = mode;
        Ok(())
    }

    /// Parse `VISRETAINMODE`: one strict integer in `0..=2047` (the 11 defined
    /// bits). Every other shape is refused by returning `None`.
    pub fn parse_vis_retain_mode(text: &str) -> Option<u16> {
        cad_db::parse_visretainmode(text)
    }
}

/// One strict `0`/`1` integer; every other shape is refused, never clamped.
fn parse_flag(text: &str) -> Option<bool> {
    let trimmed = text.trim();
    if trimmed.is_empty() || !trimmed.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    trimmed
        .parse::<u32>()
        .ok()
        .filter(|value| *value <= 1)
        .map(|value| value == 1)
}
