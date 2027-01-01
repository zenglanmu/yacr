//! The `SLICE` cutting-plane options and their canonical three-point form.
//!
//! AutoCAD's `SLICE` prompt offers `3points/XY/YZ/ZX/Zaxis/View/Object/Surface`.
//! The interactive capture here implements the **plane** subset:
//!
//! * `3points` (the default) — the historical three free points; the intent and
//!   payload are exactly `DrawIntent::Slice { first, second, third }` /
//!   `CommandPayload::Points([p1, p2, p3])`, unchanged from Round 58.
//! * `XY` / `YZ` / `ZX` — one captured point on a world-axis-parallel plane:
//!   the point's `Z` / `X` / `Y` coordinate is the plane offset.
//! * `Zaxis` — a base point and a point on the Z-axis (normal) of the plane:
//!   the plane passes through the base with the normal along the point
//!   difference.
//! * `View` — one captured point on a plane parallel to the current viewport's
//!   view plane (the normal is the camera's forward direction, resolved by the
//!   host when the intent becomes a command).
//! * `Object` — one picked whole planar 2D object (a CIRCLE, ARC, ELLIPSE or
//!   planar POLYLINE); the host resolves its supporting plane from the picked
//!   geometry (`slice.object_*` refusals).
//! * `Surface` — one picked planar B-rep face sub-element
//!   (`brep:face:<shell>/<face>`) of an exact body; the host resolves the face
//!   plane (`slice.surface_*` refusals).
//!
//! `Object`/`Surface` take one entity pick instead of free points. Every
//! supported option is canonicalised into the same three plane points the
//! Round 58 command already consumes (the picked-plane options through
//! [`slice_plane_pick_points`]), so the half-space box + exact `Intersect`
//! split, the `slice.*` refusals, attributes, transaction and undo/redo are the
//! existing implementation, never a second path.

use cad_domain::{CadError, CadResult, Point3};

/// One `SLICE` cutting-plane selection: the official option keywords, including
/// the two options defined by a picked planar object/face instead of points.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlicePlane {
    /// The default three free points.
    ThreePoints,
    /// A plane parallel to the world XY plane through one point.
    Xy,
    /// A plane parallel to the world YZ plane through one point.
    Yz,
    /// A plane parallel to the world ZX plane through one point.
    Zx,
    /// A base point plus a point defining the Z-axis (normal).
    ZAxis,
    /// A plane parallel to the current view plane through one point.
    View,
    /// One picked planar 2D object defines the cutting plane.
    Object,
    /// One picked planar B-rep face defines the cutting plane.
    Surface,
}

impl SlicePlane {
    /// Every recognised option keyword, in the official prompt order.
    pub const ALL: [SlicePlane; 8] = [
        SlicePlane::ThreePoints,
        SlicePlane::Xy,
        SlicePlane::Yz,
        SlicePlane::Zx,
        SlicePlane::ZAxis,
        SlicePlane::View,
        SlicePlane::Object,
        SlicePlane::Surface,
    ];

    /// Stable, locale-independent machine key (never translated).
    pub fn key(self) -> &'static str {
        match self {
            SlicePlane::ThreePoints => "3points",
            SlicePlane::Xy => "xy",
            SlicePlane::Yz => "yz",
            SlicePlane::Zx => "zx",
            SlicePlane::ZAxis => "zaxis",
            SlicePlane::View => "view",
            SlicePlane::Object => "object",
            SlicePlane::Surface => "surface",
        }
    }

    /// Parse one option keyword (case-insensitive, with the official
    /// single-letter aliases `3`/`Z`/`V`/`O`/`S`); unknown tokens are `None`.
    pub fn from_key(key: &str) -> Option<Self> {
        match key.trim().to_ascii_lowercase().as_str() {
            "3points" | "3p" | "3" => Some(SlicePlane::ThreePoints),
            "xy" => Some(SlicePlane::Xy),
            "yz" => Some(SlicePlane::Yz),
            "zx" => Some(SlicePlane::Zx),
            "zaxis" | "z" => Some(SlicePlane::ZAxis),
            "view" | "v" => Some(SlicePlane::View),
            "object" | "o" => Some(SlicePlane::Object),
            "surface" | "s" => Some(SlicePlane::Surface),
            _ => None,
        }
    }

    /// How many free points the capture takes for this option.
    ///
    /// `Object`/`Surface` take no free points: they take one entity pick
    /// ([`Self::takes_pick`]) instead.
    pub fn point_count(self) -> usize {
        match self {
            SlicePlane::ThreePoints => 3,
            SlicePlane::Xy | SlicePlane::Yz | SlicePlane::Zx | SlicePlane::View => 1,
            SlicePlane::ZAxis => 2,
            SlicePlane::Object | SlicePlane::Surface => 0,
        }
    }

    /// Whether the option is defined by one picked entity (a planar object or
    /// a planar face) instead of free plane points.
    pub fn takes_pick(self) -> bool {
        matches!(self, SlicePlane::Object | SlicePlane::Surface)
    }

    /// Whether this is the historical default (`3points`).
    pub fn is_default(self) -> bool {
        self == SlicePlane::ThreePoints
    }
}

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}

fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

fn normalized(v: Point3) -> Option<Point3> {
    let length = v.x.hypot(v.y).hypot(v.z);
    (length.is_finite() && length > 1e-12).then(|| Point3 {
        x: v.x / length,
        y: v.y / length,
        z: v.z / length,
    })
}

