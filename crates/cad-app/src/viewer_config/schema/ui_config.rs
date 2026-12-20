#![allow(unused_imports, unused_macros)]
use super::*;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct UiConfig {
    pub preset: Preset,
    pub layout: LayoutConfig,
    pub components: Components,
    pub command_overrides: BTreeMap<String, CommandOverride>,
    pub user_customization: UserCustomization,
    pub export: ExportConfig,
    pub units: UnitsConfig,
    pub recovery: RecoveryConfig,
    pub paths: UiPaths,
    pub quick_properties: QuickPropertiesConfig,
}
/// The quadrant in which the cursor-dependent Quick Properties palette opens,
/// relative to the pointer. Tokens are stable strings so the wire, the
/// preference file and the UI all share one spelling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum QuickPropertiesQuadrant {
    #[default]
    #[serde(rename = "top-right")]
    TopRight,
    #[serde(rename = "top-left")]
    TopLeft,
    #[serde(rename = "bottom-right")]
    BottomRight,
    #[serde(rename = "bottom-left")]
    BottomLeft,
}
impl QuickPropertiesQuadrant {
    /// Every token, in the schema's declaration order.
    pub const ALL: [Self; 4] = [
        Self::TopRight,
        Self::TopLeft,
        Self::BottomRight,
        Self::BottomLeft,
    ];
    /// The stable persisted/wire token.
    pub fn as_token(self) -> &'static str {
        match self {
            Self::TopRight => "top-right",
            Self::TopLeft => "top-left",
            Self::BottomRight => "bottom-right",
            Self::BottomLeft => "bottom-left",
        }
    }
    /// Parse an exact token; anything else is `None`, never a default.
    pub fn parse(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|row| row.as_token() == token)
    }
}
/// Quick Properties palette behavior preferences (`ui.quickProperties`).
///
/// These are user-profile preferences, not drawing data, so they live in
/// `preference.json` and never touch `.ymodel`. Out-of-range values are refused
/// by [`ViewerConfig::validate`], never clamped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct QuickPropertiesConfig {
    /// Cursor quadrant (default `top-right`).
    pub quadrant: QuickPropertiesQuadrant,
    /// Distance in CSS pixels from the pointer (`0..=400`, default `50`).
    pub distance_px: u32,
    /// Collapse the palette to `minRows` until the pointer enters it.
    pub auto_collapse: bool,
    /// Minimum visible rows while collapsed (`1..=30`, default `3`).
    pub min_rows: u32,
}
impl Default for QuickPropertiesConfig {
    fn default() -> Self {
        Self {
            quadrant: QuickPropertiesQuadrant::TopRight,
            distance_px: 50,
            auto_collapse: false,
            min_rows: 3,
        }
    }
}
impl QuickPropertiesConfig {
    /// The accepted distance range in CSS pixels.
    pub const DISTANCE_RANGE: std::ops::RangeInclusive<u32> = 0..=400;
    /// The accepted minimum-rows range.
    pub const MIN_ROWS_RANGE: std::ops::RangeInclusive<u32> = 1..=30;
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct FeaturesConfig {
    pub measure: bool,
}
impl Default for FeaturesConfig {
    fn default() -> Self {
        Self { measure: true }
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ViewOverlays {
    pub axes: bool,
    pub grid: bool,
    pub selection_highlight: bool,
    pub snap_hints: bool,
}
impl Default for ViewOverlays {
    fn default() -> Self {
        Self {
            axes: true,
            // AutoCAD starts with the grid off and the ui-spec example uses
            // `grid: false`; a host that wants it enables it explicitly.
            grid: false,
            selection_highlight: true,
            snap_hints: true,
        }
    }
}
/// Model-space and paper-space canvas backgrounds.
///
/// AutoCAD's display colours distinguish model space from paper space, and this
/// repository can honour that distinction honestly: the renderer clears **one**
/// target per frame, and the frame's space is already part of the view the host
/// publishes. The host therefore resolves the active space to one clear colour
/// per frame, so editing either leaf changes that space's next frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ViewBackground {
    /// Background while a model-space view is displayed.
    pub model: HexColor,
    /// Background while any paper-space layout is displayed.
    pub paper: HexColor,
}
impl Default for ViewBackground {
    fn default() -> Self {
        Self {
            model: HexColor::BLACK,
            paper: HexColor::BLACK,
        }
    }
}
/// Crosshair sizing for the 2D pointer overlay: the AutoCAD `CURSORSIZE` option.
///
/// `sizePercent` is the **total** crosshair span as an integer percentage of the
/// viewport dimension, split into two equal arms about the cursor and clipped at
/// the viewport edges. `5` is AutoCAD's initial value; `100` spans the whole
/// viewport and reproduces the historical full-view crosshair exactly.
/// Out-of-range values are rejected by [`ViewerConfig::validate`], never
/// clamped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ViewCrosshair {
    pub size_percent: u32,
}
impl Default for ViewCrosshair {
    fn default() -> Self {
        Self { size_percent: 5 }
    }
}
/// Pickbox sizing: the AutoCAD `PICKBOX` range (Options ▸ Selection ▸ Pickbox
/// size).
///
/// The pickbox is the square at the crosshair intersection, and its **half**-side
/// is this value in logical pixels converted to world units by the view scale, so
/// the box circumscribes exactly the region a click can hit. AutoCAD reports the
/// option in pixels and so do we (logical, device-independent pixels, the unit
/// the whole overlay/pointer contract uses). `1..=50` mirrors AutoCAD's own
/// `0..=50` range except that `0` is deliberately rejected: "no pickbox /
/// selection preview off" is not modelled here, and accepting `0` would silently
/// disable picking. The default `3` is both AutoCAD's initial value and the value
/// this project has always picked with, so the geometry is unchanged until a user
/// overrides it. Out-of-range and non-integer values are rejected by
/// [`ViewerConfig::validate`], never clamped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ViewPickbox {
    pub size_pixels: u32,
}
impl Default for ViewPickbox {
    fn default() -> Self {
        Self { size_pixels: 3 }
    }
}
impl ViewPickbox {
    /// AutoCAD's accepted pickbox range here: `1..=50` (AutoCAD allows `0`, but
    /// "selection preview off" is not modelled, so `0` is rejected).
    pub const RANGE: std::ops::RangeInclusive<u32> = 1..=50;
}
/// Object-snap aperture sizing: the AutoCAD `APERTURE` range (Options ▸ Drafting
/// ▸ Aperture size).
///
/// The aperture is the radius, in logical pixels, within which the object-snap
/// engine considers a snap candidate. It is deliberately **independent** of the
/// pickbox (AutoCAD keeps them as two separate options too) and it never affects
/// picking or the hover highlight. AutoCAD reports the option in pixels and so do
/// we. `1..=50` is AutoCAD's own range; the default `12` is this project's
/// existing aperture (AutoCAD's initial value is 10 — a pre-existing, deliberate
/// difference, not a parity claim). Out-of-range and non-integer values are
/// rejected by [`ViewerConfig::validate`], never clamped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ViewAperture {
    pub size_pixels: u32,
}
impl Default for ViewAperture {
    fn default() -> Self {
        Self { size_pixels: 12 }
    }
}
impl ViewAperture {
    /// AutoCAD's range for the Options ▸ Drafting aperture size, in pixels.
    pub const RANGE: std::ops::RangeInclusive<u32> = 1..=50;
}
/// Grip display limit and grip square size (Options ▸ Selection).
///
/// `objLimit` is the `GRIPOBJLIMIT` display limit; `size` is `GRIPSIZE`, the
/// square a handle is drawn with **and** the square a press can grab (both read
/// the one derivation in [`crate::grips::grip_half_extent_world`]).
///
/// `objLimit` suppresses the display of grips when the selection set includes
/// **more than** that many objects. The documented range is `0..=32_767`; `0`
/// is the system variable's own "grips are always displayed" value (no limit),
/// and the initial value is `100`. This build keeps the documented range
/// verbatim instead of narrowing it to the Options dialog's `1..=32_767`
/// spinner floor, because the setting is also the one the persisted preference
/// restores: a stored `0` must keep meaning "no limit" rather than be refused
/// on the next start. Out-of-range values are rejected by
/// [`ViewerConfig::validate`], never clamped.
///
/// `size` is a **logical-pixel** count (`1..=255`, initial `5`), the same unit
/// the pickbox/aperture and the whole overlay/pointer contract use, so the grip
/// stays a constant on-screen size under any zoom. `0` is not modelled: a
/// zero-size square would draw nothing and be unhittable, so it is refused rather
/// than read as "grips off". A preference document written before this leaf
/// existed has no `size` and decodes to the initial value, which is exactly
/// today's behaviour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ViewGrip {
    pub obj_limit: u32,
    pub size: u32,
}
impl Default for ViewGrip {
    fn default() -> Self {
        Self {
            obj_limit: Self::DEFAULT,
            size: Self::SIZE_DEFAULT,
        }
    }
}
impl ViewGrip {
    /// AutoCAD's initial value (`GRIPOBJLIMIT` = 100).
    pub const DEFAULT: u32 = crate::grips::GRIP_OBJ_LIMIT_DEFAULT;
    /// The system variable's valid range. `0` = no limit (always display grips).
    pub const RANGE: std::ops::RangeInclusive<u32> = 0..=crate::grips::GRIP_OBJ_LIMIT_MAX;
    /// The initial grip square size in logical pixels (`GRIPSIZE` = 5).
    pub const SIZE_DEFAULT: u32 = crate::grips::GRIP_SIZE_DEFAULT;
    /// The grip square sizes this build accepts, in logical pixels.
    pub const SIZE_RANGE: std::ops::RangeInclusive<u32> =
        crate::grips::GRIP_SIZE_MIN..=crate::grips::GRIP_SIZE_MAX;
}
/// GPU memory budget for CAD rendering: an integer percentage of the graphics
/// card's memory.
///
/// This is deliberately a **budget**, not the card's capacity: the renderer
/// resolves the percentage against the device memory it can actually determine
/// and treats the result as the memory CAD may use, never as the card's total.
/// `10..=80` keeps a usable floor and always leaves **20 %** of the card for the
/// window compositor, the WebView and the driver; values outside it are rejected
/// by [`ViewerConfig::validate`], never clamped. The default `80` uses the whole
/// allowed share.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ViewGpuBudget {
    pub percent: u32,
}
impl Default for ViewGpuBudget {
    fn default() -> Self {
        Self { percent: 80 }
    }
}
impl ViewGpuBudget {
    /// The accepted percentage range of the graphics card's memory.
    pub const RANGE: std::ops::RangeInclusive<u32> = 10..=80;
}
/// The accelerated GPU storage choice (`view.gpuStorage.disabled`).
///
/// The accelerated renderer keeps a second, GPU-resident copy of the convertible
/// scene in vertex-stage **storage** buffers (the "pulled" organisation: one
/// draw per class). That copy is what makes large drawings fast, and it is also
/// the largest single VRAM consumer. This preference is the user's explicit
/// opt-out: `disabled = true` (the default) selects the universal per-run path,
/// which needs no vertex-stage storage buffers and keeps no pulled copy; the
/// pixels are the same and the cost is speed.
///
/// The tier is chosen once per device, so a change takes effect at the next
/// device attach (a new window / restart of the carrier), never mid-frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ViewGpuStorage {
    pub disabled: bool,
}
impl Default for ViewGpuStorage {
    fn default() -> Self {
        Self { disabled: true }
    }
}
/// Canvas anti-aliasing: the user's MSAA choice (`view.msaa.mode`).
///
/// The persisted/wire spelling is the user-visible token — `off`, `2x` or `4x` —
/// which is why each variant carries an explicit `rename` (serde cannot derive
/// `2x` from an identifier). The choice maps to the renderer's sample count in
/// [`Self::samples`]; the renderer clamps a request to what the device supports
/// and reports the effective count, so this enum is only the *requested* value.
/// The default `4x` is the shipped canvas quality; `off` is exactly one sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum MsaaMode {
    #[serde(rename = "off")]
    Off,
    #[serde(rename = "2x")]
    X2,
    #[default]
    #[serde(rename = "4x")]
    X4,
}
impl MsaaMode {
    /// Every token, in the schema's declaration order.
    pub const ALL: [Self; 3] = [Self::Off, Self::X2, Self::X4];

