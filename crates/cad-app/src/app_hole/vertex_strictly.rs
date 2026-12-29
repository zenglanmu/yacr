
/// Whether `point` is strictly inside the ring `index`: the exact membership
/// of the ring's true curves (`face_inside`) when it has an exact 2D
/// description, otherwise the sampled polygon's `point_strictly_inside`.
fn vertex_strictly_inside_ring(
    point: [f64; 2],
    loops: &[Vec<[f64; 2]>],
    sampled_loops: &[&BrepLoop],
    index: usize,
    frame: face_distance::FaceFrame,
) -> bool {
    face_inside::exact_point_strictly_inside_loop(sampled_loops[index], frame, point)
        .unwrap_or_else(|| point_strictly_inside(point, &loops[index]))
}

/// Whether any true curve edge of ring `first` intersects any true curve edge
/// of ring `second`: `face_intersect::exact_rings_intersect` when both loops
/// have an exact 2D description, otherwise the sampled `rings_intersect`.
fn rings_intersect_exact(
    first: usize,
    second: usize,
    loops: &[Vec<[f64; 2]>],
    sampled_loops: &[&BrepLoop],
    frame: face_distance::FaceFrame,
) -> bool {
    face_intersect::exact_rings_intersect(sampled_loops[first], sampled_loops[second], frame)
        .unwrap_or_else(|| rings_intersect(&loops[first], &loops[second]))
}

/// Classify the outer ring by strict containment and validate every inner ring.
///
/// The caller has already validated that every ring is simple.
/// A single ring is its own outer boundary. With several rings exactly one
/// must strictly contain every **sampled vertex** of every other ring, tested
/// against the candidate ring's true curves when supported (`face_inside`) and
/// the sampled polygon otherwise; every inner ring must have all vertices
/// strictly inside the outer ring, must not intersect any outer edge, and
/// inner rings must be pairwise edge-disjoint on the true curves
/// (`face_intersect`, sampled `rings_intersect` fallback) and non-nested (a
/// vertex of one sampled ring inside the other ring's true curves, same
/// exact-or-sampled vertex test). Any violation is `hole.face_loops` with a
/// reason.
fn classify_outer_loop(
    loops: &[Vec<[f64; 2]>],
    sampled_loops: &[&BrepLoop],
    frame: face_distance::FaceFrame,
) -> CadResult<usize> {
    if loops.len() == 1 {
        return Ok(0);
    }
    let mut candidates = Vec::new();
    for candidate in 0..loops.len() {
        let contains_all = loops.iter().enumerate().all(|(other, ring)| {
            other == candidate
                || ring.iter().all(|vertex| {
                    vertex_strictly_inside_ring(*vertex, loops, sampled_loops, candidate, frame)
                })
        });
        if contains_all {
            candidates.push(candidate);
        }
    }
    let outer = match candidates.as_slice() {
        [only] => *only,
        [] => return Err(face_loops_refusal("no ring contains the others")),
        _ => return Err(face_loops_refusal("more than one ring contains the others")),
    };
    for inner in 0..loops.len() {
        if inner == outer {
            continue;
        }
        if !loops[inner]
            .iter()
            .all(|vertex| vertex_strictly_inside_ring(*vertex, loops, sampled_loops, outer, frame))
        {
            return Err(face_loops_refusal(
                "an inner loop is not strictly inside the outer loop",
            ));
        }
        if rings_intersect_exact(inner, outer, loops, sampled_loops, frame) {
            return Err(face_loops_refusal("an inner loop crosses the outer loop"));
        }
        for other in (inner + 1)..loops.len() {
            if other == outer {
                continue;
            }
            if rings_intersect_exact(inner, other, loops, sampled_loops, frame) {
                return Err(face_loops_refusal("inner loops overlap"));
            }
            let nested = loops[other].iter().any(|vertex| {
                vertex_strictly_inside_ring(*vertex, loops, sampled_loops, inner, frame)
            }) || loops[inner].iter().any(|vertex| {
                vertex_strictly_inside_ring(*vertex, loops, sampled_loops, other, frame)
            });
            if nested {
                return Err(face_loops_refusal(
                    "an inner loop is nested inside another inner loop",
                ));
            }
        }
    }
    Ok(outer)
}

