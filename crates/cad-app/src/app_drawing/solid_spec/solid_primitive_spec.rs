#![allow(unused_imports, unused_macros)]
use super::*;

/// Map one typed construction onto the modeler seam.
///
/// `elevation` is the session `ELEV` token
/// ([`crate::SessionState::drafting_extras`] → `DraftingExtras::elev`); it is read
/// only by the plan forms (see the module docs).
pub(crate) fn solid_primitive_spec(
    kind: PrimitiveKind,
    input: &SolidPrimitiveCommand,
    elevation: f64,
) -> CadResult<PrimitiveSpec> {
    match kind {
        PrimitiveKind::Box => {
            let (origin, length, width, height) = basal_extents(kind, input, elevation)?;
            Ok(PrimitiveSpec::Box {
                origin,
                length,
                width,
                height,
            })
        }
        PrimitiveKind::Wedge => {
            let (origin, length, width, height) = basal_extents(kind, input, elevation)?;
            Ok(PrimitiveSpec::Wedge {
                origin,
                length,
                width,
                height,
            })
        }
        PrimitiveKind::Pyramid => pyramid_spec(input, elevation),
        PrimitiveKind::Cylinder => cylinder_spec(input, elevation),
        PrimitiveKind::Sphere => sphere_spec(input, elevation),
        PrimitiveKind::Cone => cone_spec(input, elevation),
        PrimitiveKind::Torus => torus_spec(input, elevation),
    }
}
/// `BOX` / `WEDGE`: the shared prompt set (corner/centre, `Cube`/`Length`,
/// height). Both kinds reduce to one axis-aligned `{origin, length, width,
/// height}`; only the modeler's body differs.
pub(crate) fn basal_extents(
    kind: PrimitiveKind,
    input: &SolidPrimitiveCommand,
    elevation: f64,
) -> CadResult<(Point3, f64, f64, f64)> {
    match input {
        SolidPrimitiveCommand::Points(points) => match kind {
            PrimitiveKind::Box => {
                require_arity(kind, points, 2)?;
                let (p0, p1) = (points[0], points[1]);
                require_finite(kind, &[p0, p1])?;
                let (low, high) = (min_point(p0, p1), max_point(p0, p1));
                Ok((
                    low,
                    require_extent(kind, "dx (|p1.x - p0.x|)", high.x - low.x)?,
                    require_extent(kind, "dy (|p1.y - p0.y|)", high.y - low.y)?,
                    require_extent(kind, "dz (|p1.z - p0.z|)", high.z - low.z)?,
                ))
            }
            PrimitiveKind::Wedge => wedge_points(points),
            // `solid_primitive_spec` routes every other kind away from here.
            _ => Err(option_not_supported(kind, input)),
        },
        SolidPrimitiveCommand::Cube { corner, edge } => {
            let (x, y) = require_plan_point(kind, "corner", *corner)?;
            let edge = require_extent(kind, "edge", *edge)?;
            Ok((point3(x, y, plan_z(elevation)?), edge, edge, edge))
        }
        SolidPrimitiveCommand::CenterPoints { center, corner } => {
            // AutoCAD's `Center` is centred on the point **in height too**:
            // `corner` is one corner and its mirror image about `center` is the
            // opposite corner, so the body spans `center ± (corner - center)`.
            require_finite(kind, &[*center, *corner])?;
            let opposite = point3(
                2.0 * center.x - corner.x,
                2.0 * center.y - corner.y,
                2.0 * center.z - corner.z,
            );
            require_finite(kind, &[opposite])?;
            let (low, high) = (min_point(opposite, *corner), max_point(opposite, *corner));
            Ok((
                low,
                require_extent(kind, "2 * |corner.x - center.x|", high.x - low.x)?,
                require_extent(kind, "2 * |corner.y - center.y|", high.y - low.y)?,
                require_extent(kind, "2 * |corner.z - center.z|", high.z - low.z)?,
            ))
        }
        SolidPrimitiveCommand::CenterCube { center, edge } => {
            let (x, y) = require_plan_point(kind, "center", *center)?;
            let edge = require_extent(kind, "edge", *edge)?;
            let half = edge / 2.0;
            let origin = point3(x - half, y - half, plan_z(elevation)? - half);
            require_finite(kind, &[origin])?;
            Ok((origin, edge, edge, edge))
        }
        SolidPrimitiveCommand::CenterLengths {
            center,
            length,
            width,
            height,
        } => {
            let (x, y) = require_plan_point(kind, "center", *center)?;
            let [length, width, height] = require_extents(
                kind,
                [("length", *length), ("width", *width), ("height", *height)],
            )?;
            let origin = point3(
                x - length / 2.0,
                y - width / 2.0,
                plan_z(elevation)? - height / 2.0,
            );
            require_finite(kind, &[origin])?;
            Ok((origin, length, width, height))
        }
        SolidPrimitiveCommand::Length {
            corner,
            length,
            width,
            height,
        } => {
            let (x, y) = require_plan_point(kind, "corner", *corner)?;
            let [length, width, height] = require_extents(
                kind,
                [("length", *length), ("width", *width), ("height", *height)],
            )?;
            Ok((point3(x, y, plan_z(elevation)?), length, width, height))
        }
        other => Err(option_not_supported(kind, other)),
    }
}
/// `WEDGE`'s explicit 3D form: two base corners and a height point.
///
/// The base must be one plane (a tilted base has no single height), and the tall
/// face is at the **minimum-x** corner (`polyhedra::wedge_brep`'s convention), so
/// reversing `p0`/`p1` never moves it.
pub(crate) fn wedge_points(points: &[Point3]) -> CadResult<(Point3, f64, f64, f64)> {
    let kind = PrimitiveKind::Wedge;
    require_arity(kind, points, 3)?;
    let (p0, p1, p2) = (points[0], points[1], points[2]);
    require_finite(kind, &[p0, p1, p2])?;
    let dx = (p1.x - p0.x).abs();
    let dy = (p1.y - p0.y).abs();
    let length = require_extent(kind, "dx (|p1.x - p0.x|)", dx)?;
    let width = require_extent(kind, "dy (|p1.y - p0.y|)", dy)?;
    let scale = length.max(width).max(1.0);
    if (p0.z - p1.z).abs() > 1e-9 * scale {
        return Err(CadError::InvalidInput(format!(
            "wedge.base_not_coplanar: the two base corners must share z, got {} and {}",
            p0.z, p1.z
        )));
    }
    let origin = Point3 {
        x: p0.x.min(p1.x),
        y: p0.y.min(p1.y),
        z: p0.z.min(p1.z),
    };
    let height = require_extent(kind, "height (p2.z - base z)", p2.z - origin.z)?;
    Ok((origin, length, width, height))
}
/// `PYRAMID`: the explicit 3D square-base form and the typed regular n-gon base.
///
/// The n-gon form reuses the `POLYGON` command's construction
/// ([`crate::draw_tool::polygon_vertices`] /
/// [`crate::draw_tool::circumscribed_polygon_vertices`]) to place the ring, then
/// passes the ring's own vertex radius and first-vertex angle to the modeler
/// seam, so the base vertices are exactly what `POLYGON` would draw.
///
/// The optional `top_radius` is AutoCAD's `Top radius` truncation: the top ring
/// is the same construction at the scaled vertex radius, so the body is one
/// authored planar B-rep (the side faces share the apex form's planes). `0` is
/// the prompt's documented default apex and maps to the apex spec; a value equal
/// to the base radius is a straight prism and is refused by name
/// (`pyramid.equal_radii`), and a larger one is `pyramid.top_radius`.
pub(crate) fn pyramid_spec(
    input: &SolidPrimitiveCommand,
    elevation: f64,
) -> CadResult<PrimitiveSpec> {
    let kind = PrimitiveKind::Pyramid;
    if let SolidPrimitiveCommand::PyramidPolygon {
        base,
        radius,
        sides,
        circumscribed,
        height,
        top_radius,
    } = input
    {
        let [x, y] = *base;
        if !x.is_finite() || !y.is_finite() {
            return Err(CadError::InvalidInput(format!(
                "pyramid.invalid_point: the base centre must be finite, got ({x}, {y})"
            )));
        }
        if !(crate::draw_tool::MIN_POLYGON_SIDES..=crate::draw_tool::MAX_POLYGON_SIDES)
            .contains(sides)
        {
            return Err(CadError::InvalidInput(format!(
                "pyramid.sides: the side count must be between {} and {}, got {sides}",
                crate::draw_tool::MIN_POLYGON_SIDES,
                crate::draw_tool::MAX_POLYGON_SIDES
            )));
        }
        // Pre-check with the same floor the `POLYGON` ring uses, so a degenerate
        // radius is this command's named refusal rather than the shared
        // construction's unqualified message.
        if !radius.is_finite() || *radius <= crate::draw_tool::polygon_radius_floor() {
            return Err(CadError::InvalidInput(format!(
                "pyramid.radius: the base radius must be finite and positive, got {radius}"
            )));
        }
        let base_z = plan_z(elevation)?;
        let centre = point3(x, y, base_z);
        // The picked direction is `+X` (`POLYGON`'s pointer direction is arbitrary
        // but the typed form has no second pick); the circumscribed ring derives
        // its own vertex radius and half-step offset from it.
        let radius_point = point3(x + radius, y, base_z);
        let ring = if *circumscribed {
            crate::draw_tool::circumscribed_polygon_vertices(centre, radius_point, *sides)
        } else {
            crate::draw_tool::polygon_vertices(centre, radius_point, *sides)
        }
        .map_err(|error| CadError::InvalidInput(format!("pyramid.invalid_base: {error}")))?;
        let first = *ring.first().ok_or_else(|| {
            CadError::InvalidInput("pyramid.invalid_base: the base ring is empty".into())
        })?;
        let vertex_radius = planar_distance(centre, first);
        let rotation = (first.y - centre.y).atan2(first.x - centre.x);
        let height = require_extent(kind, "height", *height)?;
        // AutoCAD's `Top radius`: `0` is the documented default apex, a value
        // strictly inside `(0, radius)` truncates, and a value at/above the base
        // radius has no top ring this command can draw (a straight prism is not
        // a pyramid). The top ring is the *same* construction scaled by the
        // typed radii ratio, so an inscribed/circumscribed base keeps its ring
        // kind on both ends.
        let top_vertex_radius = match *top_radius {
            None => None,
            Some(top) if !top.is_finite() => {
                return Err(CadError::InvalidInput(format!(
                    "pyramid.top_radius: the top radius must be finite, got {top}"
                )))
            }
            Some(0.0) => None,
            Some(top) if top < 0.0 => {
                return Err(CadError::InvalidInput(format!(
                    "pyramid.top_radius: the top radius must be positive (0 is the apex), got \
                     {top}"
                )))
            }
            Some(top) => {
                if (top - radius).abs() <= 1e-12 * radius.max(1.0) {
                    return Err(CadError::InvalidInput(format!(
                        "pyramid.equal_radii: the top radius {top} equals the base radius \
                         {radius}; that is a straight prism, not a pyramid (use EXTRUDE or \
                         POLYSOLID)"
                    )));
                }
                if top > *radius {
                    return Err(CadError::InvalidInput(format!(
                        "pyramid.top_radius: the top radius {top} must be smaller than the base \
                         radius {radius}"
                    )));
                }
                Some(vertex_radius * (top / radius))
            }
        };
        return Ok(match top_vertex_radius {
            None => PrimitiveSpec::PyramidNgon {
                base_center: centre,
                radius: vertex_radius,
                sides: *sides,
                rotation,
                height,
            },
            Some(top_radius) => PrimitiveSpec::PyramidNgonFrustum {
                base_center: centre,
                radius: vertex_radius,
                top_radius,
                sides: *sides,
                rotation,
                height,
            },
        });
    }
    let SolidPrimitiveCommand::Points(points) = input else {
        return Err(option_not_supported(kind, input));
    };
    require_arity(kind, points, 3)?;
    let (p0, p1, apex) = (points[0], points[1], points[2]);
    require_finite(kind, &[p0, p1, apex])?;
    let dx = (p1.x - p0.x).abs();
    let dy = (p1.y - p0.y).abs();
    let length = require_extent(kind, "dx (|p1.x - p0.x|)", dx)?;
    let width = require_extent(kind, "dy (|p1.y - p0.y|)", dy)?;
    // A rectangular base would need a different apex rule than the seam's
    // square-base `Pyramid`; refuse rather than silently square it.
    let scale = length.max(width).max(1.0);
    if (dx - dy).abs() > 1e-9 * scale {
        return Err(CadError::InvalidInput(format!(
            "pyramid.invalid_base: the base must be square, got {dx} x {dy}"
        )));
    }
    // The base is one horizontal plane (`z = p0.z = p1.z`), exactly like WEDGE:
    // a tilted base has no single height, and silently taking the lower z would
    // drop the other corner's z.
    if (p0.z - p1.z).abs() > 1e-9 * scale {
        return Err(CadError::InvalidInput(format!(
            "pyramid.base_not_coplanar: the two base corners must share z, got {} and {}",
            p0.z, p1.z
        )));
    }
    let base_z = p0.z.min(p1.z);
    let centre = Point3 {
        x: (p0.x + p1.x) / 2.0,
        y: (p0.y + p1.y) / 2.0,
        z: base_z,
    };
    let off_centre = ((apex.x - centre.x).powi(2) + (apex.y - centre.y).powi(2)).sqrt();
    if off_centre > 1e-9 * scale {
        return Err(CadError::InvalidInput(format!(
            "pyramid.invalid_base: the apex must be over the base centre, it is \
             {off_centre} away in xy"
        )));
    }
    Ok(PrimitiveSpec::Pyramid {
        base_center: centre,
        length,
        height: require_extent(kind, "height (apex.z - base z)", apex.z - base_z)?,
    })
}
pub(crate) fn cylinder_spec(
    input: &SolidPrimitiveCommand,
    elevation: f64,
) -> CadResult<PrimitiveSpec> {
    let kind = PrimitiveKind::Cylinder;
    match input {
        SolidPrimitiveCommand::Points(points) => {
            require_arity(kind, points, 3)?;
            let (centre, radius_point, top) = (points[0], points[1], points[2]);
            require_finite(kind, &[centre, radius_point, top])?;
            Ok(PrimitiveSpec::Cylinder {
                origin: centre,
                radius: require_extent(
                    kind,
                    "radius (|r - c| in xy)",
                    planar_distance(centre, radius_point),
                )?,
                height: require_extent(kind, "height (t.z - c.z)", top.z - centre.z)?,
            })
        }
        SolidPrimitiveCommand::CylinderPlan { base, height } => {
            let (origin, radius) = plan_circle(kind, *base, elevation)?;
            Ok(PrimitiveSpec::Cylinder {
                origin,
                radius,
                height: require_extent(kind, "height", *height)?,
            })
        }
        other => Err(option_not_supported(kind, other)),
    }
}
pub(crate) fn sphere_spec(
    input: &SolidPrimitiveCommand,
    elevation: f64,
) -> CadResult<PrimitiveSpec> {
    let kind = PrimitiveKind::Sphere;
    match input {
        SolidPrimitiveCommand::Points(points) => {
            require_arity(kind, points, 2)?;
            let (centre, radius_point) = (points[0], points[1]);
            require_finite(kind, &[centre, radius_point])?;
            Ok(PrimitiveSpec::Sphere {
                origin: centre,
                radius: require_extent(kind, "radius (|p1 - p0|)", distance(centre, radius_point))?,
            })
        }
        SolidPrimitiveCommand::SphereDiameter { center, diameter } => {
            let (x, y) = require_plan_point(kind, "center", *center)?;
            Ok(PrimitiveSpec::Sphere {
                origin: point3(x, y, plan_z(elevation)?),
                radius: require_extent(kind, "diameter", *diameter)? / 2.0,
            })
        }
        SolidPrimitiveCommand::SphereTwoPoint { first, second } => {
            // `2P` is the one option form whose points are documented as
            // anywhere in 3D space, so it carries explicit coordinates.
            require_finite(kind, &[*first, *second])?;
            let radius = require_extent(
                kind,
                "2P diameter (|second - first|)",
                distance(*first, *second),
            )? / 2.0;
            Ok(PrimitiveSpec::Sphere {
                origin: Point3 {
                    x: (first.x + second.x) / 2.0,
                    y: (first.y + second.y) / 2.0,
                    z: (first.z + second.z) / 2.0,
                },
                radius,
            })
        }
        other => Err(option_not_supported(kind, other)),
    }
}
