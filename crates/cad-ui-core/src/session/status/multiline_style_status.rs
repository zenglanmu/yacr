//! The session-only multiline style projection of `cad_status`
//! (`multilineStyles[]`).
//!
//! Mirrors `cad_app::MultilineStyleStore`: one row per stored `MLSTYLE` entry
//! with its spacing and whether it is the current style `MLINE` reads. The store
//! is session state and is never persisted to the drawing.

use serde::Serialize;

/// One stored session-only multiline style (`cad_status.multilineStyles[]`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadMultilineStyleStatus {
    /// The stored style name (trimmed, case preserved).
    pub name: String,
    /// The style's spacing in drawing units.
    pub spacing: f64,
    /// Whether this row is the session's current multiline style.
    pub current: bool,
}

impl CadMultilineStyleStatus {
    /// Project one stored style against the session's current style name.
    pub(crate) fn from_style(style: &cad_app::MultilineStyle, current_name: &str) -> Option<Self> {
        let name = style.name.trim();
        if name.is_empty() || !style.spacing.is_finite() {
            return None;
        }
        Some(Self {
            name: style.name.clone(),
            spacing: style.spacing,
            current: style.name == current_name,
        })
    }
}
