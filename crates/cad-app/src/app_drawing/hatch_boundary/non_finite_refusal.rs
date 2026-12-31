#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn non_finite_refusal(object: EntityId, kind: &str) -> CadError {
    CadError::InvalidInput(format!(
        "HATCH boundary entity {} ({kind}) has a non-finite coordinate",
        object.0
    ))
}
/// Resolve the single hatch plane from the classified shapes.
///
/// A circle/ellipse/arc declares its normal; every declared normal must be the
/// **same** direction (not merely parallel with the opposite sign), because the
/// ADR requires one consistent normal. When nothing declares a normal the plane
/// comes from the first closed ring in the selection: a polyline's points, or
/// (when the selection is only `LINE`/`ARC` edges) the first stitched loop —
/// whose vertices are the chain's node positions, so the Newell normal is the
/// plane the edges actually share. A polyline's/loop's winding may be either way
/// round; only coplanarity is required. All centers/vertices/arc endpoints must
/// then sit on one plane within [`plane_tolerance`].
pub(crate) fn resolve_plane(
    shapes: &[BoundaryShape],
    stitched: &StitchedBoundary,
) -> CadResult<HatchPlane> {
    let Some(first) = shapes.first() else {
        return Err(CadError::InvalidInput(
            "HATCH needs at least one selected boundary entity".into(),
        ));
    };
    let mut magnitude = 0.0f64;
    for point in shapes.iter().flat_map(BoundaryShape::plane_points).chain(
        stitched
            .loops
            .iter()
            .flat_map(|loop_| loop_.points.iter().copied()),
    ) {
        magnitude = magnitude
            .max(point.x.abs())
            .max(point.y.abs())
            .max(point.z.abs());
    }
    let tolerance = plane_tolerance(magnitude);

    let mut normal: Option<Point3> = None;
    for shape in shapes {
        let Some(declared) = shape.declared_normal() else {
            continue;
        };
        let Some(unit) = unit(declared) else {
            return Err(CadError::InvalidInput(format!(
                "HATCH boundary entity {} has a degenerate plane normal",
                shape.object().0
            )));
        };
        match normal {
            None => normal = Some(unit),
            Some(existing) => {
                if dot(existing, unit) < 1.0 - 1e-9 {
                    return Err(CadError::InvalidInput(format!(
                        "HATCH boundaries must share a single consistent normal; entity {} \
                         disagrees",
                        shape.object().0
                    )));
                }
            }
        }
    }
    let normal = match normal {
        Some(normal) => normal,
        None => {
            let mut found = None;
            for shape in shapes {
                if let BoundaryShape::Polyline { points, object, .. } = shape {
                    match newell_normal(points) {
                        Some(candidate) => {
                            found = Some(candidate);
                            break;
                        }
                        None => {
                            return Err(CadError::InvalidInput(format!(
                                "HATCH boundary entity {} (polyline) is degenerate: its points \
                                 define no plane",
                                object.0
                            )));
                        }
                    }
                }
            }
            if found.is_none() {
                // Every stitched loop lies on the same plane, so the first one
                // decides — exactly like the first polyline above.
                if let Some(loop_) = stitched.loops.first() {
                    match newell_normal(&loop_.points) {
                        Some(candidate) => found = Some(candidate),
                        None => {
                            return Err(CadError::InvalidInput(format!(
                                "HATCH stitched boundary loop is degenerate: \
                                 hatch.boundary_degenerate (its {} edge(s) enclose no area, so they \
                                 define no boundary plane)",
                                loop_.segments.len()
                            )));
                        }
                    }
                }
            }
            found.ok_or_else(|| {
                CadError::InvalidInput(
                    "HATCH cannot determine a boundary plane from the selection".into(),
                )
            })?
        }
    };

    let elevation = dot(first.reference_point(), normal);
    if !elevation.is_finite() {
        return Err(CadError::InvalidInput(
            "HATCH boundary plane elevation must be finite".into(),
        ));
    }
    let on_plane = |point: Point3| (dot(point, normal) - elevation).abs() <= tolerance;
    for shape in shapes {
        if !shape.plane_points().into_iter().all(on_plane) {
            return Err(coplanar_refusal(shape.object()));
        }
    }
    for loop_ in &stitched.loops {
        if !loop_.points.iter().all(|point| on_plane(*point)) {
            return Err(coplanar_refusal(stitched.object(shapes, loop_)));
        }
    }
    Ok(HatchPlane::new(normal, elevation))
}
pub(crate) fn coplanar_refusal(object: EntityId) -> CadError {
    CadError::InvalidInput(format!(
        "HATCH boundaries must be coplanar with a single consistent normal; \
         hatch.boundary_plane (entity {} is off the boundary plane)",
        object.0
    ))
}
/// The Newell normal of a 3D polygon, or `None` when it encloses no area.
///
/// The Newell vector has units of area, so the degeneracy test is relative to the
/// point extent squared (an absolute epsilon would reject a tiny but valid loop).
pub(crate) fn newell_normal(points: &[Point3]) -> Option<Point3> {
    if points.len() < 3 {
        return None;
    }
    let mut normal = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    for index in 0..points.len() {
        let a = points[index];
        let b = points[(index + 1) % points.len()];
        normal.x += (a.y - b.y) * (a.z + b.z);
        normal.y += (a.z - b.z) * (a.x + b.x);
        normal.z += (a.x - b.x) * (a.y + b.y);
    }
    let mut min = points[0];
    let mut max = points[0];
    for point in points {
        min.x = min.x.min(point.x);
        min.y = min.y.min(point.y);
        min.z = min.z.min(point.z);
        max.x = max.x.max(point.x);
        max.y = max.y.max(point.y);
        max.z = max.z.max(point.z);
    }
    let span = (max.x - min.x).hypot(max.y - min.y).hypot(max.z - min.z);
    let length = normal.x.hypot(normal.y).hypot(normal.z);
    if !length.is_finite() || !span.is_finite() || length <= 1e-12 * (span * span).max(1e-24) {
        return None;
    }
    // A polyline in a plane parallel to world XY is 2D data: its bulges follow
    // the DXF OCS convention with a `+Z` normal, not the vertex winding (the
    // display and the fill sampler must agree for either winding).
    if cad_geometry::is_xy_parallel(points) {
        return Some(Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        });
    }
    unit(normal)
}
/// Build the OCS-2D loops for the whole selection.
///
/// Closed shapes keep their one-loop-per-entity order; the stitched `LINE`/`ARC`
/// loops are emitted as a block at the position of the first edge in the
/// selection, in chain-discovery order. The `HatchGeometry::new` validator only
/// cares about the loop set, not its order, but a stable order keeps the
/// diagnostics and the tests deterministic.
pub(crate) fn boundary_loops(
    shapes: &[BoundaryShape],
    stitched: &StitchedBoundary,
    plane: &HatchPlane,
) -> CadResult<Vec<HatchLoop>> {
    Ok(boundary_loops_and_sources(shapes, stitched, plane)?.0)
}
/// Build the OCS-2D loops together with the source entity ids each loop was
/// built from (the association record creation writes).
///
/// A closed shape contributes its one entity; a stitched loop contributes every
/// edge entity it consumed, in segment order and deduplicated. Sources carry
/// the same identity the selection named, so an association never guesses an
/// entity that was not part of the boundary.
pub(crate) fn boundary_loops_and_sources(
    shapes: &[BoundaryShape],
    stitched: &StitchedBoundary,
    plane: &HatchPlane,
) -> CadResult<(Vec<HatchLoop>, Vec<Vec<EntityId>>)> {
    let mut loops = Vec::new();
    let mut sources = Vec::new();
    let mut stitched_pushed = false;
    for shape in shapes {
        if shape.is_stitch_edge() {
            if !stitched_pushed {
                for loop_ in &stitched.loops {
                    loops.push(stitched_loop(loop_, shapes, stitched, plane)?);
                    let mut loop_sources: Vec<EntityId> = Vec::new();
                    for segment in &loop_.segments {
                        // An `HPGAPTOL` bridge segment has no source entity: it is
                        // the derived closing segment between two free endpoints.
                        if segment.edge >= stitched.edge_shape.len() {
                            continue;
                        }
                        let source = shapes[stitched.edge_shape[segment.edge]].object();
                        if !loop_sources.contains(&source) {
                            loop_sources.push(source);
                        }
                    }
                    sources.push(loop_sources);
                }
                stitched_pushed = true;
            }
            continue;
        }
        loops.push(boundary_loop(shape, plane)?);
        sources.push(vec![shape.object()]);
    }
    Ok((loops, sources))
}
/// Convert one stitched edge loop into a closed bulged `HatchLoop`.
///
/// Every segment keeps its edge **exact**: a `LINE` contributes bulge 0 and an
/// `ARC` contributes `tan(sweep / 4)` for the sweep it is traversed with — the
/// stored sweep when the segment runs `start → end`, the negated one when the
/// stitcher had to consume the edge backwards. That is exactly the convention the
/// circle loop uses (a quarter arc is `tan(pi/8)`), so a stitched arc is the same
/// geometry a source bulge loop would carry; nothing is sampled.
pub(crate) fn stitched_loop(
    loop_: &StitchedLoop,
    shapes: &[BoundaryShape],
    stitched: &StitchedBoundary,
    plane: &HatchPlane,
) -> CadResult<HatchLoop> {
    let to_2d = plane_projection(plane);
    let mut points = Vec::with_capacity(loop_.segments.len());
    let mut bulges = Vec::with_capacity(loop_.segments.len());
    // A two-segment loop (one arc and one closing chord/bridge) is the thinnest
    // loop the creation validator can represent: it needs three vertices, so the
    // arc is split **exactly** into two half-arcs (same circle, `tan(sweep/8)`
    // each) — never sampled. This mirrors the face walk's exact split.
    let split_two = loop_.segments.len() == 2;
    for (index, segment) in loop_.segments.iter().enumerate() {
        points.push(to_2d(loop_.points[index]));
        // An `HPGAPTOL` gap bridge is a straight segment between two formerly
        // free endpoints: bulge 0, no source shape.
        if segment.edge >= stitched.edge_shape.len() {
            bulges.push(0.0);
            continue;
        }
        let shape = &shapes[stitched.edge_shape[segment.edge]];
        let bulge = segment_bulge(shape, segment.reversed, plane)?;
        let BoundaryShape::Arc { center, sweep, .. } = shape else {
            bulges.push(bulge);
            continue;
        };
        if !split_two {
            bulges.push(bulge);
            continue;
        }
        let sweep = if segment.reversed { -*sweep } else { *sweep };
        let center_2d = to_2d(*center);
        let start_2d = to_2d(loop_.points[index]);
        let radius = (start_2d[0] - center_2d[0]).hypot(start_2d[1] - center_2d[1]);
        let middle_angle =
            (start_2d[1] - center_2d[1]).atan2(start_2d[0] - center_2d[0]) + sweep / 2.0;
        let middle = [
            center_2d[0] + radius * middle_angle.cos(),
            center_2d[1] + radius * middle_angle.sin(),
        ];
        let half = (sweep / 8.0).tan();
        bulges.push(half);
        points.push(middle);
        bulges.push(half);
    }
    Ok(HatchLoop::new(
        points,
        bulges,
        HatchLoopFlags(HatchLoopFlags::POLYLINE),
    ))
}
/// The bulge one stitched segment contributes.
pub(crate) fn segment_bulge(
    shape: &BoundaryShape,
    reversed: bool,
    plane: &HatchPlane,
) -> CadResult<f64> {
    match shape {
        BoundaryShape::Line { .. } => Ok(0.0),
        BoundaryShape::Arc {
            object,
            normal,
            sweep,
            ..
        } => {
            let Some(normal) = unit(*normal) else {
                return Err(CadError::InvalidInput(format!(
                    "HATCH boundary entity {} (arc) has a degenerate normal",
                    object.0
                )));
            };
            if dot(normal, plane.normal) <= 0.0 {
                return Err(CadError::InvalidInput(format!(
                    "HATCH boundary entity {} (arc) sweeps against the boundary plane normal; a \
                     mirrored arc cannot be stitched into this hatch plane",
                    object.0
                )));
            }
            let sweep = if reversed { -*sweep } else { *sweep };
            Ok((sweep / 4.0).tan())
        }
        _ => Err(CadError::InvalidInput(
            "HATCH internal: a stitched boundary segment is not a LINE or an ARC".into(),
        )),
    }
}
/// The hatch plane's own OCS 2D projection.
///
/// Recovered through `HatchPlane::to_world`, so the loop frame can never disagree
/// with the plane the fill and the display use.
pub(crate) fn plane_projection(plane: &HatchPlane) -> impl Fn(Point3) -> [f64; 2] {
    let origin = plane.to_world([0.0, 0.0]);
    let axis_x = sub(plane.to_world([1.0, 0.0]), origin);
    let axis_y = sub(plane.to_world([0.0, 1.0]), origin);
    move |point: Point3| {
        let relative = sub(point, origin);
        [dot(relative, axis_x), dot(relative, axis_y)]
    }
}
/// Build one OCS-2D loop from a classified **closed** boundary entity.
pub(crate) fn boundary_loop(shape: &BoundaryShape, plane: &HatchPlane) -> CadResult<HatchLoop> {
    let to_2d = plane_projection(plane);
    let flags = HatchLoopFlags(HatchLoopFlags::POLYLINE);
    match shape {
        BoundaryShape::Circle { center, radius, .. } => {
            // Four quarter arcs: every vertex sits on the circle and every bulge
            // is `tan(pi/8)`, so the boundary is exactly the circle.
            let center = to_2d(*center);
            let bulge = std::f64::consts::FRAC_PI_8.tan();
            let points = (0..4)
                .map(|index| {
                    let angle = index as f64 * std::f64::consts::FRAC_PI_2;
                    let (sin, cos) = angle.sin_cos();
                    [center[0] + radius * cos, center[1] + radius * sin]
                })
                .collect();
            Ok(HatchLoop::new(points, vec![bulge; 4], flags))
        }
        BoundaryShape::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
            ..
        } => {
            let Some(major_unit) = unit(*major_axis) else {
                return Err(CadError::InvalidInput(
                    "HATCH ellipse boundary has a degenerate major axis".into(),
                ));
            };
            let Some(normal_unit) = unit(*normal) else {
                return Err(CadError::InvalidInput(
                    "HATCH ellipse boundary has a degenerate normal".into(),
                ));
            };
            let major_length = length(*major_axis);
            // `minor = cross(normal, major_unit) * major_length * |ratio|`, exactly
            // the renderer's ellipse frame.
            let minor = scale(cross(normal_unit, major_unit), major_length * ratio.abs());
            let points = (0..ELLIPSE_SEGMENTS)
                .map(|index| {
                    let t = start + sweep * index as f64 / ELLIPSE_SEGMENTS as f64;
                    let (sin, cos) = t.sin_cos();
                    to_2d(add(
                        *center,
                        add(scale(*major_axis, cos), scale(minor, sin)),
                    ))
                })
                .collect();
            Ok(HatchLoop::new(points, vec![0.0; ELLIPSE_SEGMENTS], flags))
        }
        BoundaryShape::Polyline { points, bulges, .. } => {
            let points = points.iter().map(|point| to_2d(*point)).collect::<Vec<_>>();
            let bulges = if bulges.is_empty() {
                vec![0.0; points.len()]
            } else {
                bulges.clone()
            };
            Ok(HatchLoop::new(points, bulges, flags))
        }
        BoundaryShape::Line { .. } | BoundaryShape::Arc { .. } => Err(CadError::InvalidInput(
            "HATCH internal: a LINE/ARC edge must be stitched, not converted on its own".into(),
        )),
    }
}

// ---------------------------------------------------------------------------
// Small vector algebra (the domain's helpers are private; `cad-app` only needs
// the few operations below).
// ---------------------------------------------------------------------------
pub(crate) fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}
pub(crate) fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}
pub(crate) fn scale(v: Point3, factor: f64) -> Point3 {
    Point3 {
        x: v.x * factor,
        y: v.y * factor,
        z: v.z * factor,
    }
}
pub(crate) fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
pub(crate) fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}
pub(crate) fn length(v: Point3) -> f64 {
    v.x.hypot(v.y).hypot(v.z)
}
/// The unit vector, or `None` for a zero/non-finite vector.
pub(crate) fn unit(v: Point3) -> Option<Point3> {
    let length = length(v);
    if !length.is_finite() || length <= 1e-12 {
        None
    } else {
        Some(scale(v, 1.0 / length))
    }
}
