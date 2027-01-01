#![allow(unused_imports, unused_macros)]
// file-size-exempt: single struct definition cannot be split across files
use super::*;

/// The active user-coordinate-system block on [`CadStatus`].
///
/// Projected from the active viewport's authoritative `work_plane`, the
/// session's current UCS display name and its `UCSICON` visibility flag.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadUcs {
    pub name: String,
    pub origin: [f64; 3],
    pub x_axis: [f64; 3],
    pub y_axis: [f64; 3],
    pub z_axis: [f64; 3],
    pub icon_visible: bool,
    /// Whether the session work-plane grid overlay is shown (`WORKPLANESHOW`).
    /// The UI projects the grid from this same block's plane and the live
    /// camera; the flag never writes the drawing.
    pub work_plane_visible: bool,
}

/// One saved named UCS row (`cad_status.ucsNamed[]`), session-scoped.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadNamedUcsStatus {
    pub name: String,
    pub origin: [f64; 3],
    pub x_axis: [f64; 3],
    pub y_axis: [f64; 3],
    pub z_axis: [f64; 3],
}

/// One runtime command alias row (`cad_status.runtimeAliases[]`), from
/// `ALIASEDIT ADD`. Both fields are the validated stored strings.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadRuntimeAliasStatus {
    /// The stored alias spelling (uppercased by the host).
    pub alias: String,
    /// The canonical selector it resolves to.
    pub command: String,
}

/// The modelled FIND dialog switches (`cad_status.findOptions`).
///
/// Projected from the session's `DraftingExtras`: `FINDMATCH` flips
/// `match_case` and `FINDINCLUDE` flips `include_blocks`. Both commands are
/// session-only toggles; the Find and Replace dialog reads this block for the
/// checked state and sends the toggle command, never mirroring it locally.
/// Additive and omitted without a document (or on an older host).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadFindOptions {
    /// Whether `FIND`/`-FIND` compares case-sensitively (`FINDMATCH`).
    pub match_case: bool,
    /// Whether `FIND`/`-FIND` searches block definitions and loaded xref blocks
    /// (`FINDINCLUDE`).
    pub include_blocks: bool,
}

/// The polar-tracking session tokens (`cad_status.polar`).
///
/// A flat block of the six registry-style variables this build really models, all
/// projected from live session state (never from a persisted preference):
/// `AUTOSNAP` (bit `8` polar tracking, bit `16` object snap tracking), `POLARANG`
/// (the increment), `POLARADDANG` (the additional angles), `POLARMODE` (relative
/// measurement `1`, polar object-snap tracking `2`, additional angles `4`,
/// SHIFT-to-acquire `8`), `POLARDIST` (PolarSnap distance, `0` = `SNAPUNIT`) and
/// `SNAPTYPE` (`0` grid snap, `1` PolarSnap).
///
/// Each write goes through `SETVAR` and the next snapshot echoes the stored value;
/// the chrome never mirrors a local copy. A host that predates the block omits it,
/// and the readers then apply these documented defaults rather than guessing.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadPolarSettings {
    /// The `AUTOSNAP` bitcode (`63` initially).
    pub autosnap: u16,
    /// The `POLARANG` increment in degrees (`90` initially).
    pub increment_degrees: f64,
    /// The stored `POLARADDANG` angles in degrees, in typed order.
    pub additional_angles: Vec<f64>,
    /// The `POLARMODE` bitcode (`0` initially).
    pub mode: u16,
    /// The `POLARDIST` distance (`0` = use the `SNAPUNIT` spacing).
    pub distance: f64,
    /// The `SNAPTYPE` snap style: `0` grid snap, `1` PolarSnap.
    pub snap_type: u8,
}

impl CadPolarSettings {
    /// The documented session defaults, for a status assembled without a session.
    pub fn defaults() -> Self {
        Self {
            autosnap: cad_app::polar::DEFAULT_AUTOSNAP,
            increment_degrees: cad_app::polar::DEFAULT_POLAR_INCREMENT_DEGREES,
            additional_angles: Vec::new(),
            mode: cad_app::polar::DEFAULT_POLARMODE,
            distance: cad_app::polar::DEFAULT_POLAR_DISTANCE,
            snap_type: cad_app::polar::SNAP_TYPE_GRID,
        }
    }
}

/// The session selection-cycling block (`cad_status.selectionCycling`).
///
/// The chrome's status-bar chip and the Drafting Settings page read exactly this
/// block: the stored `SELECTIONCYCLING` value plus the **real** overlap-stack size
/// at the live cursor. Nothing here is a mirrored chrome value — the sysvar is the
/// authority for the value and the host's multi-candidate pick is the authority
/// for the count/index.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadSelectionCycling {
    /// The raw session `SELECTIONCYCLING` value, verbatim (`-2..=2`).
    ///
    /// A negative value is the documented "off, but the setting is stored" state
    /// Ctrl+W produces; it is never normalised, so the chrome can restore the
    /// remembered level.
    pub value: i16,
    /// Whether the display options are on (`value > 0`).
    pub enabled: bool,
    /// The size of the overlap stack at the live cursor, from the **real**
    /// multi-candidate pick.
    ///
    /// `0` means "no overlap stack at the cursor right now" (no hover, or a
    /// single object); `1` means a single object and therefore nothing to cycle;
    /// `2..=` is the real candidate count the badge/list would show. Never a
    /// fabricated count.
    pub candidates: usize,
    /// The zero-based index of the candidate `Shift+Space` last selected, or
    /// `null` when no cycling step is live (no overlap, or the stack was cleared
    /// by a click, `Esc` or a cursor move beyond the pickbox aperture).
    pub index: Option<usize>,
    /// The real candidate labels of the same stack, in pick order (`candidates`
    /// rows). Omitted when the stack is empty/off or the projection cannot be
    /// faithful (a stale ref); never a shortened or invented list.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub candidate_rows: Vec<CadSelectionCycleCandidate>,
}

/// One real row of the selection-cycling candidate list
/// (`cad_status.selectionCycling.candidateRows[]`).
///
/// Projected from the same refs the multi-candidate pick returned: `kind` is
/// the stored entity type key, `layer` the effective layer name, and the
/// optional identity fields distinguish instances/sub-elements.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadSelectionCycleCandidate {
    /// Zero-based position in the candidate stack (`0` is the click top hit).
    pub index: usize,
    /// Stored entity type key (`AcDbLine`, …).
    pub kind: String,
    /// Effective layer name (resolved through the `INSERT` chain).
    pub layer: String,
    /// Stored source handle, omitted when the entity carries none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handle: Option<String>,
    /// Instance path for a block-instance member, omitted for a top-level ref.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instance: Option<String>,
    /// Sub-element key, omitted for a whole entity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sub_element: Option<String>,
}

