#![allow(unused_imports, unused_macros)]
use super::*;

/// Build the subtype geometry from a definition and style.
///
/// Fails with [`CadError::InvalidInput`] when the subtype and its point slots
/// disagree, a point is non-finite, or the geometry is degenerate.
pub(crate) fn synthesize(
    definition: &DimensionDefinition,
    style: &DimensionStyleValues,
) -> CadResult<SynthesizedDimension> {
    if !definition.is_consistent() {
        return Err(CadError::InvalidInput(
            "dimension definition is inconsistent (subtype/point mismatch or non-finite point)"
                .to_string(),
        ));
    }
    let synthesized = match (definition.kind, &definition.points) {
        (
            DimensionKind::Linear { rotation },
            DimensionPoints::Linear {
                first,
                second,
                dimension_line,
            },
        ) => linear_synthesis(
            *first,
            *second,
            *dimension_line,
            Point3 {
                x: rotation.cos(),
                y: rotation.sin(),
                z: 0.0,
            },
            style,
        ),
        (
            DimensionKind::Aligned,
            DimensionPoints::Linear {
                first,
                second,
                dimension_line,
            },
        ) => {
            let direction = normalize(sub(*second, *first));
            linear_synthesis(*first, *second, *dimension_line, direction, style)
        }
        (
            DimensionKind::Radius,
            DimensionPoints::Radial {
                center,
                point_on_arc,
                ..
            },
        ) => radial_synthesis(*center, *point_on_arc, *center, false, style),
        (
            DimensionKind::Diameter,
            DimensionPoints::Radial {
                center,
                point_on_arc,
                ..
            },
        ) => radial_synthesis(
            // Group 10 is the opposite chord point; the true centre (and thus the
            // DIMCEN mark centre) is the midpoint of the two chord points (B1).
            *center,
            *point_on_arc,
            scale(add(*center, *point_on_arc), 0.5),
            true,
            style,
        ),
        (
            DimensionKind::Angular2Ln,
            DimensionPoints::Angular2Ln {
                line1_start,
                line1_end,
                line2_start,
                line2_end,
                arc_point,
            },
        ) => angular_lines_synthesis(
            // U-8 resolved in P5e: line 1 is groups 13->14, line 2 is 15->10, the
            // vertex is the intersection of the two infinite lines, and group 16
            // selects the measured sector. Pinned against the committed QCAD
            // angular fixtures (see `angular_lines_synthesis`).
            *line1_start,
            *line1_end,
            *line2_start,
            *line2_end,
            *arc_point,
            definition.normal,
            style,
        ),
        (
            DimensionKind::Angular3Pt,
            DimensionPoints::Angular3Pt {
                vertex,
                first,
                second,
                arc_point,
            },
        ) => angular_synthesis(
            *vertex,
            *first,
            *second,
            *arc_point,
            definition.normal,
            style,
        ),
        (
            DimensionKind::Ordinate { x_ordinate },
            DimensionPoints::Ordinate {
                feature,
                leader_end,
                base,
            },
        ) => ordinate_synthesis(*feature, *leader_end, *base, x_ordinate),
        (
            DimensionKind::ArcLength {
                radius,
                start_angle,
                end_angle,
                has_leader,
                ..
            },
            DimensionPoints::ArcLength {
                center,
                first_extension,
                second_extension,
                arc_point,
                first_leader,
                second_leader,
            },
        ) => arc_length_synthesis(
            *center,
            *first_extension,
            *second_extension,
            *arc_point,
            *radius,
            *start_angle,
            *end_angle,
            *has_leader,
            *first_leader,
            *second_leader,
            definition.normal,
            style,
        ),
        (
            DimensionKind::LargeRadial { jog_angle },
            DimensionPoints::LargeRadial {
                definition: definition_point,
                chord,
                override_center,
                jog,
            },
        ) => large_radial_synthesis(
            *definition_point,
            *chord,
            *override_center,
            *jog,
            *jog_angle,
            style,
        ),
        _ => None,
    };
    synthesized.ok_or_else(|| CadError::InvalidInput("dimension points are degenerate".to_string()))
}
/// Recompute a dimension's raw measurement from its definition alone.
pub(crate) fn compute_measurement(
    definition: &DimensionDefinition,
    style: &DimensionStyleValues,
) -> CadResult<f64> {
    Ok(synthesize(definition, style)?.measurement)
}
