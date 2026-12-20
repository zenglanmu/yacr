use super::*;

/// The grip square size in **logical pixels** (`view.grip.size`, `GRIPSIZE`),
/// as fed to the marker overlay.
///
/// A newtype rather than a plain `u32` so [`OverlayInputs`] can keep its derived
/// `Default` and still mean the documented initial size `5` instead of `0`: a
/// `0` here is read as "no drawable size at all", never as the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GripSizeDip(u32);

impl GripSizeDip {
    /// A grip square `pixels` logical pixels wide.
    #[must_use]
    pub const fn new(pixels: u32) -> Self {
        Self(pixels)
    }

    /// The configured size in logical pixels.
    #[must_use]
    pub const fn pixels(self) -> u32 {
        self.0
    }
}

impl Default for GripSizeDip {
    fn default() -> Self {
        Self(crate::grips::GRIP_SIZE_DEFAULT)
    }
}

/// `draw_order` of the first tool-preview batch.
///
/// Above the selection highlight (`HIGHLIGHT_DRAW_ORDER`, `900_000`), so the
/// live tool feedback is never hidden by markup while the user is drawing.
pub const PREVIEW_DRAW_ORDER: i64 = 2_000_000;

/// `draw_order` of the world-space axes and grid reference overlays.
///
/// Below the selection highlight (`HIGHLIGHT_DRAW_ORDER`, `900_000`) so a
/// selection always reads above the reference grid, and above the base drawing
/// (`0`).
pub const AXES_GRID_DRAW_ORDER: i64 = 800_000;

/// Safety cap on the total number of grid line segments across the minor and
/// major reference batches.
///
/// The nice-step chooser targets roughly 30–60 minor divisions per axis, but a
/// pathological extent could still ask for far more. The generator samples each
/// level down to its per-axis cap so the overlay batches stay bounded; this is a
/// guard, not the normal spacing. Segments = `2 axes × (minor + major)`.
pub const GRID_MAX_LINES: usize = 400;

/// Per-axis safety caps for the two grid levels, sized so the two levels
/// together cannot exceed [`GRID_MAX_LINES`]: `2 × (160 + 40) = 400`.
pub const GRID_MAX_MINOR_PER_AXIS: usize = 160;
pub const GRID_MAX_MAJOR_PER_AXIS: usize = 40;

/// Number of minor intervals between two major grid lines (AutoCAD `GRIDMAJOR`
/// initial value).
///
/// `5` means one major line every five minor intervals, i.e. **four** minor
/// lines between two major lines — the lined model-space grid AutoCAD shows with
/// its default `GRIDMAJOR`. `1` would make every line major.
pub const GRID_MAJOR_INTERVAL: u32 = 5;

/// Colour of the world X/Y axes.
pub const AXES_COLOR: [f32; 3] = [0.65, 0.67, 0.72];
/// Colour of a **minor** reference grid line.
///
/// Deliberately much fainter than the major lines, the axes and the drawing
/// geometry: AutoCAD's grid is a background aid, and its minor lines are the
/// faintest of the three separately coloured grid elements. The renderer draws
/// all SDF lines at one device-pixel of ink (lineweight is not rasterized), so
/// the minor/major "one level thinner" look is carried by this brightness step.
pub const GRID_COLOR: [f32; 3] = [0.06, 0.067, 0.08];
/// Colour of a **major** reference grid line: the brighter line every
/// [`GRID_MAJOR_INTERVAL`] minor intervals. Still clearly dimmer than
/// [`AXES_COLOR`] and than normal drawing geometry.
pub const GRID_MAJOR_COLOR: [f32; 3] = [0.14, 0.15, 0.18];

/// Default half-extent of a point marker cross, in world units.
///
/// Markers are a screen affordance; without a camera this is a fixed world size
/// the host can override through [`PreviewOptions::marker_size`]. It is drawn
/// as two axis-aligned segments of length `2 * marker_size` per point.
pub const DEFAULT_PREVIEW_MARKER_SIZE: f64 = 0.5;