/// The live polar tracking vector (`cad_status.polarTracking`), or absent.
///
/// Present only while the pending point entry's cursor is inside a tracked angle's
/// acquisition band: the chrome paints the same angle and distance the next click
/// would use. `angleDegrees` is normalised to `[0, 360)` and `distance` is the
/// projected (PolarSnap-quantised, when active) length along that ray.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadPolarTracking {
    /// The acquired tracking angle in degrees, `[0, 360)`.
    pub angle_degrees: f64,
    /// The projected distance along the tracking ray, in drawing units.
    pub distance: f64,
}

/// One modelled system variable (`cad_status.systemVariables[]`).
///
/// Mirrors `cad_app::modelled_system_variable` for the closed
/// `MODELLED_SYSTEM_VARIABLES` set: a live value plus its kind word, or an
/// explicit absent reason when this drawing/session stores no value. `watched`
/// is the session-only `SYSVARMONITOR` membership flag.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadSystemVariableStatus {
    /// The modelled variable name (for example `PDMODE`).
    pub name: String,
    /// The live value string, or `null` when [`Self::absent`] carries the reason.
    pub value: Option<String>,
    /// `integer` | `real` | `boolean` | `point`, or `null` when absent.
    pub kind: Option<String>,
    /// The stable absent reason, or `null` when a value is present.
    pub absent: Option<String>,
    /// Whether the session-only `SYSVARMONITOR` watch set contains this name.
    pub watched: bool,
}

/// The active 2D viewport's visible extent (`cad_status.currentProperties.viewExtent`).
///
/// Projected from the authoritative viewport camera and logical size: the
/// centre is the camera target's world point (`center_z` is its real world Z),
/// and `height`/`width` are the logical pixel extent times the camera's
/// world-units-per-pixel. Absent when there is no document, when the active
/// viewport is not a valid orthographic 2D camera (for example a 3D orbit
/// view), or when any input is non-finite/non-positive — never a fabricated
/// extent.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadViewExtent {
    /// World X of the view centre (the camera target).
    pub center_x: f64,
    /// World Y of the view centre (the camera target).
    pub center_y: f64,
    /// World Z of the view centre (the camera target's real Z).
    pub center_z: f64,
    /// Visible height in world units (`logical_size[1] * world_per_px`).
    pub height: f64,
    /// Visible width in world units (`logical_size[0] * world_per_px`).
    pub width: f64,
}

impl CadViewExtent {
    /// Project a validated 2D camera and the viewport's logical size, or `None`
    /// when any value is non-finite or non-positive (no guessed fallback).
    pub(crate) fn from_camera(
        params: cad_app::Camera2dParams,
        logical_size: [f64; 2],
    ) -> Option<Self> {
        let [center_x, center_y, center_z] = [params.center.x, params.center.y, params.center.z];
        let [logical_width, logical_height] = logical_size;
        let world_per_px = params.world_per_px;
        if !(center_x.is_finite()
            && center_y.is_finite()
            && center_z.is_finite()
            && world_per_px.is_finite()
            && world_per_px > 0.0
            && logical_width.is_finite()
            && logical_height.is_finite()
            && logical_width > 0.0
            && logical_height > 0.0)
        {
            return None;
        }
        let width = logical_width * world_per_px;
        let height = logical_height * world_per_px;
        if !(width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0) {
            return None;
        }
        Some(Self {
            center_x,
            center_y,
            center_z,
            height,
            width,
        })
    }
}

/// The current-property values that new objects inherit while nothing is
/// selected (AutoCAD's Properties palette empty state).
///
/// Only facts this build really stores are present: the session `COLOR`,
/// `CELTYPE`, `CELWEIGHT`, `CETRANSPARENCY` and `TEXTSTYLE` tokens, the session
/// `TEXTSIZE` text height plus the drawing header's `$LTSCALE`
/// (`linetype_scale`, read from the authoritative drawing database) and the
/// drawing's real text-style table rows. The host projects the real value rather
/// than a fabricated default.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadCurrentProperties {
    /// The session current colour ACI: `0` = ByBlock, `1..=255` = indexed
    /// palette, `256` = ByLayer (the documented `COLOR` token domain).
    pub color_aci: i16,
    /// The session `CELTYPE` token: `ByLayer`, `ByBlock`, or a linetype name.
    pub linetype: String,
    /// Every linetype value this drawing accepts (symbols + table entries), so
    /// the Properties palette/Ribbon select never offers an unrepresentable value.
    pub linetype_options: Vec<String>,
    /// The session `CELWEIGHT` token: `ByLayer`, `ByBlock`, `Default`, or a
    /// canonical millimetre string.
    pub lineweight: String,
    /// Every lineweight value the shared create grammar accepts.
    pub lineweight_options: Vec<String>,
    /// The session `CETRANSPARENCY` token: `ByLayer`, `ByBlock`, or a decimal
    /// percent-transparent string `0..=90`.
    pub transparency: String,
    /// Every transparency value the shared create grammar accepts.
    pub transparency_options: Vec<String>,
    /// The drawing-global linetype scale (`$LTSCALE`), from the drawing header.
    /// Always finite and positive: the header setter refuses anything else, and
    /// the `LTSCALE`/`SETVAR LTSCALE` write path is the one setter.
    pub linetype_scale: f64,
    /// The session `TEXTSTYLE` token: the current text style new text objects
    /// resolve (`Standard` until set). Session state only.
    pub text_style: String,
    /// Every real text-style table row name in the open drawing, in the
    /// database's own order. Empty when the drawing stores no style row — never
    /// an invented `Standard` entry.
    pub text_style_options: Vec<String>,
    /// The session `TEXTSIZE` text height (`ToolParameter::TextHeight`), or
    /// absent when the parameter does not hold a finite positive number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_height: Option<f64>,
    /// The active 2D viewport's visible extent (AutoCAD's no-selection View
    /// group), or absent without a document / on an older host / in a 3D view.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_extent: Option<CadViewExtent>,
}

impl CadCurrentProperties {
    /// Attach the projected 2D view extent from the active viewport's camera
    /// parameters and logical pixel size, or leave it absent when the caller
    /// has no valid 2D camera (no document, 3D perspective view, or a
    /// non-finite/non-positive size).
    pub(crate) fn with_view_extent(
        mut self,
        camera: Option<cad_app::Camera2dParams>,
        logical_size: [f64; 2],
    ) -> Self {
        self.view_extent =
            camera.and_then(|params| CadViewExtent::from_camera(params, logical_size));
        self
    }
}

