use super::*;

use serde::{Deserialize, Serialize};

/// What an orbit does when the view direction reaches a pole.
///
/// The camera no longer re-derives `up` from the world axes, so the pole needs an
/// explicit policy instead of an accidental axis fallback. The token is the
/// persisted/wire spelling (`interaction.orbitPoleMode`) and the
/// `cad_set_setting` value; the numeric menu labels (`1`/`2`/`3`) are copy only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum OrbitPoleMode {
    /// Keep the view upright: the elevation stops at the pole instead of
    /// crossing it. This is the shipped default and the closest to a
    /// conventional CAD turntable.
    #[default]
    #[serde(rename = "clamp")]
    Clamp,
    /// Allow the view to turn past the pole, so the model can appear upside
    /// down. A free trackball with no elevation limit.
    #[serde(rename = "free")]
    Free,
    /// Keep the upright clamp, but treat a horizontal drag near the pole as a
    /// roll about the view direction instead of an azimuth change.
    #[serde(rename = "roll")]
    Roll,
}

impl OrbitPoleMode {
    /// Every mode, in menu order (`1`, `2`, `3`).
    pub const ALL: [Self; 3] = [Self::Clamp, Self::Free, Self::Roll];

    /// The stable persisted/wire token of every mode, in menu order.
    pub const TOKENS: [&'static str; 3] = ["clamp", "free", "roll"];

    /// The stable persisted/wire token (`clamp`/`free`/`roll`).
    pub fn token(self) -> &'static str {
        match self {
            Self::Clamp => Self::TOKENS[0],
            Self::Free => Self::TOKENS[1],
            Self::Roll => Self::TOKENS[2],
        }
    }

    /// Parse one exact token; an unknown spelling is `None`, never a default.
    pub fn parse(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.token() == token)
    }
}

/// A projection of the camera frustum.
///
/// An orthographic projection is parameterised by world units per logical pixel
/// ([`Projection::Orthographic::scale`]); a perspective projection by a full
/// vertical field of view in radians. Both are rejected if non-finite or
/// non-positive ([`Projection::validate`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Projection {
    Orthographic { scale: f64 },
    Perspective { vertical_fov_radians: f64 },
}

/// Smallest orthographic scale we accept, in world units per logical pixel.
pub const MIN_ORTHO_SCALE: f64 = 1e-9;
/// The perspective FOV used when promoting a 2D view to 3D (full vertical angle).
pub const DEFAULT_PERSPECTIVE_FOV_RADIANS: f64 = std::f64::consts::FRAC_PI_4;
/// The orthographic scale used when a plan view has no scale to inherit.
pub const DEFAULT_ORTHO_SCALE: f64 = 1.0;
/// Breathing room applied when entering 3D: the fitted eye distance is this
/// multiple of the exact fit distance, so the model never touches the frustum
/// edges or the near plane.
pub const FIT_3D_MARGIN: f64 = 1.2;
/// The model radius used when there is no usable extent to fit (an empty or
/// dimensionless drawing), in world units.
pub const EMPTY_MODEL_RADIUS: f64 = 1.0;
/// The smallest eye-to-target distance a fitted 3D camera may use, in world
/// units. Keeps the camera renderable even for a degenerate extent.
pub const MIN_3D_DISTANCE: f64 = 1e-6;
/// The smallest 3D eye-to-target distance as a fraction of the model radius.
///
/// A fixed absolute floor (`MIN_3D_DISTANCE`) lets a wheel zoom collapse a
/// metre-scale model's camera into the model's centre after a few dozen
/// notches; the near plane then clips everything, depth precision degrades and
/// the refined viewport looks frozen (switching back to 2D restores the saved
/// camera, which is how it is typically reported). Tying the floor to the
/// document's bounding-sphere radius keeps a close inspection scale while
/// making that collapse unreachable. It is deliberately a fraction, not the
/// radius itself: the camera must still be able to enter an assembly or a
/// hollow part.
pub const MIN_3D_DISTANCE_MODEL_RATIO: f64 = 0.01;

/// The minimum 3D eye-to-target distance for a model of `radius`.
///
/// `radius` is the half-diagonal of the document bounds (the same measure
/// [`Camera::enter_3d`] frames). A non-finite or non-positive radius falls back
/// to the absolute [`MIN_3D_DISTANCE`] — never to a guessed model size.
pub fn min_3d_distance_for_radius(radius: f64) -> f64 {
    let scaled = if radius.is_finite() && radius > 0.0 {
        radius * MIN_3D_DISTANCE_MODEL_RATIO
    } else {
        0.0
    };
    scaled.max(MIN_3D_DISTANCE)
}
/// Smallest acceptable vertical field of view, in radians (~0.057°).
pub const MIN_FOV_RADIANS: f64 = 1e-3;
/// Largest acceptable vertical field of view, in radians (just under 180°).
pub const MAX_FOV_RADIANS: f64 = std::f64::consts::PI - 1e-3;

