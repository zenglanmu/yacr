//! The per-variant geometry checks behind [`super::validate_geometry`].
//!
//! Split out of `validate.rs` for the code-size gate. Every helper is the exact
//! body of the original match arm, in the original order; the orchestrator in
//! the parent module only dispatches, so a refusal's order and text are
//! unchanged.

use cad_domain::*;

use crate::math::{cross, length, normalize, scale, transform_is_finite};

use super::{
    degenerate, degenerate_reason, validate_attribute_text, MIN_GEOMETRY_EXTENT,
    REASON_POINTCLOUD_BOUNDS, REASON_POINTCLOUD_POINT_COUNT, REASON_POINTCLOUD_RESOURCE,
    REASON_POINTCLOUD_TRANSFORM, REASON_POLYLINE_WIDTH, REASON_SPLINE_KNOT_COUNT,
    REASON_SPLINE_KNOT_ORDER, REASON_SPLINE_WEIGHT_COUNT, REASON_TEXT_LINE_SPACING,
    REASON_TEXT_WIDTH_FACTOR,
};

mod complex;
pub(super) use complex::*;

fn finite(p: Point3) -> bool {
    p.x.is_finite() && p.y.is_finite() && p.z.is_finite()
}

pub(super) fn validate_line(start: &Point3, end: &Point3) -> CadResult<()> {
    if !finite(*start) || !finite(*end) {
        return Err(degenerate("line has a non-finite endpoint"));
    }
    if length(Point3 {
        x: end.x - start.x,
        y: end.y - start.y,
        z: end.z - start.z,
    }) < MIN_GEOMETRY_EXTENT
    {
        return Err(degenerate("line is zero length"));
    }
    Ok(())
}

pub(super) fn validate_polyline(points: &[Point3], bulges: &[f64], width: f64) -> CadResult<()> {
    if points.len() < 2 {
        return Err(degenerate("polyline has fewer than two points"));
    }
    if !points.iter().all(|p| finite(*p)) {
        return Err(degenerate("polyline has a non-finite point"));
    }
    if !bulges.iter().all(|b| b.is_finite()) {
        return Err(degenerate("polyline has a non-finite bulge"));
    }
    // The width is a physical distance centred on the vertices: it must
    // be finite and non-negative (`0.0` is the hairline default). This
    // is a range existence check, so the refusal names the stable code
    // and the offending value rather than clamping it.
    if !width.is_finite() || width < 0.0 {
        return Err(degenerate_reason(
            REASON_POLYLINE_WIDTH,
            &format!("polyline width must be finite and >= 0, got {width}"),
        ));
    }
    Ok(())
}

pub(super) fn validate_circle(center: &Point3, normal: &Point3, radius: f64) -> CadResult<()> {
    if !finite(*center) || !finite(*normal) {
        return Err(degenerate("circle has a non-finite centre or normal"));
    }
    if length(*normal) < MIN_GEOMETRY_EXTENT {
        return Err(degenerate("circle has a zero-length normal"));
    }
    if !radius.is_finite() || radius <= 0.0 {
        return Err(degenerate("circle radius must be positive and finite"));
    }
    Ok(())
}

pub(super) fn validate_arc(
    center: &Point3,
    normal: &Point3,
    radius: f64,
    start: f64,
    sweep: f64,
) -> CadResult<()> {
    if !finite(*center) || !finite(*normal) {
        return Err(degenerate("arc has a non-finite centre or normal"));
    }
    if length(*normal) < MIN_GEOMETRY_EXTENT {
        return Err(degenerate("arc has a zero-length normal"));
    }
    if !radius.is_finite() || radius <= 0.0 {
        return Err(degenerate("arc radius must be positive and finite"));
    }
    if !start.is_finite() || !sweep.is_finite() {
        return Err(degenerate("arc has a non-finite start or sweep"));
    }
    if sweep.abs() < MIN_GEOMETRY_EXTENT {
        return Err(degenerate("arc has a zero sweep"));
    }
    Ok(())
}

