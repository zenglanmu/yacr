#![allow(unused_imports, unused_macros)]
use super::*;

/// The session `WIPEOUTFRAME` state.
///
/// AutoCAD's three documented values apply to **all** wipeouts in the drawing:
/// `0` hides every frame (the mask still masks), `1` displays and plots them, and
/// `2` displays them without plotting. The display scene is built with the frame
/// enabled for `1` and `2`; the vector plot context is built with it enabled only
/// for `1`, which is what makes `2` display-only. Storing the token is session
/// state at the command boundary (never a `cad-db` write, revision bump or undo
/// entry); the host snapshot saves it in `variables.file_settings`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WipeoutFrames {
    /// `WIPEOUTFRAME 0`: frames are neither displayed nor plotted.
    Off,
    /// `WIPEOUTFRAME 1` (the documented initial value): displayed and plotted.
    #[default]
    On,
    /// `WIPEOUTFRAME 2`: displayed but not plotted.
    DisplayNotPlot,
}
impl WipeoutFrames {
    /// The numeric `WIPEOUTFRAME` value.
    pub fn value(self) -> u8 {
        match self {
            Self::Off => 0,
            Self::On => 1,
            Self::DisplayNotPlot => 2,
        }
    }

    /// The stable uppercase label used in reports.
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "OFF",
            Self::On => "ON",
            Self::DisplayNotPlot => "DISPLAY-NOT-PLOT",
        }
    }

    /// The state for one documented `WIPEOUTFRAME` value, or `None` outside
    /// `0..=2`.
    ///
    /// The three documented values are the whole domain: every other number is
    /// refused by the caller with its own stable reason, never clamped to `0`
    /// or to the nearest valid state (a silent clamp would make `WIPEOUTFRAME 3`
    /// look like a successful hide).
    pub fn from_number(value: i64) -> Option<Self> {
        match value {
            0 => Some(Self::Off),
            1 => Some(Self::On),
            2 => Some(Self::DisplayNotPlot),
            _ => None,
        }
    }
}
/// The current 2D isometric drafting plane token (`ISOPLANE`).
///
/// The token cycles `Left → Top → Right → Left`, exactly the AutoCAD order. This
/// build has no isometric cursor or snap geometry, so the token has no effect
/// beyond the report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsoPlane {
    /// Left plane (AutoCAD's `Left`).
    Left,
    /// Top plane (AutoCAD's `Top`).
    Top,
    /// Right plane (AutoCAD's `Right`).
    Right,
}
impl IsoPlane {
    /// The stable uppercase token label.
    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "LEFT",
            Self::Top => "TOP",
            Self::Right => "RIGHT",
        }
    }

    /// The next plane in AutoCAD's `LEFT → TOP → RIGHT → LEFT` cycle.
    pub fn next(self) -> Self {
        match self {
            Self::Left => Self::Top,
            Self::Top => Self::Right,
            Self::Right => Self::Left,
        }
    }
}
/// The stored CHAMFER construction method (AutoCAD's `CHAMMODE`).
///
/// AutoCAD owns two CHAMFER methods: the distance/distances form and the
/// distance+angle form. Both are real construction rules, so the method is a
/// stored session mode (never an ignored flag). The value is read by
/// [`crate::CommandId::ChamferLines`] and `CHAMFER POLYLINE`; the interactive
/// `Method` sub-option that would set it is NOT WIRED yet (the command layer has
/// no in-command option prompt in this build).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChamferMethod {
    /// Two distances, applied in selection order (AutoCAD's default).
    Distance,
    /// Distance from the first object plus the chamfer angle from that object.
    Angle,
}
impl ChamferMethod {
    /// The stable uppercase token (`DISTANCE` / `ANGLE`).
    pub fn label(self) -> &'static str {
        match self {
            Self::Distance => "DISTANCE",
            Self::Angle => "ANGLE",
        }
    }
}
/// The stored CHAMFER/FILLET construction modes.
///
/// Session state only (AutoCAD keeps the same values as `TRIMMODE` and
/// `CHAMMODE` sysvars): no database write, revision bump, undo entry or
/// `ChangeSet`. Every field is a **consumed** mode — the two corner commands read
/// it for the actual geometry, so a stored value can never be a decorative flag:
///
/// * `trim` — `TRIMMODE` 1 (default) trims/extends the picked objects to the
///   corner result; `false` (`No Trim`, `TRIMMODE` 0) leaves them untouched and
///   only creates the joining line/arc.
/// * `chamfer_method` — see [`ChamferMethod`].
/// * `chamfer_angle_degrees` — the angle used when the method is
///   [`ChamferMethod::Angle`], in the prompt unit (degrees). `0` is AutoCAD's
///   initial `CHAMFERA`/`CHAMFERB`-era angle, and a zero distance with a zero
///   angle is the documented "extend/trim to intersect, create nothing" form.
///
/// The interactive `Trim` / `Method` / `Angle` sub-prompts that would write these
/// fields are NOT WIRED in this build; the setters are the single channel a
/// follow-up wiring lane must call.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CornerModes {
    trim: bool,
    chamfer_method: ChamferMethod,
    chamfer_angle_degrees: f64,
}
impl Default for CornerModes {
    fn default() -> Self {
        // AutoCAD's initial TRIMMODE is 1 and CHAMMODE is 0 (distance form).
        Self {
            trim: true,
            chamfer_method: ChamferMethod::Distance,
            chamfer_angle_degrees: 0.0,
        }
    }
}
impl CornerModes {
    /// Whether the picked objects are trimmed/extended (`TRIMMODE`).
    pub fn trim(&self) -> bool {
        self.trim
    }

