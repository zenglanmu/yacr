//! Session-only display tokens from the 2026-11-07 extras batch: `VIEWRES`,
//! `VSCURRENT` and `IBL`, plus the round-19 `DETAIL` detail-level token.
//!
//! All of them are **session view state only**: no database write, revision
//! bump, `cad-history` entry or `ChangeSet`.
//!
//! * `VIEWRES` is **consumed** by the display build: the percentage becomes a
//!   ceiling on chord segments per curve
//!   ([`cad_representation::viewres_segment_ceiling`],
//!   [`cad_representation::RepresentationContext::curve_segments`]). The ceiling
//!   is deliberately partial — analytic conics (circles/arcs/ellipses) have no
//!   chords — so the command reports exactly that.
//! * `VSCURRENT` stores the 3D **body** display style. It is not a dead token:
//!   `WIREFRAME` makes every `Body3d` draw its edges only, `SHADED` keeps the
//!   filled mesh plus its stored-edge overlay, and `XRAY` keeps the shaded fill
//!   at a fixed translucent alpha plus an opaque edge overlay
//!   ([`cad_representation::RepresentationContext::body_wireframe`] and
//!   [`cad_representation::RepresentationContext::body_xray`]). The token is
//!   session-only and affects 3D bodies only; other geometry keeps its display.
//!   No pixel/GPU effect is claimed or verified for these tokens.
//! * `DETAIL` stores a view **detail level** (`COARSE`/`MEDIUM`/
//!   `FINE`). This build approximates detail level by **curve chord segment
//!   density**: the display build scales the `VIEWRES` chord-segment ceiling
//!   (or the default 4096 budget) by 0.5/1.0/2.0, clamped to `2..=4096`.
//!   That is a declared approximation, not AutoCAD's full detail-level
//!   semantics (which also govern annotation display and hidden-line
//!   detail); only chord-tessellated curves change, analytic circles/arcs/
//!   ellipses keep their analytic display. No pixel/GPU effect is claimed.

use cad_domain::{CadError, CadResult};

/// The accepted `VIEWRES` range (AutoCAD's own 1..=1000 percentage).
pub const VIEWRES_MIN: u32 = 1;
/// The accepted `VIEWRES` maximum.
pub const VIEWRES_MAX: u32 = 1000;
/// This build's declared default: AutoCAD's modern default of 1000.
pub const VIEWRES_DEFAULT: u32 = 1000;

/// This build's view **detail level** token (`DETAIL <COARSE|MEDIUM|FINE>`).
///
/// AutoCAD's detail level controls how much annotation/curve detail a view
/// shows. This build implements it as a **curve chord-segment density**
/// approximation: the display build multiplies the chord-segment ceiling by
/// [`Self::scale`] (`Coarse` 0.5, `Medium` 1.0, `Fine` 2.0), clamped to
/// `2..=4096`. Only chord-tessellated curves (splines, polyline bulge arcs,
/// chord-fallback conics, wide-polyline bands) change; analytic circles, arcs
/// and ellipses stay analytic. The token is session-only: no database write,
/// revision bump, `cad-history` entry, `ChangeSet` or persisted preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DetailLevel {
    /// Coarse: half the chord-segment budget (scale `0.5`).
    Coarse,
    /// Medium: the build's unchanged chord budget (scale `1.0`, the default).
    #[default]
    Medium,
    /// Fine: twice the chord-segment budget (scale `2.0`).
    Fine,
}

impl DetailLevel {
    /// The stable lower-case token a host reads (`cad_status.detailLevel`).
    pub const fn as_token(self) -> &'static str {
        match self {
            Self::Coarse => "coarse",
            Self::Medium => "medium",
            Self::Fine => "fine",
        }
    }

    /// The chord-segment-budget multiplier this build applies.
    pub const fn scale(self) -> f64 {
        match self {
            Self::Coarse => 0.5,
            Self::Medium => 1.0,
            Self::Fine => 2.0,
        }
    }

    /// Parse one token case-insensitively (`COARSE`/`MEDIUM`/`FINE`).
    pub fn from_token(value: &str) -> Option<Self> {
        if value.eq_ignore_ascii_case("COARSE") {
            Some(Self::Coarse)
        } else if value.eq_ignore_ascii_case("MEDIUM") {
            Some(Self::Medium)
        } else if value.eq_ignore_ascii_case("FINE") {
            Some(Self::Fine)
        } else {
            None
        }
    }
}

