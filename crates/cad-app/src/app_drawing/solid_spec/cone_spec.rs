#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn cone_spec(input: &SolidPrimitiveCommand, elevation: f64) -> CadResult<PrimitiveSpec> {
    let kind = PrimitiveKind::Cone;
    match input {
        SolidPrimitiveCommand::Points(points) => {
            require_arity(kind, points, 3)?;
            let (centre, radius_point, top) = (points[0], points[1], points[2]);
            require_finite(kind, &[centre, radius_point, top])?;
            let radius_bottom = require_extent(
                kind,
                "radius_bottom (|r - c| in xy)",
                planar_distance(centre, radius_point),
            )?;
            // `0` is the seam's full-cone apex; any other value is a frustum top.
            let radius_top = planar_distance(centre, top);
            if !radius_top.is_finite() {
                return Err(CadError::InvalidInput(
                    "cone.degenerate_extent: radius_top must be finite".into(),
                ));
            }
            require_distinct_radii(radius_bottom, radius_top)?;
            Ok(PrimitiveSpec::Cone {
                origin: centre,
                radius_bottom,
                radius_top,
                height: require_extent(kind, "height (t.z - c.z)", top.z - centre.z)?,
            })
        }
        SolidPrimitiveCommand::ConePlan {
            base,
            top_radius,
            height,
        } => {
            let (origin, radius_bottom) = plan_circle(kind, *base, elevation)?;
            let radius_top = require_non_negative(kind, "top_radius", *top_radius)?;
            require_distinct_radii(radius_bottom, radius_top)?;
            Ok(PrimitiveSpec::Cone {
                origin,
                radius_bottom,
                radius_top,
                height: require_extent(kind, "height", *height)?,
            })
        }
        other => Err(option_not_supported(kind, other)),
    }
}
pub(crate) fn torus_spec(
    input: &SolidPrimitiveCommand,
    elevation: f64,
) -> CadResult<PrimitiveSpec> {
    let kind = PrimitiveKind::Torus;
    match input {
        SolidPrimitiveCommand::Points(points) => {
            require_arity(kind, points, 3)?;
            let (centre, major_point, minor_point) = (points[0], points[1], points[2]);
            require_finite(kind, &[centre, major_point, minor_point])?;
            let major = require_extent(
                kind,
                "major_radius (|m - c| in xy)",
                planar_distance(centre, major_point),
            )?;
            let minor = require_extent(
                kind,
                "minor_radius (|n - m|)",
                distance(major_point, minor_point),
            )?;
            require_tube_fits(major, minor)?;
            Ok(PrimitiveSpec::Torus {
                origin: centre,
                major_radius: major,
                minor_radius: minor,
            })
        }
        SolidPrimitiveCommand::TorusPlan { ring, tube } => {
            let (origin, major) = plan_circle(kind, *ring, elevation)?;
            let minor = plan_length(kind, *tube)?;
            require_tube_fits(major, minor)?;
            Ok(PrimitiveSpec::Torus {
                origin,
                major_radius: major,
                minor_radius: minor,
            })
        }
        other => Err(option_not_supported(kind, other)),
    }
}
/// Resolve one plan circle to its centre (base plane z = `ELEV`) and radius.
pub(crate) fn plan_circle(
    kind: PrimitiveKind,
    circle: PlanCircle,
    elevation: f64,
) -> CadResult<(Point3, f64)> {
    let z = plan_z(elevation)?;
    match circle {
        PlanCircle::Radius { center, radius } => {
            let (x, y) = require_plan_point(kind, "center", center)?;
            Ok((point3(x, y, z), require_extent(kind, "radius", radius)?))
        }
        PlanCircle::Diameter { center, diameter } => {
            let (x, y) = require_plan_point(kind, "center", center)?;
            let radius = require_extent(kind, "diameter", diameter)? / 2.0;
            Ok((point3(x, y, z), radius))
        }
        PlanCircle::TwoPoint { first, second } => {
            let (x0, y0) = require_plan_point(kind, "first diameter point", first)?;
            let (x1, y1) = require_plan_point(kind, "second diameter point", second)?;
            let diameter = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt();
            let radius =
                require_extent(kind, "2P diameter (|second - first| in xy)", diameter)? / 2.0;
            Ok((point3((x0 + x1) / 2.0, (y0 + y1) / 2.0, z), radius))
        }
    }
}
/// Resolve TORUS's tube input to a radius.
pub(crate) fn plan_length(kind: PrimitiveKind, length: PlanLength) -> CadResult<f64> {
    match length {
        PlanLength::Radius(radius) => require_extent(kind, "tube radius", radius),
        PlanLength::Diameter(diameter) => {
            Ok(require_extent(kind, "tube diameter", diameter)? / 2.0)
        }
        PlanLength::TwoPoint { first, second } => {
            let (x0, y0) = require_plan_point(kind, "first tube point", first)?;
            let (x1, y1) = require_plan_point(kind, "second tube point", second)?;
            let radius = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt();
            require_extent(kind, "tube radius (|second - first| in xy)", radius)
        }
    }
}
/// The stable refusal for a construction the kind does not take.
pub(crate) fn option_not_supported(kind: PrimitiveKind, input: &SolidPrimitiveCommand) -> CadError {
    CadError::InvalidInput(format!(
        "solid.option_not_supported: {} does not take the {} construction",
        kind.as_str().to_ascii_uppercase(),
        option_name(input)
    ))
}
/// The name a refusal uses for one payload variant.
pub(crate) fn option_name(input: &SolidPrimitiveCommand) -> &'static str {
    match input {
        SolidPrimitiveCommand::Points(_) => "explicit points",
        SolidPrimitiveCommand::Cube { .. } => "Cube",
        SolidPrimitiveCommand::CenterPoints { .. } => "Center (corner)",
        SolidPrimitiveCommand::CenterCube { .. } => "Center (Cube)",
        SolidPrimitiveCommand::CenterLengths { .. } => "Center (Length)",
        SolidPrimitiveCommand::Length { .. } => "Length",
        SolidPrimitiveCommand::CylinderPlan { .. } => "plan base circle",
        SolidPrimitiveCommand::ConePlan { .. } => "plan base circle with Top radius",
        SolidPrimitiveCommand::SphereDiameter { .. } => "Diameter",
        SolidPrimitiveCommand::SphereTwoPoint { .. } => "2P",
        SolidPrimitiveCommand::TorusPlan { .. } => "plan ring and tube",
        SolidPrimitiveCommand::PyramidPolygon { .. } => "regular n-gon base",
    }
}
/// The session `ELEV` token as a base-plane z.
///
/// The session setter already refuses a non-finite token; a caller that wrote
/// the field directly still gets a named refusal instead of a non-finite origin.
pub(crate) fn plan_z(elevation: f64) -> CadResult<f64> {
    if elevation.is_finite() {
        return Ok(elevation);
    }
    Err(CadError::InvalidInput(format!(
        "elev.invalid_value: the session ELEV token {elevation} is not finite, so no solid can be \
         created at that elevation"
    )))
}
/// A cone whose top radius equals its base radius is a cylinder.
pub(crate) fn require_distinct_radii(radius_bottom: f64, radius_top: f64) -> CadResult<()> {
    if (radius_top - radius_bottom).abs() > 1e-12 * radius_bottom.max(1.0) {
        return Ok(());
    }
    Err(CadError::InvalidInput(format!(
        "cone.equal_radii: radius_top {radius_top} equals radius_bottom {radius_bottom}; use \
         CYLINDER for a straight tube"
    )))
}
/// A torus tube must be thinner than the ring.
pub(crate) fn require_tube_fits(major: f64, minor: f64) -> CadResult<()> {
    if minor < major {
        return Ok(());
    }
    Err(CadError::InvalidInput(format!(
        "torus.degenerate_extent: the minor radius {minor} must be smaller than the major radius \
         {major}"
    )))
}
/// Enforce the explicit point count of one primitive family.
pub(crate) fn require_arity(
    kind: PrimitiveKind,
    points: &[Point3],
    expected: usize,
) -> CadResult<()> {
    if points.len() == expected {
        return Ok(());
    }
    let word = if expected == 2 { "two" } else { "three" };
    Err(CadError::InvalidInput(format!(
        "{}.requires_{word}_points: {} takes exactly {expected} point(s), got {}",
        kind.as_str(),
        kind.as_str().to_ascii_uppercase(),
        points.len()
    )))
}
pub(crate) fn require_finite(kind: PrimitiveKind, points: &[Point3]) -> CadResult<()> {
    if points.iter().all(|point| is_finite_point(*point)) {
        return Ok(());
    }
    Err(CadError::InvalidInput(format!(
        "{}.non_finite_point: every point must have finite x, y and z",
        kind.as_str()
    )))
}
/// Validate one plan point and return its `(x, y)`.
pub(crate) fn require_plan_point(
    kind: PrimitiveKind,
    name: &str,
    [x, y]: [f64; 2],
) -> CadResult<(f64, f64)> {
    if x.is_finite() && y.is_finite() {
        return Ok((x, y));
    }
    Err(CadError::InvalidInput(format!(
        "{}.non_finite_point: {name} must have finite x and y, got ({x}, {y})",
        kind.as_str()
    )))
}
pub(crate) fn require_extent(kind: PrimitiveKind, name: &str, value: f64) -> CadResult<f64> {
    if value.is_finite() && value > 0.0 {
        return Ok(value);
    }
    Err(CadError::InvalidInput(format!(
        "{}.degenerate_extent: {name} must be finite and positive, got {value}",
        kind.as_str()
    )))
}
/// Validate several named extents, reporting the first offender by name.
pub(crate) fn require_extents<const N: usize>(
    kind: PrimitiveKind,
    values: [(&str, f64); N],
) -> CadResult<[f64; N]> {
    let mut out = [0.0; N];
    for (slot, (name, value)) in out.iter_mut().zip(values) {
        *slot = require_extent(kind, name, value)?;
    }
    Ok(out)
}
/// A cone's top radius may be zero (a pointed cone) but never negative.
pub(crate) fn require_non_negative(kind: PrimitiveKind, name: &str, value: f64) -> CadResult<f64> {
    if value.is_finite() && value >= 0.0 {
        return Ok(value);
    }
    Err(CadError::InvalidInput(format!(
        "{}.degenerate_extent: {name} must be finite and non-negative, got {value}",
        kind.as_str()
    )))
}
pub(crate) fn point3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn planar_distance(a: Point3, b: Point3) -> f64 {
    ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt()
}
pub(crate) fn min_point(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x.min(b.x),
        y: a.y.min(b.y),
        z: a.z.min(b.z),
    }
}
pub(crate) fn max_point(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x.max(b.x),
        y: a.y.max(b.y),
        z: a.z.max(b.z),
    }
}
