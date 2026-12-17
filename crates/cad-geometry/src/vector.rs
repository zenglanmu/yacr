//! vector module.

use super::*;

pub fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}

pub fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

pub fn scale(a: Point3, s: f64) -> Point3 {
    Point3 {
        x: a.x * s,
        y: a.y * s,
        z: a.z * s,
    }
}

pub fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

pub fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

pub fn length(a: Point3) -> f64 {
    a.x.hypot(a.y).hypot(a.z)
}

pub fn distance(a: Point3, b: Point3) -> f64 {
    length(sub(a, b))
}

pub fn normalize(a: Point3) -> Point3 {
    let l = length(a);
    if l < 1e-24 {
        a
    } else if l.is_infinite() && is_finite(a) {
        // A finite vector can have a norm beyond f64's range. Scale its
        // components first so its direction remains representable.
        let max_component = a.x.abs().max(a.y.abs()).max(a.z.abs());
        normalize(Point3 {
            x: a.x / max_component,
            y: a.y / max_component,
            z: a.z / max_component,
        })
    } else {
        Point3 {
            x: a.x / l,
            y: a.y / l,
            z: a.z / l,
        }
    }
}

pub fn is_finite(p: Point3) -> bool {
    p.x.is_finite() && p.y.is_finite() && p.z.is_finite()
}

/// The eigen-decomposition of the symmetric 2×2 matrix `[[a, b], [b, c]]`.
///
/// This is the crate's **single** 2×2 symmetric eigen-solver: the affine
/// ellipse decomposition ([`crate::transform`]'s `MᵀM`) and the planar inertia
/// tensor ([`crate::PlanarInertia::principal`]) both use it, so their
/// conventions cannot drift.
///
/// Both eigenvalues are returned in descending order and the eigenvector is the
/// **unit** direction of the `major` one. `minor` is clamped at `0.0`: a
/// negative value there is a rounding error of a semi-definite matrix, never a
/// real negative second moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SymmetricEigen2 {
    /// The larger eigenvalue (unclamped; the affine ellipse path needs the raw
    /// value to detect a fully collapsed plane).
    pub major: f64,
    /// The smaller eigenvalue, clamped at `0.0`.
    pub minor: f64,
    /// A unit eigenvector `(x, y)` for `major`.
    pub axis: (f64, f64),
}

pub(crate) fn symmetric_eigen_2x2(a: f64, b: f64, c: f64) -> SymmetricEigen2 {
    let trace = a + c;
    let diff = a - c;
    let disc = (diff * diff + 4.0 * b * b).sqrt();
    let major = 0.5 * (trace + disc);
    let minor = (0.5 * (trace - disc)).max(0.0);
    // Eigenvector of the larger eigenvalue. With `b != 0` the first row
    // `(a, b)` is guaranteed nonzero, so `(b, major − a)` is an eigenvector; for
    // `b == 0` the matrix is already diagonal.
    let axis = if b.abs() > 1e-300 {
        let len = (b * b + (major - a) * (major - a)).sqrt();
        if len > 1e-300 {
            (b / len, (major - a) / len)
        } else {
            (1.0, 0.0)
        }
    } else if a >= c {
        (1.0, 0.0)
    } else {
        (0.0, 1.0)
    };
    SymmetricEigen2 { major, minor, axis }
}

