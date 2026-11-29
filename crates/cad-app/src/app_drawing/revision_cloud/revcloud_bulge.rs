#![allow(unused_imports, unused_macros)]
use super::*;

/// The bulge magnitude every generated arc carries. AutoCAD's exact arc-length
/// construction is not reproduced; the declared rule is one 106.26° arc per
/// constant-chord segment.
pub const REVCLOUD_BULGE: f64 = 0.5;
/// The first-cloud default chord as a fraction of the source path's bounding-box
/// diagonal (the deterministic surrogate for AutoCAD's view diagonal).
pub const DEFAULT_ARC_LENGTH_FRACTION: f64 = 0.05;
/// A segment whose bulge exceeds this magnitude is already an arc.
pub(crate) const REVCLOUD_STRAIGHT_TOLERANCE: f64 = 1e-9;
/// The smallest polygon area (world units squared) that is not degenerate.
pub(crate) const REVCLOUD_MIN_AREA: f64 = 1e-12;
/// The hard vertex budget of one generated cloud.
pub(crate) const REVCLOUD_MAX_VERTICES: usize = 4096;
/// A `revcloud.<code>: <detail>` refusal string (ASCII only).
pub(crate) fn refusal(code: &str, detail: impl std::fmt::Display) -> String {
    format!("revcloud.{code}: {detail}")
}
/// A named, non-capability refusal (bad input for a supported shape).
pub(crate) fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(refusal(code, detail))
}
/// A named capability-gap refusal (nothing is written).
pub(crate) fn unsupported(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::Unsupported(refusal(code, detail))
}
/// The `REVCLOUD` options carried by this command, or the documented default
/// Object mode for the bare selection form.
pub(crate) fn options(command: &Command) -> CadResult<RevisionCloudOptions> {
    match utility_payload(command) {
        Some(UtilityPayload::RevisionCloud(options)) => Ok(options.clone()),
        Some(_) => Err(invalid(
            "payload",
            "REVCLOUD does not accept another utility command's payload",
        )),
        None => match &command.payload {
            CommandPayload::None => Ok(RevisionCloudOptions {
                mode: RevisionCloudMode::Object,
                arc_length: None,
            }),
            _ => Err(invalid(
                "payload",
                "REVCLOUD takes no payload (Object mode) or a RevisionCloud utility payload",
            )),
        },
    }
}
/// Where the chord length of one cloud came from (echoed by the diagnostics).
///
/// The precedence is AutoCAD's: the command's own `Arc Length` prompt (the
/// payload field) wins, then the stored `REVCLOUDPROPERTIES` arc-length token
/// (`DraftingExtras::revcloud_arc_length`, the session value the
/// `REVCLOUDPROPERTIES` report reads), and only when the token is unusable
/// (non-finite or `<= 0`) does the declared deterministic surrogate apply —
/// [`DEFAULT_ARC_LENGTH_FRACTION`] of the source path's bounding-box diagonal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChordSource {
    /// The `Arc Length` value carried by this command's payload.
    Explicit,
    /// The session `REVCLOUDPROPERTIES` arc-length token.
    SessionToken,
    /// The declared 5 %-of-diagonal surrogate (the token was unusable).
    PathDiagonal,
}
impl ChordSource {
    /// The locale-neutral label the diagnostics echo.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Explicit => "explicit Arc Length",
            Self::SessionToken => "session REVCLOUDPROPERTIES arc-length token",
            Self::PathDiagonal => "5% of the path diagonal (declared surrogate)",
        }
    }
}
/// Validate the explicit chord, then the session token, then the deterministic
/// fallback ([`ChordSource`] for the precedence).
pub(crate) fn chord_length(
    explicit: Option<f64>,
    session_token: f64,
    diagonal: f64,
) -> CadResult<(f64, ChordSource)> {
    if let Some(value) = explicit {
        if !value.is_finite() || value <= 0.0 {
            return Err(invalid(
                "invalid_arc_length",
                format!("Arc Length must be finite and strictly positive, got {value}"),
            ));
        }
        return Ok((value, ChordSource::Explicit));
    }
    // The stored token is the documented default for a new cloud. A corrupt
    // token (non-finite / non-positive) is not a refusal of the whole command:
    // the declared diagonal surrogate takes over and the diagnostic names it.
    if session_token.is_finite() && session_token > 0.0 {
        return Ok((session_token, ChordSource::SessionToken));
    }
    if !diagonal.is_finite() || diagonal <= 0.0 {
        return Err(invalid(
            "degenerate",
            "the source path has no positive bounding-box diagonal for the default Arc Length",
        ));
    }
    Ok((
        (diagonal * DEFAULT_ARC_LENGTH_FRACTION).max(1e-9),
        ChordSource::PathDiagonal,
    ))
}
/// Validate the explicit `Arc Length` value alone (the `Style` form stores no
/// geometry, so it only needs the payload validation the build forms share).
pub(crate) fn validate_explicit_chord(explicit: Option<f64>) -> CadResult<()> {
    if let Some(value) = explicit {
        if !value.is_finite() || value <= 0.0 {
            return Err(invalid(
                "invalid_arc_length",
                format!("Arc Length must be finite and strictly positive, got {value}"),
            ));
        }
    }
    Ok(())
}
/// The world-space diagonal of the path's axis-aligned bounding box.
pub(crate) fn bounding_diagonal(points: &[Point3]) -> f64 {
    let Some(first) = points.first() else {
        return 0.0;
    };
    let (mut min, mut max) = (*first, *first);
    for point in points {
        min.x = min.x.min(point.x);
        min.y = min.y.min(point.y);
        min.z = min.z.min(point.z);
        max.x = max.x.max(point.x);
        max.y = max.y.max(point.y);
        max.z = max.z.max(point.z);
    }
    (max.x - min.x).hypot(max.y - min.y).hypot(max.z - min.z)
}
/// Drop a repeated closing point from a sampled ring.
pub(crate) fn drop_closing_duplicate(points: &mut Vec<Point3>) {
    if points.len() > 1 {
        let first = points[0];
        let last = *points.last().expect("non-empty");
        let tolerance = 1e-9 * (1.0 + first.x.abs().max(first.y.abs()).max(first.z.abs()));
        if (first.x - last.x)
            .hypot(first.y - last.y)
            .hypot(first.z - last.z)
            <= tolerance
        {
            points.pop();
        }
    }
}
/// Remove consecutive duplicate vertices.
pub(crate) fn dedup_consecutive(points: &mut Vec<Point3>) {
    let mut write = 1;
    for read in 1..points.len() {
        let previous = points[write - 1];
        let current = points[read];
        let tolerance = 1e-9 * (1.0 + previous.x.abs().max(previous.y.abs()).max(previous.z.abs()));
        if (previous.x - current.x)
            .hypot(previous.y - current.y)
            .hypot(previous.z - current.z)
            > tolerance
        {
            points[write] = current;
            write += 1;
        }
    }
    points.truncate(write);
}
/// One point at `distance` along the path.
pub(crate) fn sample_at(
    points: &[Point3],
    cumulative: &[f64],
    closed: bool,
    distance: f64,
) -> Point3 {
    let count = points.len();
    let segments = if closed {
        count
    } else {
        count.saturating_sub(1)
    };
    if segments == 0 {
        return points[0];
    }
    let distance = distance.max(0.0).min(cumulative[segments]);
    let mut index = 0;
    while index + 1 < segments && cumulative[index + 1] < distance {
        index += 1;
    }
    let a = points[index];
    let b = points[(index + 1) % count];
    let span = cumulative[index + 1] - cumulative[index];
    let t = if span > 0.0 {
        ((distance - cumulative[index]) / span).clamp(0.0, 1.0)
    } else {
        0.0
    };
    Point3 {
        x: a.x + (b.x - a.x) * t,
        y: a.y + (b.y - a.y) * t,
        z: a.z + (b.z - a.z) * t,
    }
}
/// Resample a path at a constant chord and author one outward arc per segment.
pub(crate) fn resample_cloud(
    points: Vec<Point3>,
    closed: bool,
    chord: f64,
    reverse: bool,
) -> CadResult<SemanticGeometry> {
    let mut points = points;
    dedup_consecutive(&mut points);
    if closed {
        drop_closing_duplicate(&mut points);
    }
    let minimum = if closed { 3 } else { 2 };
    if points.len() < minimum {
        return Err(invalid(
            "too_few_vertices",
            format!(
                "the path needs at least {minimum} distinct vertices, got {}",
                points.len()
            ),
        ));
    }
    if !points.iter().all(|point| is_finite_point(*point)) {
        return Err(invalid("degenerate", "the path has a non-finite vertex"));
    }
    if !is_xy_parallel(&points) {
        return Err(invalid(
            "not_planar",
            "the path vertices are not coplanar on one +Z plane",
        ));
    }
    let count = points.len();
    let segments = if closed { count } else { count - 1 };
    let mut cumulative = Vec::with_capacity(segments + 1);
    cumulative.push(0.0);
    for index in 0..segments {
        let a = points[index];
        let b = points[(index + 1) % count];
        cumulative.push(cumulative[index] + (a.x - b.x).hypot(a.y - b.y).hypot(a.z - b.z));
    }
    let total = cumulative[segments];
    if !total.is_finite() || total <= 1e-12 {
        return Err(invalid("degenerate", "the path has no length"));
    }
    let segment_count = (total / chord).ceil();
    if !segment_count.is_finite() || segment_count > REVCLOUD_MAX_VERTICES as f64 {
        return Err(invalid(
            "too_many_vertices",
            format!(
                "Arc Length {chord} would generate more than {REVCLOUD_MAX_VERTICES} arcs; use a \
                 larger Arc Length"
            ),
        ));
    }
    let segments_out = (segment_count as usize).max(minimum);
    let step = total / segments_out as f64;
    let out_count = if closed {
        segments_out
    } else {
        segments_out + 1
    };
    let sampled: Vec<Point3> = (0..out_count)
        .map(|index| sample_at(&points, &cumulative, closed, index as f64 * step))
        .collect();
    let sign = if closed {
        let area = signed_area(&sampled);
        if !area.is_finite() || area.abs() <= REVCLOUD_MIN_AREA {
            return Err(invalid(
                "degenerate",
                format!("the closed path encloses no area (signed area {area})"),
            ));
        }
        if area > 0.0 {
            1.0
        } else {
            -1.0
        }
    } else {
        1.0
    };
    let sign = if reverse { -sign } else { sign };
    Ok(SemanticGeometry::Polyline {
        bulges: vec![sign * REVCLOUD_BULGE; sampled.len()],
        points: sampled,
        closed,
        width: 0.0,
    })
}
/// The tessellation budget for one analytic source (the result is resampled
/// again, so this only needs to preserve the shape).
pub(crate) fn source_params(chord: f64) -> TessellationParams {
    TessellationParams {
        tolerance: (chord * 0.25).max(1e-9),
        max_segments: 2048,
        min_segments: 32,
    }
}
/// Flatten one selected path entity to a point run and a closed flag.
pub(crate) fn flatten_source(entity: &DbEntity, chord: f64) -> CadResult<(Vec<Point3>, bool)> {
    match &entity.geometry {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => {
            let straight = bulges
                .iter()
                .all(|bulge| bulge.abs() <= REVCLOUD_STRAIGHT_TOLERANCE);
            let mut points = if straight {
                points.clone()
            } else {
                tessellate_geometry(&entity.geometry, source_params(chord))
            };
            if *closed {
                drop_closing_duplicate(&mut points);
            }
            Ok((points, *closed))
        }
        SemanticGeometry::Circle { .. } => {
            let mut points = tessellate_geometry(&entity.geometry, source_params(chord));
            drop_closing_duplicate(&mut points);
            Ok((points, true))
        }
        SemanticGeometry::Ellipse { sweep, .. } => {
            let closed = sweep.abs() >= std::f64::consts::TAU - 1e-9;
            let mut points = tessellate_geometry(&entity.geometry, source_params(chord));
            if closed {
                drop_closing_duplicate(&mut points);
            }
            Ok((points, closed))
        }
        SemanticGeometry::Spline { .. } => {
            let mut points = tessellate_geometry(&entity.geometry, source_params(chord));
            let closed = points.len() > 2 && {
                let first = points[0];
                let last = *points.last().expect("non-empty");
                (first.x - last.x)
                    .hypot(first.y - last.y)
                    .hypot(first.z - last.z)
                    <= 1e-9
            };
            if closed {
                drop_closing_duplicate(&mut points);
            }
            Ok((points, closed))
        }
        SemanticGeometry::Line { .. } => Err(unsupported(
            "not_convertible",
            "REVCLOUD Object mode converts CIRCLE, ELLIPSE, LWPOLYLINE and SPLINE; a LINE has \
             no closed region to cloud",
        )),
        other => Err(unsupported(
            "not_convertible",
            format!(
                "REVCLOUD Object mode converts CIRCLE, ELLIPSE, LWPOLYLINE and SPLINE; {} is not \
                 supported",
                class_name(other)
            ),
        )),
    }
}
/// The approximate bounding-box diagonal of one source entity, used to derive
/// the deterministic default chord before the source is flattened.
pub(crate) fn source_diagonal(entity: &DbEntity) -> f64 {
    match &entity.geometry {
        SemanticGeometry::Polyline { points, .. } => bounding_diagonal(points),
        SemanticGeometry::Circle { radius, .. } => {
            let diameter = radius.abs() * 2.0;
            diameter.hypot(diameter)
        }
        SemanticGeometry::Ellipse {
            major_axis, ratio, ..
        } => {
            let major = (major_axis.x * major_axis.x
                + major_axis.y * major_axis.y
                + major_axis.z * major_axis.z)
                .sqrt();
            let minor = major * ratio.abs();
            (major * 2.0).hypot(minor * 2.0)
        }
        SemanticGeometry::Spline { control_points, .. } => bounding_diagonal(control_points),
        _ => 0.0,
    }
}
/// Reject a non-finite / degenerate rectangle or point run before sampling.
pub(crate) fn validate_build_points(points: &[Point3]) -> CadResult<()> {
    if points.iter().any(|point| !is_finite_point(*point)) {
        return Err(invalid("degenerate", "a construction point is not finite"));
    }
    Ok(())
}
