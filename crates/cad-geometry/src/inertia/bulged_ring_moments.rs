#![allow(unused_imports, unused_macros)]
use super::*;

/// The **exact** planar moments of a closed, bulged planar ring in its own 2D
/// frame.
///
/// `flat[i]` are the ring's vertices in the 2D frame (`x` along `u`, `y` along
/// `v`) and `bulges[i]` the bulge of the segment `i → i + 1` (the last one
/// closing the ring), the `SemanticGeometry::Polyline` convention: one bulge per
/// vertex, no duplicated closing vertex, `bulge = tan(θ/4)`.
///
/// The straight-edge part is [`polygon_moments`]. Each nonzero bulge adds the
/// circular segment between its chord and its arc, exactly:
///
/// * the segment is the circular **sector** (angle `|θ|`, radius `R`) minus the
///   **isosceles triangle** over the same chord, so its moments about the arc
///   centre are `R⁴/4·(|θ|/2 ± sin(|θ|/2)cos(|θ|/2))` minus the triangle's
///   `R⁴·s·c³/2` and `R⁴·s³·c/6`;
/// * its centroid lies on the arc's apex direction at
///   `2R·sin³(|θ|/2) / (3(|θ|/2 − sin(|θ|/2)cos(|θ|/2)))` from the centre (the
///   classic `4R/3π` for a semicircle), and the centroidal tensor is then
///   rotated into the ring frame and shifted onto that centroid;
/// * a negative bulge mirrors the segment (its apex direction flips) and enters
///   with a **negative** signed area/moment, exactly as it subtracts from the
///   ring's area.
///
/// Returns `None` (never a guessed value) for a bulge/vertex count mismatch,
/// fewer than three vertices, a non-finite coordinate, or a degenerate chord
/// (zero length, or a sagitta that does not define a circle).
pub fn bulged_ring_moments(flat: &[[f64; 2]], bulges: &[f64]) -> Option<PlanarMoments> {
    if flat.len() != bulges.len() || flat.len() < 3 {
        return None;
    }
    if flat
        .iter()
        .any(|point| !point[0].is_finite() || !point[1].is_finite())
        || bulges.iter().any(|bulge| !bulge.is_finite())
    {
        return None;
    }
    let mut moments = polygon_moments(flat);
    for (index, bulge) in bulges.iter().enumerate() {
        if *bulge == 0.0 {
            continue;
        }
        let a = flat[index];
        let b = flat[(index + 1) % flat.len()];
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let chord = dx.hypot(dy);
        if !chord.is_finite() || chord <= 0.0 {
            return None;
        }
        let theta = 4.0 * bulge.atan();
        let half = 0.5 * theta;
        let sagitta = bulge * chord * 0.5;
        let radius = (chord * chord * 0.25 + sagitta * sagitta) / (2.0 * sagitta.abs());
        if !radius.is_finite() || radius <= 0.0 {
            return None;
        }
        let direction = [dx / chord, dy / chord];
        // A positive bulge bows to the **right** of the chord (the frame
        // `bulge_arc_geometry` and the tessellator use); `apex` points from the
        // chord to the arc, so the arc centre is on the opposite side.
        let left = [-direction[1], direction[0]];
        let side = if *bulge > 0.0 { 1.0 } else { -1.0 };
        let apex = [-left[0] * side, -left[1] * side];
        let center = [
            (a[0] + b[0]) * 0.5 - apex[0] * radius * half.cos(),
            (a[1] + b[1]) * 0.5 - apex[1] * radius * half.cos(),
        ];

        // The geometric (strictly positive) segment: angle |θ| in [0, 2π).
        let theta_abs = theta.abs();
        let alpha = 0.5 * theta_abs;
        let sin_a = alpha.sin();
        let cos_a = alpha.cos();
        let segment_area = if theta_abs < BULGE_SEGMENT_SERIES_RADIANS {
            // (R²/2)(θ − sinθ) = R²θ³/12·(1 − θ²/20 + θ⁴/840)
            radius * radius * theta_abs.powi(3) / 12.0
                * (1.0 - theta_abs * theta_abs / 20.0 + theta_abs.powi(4) / 840.0)
        } else {
            0.5 * radius * radius * (theta_abs - theta_abs.sin())
        };
        let y_c = if theta_abs < BULGE_SEGMENT_SERIES_RADIANS {
            // 4R sin³(θ/2) / (3(θ − sinθ)) → R(1 − 3θ²/40 + …)
            radius * (1.0 - 3.0 * theta_abs * theta_abs / 40.0)
        } else {
            2.0 * radius * sin_a.powi(3) / (3.0 * (alpha - sin_a * cos_a))
        };
        if !segment_area.is_finite() || !y_c.is_finite() {
            return None;
        }

        // Second moments of the segment about the arc centre, in the cap frame
        // (`x` along the chord, `y` along `apex`): sector minus triangle.
        let radius4 = radius.powi(4);
        let (centroidal_along_chord, centroidal_along_apex) =
            if alpha < CAP_SECOND_MOMENT_SERIES_RADIANS {
                // The closed forms below subtract two `O(R⁴α)` values to leave an
                // `O(R⁴α⁵)` one, so a shallow cap loses every digit there. These
                // are the Taylor series of the same two quantities
                // (`R⁴(2α⁵/15 − 4α⁷/63 + …)` and `R⁴(2α⁷/175 + …)`), i.e. exact
                // to double precision on this branch.
                (
                    radius4 * alpha.powi(5) * (2.0 / 15.0 - 4.0 * alpha * alpha / 63.0),
                    radius4 * alpha.powi(7) * (2.0 / 175.0),
                )
            } else {
                let about_chord =
                    radius4 * (0.25 * (alpha - sin_a * cos_a) - sin_a.powi(3) * cos_a / 6.0);
                let about_apex =
                    radius4 * (0.25 * (alpha + sin_a * cos_a) - 0.5 * sin_a * cos_a.powi(3));
                // About the segment's own centroid: the chord coordinate has a zero
                // centroid offset, so only the apex moment is shifted.
                (about_chord, about_apex - segment_area * y_c * y_c)
            };
        let segment_centroid = [center[0] + apex[0] * y_c, center[1] + apex[1] * y_c];

        // Rotate the centroidal tensor from the cap frame (chord, apex) into the
        // ring frame, then shift it onto the segment centroid. `direction` and
        // `apex` are orthonormal, so this is a pure rotation/reflection.
        let rotated_x = centroidal_along_chord * direction[0] * direction[0]
            + centroidal_along_apex * apex[0] * apex[0];
        let rotated_y = centroidal_along_chord * direction[1] * direction[1]
            + centroidal_along_apex * apex[1] * apex[1];
        let rotated_xy = centroidal_along_chord * direction[0] * direction[1]
            + centroidal_along_apex * apex[0] * apex[1];
        let [cx, cy] = segment_centroid;
        let sign = side;
        moments.area += sign * segment_area;
        moments.first_x += sign * segment_area * cx;
        moments.first_y += sign * segment_area * cy;
        moments.second_x += sign * (segment_area * cx * cx + rotated_x);
        moments.second_y += sign * (segment_area * cy * cy + rotated_y);
        moments.second_xy += sign * (segment_area * cx * cy + rotated_xy);
    }
    Some(moments)
}
/// Re-express moments measured in the `from` plane frame in the `to` frame.
///
/// The map between two orthonormal frames of the **same** plane is a rotation
/// (or, when the two `u × v` normals are antiparallel, a reflection) plus a
/// translation; applying that map to the moments is exact algebra, not a second
/// integration: every term is transformed by the parallel-axis theorem and by
/// the 2×2 rotation together. The result keeps the signed convention, and its
/// translation by `−1` is folded in — i.e. the returned moments are about
/// `to.origin`.
///
/// `None` when the two frames are not both orthonormal bases of the same plane
/// (`|det| != 1` within `1e-9`), or when a transformed moment is not finite.
pub fn reexpress(moments: PlanarMoments, from: WorkPlane, to: WorkPlane) -> Option<PlanarMoments> {
    if !moments.is_finite() {
        return None;
    }
    let uu = dot(from.u, to.u);
    let uv = dot(from.v, to.u);
    let vu = dot(from.u, to.v);
    let vv = dot(from.v, to.v);
    let determinant = uu * vv - uv * vu;
    if !determinant.is_finite() || (determinant.abs() - 1.0).abs() > 1e-9 {
        return None;
    }
    let offset = sub(from.origin, to.origin);
    let tx = dot(offset, to.u);
    let ty = dot(offset, to.v);
    let sign = if determinant < 0.0 { -1.0 } else { 1.0 };

    // A point of the region has `(x, y) = (uu·X + uv·Y + tx, vu·X + vv·Y + ty)`
    // in the target frame, where `(X, Y)` are its source-frame coordinates.
    let area = moments.area;
    let first_x = uu * moments.first_x + uv * moments.first_y + tx * area;
    let first_y = vu * moments.first_x + vv * moments.first_y + ty * area;
    let second_x = uu * uu * moments.second_x
        + 2.0 * uu * uv * moments.second_xy
        + uv * uv * moments.second_y
        + 2.0 * tx * first_x
        - tx * tx * area;
    let second_y = vu * vu * moments.second_x
        + 2.0 * vu * vv * moments.second_xy
        + vv * vv * moments.second_y
        + 2.0 * ty * first_y
        - ty * ty * area;
    let second_xy = uu * vu * moments.second_x
        + (uu * vv + uv * vu) * moments.second_xy
        + uv * vv * moments.second_y
        + tx * first_y
        + ty * first_x
        - tx * ty * area;
    let transformed = PlanarMoments {
        area: sign * area,
        first_x: sign * first_x,
        first_y: sign * first_y,
        second_x: sign * second_x,
        second_y: sign * second_y,
        second_xy: sign * second_xy,
    };
    transformed.is_finite().then_some(transformed)
}
