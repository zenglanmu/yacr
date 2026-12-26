#![allow(unused_imports, unused_macros)]
use super::*;

/// Read the XY ellipse frame of one `SemanticGeometry::Ellipse` row.
///
/// TANGENT uses the supporting ellipse (the sweep is not clamped); PIERCE
/// uses the ellipse **arc segment** and clamps a point outside the signed
/// sweep to the nearer arc endpoint (`.ymodel` minor 97), so `start` and
/// `sweep` are carried through unchanged. The ellipse's plane must be
/// parallel to XY (`normal` parallel to ±Z) and `major_axis` must lie in that
/// plane: the solver variable is a model XY point or line, so a tilted
/// ellipse has no support curve this 2D slice can represent.
///
/// `e1` is the unit major direction in model XY; `e2` is the in-plane
/// `+90°` rotation `cross(normal, e1)` projected onto XY, i.e.
/// `(-e1.y, e1.x)` for a `+Z` normal and `(e1.y, -e1.x)` for a `-Z` normal.
/// That matches the entity parameterization `E(theta) = center + major *
/// cos(theta) * e1 + major * ratio * sin(theta) * e2` used by the ellipse
/// tessellation (the minor axis is `cross(normal, major_axis)`), so a partial
/// ellipse's `start`/`sweep` angle is measured in the same frame.
///
/// Degenerate or non-finite frames (including a non-finite `start`/`sweep`)
/// are refused by name instead of feeding the solver a zero or NaN axis; the
/// caller picks the diagnostic code (`constraint.pierce_entities` for PIERCE,
/// `constraint.tangent_entities` for TANGENT).
pub(crate) fn ellipse_support(entity: &DbEntity) -> CadResult<SelectedEllipse> {
    ellipse_support_with_code(entity, "constraint.pierce_entities")
}

/// [`ellipse_support`] with the caller's refusal code.
pub(crate) fn ellipse_support_with_code(
    entity: &DbEntity,
    code: &str,
) -> CadResult<SelectedEllipse> {
    let SemanticGeometry::Ellipse {
        center,
        normal,
        major_axis,
        ratio,
        start,
        sweep,
    } = &entity.geometry
    else {
        return Err(invalid(
            code,
            format!("entity {} is not an ELLIPSE", entity.id.0),
        ));
    };
    let finite_center = center.x.is_finite() && center.y.is_finite();
    let normal_len = normal.x.hypot(normal.y).hypot(normal.z);
    let parallel_z = normal.x.is_finite()
        && normal.y.is_finite()
        && normal.z.is_finite()
        && normal_len > 1e-9
        && normal.x.abs() <= 1e-9 * normal_len
        && normal.y.abs() <= 1e-9 * normal_len;
    let a = major_axis.x.hypot(major_axis.y).hypot(major_axis.z);
    let in_plane = a.is_finite() && a > 1e-9 && major_axis.z.abs() <= 1e-9 * a;
    let healthy_ratio = ratio.is_finite() && *ratio > 0.0;
    let healthy_angles = start.is_finite() && sweep.is_finite();
    let b = a * ratio;
    if !(finite_center
        && parallel_z
        && in_plane
        && healthy_ratio
        && healthy_angles
        && b.is_finite()
        && b > 1e-9)
    {
        return Err(invalid(
            code,
            format!(
                "entity {} needs a finite ELLIPSE in an XY-parallel plane with positive \
                 semi-axes (a={a}, b={b}) and finite start/sweep, got center ({}, {}), \
                 normal ({}, {}, {}), major axis ({}, {}, {}), ratio {ratio} and start/sweep \
                 ({start}, {sweep})",
                entity.id.0,
                center.x,
                center.y,
                normal.x,
                normal.y,
                normal.z,
                major_axis.x,
                major_axis.y,
                major_axis.z,
            ),
        ));
    }
    let e1 = [major_axis.x / a, major_axis.y / a];
    // The minor axis is `cross(normal, major)`; the sign of the normal's Z
    // component therefore flips which in-plane perpendicular is `theta = pi/2`.
    let sign = if normal.z >= 0.0 { 1.0 } else { -1.0 };
    let e2 = [-e1[1] * sign, e1[0] * sign];
    Ok(SelectedEllipse {
        entity: entity.clone(),
        center: [center.x, center.y],
        e1,
        e2,
        a,
        b,
        start: *start,
        sweep: *sweep,
    })
}
