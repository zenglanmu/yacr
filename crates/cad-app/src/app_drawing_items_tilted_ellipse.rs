//! Projected-ellipse planning for `DRAWMODELITEMS` on a tilted (non-facing,
//! non-edge-on) full model ELLIPSE: the dimension sits at the major axis of
//! the projected ellipse while the `Ø` text keeps the true model major
//! diameter `2·|major_axis|`. The facing ellipse path stays in
//! `app_drawing_items_model` and calls the unchanged
//! `plan_ellipse_major_dimension`; this module only runs for the tilted case.

use crate::app_drawing_items_model::rotate_view_vector;
use crate::app_drawing_sheet::{plan_ellipse_major_dimension_with_diameter, EllipseMajorPlanned};
use cad_domain::{Point3, Transform3};

/// Plan one dimension for a tilted (non-facing, non-edge-on) full model
/// ELLIPSE at the position of its projected ellipse, keeping the true model
/// major diameter as the value text. The projected semi-axes are the singular
/// values of `A = [u_view, w_view]` (columns of the view-plane linear
/// projection of the 3D major/minor axis vectors), i.e. the eigenvalues of
/// `C = A Aᵀ = [[c11, c12], [c12, c22]]`: `λ1 ≥ λ2` with
/// `λ = ((c11 + c22) ± sqrt((c11 - c22)² + 4·c12²)) / 2`, semi-major
/// `σ1 = sqrt(λ1)`, projected ratio `σ2 / σ1`, and the paper direction is the
/// eigenvector of `λ1`. Returns `None` for degenerate input so the caller
/// skips the item (the same per-item skip rule as the shared helper errors).
#[allow(clippy::too_many_arguments)]
pub(crate) fn plan_tilted_ellipse_dimension(
    center: &Point3,
    normal: &Point3,
    major_axis: &Point3,
    ratio: f64,
    start: f64,
    sweep: f64,
    rotation: &Transform3,
    extra_rotation: Option<(f64, (f64, f64))>,
    view_center: Point3,
    view_normal: Point3,
    viewport: &cad_representation::layout::ViewportTransform,
) -> Option<(EllipseMajorPlanned, f64)> {
    if !(center.x.is_finite() && center.y.is_finite() && center.z.is_finite()) {
        return None;
    }
    if !(ratio.is_finite() && ratio > 0.0 && ratio <= 1.0) {
        return None;
    }
    if !(start.is_finite() && sweep.is_finite()) {
        return None;
    }
    if sweep.abs() < std::f64::consts::TAU - crate::FULL_TURN_TOLERANCE_RADIANS {
        return None;
    }
    let u_len =
        (major_axis.x * major_axis.x + major_axis.y * major_axis.y + major_axis.z * major_axis.z)
            .sqrt();
    if !(u_len.is_finite() && u_len > 1e-9) {
        return None;
    }
    let true_diameter = u_len * 2.0;
    if !(true_diameter.is_finite() && true_diameter > 0.0) {
        return None;
    }
    // Edge-on plane: the projected image is a line segment.
    let normal_len = view_normal.x.hypot(view_normal.y).hypot(view_normal.z);
    if !(normal_len.is_finite() && normal_len > 1e-12) {
        return None;
    }
    if (view_normal.z / normal_len).abs() <= 1e-9 {
        return None;
    }
    // 3D minor-axis vector `w = ratio * |u| * normalize(normal × u)`.
    let cross = Point3 {
        x: normal.y * major_axis.z - normal.z * major_axis.y,
        y: normal.z * major_axis.x - normal.x * major_axis.z,
        z: normal.x * major_axis.y - normal.y * major_axis.x,
    };
    let cross_len = cross.x.hypot(cross.y).hypot(cross.z);
    if !(cross_len.is_finite() && cross_len > 1e-12) {
        return None;
    }
    let w_scale = ratio * u_len / cross_len;
    let minor = Point3 {
        x: cross.x * w_scale,
        y: cross.y * w_scale,
        z: cross.z * w_scale,
    };
    // View-plane linear projection (drop z) plus the optional extra in-paper
    // rotation of the `DRAWVIEW ... ROTATE` copy.
    let project_axis = |axis: Point3| {
        let rotated = rotation.apply_vector(axis);
        let flattened = Point3 {
            x: rotated.x,
            y: rotated.y,
            z: 0.0,
        };
        rotate_view_vector(flattened, extra_rotation)
    };
    let u_view = project_axis(*major_axis);
    let w_view = project_axis(minor);
    let (a11, a21, a12, a22) = (u_view.x, u_view.y, w_view.x, w_view.y);
    let c11 = a11 * a11 + a12 * a12;
    let c22 = a21 * a21 + a22 * a22;
    let c12 = a11 * a21 + a12 * a22;
    let discriminant = ((c11 - c22) * (c11 - c22) + 4.0 * c12 * c12).sqrt();
    if !(discriminant.is_finite() && c11.is_finite() && c22.is_finite() && c12.is_finite()) {
        return None;
    }
    let lambda1 = (c11 + c22 + discriminant) / 2.0;
    let lambda2 = (c11 + c22 - discriminant) / 2.0;
    let sigma1 = lambda1.max(0.0).sqrt();
    if !(sigma1.is_finite() && sigma1 > 1e-9) {
        return None;
    }
    let projected_ratio = (lambda2.max(0.0).sqrt() / sigma1).min(1.0);
    if !(projected_ratio.is_finite() && projected_ratio > 0.0) {
        return None;
    }
    // Eigenvector of `λ1`; pick the algebraically stable of the two forms
    // `(c12, λ1 - c11)` / `(λ1 - c22, c12)`.
    let (mut ex, mut ey) = if c12.abs() > 1e-12 {
        let candidate_a = (c12, lambda1 - c11);
        let candidate_b = (lambda1 - c22, c12);
        if candidate_a.0.hypot(candidate_a.1) >= candidate_b.0.hypot(candidate_b.1) {
            candidate_a
        } else {
            candidate_b
        }
    } else if c11 >= c22 {
        (1.0, 0.0)
    } else {
        (0.0, 1.0)
    };
    let eigen_len = ex.hypot(ey);
    if !(eigen_len.is_finite() && eigen_len > 1e-12) {
        return None;
    }
    ex /= eigen_len;
    ey /= eigen_len;
    let view_major = Point3 {
        x: sigma1 * ex,
        y: sigma1 * ey,
        z: 0.0,
    };
    let paper_normal = Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };
    let planned = plan_ellipse_major_dimension_with_diameter(
        &view_center,
        &paper_normal,
        &view_major,
        projected_ratio,
        0.0,
        std::f64::consts::TAU,
        true_diameter,
        viewport,
    )
    .ok()?;
    Some((planned, projected_ratio))
}
