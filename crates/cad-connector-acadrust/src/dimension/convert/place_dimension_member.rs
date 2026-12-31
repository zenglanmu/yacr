#![allow(unused_imports, unused_macros)]
use super::*;

/// Place one expanded picture-block member under the dimension's block
/// insertion transform.
///
/// `Text` is placed here because the general transform surface refuses a
/// standalone `Text` entity; the other kinds use the shared transform. A kind
/// the shared transform refuses yields `None`, so the caller refuses the whole
/// dimension (never a partially placed picture).
pub(crate) fn place_dimension_member(
    geometry: SemanticGeometry,
    transform: &Transform3,
) -> Option<SemanticGeometry> {
    if let SemanticGeometry::Text {
        text,
        position,
        style,
        height,
        rotation,
        font,
        h_align,
        v_align,
        wrap_width,
        width_factor,
        line_spacing,
        mirrored: false,
    } = geometry
    {
        let scale = transform.max_scale();
        if !scale.is_finite() {
            return None;
        }
        let v = transform.apply_vector(Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        });
        let delta = v.y.atan2(v.x);
        return Some(SemanticGeometry::Text {
            text,
            position: transform.apply_point(position),
            style,
            height: height * scale,
            rotation: rotation + delta,
            font,
            h_align,
            v_align,
            // Keep the boundary on the same footing as `height`: it is a
            // world-space length, so the placement scale applies to it.
            wrap_width: wrap_width.map(|width| width * scale),
            // A dimensionless stretch is unchanged by the placement scale.
            width_factor,
            // Both halves of the spacing are dimensionless ratios.
            line_spacing,
            mirrored: false,
        });
    }
    cad_db::transform_geometry(&geometry, transform).ok()
}
/// Map an acadrust dimension to the domain definition points (ADR 0017 A.3).
///
/// Returns `None` for a subtype the domain variant does not model (defensive;
/// every `Dimension` variant acadrust exposes now maps).
pub(crate) fn dimension_definition(d: &Dimension) -> Option<DimensionDefinition> {
    let base = d.base();
    let text_middle = p3(base.text_middle_point);
    let text_rotation = base.text_rotation;
    let normal = p3(base.normal);
    let definition = match d {
        Dimension::Aligned(a) => DimensionDefinition {
            kind: DimensionKind::Aligned,
            points: DimensionPoints::Linear {
                first: p3(a.first_point),
                second: p3(a.second_point),
                dimension_line: p3(a.definition_point),
            },
            text_middle,
            text_rotation,
            normal,
        },
        Dimension::Linear(l) => DimensionDefinition {
            kind: DimensionKind::Linear {
                rotation: l.rotation,
            },
            points: DimensionPoints::Linear {
                first: p3(l.first_point),
                second: p3(l.second_point),
                dimension_line: p3(l.definition_point),
            },
            text_middle,
            text_rotation,
            normal,
        },
        Dimension::Radius(r) => DimensionDefinition {
            kind: DimensionKind::Radius,
            points: DimensionPoints::Radial {
                center: p3(r.angle_vertex),
                point_on_arc: p3(r.definition_point),
                leader_length: r.leader_length,
            },
            text_middle,
            text_rotation,
            normal,
        },
        Dimension::Diameter(dd) => DimensionDefinition {
            kind: DimensionKind::Diameter,
            points: DimensionPoints::Radial {
                // ADR 0017 A.3 group order: acadrust's reader fills
                // `definition_point` from group 10 (the chord point's
                // **opposite**) and `angle_vertex` from group 15 (the first
                // chord point), so the domain's group-10 slot (`center`) takes
                // `definition_point` and `point_on_arc` takes `angle_vertex`.
                center: p3(dd.definition_point),
                point_on_arc: p3(dd.angle_vertex),
                leader_length: dd.leader_length,
            },
            text_middle,
            text_rotation,
            normal,
        },
        Dimension::Angular2Ln(a) => DimensionDefinition {
            kind: DimensionKind::Angular2Ln,
            points: DimensionPoints::Angular2Ln {
                line1_start: p3(a.first_point),
                line1_end: p3(a.second_point),
                line2_start: p3(a.angle_vertex),
                line2_end: p3(a.definition_point),
                arc_point: p3(a.dimension_arc),
            },
            text_middle,
            text_rotation,
            normal,
        },
        Dimension::Angular3Pt(a) => DimensionDefinition {
            kind: DimensionKind::Angular3Pt,
            points: DimensionPoints::Angular3Pt {
                vertex: p3(a.angle_vertex),
                first: p3(a.first_point),
                second: p3(a.second_point),
                arc_point: p3(a.definition_point),
            },
            text_middle,
            text_rotation,
            normal,
        },
        Dimension::Ordinate(o) => DimensionDefinition {
            kind: DimensionKind::Ordinate {
                x_ordinate: o.is_ordinate_type_x,
            },
            points: DimensionPoints::Ordinate {
                feature: p3(o.feature_location),
                leader_end: p3(o.leader_endpoint),
                base: p3(o.definition_point),
            },
            text_middle,
            text_rotation,
            normal,
        },
        Dimension::Arc(a) => {
            let center = p3(a.center_point);
            let first_extension = p3(a.first_extension_point);
            DimensionDefinition {
                kind: DimensionKind::ArcLength {
                    radius: cad_geometry::distance(center, first_extension),
                    start_angle: a.arc_start_parameter,
                    end_angle: a.arc_end_parameter,
                    is_partial: a.is_partial,
                    has_leader: a.has_leader,
                },
                points: DimensionPoints::ArcLength {
                    center,
                    first_extension,
                    second_extension: p3(a.second_extension_point),
                    arc_point: p3(a.definition_point),
                    first_leader: p3(a.first_leader_point),
                    second_leader: p3(a.second_leader_point),
                },
                text_middle,
                text_rotation,
                normal,
            }
        }
        Dimension::LargeRadial(lr) => DimensionDefinition {
            kind: DimensionKind::LargeRadial {
                jog_angle: lr.jog_angle,
            },
            points: DimensionPoints::LargeRadial {
                definition: p3(lr.definition_point),
                chord: p3(lr.chord_point),
                override_center: p3(lr.override_center),
                jog: p3(lr.jog_point),
            },
            text_middle,
            text_rotation,
            normal,
        },
        _ => return None,
    };
    Some(definition)
}