/// Half-extent, in **logical pixels**, of an object-snap marker glyph.
///
/// A snap marker is a fixed **screen** affordance: its shape (square, triangle,
/// circle, diamond, perpendicular, diagonal X — see `push_snap_hint`) must read
/// the same at any zoom. The glyph spans twice this value (**18** logical px).
///
/// The size is deliberately the **dominant** shape at the snap point: the pickbox
/// is only `2 × TolerancePolicy::pickbox_logical_pixels` = **6** logical px across
/// at the default 3 (it marks what a click can hit, so it tracks the configured
/// `view.pickbox.sizePixels`), giving a **3 : 1** marker-to-pickbox ratio — the
/// same order as AutoCAD, where the osnap marker reads as the large glyph and the
/// pickbox is a small square inside it. A user who enlarges the pickbox shrinks
/// that ratio, exactly as AutoCAD's own two options do.
///
/// At the previous 10 px the marker and the pickbox were the same order of size
/// and a reader could not tell the snap type from the frame.
///
/// The world-space half-extent handed to the overlay is this pixel size times the
/// current view scale (see [`PreviewOptions::for_view_scale`]), so the marker does
/// not drift with zoom the way a fixed world size does.
pub const SNAP_MARKER_HALF_EXTENT_PIXELS: f64 = 9.0;

/// `draw_order` of the object-snap hint markers.
///
/// **Above every other overlay**, including the pointer cursor crosshair and its
/// pickbox ([`CURSOR_DRAW_ORDER`], `2_500_000`) and the tool preview
/// ([`PREVIEW_DRAW_ORDER`], `2_000_000`). The snap marker is what the user
/// actually reads at the snap point: it must never be painted over by the
/// crosshair's pickbox (which sits at the pointer, i.e. on the same point when
/// the pointer is on the snap target) nor by the rubber band the marker anchors.
/// This is the AutoCAD behaviour — the osnap glyph is the dominant shape at the
/// snap point — and it is what makes the snap *type* legible at a glance.
pub const SNAP_HINT_DRAW_ORDER: i64 = 3_000_000;

/// Colour of the object-snap hint markers: a warm amber, distinct from the
/// selection highlight tint and from both preview colours.
pub const SNAP_HINT_COLOR: [f32; 3] = [1.0, 0.72, 0.16];

/// Number of segments used to approximate the `Center` snap marker circle.
pub(super) const SNAP_HINT_CIRCLE_SEGMENTS: usize = 12;

/// `draw_order` of the live box-selection rubber band.
///
/// Below the tool preview (`PREVIEW_DRAW_ORDER`, 2_000_000) and above the
/// object-snap hints (`SNAP_HINT_DRAW_ORDER`, 1_500_000): the snap marker the
/// user is aiming at stays visible, the live draw rubber band stays on top.
pub const BOX_SELECT_DRAW_ORDER: i64 = 1_750_000;

/// AutoCAD paints a WINDOW selection rectangle blue (left-to-right drag).
pub const BOX_SELECT_WINDOW_COLOR: [f32; 3] = [0.29, 0.56, 0.95];
/// AutoCAD paints a CROSSING rectangle green (right-to-left drag).
pub const BOX_SELECT_CROSSING_COLOR: [f32; 3] = [0.35, 0.85, 0.45];

/// The live box-selection rubber band.
///
/// The host tessellates the rectangle (and any dashing) into world-space
/// segments on the work plane, so this crate never guesses a dash length in
/// screen pixels it cannot see. Purely transient: it never writes the
/// database, the revision or the history.
#[derive(Debug, Clone, PartialEq)]
pub struct BoxSelectionPreview {
    pub segments: Vec<[Point3; 2]>,
    /// `true` = CROSSING (right-to-left, green); `false` = WINDOW (blue).
    pub crossing: bool,
}

/// A resolved object-snap hint a host feeds into the transient overlay.
///
/// This is the real [`cad_measure::SnapCandidate`] the measurement snap engine
/// already returns: `cad-app` depends on `cad-measure`, and no architecture rule
/// forbids that edge (`scripts/check-architecture.py` only constrains the
/// acadrust/wgpu/UI/platform boundaries and the `cad-domain`/`cad-db` bases).
/// Reusing the engine type avoids a lossy mirror and means a host can hand the
/// exact `snap_best`/`snap_targets` result straight to the renderer; a host that
/// only knows a point and a kind builds the struct literal directly.
pub type SnapHint = SnapCandidate;

