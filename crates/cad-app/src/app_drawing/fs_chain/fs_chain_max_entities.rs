#![allow(unused_imports, unused_macros)]
use super::*;

/// The documented `FSMODE=ON` chain bound: at most this many entities.
///
/// The bound exists so a pathological tangent network cannot build an unbounded
/// selection through repeated expansion; reaching it is a named refusal, never a
/// truncated chain.
pub(crate) const FS_CHAIN_MAX_ENTITIES: usize = 64;
/// Two tangents count as the same tangent line within this angle (radians).
///
/// `1e-3` rad (~0.057°) is far below any drawn corner and far above the direction
/// error of an analytically evaluated tangent, so a real tangency is accepted and a
/// 1° corner is not.
pub(crate) const TANGENT_ANGLE_TOLERANCE: f64 = 1e-3;
/// The result of one contact pass.
pub(crate) struct ContactPass {
    /// The visible entities to add, in drawing (chain: breadth-first) order.
    pub(crate) refs: Vec<SelectionRef>,
    /// Number of contacts the pass used (chain) or entities it touched (direct).
    pub(crate) contacts: usize,
    /// Number of entities in the pass including the seed.
    pub(crate) entities: usize,
}
/// `FSMODE=OFF`: every entity the seed touches directly.
pub(crate) fn direct_touching(
    drawing: &DrawingDatabase,
    session: &SessionState,
    document: DocumentId,
    root: cad_db::LayerScope,
    seed: &DbEntity,
    engine: &DefaultGeometryEngine,
    policy: &TolerancePolicy,
) -> CadResult<ContactPass> {
    let mut refs = Vec::new();
    for candidate in drawing.model_space() {
        if candidate.id == seed.id || !fs_supported(&candidate.geometry) {
            continue;
        }
        let reference = model_ref(document, candidate.id);
        if !ref_visibility(
            drawing,
            &session.layer_overrides,
            &session.hidden_entities,
            root,
            &reference,
        )
        .unwrap_or(false)
        {
            continue;
        }
        let points = contact_points(
            engine,
            &seed.geometry,
            &candidate.geometry,
            seed.id,
            candidate.id,
            policy,
        )?;
        if points.is_empty() {
            continue;
        }
        refs.push(reference);
    }
    let contacts = refs.len();
    Ok(ContactPass {
        refs,
        contacts,
        entities: contacts + 1,
    })
}
/// `FSMODE=ON`: the transitive tangent chain that starts at the seed.
pub(crate) fn tangent_chain(
    drawing: &DrawingDatabase,
    session: &SessionState,
    document: DocumentId,
    root: cad_db::LayerScope,
    seed: &DbEntity,
    engine: &DefaultGeometryEngine,
    policy: &TolerancePolicy,
) -> CadResult<ContactPass> {
    let tolerance = contact_tolerance(policy);
    let mut visited: BTreeSet<EntityId> = BTreeSet::new();
    visited.insert(seed.id);
    let mut frontier = vec![seed.id];
    let mut refs = Vec::new();
    let mut contacts = 0usize;

    while !frontier.is_empty() {
        let mut next = Vec::new();
        for frontier_id in std::mem::take(&mut frontier) {
            let geometry = &drawing
                .entity(frontier_id)
                .ok_or_else(|| {
                    refusal(
                        "fs.chain_not_addressable",
                        format!("chain entity {} is no longer present", frontier_id.0),
                    )
                })?
                .geometry;
            let mut continuations: Vec<(EntityId, SelectionRef, Vec<Point3>)> = Vec::new();
            for candidate in drawing.model_space() {
                if visited.contains(&candidate.id) || !fs_supported(&candidate.geometry) {
                    continue;
                }
                let reference = model_ref(document, candidate.id);
                if !ref_visibility(
                    drawing,
                    &session.layer_overrides,
                    &session.hidden_entities,
                    root,
                    &reference,
                )
                .unwrap_or(false)
                {
                    continue;
                }
                let points = contact_points(
                    engine,
                    geometry,
                    &candidate.geometry,
                    frontier_id,
                    candidate.id,
                    policy,
                )?;
                if points.is_empty() {
                    continue;
                }
                for point in &points {
                    ensure_tangent(
                        geometry,
                        &candidate.geometry,
                        *point,
                        frontier_id,
                        candidate.id,
                    )?;
                }
                continuations.push((candidate.id, reference, points));
            }
            for (index, left) in continuations.iter().enumerate() {
                for right in continuations.iter().skip(index + 1) {
                    if shares_contact(&left.2, &right.2, tolerance) {
                        return Err(refusal(
                            "fs.chain_ambiguous",
                            format!(
                                "entities {} and {} are both tangent to entity {} at the same \
                                 contact point; FSMODE=ON refuses an ambiguous branch",
                                left.0 .0, right.0 .0, frontier_id.0
                            ),
                        ));
                    }
                }
            }
            for (id, reference, points) in continuations {
                contacts += points.len();
                if visited.insert(id) {
                    refs.push(reference);
                    next.push(id);
                }
            }
        }
        if visited.len() > FS_CHAIN_MAX_ENTITIES {
            return Err(refusal(
                "fs.chain_bound",
                format!(
                    "the FSMODE=ON chain reached {} entities, past the documented bound of \
                     {FS_CHAIN_MAX_ENTITIES}; nothing was selected",
                    visited.len()
                ),
            ));
        }
        frontier = next;
    }
    Ok(ContactPass {
        refs,
        entities: visited.len(),
        contacts,
    })
}
/// The geometry kinds `FS` intersects.
///
/// Other kinds (text, hatch, dimensions, blocks, images, opaque data, meshes,
/// compounds) are not curve-touch candidates and are skipped, never silently
/// truncated inside a supported kind.
pub(crate) fn fs_supported(geometry: &SemanticGeometry) -> bool {
    matches!(
        geometry,
        SemanticGeometry::Line { .. }
            | SemanticGeometry::Circle { .. }
            | SemanticGeometry::Arc { .. }
            | SemanticGeometry::Ellipse { .. }
            | SemanticGeometry::Polyline { .. }
            | SemanticGeometry::Spline { .. }
    )
}
/// Every point at which `a` and `b` touch, de-duplicated.
///
/// The engine intersection is the truth for a crossing or tangential crossing; a
/// pair of coincident endpoints that the intersection path does not report (two
/// collinear segments sharing only an endpoint, for example) is added explicitly,
/// which is exactly the union the direct pass always used.
pub(crate) fn contact_points(
    engine: &DefaultGeometryEngine,
    a: &SemanticGeometry,
    b: &SemanticGeometry,
    a_id: EntityId,
    b_id: EntityId,
    policy: &TolerancePolicy,
) -> CadResult<Vec<Point3>> {
    let mut points = engine.intersect_local(a, b, policy).map_err(|error| {
        refusal(
            "fs.intersect",
            format!(
                "entities {} and {} could not be intersected: {error}",
                a_id.0, b_id.0
            ),
        )
    })?;
    let tolerance = contact_tolerance(policy);
    let a_ends = curve_endpoints(engine, a, policy)?;
    if !a_ends.is_empty() {
        let b_ends = curve_endpoints(engine, b, policy)?;
        for start in &a_ends {
            for end in &b_ends {
                if distance(*start, *end) <= tolerance {
                    points.push(*start);
                }
            }
        }
    }
    let mut unique: Vec<Point3> = Vec::with_capacity(points.len());
    for point in points {
        if !unique
            .iter()
            .any(|kept| distance(*kept, point) <= tolerance)
        {
            unique.push(point);
        }
    }
    Ok(unique)
}
/// Whether the contact of `a` and `b` at `point` is tangential.
///
/// A refusal names both entities, the contact point and the measured angle: the
/// pass never silently drops a non-tangent branch.
pub(crate) fn ensure_tangent(
    a: &SemanticGeometry,
    b: &SemanticGeometry,
    point: Point3,
    a_id: EntityId,
    b_id: EntityId,
) -> CadResult<()> {
    let (Some(direction_a), Some(direction_b)) = (tangent_at(a, point), tangent_at(b, point))
    else {
        return Err(refusal(
            "fs.chain_nontangent",
            format!(
                "entities {} and {} meet at ({}, {}, {}) but the contact tangent is undefined; \
                 FSMODE=ON chains resolved tangent contacts only",
                a_id.0, b_id.0, point.x, point.y, point.z
            ),
        ));
    };
    // Both directions are unit vectors, so |cross| is |sin(angle)|.
    let sine = length(cross(direction_a, direction_b));
    if !sine.is_finite() || sine > TANGENT_ANGLE_TOLERANCE {
        let degrees = if sine.is_finite() {
            sine.clamp(0.0, 1.0).asin().to_degrees()
        } else {
            f64::NAN
        };
        return Err(refusal(
            "fs.chain_nontangent",
            format!(
                "entities {} and {} meet at ({}, {}, {}) at {degrees:.3}°, not tangentially; \
                 FSMODE=ON chains tangent contacts only",
                a_id.0, b_id.0, point.x, point.y, point.z
            ),
        ));
    }
    Ok(())
}
/// The unit tangent direction of `geometry` at a point on it.
///
/// Exact per kind: a line/segment direction, the radius-perpendicular of a circle
/// or arc, the parametric derivative of an ellipse, the segment (or bulge-arc)
/// direction of a polyline, and the exact NURBS first derivative of a spline.
/// `None` means the direction cannot be resolved (degenerate geometry), which the
/// caller reports as the non-tangent refusal instead of inventing a direction.
pub(crate) fn tangent_at(geometry: &SemanticGeometry, point: Point3) -> Option<Point3> {
    let direction = match geometry {
        SemanticGeometry::Line { start, end } => unit(sub(*end, *start)),
        SemanticGeometry::Circle { center, normal, .. }
        | SemanticGeometry::Arc { center, normal, .. } => unit(cross(*normal, sub(point, *center))),
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            ..
        } => {
            let semi_major = length(*major_axis);
            if !semi_major.is_finite() || semi_major <= 0.0 {
                return None;
            }
            if !ratio.is_finite() || *ratio <= 0.0 {
                return None;
            }
            let major_unit = unit(*major_axis)?;
            let minor_unit = unit(cross(unit(*normal)?, *major_axis))?;
            let offset = sub(point, *center);
            let cos = dot(offset, major_unit) / semi_major;
            let sin = dot(offset, minor_unit) / (semi_major * *ratio);
            // P(t) = C + a·cos t·û + b·sin t·v̂  ⇒  P'(t) = −a·sin t·û + b·cos t·v̂.
            let along_major = scale(major_unit, semi_major * sin);
            let along_minor = scale(minor_unit, semi_major * *ratio * cos);
            unit(sub(along_minor, along_major))
        }
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => polyline_tangent(points, bulges, *closed, point),
        SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            ..
        } => {
            let curve =
                cad_geometry::expand_spline_source(*degree, knots, control_points, weights).ok()?;
            let (parameter, _) = cad_geometry::nearest_point_parameter(&curve, point)?;
            unit(curve.tangent(parameter))
        }
        _ => return None,
    };
    let direction = direction?;
    if length(direction) > 0.5 {
        Some(direction)
    } else {
        None
    }
}
/// The unit tangent of a polyline at `point`, from its nearest edge.
pub(crate) fn polyline_tangent(
    points: &[Point3],
    bulges: &[f64],
    closed: bool,
    point: Point3,
) -> Option<Point3> {
    let count = points.len();
    let edges = if closed {
        count
    } else {
        count.saturating_sub(1)
    };
    if edges == 0 {
        return None;
    }
    let mut best = f64::INFINITY;
    let mut direction = None;
    for index in 0..edges {
        let start = points[index];
        let end = points[(index + 1) % count];
        let bulge = bulges.get(index).copied().unwrap_or(0.0);
        let (gap, candidate) = if bulge == 0.0 || !bulge.is_finite() {
            let direction = unit(sub(end, start))?;
            let gap = distance_to_segment(point, start, end);
            (gap, direction)
        } else {
            match bulge_arc_geometry(
                start,
                end,
                bulge,
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
            ) {
                Some(SemanticGeometry::Arc { center, normal, .. }) => {
                    let direction = unit(cross(normal, sub(point, center)))?;
                    let gap = distance_to_arc(point, center, normal, start, end);
                    (gap, direction)
                }
                _ => {
                    let direction = unit(sub(end, start))?;
                    let gap = distance_to_segment(point, start, end);
                    (gap, direction)
                }
            }
        };
        if gap < best {
            best = gap;
            direction = Some(candidate);
        }
    }
    direction
}