    /// The stored CHAMFER method (`CHAMMODE`).
    pub fn chamfer_method(&self) -> ChamferMethod {
        self.chamfer_method
    }

    /// The stored CHAMFER angle in the prompt unit (degrees).
    pub fn chamfer_angle_degrees(&self) -> f64 {
        self.chamfer_angle_degrees
    }

    /// The stored CHAMFER angle in radians (the geometry unit).
    pub fn chamfer_angle_radians(&self) -> f64 {
        self.chamfer_angle_degrees.to_radians()
    }

    /// Set the `TRIMMODE` switch. Session state only.
    pub fn set_trim(&mut self, trim: bool) {
        self.trim = trim;
    }

    /// Set the `CHAMMODE` method. Session state only.
    pub fn set_chamfer_method(&mut self, method: ChamferMethod) {
        self.chamfer_method = method;
    }

    /// Store the CHAMFER angle (degrees).
    ///
    /// Only a **finite** angle in `0..180` is stored: a negative angle is not
    /// documented by AutoCAD for the angle method and is refused by name rather
    /// than guessed, and 180 leaves no wedge to chamfer. Session state only.
    pub fn set_chamfer_angle_degrees(&mut self, degrees: f64) -> crate::CadResult<()> {
        if !degrees.is_finite() || !(0.0..180.0).contains(&degrees) {
            return Err(crate::CadError::InvalidInput(format!(
                "chamfer.angle_out_of_range: the CHAMFER angle must be finite and in 0..180 \
                 degrees, got {degrees}"
            )));
        }
        self.chamfer_angle_degrees = degrees;
        Ok(())
    }
}
/// The drafting display flags and session tokens the extended batches own.
#[derive(Debug, Clone, PartialEq)]
pub struct DraftingExtras {
    /// `QTEXT`: draw text as a placeholder rectangle instead of its glyphs.
    /// Consumed by the display build (`render_scene::DisplaySettings::qtext`).
    pub(crate) qtext: bool,
    /// `FILL`: draw filled areas filled (`true`, AutoCAD's initial value) or
    /// outline-only (`false`). Consumed by the display build
    /// (`render_scene::DisplaySettings::fill`).
    pub(crate) fill: bool,
    /// `FSMODE`: the `FS` (Express "select touching") chain mode.
    ///
    /// `false` is AutoCAD's initial value and the pre-`FSMODE` behaviour: `FS`
    /// adds only the entities that touch the seed **directly**. `true` chains
    /// through successive **tangent** contacts (see
    /// `crates/cad-app/src/app_drawing/fs_chain.rs`). Session state only — no
    /// database write, revision bump, history entry or persisted preference.
    pub(crate) fs_mode: bool,
    /// `EDGES`: whether a shaded 3D body draws its edge overlay.
    ///
    /// Session state only; consumed by the display build
    /// (`render_scene::DisplaySettings::body_edges`). `false` keeps fills but
    /// hides stored/topology edges and wire-only bodies.
    pub(crate) body_edges: bool,
    /// `EDGECOLOR`: optional body edge-overlay colour; `None` uses the body colour.
    pub(crate) edge_color: Option<[u8; 3]>,
    /// `TFRAMES`: whether the frames this build models are drawn.
    ///
    /// AutoCAD's `TFRAMES` toggles the frames of images, wipeouts and external
    /// references at once. Consumed by the display build
    /// (`render_scene::DisplaySettings::frames_visible`): it gates the raster
    /// image boundary frame and the WIPEOUT boundary frame (the latter still
    /// follows its own `WIPEOUTFRAME` token when `TFRAMES` is on). External
    /// reference frames are not modelled — an xref is expanded block geometry,
    /// not a framed reference — and the command names that boundary. No database
    /// write, revision, history entry or plot change.
    pub(crate) tframes: bool,
    pub(crate) regenauto: bool,
    pub(crate) isodraft: bool,
    pub(crate) dragmode: bool,
    pub(crate) aperture: u32,
    /// Whether `APERTURE <n>` set the token in this session. Until it is set, the
    /// host keeps reading the configured `view.aperture.sizePixels` value
    /// ([`SessionState::interaction_tolerance`]), so the default snap aperture
    /// stays bit-identical to the pre-command behaviour.
    pub(crate) aperture_explicit: bool,
    pub(crate) isoplane: IsoPlane,
    pub(crate) highlightnew: bool,
    pub(crate) traysettings: bool,
    pub(crate) text_screen: bool,
    pub(crate) find_include: bool,
    pub(crate) find_match_case: bool,
    pub(crate) revcloud_arc_length: f64,
    pub(crate) wipeout_frames: WipeoutFrames,
    pub(crate) attdisp: crate::AttributeDisplayMode,
    pub(crate) dwglog: bool,
    pub(crate) elev: f64,
    pub(crate) ucsicon: bool,
    pub(crate) corner_modes: CornerModes,
    /// `LWEIGHT`: whether lineweights are displayed (AutoCAD `LWDISPLAY`).
    ///
    /// **No renderer consumer, and none is possible without a renderer feature:**
    /// the resolved lineweight reaches the scene batch (`RenderBatch::lineweight`)
    /// and the GPU batch uniform, but `cad-render-wgpu` rasterizes every line at
    /// one hairline width and reports `render.lineweight_not_drawn` for every
    /// non-zero weight (`shaders/line_instanced.wgsl`). `LWDISPLAY` switches
    /// whether stored widths are drawn on screen, so with no wide-line path there
    /// is nothing for `ON` or `OFF` to switch — the token is stored and the
    /// command says exactly that.
    pub(crate) lweight_display: bool,
    /// `COLOR`: the session current-colour ACI (256 = ByLayer).
    ///
    /// The shared create funnel (`cad-app::app_drawing::trim_extend`) reads this
    /// token for every entity it inserts: `256` leaves the entity's colour
    /// symbolic (`ByLayer`, exactly the pre-`COLOR` behaviour), `0` stores
    /// `ByBlock` and `1..=255` stores that ACI's resolved sRGB colour. It is
    /// session state only — nothing here is written to the drawing.
    pub(crate) current_color: i16,
    /// `CETRANSPARENCY`: session current transparency token (`ByLayer` default,
    /// `ByBlock`, or a decimal percent-transparent string `0..=90`). Session
    /// state only; the create funnel stamps it on every new entity.
    pub(crate) current_transparency: String,
    /// `CELTYPE`: session current linetype token (`ByLayer` default, `ByBlock`,
    /// or a linetype name resolved against the drawing at write time). Session
    /// state only; the create funnel stamps it on every new entity.
    pub(crate) current_linetype: String,
    /// `CELWEIGHT`: session current lineweight token (`ByLayer` default,
    /// `ByBlock`, `Default`, or a canonical millimetre string). Session state
    /// only; the create funnel stamps it on every new entity.
    pub(crate) current_lineweight: String,
    /// `EXPLMODE`: AutoCAD's non-uniformly scaled block switch the EXPLODE
    /// path reads (`true` = initial value `1`, decompose the representable
    /// subset; `false` refuses a non-uniform INSERT by name). Session-only.
    pub(crate) explode_mode: bool,
    /// `TEXTSTYLE`: the current text style name new TEXT/MTEXT/TOLERANCE/
    /// ATTDEF/SHAPE entities resolve through (`Standard` until set).
    ///
    /// The create funnel reads this token and resolves it against the
    /// drawing's own style table (missing row keeps the documented `StyleId(0)`
    /// fallback). It is session state only: no database write, revision bump,
    /// history entry or undo step. The `SETVAR TEXTSTYLE` writer validates the
    /// requested name against the open drawing before storing the table's
    /// spelling.
    pub(crate) current_text_style: String,
}
impl Default for DraftingExtras {
    fn default() -> Self {
        // AutoCAD's defaults where they are documented: `FILL`, `DRAGMODE`,
        // `HIGHLIGHTNEW`, `TRAYSETTINGS`, `FINDINCLUDE` and `TFRAMES` start ON,
        // the aperture is 10, the isometric plane is Left and the revision-cloud
        // arc length is 15. `QTEXT`/`REGENAUTO`/`ISODRAFT`, the text screen and
        // case-insensitive find start OFF; the Wave 5 `ATTDISP` token starts ON
        // (AutoCAD's default) and the Wave 6 `DWGLOG` token starts OFF. These are
        // session defaults only — nothing here is read from or written to the
        // drawing, and no log file exists. The Wave 8 `ELEV` token starts at 0.0
        // (AutoCAD's default) and the `UCSICON` flag starts OFF.
        Self {
            qtext: false,
            fill: true,
            fs_mode: false,
            tframes: true,
            body_edges: true,
            edge_color: None,
            regenauto: false,
            isodraft: false,
            dragmode: true,
            aperture: 10,
            aperture_explicit: false,
            isoplane: IsoPlane::Left,
            highlightnew: true,
            traysettings: true,
            text_screen: false,
            find_include: true,
            find_match_case: false,
            revcloud_arc_length: 15.0,
            wipeout_frames: WipeoutFrames::On,
            attdisp: crate::AttributeDisplayMode::Normal,
            dwglog: false,
            elev: 0.0,
            ucsicon: false,
            corner_modes: CornerModes::default(),
            lweight_display: true,
            current_color: 256,
            current_transparency: "ByLayer".to_string(),
            current_linetype: "ByLayer".to_string(),
            current_lineweight: "ByLayer".to_string(),
            explode_mode: true,
            current_text_style: "Standard".to_string(),
        }
    }
}