/// The visual styles `VSCURRENT` can store.
///
/// Three tokens exist because this build implements three 3D-body display
/// modes:
///
/// * [`Self::Shaded`] — the filled mesh plus the body's stored-edge overlay.
///   This is the **default**, which preserves the display this build had before
///   `VSCURRENT` was wired to the representation. AutoCAD's own initial value for
///   a new drawing is 2D wireframe; this build deliberately diverges so the
///   existing filled body display does not change behind a user's back.
/// * [`Self::Wireframe`] — the 3D-wireframe form: body edges only (stored edges,
///   or triangle-derived segments when a primitive has no stored boundary
///   edges, so a sphere/torus does not vanish).
/// * [`Self::XRay`] — the translucent form: the shaded body mesh draws at
///   [`cad_representation::XRAY_BODY_ALPHA`] while the edge overlay stays
///   opaque, so interior structure reads through the fill.
///
/// AutoCAD's `Conceptual`, `Realistic`, `Hidden`, `Sketchy`, the flat forms and
/// every other style are **NOT IMPLEMENTED** and are refused by name at the
/// command layer — a refusal, never a silent mapping onto an existing token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisualStyleToken {
    /// 3D body wireframe: edges only.
    Wireframe,
    /// 3D body shaded display: filled mesh plus stored edges (the default).
    Shaded,
    /// 3D body X-Ray: translucent fill mesh plus an opaque edge overlay.
    XRay,
}

impl VisualStyleToken {
    /// The stable token spelling a host reads.
    pub fn name(self) -> &'static str {
        match self {
            Self::Wireframe => "WIREFRAME",
            Self::Shaded => "SHADED",
            Self::XRay => "XRAY",
        }
    }
}

/// The `IBL` PBR environment-lighting switch.
///
/// This is the **value** the procedural image-based-lighting lane reads at
/// render time; this crate only stores and reports it. Session-only: no database
/// write, revision bump, `cad-history` entry, `ChangeSet` or persisted
/// preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PbrEnvironment {
    /// Legacy single-direction lighting (`LEGACY`/`OFF`/`0`).
    Legacy,
    /// Procedural image-based lighting (`IBL`/`ON`/`1`/`IMAGEBASED`), the
    /// default so the pre-toggle scene is unchanged.
    #[default]
    ImageBased,
}

impl PbrEnvironment {
    /// The stable token spelling a host reads.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Legacy => "LEGACY",
            Self::ImageBased => "IBL",
        }
    }

    /// Whether procedural image-based lighting is active.
    pub const fn is_image_based(self) -> bool {
        matches!(self, Self::ImageBased)
    }
}

/// Session display tokens that are not drawing data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewExtras {
    /// `VIEWRES` circle-tessellation percentage (`1..=1000`).
    ///
    /// Consumed by the display build as a chord-segment ceiling per curve (see
    /// [`cad_representation::viewres_segment_ceiling`]); the default is
    /// AutoCAD's modern 1000.
    pub viewres_percent: u32,
    /// `VSCURRENT` visual-style token.
    pub visual_style: VisualStyleToken,
    /// `IBL` PBR environment-lighting switch.
    pub pbr_environment: PbrEnvironment,
    /// `WORKPLANESHOW` session-only work-plane grid visibility
    /// (`cad_status.ucs.workPlaneVisible`). The grid itself is projected by the
    /// UI from the active viewport's authoritative `work_plane`; this flag
    /// never writes the drawing.
    pub work_plane_visible: bool,
    /// `DETAIL` view detail-level token (`COARSE`/`MEDIUM`/`FINE`), default
    /// `Medium`. Consumed by the display build as a chord-segment-density
    /// multiplier (see [`DetailLevel`]).
    pub detail_level: DetailLevel,
}

impl Default for ViewExtras {
    fn default() -> Self {
        Self {
            viewres_percent: VIEWRES_DEFAULT,
            // Deliberate divergence from AutoCAD's 2D-wireframe initial value:
            // `Shaded` is exactly the filled-mesh + stored-edge display this
            // build had before `VSCURRENT` reached the body representation, so
            // the default is pixel-identical to the pre-token scene.
            visual_style: VisualStyleToken::Shaded,
            // Image-based lighting is the default: the procedural environment is
            // what the PBR shader already renders, so the switch starts on.
            pbr_environment: PbrEnvironment::ImageBased,
            // Hidden until `WORKPLANESHOW ON`/`TOGGLE`: the pre-command scene
            // draws no work-plane grid.
            work_plane_visible: false,
            // Medium is the pre-`DETAIL` chord budget (scale 1.0), so the
            // default keeps existing curve output unchanged.
            detail_level: DetailLevel::Medium,
        }
    }
}

impl ViewExtras {
    /// Store one `VIEWRES` percentage, refusing a value outside `1..=1000`
    /// instead of clamping it.
    pub fn set_viewres(&mut self, percent: u32) -> CadResult<()> {
        if !(VIEWRES_MIN..=VIEWRES_MAX).contains(&percent) {
            return Err(CadError::InvalidInput(format!(
                "viewres.out_of_range: VIEWRES needs a circle-tessellation percentage in \
                 {VIEWRES_MIN}..={VIEWRES_MAX}, got {percent}; nothing was changed"
            )));
        }
        self.viewres_percent = percent;
        Ok(())
    }