pub(super) fn validate_ellipse(
    center: &Point3,
    normal: &Point3,
    major_axis: &Point3,
    ratio: f64,
    start: f64,
    sweep: f64,
) -> CadResult<()> {
    if !finite(*center) || !finite(*normal) || !finite(*major_axis) {
        return Err(degenerate("ellipse has a non-finite frame"));
    }
    if length(*normal) < MIN_GEOMETRY_EXTENT {
        return Err(degenerate("ellipse has a zero-length normal"));
    }
    if length(*major_axis) < MIN_GEOMETRY_EXTENT {
        return Err(degenerate("ellipse has a collapsed major axis"));
    }
    if !ratio.is_finite() || ratio <= 0.0 {
        return Err(degenerate("ellipse ratio must be positive and finite"));
    }
    if !start.is_finite() || !sweep.is_finite() {
        return Err(degenerate("ellipse has a non-finite start or sweep"));
    }
    // The normal must not be parallel to the major axis, or the plane is
    // undefined. `ellipse_minor_dir` has a fallback, but storing such an
    // ellipse would be silently ambiguous.
    let unit_major = scale(*major_axis, 1.0 / length(*major_axis));
    if length(cross(normalize(*normal), unit_major)) < MIN_GEOMETRY_EXTENT {
        return Err(degenerate("ellipse normal is parallel to its major axis"));
    }
    Ok(())
}

pub(super) fn validate_spline(
    degree: u32,
    knots: &[f64],
    control_points: &[Point3],
    weights: &[f64],
) -> CadResult<()> {
    if degree < 1 {
        return Err(degenerate("spline degree must be at least 1"));
    }
    if control_points.len() < (degree as usize + 1) {
        return Err(degenerate(
            "spline has fewer control points than its degree requires",
        ));
    }
    if !control_points.iter().all(|p| finite(*p)) {
        return Err(degenerate("spline has a non-finite control point"));
    }
    if !knots.iter().all(|k| k.is_finite()) {
        return Err(degenerate("spline has a non-finite knot"));
    }
    if !weights.iter().all(|w| w.is_finite() && *w > 0.0) {
        return Err(degenerate("spline has a non-positive or non-finite weight"));
    }
    // Structural NURBS relations. Both are pure length arithmetic on the
    // stored vectors, and both are required by every consumer that
    // indexes a control point together with its knot span and weight
    // (`cad-geometry::NurbsCurve`, `cad-app`'s control-point grips). A
    // definition that violates either cannot be evaluated or edited
    // faithfully, so it is refused here instead of being padded,
    // uniformised or otherwise repaired.
    //
    // Two **empty** vectors are sanctioned shorthand rather than malformed
    // data, and each is exempted only in its own respect:
    //
    // * `knots: []` means "clamped uniform". Two shipped constructors
    //   produce it deliberately — `cad-domain/src/multileader.rs`
    //   (`path_geometry`) and `cad-connector-acadrust/src/dimension/
    //   multileader.rs` (`multileader_path`) — for a MULTILEADER leader
    //   path of type Spline. `cad-geometry`'s `tessellate_spline` expands
    //   it: `NurbsCurve::new` rejects the wrong-length vector, and the
    //   documented fallback then supplies
    //   `clamped_uniform_knots(n, degree.min(n - 1))` (the behaviour its own
    //   doc comment calls the "clamped-uniform convention"; for every
    //   producer here `degree <= n - 1`, so the degree is preserved).
    //   Refusing the empty vector would make an *imported* MULTILEADER
    //   unwritable, since this validator recurses into
    //   `MultiLeader::display()`.
    // * `weights: []` means "all ones": `NurbsCurve::new` expands it to
    //   `1.0` per control point, and the same constructors store it.
    //
    // So the length relations apply to the **non-empty** vector only; the
    // empty form inherits exactly the semantics the consumer already
    // implements (clamped uniform knots, unit weights) and nothing is
    // invented or filled in here. A *non-empty* vector of the wrong length
    // is still refused, and the two exemptions never cover for each other:
    // each vector is judged on its own.
    let n = control_points.len();
    let expected_knots = n + degree as usize + 1;
    if !knots.is_empty() && knots.len() != expected_knots {
        return Err(degenerate_reason(
            REASON_SPLINE_KNOT_COUNT,
            &format!(
                "a degree {degree} spline with {n} control points needs \
                 {expected_knots} knots (control points + degree + 1), but stores {}",
                knots.len()
            ),
        ));
    }
    if !weights.is_empty() && weights.len() != n {
        return Err(degenerate_reason(
            REASON_SPLINE_WEIGHT_COUNT,
            &format!(
                "a spline with {n} control points needs {n} weights (one per control \
                 point), but stores {}",
                weights.len()
            ),
        ));
    }
    // The existing arm already reasons about knots (they must be finite),
    // so the order relation belongs here too: `NurbsCurve::new` refuses a
    // decreasing vector, and a decreasing vector would make the
    // parameter domain meaningless rather than merely unusual. An empty
    // vector has no window to compare and is trivially ordered, so the
    // clamped-uniform shorthand passes; the `position` and indexing below
    // only ever run on a non-empty vector.
    if let Some(index) = knots.windows(2).position(|w| w[1] < w[0]) {
        return Err(degenerate_reason(
            REASON_SPLINE_KNOT_ORDER,
            &format!(
                "spline knots must be non-decreasing, but knot {index} ({}) is followed \
                 by knot {} ({})",
                knots[index],
                index + 1,
                knots[index + 1]
            ),
        ));
    }
    Ok(())
}

