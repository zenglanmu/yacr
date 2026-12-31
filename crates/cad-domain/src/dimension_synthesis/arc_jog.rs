//! Arc-length and jogged large-radius dimension synthesis.
//!
//! These two subtypes were modelled upstream (`acadrust::entities::DimensionArc`
//! / `DimensionLargeRadial`) before the domain kind set covered them; the
//! synthesis mirrors the pre-P5a connector helpers, but now lives in the one
//! domain builder so creation and block-less import share it (ADR 0017 A.4
//! invariant 1).

#![allow(unused_imports, unused_macros)]
use super::*;

/// The positive counter-clockwise sweep of an arc-length dimension, matching
/// `acadrust::entities::DimensionArc::measurement()`: the raw parameter delta
/// is wrapped to `[0, 2π)`, an exact full turn stays `2π`, and two identical
/// parameters fall back to the angles of the two extension points.
fn arc_length_sweep(
    center: Point3,
    first_extension: Point3,
    second_extension: Point3,
    start: f64,
    end: f64,
) -> f64 {
    use std::f64::consts::TAU;
    let raw = end - start;
    let mut sweep = raw.rem_euclid(TAU);
    if sweep <= 1e-12 && raw.abs() > 1e-12 {
        sweep = TAU;
    }
    if sweep <= 1e-12 && raw.abs() <= 1e-12 {
        let first = (first_extension.y - center.y).atan2(first_extension.x - center.x);
        let second = (second_extension.y - center.y).atan2(second_extension.x - center.x);
        sweep = (second - first).rem_euclid(TAU);
    }
    sweep
}

/// Build the arc-length dimension geometry: the dimension arc at the
/// `arc_point` radius (or the measured radius when that location is absent),
/// the two extension connectors, tangential arrows, the optional leader line
/// and the centred measurement text.
#[allow(clippy::too_many_arguments)]
pub(crate) fn arc_length_synthesis(
    center: Point3,
    first_extension: Point3,
    second_extension: Point3,
    arc_point: Point3,
    radius: f64,
    start: f64,
    end: f64,
    has_leader: bool,
    first_leader: Point3,
    second_leader: Point3,
    normal: Point3,
    style: &DimensionStyleValues,
) -> Option<SynthesizedDimension> {
    if !is_finite_point(center)
        || !is_finite_point(first_extension)
        || !is_finite_point(second_extension)
        || !is_finite_point(arc_point)
        || !is_finite_point(normal)
        || !radius.is_finite()
        || radius <= 1e-12
        || !start.is_finite()
        || !end.is_finite()
    {
        return None;
    }
    let sweep = arc_length_sweep(center, first_extension, second_extension, start, end);
    if !sweep.is_finite() || sweep <= 1e-12 {
        return None;
    }
    let measured_radius = radius;
    let location_radius = distance(center, arc_point);
    let dimension_radius = if location_radius.is_finite() && location_radius > 1e-12 {
        location_radius
    } else {
        measured_radius
    };
    let dir_at = |angle: f64| Point3 {
        x: angle.cos(),
        y: angle.sin(),
        z: 0.0,
    };
    let end1 = add(center, scale(dir_at(start), dimension_radius));
    let end2 = add(center, scale(dir_at(start + sweep), dimension_radius));
    let mut children = vec![SemanticGeometry::Arc {
        center,
        normal,
        radius: dimension_radius,
        start,
        sweep,
    }];
    for (point, foot) in [(first_extension, end1), (second_extension, end2)] {
        if let Some(line) = line_between(point, foot) {
            children.push(line);
        }
    }
    if has_leader && is_finite_point(first_leader) && is_finite_point(second_leader) {
        if let Some(line) = line_between(first_leader, second_leader) {
            children.push(line);
        }
    }
    if style.arrow_size > 1e-9 {
        let t1 = Point3 {
            x: -dir_at(start).y,
            y: dir_at(start).x,
            z: 0.0,
        };
        let t2 = Point3 {
            x: -dir_at(start + sweep).y,
            y: dir_at(start + sweep).x,
            z: 0.0,
        };
        children.push(arrowhead(end1, scale(t1, -1.0), style.arrow_size));
        children.push(arrowhead(end2, t2, style.arrow_size));
    }
    let middle = start + sweep / 2.0;
    let mid = dir_at(middle);
    let text_position = add(
        center,
        scale(
            mid,
            dimension_radius + style.text_gap + style.text_height * 0.5,
        ),
    );
    Some(SynthesizedDimension {
        children,
        // Upstream `DimensionArc::measurement()` uses the measured arc radius
        // (the first extension point), independent of the dimension-arc
        // location point.
        measurement: measured_radius * sweep,
        text_position,
        text_rotation: readable_angle(middle),
    })
}

/// Build the jogged / large-radius radial dimension geometry.
///
/// The radial leader runs from the override centre (or the definition point
/// when no override centre was supplied) to the jog point; the jog segment
/// leaves the jog point along `jog_angle` for the jog-to-chord distance, and a
/// connector closes any remaining gap to the chord point. The measurement is
/// the upstream `definition_point.distance(chord_point)`.
pub(crate) fn large_radial_synthesis(
    definition: Point3,
    chord: Point3,
    override_center: Point3,
    jog: Point3,
    jog_angle: f64,
    style: &DimensionStyleValues,
) -> Option<SynthesizedDimension> {
    if !is_finite_point(definition)
        || !is_finite_point(chord)
        || !is_finite_point(override_center)
        || !is_finite_point(jog)
        || !jog_angle.is_finite()
    {
        return None;
    }
    let measurement = distance(definition, chord);
    if !measurement.is_finite() || measurement <= 1e-12 {
        return None;
    }
    let center = if length(override_center) > 1e-9 {
        override_center
    } else {
        definition
    };
    let mut children = Vec::new();
    let chord_length = distance(jog, chord);
    let jog_end = if chord_length > 1e-9 {
        add(
            jog,
            scale(
                Point3 {
                    x: jog_angle.cos(),
                    y: jog_angle.sin(),
                    z: 0.0,
                },
                chord_length,
            ),
        )
    } else {
        chord
    };
    if let Some(line) = line_between(jog, jog_end) {
        children.push(line);
    }
    if let Some(line) = line_between(jog_end, chord) {
        children.push(line);
    }
    if let Some(line) = line_between(center, jog) {
        children.push(line);
    }
    let text_position = scale(add(jog, chord), 0.5);
    let text_rotation = if distance(jog, chord) > 1e-9 {
        readable_angle((chord.y - jog.y).atan2(chord.x - jog.x))
    } else {
        0.0
    };
    let _ = style;
    Some(SynthesizedDimension {
        children,
        measurement,
        text_position,
        text_rotation,
    })
}
