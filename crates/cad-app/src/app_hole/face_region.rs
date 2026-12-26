//! Area centroid and face-region containment for `HOLE FACE`.
//!
//! The selected planar face is bounded by one outer loop and zero or more inner
//! (hole) loops. Every loop is sampled into a closed world-space polyline
//! (`Line` contributes its start point, a full `Circle` is sampled in 64
//! chords, a proper `Arc` in `ceil(64 * sweep / 2π)` chords, and `Unsupported`
//! curves are refused unless they are the only content of the face), projected
//! into an orthonormal frame of the face plane and treated as a polygon. The
//! loop with the largest absolute signed area is the outer boundary and every
//! other loop is subtracted:
//!
//! ```text
//! A_out = |signed_area(outer)|,  A_in_i = |signed_area(inner_i)|
//! C = (A_out · C_outer − Σ A_in_i · C_inner_i) / (A_out − Σ A_in_i)
//! ```
//!
//! where each loop's `C_i` is the polygon centroid from the shoelace cross
//! products. A loop's area is orientation-independent (`|A|`), so reversed
//! loop directions (as produced by a neighbouring face) do not change the
//! result. Curve loops therefore use the exact centroid and area of the
//! sampled polygon, a chordal approximation of the curved region; line-only
//! boundaries are exact.
//!
//! After the centroid is computed, [`FaceRegion::ensure_radius_fits`] requires
//! the whole hole circle to lie in the face region: the centroid must be
//! inside the outer loop and outside every inner loop, and its distance to
//! every loop edge must be at least `radius - DISTANCE_EPSILON`. Failure is
//! always `hole.face_bounds`, before any kernel work or transaction.

use super::*;
use cad_domain::BrepLoop;

/// Full circles are sampled into this many chords; arcs use a proportional
/// number of segments (at least one).
const CIRCLE_SEGMENTS: usize = 64;
/// A loop whose absolute polygon area is at most this is degenerate.
const AREA_EPSILON: f64 = 1e-15;
/// The centroid/edge tolerance for the fit test (`distance >= radius - eps`).
const DISTANCE_EPSILON: f64 = 1e-9;

/// One planar face region in its own 2D plane frame: the area centroid, the
/// sampled boundary loops and which loop is the outer boundary.
pub(super) struct FaceRegion {
    center: [f64; 2],
    loops: Vec<Vec<[f64; 2]>>,
    outer: usize,
}

fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn scale(vector: Point3, factor: f64) -> Point3 {
    Point3 {
        x: vector.x * factor,
        y: vector.y * factor,
        z: vector.z * factor,
    }
}

fn dot(a: Point3, b: Point3) -> f64 {
    crate::assembly::dot(a, b)
}

fn cross(a: Point3, b: Point3) -> Point3 {
    crate::assembly::cross(a, b)
}

/// Orthonormal frame `(u, v, normal)` of a plane, matching the tessellator's
/// `frame_from`: `u` is `preferred_x` projected into the plane (or a fallback
/// axis when it is parallel to the normal) and `v = normal × u`.
fn frame_from(axis: Point3, preferred_x: Point3) -> Option<(Point3, Point3, Point3)> {
    let z = crate::assembly::normalized(axis)?;
    let mut x = sub(preferred_x, scale(z, dot(preferred_x, z)));
    if dot(x, x).sqrt() < 1e-9 {
        let alt = if z.x.abs() < 0.9 {
            Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            }
        } else {
            Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            }
        };
        x = sub(alt, scale(z, dot(alt, z)));
    }
    let x = crate::assembly::normalized(x)?;
    let y = cross(z, x);
    Some((x, y, z))
}

/// Drop consecutive (and wrap-around) duplicate points from a ring.
fn dedupe_ring(points: &mut Vec<Point3>) {
    points.dedup_by(|a, b| {
        let d = sub(*a, *b);
        dot(d, d) <= 1e-18
    });
    while points.len() >= 2 {
        let d = sub(points[0], points[points.len() - 1]);
        if dot(d, d) <= 1e-18 {
            points.pop();
        } else {
            break;
        }
    }
}

