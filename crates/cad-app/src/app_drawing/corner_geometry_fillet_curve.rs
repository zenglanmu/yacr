#![allow(unused_imports, unused_macros)]
use super::*;

/// Resolve one FILLET pick to the supported curve kinds.
///
/// A CIRCLE/ARC participant must store a `+Z` normal: imported curves preserve an
/// arbitrary extrusion normal whose angles are in that frame, and this construction
/// only models `+Z`; the refusal therefore also covers the line↔circle/arc form.
/// A SPLINE is expanded from its stored (possibly shorthand) definition exactly as
/// the tessellator does, and must be planar and parallel to the work plane.
pub(crate) fn fillet_curve(geometry: &SemanticGeometry) -> CadResult<Curve> {
    match geometry {
        SemanticGeometry::Line { start, end } => Ok(Curve::Line {
            start: *start,
            end: *end,
        }),
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            positive_z_normal(normal, "CIRCLE")?;
            Ok(Curve::Circle {
                center: *center,
                radius: *radius,
            })
        }
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            positive_z_normal(normal, "ARC")?;
            Ok(Curve::Arc {
                center: *center,
                radius: *radius,
                start: *start,
                sweep: *sweep,
            })
        }
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            positive_z_normal(normal, "ELLIPSE")?;
            let major_len = length(*major_axis);
            if !is_finite_point(*center)
                || !major_len.is_finite()
                || major_len <= 1e-9
                || !ratio.is_finite()
                || ratio.abs() <= 1e-9
                || !start.is_finite()
                || !sweep.is_finite()
                || sweep.abs() <= 1e-12
                || sweep.abs() > std::f64::consts::TAU + 1e-9
            {
                return Err(CadError::Unsupported(
                    "FILLET.degenerate_ellipse: the picked ELLIPSE has no finite, storable \
                     parametric span"
                        .into(),
                ));
            }
            if major_axis.z.abs() > 1e-9 * major_len {
                return Err(CadError::Unsupported(
                    "FILLET.unsupported_plane: the ELLIPSE major axis is not in the +Z work \
                     plane"
                        .into(),
                ));
            }
            let major = scale(*major_axis, 1.0 / major_len);
            let minor = normalize(cross(*normal, major));
            if !is_finite_point(minor) || length(minor) <= 1e-9 {
                return Err(CadError::Unsupported(
                    "FILLET.degenerate_ellipse: the picked ELLIPSE has no usable minor axis".into(),
                ));
            }
            Ok(Curve::Ellipse(EllipseCurve {
                center: *center,
                major,
                minor,
                a: major_len,
                b: major_len * ratio.abs(),
                start: *start,
                sweep: *sweep,
            }))
        }
        SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            ..
        } => Ok(Curve::Spline(SplineCurve::new(
            *degree,
            knots,
            control_points,
            weights,
        )?)),
        other => Err(CadError::Unsupported(format!(
            "FILLET.unsupported_pair: {} is not a supported FILLET participant (LINE, CIRCLE, \
             ARC, ELLIPSE and SPLINE are; a 2D polyline is the separate FILLET POLYLINE command)",
            class_name(other)
        ))),
    }
}
