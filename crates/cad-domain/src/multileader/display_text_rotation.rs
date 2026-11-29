#![allow(unused_imports, unused_macros)]
use super::*;

impl MultiLeaderGeometry {
    /// The rotation the display draws the annotation at, per the effective text
    /// angle type.
    pub(crate) fn display_text_rotation(&self) -> f64 {
        match self.style.text_angle_type {
            MLeaderTextAngle::Horizontal => self.text.rotation,
            mode => match self.last_segment_angle() {
                Some(angle) if mode == MLeaderTextAngle::Optimized => {
                    // Upright: a segment pointing left would draw the text
                    // upside down, so the optimized mode turns it half a turn.
                    if angle > std::f64::consts::FRAC_PI_2 || angle <= -std::f64::consts::FRAC_PI_2
                    {
                        angle + std::f64::consts::PI
                    } else {
                        angle
                    }
                }
                Some(angle) => angle,
                // No usable segment: fall back to the stored rotation instead of
                // inventing one.
                None => self.text.rotation,
            },
        }
    }

    /// The in-plane angle of the last leader segment, when one exists.
    fn last_segment_angle(&self) -> Option<f64> {
        let points = self
            .lines
            .iter()
            .rev()
            .find_map(|line| (line.points.len() >= 2).then_some(&line.points))?;
        let end = *points.last()?;
        let start = points[points.len() - 2];
        if !is_finite_point(start) || !is_finite_point(end) {
            return None;
        }
        let dx = end.x - start.x;
        let dy = end.y - start.y;
        if dx == 0.0 && dy == 0.0 {
            return None;
        }
        Some(dy.atan2(dx))
    }

    /// The dogleg / landing segment at the content end of a leader root.
    ///
    /// Verbatim from the pre-P7b importer: it starts at the **last vertex of the
    /// first line that has one**, runs toward the connection point for
    /// `landing_distance` (falling back to the style/entity default), stopping
    /// `landing_gap` short. `reach < 1e-9` draws nothing.
    pub(crate) fn dogleg(&self, root_index: usize, root: &MLeaderRoot) -> Option<SemanticGeometry> {
        let start = self
            .root_lines(root_index)
            .find_map(|line| line.points.last().copied())?;
        if !is_finite_point(start) {
            return None;
        }
        let length = if root.dogleg_length.is_finite() && root.dogleg_length > 1e-9 {
            root.dogleg_length
        } else if self.style.landing_distance.is_finite() {
            self.style.landing_distance
        } else {
            0.0
        };
        let reach = (length - self.style.landing_gap.max(0.0)).max(0.0);
        if reach < 1e-9 {
            return None;
        }
        let connection = root.landing_point;
        let toward_content = sub(connection, start);
        let direction = if is_finite_point(connection) && length3(toward_content) > 1e-9 {
            normalize(toward_content)
        } else {
            let fallback = root.dogleg_vector;
            if is_finite_point(fallback) && length3(fallback) > 1e-9 {
                normalize(fallback)
            } else {
                Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                }
            }
        };
        let end = add(start, scale(direction, reach));
        line_between(start, end)
    }
}
/// Build one leader path honoring its `path_type`.
///
/// `Invisible` draws nothing, `StraightLineSegments` a polyline, and `Spline`
/// the same B-spline through the same points the pre-P7b importer emitted.
pub(crate) fn path_geometry(
    points: &[Point3],
    path_type: MLeaderPathType,
) -> Option<SemanticGeometry> {
    match path_type {
        MLeaderPathType::Invisible => None,
        MLeaderPathType::StraightLineSegments => Some(SemanticGeometry::Polyline {
            points: points.to_vec(),
            bulges: Vec::new(),
            closed: false,
            width: 0.0,
        }),
        MLeaderPathType::Spline => {
            let degree = 3.min(points.len().saturating_sub(1).max(1)) as u32;
            Some(SemanticGeometry::Spline {
                degree,
                knots: Vec::new(),
                control_points: points.to_vec(),
                weights: Vec::new(),
                // A leader path is an open run from text to arrowhead.
                closed: false,
            })
        }
    }
}
pub(crate) fn length3(v: Point3) -> f64 {
    v.x.hypot(v.y).hypot(v.z)
}
/// Whether the plane frame is the default `+Z` frame (a non-default frame is
/// preserved but never applied by the display).
pub(crate) fn plane_is_identity(plane: &PlaneFrame) -> bool {
    let default = PlaneFrame::default();
    plane.normal_reversed == default.normal_reversed
        && plane.origin == default.origin
        && plane.u == default.u
        && plane.v == default.v
}
/// Whether a transform is a translation + rotation (no scale, no mirror).
pub(crate) fn is_rigid(transform: &Transform3) -> bool {
    let m = &transform.matrix;
    // Reject a perspective row or a non-affine homogeneous coordinate.
    if m[3][0].abs() > 1e-9
        || m[3][1].abs() > 1e-9
        || m[3][2].abs() > 1e-9
        || (m[3][3] - 1.0).abs() > 1e-9
    {
        return false;
    }
    let column = |index: usize| Point3 {
        x: m[0][index],
        y: m[1][index],
        z: m[2][index],
    };
    let c0 = column(0);
    let c1 = column(1);
    let c2 = column(2);
    let unit = |v: Point3| (length3(v) - 1.0).abs() <= 1e-9;
    let orthogonal = |a: Point3, b: Point3| (a.x * b.x + a.y * b.y + a.z * b.z).abs() <= 1e-9;
    unit(c0)
        && unit(c1)
        && unit(c2)
        && orthogonal(c0, c1)
        && orthogonal(c1, c2)
        && orthogonal(c0, c2)
        && transform.determinant() > 0.0
}
/// The rotation a rigid transform applies to the XY plane, in radians.
pub(crate) fn rotation_delta(transform: &Transform3) -> f64 {
    let v = transform.apply_vector(Point3 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    });
    v.y.atan2(v.x)
}