/// Sample one boundary loop into its closed point cycle.
///
/// Returns `Ok(None)` when the loop yields no sample at all (empty, or only
/// unsupported curves — the old `hole.face_empty` case). An unsupported curve
/// mixed with supported geometry, a non-positive/non-finite radius, a
/// degenerate curve frame, an improper arc or a loop with fewer than three
/// distinct points is `hole.face_bounds`: the region cannot be bounded.
fn sample_loop(loop_: &BrepLoop) -> CadResult<Option<Vec<Point3>>> {
    let mut points = Vec::new();
    let mut unsupported = false;
    for curve in &loop_.edges {
        match curve {
            BrepCurve::Line { start, .. } => points.push(*start),
            BrepCurve::Circle {
                center,
                normal,
                u_dir,
                radius,
            } => {
                if !(radius.is_finite() && *radius > 0.0) {
                    return Err(invalid(
                        "hole.face_bounds",
                        "the selected face has a circular boundary with a non-positive or \
                         non-finite radius",
                    ));
                }
                let Some((u, v, _)) = frame_from(*normal, *u_dir) else {
                    return Err(invalid(
                        "hole.face_bounds",
                        "the selected face has a degenerate circular boundary frame",
                    ));
                };
                for index in 0..CIRCLE_SEGMENTS {
                    let turn = std::f64::consts::TAU * (index as f64) / (CIRCLE_SEGMENTS as f64);
                    points.push(add(
                        *center,
                        add(
                            scale(u, *radius * turn.cos()),
                            scale(v, *radius * turn.sin()),
                        ),
                    ));
                }
            }
            BrepCurve::Arc {
                center,
                normal,
                u_dir,
                radius,
                start,
                end,
            } => {
                if !(radius.is_finite() && *radius > 0.0) {
                    return Err(invalid(
                        "hole.face_bounds",
                        "the selected face has an arc boundary with a non-positive or \
                         non-finite radius",
                    ));
                }
                let Some((u, v, _)) = frame_from(*normal, *u_dir) else {
                    return Err(invalid(
                        "hole.face_bounds",
                        "the selected face has a degenerate arc boundary frame",
                    ));
                };
                let angle = |point: Point3| {
                    let d = sub(point, *center);
                    dot(d, v).atan2(dot(d, u))
                };
                let from = angle(*start);
                let to = angle(*end);
                if !from.is_finite() || !to.is_finite() {
                    return Err(invalid(
                        "hole.face_bounds",
                        "the selected face has an arc boundary with a non-finite endpoint angle",
                    ));
                }
                let delta = to - from;
                let sweep = if delta > 0.0 {
                    delta
                } else {
                    delta + std::f64::consts::TAU
                };
                if !(sweep > 0.0 && sweep < std::f64::consts::TAU) {
                    return Err(invalid(
                        "hole.face_bounds",
                        "the selected face has an arc boundary that does not sweep a proper \
                         part of one turn",
                    ));
                }
                let segments = ((CIRCLE_SEGMENTS as f64) * sweep / std::f64::consts::TAU)
                    .ceil()
                    .max(1.0) as usize;
                points.push(*start);
                for index in 1..segments {
                    let turn = from + sweep * (index as f64) / (segments as f64);
                    points.push(add(
                        *center,
                        add(
                            scale(u, *radius * turn.cos()),
                            scale(v, *radius * turn.sin()),
                        ),
                    ));
                }
            }
            BrepCurve::Unsupported { .. } => unsupported = true,
        }
    }
    dedupe_ring(&mut points);
    if unsupported {
        if points.is_empty() {
            return Ok(None);
        }
        return Err(invalid(
            "hole.face_bounds",
            "the selected face has an unsupported boundary curve, so the hole region cannot \
             be bounded",
        ));
    }
    if points.is_empty() {
        return Ok(None);
    }
    if points.len() < 3 {
        return Err(invalid(
            "hole.face_bounds",
            "the selected face has a degenerate boundary loop with fewer than three distinct \
             points",
        ));
    }
    Ok(Some(points))
}

