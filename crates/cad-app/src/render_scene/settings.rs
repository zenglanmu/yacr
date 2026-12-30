//! Controller input setters kept out of `mod.rs` (file-size ceiling).
//!
//! These are plain session/derived-display inputs. They are not part of the
//! scene identity (`SceneIdentity`); each is folded into `SceneVersion`, so a
//! change rebuilds the base while an unchanged value stays a no-op.

use super::*;
use crate::DetailLevel;

/// Floor of the effective chord-segment budget after the detail scale is applied.
pub const DETAIL_CURVE_SEGMENTS_MIN: usize = 2;
/// Ceiling of the effective chord-segment budget after the detail scale is applied.
pub const DETAIL_CURVE_SEGMENTS_MAX: usize = 4096;
/// The build's default chord-segment budget when `VIEWRES` is absent
/// ([`cad_geometry::TessellationParams`]'s own `max_segments`).
const DEFAULT_CHORD_SEGMENT_BUDGET: usize = 4096;

/// The **session display tokens** that change the derived base without touching
/// `cad-db`.
///
/// Every field is a `cad-app` session token with a real consumer in
/// [`cad_representation::RepresentationContext`]; none of them is drawing data,
/// so none opens a transaction, bumps a revision or records history:
///
/// * [`Self::wipeout_frames`] — `WIPEOUTFRAME` 1/2 versus 0 (the mask boundary
///   frame; the plot half resolves its own value, only `ON` plots it);
/// * [`Self::fill`] — `FILL`: filled hatches/2D solids/wide polylines draw
///   their outline instead of their fill;
/// * [`Self::qtext`] — `QTEXT`: shaped text draws one placeholder rectangle;
/// * [`Self::curve_segments`] — `VIEWRES`: a ceiling on chord segments per
///   curve (`None` keeps the build's own tessellation budget);
/// * [`Self::detail_level`] — `DETAIL`: the session detail-level token. This
///   build **approximates detail level by curve chord-segment density**: the
///   `VIEWRES` ceiling (or the default 4096 budget) is multiplied by the
///   level's scale (Coarse 0.5, Medium 1.0, Fine 2.0) and clamped to
///   `2..=4096`. Medium leaves the budget byte-identical;
/// * [`Self::body_wireframe`] — `VSCURRENT`: `WIREFRAME`/`2DWIREFRAME`/`2D`
///   draw 3D bodies as edge segments only, `SHADED`/`SHADEDWITHEDGES` (the
///   default) keep the filled mesh plus stored edges. Only `Body3d` display
///   changes; every other entity keeps its primitive.
/// * [`Self::body_xray`] — `VSCURRENT XRAY`/`X-RAY`: 3D bodies draw a
///   translucent fill mesh (fixed display alpha) plus an opaque edge overlay.
///   `body_wireframe` takes precedence when both are set.
///
/// The struct is `Copy` and compared as a whole in
/// [`SceneVersion`](super::prepared::SceneVersion): one flip rebuilds the base
/// exactly once, and a repeated sync of the same values is free.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisplaySettings {
    /// Display the WIPEOUT boundary frame (`WIPEOUTFRAME` 1/2 maps to `true`).
    pub wipeout_frames: bool,
    /// Display every frame this build models (`TFRAMES`).
    ///
    /// AutoCAD's `TFRAMES` toggles the frames of all images, wipeouts and
    /// external references at once. This build models two of those frames: the
    /// WIPEOUT boundary frame and the raster-image frame. `frames_visible` is the
    /// global gate — with it off both frames are hidden regardless of their own
    /// token, and with it on the WIPEOUT frame still follows `WIPEOUTFRAME`.
    /// Xref frames are not modelled (an xref is expanded block geometry, with no
    /// frame geometry to toggle), which the command reports by name.
    ///
    /// Part of `SceneVersion`, so a flip rebuilds the base; never a `cad-db`
    /// write and not applied to the plot path (a plot resolves its own frames).
    pub frames_visible: bool,
    /// Draw filled areas filled (`FILL ON`, AutoCAD's initial value) or
    /// outline-only (`FILL OFF`).
    pub fill: bool,
    /// Draw text as a placeholder rectangle (`QTEXT ON`).
    pub qtext: bool,
    /// How block-attribute values draw (`ATTDISP`).
    ///
    /// A session display token: `Normal` (the default) hides `invisible` values,
    /// `On` shows every value, `Off` hides every non-constant value. A constant
    /// definition draws in every mode. It is part of `SceneVersion`, so a flip
    /// rebuilds the base; it never writes `cad-db`.
    pub attdisp: cad_representation::AttributeDisplay,
    /// `VIEWRES` chord-segment ceiling per curve; `None` = build default.
    ///
    /// This is the **base** ceiling before the detail-level scale; the value
    /// reaching [`cad_representation::RepresentationContext::curve_segments`]
    /// is [`Self::effective_curve_segments`] (the base multiplied by
    /// [`Self::detail_scale`] and clamped to `2..=4096`).
    pub curve_segments: Option<usize>,
    /// The session `DETAIL` view detail level (default `Medium`).
    ///
    /// Part of `SceneVersion`, so a change rebuilds the base. This build
    /// approximates detail level by curve chord-segment density (see
    /// [`Self::effective_curve_segments`]); it never writes `cad-db`.
    pub detail_level: DetailLevel,
    /// Draw 3D bodies as edge segments only (`VSCURRENT WIREFRAME`).
    ///
    /// `false` is the session default (`SHADED`) and the pre-`VSCURRENT`
    /// display: a body keeps its filled mesh plus stored-edge overlay. This
    /// affects `Body3d` fragments only.
    pub body_wireframe: bool,
    /// Draw 3D bodies translucent with an opaque edge overlay (`VSCURRENT XRAY`).
    ///
    /// `false` is the session default (`SHADED`). Part of `SceneVersion`, so a
    /// flip rebuilds the base; `body_wireframe` wins when both are set. Only
    /// `Body3d` display changes and nothing is written to `cad-db`.
    pub body_xray: bool,
    /// Draw a shaded body's edge overlay (`EDGES`; `true` is the default).
    ///
    /// Part of `SceneVersion`, so a flip rebuilds the base; session-only.
    pub body_edges: bool,
    /// Session 3D body edge-overlay colour (`EDGECOLOR`); `None` uses the body's
    /// own colour. Part of `SceneVersion`; session-only.
    pub edge_color: Option<[u8; 3]>,
    /// The active 2D viewport's plan cut elevation, quantised to micrometres, or
    /// `None` for no cut.
    ///
    /// This is **view state** carried into the scene build, not a drawing write.
    /// A change rebuilds the base and clips everything above the cut; the cut
    /// contour is appended as one line batch. Quantising keeps
    /// [`SceneVersion`](super::prepared::SceneVersion) `Eq`; a sub-micrometre
    /// change is intentionally not a rebuild.
    pub plan_cut_micrometres: Option<i64>,
    /// The plan range's lower projection limit (view depth), quantised.
    pub plan_depth_micrometres: Option<i64>,
    /// The plan view's crop rectangle in world XY, quantised.
    pub plan_crop_micrometres: Option<[i64; 4]>,
    /// Whether paper-space viewports apply their stored per-layer freeze
    /// overrides (`VPLAYEROVERRIDESMODE` 1, the default) or ignore them (0).
    ///
    /// Part of `SceneVersion`, so a mode flip rebuilds the paper base and the
    /// frozen layers appear/disappear without any `cad-db` write; the stored
    /// overrides stay in the drawing and `VPLAYER`/`LAYVPI` keep writing them.
    pub viewport_layer_overrides: bool,
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            wipeout_frames: false,
            // `TFRAMES` starts ON (AutoCAD shows frames by default and
            // `WIPEOUTFRAME` starts at 1); the pre-`TFRAMES` image draw is kept
            // because `image_frames` also requires this gate and a textured image
            // only gains a frame here.
            frames_visible: true,
            // `FILL` and text drawing start in AutoCAD's documented states, so
            // a controller that never receives a token builds exactly the
            // pre-token scene.
            fill: true,
            qtext: false,
            attdisp: cad_representation::AttributeDisplay::Normal,
            curve_segments: None,
            // Medium is the pre-`DETAIL` chord budget: scale 1.0, so existing
            // curve output is byte-identical behind the default.
            detail_level: DetailLevel::Medium,
            // The session visual style starts at `SHADED` (this build's
            // deliberate divergence from AutoCAD's 2D-wireframe initial value),
            // which is the pre-`VSCURRENT` filled body display.
            body_wireframe: false,
            body_xray: false,
            body_edges: true,
            edge_color: None,
            plan_cut_micrometres: None,
            plan_depth_micrometres: None,
            plan_crop_micrometres: None,
            viewport_layer_overrides: true,
        }
    }
}