/// The grip display suppression facts of one selection (`cad_status` additive
/// block).
///
/// This is the readable form of the two grip display rules the host enforces:
/// the `GRIPOBJLIMIT` object limit (`limit`, `selected`, `over_limit`) and the
/// locked-layer rule (`lockedSelected`). It is projected only while at least one
/// grip is suppressed; a selection that draws every handle carries no block at
/// all, and an older host omits the key entirely.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadGripSuppression {
    /// The effective `GRIPOBJLIMIT` the decision used (`0` = no limit).
    pub limit: u32,
    /// The number of selected grip-eligible objects the limit counted.
    pub selected: u32,
    /// `true` when the object limit hid **every** grip of the selection.
    pub over_limit: bool,
    /// How many of the counted objects sit on locked layers and therefore lost
    /// their own grips.
    pub locked_selected: u32,
}

/// The `cad_status` snapshot consumed by the frontend.
///
/// The field set is the frozen frontend contract: every key is always present,
/// an unknown value is `null`, and a count is never fabricated. Additive
/// exceptions: [`Self::opened_source`] (ADR-0041 D5, only for a reverse-engineered
/// source), [`Self::make2d_progress`] (while a Make 2D job runs),
/// [`Self::recovery_progress`] (while the recovery writer runs),
/// [`Self::find_options`] (omitted without a document),
/// [`Self::tool_parameters`] (omitted without a session — a live session always
/// publishes the retained Flag set) and [`Self::grip_suppression`] (only while
/// grips are suppressed). `error` is a technical, locale-neutral host string (a
/// command/completion failure, resource or render diagnostic), never a
/// localized UI label. `import_progress` carries the real live open progress
/// (see [`CadImportProgress`]), `selection` the real current selection (see
/// [`CadSelection`]) and `popup` the host's open modal popup (see
/// [`CadPopup`]).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadStatus {
    pub document_label: Option<String>,
    pub entity_count: Option<u64>,
    pub loading: bool,
    /// Live import progress, or `null` when no import is running.
    pub import_progress: Option<CadImportProgress>,
    /// Live open-pipeline progress (ADR-0030 D9), or `null` when no open is
    /// running.
    ///
    /// The carrier overlays its live stage (import → vendor → representations)
    /// onto this field; [`super::super::CadSession::snapshot`] leaves it `None` and never
    /// fabricates a stage. Once ready it is `null` again and
    /// [`Self::open_summary`] keeps the terminal outcome.
    pub open_progress: Option<CadOpenProgress>,
    /// Live scene-painting progress, or `null` when no renderer is attached.
    ///
    /// This is the progressive-page/gate state of the **current** frame. A
    /// `complete` phase means the last presented frame carries the whole current
    /// scene; `paused` means an active pan/zoom gesture intentionally shows only
    /// the first page until the view settles. It is never an import/open stage
    /// (see [`Self::import_progress`]/[`Self::open_progress`]).
    pub scene_load: Option<CadSceneLoad>,
    /// Whether the **current authoritative document** finished its open pipeline
    /// (vendor settled, derived snapshot installed).
    ///
    /// Distinct from [`Self::loading`] (picker/import only): a vendor pass keeps
    /// this `false` while NEW/OPEN stay available. It is `false` without a
    /// document, and a failed/cancelled OPEN never flips it for the document that
    /// was already open.
    pub document_ready: bool,
    /// Terminal summary of the last successful open (label, entities, vendor
    /// outcome and bounded diagnostics), or `null`.
    ///
    /// Retained after readiness so a late-joining consumer reads it from the
    /// status instead of relying on event replay ([`Self::document_ready`] is the
    /// gate, this is the explanation).
    pub open_summary: Option<CadOpenSummary>,
    /// Provenance of the connector that opened the current document (ADR-0041
    /// D5), or **absent**. Present only for a reverse-engineered spec (`dwg`,
    /// `dgn`, `skp`, `rvt`); `canWrite` reports an export direction, and every
    /// other document (no document, native `.ymodel`, public-spec connector,
    /// after New/Close) omits the key so its wire stays byte-identical.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opened_source: Option<OpenedSource>,
    /// The application domain the chrome renders for the current document
    /// (ADR-0053 D2), or `null` without a document. Host truth: the document's
    /// named value, or the conservative derivation (BIM data → `bim`, everything
    /// else → `cad2d`). It is an interface token, not a claim about the import
    /// format; `openedSource` stays the provenance key.
    pub application_domain: Option<String>,
    /// Mechanical document context (`drawing`/`assembly`/`part`); absent without a document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_kind: Option<String>,
    /// Standard paper format of the active drawing sheet (`A4`..`A0` or
    /// `ANSI_A`..`ANSI_E`), recognized from the drawn layer-0 frame; absent
    /// without one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sheet_format: Option<String>,
    /// The document's active project workset (`tables/worksets.json` active
    /// name), or **absent** when the document stores no worksets record (or on
    /// an older host). Additive: the BIM status bar renders the readout only
    /// when this is a present non-empty string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_workset: Option<String>,
    /// The document's stored keynote library (`tables/keynote-library.json`
    /// rows, sorted by key) as `key = text` entries, or **absent** when the
    /// document stores no keynote library (or on an older host). Additive:
    /// the BIM Keynote Library panel lists them from this projection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keynote_library: Option<Vec<String>>,
    /// The document's stored project information
    /// (`tables/project-info.json`, one object with optional `name`,
    /// `number`, `client`, `address`, `status`, `issueDate` and `author`
    /// fields), or **absent** when the document stores no project-information
    /// record (or on an older host). Additive: unset fields are omitted from
    /// the nested object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_info: Option<CadProjectInfoStatus>,
    /// The document's ordered project workset list (`tables/worksets.json`
    /// `worksets`), in the record's own order, or **absent** when the document
    /// stores no worksets record (or on an older host). Additive: the BIM
    /// status bar offers the active-workset selector from this list and keeps
    /// the static active readout when it is missing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worksets: Option<Vec<String>>,
    /// The document's stored view-template names (`tables/view-templates.json`
    /// rows, sorted by name), or **absent** when the document stores no view
    /// templates (or on an older host). Additive: the BIM View Templates panel
    /// lists them from this projection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_templates: Option<Vec<String>>,
    /// The document's stored view-filter names (`tables/view-filters.json`
    /// rows, sorted by name), or **absent** when the document stores no view
    /// filters (or on an older host). Additive: the BIM View Filters panel
    /// lists them from this projection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_filters: Option<Vec<String>>,
    /// The session's active view-filter names (sorted by name, unique), or
    /// **absent** when no view filter is active (or on an older host). Additive:
    /// the BIM View Filters panel highlights the active rows from this
    /// projection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_view_filters: Option<Vec<String>>,
    /// The document's stored global parameters (`tables/global-parameters.json`
    /// rows, sorted by name) as `name = value` entries, or **absent** when the
    /// document stores no global parameters (or on an older host). Additive:
    /// the BIM Global Parameters panel lists them from this projection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_parameters: Option<Vec<String>>,
    /// The document's active design option (`tables/design-options.json`
    /// active name), or **absent** when the document stores no design options
    /// record (or on an older host). Additive: the BIM UI renders the readout
    /// only when this is a present non-empty string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_design_option: Option<String>,
    /// The document's ordered design option list (`tables/design-options.json`
    /// `options`), in the record's own order, or **absent** when the document
    /// stores no design options record (or on an older host). Additive: the
    /// BIM UI offers the option selector from this list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub design_options: Option<Vec<String>>,
    /// The session's 3D **body** visual-style token (`WIREFRAME`/`SHADED`), or
    /// absent without a document; session state only, and the Styles tray highlights it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visual_style: Option<String>,
    /// The session's view detail-level token (`coarse`/`medium`/`fine`, the
    /// default `medium`), or absent when no session/status state exists.
    ///
    /// Session-only and additive: `DETAIL <COARSE|MEDIUM|FINE>` writes it, and
    /// the BIM view bar reads it to highlight the active level. This build
    /// approximates detail level by curve chord-segment density.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail_level: Option<String>,
    /// Canvas anti-aliasing token (`off`/`2x`/`4x`); absent without one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub msaa_mode: Option<String>,
    /// The document's construction-guide style (`tables/guides.json` style
    /// row), or absent without a document. Additive: an older host omits it and
    /// the panel falls back to the documented default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guide_style: Option<CadGuideStyle>,
    /// Whether a shaded 3D body draws its edge overlay (`EDGES`), or absent on
    /// an older host. Session state only; the Styles tray reads it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_edges: Option<bool>,
    /// The session body edge-overlay colour (`EDGECOLOR`), or absent on an older
    /// host. `None` is not serialized; the UI reads an absent value as "body
    /// colour", which is also the reset state.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_edge_color: Option<[u8; 3]>,
    /// The session current-property tokens for the Properties palette's
    /// no-selection state, or absent without a document / on an older host.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_properties: Option<CadCurrentProperties>,
    pub error: Option<String>,
    /// Whether the host can start a **blank** document right now: the host
    /// advertises the NEW capability and no open/import is in flight
    /// ([`cad_host::HostCore::loading`]).
    ///
    /// A new drawing needs no source file, so this is deliberately independent
    /// of [`Self::document_label`]: `true` in an empty session, unlike
    /// [`Self::can_save`]/[`Self::can_plot`], which need an authoritative
    /// document. It is a capability+state projection, never a guess.
    pub can_new: bool,
    pub can_open: bool,
    /// Whether the host can save the **current** document right now: the host
    /// advertises the SAVE capability, an authoritative document exists, no
    /// open/import is in flight and no save/plot target chooser is pending
    /// ([`cad_host::HostCore::save_pending`]).
    ///
    /// A capability+state projection: a host without a save dialog reports
    /// `false` even with a document open, and the flag drops while a save or
    /// plot gesture is still awaiting its target, so the command is never
    /// advertised as available twice concurrently.
    pub can_save: bool,
    /// Whether the host can plot the **current** document right now: the host
    /// advertises the PLOT capability with the same document/loading/pending
    /// rules as [`Self::can_save`] (the host serialises both through one
    /// pending-save slot).
    ///
    /// A capability+state projection, never derived from the file extension or
    /// from a UI guess about the format.
    pub can_plot: bool,
    pub can_fit: bool,
    pub backend: Option<String>,
    pub adapter: Option<String>,
    pub camera: Option<CadCamera>,
    /// The current selection; always present, never `null`.
    pub selection: CadSelection,
    /// Stable identity of the current selection: sorted selected refs
    /// (`entity:instance-path[#sub-element]`), or **absent** when nothing is
    /// selected.
    ///
    /// Additive and optional: the Quick Properties automatic-display state
    /// keys a manual dismissal on this identity, so editing a selected
    /// object's properties never looks like a new selection. Older hosts omit
    /// the field and the chrome falls back to the selection rows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selection_key: Option<String>,
    /// One tab per **paper-space** layout, in the authoritative descriptor
    /// order; always present, never `null`. The synthetic `LayoutId(0)` "Model"
    /// descriptor is excluded because model space is its own tab.
    pub layouts: Vec<CadLayoutTab>,
    /// The session's real active drawing space (model or one paper layout).
    pub active_space: CadActiveSpace,
    /// Current paper-layout viewport state; absent without a live paper viewport.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewport: Option<CadStatusViewport>,
    /// Drawing-header `$MAXACTVP` (default 64, range 1..=256); absent without a document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_active_viewports: Option<u32>,
    /// The editable BOM rows of the active drawing sheet, or `null` when the
    /// document has no inserted BOM.
    pub drawing_bom: Option<CadDrawingBom>,
    /// Document-level drawing revision rows in label order; always present, empty when none.
    pub revisions: Vec<CadRevisionStatus>,
    pub pending_prompt: Option<super::super::api_prompt::CadPendingPrompt>,
    /// One row per authoritative external reference (XREF), in the drawing's
    /// stable reference-name (`BTreeMap`) order; always present, never `null`.
    /// Empty when there is no document or the drawing declares no xrefs. A
    /// reference that could not be loaded stays visible with its real status
    /// and reason instead of being dropped.
    pub references: Vec<CadReferenceStatus>,
    /// One row per authoritative block definition; always present, never `null`.
    pub blocks: Vec<CadBlockStatus>,
    /// One row per document weldment profile (`tables/weldment-profiles.json`),
    /// in catalog insertion order; omitted when empty (older hosts omit it),
    /// which the chrome reads as an empty list. Additive status read only.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub weld_profiles: Vec<CadWeldProfileStatus>,
    /// The drawing's block-attribute read model (definitions per block plus the
    /// selected `INSERT`'s values), or **absent** without a document.
    ///
    /// Additive optional block for the Block Attribute Manager and the Enhanced
    /// Attribute Editor: `blocks[]` lists every block definition that owns an
    /// `ATTDEF` with its real fields and reference counts, and `selectedInsert`
    /// (itself omitted when the selection is not exactly one direct top-level
    /// `INSERT`) carries that reference's stored values with the prompt and
    /// flags resolved from the matching definition. When that reference has
    /// projected read-only dynamic-block parameter values, `selectedInsert`
    /// also carries them as `dynamicParameters[]` (omitted when empty, so an
    /// ordinary reference's wire is unchanged). Nothing is fabricated: an
    /// unnamed block reports `name: null`, a stale value reports `prompt: null`,
    /// and the block that carries no attributes is simply absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_attributes: Option<CadBlockAttributes>,
    /// The stored state of the **one** selected hatch (`HATCHEDIT`'s dialog
    /// seed values), or **absent**.
    ///
    /// Additive optional block, serialized only when the selection is exactly
    /// one directly addressable `HATCH` in model space or a paper layout, so
    /// every other status is byte-identical to an older host's. Every field is a
    /// copy of real database state (see [`CadHatchEdit`]): the fill variant, the
    /// pattern name/angle(degrees)/scale, the pattern type and island style in
    /// their `HATCHEDIT` token spelling, the stored colour (with the canonical ACI
    /// index when the sRGB triple has one) and opacity, the gradient block, the
    /// stored loop count and the association flag — `true` when the hatch
    /// carries a recorded boundary association (record only: boundary edits do
    /// not update the hatch automatically).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hatch_edit: Option<CadHatchEdit>,
    /// One row per **session-only** entity group; always present, never `null`.
    pub groups: Vec<CadGroupStatus>,
    /// One row per document named view (`tables/views.json`), in table order;
    /// always present, never `null`.
    pub views: Vec<CadViewStatus>,
    /// One row per imported source view/sheet/viewport
    /// (`tables/source-views.json`), in source-id order; always present, never
    /// `null`. A 3D camera row links to a named view (`restore`); a
    /// plan/section/drafting row may carry a derived 2D camera (`hasView`,
    /// applied through `VIEWSOURCE`).
    pub source_surfaces: Vec<CadSourceSurfaceStatus>,
    /// One row per native `level` BIM element, sorted by elevation then name;
    /// always present, never `null`. The BIM level manager reads this block.
    pub levels: Vec<CadLevelStatus>,
    /// One row per document `assembly` BIM element (`ASSEMBLY` markers), in
    /// ascending `EntityId` order; always present, never `null`. Empty without
    /// a document or when the document stores no assembly. Additive read-only
    /// projection (see [`CadAssemblyStatus`]).
    pub assemblies: Vec<CadAssemblyStatus>,
    /// One row per BIM family grouped from the `type:` definitions carrying a
    /// `Family/Name` property; always present, never `null`. Families sort by
    /// `(name, source)` and types by `(name, id)`.
    pub bim_families: Vec<CadBimFamilyStatus>,
    /// One row per raster `IMAGE` entity in any space; always present, never `null`.
    pub images: Vec<CadImageStatus>,
    /// The active draw/measurement tool, or `null` when no capture is active.
    pub tool: Option<CadTool>,
    /// The session-scoped **Flag** tool parameters (`cad_status.toolParameters`),
    /// projected from the authoritative session parameter store, or **absent**
    /// when the status is assembled without a session (probe/unsupported).
    ///
    /// A live session always publishes the full retained flag set: `alignScale`,
    /// `arrayRotateItems`, `hatchDouble`, `breakFirstPoint`, `divideUseBlock`,
    /// `divideAlignBlock` and `interfereCreate`, each the real stored value (its
    /// documented default before any write; NEW/CLOSE reset them). The transient
    /// dynamic-input lock keys are not part of this block, and numeric
    /// parameters stay on `tool.params` while their capture is active.
    /// `interfereCreate` is the first command-scoped consumer: INTERFERE has no
    /// capture, so `tool` is `None` while the switch matters and the status-bar
    /// control reads this projection instead of a local mirror.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_parameters: Option<CadToolParameters>,
    /// Whether idle pointer movement previews (tints) the entity under the
    /// cursor. Session/display state only; defaults to `true`, matching
    /// AutoCAD's `SELECTIONPREVIEW` initial `3` (on when no command is active),
    /// and can be turned off with `HOVERPREVIEW`.
    pub hover_preview: bool,
    /// Whether object snapping is active in this session (ADR 0014 A.4).
    ///
    /// Session/display state only; defaults to `true` and can be flipped with
    /// the `OSNAP` selector (F3). It is independent of the persisted
    /// `view.overlays.snapHints` preference, which only gates the hint overlay.
    pub snap_enabled: bool,
    /// The session object-snap **mode bitcode** (`OSMODE`), always present.
    ///
    /// Session/display state only; the AutoCAD 2024 initial value is `4133`
    /// (endpoint 1, center 4, intersection 32 and the unmodelled extension bit
    /// 4096). The six bits the snap engine models are endpoint 1, midpoint 2,
    /// center 4, quadrant 16, intersection 32 and perpendicular 128; the other
    /// bits are stored and preserved verbatim but take no part in filtering.
    /// Written with `SETVAR OSMODE <n>`; independent of [`Self::snap_enabled`].
    pub osnap_mode: u16,
    /// The Quick Properties mode (`QPMODE`), always present, mirrored from the
    /// persisted `qpMode` preference (initial value `-1`, off but retained).
    /// `1` auto-shows for all objects; `2` (CUI-supported object types) is
    /// stored but does not auto-show because this build has no CUI object list.
    /// Written with `SETVAR QPMODE <n>`.
    pub qp_mode: i16,
    /// The Quick Properties location mode (`QPLOCATION`), always present,
    /// mirrored from the persisted `qpLocation` preference: `0` =
    /// cursor-dependent (initial value), `1` = static. Written with
    /// `SETVAR QPLOCATION <n>`; the chrome moves the palette with the pointer
    /// for `0` and uses the fixed default placement for `1`.
    pub qp_location: u8,
    /// The session selection-cycling block (`SELECTIONCYCLING` and the live
    /// overlap stack), or `null` when the host reports no session.
    ///
    /// Additive optional projection: the status-bar chip and the Drafting
    /// Settings Selection Cycling page read it. The value is the sysvar the
    /// `SETVAR`/Ctrl+W writes store; `candidates`/`index` come from the host's
    /// **real** multi-candidate pick and are `0`/`null` when nothing overlaps.
    /// Absent on a probe/unsupported snapshot (no session), exactly like the
    /// other additive session blocks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selection_cycling: Option<CadSelectionCycling>,
    /// Whether the display grid overlay is enabled for this session (`GRID`,
    /// F7).
    ///
    /// Session/display state only; defaults to `true` and can be flipped with the
    /// `GRID` selector (F7). The grid itself is drawn only when this switch and
    /// the persisted `view.overlays.grid` preference are both on, so this flag
    /// alone does not mean the grid is visible. This is the **display** grid
    /// only; grid snap is [`Self::snap_grid_enabled`].
    pub grid_enabled: bool,
    /// Whether **grid snap** is enabled for this session (`SNAP`, F9).
    ///
    /// Session/display state only; defaults to `false` (AutoCAD's initial `SNAP`
    /// off) and can be flipped with the `SNAP` selector (F9). While on, a captured
    /// point is quantised to the nearest multiple of [`Self::snap_spacing`] in X
    /// and Y (never Z), before the `ORTHO` constraint. It never changes the drawing
    /// database, history or a persisted preference, and it is not object snap.
    pub snap_grid_enabled: bool,
    /// The session grid-snap spacing in drawing units (`SNAPUNIT`).
    ///
    /// Always a finite, strictly positive number: the session setter refuses
    /// anything else explicitly, so this field never carries `0`/`NaN`. The
    /// default is `cad_app::DEFAULT_SNAP_SPACING` (10.0 drawing units — this
    /// build's declared choice, since AutoCAD's initial value comes from the
    /// template). Session sysvar state only, set with `SNAPUNIT <value>`.
    pub snap_spacing: f64,
    /// Whether the `ORTHO` drafting constraint is enabled for this session
    /// (`ORTHO`, F8).
    ///
    /// Session/display state only; defaults to `false` (AutoCAD's initial `ORTHO`
    /// off) and can be flipped with the `ORTHO` selector (F8). While on, the next
    /// point entry of a drawing or measurement capture is constrained to a
    /// horizontal or vertical direction from the tool's previous point. It never
    /// changes the drawing database, history or a persisted preference, and it is
    /// **not** grid snap (`SNAP`/F9 is the separate [`Self::snap_grid_enabled`]).
    pub ortho_enabled: bool,
    /// The polar-tracking session tokens (`AUTOSNAP`, `POLARANG`, `POLARADDANG`,
    /// `POLARMODE`, `POLARDIST`, `SNAPTYPE`), always present.
    ///
    /// Session state only: every field is a registry-style variable that is never
    /// written into the document. `AUTOSNAP` bit `8` is the polar switch (F10) and
    /// is mutually exclusive with [`Self::ortho_enabled`]; bit `16` (object snap
    /// tracking) is stored but not implemented by this build. The Drafting Settings
    /// Polar page and the status-bar switch read this block and write through
    /// `SETVAR`.
    pub polar: CadPolarSettings,
    /// The live polar tracking vector, or absent while nothing is acquired.
    ///
    /// Additive optional projection: the near-cursor overlay paints it, and an
    /// absent value means "no tracking vector" — never a fabricated angle. An older
    /// host omits it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub polar_tracking: Option<CadPolarTracking>,
    /// AutoCAD `DYNMODE` (`interaction.dynMode`, default `3`): which halves of
    /// the near-cursor dynamic input the shell paints. `0` off, `1` pointer
    /// input (coordinate tooltips), `2` dimensional input (distance/angle
    /// tooltips), `3` both. Dynamic prompts are the separate
    /// [`Self::dynamic_prompt`] switch, not mode `2`.
    pub dyn_mode: u8,
    /// AutoCAD `DYNPROMPT` (`interaction.dynamicPrompt`, default `true`):
    /// whether the near-cursor prompt text is shown while dynamic input is on.
    /// It is independent of [`Self::dyn_mode`]'s pointer and dimensional halves.
    pub dynamic_prompt: bool,
    /// AutoCAD `DYNPIVIS` (`interaction.dynPiVis`, default `1`): `0` only while
    /// typing at a point prompt, `1` automatically at a point prompt, `2`
    /// always. The overlay gates pointer input display on it.
    pub dyn_pi_vis: u8,
    /// AutoCAD `DYNPICOORDS` (`interaction.dynPiCoords`, default `0`): `0`
    /// relative, `1` absolute coordinates for the second/next pointer point.
    pub dyn_pi_coords: u8,
    /// AutoCAD `DYNPIFORMAT` (`interaction.dynPiFormat`, default `0`): `0`
    /// polar, `1` Cartesian for the second/next pointer point.
    pub dyn_pi_format: u8,
    /// AutoCAD `DYNDIGRIP` (`interaction.dynDigrip`, default `31`): dynamic
    /// dimension bitcode for grip stretching (stored; no grip consumer yet).
    pub dyn_digrip: u8,
    /// AutoCAD `DYNDIVIS` (`interaction.dynDiVis`, default `1`): how many
    /// dynamic dimensions are shown for grip stretching (stored).
    pub dyn_di_vis: u8,
    /// AutoCAD `DYNTOOLTIPS` (`interaction.dynTooltips`, default `1`): tooltip
    /// appearance scope (stored).
    pub dyn_tooltips: u8,
    /// AutoCAD `DYNINFOTIPS` (`interaction.dynInfoTips`, default `1`): Shift/Ctrl
    /// grip tips (stored).
    pub dyn_info_tips: u8,
    /// The near-cursor dynamic-input value fields, their base point and the live
    /// constraint-free delta ([`CadDynamicInput`]); omitted while no drawing
    /// capture is active.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_input: Option<CadDynamicInput>,
    /// Whether the session text screen is open (`TEXTSCR` / `GRAPHSCR`).
    ///
    /// Session/display state only, projected from the session's own
    /// `drafting_extras` token. `true` means a carrier whose chrome hosts the
    /// text-screen surface shows this session's command history over the
    /// drawing; `false` (the default) means the drawing is shown. It never
    /// changes the document, history or a persisted preference.
    #[serde(rename = "textScreen")]
    pub text_screen: bool,
    /// Whether the status-bar tray is shown (`TRAYSETTINGS`, default `true`).
    ///
    /// Session/display state only, projected from the session's own
    /// `drafting_extras` token. A carrier's chrome hides its status-bar tray
    /// (the icon/notification cluster) while this is `false`, and the Tray
    /// Settings surface toggles the very same flag. It never changes the
    /// document, history or a persisted preference.
    #[serde(rename = "traySettings")]
    pub tray_settings: bool,
    /// The modelled FIND dialog switches (`FINDMATCH` case sensitivity and
    /// `FINDINCLUDE` block/xref search), omitted without a document.
    ///
    /// Additive optional projection: `CadSession::snapshot` fills it from the
    /// session's `DraftingExtras` when a drawing is open; older hosts omit it
    /// and the Find and Replace dialog disables the two switches instead of
    /// guessing their state.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub find_options: Option<CadFindOptions>,
    /// Whether the session's PBR environment lighting is **image-based** (`IBL`).
    ///
    /// Session/display state only; the procedural-IBL render lane reads the same
    /// token (`cad_app::PbrEnvironment::is_image_based`). Defaults to `true`
    /// (image-based lighting is the shader's normal path); `IBL OFF` (or the
    /// `LEGACY`/`0` spelling) reports `false` and falls back to the single
    /// dominant light. It never changes the drawing, history or a preference.
    #[serde(rename = "iblEnabled")]
    pub ibl_enabled: bool,
    /// The best current object-snap candidate's stable kind string (ADR 0014
    /// A.7), or `null`.
    ///
    /// One of the real `cad_measure::SnapKind` keys (`"endpoint"`,
    /// `"midpoint"`, `"center"`, `"quadrant"`, `"perpendicular"`,
    /// `"intersection"`), derived from the same cached hint resolution the snap
    /// overlay uses. Present only while a point prompt is active and a
    /// candidate is in tolerance; `null` otherwise (no candidate, no prompt, or
    /// snapping disabled). A `null` is never a swallowed error: a resolution
    /// failure leaves this `null` and surfaces through [`CadStatus::error`].
    pub snap_kind: Option<String>,
    /// Whether the host is currently drawing its **own pointer crosshair** over
    /// the CAD partition: a 2D view with a pointer position on the surface.
    ///
    /// The frontend hides the system cursor over the CAD partition exactly when
    /// this is `true`, so the system arrow never sits on top of the drawn
    /// crosshair — and, just as important, a **3D view keeps the system arrow**
    /// (the crosshair is 2D-only, so blanking it there would leave no pointer at
    /// all). Derived from the host's single cursor source
    /// (`HostCore::cursor_world`), the same derivation fed to the renderer
    /// transient, never from a guess about the view mode.
    pub crosshair: bool,
    /// The cursor's position in **world (drawing) coordinates**, or `null`.
    ///
    /// Wire shape: `cursorWorld: [x, y, z] | null`, always present. It is the
    /// very same [`cad_app::Point3`] the renderer draws the crosshair from —
    /// `HostCore::cursor_world`, the single host cursor source that is also fed to
    /// `RenderSessionHandle::set_cursor_transient` and is only non-`None` for a
    /// valid 2D view with a pointer on the surface — never a re-derived pointer
    /// guess, so the readout can never disagree with the drawn crosshair.
    ///
    /// `null` means "no reliable world coordinate" (a 3D view, a pointer outside
    /// the surface, or no session at all). It is **not** the origin: a session
    /// without a cursor must render an em dash, never `0, 0, 0`.
    pub cursor_world: Option<[f64; 3]>,
    /// Count of verified successful authoritative document transitions caused by
    /// an import. It is **not** a parsed-entity count and must not be read as
    /// proof that no reparse happened.
    pub import_count: u64,
    pub frame_count: u64,
    /// Typed command-window echo, oldest first; always present, never `null`.
    ///
    /// Bounded to [`cad_host::COMMAND_LOG_CAPACITY`] (200) with the oldest entry
    /// dropped. Cleared when the authoritative document is replaced (open or
    /// new), so a log from another drawing can never be shown. Observational
    /// only; no entry feeds an input path, and no entry carries human-readable
    /// message text.
    pub command_log: Vec<CadCommandLogEntry>,
    /// The open modal popup (ADR-0021 D1/D2), or `null` while none is open.
    ///
    /// Additive wire field: every other key is unchanged. The host projects its
    /// own live popup state here (see `cad_ui_core::shell::projected_popup`), so
    /// the main UI can reflect/test the real state instead of inferring it.
    pub popup: Option<CadPopup>,
    /// Grip display suppression for the current selection, or **absent** when
    /// every selected object draws its grips.
    ///
    /// Additive optional block: older hosts omit it, and a selection with no
    /// suppressed grip is absent rather than a fabricated zero object. It
    /// projects the host's `GRIPOBJLIMIT`/locked-layer rules (see
    /// [`cad_host::HostCore::grip_suppression`]), never a second rule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grip_suppression: Option<CadGripSuppression>,
    /// The effective grip square size (`GRIPSIZE`, see [`CadGripSize`]), or
    /// **absent** on a carrier without a settings surface.
    ///
    /// Additive optional block: older hosts omit it. It exists so a chrome-side
    /// reader sizes itself from the **same** number the renderer and the host
    /// press path use (the Options row is seeded from `cad_settings`, which
    /// always carries the value), never from a guess.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grip_size: Option<CadGripSize>,
    /// The live **grip session** — a hot handle and its mode — or **absent** when
    /// no handle is hot.
    ///
    /// Additive optional block: older hosts omit it, and every idle moment omits
    /// it rather than reporting a fabricated `stretch` on nothing. It is the
    /// projection of the host's own session state
    /// ([`cad_host::HostCore::grip_session`] over
    /// `cad_app::grips::GripSession`), so the chrome can show *which* mode is
    /// active and which modes this build can really commit
    /// (`availableModes`) instead of guessing — and a menu cannot offer a mode
    /// whose commit only exists as a refusal.
    ///
    /// `Space`/`Enter` cycle the mode and the first `Esc` ends the session; both
    /// are the host's, keyed off this block's presence. A `dom-canvas` carrier
    /// never opens a session and therefore always omits the block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grip_session: Option<CadGripSession>,
    /// Whether a **grip drag** is armed right now
    /// ([`cad_host::HostCore::grip_drag_active`]).
    ///
    /// Additive wire field (never `null`, always a real boolean): the host is the
    /// only authority for the gesture, and the chrome needs it because the drag
    /// writes nothing until the release — Escape must reach the host as `CANCEL`
    /// to drop it. Without this flag the UI's Escape gate (which only knew about
    /// an active **tool**) left the drag un-cancellable from the keyboard.
    ///
    /// It is **not** an active tool: [`Self::tool`] stays `null` during a drag,
    /// so every tool-only affordance (Enter/`CONFIRM`, the tool prompt) keeps
    /// behaving exactly as before. `dom-canvas` carriers never arm a grip drag
    /// and therefore always report `false` (ADR 0024: no grip path there).
    pub grip_drag: bool,
    /// The session's **in-process clipboard** size (`cad_status.clipboard`), or
    /// **absent** on a carrier with no session (probe/unsupported status).
    ///
    /// Additive optional block: older hosts omit it and the paste rows then stay
    /// enabled for the host to accept or refuse, never guessing an empty
    /// clipboard. A live session always publishes the real count (`0` when
    /// nothing was copied), so the drawing-area shortcut menu can disable the
    /// three paste rows with the catalog's `draw.error.clipboard_empty` reason
    /// while the clipboard is empty. It is the session's own clipboard length
    /// projection (`cad_app::SessionState::clipboard_len`), never the OS
    /// clipboard, and replacing the document clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clipboard: Option<CadClipboard>,
    /// The session's saved named layer states (`cad_status.layerStates`), or
    /// **absent** on a carrier with no session (probe/unsupported status).
    ///
    /// Additive optional block: older hosts omit it, which the chrome reads as
    /// "not published" and leaves the manager to its typed `cad_layer_states`
    /// read. A live session always publishes the summary in save order —
    /// an empty store is a real `states: []` with the store's `capacity` (32),
    /// never an omitted block — and replacing the document rebuilds the
    /// session so the block starts from the new drawing's own header seed.
    /// Names, descriptions, layer counts and restore masks are the store's
    /// values; the block carries no current-state name because the store does
    /// not track one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layer_states: Option<CadLayerStates>,
    /// The host's performance metrics (see [`CadPerformance`]), or `null`.
    ///
    /// Additive optional block: every other key is unchanged. `None` means the
    /// host published no metrics — an older host, or a carrier without a
    /// sampler — and is **never** a fabricated zero. The consumer renders an em
    /// dash for each absent metric instead of inventing a measurement.
    pub performance: Option<CadPerformance>,
    /// The host's UI theme (`"dark"` | `"light"`), always present.
    ///
    /// This is the persisted host preference
    /// ([`cad_host::CadSettingKey::Theme`]) projected verbatim, never a UI-side
    /// default: applying a theme also sets the model/paper canvas backgrounds,
    /// so the chrome and the canvas cannot disagree.
    pub theme: String,
    /// The current view orientation (see [`CadViewOrientation`]), or `null`.
    ///
    /// Host truth from the authoritative viewport camera. `null` means "no
    /// authoritative camera or a non-finite basis" (no document, or a camera the
    /// host would not render) — never a fabricated orientation.
    pub view: Option<CadViewOrientation>,
    /// The active 2D plan view's cut plane, or **absent** when no cut is set.
    ///
    /// Additive optional block (view state, never document geometry). The BIM
    /// View Control Bar reads it and sends `VIEWRANGE CUT <height>` / `OFF`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_range: Option<CadViewRange>,
    /// The active user-coordinate system (origin, orthonormal axes, display name
    /// and icon visibility), or **absent** without a document/viewport or when
    /// the plane basis is not finite.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ucs: Option<CadUcs>,
    /// The session-scoped named UCS table, omitted when empty.
    ///
    /// Additive optional projection for the UCS Manager; each row carries the
    /// stored name and its world-space origin/axes.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ucs_named: Vec<CadNamedUcsStatus>,
    /// The durable runtime command aliases (`ALIASEDIT ADD`), omitted when empty.
    ///
    /// Additive optional projection for the Alias Editor; the rows are the
    /// validated live session set persisted by the host preference, never the
    /// shipped alias table.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub runtime_aliases: Vec<CadRuntimeAliasStatus>,
    /// The closed set of modelled system variables, omitted without a drawing.
    ///
    /// Additive optional projection for the System Variables dialog: each row is
    /// the live `modelled_system_variable` answer plus the session watch flag.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub system_variables: Vec<CadSystemVariableStatus>,
    /// The selected TABLE's style snapshot, omitted when no single table is
    /// selected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table_style: Option<CadTableStyleStatus>,
    /// The table cell the user is currently pointing at, or **absent**.
    ///
    /// Additive optional block: a 1-based `(row, col)` on one table entity, as
    /// resolved by the host's click. The contextual Table tab turns its
    /// cell-addressed rows into real commands from it; with the block absent
    /// every such row keeps its explicit pending sentence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table_cell: Option<CadTableCellStatus>,
    /// The document's stored `UNITS` readout settings, or **absent**.
    ///
    /// Additive optional block: no document and older hosts omit it, and the
    /// readouts then keep their legacy fixed format. When present it is the
    /// document header's own values (declared `length_unit`, `length_format`/
    /// `length_precision`, angle format/precision/base/direction), never a
    /// UI-side default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub units: Option<CadUnits>,
    /// The document's stored summary metadata (`DWGPROPS` title/author/… plus
    /// custom properties). Additive and omitted when empty, so documents with no
    /// metadata keep the byte-identical pre-metadata status wire.
    #[serde(skip_serializing_if = "CadDocumentProperties::is_empty")]
    pub document_properties: CadDocumentProperties,
    /// The current `DIMSTYLE` name, or **absent** without a document.
    ///
    /// Additive optional key: `DIMSTYLE SET`/`NEW`/`RENAME` write the session's
    /// current dimension style, and the dimension creation path resolves through
    /// it. Older hosts omit it, which the chrome treats as "unchanged".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dim_style: Option<String>,
    /// The drawing's stored `DIMSTYLE` table rows, omitted when empty.
    ///
    /// Additive optional projection for the Dimension Style Manager: each row
    /// carries the common display variables and whether the session's current
    /// style resolves to it. Older hosts omit it, which the chrome treats as an
    /// empty list (never an invented `Standard` row).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub dim_styles: Vec<CadDimStyleStatus>,
    /// The drawing's stored `MLEADERSTYLE` table rows, omitted when empty.
    ///
    /// Additive optional projection for the Multileader Style Manager; the
    /// current row is flagged from the session's current multileader style.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub mleader_styles: Vec<CadMLeaderStyleStatus>,
    /// The drawing's stored text-style rows, omitted when empty.
    ///
    /// Additive optional projection for the Text Style Manager: one row per
    /// `cad_db::Style` with its stored font resource keys.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub text_styles: Vec<CadTextStyleStatus>,
    /// The host's real font report (`cad_fonts` shape), additive; absent on an
    /// older host, which leaves the dialog's font fields free-text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fonts: Option<super::super::CadFonts>,
    /// The drawing's stored annotation scales (`ACAD_SCALELIST`), omitted when
    /// empty.
    ///
    /// Additive optional projection for the Scale List dialog; each row copies
    /// the stored name, raw ratio and database-resolved factor.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub scales: Vec<CadScaleStatus>,
    /// The drawing's active `CANNOSCALE` header value, omitted when unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_scale: Option<CadActiveScaleStatus>,
    /// The session-only `MLSTYLE` store rows, omitted when empty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub multiline_styles: Vec<CadMultilineStyleStatus>,
    /// The host's real navigation/ViewCube switches (see [`CadNavigation`]);
    /// always present, never `null`.
    pub navigation: CadNavigation,
    /// The additive user-profile UI preference projection (Quick Properties
    /// quadrant, distance, auto-collapse and minimum rows); absent on an older
    /// host.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ui_config: Option<CadUiConfig>,
    /// Screen-normalized constraint anchors (empty omitted).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub constraint_glyphs: Vec<CadConstraintGlyph>,
    /// Persisted/session relation count (0 omitted).
    #[serde(skip_serializing_if = "is_zero")]
    pub constraint_count: usize,
    /// Live `MAKE2D` progress, or **absent** when no job is running.
    ///
    /// Additive wire block: a background job, so `None` (no job) is not
    /// serialized; a present block carries the worker's own counts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub make2d_progress: Option<CadMake2DProgress>,
    /// Live `POINTCLOUDATTACH` progress, or **absent** when no job is current.
    ///
    /// Additive wire block: the decode has no measured total, so `done`/`total`
    /// stay `0` (indeterminate), never a fabricated percentage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub point_cloud_attach_progress: Option<CadPointCloudAttachProgress>,
    /// Live background recovery-snapshot progress, or **absent** when idle.
    ///
    /// Additive: the writer runs on a worker while a document is dirty. The
    /// block is present only while it runs; success/failure/cancellation are
    /// terminal status lines, not a fake `done==total` progress block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery_progress: Option<crate::session::CadRecoveryProgress>,
}