impl Projection {
    /// A validated orthographic projection.
    pub fn orthographic(scale: f64) -> CadResult<Self> {
        let projection = Projection::Orthographic { scale };
        projection.validate()?;
        Ok(projection)
    }

    /// A validated perspective projection from a full vertical FOV in radians.
    pub fn perspective(vertical_fov_radians: f64) -> CadResult<Self> {
        let projection = Projection::Perspective {
            vertical_fov_radians,
        };
        projection.validate()?;
        Ok(projection)
    }

    /// Whether this projection is orthographic.
    pub fn is_orthographic(&self) -> bool {
        matches!(self, Projection::Orthographic { .. })
    }

    /// Validate the projection parameters, rejecting non-finite or degenerate
    /// values rather than letting a NaN reach the matrix (audit F13).
    pub fn validate(&self) -> CadResult<()> {
        match *self {
            Projection::Orthographic { scale } => {
                if !scale.is_finite() || scale < MIN_ORTHO_SCALE {
                    return Err(CadError::InvalidInput(format!(
                        "orthographic scale must be finite and >= {MIN_ORTHO_SCALE}"
                    )));
                }
            }
            Projection::Perspective {
                vertical_fov_radians,
            } => {
                if !vertical_fov_radians.is_finite()
                    || vertical_fov_radians < MIN_FOV_RADIANS
                    || vertical_fov_radians > MAX_FOV_RADIANS
                {
                    return Err(CadError::InvalidInput(format!(
                        "vertical FOV must be in [{MIN_FOV_RADIANS}, {MAX_FOV_RADIANS}] radians"
                    )));
                }
            }
        }
        Ok(())
    }
}

/// Which of the two observation modes the viewport is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectionKind {
    TwoD,
    ThreeD,
}

/// A named standard view direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandardView {
    Top,
    Bottom,
    Front,
    Back,
    Left,
    Right,
    Isometric,
}

impl StandardView {
    /// Every standard view in the order a UI selector presents them.
    ///
    /// A host builds its list and maps a chosen row index back through this
    /// array, exactly like `MeasurementToolKind::ALL`, so the UI ordering and
    /// the command payload cannot drift apart.
    pub const ALL: [StandardView; 7] = [
        StandardView::Top,
        StandardView::Bottom,
        StandardView::Front,
        StandardView::Back,
        StandardView::Left,
        StandardView::Right,
        StandardView::Isometric,
    ];

    /// Position of this view in [`StandardView::ALL`].
    pub fn index(self) -> usize {
        StandardView::ALL
            .iter()
            .position(|v| *v == self)
            .expect("every StandardView variant is in ALL")
    }

    /// Recover a standard view from a UI row index.
    pub fn from_index(index: i32) -> Option<StandardView> {
        usize::try_from(index)
            .ok()
            .and_then(|i| StandardView::ALL.get(i).copied())
    }

    /// Stable machine key for the i18n catalog (`view.standard.<key>`).
    pub fn key(self) -> &'static str {
        match self {
            StandardView::Top => "top",
            StandardView::Bottom => "bottom",
            StandardView::Front => "front",
            StandardView::Back => "back",
            StandardView::Left => "left",
            StandardView::Right => "right",
            StandardView::Isometric => "isometric",
        }
    }

    /// Unit vector from the target toward the eye for this view.
    ///
    /// This is the direction the camera looks *from*, so the eye is
    /// `target + offset * distance`. All offsets are unit vectors so a caller
    /// picks the distance independently (e.g. from the drawing bounds).
    pub fn eye_offset(self) -> Point3 {
        match self {
            // Looking straight down: screen up is world +Y.
            StandardView::Top => Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            // Looking straight up: the "up" hint is world +Y but the basis
            // builder rotates it to keep the frame right-handed and non-
            // degenerate (a top-down view has `forward` parallel to `world_up`).
            StandardView::Bottom => Point3 {
                x: 0.0,
                y: 0.0,
                z: -1.0,
            },
            StandardView::Front => Point3 {
                x: 0.0,
                y: -1.0,
                z: 0.0,
            },
            StandardView::Back => Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
            StandardView::Left => Point3 {
                x: -1.0,
                y: 0.0,
                z: 0.0,
            },
            StandardView::Right => Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            StandardView::Isometric => {
                // Classic 45°/35.26° isometric; normalised so the offset is unit.
                let k = 1.0 / 3.0f64.sqrt();
                Point3 { x: k, y: -k, z: k }
            }
        }
    }

    /// The preferred world up hint for this view.
    pub fn up_hint(self) -> Point3 {
        match self {
            // Top/bottom look along ±Z, so world +Y is the screen-up hint.
            StandardView::Top | StandardView::Bottom => Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
            _ => Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        }
    }

    /// Whether this standard view is the canonical 2D plan (top) view.
    pub fn is_plan(self) -> bool {
        matches!(self, StandardView::Top)
    }
}