    /// Store one `DETAIL` level token (`COARSE`/`MEDIUM`/`FINE`,
    /// case-insensitive).
    ///
    /// Any other spelling is refused by name (`detaillevel.value`), never
    /// coerced to a nearby level; a refused value leaves the current token
    /// untouched. Session-only: the drawing is not written and no revision,
    /// history entry or `ChangeSet` is produced.
    pub fn set_detail_level(&mut self, value: &str) -> CadResult<()> {
        let token = value.trim();
        let Some(level) = DetailLevel::from_token(token) else {
            return Err(CadError::InvalidInput(format!(
                "detaillevel.value: DETAIL accepts COARSE, MEDIUM or FINE (case-insensitive), \
                 got `{value}`; nothing was changed"
            )));
        };
        self.detail_level = level;
        Ok(())
    }

    /// The current session detail level (`cad_status.detailLevel`).
    pub const fn detail_level(&self) -> DetailLevel {
        self.detail_level
    }

    /// Store one `VSCURRENT` style token.
    ///
    /// Accepted spellings (case-insensitive, one token):
    ///
    /// * `WIREFRAME`, `2DWIREFRAME`, `2D` → [`VisualStyleToken::Wireframe`];
    /// * `SHADED`, `SHADEDWITHEDGES` → [`VisualStyleToken::Shaded`];
    /// * `XRAY`, `X-RAY` → [`VisualStyleToken::XRay`].
    ///
    /// Every other style is a named refusal (`vscurrent.style_not_implemented`),
    /// never a silent mapping. Session-only: the drawing is not written and no
    /// revision, history entry or `ChangeSet` is produced.
    pub fn set_visual_style(&mut self, style: &str) -> CadResult<()> {
        let token = if style.eq_ignore_ascii_case("WIREFRAME")
            || style.eq_ignore_ascii_case("2DWIREFRAME")
            || style.eq_ignore_ascii_case("2D")
        {
            VisualStyleToken::Wireframe
        } else if style.eq_ignore_ascii_case("SHADED")
            || style.eq_ignore_ascii_case("SHADEDWITHEDGES")
        {
            VisualStyleToken::Shaded
        } else if style.eq_ignore_ascii_case("XRAY") || style.eq_ignore_ascii_case("X-RAY") {
            VisualStyleToken::XRay
        } else {
            return Err(CadError::Unsupported(format!(
                "vscurrent.style_not_implemented: VSCURRENT accepts WIREFRAME, 2DWIREFRAME, 2D, \
                 SHADED, SHADEDWITHEDGES, XRAY or X-RAY in this build; `{style}` is NOT \
                 IMPLEMENTED and the visual style was not changed"
            )));
        };
        self.visual_style = token;
        Ok(())
    }

    /// Store one `IBL` environment-lighting value.
    ///
    /// Accepted spellings (case-insensitive, one token):
    ///
    /// * `IBL`, `ON`, `1`, `IMAGEBASED` → [`PbrEnvironment::ImageBased`];
    /// * `LEGACY`, `OFF`, `0` → [`PbrEnvironment::Legacy`].
    ///
    /// Every other value is a named refusal (`ibl.invalid_value`), never a
    /// toggle or a silent fallback. Session-only: the drawing is not written and
    /// no revision, history entry or `ChangeSet` is produced.
    pub fn set_pbr_environment(&mut self, value: &str) -> CadResult<()> {
        let token = value.trim();
        let environment = if token.eq_ignore_ascii_case("IBL")
            || token.eq_ignore_ascii_case("ON")
            || token == "1"
            || token.eq_ignore_ascii_case("IMAGEBASED")
        {
            PbrEnvironment::ImageBased
        } else if token.eq_ignore_ascii_case("LEGACY")
            || token.eq_ignore_ascii_case("OFF")
            || token == "0"
        {
            PbrEnvironment::Legacy
        } else {
            return Err(CadError::Unsupported(format!("ibl.invalid_value: {value}")));
        };
        self.pbr_environment = environment;
        Ok(())
    }

    /// Whether the session work-plane grid overlay is shown (`WORKPLANESHOW`).
    pub fn work_plane_visible(&self) -> bool {
        self.work_plane_visible
    }

    /// Store the session work-plane grid visibility (`WORKPLANESHOW ON|OFF`).
    pub fn set_work_plane_visible(&mut self, visible: bool) {
        self.work_plane_visible = visible;
    }

    /// Flip the session work-plane grid visibility (`WORKPLANESHOW TOGGLE`).
    pub fn toggle_work_plane_visible(&mut self) -> bool {
        self.work_plane_visible = !self.work_plane_visible;
        self.work_plane_visible
    }
}