    /// The stable persisted/wire token (`off`/`2x`/`4x`), also the
    /// `cad_set_setting` value.
    pub fn as_token(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::X2 => "2x",
            Self::X4 => "4x",
        }
    }

    /// Parse an exact token; anything else is `None`, never a default.
    pub fn parse(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.as_token() == token)
    }

    /// The MSAA sample count the renderer is asked for: `1` (off), `2` or `4`.
    pub fn samples(self) -> u32 {
        match self {
            Self::Off => 1,
            Self::X2 => 2,
            Self::X4 => 4,
        }
    }
}
/// The `view.msaa` block: one canvas anti-aliasing choice.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ViewMsaa {
    /// `off`/`2x`/`4x`; the default is `4x` ([`MsaaMode::X4`]).
    pub mode: MsaaMode,
}
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ViewConfig {
    pub overlays: ViewOverlays,
    pub background: ViewBackground,
    pub crosshair: ViewCrosshair,
    pub pickbox: ViewPickbox,
    pub aperture: ViewAperture,
    pub grip: ViewGrip,
    pub gpu_storage: ViewGpuStorage,
    pub gpu_budget: ViewGpuBudget,
    pub msaa: ViewMsaa,
}
impl ViewConfig {
    /// The one interaction tolerance policy this view's settings describe.
    ///
    /// This is the single place the configuration is turned into a
    /// [`TolerancePolicy`]: the pickbox leaf becomes
    /// [`TolerancePolicy::pickbox_logical_pixels`] (pick + hover) and the
    /// aperture leaf becomes [`TolerancePolicy::interaction_logical_pixels`]
    /// (object-snap candidates only). Every other field keeps the domain default,
    /// so a default configuration reproduces [`TolerancePolicy::default`] **bit
    /// for bit** — `3` and `12` are exactly representable, so the pinned geometry
    /// and tolerances are unchanged.
    pub fn tolerance_policy(&self) -> TolerancePolicy {
        TolerancePolicy {
            pickbox_logical_pixels: f64::from(self.pickbox.size_pixels),
            interaction_logical_pixels: f64::from(self.aperture.size_pixels),
            ..TolerancePolicy::default()
        }
    }
}
/// Interaction defaults the Options dialog may persist.
///
/// The optional fields are nullable on purpose: `None` means "no user
/// preference", so a host that never configured them keeps the live session's
/// own default (`SessionState` starts object snap/hover preview enabled, grid
/// snap and ortho disabled, and the snap spacing at
/// [`crate::snap::DEFAULT_SNAP_SPACING`]). A persisted `false` is an explicit
/// user choice and must survive a restart, and so is a persisted spacing.
///
/// `snapSpacing` is the `SNAPUNIT` session spacing in drawing units; `None`
/// leaves the session default. A persisted value must be finite and strictly
/// positive ([`crate::snap::snap_spacing_is_valid`]); an invalid one is rejected
/// by [`ViewerConfig::validate`], never clamped.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct InteractionConfig {
    pub pointer: bool,
    pub touch: bool,
    pub keyboard_shortcuts: bool,
    pub snap_enabled: Option<bool>,
    pub hover_preview: Option<bool>,
    /// `SNAP` (grid snap, F9) session switch; `None` keeps the session default
    /// (`off`).
    pub grid_snap_enabled: Option<bool>,
    /// `ORTHO` (F8) session switch; `None` keeps the session default (`off`).
    pub ortho_enabled: Option<bool>,
    /// `SNAPUNIT` session spacing in drawing units; `None` keeps the session
    /// default ([`crate::snap::DEFAULT_SNAP_SPACING`]).
    pub snap_spacing: Option<f64>,
    /// AutoCAD-like input scheme: when on, a primary-button drag in the 2D view
    /// pans instead of running a box selection. `false` keeps the default
    /// (left drag = box select, middle drag = pan). Unlike the session switches
    /// above this is a plain preference: the gesture reads the effective config
    /// per dispatch, so there is no session state to seed.
    pub left_drag_pans: bool,
    /// 3D orbit sensitivity as a **percentage** of the host's base rate: `100`
    /// (the default) is the base rate, `50` halves the rotation per logical
    /// pixel and `200` doubles it. A plain preference like [`Self::left_drag_pans`]:
    /// the orbit path reads the effective config per event, so there is no
    /// session state to seed and a write is live on the next drag.
    ///
    /// Valid range is `25.0..=200.0` inclusive; a non-finite or out-of-range
    /// value is rejected by [`ViewerConfig::validate`], never clamped. The
    /// gesture additionally clamps the multiplier defensively, so a value that
    /// was hand-edited past validation can never produce a runaway angle.
    pub orbit_sensitivity_percent: f64,
    /// 3D orbit pole policy ([`crate::OrbitPoleMode`]): `clamp` (the default),
    /// `free` or `roll`. A plain preference like [`Self::orbit_sensitivity_percent`]:
    /// the orbit path reads the effective config per gesture, so a write is live
    /// on the next drag and there is no session state to seed. Serde rejects an
    /// unknown token by name; the value is never clamped or defaulted here.
    pub orbit_pole_mode: crate::OrbitPoleMode,
    /// Two-finger gesture arbitration: centroid travel (CSS pixels) that commits
    /// the gesture to pan. A value outside [`Self::PINCH_DEADZONE_RANGE`] is
    /// refused by [`ViewerConfig::validate`], never clamped. Read by the chrome's
    /// pointer binding from `cad_status.navigation`; the host only persists and
    /// reports it, exactly like the orbit sensitivity.
    pub pinch_pan_deadzone_px: u32,
    /// Two-finger gesture arbitration: finger-distance change (CSS pixels) that
    /// commits the gesture to zoom. Same range and ownership as
    /// [`Self::pinch_pan_deadzone_px`].
    pub pinch_zoom_deadzone_px: u32,
    /// Whether a committed two-finger gesture may switch between pan and zoom
    /// mid-gesture. `false` (the default) locks the chosen channel until every
    /// finger lifts; `true` lets a clearly dominant opposite motion re-commit.
    pub pinch_switch_channel: bool,
    /// AutoCAD `DYNMODE`: which halves of the near-cursor dynamic input are
    /// shown. `0` is off, `1` is pointer input (the live coordinate), `2` is
    /// dimensional input (the distance/angle fields) and `3` is both. `None`
    /// keeps the default (`3`); a value outside `0..=3` is refused by
    /// [`ViewerConfig::validate`], never clamped.
    pub dyn_mode: Option<u8>,
    /// AutoCAD `DYNPROMPT`: whether the near-cursor prompt text is shown while
    /// dynamic input is on. This is independent of [`Self::dyn_mode`]'s pointer
    /// and dimensional halves: `false` hides only the prompt, never the fields
    /// or the coordinate. `None` keeps the default (`true`).
    pub dynamic_prompt: Option<bool>,
    /// AutoCAD `DYNPIVIS` (`interaction.dynPiVis`, default `1`): when pointer
    /// input is displayed. `0` only while typing at a point prompt, `1`
    /// automatically at a point prompt, `2` always. A value outside `0..=2` is
    /// refused by [`ViewerConfig::validate`], never clamped.
    pub dyn_pi_vis: Option<u8>,
    /// AutoCAD `DYNPICOORDS` (`interaction.dynPiCoords`, default `0`): `0`
    /// relative, `1` absolute coordinates for the second/next pointer point.
    /// The closed set is `0..=1`.
    pub dyn_pi_coords: Option<u8>,
    /// AutoCAD `DYNPIFORMAT` (`interaction.dynPiFormat`, default `0`): `0`
    /// polar, `1` Cartesian format for the second/next pointer point. The
    /// closed set is `0..=1`.
    pub dyn_pi_format: Option<u8>,
    /// AutoCAD `DYNDIGRIP` (`interaction.dynDigrip`, default `31`): bitcode of
    /// the dynamic dimensions shown while stretching grips. The closed set is
    /// `0..=31`.
    pub dyn_digrip: Option<u8>,
    /// AutoCAD `DYNDIVIS` (`interaction.dynDiVis`, default `1`): how many
    /// dynamic dimensions are shown while stretching grips (`0..=2`).
    pub dyn_di_vis: Option<u8>,
    /// AutoCAD `DYNTOOLTIPS` (`interaction.dynTooltips`, default `1`): `0`
    /// only dynamic-input value fields, `1` all drafting tooltips.
    pub dyn_tooltips: Option<u8>,
    /// AutoCAD `DYNINFOTIPS` (`interaction.dynInfoTips`, default `1`): `0`
    /// hides the Shift/Ctrl grip tips, `1` displays them.
    pub dyn_info_tips: Option<u8>,
}
impl InteractionConfig {
    /// The seven dynamic-input preference values with their documented
    /// defaults applied (`None` means the user never chose one).
    pub fn dyn_input_settings(&self) -> crate::DynInputSettings {
        let defaults = crate::DynInputSettings::default();
        crate::DynInputSettings {
            pi_vis: self.dyn_pi_vis.unwrap_or(defaults.pi_vis),
            pi_coords: self.dyn_pi_coords.unwrap_or(defaults.pi_coords),
            pi_format: self.dyn_pi_format.unwrap_or(defaults.pi_format),
            digrip: self.dyn_digrip.unwrap_or(defaults.digrip),
            di_vis: self.dyn_di_vis.unwrap_or(defaults.di_vis),
            tooltips: self.dyn_tooltips.unwrap_or(defaults.tooltips),
            info_tips: self.dyn_info_tips.unwrap_or(defaults.info_tips),
        }
    }

