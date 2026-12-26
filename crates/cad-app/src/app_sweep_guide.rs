//! `SWEEP` selection planning, curved-chain sampling, guide curves and the
//! station/ring chain the exact B-rep builder consumes.
//!
//! Split out of `app_sweep.rs` to keep both files inside the code-size gate.
//!
//! The selection is classified into one closed profile plus one or two open
//! chains: the first open chain is the path and the second is the optional guide.
//! The profile may instead be one planar B-rep face sub-element
//! (`brep:face:<shell>/<face>`): its single straight boundary loop becomes the
//! section ring. A curved, non-planar or compound (multi-loop) face is refused by
//! name.
//! An ARC/SPLINE/open bulged LWPOLYLINE is sampled into short straight segments.
//! The guide carries exactly one point per **profile vertex**; it must lie in the
//! profile plane. At every station each profile vertex is linearly morphed toward
//! its corresponding guide vertex, so the end section is the guide ring and the
//! intermediate sections interpolate. This is a per-vertex guide approximation
//! (not a solved surface constraint) and the command labels it
//! `sweep.guide_mapped`.
//!
//! Construction geometry (`render_attributes.construction`) is never a profile,
//! but a construction LINE or open chain is a legal path/guide candidate: only
//! the profile role skips construction rows. When an explicit closed profile and
//! an open chain are selected together, all-construction LINE rows are ignored
//! instead of competing with the chain for the path role; any ordinary LINE row
//! mixed with an open chain remains `sweep.ambiguous`.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_extrude::geometry_name;
use crate::app_follow_me::{
    add, close_line_ring, cross, dot, length, mul, normalize, open_line_chain, plane_basis,
    profile_plane, sample_circle, sub, SweepInput,
};
use crate::draw_tool::{
    SWEEP_TWIST_LAW_EASED, SWEEP_TWIST_LAW_LINEAR, SWEEP_TWIST_LAW_PER_SEGMENT,
};
use cad_geometry::{arbitrary_axis, bulge_arc_geometry, NurbsCurve, TessellationParams};

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// Keep SWEEP's stable marker even though the chain helpers are shared.
fn reframe(error: CadError) -> CadError {
    match error {
        CadError::InvalidInput(message) => {
            CadError::InvalidInput(message.replacen("followme.", "sweep.", 1))
        }
        other => other,
    }
}

/// The largest twist, in radians, one band may carry before the section would
/// fold; longer twists are subdivided, not accepted as one band.
const TWIST_MAX_BAND_ANGLE: f64 = std::f64::consts::FRAC_PI_2;
/// The most bands a single path segment may be split into for twist.
const TWIST_MAX_BANDS_PER_SEGMENT: usize = 16;
/// The most bands one twisted sweep may carry (bounds the face count).
const TWIST_MAX_BANDS: usize = 64;

/// One selection resolved into SWEEP's roles.
pub(crate) struct SweepPlan {
    pub(crate) input: SweepInput,
    pub(crate) sampled_path: bool,
    /// One guide point per path station, in station order.
    pub(crate) guide: Option<Vec<Point3>>,
}