/// The kind of an object-snap hint, mirroring [`cad_measure::SnapKind`].
///
/// Re-exported under an overlay-facing name so a host that does not itself
/// depend on `cad-measure` can still name the marker shapes.
pub type SnapHintKind = SnapKind;

/// Preview colour: a cool cyan, distinct from the warm highlight tint.
pub const MEASUREMENT_PREVIEW_COLOR: [f32; 3] = [0.20, 0.85, 0.95];
/// Preview colour for drawing/editing tools: red, matching the official
/// AutoCAD reference figures and distinct from the cyan measurement preview.
pub const DRAW_PREVIEW_COLOR: [f32; 3] = [0.95, 0.15, 0.15];

/// Paint parameters for the tool preview overlay.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PreviewOptions {
    /// `draw_order` of the first preview batch.
    pub draw_order: i64,
    /// Half-extent of each point marker cross, in world units.
    pub marker_size: f64,
}

impl Default for PreviewOptions {
    fn default() -> Self {
        PreviewOptions {
            draw_order: PREVIEW_DRAW_ORDER,
            marker_size: DEFAULT_PREVIEW_MARKER_SIZE,
        }
    }
}

impl PreviewOptions {
    /// Preview options whose marker half-extent is a fixed **screen** size.
    ///
    /// `view_scale` is the current view scale in world units per logical pixel
    /// (the same quantity `Viewport::world_per_px` reports). The world-space
    /// half-extent is [`SNAP_MARKER_HALF_EXTENT_PIXELS`] logical pixels times
    /// that scale, so every marker glyph keeps a constant on-screen size under
    /// any zoom (`marker_size` is documented as world units).
    ///
    /// A missing (`None`) or degenerate (non-finite, non-positive) scale cannot
    /// define a screen-relative size, so the documented world default
    /// ([`DEFAULT_PREVIEW_MARKER_SIZE`]) is used rather than producing a
    /// zero/NaN size; a positive scale whose product would underflow to zero is
    /// floored at the smallest positive `f64`. The result is therefore always
    /// finite and strictly positive.
    pub fn for_view_scale(view_scale: Option<f64>) -> Self {
        let marker_size = match view_scale {
            Some(scale) if scale.is_finite() && scale > 0.0 => {
                (SNAP_MARKER_HALF_EXTENT_PIXELS * scale).max(f64::MIN_POSITIVE)
            }
            _ => DEFAULT_PREVIEW_MARKER_SIZE,
        };
        PreviewOptions {
            draw_order: PREVIEW_DRAW_ORDER,
            marker_size,
        }
    }
}

/// AutoCAD's drawing-global POINT display style (`$PDMODE` / `$PDSIZE`).
///
/// **Display only.** It decides the glyph [`point_marker_overlay`] draws for every
/// visible POINT and never touches `SemanticGeometry::Point` (the DXF group 50
/// axis angle stays unmodelled: adding a field to the domain geometry for a
/// display nicety would ripple through every crate). There is no `SETVAR`
/// equivalent, so the style can only arrive with the imported drawing.
///
/// Both values are carried **raw**, exactly as [`cad_db::DrawingDatabase`] stores
/// them; [`point_marker_overlay`] is the single interpreter and the single place
/// that sanitises them.
#[derive(Debug, Clone, Copy)]
pub struct PointDisplayStyle {
    /// `$PDMODE`: base values `0` dot, `1` none, `2` plus, `3` cross, `4` vertical
    /// tick; the `32`/`64` bits request a surrounding circle/square, which are
    /// NOT IMPLEMENTED.
    pub mode: i16,
    /// `$PDSIZE` in drawing units: `> 0` absolute, `0` viewport-relative
    /// (2.5% of the viewport height as a half-extent), `< 0` a percentage of the
    /// viewport height.
    pub size: f64,
}

impl Default for PointDisplayStyle {
    /// `$PDMODE = 0` (dot), `$PDSIZE = 0.0` (viewport-relative) — the DWG
    /// defaults, i.e. exactly the behaviour of a drawing that declared neither
    /// variable.
    fn default() -> Self {
        Self { mode: 0, size: 0.0 }
    }
}