fn finite(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

/// The two in-plane basis vectors `(u, w)` of a unit normal: both are unit,
/// perpendicular to `normal`, and `u × w = normal`.
fn plane_basis(normal: Point3) -> CadResult<(Point3, Point3)> {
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
    // Pick the world axis least aligned with the normal so the cross product is
    // never zero and the result is deterministic.
    let axis = if normal.x.abs() <= normal.y.abs() && normal.x.abs() <= normal.z.abs() {
        ax
    } else if normal.y.abs() <= normal.z.abs() {
        ay
    } else {
        az
    };
    let u = normalized(cross(normal, axis)).ok_or_else(|| {
        CadError::InvalidInput(
            "slice.plane_degenerate: the cutting-plane normal has no perpendicular basis".into(),
        )
    })?;
    Ok((u, cross(normal, u)))
}

/// Canonicalise one point-defined `SLICE` plane option into the three plane
/// points the Round 58 command consumes.
///
/// `points` are the captured points in capture order (`plane.point_count()`
/// of them); `view_forward` is the current viewport camera's forward direction
/// and is only read for [`SlicePlane::View`]. The first returned point is always
/// the captured plane point (the command uses it as the plane origin for the
/// half-space extent), and the plane through the three points has the option's
/// normal:
///
/// * `XY` → `+Z`, `YZ` → `+X`, `ZX` → `+Y`;
/// * `Zaxis` → `normalize(axis_point − base)`;
/// * `View` → `normalize(view_forward)`.
///
/// `ThreePoints` returns the captured points unchanged after the same
/// non-collinearity check the command applies. The picked-plane options
/// (`Object`/`Surface`) take no points and are refused here by `slice.plane`;
/// they go through [`slice_plane_pick_points`] with the plane resolved from
/// the picked geometry. Every refusal is named (`slice.plane`,
/// `slice.plane_degenerate`, `slice.view_unavailable`).
pub fn slice_plane_points(
    plane: SlicePlane,
    points: &[Point3],
    view_forward: Option<Point3>,
) -> CadResult<[Point3; 3]> {
    if plane.takes_pick() {
        return Err(CadError::InvalidInput(format!(
            "slice.plane: the {} cutting plane is defined by a picked planar object, not by free \
             points; pick the object (and use slice_plane_pick_points with its resolved plane)",
            plane.key()
        )));
    }
    let expected = plane.point_count();
    if points.len() != expected {
        return Err(CadError::InvalidInput(format!(
            "slice.plane: the {} cutting plane needs {} point(s), got {}",
            plane.key(),
            expected,
            points.len()
        )));
    }
    if !points.iter().all(|point| finite(*point)) {
        return Err(CadError::InvalidInput(
            "slice.plane_degenerate: the cutting-plane points must be finite".into(),
        ));
    }
    let first = points[0];
    if plane == SlicePlane::ThreePoints {
        normalized(cross(sub(points[1], first), sub(points[2], first))).ok_or_else(|| {
            CadError::InvalidInput(
                "slice.plane_degenerate: the three plane points are collinear or coincident; \
                 they do not define a unique plane"
                    .into(),
            )
        })?;
        return Ok([first, points[1], points[2]]);
    }
    let normal = match plane {
        SlicePlane::Xy => Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        SlicePlane::Yz => Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        SlicePlane::Zx => Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        SlicePlane::ZAxis => normalized(sub(points[1], first)).ok_or_else(|| {
            CadError::InvalidInput(
                "slice.plane_degenerate: the Z-axis point coincides with the plane base point; \
                 the cutting-plane normal is undefined"
                    .into(),
            )
        })?,
        SlicePlane::View => {
            let forward = view_forward.ok_or_else(|| {
                CadError::Unsupported(
                    "slice.view_unavailable: the View option needs the current viewport's view \
                     direction and none is available"
                        .into(),
                )
            })?;
            normalized(forward).ok_or_else(|| {
                CadError::Unsupported(
                    "slice.view_unavailable: the current view direction is degenerate; the view \
                     plane is undefined"
                        .into(),
                )
            })?
        }
        // `ThreePoints` returned above; `Object`/`Surface` were refused above.
        SlicePlane::ThreePoints | SlicePlane::Object | SlicePlane::Surface => {
            unreachable!("only the point-defined plane constructions reach the normal selection")
        }
    };
    let (u, w) = plane_basis(normal)?;
    Ok([first, add(first, u), add(first, w)])
}

/// Canonicalise a plane resolved from a picked `Object`/`Surface` into the same
/// three plane points the Round 58 command consumes.
///
/// `origin` is a point on the plane and `normal` its direction as resolved by
/// [`crate::slice_plane_pick_frame`]. The first returned point is the origin;
/// the second and third are `origin + u` and `origin + w` for an orthonormal
/// in-plane basis, so `cross(points[1] − points[0], points[2] − points[0])`
/// has the resolved normal's direction. Refusals: `slice.plane` when the option
/// is not `Object`/`Surface`; `slice.plane_degenerate` for a non-finite origin
/// or an unusable normal.
pub fn slice_plane_pick_points(
    plane: SlicePlane,
    origin: Point3,
    normal: Point3,
) -> CadResult<[Point3; 3]> {
    if !plane.takes_pick() {
        return Err(CadError::InvalidInput(format!(
            "slice.plane: the {} cutting plane is defined by captured points, not by a picked \
             object",
            plane.key()
        )));
    }
    if !finite(origin) || !finite(normal) {
        return Err(CadError::InvalidInput(
            "slice.plane_degenerate: the picked cutting-plane origin and normal must be finite"
                .into(),
        ));
    }
    let normal = normalized(normal).ok_or_else(|| {
        CadError::InvalidInput(
            "slice.plane_degenerate: the picked object has no usable plane normal".into(),
        )
    })?;
    let (u, w) = plane_basis(normal)?;
    Ok([origin, add(origin, u), add(origin, w)])
}