/// Whether every scalar and point in `geometry` is finite.
///
/// Used after a transform to refuse poisoned output (audit B12/B23).
pub fn geometry_is_finite(geometry: &SemanticGeometry) -> bool {
    use SemanticGeometry as G;
    let finite = |p: Point3| is_finite(p);
    let all_points = |pts: &[Point3]| pts.iter().all(|p| finite(*p));
    match geometry {
        G::Line { start, end } => finite(*start) && finite(*end),
        G::Polyline { points, bulges, .. } => {
            all_points(points) && bulges.iter().all(|b| b.is_finite())
        }
        G::Circle {
            center,
            normal,
            radius,
        } => finite(*center) && finite(*normal) && radius.is_finite(),
        G::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            finite(*center)
                && finite(*normal)
                && radius.is_finite()
                && start.is_finite()
                && sweep.is_finite()
        }
        G::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            finite(*center)
                && finite(*normal)
                && finite(*major_axis)
                && ratio.is_finite()
                && start.is_finite()
                && sweep.is_finite()
        }
        G::Spline {
            knots,
            control_points,
            weights,
            ..
        } => {
            all_points(control_points)
                && knots.iter().all(|k| k.is_finite())
                && weights.iter().all(|w| w.is_finite())
        }
        G::Point(p) => finite(*p),
        G::Mesh(m) => {
            all_points(&m.vertices)
                && m.normals.iter().all(|n| finite(*n))
                && m.triangles
                    .iter()
                    .all(|t| t.iter().all(|i| (*i as usize) < m.vertices.len()))
        }
        G::Body3d(body) => {
            all_points(&body.display.mesh.vertices)
                && body.display.mesh.normals.iter().all(|n| finite(*n))
                && body.display.mesh.triangles.iter().all(|t| {
                    t.iter()
                        .all(|i| (*i as usize) < body.display.mesh.vertices.len())
                })
                && body
                    .display
                    .edges
                    .iter()
                    .all(|edge| edge.len() >= 2 && all_points(edge))
                && body
                    .display
                    .tolerance
                    .is_none_or(|tolerance| tolerance.is_finite() && tolerance > 0.0)
        }
        G::Insert { transform, .. } => transform.matrix.iter().flatten().all(|v| v.is_finite()),
        // ADR-0055: the definition's placement must be finite, including the
        // oblique angle and both dimensionless ratios the layout multiplies by.
        G::AttributeDefinition(definition) => {
            let text = &definition.text;
            finite(text.position)
                && text.height.is_finite()
                && text.rotation.is_finite()
                && text.oblique.is_finite()
                && text.width_factor.is_finite()
                && text.line_spacing.factor.is_finite()
                && text.wrap_width.is_none_or(|width| width.is_finite())
        }
        G::Text {
            position,
            height,
            rotation,
            ..
        } => finite(*position) && height.is_finite() && rotation.is_finite(),
        G::Shape {
            position,
            size,
            rotation,
            ..
        } => finite(*position) && size.is_finite() && rotation.is_finite(),
        G::Opaque { .. } => true,
        G::PointCloud {
            transform,
            bounds_min,
            bounds_max,
            ..
        } => {
            transform.matrix.iter().flatten().all(|v| v.is_finite())
                && finite(*bounds_min)
                && finite(*bounds_max)
        }
        G::Image {
            origin,
            u,
            v,
            pixels,
            ..
        } => finite(*origin) && finite(*u) && finite(*v) && pixels.iter().all(|p| p.is_finite()),
        G::Mask { boundary, .. } => all_points(boundary),
        G::Compound(children) => children.iter().all(geometry_is_finite),
        // A multileader is finite when its style snapshot, text, roots, lines,
        // plane and every display child are finite; the display alone would miss
        // a poisoned vertex the next transform/export reads (ADR 0019 C).
        G::MultiLeader(multileader) => {
            let style = multileader.style();
            let text = multileader.text();
            let plane = multileader.plane();
            style.landing_distance.is_finite()
                && style.landing_gap.is_finite()
                && style.arrowhead_size.is_finite()
                && style.text_height.is_finite()
                && style.scale_factor.is_finite()
                && finite(text.location)
                && text.rotation.is_finite()
                && text.height.is_finite()
                && text.width.is_finite()
                && multileader.roots().iter().all(|root| {
                    finite(root.landing_point)
                        && finite(root.dogleg_vector)
                        && root.dogleg_length.is_finite()
                })
                && multileader
                    .lines()
                    .iter()
                    .all(|line| all_points(&line.points) && line.arrowhead_size.is_finite())
                && finite(plane.origin)
                && finite(plane.u)
                && finite(plane.v)
                && multileader.display().iter().all(geometry_is_finite)
        }
        // A dimension is only finite when its definition points, its measurement
        // and every display child are finite; checking the display alone would
        // miss a poisoned definition point that the next transform/export reads
        // (review N8).
        G::Dimension(dimension) => {
            let definition = dimension.definition();
            definition.is_consistent()
                && definition.text_rotation.is_finite()
                && dimension.measurement().is_finite()
                && dimension.display().iter().all(geometry_is_finite)
        }
        // A hatch is finite when its plane, every loop vertex/bulge, every seed
        // and every display child are finite (the display alone would miss a
        // poisoned loop the next transform/export reads).
        G::Hatch(hatch) => {
            let plane = hatch.plane();
            finite(plane.normal)
                && plane.elevation.is_finite()
                && hatch.loops().iter().all(|loop_| {
                    loop_
                        .points
                        .iter()
                        .all(|p| p[0].is_finite() && p[1].is_finite())
                        && loop_.bulges.iter().all(|b| b.is_finite())
                })
                && hatch
                    .seeds()
                    .iter()
                    .all(|p| p[0].is_finite() && p[1].is_finite())
                && hatch.display().iter().all(geometry_is_finite)
        }
        // A table is finite when its plane frame, every stored width/height/text
        // height/border spacing and every display child are finite.
        G::Table(table) => {
            let frame = table.frame();
            finite(frame.origin)
                && finite(frame.horizontal)
                && finite(frame.normal)
                && table
                    .columns()
                    .iter()
                    .all(|column| column.width.is_finite())
                && table.rows().iter().all(|row| {
                    row.height.is_finite()
                        && row.cells.iter().all(|cell| {
                            cell.text_height.is_finite()
                                && cell.borders.top.double_spacing.is_finite()
                                && cell.borders.right.double_spacing.is_finite()
                                && cell.borders.bottom.double_spacing.is_finite()
                                && cell.borders.left.double_spacing.is_finite()
                        })
                })
                && table.display().iter().all(geometry_is_finite)
        }
    }
}
