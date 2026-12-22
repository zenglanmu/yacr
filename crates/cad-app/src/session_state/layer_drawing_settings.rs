//! The four Layer Settings saved in the drawing: `LAYEREVAL`, `LAYERNOTIFY`,
//! `VISRETAIN` and `XREFOVERRIDE` (minor 76 `variables.file_settings` keys).
//!
//! The values live on [`SessionState`] while a document is open (the live
//! owner) and are written/read through the `.ymodel` header exactly like the
//! other file-level drawing settings. `SETVAR`/`SYSVDLG` write the session
//! through the strict setters below; the host's existing file-settings sync
//! marks the document header dirty and the archive carries the values.
//!
//! **Behavior boundary:** `VISRETAIN` is consumed by the xref attach/reload
//! merge (`1` keeps host overrides on xref-dependent layers, `0` replaces
//! their attributes from the referenced drawing). `XREFOVERRIDE` is consumed
//! by the open-time splice and runtime attach/reload: `1` treats the
//! colour, linetype, lineweight and transparency of entities merged from a
//! referenced drawing as ByLayer. `LAYEREVAL`/`LAYERNOTIFY` run no new-layer
//! evaluation or notification.

use cad_domain::{CadError, CadResult};

use super::SessionState;

/// The documented default `LAYEREVAL` value (`0`: do not evaluate new layers).
pub const DEFAULT_LAYEREVAL: u8 = 0;
/// The documented default `LAYERNOTIFY` value (`0`: no event bits set).
pub const DEFAULT_LAYERNOTIFY: u8 = 0;
/// The documented default `VISRETAIN` value (`true`: retain xref layer
/// overrides).
pub const DEFAULT_VISRETAIN: bool = true;
/// The documented default `XREFOVERRIDE` value (`false`: do not treat xref
/// object properties as ByLayer).
pub const DEFAULT_XREFOVERRIDE: bool = false;

/// The Layer Settings saved in one drawing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerDrawingSettings {
    /// `LAYEREVAL`: `0` off, `1` evaluate new xref layers only, `2` evaluate
    /// all new layers.
    pub layereval: u8,
    /// `LAYERNOTIFY`: the 6-bit event mask in `0..=63`.
    pub layernotify: u8,
    /// `VISRETAIN`: whether xref layer property overrides are retained.
    pub visretain: bool,
    /// `XREFOVERRIDE`: whether imported xref object properties are treated as
    /// ByLayer when merging referenced content.
    pub xrefoverride: bool,
}

impl Default for LayerDrawingSettings {
    fn default() -> Self {
        LayerDrawingSettings {
            layereval: DEFAULT_LAYEREVAL,
            layernotify: DEFAULT_LAYERNOTIFY,
            visretain: DEFAULT_VISRETAIN,
            xrefoverride: DEFAULT_XREFOVERRIDE,
        }
    }
}

impl LayerDrawingSettings {
    /// Parse `LAYEREVAL`: one ASCII-digit integer in `0..=2`.
    ///
    /// Every other shape (`3`, `-1`, `1.0`, `ON`, empty, embedded spaces) is
    /// refused by returning `None`; nothing is clamped.
    pub fn parse_layereval(text: &str) -> Option<u8> {
        parse_bounded(text, 2)
    }

    /// Parse `LAYERNOTIFY`: one ASCII-digit integer in `0..=63`.
    pub fn parse_layernotify(text: &str) -> Option<u8> {
        parse_bounded(text, 63)
    }

    /// Parse `VISRETAIN`: one strict `0` or `1` integer.
    pub fn parse_visretain(text: &str) -> Option<bool> {
        parse_bounded(text, 1).map(|value| value == 1)
    }

    /// Parse `XREFOVERRIDE`: one strict `0` or `1` integer.
    pub fn parse_xrefoverride(text: &str) -> Option<bool> {
        parse_bounded(text, 1).map(|value| value == 1)
    }
}

/// One ASCII-digit integer in `0..=max`; any other shape is refused.
fn parse_bounded(text: &str, max: u32) -> Option<u8> {
    let trimmed = text.trim();
    if trimmed.is_empty() || !trimmed.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    trimmed
        .parse::<u32>()
        .ok()
        .filter(|value| *value <= max)
        .map(|value| value as u8)
}

impl SessionState {
    /// The Layer Settings mirror of the open drawing.
    pub fn layer_drawing_settings(&self) -> &LayerDrawingSettings {
        &self.layer_drawing
    }

    /// `LAYEREVAL` (`0`, `1` or `2`).
    pub fn layereval(&self) -> u8 {
        self.layer_drawing.layereval
    }

    /// `LAYERNOTIFY` (6-bit event mask in `0..=63`).
    pub fn layernotify(&self) -> u8 {
        self.layer_drawing.layernotify
    }

    /// `VISRETAIN`.
    pub fn visretain(&self) -> bool {
        self.layer_drawing.visretain
    }

    /// `XREFOVERRIDE`.
    pub fn xrefoverride(&self) -> bool {
        self.layer_drawing.xrefoverride
    }

    /// Set `LAYEREVAL`; a value above `2` is refused, never clamped.
    pub fn set_layereval(&mut self, value: u8) -> CadResult<()> {
        if value > 2 {
            return Err(CadError::InvalidInput(format!(
                "layer.layereval_invalid: LAYEREVAL must be 0, 1 or 2, got {value}"
            )));
        }
        self.layer_drawing.layereval = value;
        Ok(())
    }

    /// Set `LAYERNOTIFY`; a value above `63` is refused, never clamped.
    pub fn set_layernotify(&mut self, value: u8) -> CadResult<()> {
        if value > 63 {
            return Err(CadError::InvalidInput(format!(
                "layer.layernotify_invalid: LAYERNOTIFY needs a 6-bit event mask in 0..=63, got \
                 {value}"
            )));
        }
        self.layer_drawing.layernotify = value;
        Ok(())
    }

    /// Set `VISRETAIN`.
    pub fn set_visretain(&mut self, retain: bool) {
        self.layer_drawing.visretain = retain;
    }

    /// Set `XREFOVERRIDE`.
    pub fn set_xrefoverride(&mut self, enabled: bool) {
        self.layer_drawing.xrefoverride = enabled;
    }

    /// Parse `LAYEREVAL` through [`LayerDrawingSettings::parse_layereval`].
    pub fn parse_layereval(text: &str) -> Option<u8> {
        LayerDrawingSettings::parse_layereval(text)
    }

    /// Parse `LAYERNOTIFY` through [`LayerDrawingSettings::parse_layernotify`].
    pub fn parse_layernotify(text: &str) -> Option<u8> {
        LayerDrawingSettings::parse_layernotify(text)
    }

    /// Parse `VISRETAIN` through [`LayerDrawingSettings::parse_visretain`].
    pub fn parse_visretain(text: &str) -> Option<bool> {
        LayerDrawingSettings::parse_visretain(text)
    }

    /// Parse `XREFOVERRIDE` through [`LayerDrawingSettings::parse_xrefoverride`].
    pub fn parse_xrefoverride(text: &str) -> Option<bool> {
        LayerDrawingSettings::parse_xrefoverride(text)
    }
}