/// Signed polygon area and polygon centroid from the shoelace sums.
///
/// `None` for a non-finite or zero-area polygon.
fn polygon_area_centroid(ring: &[[f64; 2]]) -> Option<(f64, [f64; 2])> {
    let count = ring.len();
    if count < 3 {
        return None;
    }
    let mut twice_area = 0.0;
    let mut weighted_x = 0.0;
    let mut weighted_y = 0.0;
    for index in 0..count {
        let a = ring[index];
        let b = ring[(index + 1) % count];
        let cross = a[0] * b[1] - b[0] * a[1];
        twice_area += cross;
        weighted_x += (a[0] + b[0]) * cross;
        weighted_y += (a[1] + b[1]) * cross;
    }
    if !(twice_area.is_finite() && weighted_x.is_finite() && weighted_y.is_finite()) {
        return None;
    }
    let area = 0.5 * twice_area;
    if area.abs() <= AREA_EPSILON {
        return None;
    }
    let factor = 1.0 / (6.0 * area);
    Some((area, [weighted_x * factor, weighted_y * factor]))
}

/// Squared-free distance from `point` to the segment `start..end`.
fn point_to_segment(point: [f64; 2], start: [f64; 2], end: [f64; 2]) -> f64 {
    let dx = end[0] - start[0];
    let dy = end[1] - start[1];
    let length_squared = dx * dx + dy * dy;
    let parameter = if length_squared > 0.0 {
        (((point[0] - start[0]) * dx + (point[1] - start[1]) * dy) / length_squared).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let x = start[0] + parameter * dx;
    let y = start[1] + parameter * dy;
    ((point[0] - x).powi(2) + (point[1] - y).powi(2)).sqrt()
}

impl FaceRegion {
    /// Sample `face` with its placement, project its loops into the face plane
    /// and compute the area centroid of the region.
    ///
    /// `outward` is the world unit outward normal already fixed by the caller
    /// (placement-mapped surface normal, negated when the face is reversed).
    /// Returns the world-space centroid and the region used by the later
    /// radius fit. A face with no boundary points is `hole.face_empty`; every
    /// degenerate, unsupported-mixed or non-finite boundary is
    /// `hole.face_bounds`.
    pub(super) fn from_face(
        face: &BrepFace,
        placement: BrepPlacement,
        outward: Point3,
    ) -> CadResult<(Point3, FaceRegion)> {
        let mut rings_world = Vec::new();
        for loop_ in &face.loops {
            let Some(points) = sample_loop(loop_)? else {
                continue;
            };
            let world: Vec<Point3> = points
                .into_iter()
                .map(|point| placement.apply(point))
                .collect();
            if world
                .iter()
                .any(|point| !(point.x.is_finite() && point.y.is_finite() && point.z.is_finite()))
            {
                return Err(invalid(
                    "hole.face_bounds",
                    "the selected face has a non-finite boundary point",
                ));
            }
            rings_world.push(world);
        }
        if rings_world.is_empty() {
            return Err(invalid(
                "hole.face_empty",
                "the selected face has no boundary points to place the hole on",
            ));
        }
        let Some((u, v, _)) = frame_from(
            outward,
            Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        ) else {
            return Err(invalid(
                "hole.face_bounds",
                "the selected face plane frame is degenerate",
            ));
        };
        let origin = rings_world[0][0];
        let loops: Vec<Vec<[f64; 2]>> = rings_world
            .iter()
            .map(|ring| {
                ring.iter()
                    .map(|point| {
                        let d = sub(*point, origin);
                        [dot(d, u), dot(d, v)]
                    })
                    .collect()
            })
            .collect();
        let mut areas = Vec::with_capacity(loops.len());
        let mut centroids = Vec::with_capacity(loops.len());
        for ring in &loops {
            let Some((area, centroid)) = polygon_area_centroid(ring) else {
                return Err(invalid(
                    "hole.face_bounds",
                    "the selected face has a degenerate boundary loop with no finite area",
                ));
            };
            areas.push(area.abs());
            centroids.push(centroid);
        }
        let mut outer = 0usize;
        for index in 1..areas.len() {
            if areas[index] > areas[outer] {
                outer = index;
            }
        }
        let outer_area = areas[outer];
        if outer_area <= AREA_EPSILON {
            return Err(invalid(
                "hole.face_bounds",
                "the selected face boundary encloses no finite area",
            ));
        }
        let mut total = outer_area;
        let mut weighted = [
            outer_area * centroids[outer][0],
            outer_area * centroids[outer][1],
        ];
        for (index, area) in areas.iter().enumerate() {
            if index == outer {
                continue;
            }
            total -= *area;
            weighted[0] -= *area * centroids[index][0];
            weighted[1] -= *area * centroids[index][1];
        }
        if !(total.is_finite() && total > AREA_EPSILON) {
            return Err(invalid(
                "hole.face_bounds",
                "the selected face boundary encloses no finite area",
            ));
        }
        let center = [weighted[0] / total, weighted[1] / total];
        if !(center[0].is_finite() && center[1].is_finite()) {
            return Err(invalid(
                "hole.face_bounds",
                "the selected face boundary has no finite area centroid",
            ));
        }
        let world = add(origin, add(scale(u, center[0]), scale(v, center[1])));
        if !(world.x.is_finite() && world.y.is_finite() && world.z.is_finite()) {
            return Err(invalid(
                "hole.face_bounds",
                "the selected face boundary has no finite area centroid",
            ));
        }
        Ok((
            world,
            FaceRegion {
                center,
                loops,
                outer,
            },
        ))
    }

    /// Require the hole circle (`radius` in world units) to lie inside the face
    /// region: the centroid is inside the outer loop and outside every inner
    /// loop, and its distance to every loop edge is at least
    /// `radius - DISTANCE_EPSILON`.
    pub(super) fn ensure_radius_fits(&self, radius: f64) -> CadResult<()> {
        if !(radius.is_finite() && radius > 0.0) {
            return Err(invalid(
                "hole.face_bounds",
                format!("the hole radius must be finite and positive, got {radius}"),
            ));
        }
        let refusal = || {
            invalid(
                "hole.face_bounds",
                format!("the hole (radius {radius:.2}) does not fit inside the face boundary"),
            )
        };
        if !self.contains_point(self.center, self.outer) {
            return Err(refusal());
        }
        for index in 0..self.loops.len() {
            if index != self.outer && self.contains_point(self.center, index) {
                return Err(refusal());
            }
        }
        let clearance = radius - DISTANCE_EPSILON;
        for ring in &self.loops {
            let count = ring.len();
            for index in 0..count {
                let distance =
                    point_to_segment(self.center, ring[index], ring[(index + 1) % count]);
                if !distance.is_finite() || distance < clearance {
                    return Err(refusal());
                }
            }
        }
        Ok(())
    }

    /// Even-odd point-in-polygon test in the face plane.
    fn contains_point(&self, point: [f64; 2], loop_index: usize) -> bool {
        let ring = &self.loops[loop_index];
        let mut inside = false;
        let mut previous = ring.len() - 1;
        for index in 0..ring.len() {
            let a = ring[index];
            let b = ring[previous];
            let crosses = (a[1] > point[1]) != (b[1] > point[1])
                && point[0] < (b[0] - a[0]) * (point[1] - a[1]) / (b[1] - a[1]) + a[0];
            if crosses {
                inside = !inside;
            }
            previous = index;
        }
        inside
    }
}