pub(super) fn validate_point(p: &Point3) -> CadResult<()> {
    if !finite(*p) {
        return Err(degenerate("point coordinate is non-finite"));
    }
    Ok(())
}

pub(super) fn validate_insert(
    transform: &Transform3,
    attributes: &[AttributeValue],
) -> CadResult<()> {
    if !transform_is_finite(transform) {
        return Err(degenerate("insert transform is non-finite"));
    }
    if transform.determinant().abs() < MIN_GEOMETRY_EXTENT {
        return Err(degenerate("insert transform is singular"));
    }
    // ADR-0055: values are block-local text; each one must be drawable
    // and carry a real tag. Duplicate tags are legal (see
    // [`REASON_ATTRIBUTE_TAG`]).
    for value in attributes {
        validate_attribute_text(&value.text, &value.tag)?;
    }
    Ok(())
}

pub(super) fn validate_text(
    position: &Point3,
    height: f64,
    rotation: f64,
    wrap_width: Option<f64>,
    width_factor: f64,
    line_spacing: &TextLineSpacing,
) -> CadResult<()> {
    if !finite(*position) {
        return Err(degenerate("text position is non-finite"));
    }
    if !height.is_finite() || height <= 0.0 {
        return Err(degenerate("text height must be positive and finite"));
    }
    if !rotation.is_finite() {
        return Err(degenerate("text rotation is non-finite"));
    }
    // The width factor multiplies every glyph advance and glyph x, so a
    // zero/negative/non-finite value is not a representable stretch.
    if !width_factor.is_finite() || width_factor <= 0.0 {
        return Err(degenerate_reason(
            REASON_TEXT_WIDTH_FACTOR,
            &format!("text width factor must be positive and finite, got {width_factor}"),
        ));
    }
    // A stored boundary must be usable: zero/negative/non-finite would
    // silently degrade to "no wrap" at layout, so reject it here instead.
    if let Some(width) = wrap_width {
        if !width.is_finite() || width <= 0.0 {
            return Err(degenerate(
                "text wrap width must be positive and finite when set",
            ));
        }
    }
    // The line-spacing factor multiplies every baseline advance, so it
    // must be usable too. The style needs no check: both variants are
    // representable and the DXF reader normalises every other value.
    if !line_spacing.factor.is_finite() || line_spacing.factor <= 0.0 {
        return Err(degenerate_reason(
            REASON_TEXT_LINE_SPACING,
            &format!(
                "text line-spacing factor must be positive and finite, got {}",
                line_spacing.factor
            ),
        ));
    }
    Ok(())
}

