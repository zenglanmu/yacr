#![allow(unused_imports, unused_macros)]
use super::*;

/// Angular dimension between two **lines** (two-line form, ADR 0017 U-8).
///
/// Line 1 is `line1_start -> line1_end` (DXF groups 13/14), line 2 is
/// `line2_start -> line2_end` (groups 15/10). The vertex is the **intersection
/// of the two infinite lines**, and `arc_point` (group 16) selects which of the
/// four angles is measured. This reading is pinned against the committed QCAD
/// fixtures (`entities.dxf` `*D65`, `example01.dxf` `*D6`, …): the group-42
/// radians and the anonymous block's ARC centre both match it, and acadrust's
/// own reader/`measurement_radians` implementation agrees.
///
/// Returns `None` for a degenerate line, parallel/collinear lines (no vertex), or
/// an `arc_point` at the vertex (no sector direction).
#[allow(clippy::too_many_arguments)]
pub fn angular_lines_synthesis(
    line1_start: Point3,
    line1_end: Point3,
    line2_start: Point3,
    line2_end: Point3,
    arc_point: Point3,
    normal: Point3,
    style: &DimensionStyleValues,
) -> Option<SynthesizedDimension> {
    if !is_finite_point(line1_start)
        || !is_finite_point(line1_end)
        || !is_finite_point(line2_start)
        || !is_finite_point(line2_end)
        || !is_finite_point(arc_point)
    {
        return None;
    }
    let d1 = sub(line1_end, line1_start);
    let d2 = sub(line2_end, line2_start);
    if length(d1) < 1e-9 || length(d2) < 1e-9 {
        return None;
    }
    let vertex = line_intersection(line1_start, d1, line2_start, d2)?;
    if !is_finite_point(vertex) {
        return None;
    }
    let selector = sub(arc_point, vertex);
    if length(selector) < 1e-9 {
        return None;
    }
    let u1 = normalize(d1);
    let u2 = normalize(d2);
    let selector_angle = selector.y.atan2(selector.x);
    // Each line contributes two opposite boundary rays. The four angle sectors
    // are the counter-clockwise sweeps of at most PI from one boundary ray to the
    // other line's boundary ray; the sector containing the arc location is the one
    // dimensioned. A sector may start on either line, so both orders are tried. A
    // location on a boundary belongs to the sector that starts at it (the same
    // convention the three-point form uses).
    let rays1 = [u1, scale(u1, -1.0)];
    let rays2 = [u2, scale(u2, -1.0)];
    let mut chosen = None;
    for (start_is_line1, starts, ends) in [(true, &rays1, &rays2), (false, &rays2, &rays1)] {
        for start_ray in starts {
            for end_ray in ends {
                let sweep =
                    wrap_positive(end_ray.y.atan2(end_ray.x) - start_ray.y.atan2(start_ray.x));
                if sweep > std::f64::consts::PI + 1e-9 {
                    continue;
                }
                let delta = wrap_positive(selector_angle - start_ray.y.atan2(start_ray.x));
                if delta + 1e-12 < sweep || delta <= 1e-12 {
                    chosen = Some((*start_ray, *end_ray, start_is_line1));
                    break;
                }
            }
            if chosen.is_some() {
                break;
            }
        }
        if chosen.is_some() {
            break;
        }
    }
    let (ray1, ray2, start_is_line1) = chosen?;
    // The extension lines start at the endpoint of each picked segment that lies
    // furthest along the bounding ray; the segment itself may stop short of the
    // vertex, which AutoCAD also extends.
    let (ext1, ext2) = if start_is_line1 {
        (
            outward_endpoint(line1_start, line1_end, vertex, ray1),
            outward_endpoint(line2_start, line2_end, vertex, ray2),
        )
    } else {
        (
            outward_endpoint(line2_start, line2_end, vertex, ray1),
            outward_endpoint(line1_start, line1_end, vertex, ray2),
        )
    };
    angular_synthesis_rays(vertex, ray1, ray2, ext1, ext2, arc_point, normal, style)
}
/// The shared angular arc builder: `ray1`/`ray2` are the directions of the two
/// bounding rays (from `vertex`), `ext1`/`ext2` the points the extension lines
/// start at, and `arc_point` selects the sector.
#[allow(clippy::too_many_arguments)]
pub(crate) fn angular_synthesis_rays(
    vertex: Point3,
    ray1: Point3,
    ray2: Point3,
    ext1: Point3,
    ext2: Point3,
    arc_point: Point3,
    normal: Point3,
    style: &DimensionStyleValues,
) -> Option<SynthesizedDimension> {
    if !is_finite_point(vertex)
        || !is_finite_point(ext1)
        || !is_finite_point(ext2)
        || !is_finite_point(arc_point)
    {
        return None;
    }
    if length(ray1) < 1e-9 || length(ray2) < 1e-9 {
        return None;
    }
    let selector = sub(arc_point, vertex);
    let r = length(selector);
    if !r.is_finite() || r < 1e-9 {
        return None;
    }
    let u1 = normalize(ray1);
    let u2 = normalize(ray2);
    let a1 = u1.y.atan2(u1.x);
    let a2 = u2.y.atan2(u2.x);
    let sweep_ccw = wrap_positive(a2 - a1);
    if sweep_ccw < 1e-9 || std::f64::consts::TAU - sweep_ccw < 1e-9 {
        return None;
    }
    // Which of the two sectors (counter-clockwise or reflex) contains the arc
    // location. The selector on a boundary picks the counter-clockwise sector.
    let selected = wrap_positive(selector.y.atan2(selector.x) - a1);
    let sweep = if selected <= sweep_ccw + 1e-12 {
        sweep_ccw
    } else {
        sweep_ccw - std::f64::consts::TAU
    };
    let dir_at = |angle: f64| Point3 {
        x: angle.cos(),
        y: angle.sin(),
        z: 0.0,
    };
    let end1 = add(vertex, scale(u1, r));
    let end2 = add(vertex, scale(dir_at(a1 + sweep), r));
    let mut children = vec![SemanticGeometry::Arc {
        center: vertex,
        normal,
        radius: r,
        start: a1,
        sweep,
    }];
    if let Some(line) = line_between(ext1, end1) {
        children.push(line);
    }
    if let Some(line) = line_between(ext2, end2) {
        children.push(line);
    }
    if style.arrow_size > 1e-9 {
        // Tangential arrowheads at both arc ends.
        let sign = if sweep >= 0.0 { -1.0 } else { 1.0 };
        let t1 = Point3 {
            x: -u1.y,
            y: u1.x,
            z: 0.0,
        };
        let t2 = Point3 {
            x: -dir_at(a1 + sweep).y,
            y: dir_at(a1 + sweep).x,
            z: 0.0,
        };
        children.push(arrowhead(end1, scale(t1, sign), style.arrow_size));
        children.push(arrowhead(end2, scale(t2, -sign), style.arrow_size));
    }
    let mid = dir_at(a1 + sweep / 2.0);
    let text_position = add(
        vertex,
        scale(mid, r + style.text_gap + style.text_height * 0.5),
    );
    Some(SynthesizedDimension {
        children,
        measurement: sweep.abs().to_degrees(),
        text_position,
        text_rotation: readable_angle(a1 + sweep / 2.0),
    })
}
/// Normalize an angle to `[0, 2π)`.
pub(crate) fn wrap_positive(angle: f64) -> f64 {
    let tau = std::f64::consts::TAU;
    let mut wrapped = angle % tau;
    if wrapped < 0.0 {
        wrapped += tau;
    }
    if wrapped >= tau {
        wrapped -= tau;
    }
    wrapped
}
/// Intersection of two infinite XY lines through `o1`/`o2` with directions
/// `d1`/`d2`; `None` for parallel/collinear directions.
pub(crate) fn line_intersection(o1: Point3, d1: Point3, o2: Point3, d2: Point3) -> Option<Point3> {
    let cross = d1.x * d2.y - d1.y * d2.x;
    let scale = length(d1) * length(d2);
    if !cross.is_finite() || cross.abs() <= scale * 1e-12 {
        return None;
    }
    let offset = sub(o2, o1);
    let t = (offset.x * d2.y - offset.y * d2.x) / cross;
    Some(Point3 {
        x: o1.x + d1.x * t,
        y: o1.y + d1.y * t,
        z: o1.z,
    })
}
/// The endpoint of `start..end` furthest along `direction` from `vertex`.
pub(crate) fn outward_endpoint(
    start: Point3,
    end: Point3,
    vertex: Point3,
    direction: Point3,
) -> Point3 {
    let first = dot(sub(start, vertex), direction);
    let second = dot(sub(end, vertex), direction);
    if second >= first {
        end
    } else {
        start
    }
}
/// Ordinate dimension: a leader from the feature point to the dimension line,
/// with the feature's **datum-relative** coordinate as the measurement.
///
/// The measurement is `(feature - base)` projected on the X or Y axis (per
/// `is_x`), matching the documented AutoCAD semantics and acadrust's writer,
/// which recomputes group 42 as the datum-relative projection
/// (`acadrust .../writer/section_writer.rs` `write_dimension_ordinate` →
/// `entities/dimension.rs` `DimensionOrdinate::measurement`; review B2).
///
/// The magnitude is taken here because the shared [`format_measurement`] and the
/// acadrust writer both use the magnitude; keeping `measurement()` at the
/// magnitude makes `measurement()`, the drawn text and the written group 42
/// agree for every input (a signed-coordinate display is not modelled).
pub fn ordinate_synthesis(
    feature: Point3,
    leader: Point3,
    base: Point3,
    is_x: bool,
) -> Option<SynthesizedDimension> {
    if !is_finite_point(feature) || !is_finite_point(leader) {
        return None;
    }
    let mut children = Vec::new();
    if let Some(line) = line_between(feature, leader) {
        children.push(line);
    }
    let delta = sub(feature, base);
    let projected = if is_x { delta.x } else { delta.y };
    Some(SynthesizedDimension {
        children,
        measurement: projected.abs(),
        text_position: leader,
        text_rotation: 0.0,
    })
}
/// Format a measurement with `DIMRND` rounding, `DIMDEC` decimals, `DIMZIN`
/// leading/trailing zero suppression and the `DIMDSEP` decimal separator.
///
/// `DIMPOST` prefix/suffix is applied by [`resolve_measurement_text`], not here,
/// because a user text override substitutes the fully-posted value into `<>`.
pub fn format_measurement(value: f64, style: &DimensionStyleValues) -> String {
    // DIMRND: round the displayed distance to the nearest multiple (`0`
    // disables it). Group 42 keeps the unrounded measurement.
    let rounded = if style.rounding.is_finite() && style.rounding > 0.0 {
        (value / style.rounding).round() * style.rounding
    } else {
        value
    };
    let mut text = format!("{:.*}", style.decimals, rounded.abs());
    // DIMZIN bit 3: suppress trailing zeros.
    if style.suppress_trailing_zeros() && text.contains('.') {
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
    }
    // DIMZIN bit 2: suppress the leading zero (`0.5` -> `.5`).
    if style.suppress_leading_zeros() {
        if let Some(rest) = text.strip_prefix("0.") {
            text = format!(".{rest}");
        } else if let Some(rest) = text.strip_prefix("-0.") {
            text = format!("-.{rest}");
        }
    }
    // DIMDSEP: replace the decimal point with the configured separator (46 is
    // '.'). A code that is not a character leaves the point in place.
    if style.decimal_separator != 46 && style.decimal_separator != 0 {
        if let Some(separator) = char::from_u32(style.decimal_separator.max(0) as u32) {
            if separator != '.' {
                text = text.replace('.', &separator.to_string());
            }
        }
    }
    text
}
/// Apply `DIMPOST`: the template with `<>` replaced by the formatted value.
///
/// An empty template (or the literal `<>`) renders the bare measurement. A
/// template without a `<>` placeholder is treated as a suffix (our documented
/// reading of a case the variable page does not spell out).
pub(crate) fn apply_postfix(value: &str, postfix: &str) -> String {
    if postfix.is_empty() || postfix == "<>" {
        value.to_string()
    } else if postfix.contains("<>") {
        postfix.replace("<>", value)
    } else {
        format!("{value}{postfix}")
    }
}
/// Resolve the displayed text: a user override with `<>` substituted, or the
/// subtype's default prefix/suffix around the `DIMPOST`-wrapped measurement.
pub fn resolve_measurement_text(
    text_override: Option<&str>,
    prefix: &str,
    suffix: &str,
    measurement: f64,
    style: &DimensionStyleValues,
) -> String {
    let formatted = format_measurement(measurement * style.linear_factor, style);
    let value = apply_postfix(&formatted, &style.postfix);
    match text_override {
        Some(template) => {
            if template.contains("<>") {
                template.replace("<>", &value)
            } else {
                template.to_string()
            }
        }
        None => format!("{prefix}{value}{suffix}"),
    }
}
/// The subtype's default measurement prefix/suffix (`R`, `⌀`, `°`).
pub(crate) fn kind_affix(kind: DimensionKind) -> (&'static str, &'static str) {
    match kind {
        DimensionKind::Radius => ("R", ""),
        DimensionKind::Diameter => ("\u{2300}", ""),
        DimensionKind::Angular2Ln | DimensionKind::Angular3Pt => ("", "\u{00B0}"),
        DimensionKind::LargeRadial { .. } => ("R", ""),
        _ => ("", ""),
    }
}