impl PartialEq for PointDisplayStyle {
    /// Bitwise size identity, so `NaN` equals itself: the style is a cache and
    /// fingerprint key (hashed through `to_bits`), and a corrupt non-finite
    /// header value must not make every preparation look like a change.
    fn eq(&self, other: &Self) -> bool {
        self.mode == other.mode && self.size.to_bits() == other.size.to_bits()
    }
}

/// The live ghost preview of a grip drag: which mode transforms the selection,
/// the session base/reference/target, and the hot handle for a `Stretch`.
///
/// This is pure session state, never geometry: the overlay builder resolves the
/// selected entities read-only against the drawing and transforms copies of
/// their display representations. Nothing here opens a transaction, writes the
/// database or touches undo history; the release still commits through the
/// ordinary command preflight.
///
/// The host only fills this while a **hot-session** drag of the hot handle is
/// armed (see `cad-host`'s `grip_ghost_preview`); no session, no drag, a 3D view
/// or a mode whose `Copy` form the commit refuses leaves it `None`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GripGhostPreview {
    /// The session mode whose transform the preview applies.
    pub mode: crate::grips::GripMode,
    /// The session base point (`Move` delta origin, rotation/scale centre,
    /// mirror axis start).
    pub base: Point3,
    /// The reference arm start (`Rotate`) / dragged handle's stored position.
    pub from: Point3,
    /// The current drag target.
    pub target: Point3,
    /// Whether the session's `Copy` option is on (it changes only which commit
    /// the release runs; the transformed ghost geometry is the same).
    pub copy: bool,
    /// The hot handle; `Stretch` previews this entity's `apply_grip` geometry.
    pub grip: crate::grips::GripId,
}

