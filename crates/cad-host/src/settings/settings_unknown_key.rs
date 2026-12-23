#![allow(unused_imports, unused_macros)]
use super::*;

/// A key outside the closed writable set. Stable, locale-neutral error code.
pub const SETTINGS_UNKNOWN_KEY: &str = "settings.unknown_key";
/// A value whose JSON/typed shape does not match the key (for example a string
/// for a boolean setting). Stable, locale-neutral error code.
pub const SETTINGS_INVALID_VALUE: &str = "settings.invalid_value";
/// A plot format other than the two the CPU vector path can produce.
pub const SETTINGS_INVALID_PLOT_FORMAT: &str = "settings.invalid_plot_format";
/// The host accepted the key/value but could not make it durable (no preference
/// path, a read-only file, a failing write). Stable, locale-neutral prefix; the
/// host appends the underlying reason after `: ` for diagnostics.
///
/// A write with this refusal is **rolled back** in memory too, so neither the
/// snapshot nor the Options dialog reports a value that would disappear on the
/// next start.
pub const SETTINGS_NOT_PERSISTED: &str = "settings.not_persisted";
/// The documented 3D orbit sensitivity: `100` means the host's base rate
/// (`0.0035` rad per logical pixel). A percentage, never a raw radians value.
pub const DEFAULT_ORBIT_SENSITIVITY_PERCENT: f64 = 100.0;
/// The closed set of settings the Options dialog may write.
///
/// Everything else AutoCAD's Options dialog exposes has no behavioural backing
/// in this repository and is deliberately not representable: an unknown key is
/// refused with [`SETTINGS_UNKNOWN_KEY`], never silently ignored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CadSettingKey {
    Grid,
    Axes,
    SelectionHighlight,
    SnapHints,
    PlotFormat,
    /// PDF optional-content layers (`ui.export.pdfIncludeLayers`): `true`
    /// makes the next PDF plot carry one OCG per drawing layer (with
    /// `/OC /L<n> BDC ... EMC`), `false` (the default) keeps the historical
    /// layer-free PDF. SVG ignores it; no drawing data is written.
    PdfIncludeLayers,
    /// ACIS payload version for a Save-As (`ui.export.acisVersion`): the token
    /// `"7.0"` (SAT/SAB header 700, default) or `"21.0"` (ASM 21800).
    AcisVersion,
    /// DXF container version for a Save-As (`ui.export.dxfVersion`): `"2010"`
    /// (AC1024, default), `"2013"` (AC1027) or `"2018"` (AC1032). A DWG is
    /// always AC1032 because the DWG writer's version comes from the document.
    DxfVersion,
    SnapEnabled,
    HoverPreview,
    /// `SNAP` grid-snap session switch (`interaction.gridSnapEnabled`).
    GridSnapEnabled,
    /// `ORTHO` drafting-constraint session switch (`interaction.orthoEnabled`).
    OrthoEnabled,
    /// `SNAPUNIT` session spacing in drawing units (`interaction.snapSpacing`).
    SnapSpacing,
    /// 2D input scheme: a primary-button drag pans instead of box-selecting
    /// (`interaction.leftDragPans`).
    LeftDragPans,
    /// 3D orbit sensitivity as a percentage of the base rate
    /// (`interaction.orbitSensitivityPercent`, default `100`).
    OrbitSensitivityPercent,
    /// 3D orbit pole policy (`interaction.orbitPoleMode`): the tokens `clamp`
    /// (default), `free` or `roll`. Read per gesture, so a write is live on the
    /// next drag.
    OrbitPoleMode,
    /// Two-finger pan commit threshold in CSS pixels
    /// (`interaction.pinchPanDeadzonePx`, default `8`, valid `2..=48`).
    PinchPanDeadzonePx,
    /// Two-finger zoom commit threshold in CSS pixels
    /// (`interaction.pinchZoomDeadzonePx`, default `8`, valid `2..=48`).
    PinchZoomDeadzonePx,
    /// Whether a committed two-finger gesture may switch pan/zoom mid-gesture
    /// (`interaction.pinchSwitchChannel`, default `false`).
    PinchSwitchChannel,
    /// AutoCAD `DYNMODE` (`interaction.dynMode`): `0` off, `1` pointer input,
    /// `2` dimensional input, `3` both. Default `3`.
    DynMode,
    /// AutoCAD `DYNPROMPT` (`interaction.dynamicPrompt`): whether the near-cursor
    /// prompt is shown while dynamic input is on. Default `true`; independent of
    /// [`Self::DynMode`]'s pointer and dimensional halves.
    DynamicPrompt,
    /// AutoCAD `DYNPIVIS` (`interaction.dynPiVis`, default `1`): `0` only while
    /// typing at a point prompt, `1` automatically at a point prompt, `2`
    /// always. Closed range `0..=2`.
    DynPiVis,
    /// AutoCAD `DYNPICOORDS` (`interaction.dynPiCoords`, default `0`): `0`
    /// relative, `1` absolute for the second/next pointer point. Range `0..=1`.
    DynPiCoords,
    /// AutoCAD `DYNPIFORMAT` (`interaction.dynPiFormat`, default `0`): `0`
    /// polar, `1` Cartesian for the second/next pointer point. Range `0..=1`.
    DynPiFormat,
    /// AutoCAD `DYNDIGRIP` (`interaction.dynDigrip`, default `31`): bitcode of
    /// the dynamic dimensions shown while stretching grips. Range `0..=31`.
    DynDigrip,
    /// AutoCAD `DYNDIVIS` (`interaction.dynDiVis`, default `1`): how many
    /// dynamic dimensions are shown while stretching grips. Range `0..=2`.
    DynDiVis,
    /// AutoCAD `DYNTOOLTIPS` (`interaction.dynTooltips`, default `1`): `0`
    /// only dynamic-input value fields, `1` all drafting tooltips. Range `0..=1`.
    DynTooltips,
    /// AutoCAD `DYNINFOTIPS` (`interaction.dynInfoTips`, default `1`): `0`
    /// hides the Shift/Ctrl grip tips, `1` displays them. Range `0..=1`.
    DynInfoTips,
    BackgroundModel,
    BackgroundPaper,
    CrosshairSize,
    PickboxSize,
    ApertureSize,
    /// Grip display limit (`view.grip.objLimit`): the AutoCAD `GRIPOBJLIMIT`
    /// system variable. `0` = no limit (grips are always displayed), `100` is
    /// the initial value and `32_767` the upper bound. Read per marker build, so
    /// a write is live on the next selection; the locked-layer rule is separate
    /// and has no setting.
    GripObjLimit,
    /// Grip square size (`view.grip.size`): the AutoCAD `GRIPSIZE` option, in
    /// **logical pixels** (`1..=255`, initial `5`). It sizes both the drawn
    /// handle marker and the press hit region, which read one derivation
    /// (`cad_app::grips::grip_half_extent_world`), so a write is live on the next
    /// marker build and the next press.
    GripSize,
    /// GPU memory budget: an integer percentage of the graphics card's memory
    /// (`view.gpuBudget.percent`).
    GpuBudgetPercent,
    /// Accelerated GPU storage opt-out (`view.gpuStorage.disabled`): `true`
    /// (the default) keeps the universal per-run renderer and allocates no
    /// vertex-stage storage copy of the scene; `false` lets a capable device
    /// build the pulled accelerated organisation. The tier is chosen once per
    /// device, so a change takes effect at the next device attach.
    GpuStorageDisabled,
    /// Renderer graphics backend (`auto`/`vulkan`/`dx12`).
    WgpuBackend,
    /// UI theme (`dark`/`light`): a root preference leaf that also selects the
    /// model/paper canvas backgrounds.
    Theme,
    /// Navigation-bar visibility (root `navbarVisible` leaf).
    NavbarVisible,
    /// ViewCube display bitmask `0..=3` (root `navvcubeDisplay` leaf):
    /// bit 1 = the 3D view class, bit 2 = the 2D view class.
    NavvcubeDisplay,
    /// ViewCube visibility in 2D views (root `viewCubeIn2d` leaf).
    ViewCubeIn2d,
    /// ViewCube visibility in 3D views (root `viewCubeIn3d` leaf).
    ViewCubeIn3d,
    /// Drawing unit of the document's coordinates (`ui.units.drawingUnit`):
    /// the token `drawing` (default), `mm`, `cm`, `m`, `in` or `ft`.
    DrawingUnit,
    /// Unit lengths are displayed in (`ui.units.displayUnit`): the same tokens.
    /// The schema refuses a typed display unit over the untyped `drawing`
    /// source.
    DisplayUnit,
    /// Decimal places the display uses (`ui.units.decimalPlaces`): `0..=8`.
    UnitPrecision,
    /// Recovery-snapshot write interval in seconds
    /// (`ui.recovery.intervalSeconds`): `0` disables the snapshot writes,
    /// `3600` is the accepted ceiling.
    RecoveryInterval,
    /// CAD font directory (`ui.paths.fontsDir`): an **absolute** path to an
    /// existing directory, or `""` to clear the override and fall back to the
    /// host's discovery order. A relative or missing directory is refused with
    /// [`SETTINGS_INVALID_VALUE`]; nothing is normalized.
    FontsDir,
    /// Reverse-engineered-format notice (root `formatNoticeEnabled` leaf): `true`
    /// (the default) shows the "imported from a reverse-engineered format" hint
    /// after such a document is opened; `false` silences it. The React shell
    /// reads the leaf from [`HostSettings`]/`CadSettings` and owns the rendering.
    FormatNoticeEnabled,
    /// Canvas anti-aliasing (`view.msaa.mode`): the tokens `off`, `2x`, `4x`
    /// (default `4x`). Applies live through the next `ViewSnapshot`, whose
    /// `msaa_samples` the host resolves from this choice (`1`/`2`/`4`); the
    /// renderer clamps the request to the device and reports the effective count.
    MsaaMode,
    /// Stored edge segments one import may emit (`import.maxMeshEdges`):
    /// `100000..=100000000` (default `16000000`). Read by the **next** open; an
    /// open already in flight captured the previous value.
    ImportMaxMeshEdges,
    /// Quick Properties cursor quadrant (`ui.quickProperties.quadrant`): one of
    /// `top-right` (default), `top-left`, `bottom-right`, `bottom-left`.
    QpQuadrant,
    /// Quick Properties cursor distance in CSS pixels
    /// (`ui.quickProperties.distancePx`): `0..=400`, default `50`.
    QpDistancePx,
    /// Collapse the Quick Properties palette automatically
    /// (`ui.quickProperties.autoCollapse`): default `false`.
    QpAutoCollapse,
    /// Minimum visible rows while collapsed (`ui.quickProperties.minRows`):
    /// `1..=30`, default `3`.
    QpMinRows,
    /// `ZOOMWHEEL` mouse-wheel zoom direction (root `zoomWheel` leaf, default
    /// `false` = `0`: wheel forward zooms in, backward zooms out; `true` = `1`
    /// reverses the direction). Read per wheel notch, so a write is live on the
    /// next scroll and the drawing is untouched.
    ZoomWheel,
    /// Local Quick Properties customization (root `quickPropertiesCustomization`
    /// object, written as a JSON string): enables object types and selects each
    /// type's property keys plus the shared General key list. Consumed by the
    /// `QPMODE=2` filter and the Quick Properties palette; never a CUIx file.
    QuickPropertiesCustomization,
    /// Tool Palettes View Options (root `toolPalettesView` leaf): the JSON-text
    /// object `{style, size, applyTo}` with three closed token sets. Strictly
    /// parsed and persisted; not drawing data and not a palette/group/tool
    /// model.
    ToolPalettesView,
    /// Support File Search Path list (root `supportFileSearchPaths` array):
    /// user-ordered folders searched for support files. The default is the
    /// **empty** list (no product default paths are invented); every entry is
    /// trimmed and must be non-empty and control-character free. Written as a
    /// whole list, so order changes and removals are one atomic preference
    /// write. Never drawing data.
    SupportFileSearchPaths,
    /// User profiles (root `profiles` object): the current profile name plus the
    /// restricted preference snapshots. Written as one JSON-text action
    /// (`setCurrent`/`add`/`rename`/`delete`/`reset`); Export/Import are not
    /// implemented and are refused. A snapshot covers only the user-preference
    /// whitelist (never the drawing-scoped, machine or path keys).
    Profiles,
    /// `REFPATHTYPE` xref path-type default (root `refPathType` leaf): the
    /// closed token set `full`/`relative`/`none` (default `relative`). Read by
    /// the next external-reference attach that does not name its own path type;
    /// the drawing is never touched by the write.
    RefPathType,
}
impl CadSettingKey {
    /// Every writable key, in a stable order.
    pub const ALL: [Self; 61] = [
        Self::Grid,
        Self::Axes,
        Self::SelectionHighlight,
        Self::SnapHints,
        Self::PlotFormat,
        Self::PdfIncludeLayers,
        Self::AcisVersion,
        Self::DxfVersion,
        Self::SnapEnabled,
        Self::HoverPreview,
        Self::GridSnapEnabled,
        Self::OrthoEnabled,
        Self::SnapSpacing,
        Self::LeftDragPans,
        Self::OrbitSensitivityPercent,
        Self::OrbitPoleMode,
        Self::PinchPanDeadzonePx,
        Self::PinchZoomDeadzonePx,
        Self::PinchSwitchChannel,
        Self::DynMode,
        Self::DynamicPrompt,
        Self::DynPiVis,
        Self::DynPiCoords,
        Self::DynPiFormat,
        Self::DynDigrip,
        Self::DynDiVis,
        Self::DynTooltips,
        Self::DynInfoTips,
        Self::BackgroundModel,
        Self::BackgroundPaper,
        Self::CrosshairSize,
        Self::PickboxSize,
        Self::ApertureSize,
        Self::GripObjLimit,
        Self::GripSize,
        Self::GpuBudgetPercent,
        Self::GpuStorageDisabled,
        Self::WgpuBackend,
        Self::Theme,
        Self::NavbarVisible,
        Self::NavvcubeDisplay,
        Self::ViewCubeIn2d,
        Self::ViewCubeIn3d,
        Self::DrawingUnit,
        Self::DisplayUnit,
        Self::UnitPrecision,
        Self::RecoveryInterval,
        Self::FontsDir,
        Self::FormatNoticeEnabled,
        Self::MsaaMode,
        Self::ImportMaxMeshEdges,
        Self::QpQuadrant,
        Self::QpDistancePx,
        Self::QpAutoCollapse,
        Self::QpMinRows,
        Self::ZoomWheel,
        Self::QuickPropertiesCustomization,
        Self::ToolPalettesView,
        Self::SupportFileSearchPaths,
        Self::Profiles,
        Self::RefPathType,
    ];