impl DisplaySettings {
    /// The representation context these settings produce.
    pub(crate) fn apply(
        &self,
        context: cad_representation::RepresentationContext,
    ) -> cad_representation::RepresentationContext {
        context
            .with_wipeout_frames(self.wipeout_frames && self.frames_visible)
            .with_image_frames(self.frames_visible)
            .with_fill(self.fill)
            .with_qtext(self.qtext)
            .with_attdisp(self.attdisp)
            .with_curve_segments(self.effective_curve_segments())
            .with_body_wireframe(self.body_wireframe)
            .with_body_xray(self.body_xray)
            .with_body_edges(self.body_edges)
            .with_edge_color(self.edge_color)
    }
    /// The chord-segment multiplier for this settings' detail level
    /// (`Coarse` 0.5, `Medium` 1.0, `Fine` 2.0).
    pub const fn detail_scale(&self) -> f64 {
        self.detail_level.scale()
    }

    /// The final chord-segment ceiling the display build receives.
    ///
    /// This build **approximates detail level by curve chord-segment density**:
    ///
    /// * `Medium` with no `VIEWRES` ceiling keeps `None` (the build's own
    ///   tessellation budget, byte-identical to the pre-`DETAIL` scene);
    /// * otherwise the base is the `VIEWRES` ceiling when present, or the
    ///   default 4096 budget when absent, multiplied by [`Self::detail_scale`]
    ///   (`0.5`/`1.0`/`2.0`), rounded and clamped to `2..=4096`.
    ///
    /// Only chord-tessellated curves read this budget; analytic circles, arcs
    /// and ellipses stay analytic.
    pub fn effective_curve_segments(&self) -> Option<usize> {
        if self.detail_level == DetailLevel::Medium && self.curve_segments.is_none() {
            return None;
        }
        let base = self
            .curve_segments
            .unwrap_or(DEFAULT_CHORD_SEGMENT_BUDGET) as f64;
        let scaled = (base * self.detail_scale()).round() as usize;
        Some(scaled.clamp(
            DETAIL_CURVE_SEGMENTS_MIN,
            DETAIL_CURVE_SEGMENTS_MAX,
        ))
    }
}