/// Classify the selection, sampling one curved path/guide by name.
pub(crate) fn plan(
    drawing: &cad_db::DrawingDatabase,
    document: DocumentId,
    refs: &[SelectionRef],
) -> CadResult<SweepPlan> {
    if refs.is_empty() {
        return Err(invalid(
            "sweep.selection_required",
            "SWEEP needs one closed profile and one open path",
        ));
    }
    let mut seen: Vec<(EntityId, Option<String>)> = Vec::new();
    let mut profiles: Vec<Vec<Point3>> = Vec::new();
    let mut chains: Vec<(Vec<Point3>, bool)> = Vec::new();
    // Each LINE row carries its construction flag: the role is decided below,
    // once it is known whether a separate closed profile was selected. With an
    // explicit profile plus an open chain, all-construction LINE rows are
    // ignored; any ordinary LINE row keeps the historical ambiguity refusal.
    let mut lines: Vec<(Point3, Point3, bool)> = Vec::new();
    for reference in refs {
        if reference.document != document {
            return Err(invalid(
                "sweep.not_addressable",
                "the selected row belongs to another document",
            ));
        }
        if !reference.instance.0.is_empty() {
            return Err(invalid(
                "sweep.not_addressable",
                "SWEEP reads top-level entities, never a block member",
            ));
        }
        let sub_key = reference
            .sub_element
            .as_ref()
            .map(|sub| sub.source_key.clone());
        if seen.contains(&(reference.entity, sub_key.clone())) {
            continue;
        }
        seen.push((reference.entity, sub_key));
        let entity = drawing.entity(reference.entity).ok_or_else(|| {
            invalid(
                "sweep.selection_changed",
                format!("entity {} does not exist any more", reference.entity.0),
            )
        })?;
        if entity.space != SpaceId::Model {
            return Err(invalid(
                "sweep.not_model_space",
                format!("entity {} is not in model space", entity.id.0),
            ));
        }
        // Construction geometry is never a profile, but a construction LINE or
        // open chain may be a path or a guide. Profile-shaped construction rows
        // are skipped below; LINE rows keep the flag until their role is known.
        let construction = drawing.entity_render_attributes(entity.id).construction;
        if let Some(sub) = &reference.sub_element {
            if construction {
                continue;
            }
            profiles.push(face_profile(entity, &sub.source_key)?);
            continue;
        }
        match &entity.geometry {
            SemanticGeometry::Line { start, end } => lines.push((*start, *end, construction)),
            SemanticGeometry::Polyline {
                points,
                bulges,
                closed,
                ..
            } => {
                // A closed polyline is only ever a profile candidate, and
                // construction geometry is never a profile.
                if *closed && construction {
                    continue;
                }
                if points.len() < 2 {
                    return Err(invalid(
                        "sweep.profile_degenerate",
                        format!("polyline {} has fewer than two vertices", entity.id.0),
                    ));
                }
                if bulges.iter().any(|bulge| bulge.abs() > 1e-12) {
                    if *closed {
                        return Err(invalid(
                            "sweep.profile_unsupported",
                            "a closed polyline profile with arc segments is not supported",
                        ));
                    }
                    chains.push((sample_curved_path(entity)?, true));
                } else if *closed {
                    profiles.push(points.clone());
                } else {
                    chains.push((points.clone(), false));
                }
            }
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } => {
                if construction {
                    continue;
                }
                if !radius.is_finite() || *radius <= 0.0 {
                    return Err(invalid(
                        "sweep.profile_degenerate",
                        "the circle profile has no positive radius",
                    ));
                }
                let axis = normalize(*normal).ok_or_else(|| {
                    invalid(
                        "sweep.profile_degenerate",
                        "the circle profile has no plane",
                    )
                })?;
                profiles.push(sample_circle(*center, axis, *radius));
            }
            SemanticGeometry::Arc { .. } | SemanticGeometry::Spline { .. } => {
                chains.push((sample_curved_path(entity)?, true));
            }
            other => {
                if construction {
                    continue;
                }
                return Err(invalid(
                    "sweep.unsupported_entity",
                    format!(
                        "entity {} is {} ({}); SWEEP accepts LINE, closed straight LWPOLYLINE, \
                         CIRCLE profiles and LINE/ARC/SPLINE/open LWPOLYLINE chains",
                        entity.id.0,
                        entity.object.type_key,
                        geometry_name(other)
                    ),
                ));
            }
        }
    }

    if profiles.len() > 1 {
        return Err(invalid(
            "sweep.profile_multiple",
            "SWEEP sweeps one closed profile at a time",
        ));
    }
    if chains.len() > 2 {
        return Err(invalid(
            "sweep.path_multiple",
            "SWEEP follows one open path plus at most one guide at a time",
        ));
    }
    let profile = match profiles.pop() {
        Some(points) => {
            if !chains.is_empty() && !lines.is_empty() {
                // A construction LINE (for example a sketch centerline) is not
                // a path candidate while an explicit open chain is selected:
                // ignore it and let the chains decide path/guide. An ordinary
                // LINE row mixed with an open chain stays ambiguous.
                if lines.iter().all(|(_, _, construction)| *construction) {
                    lines.clear();
                } else {
                    return Err(invalid(
                        "sweep.ambiguous",
                        "the selection mixes open chains with LINE rows, so the path cannot be \
                         told apart",
                    ));
                }
            }
            if chains.is_empty() {
                // A LINE chain can still be the path when the profile is already
                // closed (the historical SWEEP shape); both roles as LINE rows
                // stays ambiguous.
                if lines.is_empty() {
                    return Err(invalid(
                        "sweep.path_missing",
                        "SWEEP needs one open path besides the closed profile",
                    ));
                }
                let segments: Vec<(Point3, Point3)> =
                    lines.iter().map(|(start, end, _)| (*start, *end)).collect();
                chains.push((open_line_chain(&segments).map_err(reframe)?, false));
                lines.clear();
            }
            points
        }
        None => {
            // Construction LINE rows are path candidates, never profile edges.
            let profile_lines: Vec<(Point3, Point3)> = lines
                .iter()
                .filter(|(_, _, construction)| !*construction)
                .map(|(start, end, _)| (*start, *end))
                .collect();
            if profile_lines.is_empty() {
                return Err(invalid(
                    "sweep.profile_missing",
                    "SWEEP needs one closed profile (a closed straight LWPOLYLINE, a LINE ring or \
                     a CIRCLE) plus an open path",
                ));
            }
            if chains.is_empty() {
                let path_lines: Vec<(Point3, Point3)> = lines
                    .iter()
                    .filter(|(_, _, construction)| *construction)
                    .map(|(start, end, _)| (*start, *end))
                    .collect();
                if path_lines.is_empty() {
                    return Err(invalid(
                        "sweep.path_missing",
                        "SWEEP needs one open path for a LINE-ring profile",
                    ));
                }
                chains.push((open_line_chain(&path_lines).map_err(reframe)?, false));
            }
            close_line_ring(&profile_lines).map_err(reframe)?
        }
    };
    let (path, sampled_path) = chains.remove(0);
    let guide = match chains.pop() {
        Some((points, _)) => {
            if points.len() != profile.len() {
                return Err(invalid(
                    "sweep.guide_vertex_count",
                    format!(
                        "the guide has {} points but the profile has {} vertices; a per-vertex \
                         guide needs one point per profile vertex",
                        points.len(),
                        profile.len()
                    ),
                ));
            }
            if points.len() < 3 {
                return Err(invalid(
                    "sweep.guide_degenerate",
                    "the guide has fewer than three points",
                ));
            }
            if same_point(points[0], points[points.len() - 1]) {
                return Err(invalid(
                    "sweep.guide_closed",
                    "SWEEP follows an open guide; this guide closes on itself",
                ));
            }
            if points
                .windows(2)
                .any(|pair| length(sub(pair[1], pair[0])) <= 1e-12)
            {
                return Err(invalid(
                    "sweep.guide_degenerate",
                    "a guide segment has zero length",
                ));
            }
            Some(points)
        }
        None => None,
    };
    Ok(SweepPlan {
        input: SweepInput { profile, path },
        sampled_path,
        guide,
    })
}