    /// The accepted pinch-deadzone range in CSS pixels (both channels).
    ///
    /// Zero would commit on the first jittery sample and a large value would
    /// swallow a real gesture, so the range is bounded and out-of-range values are
    /// refused by name in both the schema and the closed settings table.
    pub const PINCH_DEADZONE_RANGE: std::ops::RangeInclusive<u32> = 2..=48;
}
impl Default for InteractionConfig {
    fn default() -> Self {
        Self {
            pointer: true,
            touch: true,
            keyboard_shortcuts: true,
            snap_enabled: None,
            hover_preview: None,
            grid_snap_enabled: None,
            ortho_enabled: None,
            snap_spacing: None,
            left_drag_pans: false,
            orbit_sensitivity_percent: 100.0,
            orbit_pole_mode: crate::OrbitPoleMode::Clamp,
            pinch_pan_deadzone_px: 8,
            pinch_zoom_deadzone_px: 8,
            pinch_switch_channel: false,
            dyn_mode: None,
            dynamic_prompt: None,
            dyn_pi_vis: None,
            dyn_pi_coords: None,
            dyn_pi_format: None,
            dyn_digrip: None,
            dyn_di_vis: None,
            dyn_tooltips: None,
            dyn_info_tips: None,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ViewerConfig {
    pub schema_version: u32,
    pub ui: UiConfig,
    pub features: FeaturesConfig,
    pub view: ViewConfig,
    pub interaction: InteractionConfig,
    /// Read-side import budgets (`import.maxMeshEdges`). Not a view/scene
    /// value: it is consumed by the format dispatch before a document exists.
    pub import: super::ImportConfig,
}
impl Default for ViewerConfig {
    fn default() -> Self {
        Self {
            schema_version: 1,
            ui: UiConfig::default(),
            features: FeaturesConfig::default(),
            view: ViewConfig::default(),
            interaction: InteractionConfig::default(),
            import: super::ImportConfig::default(),
        }
    }
}