/// The transient highlight / preview overlay inputs a host supplies.
///
/// All fields are pure session state; none of them writes the database. An
/// empty selection and a `None` preview produce no overlay batches, which is
/// an explicit empty overlay rather than an error.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OverlayInputs {
    pub selection: SelectionSet,
    /// Entity-level hovered refs.
    ///
    /// Hover is the *same* flags mechanism as selection, just a lighter tint
    /// (`FLAG_HOVERED`); it is a whole-entity state, so it is carried as flags
    /// rather than an overlay batch. Empty by default, so a host that never feeds
    /// a hover gets no tint.
    pub hovered: SelectionSet,
    /// Entity-level refs the session wants hidden (`FLAG_HIDDEN` discards the
    /// fragment in-shader, so a flagged entity is not drawn).
    ///
    /// This is a transient session state distinct from the database/layer
    /// visibility that decides what is in the base scene at all. Empty by default.
    pub hidden: SelectionSet,
    pub measurement: Option<MeasurementPreview>,
    /// In-progress draw/edit preview (drawing-edit §4), drawn through the same
    /// transient overlay so a draw gesture gets live rubber-band feedback.
    pub draw_preview: Option<DrawPreview>,
    /// Live box-selection rubber band (ADR 0014 decision B.9).
    ///
    /// Gesture feedback, not a selection tint: it is drawn whenever present and
    /// is **not** gated by `visibility.selection_highlight`. `None` by default,
    /// so a host that never drags a selection box gets no batch.
    pub selection_box: Option<BoxSelectionPreview>,
    /// Resolved object-snap hints (the markers the measurement snap engine
    /// reports), drawn as a distinct overlay. Empty by default, so a host that
    /// never feeds snaps gets no snap-hint batch. Gated by
    /// `visibility.snap_hints` separately from the pointer-cursor transient (a
    /// renderer-owned overlay, ADR 0028); the two are different concepts.
    pub snap_hints_input: Vec<SnapHint>,
    /// Which derived overlays the host wants drawn. Defaults to all-on
    /// ([`OverlayVisibility::default`]) so a caller that never manages overlay
    /// visibility still gets the historical behavior.
    pub visibility: OverlayVisibility,
    /// Exact world-space view rectangle for viewport-sized reference geometry.
    /// Updated on camera, canvas size, and zoom changes; the base scene remains
    /// reusable while only this visual overlay is regenerated.
    pub viewport_bounds: Option<(Point3, Point3)>,
    /// Positions of the visible POINT entities, drawn as screen-relative marker
    /// glyphs (ADR 0015 decision E; the glyph is the drawing's
    /// [`Self::point_display_style`]).
    ///
    /// Filled by the scene assembly from the drawing being displayed
    /// (`CadSceneController::prepare_*`), respecting the same layer-visibility
    /// overrides the rest of the overlay uses; a host normally leaves it empty.
    /// It participates in [`overlay_fingerprint`], so a changed point set
    /// rebuilds the transient overlay, and the marker size is derived from
    /// [`Self::viewport_bounds`] (see `point_marker_overlay`). Empty by default.
    pub point_markers: Vec<Point3>,
    /// Drawing-global POINT display style (`$PDMODE` / `$PDSIZE`) to draw
    /// [`Self::point_markers`] with.
    ///
    /// Like the positions, the scene assembly derives it from the displayed
    /// drawing (`CadSceneController::prepare_*`), so a host normally leaves it at
    /// [`PointDisplayStyle::default`]. It participates in [`overlay_fingerprint`],
    /// so a drawing styled differently never reuses another drawing's marker
    /// shape or size.
    pub point_display_style: PointDisplayStyle,
    /// Grip handle positions of the **selected** entities, drawn as
    /// screen-relative hollow square markers (`grip_marker_overlay`).
    ///
    /// One entry per grip, in whatever order the host enumerated the selection;
    /// `cad-app` never derives it from the database (see `crate::grips` for the
    /// handle model and `grip_markers` for the marker). While a grip is being
    /// dragged in `Stretch`/`Move` the host replaces that entry with the current
    /// drag target, so a moved marker **is** the drag-target preview;
    /// `Rotate`/`Scale`/`Mirror` keep the marker on the real handle and feed the
    /// transformed geometry through [`Self::grip_ghost`] instead. Grip
    /// *interaction* — hit testing, dragging, commit — is not part of the overlay.
    ///
    /// Gated by [`OverlayVisibility::selection_highlight`] (grips only exist on a
    /// selection), so it needs no visibility leaf of its own. It participates in
    /// [`overlay_fingerprint`], so moving a grip rebuilds the transient overlay,
    /// and the marker size is derived from [`Self::grip_size`] and
    /// [`Self::grip_world_per_px`] (the same derivation the press path hits
    /// with). Empty by default.
    pub grip_markers: Vec<Point3>,
    /// Positions of the **hot** handles of the live grip session, drawn as
    /// screen-relative hollow squares in the hot colour
    /// (`grip_hot_marker_overlay`).
    ///
    /// One entry per hot handle (single click or `Shift`-selected), host-fed
    /// from `cad_host`'s hot marker list; empty outside a live session and in
    /// carriers with no grip path. It is a highlight of the session's own
    /// members, never a second capability answer or a write: the normal
    /// [`Self::grip_markers`] list still draws every grip. A dragged hot handle
    /// follows the drag target in `Stretch`/`Move`, exactly like its normal
    /// marker; `Rotate`/`Scale`/`Mirror` keep the marker on the real geometry.
    /// Participates in [`overlay_fingerprint`]. Empty by default.
    pub hot_grip_markers: Vec<Point3>,
    /// Live ghost preview of the selected geometry during a hot-session grip
    /// drag (`Stretch`/`Move`/`Rotate`/`Scale`/`Mirror`).
    ///
    /// Built into overlay batches by `grip_ghost_overlay` from the selected
    /// entities' display representations, transformed by the session's current
    /// parameters. Host-fed and `None` outside a hot-session drag, so a missing
    /// preview is an explicit empty overlay rather than a fabricated one. It
    /// participates in [`overlay_fingerprint`], so dragging the target rebuilds
    /// only the transient overlay, never the base scene. Gated by
    /// `visibility.selection_highlight`, the same gate as the grip markers.
    pub grip_ghost: Option<GripGhostPreview>,
    /// The grip square size the markers are drawn with (`view.grip.size`,
    /// `GRIPSIZE`, in logical pixels). Defaults to the documented initial value
    /// ([`crate::grips::GRIP_SIZE_DEFAULT`]).
    ///
    /// It is an input of its own (rather than a constant) because the same size
    /// decides the press hit radius (`cad_app::grips::grip_hit_half_extent_world`),
    /// and a marker drawn at one size while a press grabs another would be the
    /// exact drift this preference exists to remove. It participates in
    /// [`overlay_fingerprint`], so changing the option rescales the squares on
    /// the next overlay rebuild.
    pub grip_size: GripSizeDip,
    /// World units per logical pixel of the active 2D view, used to size
    /// [`Self::grip_markers`] from [`Self::grip_size`].
    ///
    /// This is the same quantity [`Self::view_scale`] carries, but it is a
    /// **separate input on purpose**: `view_scale` is only published while a
    /// pointer sits on the surface (it sizes the cursor and the snap hints), and
    /// a selection's handles must be drawn whether or not the pointer is over the
    /// canvas. `None` means "no 2D view scale" (a 3D view, or no viewport), where
    /// a screen-relative square has no domain and no marker is emitted.
    pub grip_world_per_px: Option<f64>,
    /// Current view scale in **world units per logical pixel** of the active 2D
    /// view (the same quantity `Viewport::world_per_px` reports), used to size
    /// the screen-relative overlays — the object-snap markers
    /// ([`PreviewOptions::for_view_scale`]) — from a fixed logical-pixel size.
    /// `None` in a 3D view or with no valid view, so a screen-relative size has no
    /// domain.
    ///
    /// It is derived from the camera, so it changes exactly when
    /// [`Self::viewport_bounds`] does; it is therefore deliberately **not** part
    /// of [`overlay_fingerprint`] (the bounds already track a camera change, so
    /// the overlay still rebuilds on zoom without adding a second camera signal).
    ///
    /// The pointer cursor is **not** part of these inputs (ADR 0028): the
    /// renderer owns it as a transient fed by the host, so a cursor move never
    /// changes this struct or the overlay fingerprint.
    pub view_scale: Option<f64>,
}

