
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
