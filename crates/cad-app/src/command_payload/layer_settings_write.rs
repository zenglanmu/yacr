//! The typed stored-only Layer Settings drawing write (`SETVAR`).

/// One validated write of a stored-only Layer Settings drawing value.
///
/// `cad-app` re-validates every value through the session setters and writes
/// the drawing's `variables.file_settings` mirror; the host's existing
/// file-settings sync marks the document header dirty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayerSettingsWrite {
    /// `LAYEREVAL`: `0` off, `1` evaluate new xref layers only, `2` evaluate
    /// all new layers. Stored only; no evaluation runs.
    LayerEval(u8),
    /// `LAYERNOTIFY`: the 6-bit event mask in `0..=63`. Stored only; no
    /// notification is produced.
    LayerNotify(u8),
    /// `VISRETAIN`: whether xref layer property overrides are retained.
    Visretain(bool),
    /// `XREFOVERRIDE`: whether xref object properties are treated as ByLayer.
    XrefOverride(bool),
}
