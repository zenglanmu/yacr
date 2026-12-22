//! The additive `cad_status.uiConfig` projection: user-profile UI preferences
//! the React chrome consumes for palette behavior.
//!
//! The block is additive: an older host omits it entirely. `quadrant` is the
//! stable kebab-case token (`top-right` default), `distancePx` is `0..=400`
//! (default `50`), `autoCollapse` defaults to `false`, and `minRows` is
//! `1..=30` (default `3`).

use cad_app::viewer_config::QuickPropertiesConfig;
use serde::Serialize;

/// The Quick Properties palette preferences the chrome reads for placement and
/// folding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadQuickPropertiesConfig {
    pub quadrant: String,
    pub distance_px: u32,
    pub auto_collapse: bool,
    pub min_rows: u32,
}

/// The UI preference projection (`cad_status.uiConfig`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadUiConfig {
    pub quick_properties: CadQuickPropertiesConfig,
    /// Local Quick Properties customization (the same host-owned projection
    /// `cad_settings.quickPropertiesCustomization` carries). Consumed by the
    /// `QPMODE=2` automatic-display filter and the compact palette's row subset;
    /// an older host omits it and keeps the previous static-subset behavior.
    pub quick_properties_customization: cad_host::QuickPropertiesCustomizationView,
    /// The persisted `REFPATHTYPE` preference (`full`/`relative`/`none`): the
    /// path type a new external-reference attachment defaults to. Additive:
    /// an older host omits the key and the chrome uses `relative`.
    pub ref_path_type: String,
}

impl CadQuickPropertiesConfig {
    /// Project the effective host preference into the wire shape.
    pub fn from_config(config: QuickPropertiesConfig) -> Self {
        Self {
            quadrant: config.quadrant.as_token().to_string(),
            distance_px: config.distance_px,
            auto_collapse: config.auto_collapse,
            min_rows: config.min_rows,
        }
    }
}