impl OverlayInputs {
    /// Whether every overlay input is empty (no highlight, no hover/hidden
    /// flags, no preview, no box selection, no resolved snap hints, no visible
    /// POINT markers, no grip markers).
    pub fn is_empty(&self) -> bool {
        self.selection.is_empty()
            && self.hovered.is_empty()
            && self.hidden.is_empty()
            && self.measurement.is_none()
            && self.draw_preview.is_none()
            && self.selection_box.is_none()
            && self.snap_hints_input.is_empty()
            && self.point_markers.is_empty()
            && self.grip_markers.is_empty()
            && self.hot_grip_markers.is_empty()
            && self.grip_ghost.is_none()
    }
}

/// The built transient overlay.
#[derive(Debug, Clone, PartialEq)]
pub struct VisualOverlay {
    pub batches: Vec<RenderBatch>,
    /// Per-selection/preview diagnostics (`highlight.*`, `preview.*`); never
    /// translated prose.
    pub diagnostics: Vec<Diagnostic>,
    pub completeness: Completeness,
}

impl Default for VisualOverlay {
    fn default() -> Self {
        VisualOverlay {
            batches: Vec::new(),
            diagnostics: Vec::new(),
            completeness: Completeness::Complete,
        }
    }
}

impl VisualOverlay {
    /// Number of overlay batches produced.
    pub fn drawn(&self) -> usize {
        self.batches.len()
    }

    /// Whether the overlay is empty.
    pub fn is_empty(&self) -> bool {
        self.batches.is_empty()
    }

    pub(crate) fn merge(&mut self, other: VisualOverlay) -> &mut Self {
        self.batches.extend(other.batches);
        self.diagnostics.extend(other.diagnostics);
        self.completeness = self.completeness.clone().combine(other.completeness);
        self
    }

    pub(crate) fn partial(&mut self, code: &'static str, message: String) {
        self.diagnostics.push(Diagnostic {
            object: None,
            code: code.into(),
            message: message.clone(),
        });
        self.completeness = self
            .completeness
            .clone()
            .combine(Completeness::Partial(vec![message]));
    }
}