impl FaceRegion {
    /// Sample `face` with its placement, project its loops into the face plane
    /// and compute the area centroid of the region.
    ///
    /// `outward` is the world unit outward normal already fixed by the caller
    /// (placement-mapped surface normal, negated when the face is reversed).
    /// Returns the world-space centroid and the region used by the later
    /// radius fit. A face with no boundary points is `hole.face_empty`; every
    /// degenerate, unsupported-mixed or non-finite boundary (and every area
    /// arithmetic failure) is `hole.face_bounds`; a self-intersecting ring or a
    /// ring topology that is not exactly one outer loop whose vertices strictly
    /// contain pairwise disjoint, non-nested inner loops is `hole.face_loops`.
    pub(super) fn from_face(
        face: &BrepFace,
        placement: BrepPlacement,
        outward: Point3,
    ) -> CadResult<(Point3, FaceRegion)> {
        let mut rings_world = Vec::new();
        let mut sampled_loops: Vec<&BrepLoop> = Vec::new();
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
            sampled_loops.push(loop_);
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
        let frame = face_distance::FaceFrame {
            placement,
            origin,
            u,
            v,
            normal: outward,
        };
        let mut areas = Vec::with_capacity(loops.len());
        let mut centroids = Vec::with_capacity(loops.len());
        for (index, ring) in loops.iter().enumerate() {
            let Some((area, centroid)) = face_area::loop_area_centroid(
                sampled_loops[index],
                placement,
                origin,
                u,
                v,
                outward,
                ring,
            ) else {
                return Err(invalid(
                    "hole.face_bounds",
                    "the selected face has a degenerate boundary loop with no finite area",
                ));
            };
            areas.push(area);
            centroids.push(centroid);
        }
        validate_ring_simplicity(&loops, &sampled_loops, frame)?;
        let outer = classify_outer_loop(&loops, &sampled_loops, frame)?;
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
            if *area >= outer_area - AREA_EPSILON {
                return Err(invalid(
                    "hole.face_bounds",
                    "the selected face boundary encloses no finite area",
                ));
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
        let clearances: Vec<f64> = sampled_loops
            .iter()
            .enumerate()
            .map(|(index, loop_)| {
                face_distance::loop_clearance(loop_, frame, center, &loops[index])
            })
            .collect();
        let center_inside: Vec<bool> = sampled_loops
            .iter()
            .enumerate()
            .map(|(index, loop_)| {
                face_inside::exact_point_strictly_inside_loop(loop_, frame, center)
                    .unwrap_or_else(|| point_strictly_inside(center, &loops[index]))
            })
            .collect();
        Ok((
            world,
            FaceRegion {
                loops,
                outer,
                clearances,
                center_inside,
            },
        ))
    }

    /// Require the hole circle (`radius` in world units) to lie inside the face
    /// region: the centroid is in the material (strictly inside the outer loop
    /// and strictly outside every inner loop; the exact curve membership for
    /// `Line`/`Circle`/`Arc` loops, the sampled polygon fallback otherwise),
    /// and its distance to every loop boundary is at least
    /// `radius - DISTANCE_EPSILON`. The distance is the exact point-to-curve
    /// distance for a loop of `Line`/`Circle`/`Arc` edges and the sampled
    /// polygon edge distance for a fallback loop.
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
        if !self.center_inside[self.outer] {
            return Err(refusal());
        }
        for index in 0..self.loops.len() {
            if index != self.outer && self.center_inside[index] {
                return Err(refusal());
            }
        }
        let clearance = radius - DISTANCE_EPSILON;
        for distance in &self.clearances {
            if !distance.is_finite() || *distance < clearance {
                return Err(refusal());
            }
        }
        Ok(())
    }
}
