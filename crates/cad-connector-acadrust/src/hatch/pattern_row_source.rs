#![allow(unused_imports, unused_macros)]
use super::*;

/// Where a HATCH's pattern-definition rows come from.
///
/// The classification lives in one place so [`import_pattern`] and the
/// provenance diagnostic in [`crate::entity`] can never disagree about whether
/// the drawn rows were the file's or ours.
pub(crate) enum PatternRowSource<'a> {
    /// `78 > 0`: the file carries rows. They win **verbatim** — even when they
    /// disagree with the built-in table (see [`import_pattern`]).
    File,
    /// `76=0` with no rows and a usable spacing: one family synthesized from
    /// angle/spacing/double ([`import_pattern`]).
    UserDefinedSynthesis,
    /// `76=1` with no rows and a name the built-in table implements.
    Table(&'static cad_domain::hatch::PredefinedPattern),
    /// `76=1` with no rows and a name outside the implemented table: nothing is
    /// fabricated, the hatch stays `Partial`.
    Unresolved(&'a str),
    /// Nothing to resolve: `76=2` (custom) with no rows, or a `76=0` hatch
    /// whose spacing is unusable.
    Nothing,
}
/// Classify where this hatch's rows come from (see [`PatternRowSource`]).
///
/// The name lookup is [`cad_domain::hatch::predefined_pattern`], which already
/// trims and compares case-insensitively; no second normalisation happens here.
/// A `76=2` (`Custom`) name is **never** resolved: a custom pattern is defined
/// by the file, so substituting table rows would be a guess.
pub(crate) fn pattern_row_source(h: &Hatch) -> PatternRowSource<'_> {
    use acadrust::entities::HatchPatternType as AcPatternType;
    if !h.pattern.lines.is_empty() {
        return PatternRowSource::File;
    }
    match h.pattern_type {
        AcPatternType::UserDefined if h.pattern_scale.is_finite() && h.pattern_scale > 0.0 => {
            PatternRowSource::UserDefinedSynthesis
        }
        AcPatternType::Predefined => match cad_domain::hatch::predefined_pattern(&h.pattern.name) {
            Some(table) => PatternRowSource::Table(table),
            None => PatternRowSource::Unresolved(h.pattern.name.as_str()),
        },
        _ => PatternRowSource::Nothing,
    }
}
/// Translate the pattern definition, including the row-resolution rules.
///
/// **File rows always win.** A hatch whose `78 > 0` definition rows are replayed
/// as-is, verbatim, even when they disagree with the built-in predefined table
/// and even for `76=0` (ADR U-11: the priority is unverified, and this keeps the
/// committed `flange.dxf` result). There is no diagnostic and no rewriting in
/// that case — the file is the definition.
///
/// **User-defined synthesis.** A `76=0` hatch does not have to carry definition
/// rows: the file may store only angle (`52`), spacing (`41`) and double (`77`).
/// When `78 == 0` this synthesizes one family at offset `(0, 1)` in pattern
/// space, so the hatch-level scale is exactly the spacing; the double flag adds
/// the perpendicular family in [`HatchPattern::families`]. The generated
/// geometry is **our implementation** (ADR U-1/N4), not a documented AutoCAD
/// formula.
///
/// **Predefined table rows.** A `76=1` hatch whose name resolves in
/// [`cad_domain::hatch::predefined_pattern`] and whose file carries no rows is
/// imported with that table's rows (rotated into the hatch-plane frame by
/// [`cad_domain::hatch::PredefinedPattern::to_hatch_pattern`]) and the file's
/// own scale (`41`)/angle (`52`)/double (`77`). Those rows are **our hand
/// transcription (ADR U-1), not vendor-verified values**, so the caller records
/// a provenance diagnostic (see [`crate::entity`]); the name is kept exactly as
/// the file wrote it, so a name round-trip is not rewritten. A name outside the
/// implemented table (`ANSI33`, a vendor pattern) keeps today's honest result:
/// no rows at all, and a `Partial` reason that names the unresolved pattern.
pub(crate) fn import_pattern(h: &Hatch) -> HatchPattern {
    let lines: Vec<HatchPatternLine> = match pattern_row_source(h) {
        PatternRowSource::File => h
            .pattern
            .lines
            .iter()
            .map(|line| unevaluated_pattern_row(line, h.pattern_angle, h.pattern_scale))
            .collect(),
        PatternRowSource::UserDefinedSynthesis => vec![HatchPatternLine {
            angle: 0.0,
            base_x: 0.0,
            base_y: 0.0,
            offset_x: 0.0,
            offset_y: 1.0,
            dashes: Vec::new(),
        }],
        // Only the rows are taken from the table: the definition angle is
        // degrees there and radians here, and the name/scale/double of the
        // hatch stay exactly what the file carried.
        PatternRowSource::Table(table) => {
            table
                .to_hatch_pattern(h.pattern_scale, h.pattern_angle.to_degrees(), h.is_double)
                .lines
        }
        PatternRowSource::Unresolved(_) | PatternRowSource::Nothing => Vec::new(),
    };
    HatchPattern {
        name: h.pattern.name.clone(),
        angle: h.pattern_angle,
        scale: h.pattern_scale,
        double: h.is_double,
        lines,
    }
}
/// Translate one stored pattern row into the domain's **pattern-space** row.
///
/// A file's pattern-definition rows are stored **already evaluated**: the hatch
/// record carries `41` (scale) and `52` (angle) *and* rows whose base points are
/// rotated by that angle and whose offsets and dash lengths are multiplied by
/// that scale. Measured on a real AC1018 file (ADR 0018 §B.7): the same
/// pattern row reads `base = (5.656, 0), angle = 45°` at hatch angle 0 and
/// `base = (0, 5.656), angle = 135°` at hatch angle 90°, with dash lengths
/// `1.6 = 0.2 × 8` at scale 8 — the angle is baked into both the row angle and
/// the base point, and the scale into both the offset and the dashes.
///
/// Our domain model stores pattern-space rows and re-applies angle/scale in
/// [`HatchPattern::families`](cad_domain::HatchPattern::families) (ADR A.1), so
/// copying the stored rows verbatim applies both **twice**: a measured ZBM22
/// hatch drew every 64 units at 225° instead of every 8 units at 135°, i.e.
/// almost no pattern lines at all. This undoes exactly that composition, so
/// `families()` reproduces the file's rows and export writes them back
/// unchanged.
pub(crate) fn unevaluated_pattern_row(
    line: &acadrust::entities::HatchPatternLine,
    angle: f64,
    scale: f64,
) -> HatchPatternLine {
    // A zero or non-finite scale cannot be divided out; the rows are then taken
    // as the pattern-space definition (nothing is fabricated beyond the identity).
    let scale = if scale.is_finite() && scale.abs() > HATCH_EPS {
        scale
    } else {
        1.0
    };
    let (sin, cos) = angle.sin_cos();
    let unrotate = |x: f64, y: f64| [(cos * x + sin * y) / scale, (-sin * x + cos * y) / scale];
    let base = unrotate(line.base_point.x, line.base_point.y);
    let offset = unrotate(line.offset.x, line.offset.y);
    HatchPatternLine {
        angle: line.angle - angle,
        base_x: base[0],
        base_y: base[1],
        offset_x: offset[0],
        offset_y: offset[1],
        dashes: line.dash_lengths.iter().map(|d| d / scale).collect(),
    }
}
/// Translate the gradient block into the domain model.
///
/// `None` means no gradient is enabled. Every other gradient is stored verbatim
/// (including a kind this build cannot bake), so the definition round-trips; the
/// display builder reports the unsupported kind and draws the boundary only.
pub(crate) fn import_gradient(h: &Hatch) -> Option<HatchGradient> {
    let g = &h.gradient_color;
    if !g.is_enabled() {
        return None;
    }
    let stops: Vec<GradientStop> = g
        .colors
        .iter()
        .map(|entry| GradientStop {
            value: entry.value,
            // A symbolic gradient stop has no concrete colour; white is the
            // documented neutral rather than a fabricated hue.
            rgb: concrete_rgb(entry.color).unwrap_or([255, 255, 255]),
        })
        .collect();
    let name = g.name.clone();
    let reserved = g.reserved;
    let angle_raw = g.angle;
    let shift = g.shift;
    Some(if g.is_single_color {
        HatchGradient::SingleColor {
            name,
            reserved,
            angle_raw,
            shift,
            tint: g.color_tint,
            stops,
        }
    } else {
        HatchGradient::TwoColor {
            name,
            reserved,
            angle_raw,
            shift,
            stops,
        }
    })
}
/// Keep the analytic source edges of a boundary path for export (ADR B4).
///
/// Returns `None` when the path is a DXF polyline edge (or carries any
/// non-analytic edge): the loop's sampled points/bulges are then the only
/// boundary representation, and an export degrades to a sampled polyline path.
/// This loss is declared, never silent.
pub(crate) fn import_source_edges(
    path: &acadrust::entities::BoundaryPath,
) -> Option<Vec<cad_domain::hatch_entity::BoundaryEdge>> {
    use acadrust::entities::BoundaryEdge as AcEdge;
    use cad_domain::hatch_entity::BoundaryEdge as Edge;
    let mut out = Vec::new();
    for edge in &path.edges {
        out.push(match edge {
            AcEdge::Line(l) => Edge::Line {
                start: [l.start.x, l.start.y],
                end: [l.end.x, l.end.y],
            },
            AcEdge::CircularArc(a) => Edge::CircularArc {
                center: [a.center.x, a.center.y],
                radius: a.radius,
                start_angle: a.start_angle,
                end_angle: a.end_angle,
                ccw: a.counter_clockwise,
            },
            AcEdge::EllipticArc(a) => Edge::EllipticArc {
                center: [a.center.x, a.center.y],
                major_axis: [a.major_axis_endpoint.x, a.major_axis_endpoint.y],
                ratio: a.minor_axis_ratio,
                start_angle: a.start_angle,
                end_angle: a.end_angle,
                ccw: a.counter_clockwise,
            },
            AcEdge::Spline(s) => Edge::Spline {
                degree: s.degree.max(0) as u32,
                rational: s.rational,
                periodic: s.periodic,
                knots: s.knots.clone(),
                control_points: s.control_points.iter().map(|p| [p.x, p.y, p.z]).collect(),
                fit_points: s.fit_points.iter().map(|p| [p.x, p.y]).collect(),
                start_tangent: [s.start_tangent.x, s.start_tangent.y],
                end_tangent: [s.end_tangent.x, s.end_tangent.y],
            },
            AcEdge::Polyline(_) => return None,
        });
    }
    (!out.is_empty()).then_some(out)
}