/// Extract the single straight boundary loop of one planar B-rep face.
fn face_profile(entity: &cad_db::DbEntity, source_key: &str) -> CadResult<Vec<Point3>> {
    let Some(key) = source_key.strip_prefix("brep:face:") else {
        return Err(invalid(
            "sweep.face_unsupported",
            "SWEEP accepts a planar B-rep face sub-element (brep:face:<shell>/<face>)",
        ));
    };
    let (shell_text, face_text) = key.split_once('/').ok_or_else(|| {
        invalid(
            "sweep.face_unsupported",
            "the face key must spell brep:face:<shell>/<face>",
        )
    })?;
    let shell_id: u32 = shell_text.parse().map_err(|_| {
        invalid(
            "sweep.face_unsupported",
            "the face key has a non-numeric shell",
        )
    })?;
    let face_id: u32 = face_text.parse().map_err(|_| {
        invalid(
            "sweep.face_unsupported",
            "the face key has a non-numeric face",
        )
    })?;
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        return Err(invalid(
            "sweep.face_not_body",
            "the selected sub-element does not belong to a 3D body",
        ));
    };
    let brep = body.exact_brep().ok_or_else(|| {
        invalid(
            "sweep.face_not_exact",
            "the selected body has no exact B-rep, so its face has no boundary loop",
        )
    })?;
    let shell = brep
        .shells
        .iter()
        .find(|shell| shell.id == shell_id)
        .ok_or_else(|| invalid("sweep.face_missing", "the selected shell no longer exists"))?;
    let face = shell
        .faces
        .iter()
        .find(|face| face.id == face_id)
        .ok_or_else(|| invalid("sweep.face_missing", "the selected face no longer exists"))?;
    if !matches!(face.surface, BrepSurface::Plane { .. }) {
        return Err(invalid(
            "sweep.face_not_planar",
            "the selected face is not planar; SWEEP needs a planar face section",
        ));
    }
    if face.loops.len() != 1 {
        return Err(invalid(
            "sweep.face_compound",
            format!(
                "the selected face has {} boundary loops; SWEEP needs one outer loop (no holes)",
                face.loops.len()
            ),
        ));
    }
    let mut segments: Vec<(Point3, Point3)> = Vec::new();
    for edge in &face.loops[0].edges {
        match edge {
            BrepCurve::Line { start, end } => segments.push((*start, *end)),
            _ => {
                return Err(invalid(
                    "sweep.face_curved",
                    "the selected face boundary has curved edges; SWEEP needs a straight                      polygonal face",
                ))
            }
        }
    }
    if segments.len() < 3 {
        return Err(invalid(
            "sweep.face_degenerate",
            "the selected face boundary has fewer than three edges",
        ));
    }
    let ring = close_line_ring(&segments).map_err(|_| {
        invalid(
            "sweep.face_open",
            "the selected face boundary is not one closed straight loop",
        )
    })?;
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    Ok(ring
        .into_iter()
        .map(|point| placement.apply(point))
        .collect())
}