    /// The stable camelCase wire key (also the `cad_set_setting` key).
    ///
    /// Every key but [`Self::WgpuBackend`], [`Self::GpuBudgetPercent`],
    /// [`Self::GpuStorageDisabled`], [`Self::MsaaMode`],
    /// [`Self::ImportMaxMeshEdges`] and the [`ROOT_PREFERENCE_KEYS`] leaves
    /// is the final segment of a camelCase `ViewerConfig` path. The backend and
    /// the appearance/navigation/notice and registry-sysvar keys are root-level
    /// host preferences, so their wire key, `cad_set_setting` key and persisted
    /// key are identical; the
    /// GPU budget is persisted under `view.gpuBudget.percent` and the storage
    /// opt-out under `view.gpuStorage.disabled`, whose leaves are
    /// `percent`/`disabled`; the MSAA choice is persisted under `view.msaa.mode`,
    /// whose leaf is `mode`; the import budget is persisted under
    /// `import.maxMeshEdges`, whose leaf is `maxMeshEdges`, while the wire key
    /// names the option.
    pub fn key(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::Axes => "axes",
            Self::SelectionHighlight => "selectionHighlight",
            Self::SnapHints => "snapHints",
            Self::PlotFormat => "plotFormat",
            Self::PdfIncludeLayers => "pdfIncludeLayers",
            Self::AcisVersion => "acisVersion",
            Self::DxfVersion => "dxfVersion",
            Self::SnapEnabled => "snapEnabled",
            Self::HoverPreview => "hoverPreview",
            Self::GridSnapEnabled => "gridSnapEnabled",
            Self::OrthoEnabled => "orthoEnabled",
            Self::SnapSpacing => "snapSpacing",
            Self::LeftDragPans => "leftDragPans",
            Self::OrbitSensitivityPercent => "orbitSensitivityPercent",
            Self::OrbitPoleMode => "orbitPoleMode",
            Self::PinchPanDeadzonePx => "pinchPanDeadzonePx",
            Self::PinchZoomDeadzonePx => "pinchZoomDeadzonePx",
            Self::PinchSwitchChannel => "pinchSwitchChannel",
            Self::DynMode => "dynMode",
            Self::DynamicPrompt => "dynamicPrompt",
            Self::DynPiVis => "dynPiVis",
            Self::DynPiCoords => "dynPiCoords",
            Self::DynPiFormat => "dynPiFormat",
            Self::DynDigrip => "dynDigrip",
            Self::DynDiVis => "dynDiVis",
            Self::DynTooltips => "dynTooltips",
            Self::DynInfoTips => "dynInfoTips",
            Self::BackgroundModel => "backgroundModel",
            Self::BackgroundPaper => "backgroundPaper",
            Self::CrosshairSize => "crosshairSize",
            Self::PickboxSize => "pickboxSize",
            Self::ApertureSize => "apertureSize",
            Self::GripObjLimit => "gripObjLimit",
            Self::GripSize => "gripSize",
            Self::GpuBudgetPercent => "gpuBudgetPercent",
            Self::GpuStorageDisabled => "gpuStorageDisabled",
            Self::WgpuBackend => WGPU_BACKEND_PREFERENCE_KEY,
            Self::Theme => "theme",
            Self::NavbarVisible => "navbarVisible",
            Self::NavvcubeDisplay => "navvcubeDisplay",
            Self::ViewCubeIn2d => "viewCubeIn2d",
            Self::ViewCubeIn3d => "viewCubeIn3d",
            Self::DrawingUnit => "drawingUnit",
            Self::DisplayUnit => "displayUnit",
            Self::UnitPrecision => "unitPrecision",
            Self::RecoveryInterval => "recoveryInterval",
            Self::FontsDir => "fontsDir",
            Self::FormatNoticeEnabled => "formatNoticeEnabled",
            Self::MsaaMode => "msaaMode",
            Self::ImportMaxMeshEdges => "importMaxMeshEdges",
            Self::QpQuadrant => "qpQuadrant",
            Self::QpDistancePx => "qpDistancePx",
            Self::QpAutoCollapse => "qpAutoCollapse",
            Self::QpMinRows => "qpMinRows",
            Self::ZoomWheel => "zoomWheel",
            Self::QuickPropertiesCustomization => "quickPropertiesCustomization",
            Self::ToolPalettesView => "toolPalettesView",
            Self::SupportFileSearchPaths => SUPPORT_FILE_SEARCH_PATHS_PREFERENCE_KEY,
            Self::Profiles => "profiles",
            Self::RefPathType => "refPathType",
        }
    }

    /// Parse an exact wire key. `None` means the key is outside the closed set.
    pub fn parse(key: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|candidate| candidate.key() == key)
    }

    /// Validate a typed value for this key.
    ///
    /// Returns the stable refusal code on mismatch. `plotFormat` accepts only its
    /// two representable vector formats, `wgpu_backend` only the three
    /// [`WGPU_BACKEND_VALUES`] tokens (any other string, and any non-string, is
    /// [`SETTINGS_INVALID_VALUE`] — never coerced to `auto`), the two backgrounds
    /// accept only a canonical `#rrggbb` colour, `crosshairSize` accepts only an
    /// integer percentage in `1..=100`, `pickboxSize` an integer pixel count in
    /// `1..=50`, `apertureSize` an integer pixel count in `1..=50`,
    /// `gripObjLimit` an integer object count in `0..=32767` (`0` = no limit),
    /// `gpuBudgetPercent` an integer percentage of the graphics card's memory in
    /// `10..=80` (all four rejected, never clamped), `msaaMode` only the three
    /// canvas-anti-aliasing tokens (`off`/`2x`/`4x`), `snapSpacing` a finite
    /// spacing greater than zero drawing units (an integer or a real; `0`,
    /// negative, non-finite and a wrong shape are rejected, never defaulted),
    /// `orbitSensitivityPercent` a finite percentage in `25..=200` (again an
    /// integer or a real, rejected rather than clamped), `orbitPoleMode` only the
    /// three pole-policy tokens (`clamp`/`free`/`roll`), and
    /// every switch (including `gridSnapEnabled`, `orthoEnabled`, `leftDragPans`
    /// and `dynamicPrompt`) is a boolean, and `dynMode` is an integer in `0..=3`.
    pub fn validate(self, value: &CadSettingValue) -> Result<(), &'static str> {
        match self {
            Self::WgpuBackend => match value {
                CadSettingValue::Text(token) if WGPU_BACKEND_VALUES.contains(&token.as_str()) => {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The UI theme is one of the two tokens this build draws. An unknown
            // token is refused, never normalized to the default.
            Self::Theme => match value {
                CadSettingValue::Text(token) if THEME_VALUES.contains(&token.as_str()) => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The xref path-type default is the database's closed token set
            // (`full`/`relative`/`none`), parsed through `XrefPathType::parse`
            // (case-insensitive, surrounding whitespace ignored). Any other
            // token or a non-string shape is refused, never normalized to the
            // default.
            Self::RefPathType => match value {
                CadSettingValue::Text(token)
                    if cad_db::XrefPathType::parse(token).is_some() =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The ViewCube display bitmask is exactly `0..=3` (bit 1 = 3D class,
            // bit 2 = 2D class). Out of range is refused, never clamped.
            Self::NavvcubeDisplay => match value {
                CadSettingValue::Number(display) if *display <= 3 => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The Tool Palettes View Options preference: one strict JSON-text
            // object with exactly `style`/`size`/`applyTo`, each in its closed
            // token set. Any other shape or token is refused, never defaulted or
            // clamped.
            Self::ToolPalettesView => match value {
                CadSettingValue::Text(text)
                    if ToolPalettesViewSettings::parse_json(text).is_some() =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The Support File Search Path list: a `TextList` whose entries all
            // trim to a non-empty, control-character-free folder path. Order is
            // preserved; a wrong shape, an empty entry or a control character
            // refuses the whole list, never silently drops an entry.
            Self::SupportFileSearchPaths => match value {
                CadSettingValue::TextList(paths)
                    if normalize_support_file_search_paths(paths).is_ok() =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // Profiles actions: one strict JSON-text action. Structured errors
            // (bad JSON, unknown/extra field, unknown action such as Export or
            // Import, invalid name/description) return their stable
            // `profiles.*` code; any non-text shape is the generic invalid value.
            Self::Profiles => match value {
                CadSettingValue::Text(text) => {
                    crate::profiles::validate_profiles_action_text(text)
                }
                CadSettingValue::Bool(_)
                | CadSettingValue::Number(_)
                | CadSettingValue::Real(_)
                | CadSettingValue::TextList(_) => Err(SETTINGS_INVALID_VALUE),
            },
            Self::PlotFormat => match value {
                CadSettingValue::Text(format) if format == "svg" || format == "pdf" => Ok(()),
                CadSettingValue::Text(_) => Err(SETTINGS_INVALID_PLOT_FORMAT),
                CadSettingValue::Bool(_)
                | CadSettingValue::Number(_)
                | CadSettingValue::Real(_)
                | CadSettingValue::TextList(_) => Err(SETTINGS_INVALID_VALUE),
            },
            // The Save-As payload/container tokens. An unknown token is refused
            // with `settings.invalid_value`, never normalized to a default.
            Self::AcisVersion => crate::settings_export::acis_version_setting(value),
            Self::DxfVersion => crate::settings_export::dxf_version_setting(value),
            // The `SNAPUNIT` spacing: finite and strictly positive, the same rule
            // the session setter and the config validator enforce. An integer
            // wire number and a fractional one are both accepted, and neither is
            // silently clamped or truncated.
            Self::SnapSpacing => match value {
                CadSettingValue::Number(spacing) if *spacing > 0 => Ok(()),
                CadSettingValue::Real(spacing) if cad_app::snap_spacing_is_valid(*spacing) => {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The 3D orbit sensitivity: a percentage of the host's base rate,
            // refused outside `25..=200` rather than clamped. Both an integer wire
            // number and a fractional one are accepted; a non-finite real is
            // refused (the parser already rejects it, this is the table's own
            // guarantee).
            Self::OrbitSensitivityPercent => match value {
                CadSettingValue::Number(percent) if (25..=200).contains(percent) => Ok(()),
                CadSettingValue::Real(percent)
                    if percent.is_finite() && (25.0..=200.0).contains(percent) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The 3D orbit pole policy: exactly the schema's three tokens
            // (`clamp`/`free`/`roll`). An unknown token or a non-string is the
            // generic invalid value, never a default.
            Self::OrbitPoleMode => match value {
                CadSettingValue::Text(token) if cad_app::OrbitPoleMode::parse(token).is_some() => {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::BackgroundModel | Self::BackgroundPaper => match value {
                CadSettingValue::Text(text) if HexColor::parse(text).is_some() => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::CrosshairSize => match value {
                CadSettingValue::Number(percent) if (1..=100).contains(percent) => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // AutoCAD's own option ranges, in pixels (the same unit the schema
            // documents). Out-of-range values are refused, never clamped.
            Self::PickboxSize => match value {
                CadSettingValue::Number(pixels)
                    if cad_app::viewer_config::ViewPickbox::RANGE.contains(pixels) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::ApertureSize => match value {
                CadSettingValue::Number(pixels)
                    if cad_app::viewer_config::ViewAperture::RANGE.contains(pixels) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // `GRIPOBJLIMIT`: the documented system variable range, refused
            // outside it rather than clamped. `0` is the system variable's own
            // "always display grips" value and stays a legal write.
            Self::GripObjLimit => match value {
                CadSettingValue::Number(limit)
                    if cad_app::viewer_config::ViewGrip::RANGE.contains(limit) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // `GRIPSIZE`: the marker/hit square in logical pixels. `0` is not a
            // size (it would draw nothing and be unhittable), so the accepted
            // range starts at 1; out-of-range values are refused, never clamped.
            Self::GripSize => match value {
                CadSettingValue::Number(pixels)
                    if cad_app::viewer_config::ViewGrip::SIZE_RANGE.contains(pixels) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The share of the graphics card's memory CAD may use. The renderer
            // lane reads the effective config; this table only refuses values
            // outside `10..=80`, never clamps them.
            Self::GpuBudgetPercent => match value {
                CadSettingValue::Number(percent)
                    if cad_app::viewer_config::ViewGpuBudget::RANGE.contains(percent) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The drawing/display unit tokens are the schema's stable lowercase
            // set; an unknown token is refused with the generic invalid value,
            // never normalized to `drawing`.
            Self::DrawingUnit | Self::DisplayUnit => match value {
                CadSettingValue::Text(token)
                    if cad_app::viewer_config::UnitToken::parse(token).is_some() =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // Unit precision: `0..=8` decimal places, the schema's own ceiling.
            Self::UnitPrecision => match value {
                CadSettingValue::Number(places)
                    if *places
                        <= u32::from(cad_app::viewer_config::UnitsConfig::MAX_DECIMAL_PLACES) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The recovery interval in seconds: `0` disables the writes, `3600`
            // is the accepted ceiling. Out of range is refused, never clamped.
            Self::RecoveryInterval => match value {
                CadSettingValue::Number(seconds)
                    if *seconds <= cad_app::viewer_config::RecoveryConfig::MAX_INTERVAL_SECONDS =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The persisted font directory: `""` clears the override, otherwise
            // the path must be absolute **and** an existing directory. A
            // relative path, a file, a missing directory and any non-string are
            // refused with the generic code — never trimmed, canonicalized or
            // silently replaced with the default.
            Self::FontsDir => match value {
                CadSettingValue::Text(path) if path.is_empty() => Ok(()),
                CadSettingValue::Text(path) if paths::fonts_dir_is_usable(path) => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The edge-segment import budget: the schema's own range, refused
            // rather than clamped. `0` is not a sentinel here (the reader
            // default is the default value), so it is an out-of-range refusal.
            Self::ImportMaxMeshEdges => match value {
                CadSettingValue::Number(segments)
                    if cad_app::viewer_config::ImportConfig::RANGE.contains(segments) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // Canvas anti-aliasing: exactly the schema's three tokens. A number
            // such as `4` is not a token and `8x` is not a choice, so both are
            // refused with the generic code — never clamped to a neighbour.
            Self::MsaaMode => match value {
                CadSettingValue::Text(token)
                    if cad_app::viewer_config::MsaaMode::parse(token).is_some() =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // Local Quick Properties customization: the wire value is a JSON
            // string carrying `{ general, types }`; the dedicated model rejects
            // bad JSON, unknown/duplicate keys, unsupported types and an empty
            // `types` object before anything is persisted.
            Self::QuickPropertiesCustomization => match value {
                CadSettingValue::Text(text)
                    if crate::quick_properties_customization::QuickPropertiesCustomization::parse_json(
                        text,
                    )
                    .is_ok() =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // Quick Properties palette preferences: the quadrant token set is
            // closed, the distance/row ranges are refused rather than clamped.
            Self::QpQuadrant => match value {
                CadSettingValue::Text(token)
                    if cad_app::viewer_config::QuickPropertiesQuadrant::parse(token).is_some() =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::QpDistancePx => match value {
                CadSettingValue::Number(pixels)
                    if cad_app::viewer_config::QuickPropertiesConfig::DISTANCE_RANGE
                        .contains(pixels) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::QpMinRows => match value {
                CadSettingValue::Number(rows)
                    if cad_app::viewer_config::QuickPropertiesConfig::MIN_ROWS_RANGE
                        .contains(rows) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // `DYNMODE` is the closed AutoCAD 0..=3 set. Out of range is refused,
            // never clamped to a neighbour.
            Self::DynMode => match value {
                CadSettingValue::Number(mode) if *mode <= 3 => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The seven dynamic-input preference tokens: each a closed integer
            // range (DYNDIGRIP is the 0..=31 bitcode). Out-of-range, fractional
            // and wrong-shape values are refused, never clamped.
            Self::DynPiVis => match value {
                CadSettingValue::Number(vis) if *vis <= 2 => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::DynPiCoords => match value {
                CadSettingValue::Number(coords) if *coords <= 1 => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::DynPiFormat => match value {
                CadSettingValue::Number(format) if *format <= 1 => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::DynDigrip => match value {
                CadSettingValue::Number(bits) if *bits <= 31 => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::DynDiVis => match value {
                CadSettingValue::Number(vis) if *vis <= 2 => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::DynTooltips => match value {
                CadSettingValue::Number(tips) if *tips <= 1 => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::DynInfoTips => match value {
                CadSettingValue::Number(tips) if *tips <= 1 => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The two-finger gesture deadzones: the schema's own CSS-pixel range,
            // refused rather than clamped.
            Self::PinchPanDeadzonePx | Self::PinchZoomDeadzonePx => match value {
                CadSettingValue::Number(deadzone)
                    if cad_app::viewer_config::InteractionConfig::PINCH_DEADZONE_RANGE
                        .contains(deadzone) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::Grid
            | Self::Axes
            | Self::SelectionHighlight
            | Self::SnapHints
            | Self::PdfIncludeLayers
            | Self::SnapEnabled
            | Self::HoverPreview
            | Self::GridSnapEnabled
            | Self::OrthoEnabled
            | Self::LeftDragPans
            | Self::PinchSwitchChannel
            | Self::DynamicPrompt
            | Self::QpAutoCollapse
            | Self::NavbarVisible
            | Self::ViewCubeIn2d
            | Self::ViewCubeIn3d
            | Self::GpuStorageDisabled
            | Self::FormatNoticeEnabled
            | Self::ZoomWheel => match value {
                CadSettingValue::Bool(_) => Ok(()),
                CadSettingValue::Text(_)
                | CadSettingValue::Number(_)
                | CadSettingValue::Real(_)
                | CadSettingValue::TextList(_) => Err(SETTINGS_INVALID_VALUE),
            },
        }
    }
}
