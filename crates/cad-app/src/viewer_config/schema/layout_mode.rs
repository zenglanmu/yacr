#![allow(unused_imports, unused_macros)]
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LayoutMode {
    #[default]
    Auto,
    Desktop,
    Compact,
    Mobile,
}
/// Dock/side placement of a panel or toolbar. `auto` lets the layout decide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Placement {
    #[default]
    Auto,
    Left,
    Right,
    Top,
    Bottom,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Breakpoints {
    pub compact_below: f64,
    pub mobile_below: f64,
}
impl Default for Breakpoints {
    fn default() -> Self {
        Self {
            compact_below: 1200.0,
            mobile_below: 720.0,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct LayoutConfig {
    pub mode: LayoutMode,
    pub breakpoints: Breakpoints,
}
/// One ribbon group: a stable id, an i18n catalog key label and command ids.
///
/// `label` is a catalog key (for example `"ribbon.review"`) resolved by the UI
/// through `MessageSource`; configuration must not carry literal user-facing
/// text (AGENTS i18n rule). `id` is a stable, non-user-visible identifier.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct RibbonGroup {
    pub id: String,
    pub label: String,
    pub commands: Vec<String>,
    /// How this group's commands render. Defaults to `iconAndLabel`, which is
    /// exactly the pre-existing behavior.
    pub display: RibbonCommandDisplay,
}
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct RibbonTab {
    pub id: String,
    pub label: String,
    pub groups: Vec<RibbonGroup>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct RibbonComponent {
    pub visible: bool,
    /// Empty means "use the shipped catalog ribbon". A non-empty list replaces
    /// the tab model wholesale (arrays replace, never merge).
    pub tabs: Vec<RibbonTab>,
}
impl Default for RibbonComponent {
    fn default() -> Self {
        Self {
            visible: true,
            tabs: Vec::new(),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct PanelComponent {
    pub visible: bool,
    pub placement: Placement,
    /// Whether the panel starts expanded. Docked panels default to open so the
    /// shipped desktop arrangement is unchanged; the protocol example sets it
    /// explicitly to `false`.
    pub initially_open: bool,
}
impl Default for PanelComponent {
    fn default() -> Self {
        Self {
            visible: true,
            placement: Placement::Auto,
            initially_open: true,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct NavigationToolbarComponent {
    pub visible: bool,
    pub placement: Placement,
    pub commands: Vec<String>,
}
impl Default for NavigationToolbarComponent {
    fn default() -> Self {
        Self {
            visible: true,
            placement: Placement::Right,
            commands: Vec::new(),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ToggleComponent {
    pub visible: bool,
}
impl Default for ToggleComponent {
    fn default() -> Self {
        Self { visible: true }
    }
}
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Components {
    pub ribbon: RibbonComponent,
    pub layer_panel: PanelComponent,
    pub properties_panel: PanelComponent,
    pub navigation_toolbar: NavigationToolbarComponent,
    pub command_bar: ToggleComponent,
    pub layout_tabs: ToggleComponent,
    pub status_bar: ToggleComponent,
}
/// Per-command override. Only `visible: false` is meaningful today; an omitted
/// override leaves the command's feature/preset visibility untouched.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct CommandOverride {
    pub visible: bool,
}
impl Default for CommandOverride {
    fn default() -> Self {
        Self { visible: true }
    }
}
/// Paths a host allows a user preference to touch. A path is a dotted JSON path
/// such as `ui.components.layerPanel.initiallyOpen`; a leaf is allowed when it
/// equals or is a descendant of one of these paths.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct UserCustomization {
    pub allowed_paths: Vec<String>,
}
/// The vector format a host-owned `PLOT` export defaults to.
///
/// The desktop save dialog still lets the user type any supported extension; the
/// web host has no dialog and uses this value directly as the download name's
/// extension. Only the two vector formats the CPU path can produce are
/// representable: a PNG is the **current-viewport capture** (`CAPTURE` /
/// `cad_capture`), a different writer with its own command, so it is not a legal
/// `plotFormat` value. Serde rejects an unknown value with a precise path, never
/// a silent fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlotExportFormat {
    #[default]
    Svg,
    Pdf,
}
impl PlotExportFormat {
    /// The lowercased file extension for this format (`"svg"`/`"pdf"`).
    pub fn as_str(self) -> &'static str {
        match self {
            PlotExportFormat::Svg => "svg",
            PlotExportFormat::Pdf => "pdf",
        }
    }
}
/// Host-owned export defaults (no executable content).
///
/// `acisVersion` selects the ACIS payload version a Save-As writes and
/// `dxfVersion` the DXF container. Both reuse the exporter's own public enums
/// (and therefore its wire labels), so the persisted token, the settings token
/// and the written header cannot drift.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ExportConfig {
    pub plot_format: PlotExportFormat,
    /// Whether a PDF plot writes optional-content layers
    /// (`ui.export.pdfIncludeLayers`, default `false`).
    ///
    /// When `true`, the host's plot path collects each path's effective layer
    /// name and the PDF writer emits one Optional Content Group per layer with
    /// `/OC /L<n> BDC ... EMC` around its paths. `false` keeps the historical
    /// layer-free PDF. SVG ignores the option (it is a PDF-only feature).
    pub pdf_include_layers: bool,
    /// ACIS payload version (`"7.0"` / `"21.0"`), default `"7.0"`.
    pub acis_version: cad_connector_acadrust::export::AcisVersion,
    /// DXF container version (`"2010"` / `"2013"` / `"2018"`), default
    /// `"2010"`. A DWG is always AC1032 (R2018); see
    /// [`cad_connector_acadrust::export::DxfTarget`].
    pub dxf_version: cad_connector_acadrust::export::DxfTarget,
}
/// One drawing/display unit token (ADR-0037 D9).
///
/// The persisted/wire spelling is the stable lowercase token — `drawing`, `mm`,
/// `cm`, `m`, `in`, `ft` — so `renameAll` is genuinely needed: the Rust variant
/// names are `Mm`/`Cm`/`In`/`Ft`, and `camelCase` renders them as the
/// single-word lowercase tokens above (`Drawing` → `drawing`, `M` → `m`).
/// [`Unit::DrawingUnits`] is the schema's "unknown units: values are drawing
/// units, never assumed millimetres" (`UnitContext::drawing_units`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UnitToken {
    #[default]
    Drawing,
    Mm,
    Cm,
    M,
    In,
    Ft,
}
impl UnitToken {
    /// Every token, in the schema's declaration order.
    pub const ALL: [Self; 6] = [
        Self::Drawing,
        Self::Mm,
        Self::Cm,
        Self::M,
        Self::In,
        Self::Ft,
    ];

    /// The stable lowercase token (also the `cad_set_setting` value).
    pub fn as_token(self) -> &'static str {
        match self {
            Self::Drawing => "drawing",
            Self::Mm => "mm",
            Self::Cm => "cm",
            Self::M => "m",
            Self::In => "in",
            Self::Ft => "ft",
        }
    }

    /// Parse an exact token; anything else is `None`, never a default.
    pub fn parse(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|unit| unit.as_token() == token)
    }

    /// The domain unit this token names.
    pub fn to_unit(self) -> cad_domain::Unit {
        match self {
            Self::Drawing => cad_domain::Unit::DrawingUnits,
            Self::Mm => cad_domain::Unit::Millimeter,
            Self::Cm => cad_domain::Unit::Centimeter,
            Self::M => cad_domain::Unit::Meter,
            Self::In => cad_domain::Unit::Inch,
            Self::Ft => cad_domain::Unit::Foot,
        }
    }

    /// The domain unit back as a token.
    pub fn from_unit(unit: &cad_domain::Unit) -> Self {
        match unit {
            cad_domain::Unit::DrawingUnits => Self::Drawing,
            cad_domain::Unit::Millimeter => Self::Mm,
            cad_domain::Unit::Centimeter => Self::Cm,
            cad_domain::Unit::Meter => Self::M,
            cad_domain::Unit::Inch => Self::In,
            cad_domain::Unit::Foot => Self::Ft,
        }
    }

    /// Exact metres per one of this unit.
    ///
    /// The factors are exact by construction (`in` is defined as `0.0254 m` and
    /// `ft` as `12 in`), so a displayed length is a division by an exactly
    /// representable ratio rather than a fitted approximation.
    /// [`Self::Drawing`] has no factor: an untyped drawing unit is not a metre
    /// count.
    pub fn metres_per_unit(self) -> Option<f64> {
        match self {
            Self::Drawing => None,
            Self::Mm => Some(0.001),
            Self::Cm => Some(0.01),
            Self::M => Some(1.0),
            Self::In => Some(0.0254),
            Self::Ft => Some(0.3048),
        }
    }
}
/// Drawing-unit and display-unit preference (ADR-0037 D9).
///
/// Defaults reproduce [`cad_domain::UnitContext::default`] exactly: both units
/// are the untyped `drawing` token and the precision is `3`. A typed display
/// unit over an untyped source is refused by [`ViewerConfig::validate`] (see
/// [`Self::unit_context`]) because it would claim a scale the coordinates do not
/// have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct UnitsConfig {
    pub drawing_unit: UnitToken,
    pub display_unit: UnitToken,
    pub decimal_places: u8,
}
impl Default for UnitsConfig {
    fn default() -> Self {
        let context = cad_domain::UnitContext::default();
        Self {
            drawing_unit: UnitToken::from_unit(&context.source),
            display_unit: UnitToken::from_unit(&context.display),
            decimal_places: context.decimal_places,
        }
    }
}
impl UnitsConfig {
    /// The largest accepted precision, in decimal places.
    ///
    /// Eight is the point where a `mm` length still distinguishes one nanometre
    /// while staying inside the shortest-round-trip formatting the app uses;
    /// a larger value is refused by name, never clamped.
    pub const MAX_DECIMAL_PLACES: u8 = 8;

    /// Build the document's [`cad_domain::UnitContext`] from these tokens.
    ///
    /// `display_per_source` is `Some(metres_per_source / metres_per_display)`
    /// when **both** tokens are typed (so `cm → m` is `0.01`, `in → mm` is
    /// `25.4`, and `m → m` is exactly `1.0`), and `None` when both are the
    /// untyped `drawing` token. A typed source shown as the untyped display unit
    /// keeps the stored numbers (`Some(1.0)`: no unit is claimed for them), while
    /// a **typed display over an untyped source** is an explicit refusal — it
    /// would present untyped coordinates as a measured length.
    pub fn unit_context(&self) -> Result<cad_domain::UnitContext, ConfigError> {
        let source = self.drawing_unit.metres_per_unit();
        let display = self.display_unit.metres_per_unit();
        let display_per_source = match (source, display) {
            (Some(source), Some(display)) => {
                let ratio = source / display;
                if !ratio.is_finite() || ratio <= 0.0 {
                    return Err(ConfigError::new(
                        "ui.units.displayUnit",
                        "the display unit has no finite positive ratio to the drawing unit",
                    ));
                }
                Some(ratio)
            }
            (None, None) => None,
            (None, Some(_)) => {
                return Err(ConfigError::new(
                    "ui.units.displayUnit",
                    "a display unit requires a drawing unit; untyped drawing units cannot be displayed as a named unit",
                ))
            }
            // A typed source displayed as "drawing units" shows the stored
            // numbers unchanged (no unit is claimed for them), so the ratio is
            // exactly one rather than an invented conversion.
            (Some(_), None) => Some(1.0),
        };
        Ok(cad_domain::UnitContext {
            source: self.drawing_unit.to_unit(),
            display: self.display_unit.to_unit(),
            display_per_source,
            decimal_places: self.decimal_places,
        })
    }
}
/// The default recovery interval, in seconds (ADR-0037 D12's "at most once per
/// minute"). The host's `RECOVERY_INTERVAL` constant is this same value.
pub const DEFAULT_RECOVERY_INTERVAL_SECONDS: u32 = 60;
/// Recovery-snapshot write interval (ADR-0037 D12).
///
/// `intervalSeconds` is how often a dirty document may rewrite its snapshot;
/// `0` disables the writes entirely. The default `60` is the ADR's "at most once
/// per minute" and the same value as
/// [`crate::viewer_config::DEFAULT_RECOVERY_INTERVAL_SECONDS`]. Out-of-range
/// values are refused by [`ViewerConfig::validate`], never clamped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct RecoveryConfig {
    pub interval_seconds: u32,
}
impl Default for RecoveryConfig {
    fn default() -> Self {
        Self {
            interval_seconds: DEFAULT_RECOVERY_INTERVAL_SECONDS,
        }
    }
}
impl RecoveryConfig {
    /// The largest accepted interval: one hour.
    ///
    /// Above it the "bounded window" the snapshot exists for (ADR-0037 D12) is
    /// longer than a normal editing session, so a longer value is refused by
    /// name rather than silently accepted.
    pub const MAX_INTERVAL_SECONDS: u32 = 3600;
}
/// Filesystem locations a user preference may choose (`ui.paths.*`).
///
/// `fontsDir` is an **absolute** directory path, or absent/`null` (and `""` for a
/// cleared preference) when the active directory comes from discovery instead.
/// Existence is deliberately not a schema rule: a persisted directory can be
/// removed between runs, and that must not fail the whole configuration load —
/// the host diagnoses it and falls back to its own discovery order instead.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct UiPaths {
    /// CAD font directory override, or `None`/`""` when the user cleared it.
    pub fonts_dir: Option<String>,
}
