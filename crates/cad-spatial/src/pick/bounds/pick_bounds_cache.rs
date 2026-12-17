#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) type PickBoundsCache = HashMap<*const SemanticGeometry, Option<(Point3, Point3)>>;
#[cfg(not(test))]
pub(crate) fn bounds_culling_enabled() -> bool {
    true
}
#[cfg(test)]
pub(crate) fn bounds_culling_enabled() -> bool {
    !super::super::BYPASS_PICK_BOUNDS.with(std::cell::Cell::get)
}
/// A deliberately conservative, low-cost local bound for families whose
/// geometry is known to remain within it. Returns `None` for uncertain data.
pub(crate) fn local_pick_bounds(geometry: &SemanticGeometry) -> Option<(Point3, Point3)> {
    let mut bounds: Option<(Point3, Point3)> = None;
    let mut radius = 0.0;
    match geometry {
        SemanticGeometry::Line { start, end } => {
            if !include_bound_point(&mut bounds, *start) || !include_bound_point(&mut bounds, *end)
            {
                return None;
            }
        }
        SemanticGeometry::Point(point) => {
            if !include_bound_point(&mut bounds, *point) {
                return None;
            }
        }
        SemanticGeometry::Shape { position, .. } => {
            if !include_bound_point(&mut bounds, *position) {
                return None;
            }
        }
        // The triangle predicate intentionally permits 1e-12 barycentric
        // slack; for very large triangles that can accept points outside even
        // a tolerance-expanded vertex bound. Preserve that established result.
        // A body is unbounded here for the same reason as a mesh (its display
        // tessellation keeps the triangle predicate's slack), even when it also
        // carries edge polylines.
        SemanticGeometry::Mesh(_) | SemanticGeometry::Body3d(_) => return None,
        SemanticGeometry::PointCloud {
            transform,
            bounds_min,
            bounds_max,
            ..
        } => {
            bounds = Some(super::transformed_box_corners(
                transform,
                *bounds_min,
                *bounds_max,
            )?);
        }
        SemanticGeometry::Polyline {
            points: vertices,
            bulges,
            ..
        } if bulges.iter().all(|bulge| *bulge == 0.0) => {
            for point in vertices {
                if !include_bound_point(&mut bounds, *point) {
                    return None;
                }
            }
        }
        SemanticGeometry::Mask { boundary, .. } => {
            for point in boundary {
                if !include_bound_point(&mut bounds, *point) {
                    return None;
                }
            }
        }
        SemanticGeometry::Circle {
            center, radius: r, ..
        }
        | SemanticGeometry::Arc {
            center, radius: r, ..
        } => {
            if !include_bound_point(&mut bounds, *center) {
                return None;
            }
            radius = r.abs();
        }
        SemanticGeometry::Ellipse {
            center,
            major_axis,
            ratio,
            ..
        } => {
            if !include_bound_point(&mut bounds, *center) {
                return None;
            }
            radius = length3(*major_axis) * (1.0 + ratio.abs());
        }
        // A dimension's bound is the union of its display children, exactly
        // like a compound (ADR 0017 A.8): a child with no provable bound makes
        // the whole dimension unbounded, matching the compound rule.
        SemanticGeometry::Dimension(dimension) => {
            if dimension.display().is_empty() {
                return None;
            }
            for child in dimension.display() {
                let (child_min, child_max) = local_pick_bounds(child)?;
                bounds = Some(match bounds {
                    Some((min, max)) => (
                        Point3 {
                            x: min.x.min(child_min.x),
                            y: min.y.min(child_min.y),
                            z: min.z.min(child_min.z),
                        },
                        Point3 {
                            x: max.x.max(child_max.x),
                            y: max.y.max(child_max.y),
                            z: max.z.max(child_max.z),
                        },
                    ),
                    None => (child_min, child_max),
                });
            }
        }
        // A hatch keeps its precise boundary bound (ADR 0018 A.2): the union of
        // all loop vertices in the hatch plane. This is tighter than the
        // display-children union (whose fill mesh has no provable leaf bound)
        // and never falls back to the item AABB. A bulged loop returns `None`
        // rather than a non-conservative chord bound.
        SemanticGeometry::Hatch(hatch) => {
            let (min, max) = hatch.local_bounds()?;
            bounds = Some((min, max));
        }
        // A multileader bounds like the compound it used to be: the union of its
        // display children, so an unbounded child (text) makes it unbounded
        // rather than falling back to the item AABB (ADR 0019 decision G).
        SemanticGeometry::MultiLeader(multileader) => {
            if multileader.display().is_empty() {
                return None;
            }
            for child in multileader.display() {
                let (child_min, child_max) = local_pick_bounds(child)?;
                bounds = Some(match bounds {
                    Some((min, max)) => (
                        Point3 {
                            x: min.x.min(child_min.x),
                            y: min.y.min(child_min.y),
                            z: min.z.min(child_min.z),
                        },
                        Point3 {
                            x: max.x.max(child_max.x),
                            y: max.y.max(child_max.y),
                            z: max.z.max(child_max.z),
                        },
                    ),
                    None => (child_min, child_max),
                });
            }
        }
        // A table bounds like the compound it used to be: the union of its
        // display children (grid lines and cell text).
        SemanticGeometry::Table(table) => {
            if table.display().is_empty() {
                return None;
            }
            for child in table.display() {
                let (child_min, child_max) = local_pick_bounds(child)?;
                bounds = Some(match bounds {
                    Some((min, max)) => (
                        Point3 {
                            x: min.x.min(child_min.x),
                            y: min.y.min(child_min.y),
                            z: min.z.min(child_min.z),
                        },
                        Point3 {
                            x: max.x.max(child_max.x),
                            y: max.y.max(child_max.y),
                            z: max.z.max(child_max.z),
                        },
                    ),
                    None => (child_min, child_max),
                });
            }
        }
        // Rational splines can leave the control-point hull for invalid or
        // non-positive weights; text bounds depend on shaping/font metrics.
        // Bulged polylines likewise need their true arc extrema.
        _ => return None,
    }
    let (min, max) = bounds?;
    if !radius.is_finite() {
        return None;
    }
    Some((
        Point3 {
            x: min.x - radius,
            y: min.y - radius,
            z: min.z - radius,
        },
        Point3 {
            x: max.x + radius,
            y: max.y + radius,
            z: max.z + radius,
        },
    ))
}
pub(crate) fn include_bound_point(bounds: &mut Option<(Point3, Point3)>, point: Point3) -> bool {
    if !is_finite_point(point) {
        return false;
    }
    match bounds {
        Some((min, max)) => {
            min.x = min.x.min(point.x);
            min.y = min.y.min(point.y);
            min.z = min.z.min(point.z);
            max.x = max.x.max(point.x);
            max.y = max.y.max(point.y);
            max.z = max.z.max(point.z);
        }
        None => *bounds = Some((point, point)),
    }
    true
}
pub(crate) fn cached_local_pick_bounds(
    geometry: &SemanticGeometry,
    cache: &mut PickBoundsCache,
) -> Option<(Point3, Point3)> {
    // A hatch's precise bound is a single O(vertices) pass over its loops
    // (`HatchGeometry::local_bounds`), not an aggregate of display children, so
    // it is cached on its own key rather than through the child union below. It
    // is cached at all for parity with its peers: a hatch replaces the compound
    // it used to be (P6a-1), and a shared placement should not recompute it.
    if let SemanticGeometry::Hatch(hatch) = geometry {
        let key = geometry as *const SemanticGeometry;
        if let Some(bounds) = cache.get(&key) {
            return *bounds;
        }
        #[cfg(test)]
        super::super::PICK_BOUNDS_COMPUTED.with(|count| count.set(count.get() + 1));
        let bounds = hatch.local_bounds();
        cache.insert(key, bounds);
        return bounds;
    }
    // A dimension aggregates its display children like a compound, so it uses
    // the same cached-union path (ADR 0017 A.8).
    let children: &[SemanticGeometry] = match geometry {
        SemanticGeometry::Compound(children) => children,
        SemanticGeometry::Dimension(dimension) => dimension.display(),
        // A multileader aggregates its display children exactly like the
        // compound it used to be (ADR 0019 decision G).
        SemanticGeometry::MultiLeader(multileader) => multileader.display(),
        // A table aggregates its display children exactly like the compound it
        // used to be.
        SemanticGeometry::Table(table) => table.display(),
        // Leaf bounds are cheap and common. Avoid hashing and inserting millions
        // of one-shot leaf pointers; only reusable aggregates (compound,
        // dimension, hatch) belong in the query cache.
        _ => return local_pick_bounds(geometry),
    };
    let key = geometry as *const SemanticGeometry;
    if let Some(bounds) = cache.get(&key) {
        return *bounds;
    }
    #[cfg(test)]
    super::super::PICK_BOUNDS_COMPUTED.with(|count| count.set(count.get() + 1));

    let mut union: Option<(Point3, Point3)> = None;
    let mut all_bounded = !children.is_empty();
    for child in children {
        let Some((child_min, child_max)) = cached_local_pick_bounds(child, cache) else {
            all_bounded = false;
            break;
        };
        union = Some(match union {
            Some((mut min, mut max)) => {
                min.x = min.x.min(child_min.x);
                min.y = min.y.min(child_min.y);
                min.z = min.z.min(child_min.z);
                max.x = max.x.max(child_max.x);
                max.y = max.y.max(child_max.y);
                max.z = max.z.max(child_max.z);
                (min, max)
            }
            None => (child_min, child_max),
        });
    }
    let bounds = if all_bounded { union } else { None };
    cache.insert(key, bounds);
    bounds
}
pub(crate) fn conservative_world_bounds(
    local_bounds: Option<(Point3, Point3)>,
    transform: &Transform3,
) -> Option<(Point3, Point3)> {
    let (min, max) = local_bounds?;
    let mut world_min = Point3 {
        x: f64::INFINITY,
        y: f64::INFINITY,
        z: f64::INFINITY,
    };
    let mut world_max = Point3 {
        x: f64::NEG_INFINITY,
        y: f64::NEG_INFINITY,
        z: f64::NEG_INFINITY,
    };
    for x in [min.x, max.x] {
        for y in [min.y, max.y] {
            for z in [min.z, max.z] {
                let point = transform.apply_point(Point3 { x, y, z });
                if !is_finite_point(point) {
                    return None;
                }
                world_min.x = world_min.x.min(point.x);
                world_min.y = world_min.y.min(point.y);
                world_min.z = world_min.z.min(point.z);
                world_max.x = world_max.x.max(point.x);
                world_max.y = world_max.y.max(point.y);
                world_max.z = world_max.z.max(point.z);
            }
        }
    }
    Some((world_min, world_max))
}
/// A conservative world-space AABB for a pick item, for the broad-phase index.
///
/// This is deliberately **not** [`local_pick_bounds`]: that predicate returns
/// `None` for every family whose precise test is not provably contained in a
/// cheap box (meshes, splines, bulged polylines, text), so a broad phase built
/// on it would fall back to a precise test for those families and never narrow
/// the scan. Here every family that *can* be bounded conservatively is, and
/// only genuinely unbounded families (opaque payloads, unexpanded inserts, a
/// compound with an unbounded child) return `None`.
///
/// # Why each bound is conservative
///
/// * line / point / mask / text: the pickable geometry is exactly the vertices
///   (text tessellates to the two placeholder-box corners, matching
///   `BoundsAccumulator`), so the vertex box contains it;
/// * polyline with bulges: each bulge arc stays within its chord box expanded
///   by the arc's sagitta `|bulge| * |chord| / 2`, accumulated per segment;
/// * circle / arc / ellipse / shape: a sphere/box about the centre that
///   contains the whole curve;
/// * spline: a NURBS curve with finite positive weights lies in the convex hull
///   of its control points (and `NurbsCurve::new` rejects any other weight), and
///   the fallback path returns the control points themselves, so the
///   control-point box contains the tessellation;
/// * mesh: the vertex box, plus a relative slack that covers the triangle
///   predicate's `1e-12` barycentric acceptance slack;
/// * compound: the union of its children's bounds, or `None` when any child is
///   unbounded (an opaque child must still be offered so its `skipped` entry is
///   not lost).
///
/// The transform is applied by [`conservative_world_bounds`], which hulls the
/// eight transformed corners, so a rotated/scaled instance still fits.
pub fn pick_world_bounds(
    geometry: &SemanticGeometry,
    transform: &Transform3,
) -> Option<(Point3, Point3)> {
    let local = index_local_bounds(geometry)?;
    let (min, max) = conservative_world_bounds(Some(local), transform)?;
    // A tiny relative slack covers the mesh triangle predicate's `1e-12`
    // barycentric slack and any last-bit float disagreement, so the broad phase
    // can never reject a hit the precise stage would accept. It only ever adds
    // candidates, so the `PickReport` is unchanged.
    let slack = 1e-9
        * (max.x - min.x)
            .abs()
            .max((max.y - min.y).abs())
            .max((max.z - min.z).abs());
    if !slack.is_finite() {
        return None;
    }
    Some((
        Point3 {
            x: min.x - slack,
            y: min.y - slack,
            z: min.z - slack,
        },
        Point3 {
            x: max.x + slack,
            y: max.y + slack,
            z: max.z + slack,
        },
    ))
}