impl CadSceneController {
    /// Install the derived vendor snapshot that the next base build must merge.
    ///
    /// The caller replaces the whole snapshot; the controller compares its
    /// revision in [`SceneVersion`] so an unchanged store is free.
    pub fn set_vendor_representations(&mut self, vendor: Option<Arc<VendorRepresentationStore>>) {
        self.vendor = vendor;
    }

    /// Set the display `WIPEOUTFRAME` state (whether each mask draws its
    /// boundary frame). Returns whether the flag changed.
    ///
    /// A change is carried by [`SceneVersion`], so the next preparation rebuilds
    /// the base and the frames appear/disappear without any `cad-db` write. The
    /// plot path resolves its own flag (only `ON` plots a frame), so this only
    /// affects the display base.
    pub fn set_wipeout_frames(&mut self, enabled: bool) -> bool {
        self.set_display_setting(|settings| settings.wipeout_frames = enabled)
    }

    /// Set the session `FILL` token. Returns whether the flag changed.
    ///
    /// `FILL OFF` changes what the base draws (a filled HATCH/2D SOLID/wide
    /// polyline becomes outline-only), so the flip is part of [`SceneVersion`]
    /// and rebuilds the base; it never writes `cad-db`.
    pub fn set_fill(&mut self, enabled: bool) -> bool {
        self.set_display_setting(|settings| settings.fill = enabled)
    }