fn same_point(a: Point3, b: Point3) -> bool {
    length(sub(a, b)) <= 1e-9
}

/// Sample one ARC, SPLINE or bulged open polyline into an open polyline.
fn sample_curved_path(entity: &cad_db::DbEntity) -> CadResult<Vec<Point3>> {
    match &entity.geometry {
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            if !radius.is_finite() || *radius <= 0.0 {
                return Err(invalid(
                    "sweep.path_degenerate",
                    "the arc path has no positive radius",
                ));
            }
            if sweep.abs() < 1e-9 {
                return Err(invalid(
                    "sweep.path_degenerate",
                    "the arc path has zero sweep",
                ));
            }
            if sweep.abs() >= std::f64::consts::TAU - 1e-9 {
                return Err(invalid(
                    "sweep.path_closed",
                    "SWEEP follows an open path; a full-circle arc is closed",
                ));
            }
            let normal = normalize(*normal)
                .ok_or_else(|| invalid("sweep.path_degenerate", "the arc path has no plane"))?;
            let (u, v) = plane_basis(normal);
            const ARC_SEGMENTS: usize = 16;
            let points = (0..=ARC_SEGMENTS)
                .map(|index| {
                    let angle = *start + *sweep * index as f64 / ARC_SEGMENTS as f64;
                    add(
                        *center,
                        add(mul(u, *radius * angle.cos()), mul(v, *radius * angle.sin())),
                    )
                })
                .collect();
            Ok(points)
        }
        SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            ..
        } => {
            if control_points.is_empty() {
                return Err(invalid(
                    "sweep.path_degenerate",
                    "the spline path has no control points",
                ));
            }
            let curve = NurbsCurve::new(
                *degree as usize,
                control_points.clone(),
                knots.clone(),
                weights.clone(),
            )
            .map_err(|error| {
                invalid(
                    "sweep.path_unsupported",
                    format!("the spline path cannot be evaluated ({error})"),
                )
            })?;
            let (t_start, t_end) = curve.domain();
            let start = curve.evaluate(t_start);
            let end = curve.evaluate(t_end);
            let span = control_points.iter().fold(0.0f64, |acc, point| {
                acc.max((point.x * point.x + point.y * point.y + point.z * point.z).sqrt())
            });
            let tolerance = (span * 1e-3).max(1e-6);
            let params = TessellationParams {
                tolerance,
                max_segments: 64,
                min_segments: 8,
            };
            let samples = curve.discretize(tolerance, &params);
            if samples.len() < 2 {
                return Err(invalid(
                    "sweep.path_degenerate",
                    "the sampled spline path has fewer than two points",
                ));
            }
            if length(sub(end, start)) <= tolerance {
                return Err(invalid(
                    "sweep.path_closed",
                    "SWEEP follows an open path; the spline closes on itself",
                ));
            }
            Ok(samples)
        }
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed: false,
            ..
        } => {
            if points.len() < 3 {
                return Err(invalid(
                    "sweep.path_unsupported",
                    "a bulged polyline path needs at least three points to define its plane",
                ));
            }
            let (normal, _) = profile_plane(points).map_err(reframe)?;
            let mut sampled = vec![points[0]];
            for index in 0..points.len() - 1 {
                let start = points[index];
                let end = points[index + 1];
                if length(sub(end, start)) <= 1e-12 {
                    return Err(invalid(
                        "sweep.path_degenerate",
                        "a polyline path segment has zero length",
                    ));
                }
                let bulge = bulges.get(index).copied().unwrap_or(0.0);
                if bulge.abs() <= 1e-12 {
                    sampled.push(end);
                    continue;
                }
                let arc = bulge_arc_geometry(start, end, bulge, normal).ok_or_else(|| {
                    invalid(
                        "sweep.path_degenerate",
                        "a bulged path segment cannot be sampled",
                    )
                })?;
                let SemanticGeometry::Arc {
                    center,
                    normal: arc_normal,
                    radius,
                    start: start_angle,
                    sweep,
                } = arc
                else {
                    return Err(invalid(
                        "sweep.path_degenerate",
                        "a bulged path segment did not resolve to an arc",
                    ));
                };
                let (u, v, _) = arbitrary_axis(arc_normal);
                for step in 1..=16 {
                    let angle = start_angle + sweep * step as f64 / 16.0;
                    sampled.push(add(
                        center,
                        add(mul(u, radius * angle.cos()), mul(v, radius * angle.sin())),
                    ));
                }
            }
            Ok(sampled)
        }
        _ => Err(invalid(
            "sweep.path_unsupported",
            "only an ARC, SPLINE or bulged polyline chain is sampled",
        )),
    }
}

