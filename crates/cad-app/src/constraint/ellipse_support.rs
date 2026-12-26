#![allow(unused_imports, unused_macros)]
use super::*;

/// Read the supporting XY ellipse of one `SemanticGeometry::Ellipse` row.
///
/// PIERCE and TANGENT both treat a partial ellipse as a supporting curve:
/// `start` and `sweep` are not clamped, so the solved geometry may land
/// anywhere on the full support ellipse (unlike PIERCE on an ARC, which uses
/// the arc segment and clamps outside the sweep to the nearer endpoint as of
/// `.ymodel` minor 96). The ellipse's plane
/// must be parallel to XY (`normal` parallel to ±Z) and `major_axis` must lie
/// in that plane: the solver variable is a model XY point or line, so a tilted
/// ellipse has no support curve this 2D slice can represent. Degenerate or
/// non-finite frames are refused by name instead of feeding the solver a zero
/// or NaN axis; the caller picks the diagnostic code (`constraint.pierce_entities`
/// for PIERCE, `constraint.tangent_entities` for TANGENT).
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
        ..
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
    let b = a * ratio;
    if !(finite_center && parallel_z && in_plane && healthy_ratio && b.is_finite() && b > 1e-9) {
        return Err(invalid(
            code,
            format!(
                "entity {} needs a finite ELLIPSE in an XY-parallel plane with positive \
                 semi-axes (a={a}, b={b}), got center ({}, {}), normal ({}, {}, {}), \
                 major axis ({}, {}, {}) and ratio {ratio}",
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
    let e2 = [-e1[1], e1[0]];
    Ok(SelectedEllipse {
        entity: entity.clone(),
        center: [center.x, center.y],
        e1,
        e2,
        a,
        b,
    })
}