    /// Set the session `QTEXT` token. Returns whether the flag changed.
    ///
    /// `QTEXT ON` replaces a text entity's glyph fragments with one placeholder
    /// rectangle, so the flip rebuilds the base; it never writes `cad-db`.
    pub fn set_qtext(&mut self, enabled: bool) -> bool {
        self.set_display_setting(|settings| settings.qtext = enabled)
    }

    /// Set the session `ATTDISP` state for block-attribute values.
    ///
    /// A change rebuilds the base (it is part of [`SceneVersion`]) and never
    /// writes `cad-db`. The plot path resolves its own `Normal`, so a screen
    /// `ATTDISP OFF` cannot hide plotted attribute text.
    pub fn set_attdisp(&mut self, mode: cad_representation::AttributeDisplay) -> bool {
        self.set_display_setting(|settings| settings.attdisp = mode)
    }

    /// Set the session `EDGES` token. Returns whether the flag changed.
    pub fn set_body_edges(&mut self, enabled: bool) -> bool {
        self.set_display_setting(|settings| settings.body_edges = enabled)
    }

    /// Set the session X-Ray body style (`VSCURRENT XRAY`). Returns whether the
    /// flag changed.
    ///
    /// The flip is part of [`SceneVersion`](super::prepared::SceneVersion), so
    /// the next preparation rebuilds the base with translucent body fills and
    /// opaque edge overlays; it never writes `cad-db`.
    pub fn set_body_xray(&mut self, enabled: bool) -> bool {
        self.set_display_setting(|settings| settings.body_xray = enabled)
    }

    /// Set the session body edge-overlay colour (`None` = body colour).
    pub fn set_edge_color(&mut self, color: Option<[u8; 3]>) -> bool {
        self.set_display_setting(|settings| settings.edge_color = color)
    }

    /// Set the session `VIEWRES` chord-segment ceiling. Returns whether the
    /// value changed.
    ///
    /// `None` keeps the build's own tessellation budget (the pre-`VIEWRES`
    /// behaviour); `Some(percent)` is the validated session percentage, mapped
    /// through [`cad_representation::viewres_segment_ceiling`] at build time.
    pub fn set_viewres(&mut self, percent: Option<u32>) -> bool {
        self.set_display_setting(|settings| {
            settings.curve_segments = percent.map(cad_representation::viewres_segment_ceiling);
        })
    }

    /// Set the session `DETAIL` view detail level. Returns whether the token
    /// changed.
    ///
    /// The token is part of `SceneVersion`, so a flip rebuilds the base; the
    /// display build then scales the chord-segment budget by 0.5/1.0/2.0.
    /// Session-only: it never writes `cad-db`.
    pub fn set_detail_level(&mut self, level: DetailLevel) -> bool {
        self.set_display_setting(|settings| settings.detail_level = level)
    }

    /// Replace every display token at once. Returns whether anything changed.
    ///
    /// The host's per-tick sync uses this so four independent tokens cannot
    /// schedule four rebuilds for one frame.
    pub fn set_display_settings(&mut self, settings: DisplaySettings) -> bool {
        if self.display == settings {
            return false;
        }
        self.display = settings;
        true
    }

    fn set_display_setting(&mut self, update: impl FnOnce(&mut DisplaySettings)) -> bool {
        let mut settings = self.display;
        update(&mut settings);
        self.set_display_settings(settings)
    }

    /// Bump the font-shaping generation so the next preparation rebuilds the
    /// base with a new font engine.
    pub fn fonts_changed(&mut self) {
        self.fonts_revision += 1;
    }
}