/// One path station: position, local path direction, accumulated twist and the
/// fraction of the path length already travelled.
pub(crate) struct Station {
    pub(crate) point: Point3,
    pub(crate) direction: Point3,
    pub(crate) angle: f64,
    pub(crate) t: f64,
}

/// How the total SWEEP twist is distributed along the path.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TwistLaw {
    /// Cumulative angle proportional to arc length (constant per unit length).
    Linear,
    /// Every path segment receives an equal share of the total twist.
    PerSegment,
    /// Cumulative angle follows a smoothstep of the arc length (eases in/out).
    Eased,
}

impl TwistLaw {
    /// Resolve the session `sweepTwistLaw` value, refusing an unknown mode.
    pub(crate) fn from_number(value: f64) -> CadResult<Self> {
        if value == SWEEP_TWIST_LAW_LINEAR {
            Ok(Self::Linear)
        } else if value == SWEEP_TWIST_LAW_PER_SEGMENT {
            Ok(Self::PerSegment)
        } else if value == SWEEP_TWIST_LAW_EASED {
            Ok(Self::Eased)
        } else {
            Err(invalid(
                "sweep.twist_law",
                format!(
                    "the sweep twist law must be 0 (linear), 1 (per segment) or 2 (eased), got \
                     {value}"
                ),
            ))
        }
    }

    /// The diagnostic spelling of this law.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::PerSegment => "per-segment",
            Self::Eased => "eased",
        }
    }
}

