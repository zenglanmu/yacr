//! The paper-layout tab list and active drawing space on the frozen wire.
//!
//! Both are **derived projections** of the authoritative drawing/session: the
//! tab list comes from `cad_app::render_scene::layout_descriptors` (the same
//! descriptor list the representation layer uses), and the active space is the
//! session's real [`cad_domain::SpaceId`]. Nothing here invents a layout or a
//! "current" tab.

use cad_domain::SpaceId;
use serde::Serialize;

/// One paper-space layout tab of the frontend status.
///
/// `reason` is the descriptor's own stable, code-prefixed technical string
/// (e.g. `"viewport.complex_clip: …"`), never a localized UI guess. It is
/// `None` exactly when the layout is drawable, because the descriptor leaves
/// its reason empty in that case.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadLayoutTab {
    /// The authoritative `LayoutId` value.
    pub id: u128,
    /// The layout's display name from the drawing table.
    pub name: String,
    /// Whether this build can draw every viewport of the layout.
    pub supported: bool,
    /// The descriptor's stable technical reason when unsupported, else `None`.
    pub reason: Option<String>,
    /// The real number of viewports in the layout (0 for a paper sheet with no
    /// windows).
    pub viewport_count: u64,
    /// The drawing title block's editable text fields present in this layout,
    /// in `title`/`sheet`/`scale` order (empty when the sheet has no title block).
    pub title_fields: Vec<CadTitleField>,
    /// The layout's stored page setup (`PLOTSETTINGS`), omitted when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paper: Option<CadLayoutPaperStatus>,
}

/// The stored page setup of one paper layout (`cad_status.layouts[].paper`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadLayoutPaperStatus {
    /// Stored paper-size name.
    pub name: String,
    /// Physical paper width in paper units.
    pub width: f64,
    /// Physical paper height in paper units.
    pub height: f64,
    /// Custom scale numerator.
    pub scale_numerator: f64,
    /// Custom scale denominator.
    pub scale_denominator: f64,
    /// Rotation in degrees (`0`, `90`, `180`, `270`).
    pub rotation: u16,
    /// `imported`, `authored` or `default`.
    pub provenance: String,
    /// Stored printer/plotter device name, omitted when the drawing names none.
    ///
    /// Read-only provenance: this build applies no device or PC3 configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plot_device: Option<String>,
    /// Stored plot style sheet name (CTB/STB), omitted when the drawing names
    /// none. Read-only provenance: no pen assignments are applied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plot_style: Option<String>,
    /// Stored plot area kind (`display`, `extents`, `limits`, `view`, `window`
    /// or `layout`), omitted when an older host reports none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plot_type: Option<String>,
    /// Stored unprintable margins in the paper's own units, omitted when an
    /// older host reports none. The zero default is the real fallback-page row.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub margins: Option<CadPlotMargins>,
}

/// The stored unprintable margins of one paper layout (`paper.margins`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadPlotMargins {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

/// One title-block text field on the status wire.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadTitleField {
    /// `title` | `sheet` | `scale`.
    pub field: String,
    /// The current stored text.
    pub value: String,
}

/// The active paper layout's current layout viewport state
/// (`cad_status.viewport`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadStatusViewport {
    /// Whether the current layout viewport's model content is switched off
    /// (`MVIEW OFF`). The frame stays visible; `hide_plot` is a separate flag.
    pub off: bool,
}

impl CadLayoutTab {
    /// Project one authored layout descriptor; the caller has already filtered
    /// the synthetic model-space descriptor.
    pub(crate) fn new(
        id: u128,
        name: String,
        supported: bool,
        reason: String,
        viewport_count: usize,
    ) -> Self {
        Self {
            id,
            name,
            supported,
            // An empty descriptor reason means "drawable": never fabricate a
            // technical code for a supported layout.
            reason: (!reason.is_empty()).then_some(reason),
            viewport_count: viewport_count as u64,
            title_fields: Vec::new(),
            paper: None,
        }
    }

    /// Attach the real title-block values read from the layout.
    pub(super) fn with_title_fields(mut self, fields: Vec<CadTitleField>) -> Self {
        self.title_fields = fields;
        self
    }

    /// Attach the layout's real page setup record.
    pub(super) fn with_paper(mut self, paper: CadLayoutPaperStatus) -> Self {
        self.paper = Some(paper);
        self
    }
}

/// The session's active drawing space on the frozen wire.
///
/// Wire shape: `{kind:"model"}` or `{kind:"paper", id:<u128>}`. Model space is
/// its own tab, so a real paper layout is the only other selectable space.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CadActiveSpace {
    /// Model space.
    Model,
    /// One paper-space layout, named by its authoritative `LayoutId`.
    Paper { id: u128 },
}

impl CadActiveSpace {
    /// Project a session `SpaceId`.
    ///
    /// `SpaceId::Block` is block-definition space, which `cad-app` never lets a
    /// session select (`validate_space_id` refuses it), so it cannot be the
    /// active observation space. It is mapped to Model defensively rather than
    /// emitting a variant the frozen wire does not define.
    pub(super) fn from_space_id(space: &SpaceId) -> Self {
        match space {
            SpaceId::Model | SpaceId::Block(_) => Self::Model,
            SpaceId::Paper(id) => Self::Paper { id: id.0 },
        }
    }
}