pub(super) fn validate_shape(position: &Point3, size: f64, rotation: f64) -> CadResult<()> {
    if !finite(*position) {
        return Err(degenerate("shape position is non-finite"));
    }
    if !size.is_finite() || size <= 0.0 {
        return Err(degenerate("shape size must be positive and finite"));
    }
    if !rotation.is_finite() {
        return Err(degenerate("shape rotation is non-finite"));
    }
    Ok(())
}

pub(super) fn validate_image(
    origin: &Point3,
    u: &Point3,
    v: &Point3,
    pixels: [f64; 2],
    adjust: &ImageAdjust,
) -> CadResult<()> {
    if !finite(*origin) || !finite(*u) || !finite(*v) {
        return Err(degenerate("image has a non-finite placement"));
    }
    if !pixels[0].is_finite() || !pixels[1].is_finite() || pixels[0] <= 0.0 || pixels[1] <= 0.0 {
        return Err(degenerate(
            "image pixel dimensions must be positive and finite",
        ));
    }
    // `u8` makes a value above 100 representable even though the DXF
    // fields are percentages; reject it instead of clamping so a bad
    // writer/stored row is reported rather than silently altered.
    let ImageAdjust {
        brightness,
        contrast,
        fade,
        ..
    } = adjust;
    if *brightness > 100 || *contrast > 100 || *fade > 100 {
        return Err(degenerate(
            "image brightness/contrast/fade must be within 0..=100",
        ));
    }
    Ok(())
}

pub(super) fn validate_pointcloud(
    resource: &Option<String>,
    transform: &Transform3,
    bounds_min: &Point3,
    bounds_max: &Point3,
    point_count: u64,
) -> CadResult<()> {
    if !transform_is_finite(transform) {
        return Err(CadError::InvalidInput(format!(
            "{}: point-cloud transform contains a non-finite value",
            REASON_POINTCLOUD_TRANSFORM
        )));
    }
    if transform.inverse().is_none() {
        return Err(CadError::InvalidInput(format!(
            "{}: point-cloud transform must be a finite affine invertible matrix",
            REASON_POINTCLOUD_TRANSFORM
        )));
    }
    if !finite(*bounds_min) || !finite(*bounds_max) {
        return Err(CadError::InvalidInput(format!(
            "{}: point-cloud bounds must be finite",
            REASON_POINTCLOUD_BOUNDS
        )));
    }
    for (axis, min, max) in [
        ("x", bounds_min.x, bounds_max.x),
        ("y", bounds_min.y, bounds_max.y),
        ("z", bounds_min.z, bounds_max.z),
    ] {
        if min > max {
            return Err(CadError::InvalidInput(format!(
                "{}: bounds_min ({min}) exceeds bounds_max ({max}) on the {axis} axis",
                REASON_POINTCLOUD_BOUNDS
            )));
        }
    }
    if let Some(key) = resource {
        if !cad_domain::is_valid_bundled_key(cad_domain::BundledKind::PointCloud, key) {
            return Err(CadError::InvalidInput(format!(
                "{}: {key:?} is not a valid pointcloud bundled-resource key",
                REASON_POINTCLOUD_RESOURCE
            )));
        }
    }
    if point_count == 0 {
        return Err(CadError::InvalidInput(format!(
            "{}: point count must be positive",
            REASON_POINTCLOUD_POINT_COUNT
        )));
    }
    Ok(())
}

pub(super) fn validate_mask(boundary: &[Point3]) -> CadResult<()> {
    if boundary.len() < 3 {
        return Err(degenerate("mask boundary has fewer than three points"));
    }
    if !boundary.iter().all(|p| finite(*p)) {
        return Err(degenerate("mask boundary has a non-finite point"));
    }
    Ok(())
}

pub(super) fn validate_compound(children: &[SemanticGeometry]) -> CadResult<()> {
    if children.is_empty() {
        return Err(degenerate("compound geometry has no children"));
    }
    for child in children {
        super::validate_geometry(child)?;
    }
    Ok(())
}
