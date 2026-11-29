#![allow(unused_imports, unused_macros)]
use super::*;

/// The documented exact midpoint of two stored points (`(start + end) * 0.5`),
/// recomputed here independently of the model.
pub(crate) fn midpoint_of(start: Point3, end: Point3) -> Point3 {
    Point3 {
        x: (start.x + end.x) * 0.5,
        y: (start.y + end.y) * 0.5,
        z: (start.z + end.z) * 0.5,
    }
}
pub(crate) fn position_of(app: &Application, entity: u128) -> Point3 {
    match geometry_of(app, entity) {
        SemanticGeometry::Point(position) => position,
        other => panic!("entity {entity} is not a POINT: {other:?}"),
    }
}
/// The stored `ARC` fields of `entity` (`center, normal, radius, start, sweep`).
pub(crate) fn arc_parts(app: &Application, entity: u128) -> (Point3, Point3, f64, f64, f64) {
    match geometry_of(app, entity) {
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => (center, normal, radius, start, sweep),
        other => panic!("entity {entity} is not an ARC: {other:?}"),
    }
}
/// The stored `POLYLINE` fields of `entity` (`points, bulges, closed`).
pub(crate) fn polyline_parts(app: &Application, entity: u128) -> (Vec<Point3>, Vec<f64>, bool) {
    match geometry_of(app, entity) {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => (points, bulges, closed),
        other => panic!("entity {entity} is not a POLYLINE: {other:?}"),
    }
}
/// The Euclidean length of a vector (used to read a stored semi-axis).
pub(crate) fn length_of(v: Point3) -> f64 {
    (v.x * v.x + v.y * v.y + v.z * v.z).sqrt()
}
/// The stored `ELLIPSE` fields of `entity`
/// (`center, normal, major_axis, ratio, start, sweep`).
pub(crate) fn ellipse_parts(
    app: &Application,
    entity: u128,
) -> (Point3, Point3, Point3, f64, f64, f64) {
    match geometry_of(app, entity) {
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => (center, normal, major_axis, ratio, start, sweep),
        other => panic!("entity {entity} is not an ELLIPSE: {other:?}"),
    }
}
/// The stored `TEXT` fields of `entity` that a drag must leave alone
/// (`text, style, height, rotation, font, h_align, v_align, wrap_width`), plus the
/// insertion point — so a caller can assert the position and compare the rest.
#[allow(clippy::type_complexity)]
pub(crate) fn text_parts(
    app: &Application,
    entity: u128,
) -> (
    String,
    Point3,
    StyleId,
    f64,
    f64,
    Option<String>,
    TextAlignH,
    TextAlignV,
    Option<f64>,
    f64,
) {
    match geometry_of(app, entity) {
        SemanticGeometry::Text {
            text,
            position,
            style,
            height,
            rotation,
            font,
            h_align,
            v_align,
            wrap_width,
            width_factor,
            // The insertion-grip rule copies the spacing through; this helper
            // only compares the placement fields.
            line_spacing: _,
            mirrored: _,
        } => (
            text,
            position,
            style,
            height,
            rotation,
            font,
            h_align,
            v_align,
            wrap_width,
            width_factor,
        ),
        other => panic!("entity {entity} is not a TEXT: {other:?}"),
    }
}
/// The stored `INSERT` fields of `entity` (`block, transform`).
pub(crate) fn insert_parts(app: &Application, entity: u128) -> (BlockId, Transform3) {
    match geometry_of(app, entity) {
        SemanticGeometry::Insert {
            block, transform, ..
        } => (block, transform),
        other => panic!("entity {entity} is not an INSERT: {other:?}"),
    }
}
/// The 3x3 linear part of a placement, as raw bits, so "the linear part is
/// bit-identical" is a real comparison.
pub(crate) fn linear_bits(transform: &Transform3) -> [[u64; 3]; 3] {
    let m = transform.matrix;
    [
        [m[0][0].to_bits(), m[0][1].to_bits(), m[0][2].to_bits()],
        [m[1][0].to_bits(), m[1][1].to_bits(), m[1][2].to_bits()],
        [m[2][0].to_bits(), m[2][1].to_bits(), m[2][2].to_bits()],
    ]
}
/// Assert a refusal with the exact stable reason code, and that the refusal
/// variant is the documented one (`InvalidInput` for its family,
/// `Unsupported` for the kind/addressability refusals).
pub(crate) fn refused(error: CadError, code: &str, unsupported: bool) -> String {
    let message = match (error, unsupported) {
        (CadError::Unsupported(message), true) | (CadError::InvalidInput(message), false) => {
            message
        }
        (other, _) => panic!("unexpected refusal variant for {code}: {other:?}"),
    };
    assert!(
        message.starts_with(code),
        "reason must start with {code}, got {message}"
    );
    message
}
/// Every refusal must leave the drawing and the undo stack exactly as they were.
pub(crate) fn assert_untouched(app: &Application, revision: Revision, undo: usize) {
    assert_eq!(
        revision_of(app),
        revision,
        "a refusal must not bump revision"
    );
    assert_eq!(undo_depth(app), undo, "a refusal must not record history");
}
pub(crate) fn revision_of(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}
/// The stored `DimensionGeometry` of `entity`.
pub(crate) fn dimension_geometry_of(app: &Application, entity: u128) -> DimensionGeometry {
    match geometry_of(app, entity) {
        SemanticGeometry::Dimension(dimension) => *dimension,
        other => panic!("entity {entity} is not a DIMENSION: {other:?}"),
    }
}
/// The stored `DimensionDefinition` of `entity`.
pub(crate) fn dimension_definition_of(app: &Application, entity: u128) -> DimensionDefinition {
    dimension_geometry_of(app, entity).definition().clone()
}
/// The stored raw measurement (DXF group 42) of `entity`.
pub(crate) fn dimension_measurement_of(app: &Application, entity: u128) -> f64 {
    dimension_geometry_of(app, entity).measurement()
}
/// The stored derived display of `entity` (our synthesis, never a picture here).
pub(crate) fn dimension_display_of(app: &Application, entity: u128) -> Vec<SemanticGeometry> {
    dimension_geometry_of(app, entity).display().to_vec()
}