/// Build the path stations, subdividing a segment when a twist band would turn
/// more than 90 degrees under the selected distribution law.
pub(crate) fn stations(
    path: &[Point3],
    twist: f64,
    tangent: Point3,
    law: TwistLaw,
) -> CadResult<Vec<Station>> {
    let mut lengths = Vec::with_capacity(path.len() - 1);
    let mut total = 0.0f64;
    for pair in path.windows(2) {
        let segment = sub(pair[1], pair[0]);
        let len = length(segment);
        if len <= 1e-12 {
            return Err(invalid(
                "sweep.path_degenerate",
                "a path segment has zero length",
            ));
        }
        if dot(segment, tangent) < -1e-9 {
            return Err(invalid(
                "sweep.path_reversal",
                "a path segment moves against the first segment; the swept section would fold",
            ));
        }
        lengths.push(len);
        total += len;
    }
    let segment_count = lengths.len();
    let mut bands = vec![1usize; segment_count];
    if twist != 0.0 {
        let mut band_total = 0usize;
        for (index, len) in lengths.iter().enumerate() {
            let bound = match law {
                TwistLaw::Linear => twist * (*len / total),
                TwistLaw::PerSegment => twist / segment_count as f64,
                // The smoothstep derivative peaks at 1.5 in the middle.
                TwistLaw::Eased => 1.5 * twist * (*len / total),
            };
            let needed = ((bound.abs() / TWIST_MAX_BAND_ANGLE).ceil() as usize).max(1);
            if needed > TWIST_MAX_BANDS_PER_SEGMENT || band_total + needed > TWIST_MAX_BANDS {
                return Err(invalid(
                    "sweep.twist_fold",
                    "the requested twist needs more bands than the sweep builder allows; a \
                     coarser chain would fold the section, so the twist is refused",
                ));
            }
            band_total += needed;
            bands[index] = needed;
        }
    }
    let directions: Vec<Point3> = path
        .windows(2)
        .map(|pair| {
            normalize(sub(pair[1], pair[0]))
                .ok_or_else(|| invalid("sweep.path_degenerate", "the path has zero length"))
        })
        .collect::<CadResult<_>>()?;
    let mut stations = Vec::new();
    let mut travelled = 0.0f64;
    for (index, pair) in path.windows(2).enumerate() {
        if index == 0 {
            stations.push(Station {
                point: path[0],
                direction: directions[index],
                angle: 0.0,
                t: 0.0,
            });
        }
        let count = bands[index];
        for step in 1..=count {
            let local = step as f64 / count as f64;
            let t = (travelled + lengths[index] * local) / total;
            let angle = match law {
                TwistLaw::Linear => twist * t,
                TwistLaw::PerSegment => twist * (index as f64 + local) / segment_count as f64,
                TwistLaw::Eased => twist * t * t * (3.0 - 2.0 * t),
            };
            stations.push(Station {
                point: add(pair[0], mul(sub(pair[1], pair[0]), local)),
                direction: directions[index],
                angle,
                t,
            });
        }
        travelled += lengths[index];
    }
    Ok(stations)
}

/// Build one section ring per station, optionally scaling each about its path
/// point so its radial distance follows the guide.
pub(crate) fn rings(
    base: &[Point3],
    path: &[Point3],
    stations: &[Station],
    guide: Option<&[Point3]>,
) -> CadResult<Vec<Vec<Point3>>> {
    let guide = match guide {
        Some(points) => {
            if points.len() != base.len() {
                return Err(invalid(
                    "sweep.guide_vertex_count",
                    format!(
                        "the guide has {} points but the profile has {} vertices",
                        points.len(),
                        base.len()
                    ),
                ));
            }
            // The guide is a per-vertex target ring in the profile's plane; the
            // intermediate sections are a linear morph between the two rings.
            let normal = normalize(cross(sub(base[1], base[0]), sub(base[2], base[0])))
                .ok_or_else(|| invalid("sweep.guide_degenerate", "the profile has no plane"))?;
            let scale = points
                .iter()
                .fold(0.0f64, |acc, point| acc.max(length(sub(*point, base[0]))));
            for point in points {
                let offset = sub(*point, base[0]);
                if dot(offset, normal).abs() > 1e-6 * (1.0 + scale) {
                    return Err(invalid(
                        "sweep.guide_not_coplanar",
                        "the per-vertex guide is not coplanar with the profile; its points must \
                         lie in the profile plane",
                    ));
                }
            }
            Some(points)
        }
        None => None,
    };
    let mut rings = Vec::with_capacity(stations.len());
    for station in stations {
        let ring: Vec<Point3> = base
            .iter()
            .enumerate()
            .map(|(index, vertex)| {
                let base_offset = sub(*vertex, path[0]);
                let offset = match guide {
                    Some(points) => {
                        let target = sub(points[index], path[0]);
                        add(base_offset, mul(sub(target, base_offset), station.t))
                    }
                    None => base_offset,
                };
                rotate_about(
                    add(station.point, offset),
                    station.point,
                    station.direction,
                    station.angle,
                )
            })
            .collect();
        rings.push(ring);
    }
    Ok(rings)
}

/// Rotate `point` about the axis `(origin, direction)` by `angle` radians.
fn rotate_about(point: Point3, origin: Point3, direction: Point3, angle: f64) -> Point3 {
    let v = sub(point, origin);
    let cos = angle.cos();
    let sin = angle.sin();
    add(
        origin,
        add(
            add(mul(v, cos), mul(cross(direction, v), sin)),
            mul(direction, dot(direction, v) * (1.0 - cos)),
        ),
    )
}