/// A right-handed, orthonormal camera frame.
///
/// `right`, `up` and `forward` are unit vectors; `forward` points from the eye
/// toward the target; `(right, up, -forward)` is a right-handed basis
/// (`right × up = -forward`). Screen space maps `+right` to increasing logical
/// `x` and `+up` to *decreasing* logical `y` (screen `y` grows downward).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewBasis {
    pub right: Point3,
    pub up: Point3,
    pub forward: Point3,
}

impl ViewBasis {
    /// Build a right-handed basis from a forward direction and an up hint.
    ///
    /// If the up hint is (nearly) parallel to forward — e.g. a top-down view
    /// with a world-`+Y` hint — a deterministic fallback axis is used so the
    /// basis is never degenerate (audit F13 near-plane/degenerate guard).
    pub fn from_forward_up(forward: Point3, up_hint: Point3) -> CadResult<Self> {
        let forward = normalize3(forward).ok_or_else(|| {
            CadError::InvalidInput("camera forward direction is degenerate".into())
        })?;
        let mut up_hint = normalize3(up_hint)
            .ok_or_else(|| CadError::InvalidInput("camera up hint is degenerate".into()))?;
        // Reject a hint parallel to forward; pick a stable perpendicular axis.
        if length3(cross(forward, up_hint)) < 1e-6 {
            up_hint = alternate_up(forward);
        }
        let right = normalize3(cross(forward, up_hint))
            .ok_or_else(|| CadError::InvalidInput("camera right direction is degenerate".into()))?;
        let up = normalize3(cross(right, forward))
            .ok_or_else(|| CadError::InvalidInput("camera up direction is degenerate".into()))?;
        Ok(ViewBasis { right, up, forward })
    }

    /// Whether the basis is orthonormal within `tol`.
    pub fn is_orthonormal(&self, tol: f64) -> bool {
        let unit = |v: Point3| (length3(v) - 1.0).abs() <= tol;
        let ortho = |a: Point3, b: Point3| dot3(a, b).abs() <= tol;
        unit(self.right)
            && unit(self.up)
            && unit(self.forward)
            && ortho(self.right, self.up)
            && ortho(self.right, self.forward)
            && ortho(self.up, self.forward)
    }
}

/// A stable axis perpendicular to `forward` for degenerate up hints.
fn alternate_up(forward: Point3) -> Point3 {
    // Pick the world axis least aligned with `forward` so the cross is stable.
    let ax = Point3 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    };
    let ay = Point3 {
        x: 0.0,
        y: 1.0,
        z: 0.0,
    };
    let az = Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };
    let candidates = [ax, ay, az];
    let mut best = ax;
    let mut best_abs = f64::INFINITY;
    for c in candidates {
        let a = dot3(forward, c).abs();
        if a < best_abs {
            best_abs = a;
            best = c;
        }
    }
    best
}

/// Render-ready 2D camera parameters: the target and world units per pixel.
///
/// This is the host-independent data a renderer needs for the orthogonal plan
/// path (`cad_render_wgpu::Camera2d`). It carries no GPU type and is produced by
/// [`Camera::camera2d_params`], so the projection/observation split is validated
/// in `cad-app` before a host maps it to its renderer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera2dParams {
    /// World point at the centre of the viewport.
    pub center: Point3,
    /// World units per logical pixel (strictly positive).
    pub world_per_px: f64,
}

/// Render-ready perspective 3D camera parameters (a look-at + perspective block).
///
/// The near/far planes are derived here from the eye-target distance with the
/// exact same rule as [`Camera::projection_matrix`], so a renderer gets a
/// non-degenerate frustum rather than re-deriving (or guessing) it. Produced by
/// [`Camera::camera3d_params`], which refuses an orthographic or degenerate
/// camera; a host maps the fields straight onto its own 3D camera type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera3dParams {
    pub eye: Point3,
    pub target: Point3,
    pub up: Point3,
    /// Full vertical field of view, in radians.
    pub fov_y: f64,
    /// Distance to the near plane (strictly positive).
    pub near: f64,
    /// Distance to the far plane (strictly greater than `near`).
    pub far: f64,
}

/// The camera of one viewport.
///
/// `eye` and `target` define the view ray; `up` is an up *hint* (it need not be
/// orthogonal to the view direction; [`Camera::view_basis`] orthonormalises it).
/// The projection is validated on construction and by every transition.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    pub eye: Point3,
    pub target: Point3,
    pub up: Point3,
    pub projection: Projection,
}
