#![allow(unused_imports, unused_macros)]
use super::*;

/// The `INSERT` (block reference) drag rule: the instance moves **rigidly**.
///
/// The handle is the placement's **insertion point**, i.e. the image of the
/// block-space origin under the stored transform ([`insert_origin`]: the
/// translation column). A placement maps the origin to that column, so making the
/// handle land on `to` means writing `to` into the column and nothing else:
///
/// ```text
///   m[0][3] = to.x      m[1][3] = to.y      m[2][3] = to.z
/// ```
///
/// Every other coefficient keeps its exact `f64` bits — the whole 3x3 linear part
/// (rotation, non-uniform scale, mirror, shear) and row 3 — and `block` is copied
/// verbatim. The rule therefore needs **no matrix inverse and no decomposition**,
/// which is exactly why it cannot approximate: the insertion point of the result
/// is `to` bit for bit, and a drag never rotates, scales, mirrors or shears a
/// block reference.
///
/// A **singular** (but finite) linear part is not an error here: translating a
/// flattened instance is still exact, and `cad-db`'s validator is the authority on
/// what may be stored. A stored transform with a **non-finite** coefficient *is*
/// refused ([`REASON_DEGENERATE_TRANSFORM`]), because the rule keeps that
/// coefficient and writing it back would stage an entity the database refuses.
///
/// Block *members*, block *attributes* and points inside a block are not
/// reachable from a [`GripId`] at all (a block member needs an instance path), so
/// this rule never has to model them.
pub(crate) fn apply_insert(
    block: BlockId,
    transform: &Transform3,
    id: &GripId,
    to: Point3,
) -> CadResult<SemanticGeometry> {
    match (id.kind, id.index) {
        (GripKind::Insertion, 0) => {
            // Stored-geometry sanity first: the rule keeps the linear part
            // verbatim, so a corrupt coefficient would be written straight back.
            if !transform_is_finite(transform) {
                return Err(degenerate_transform(
                    "the stored placement has a non-finite coefficient",
                ));
            }
            finite_target(to)?;
            if to == insert_origin(transform) {
                return Err(zero_displacement("AcDbBlockReference insertion point"));
            }
            let mut matrix = transform.matrix;
            // The origin's image *is* the translation column, so assigning the
            // target there is the whole rule: no solve, no residual.
            matrix[0][3] = to.x;
            matrix[1][3] = to.y;
            matrix[2][3] = to.z;
            Ok(SemanticGeometry::Insert {
                block,
                transform: Transform3 { matrix },
                attributes: Vec::new(),
            })
        }
        (GripKind::Insertion, index) => Err(stale_handle(format!(
            "AcDbBlockReference has no Insertion grip at index {index} (only 0)"
        ))),
        (
            GripKind::Endpoint
            | GripKind::Midpoint
            | GripKind::Center
            | GripKind::Quadrant
            | GripKind::Vertex
            | GripKind::ControlPoint
            | GripKind::Point
            | GripKind::DefinitionPoint,
            _,
        ) => Err(stale_handle(
            "AcDbBlockReference exposes a single Insertion grip (0) at its insertion point only"
                .to_string(),
        )),
    }
}
/// Apply a single-handle drag to `geometry`, returning the geometry the entity
/// must be updated to.
///
/// * `LINE` endpoint: the dragged endpoint takes `to`, the other endpoint is
///   returned **bit-identically** (the very same `f64` values);
/// * `LINE` midpoint: both endpoints move by `to - midpoint`, so the line
///   translates rigidly (same direction, same length);
/// * `CIRCLE` centre: the centre takes `to`; `radius`/`normal` are bit-identical;
/// * `CIRCLE` quadrant: `radius` becomes the in-plane distance from the centre to
///   `to`; `center`/`normal` are bit-identical;
/// * `ARC` centre: the arc translates rigidly; `radius`/`normal`/`start`/`sweep`
///   are bit-identical;
/// * `ARC` endpoint: the dragged endpoint's angle becomes the in-plane direction
///   of `to` from the centre; `center`/`radius`/`normal` are bit-identical, the
///   opposite endpoint keeps its angle and the sweep is recomputed in the stored
///   direction (an arc that would collapse is refused, never clamped);
/// * `ELLIPSE` centre: the ellipse translates rigidly; `normal`/`major_axis`/
///   `ratio`/`start`/`sweep` are bit-identical;
/// * `ELLIPSE` quadrant (a full ellipse only): the corresponding radius becomes
///   the in-plane distance from the centre to `to`. A major handle sets
///   `|major_axis|` and keeps the stored minor radius (recomputing `ratio`); a
///   minor handle sets `ratio = distance / |major_axis|` and keeps `major_axis`
///   bit-identical. The axis direction never rotates and a partial ellipse refuses
///   the handle by name;
/// * `POLYLINE` vertex: that one vertex takes `x`/`y` from `to` and keeps its own
///   `z`; every other vertex and every bulge are bit-identical;
/// * `SPLINE` control point: that one **definition** point takes `to` verbatim and
///   `degree`/`knots`/`weights` plus every other control point are bit-identical.
///   No knot/weight is recomputed, so the curve is reshaped as a different NURBS
///   (a control point is not on the curve — see the module doc) and an internally
///   inconsistent definition refuses every control-point id as stale;
/// * `POINT`: the position becomes `to`;
/// * `TEXT`/`MTEXT` insertion point: the stored `position` becomes `to` and
///   `text`/`style`/`height`/`rotation`/`font`/`h_align`/`v_align`/`wrap_width`
///   are bit-identical (the handle is the stored insertion point, so alignment
///   and rotation neither move it nor are moved by it);
/// * `INSERT` (block reference) insertion point: only the placement's translation
///   column becomes `to`, so the insertion point lands on `to` bit for bit while
///   the whole 3x3 linear part (rotation, non-uniform scale, mirror) and `block`
///   stay bit-identical — a drag moves the reference rigidly and never rotates or
///   scales it. A non-finite stored placement is refused
///   ([`REASON_DEGENERATE_TRANSFORM`]); a singular but finite one is not, because
///   the rule needs no matrix inverse;
/// * `DIMENSION` definition point / text middle point: that one stored DXF point
///   becomes `to` and the entity is **re-synthesized** with the same `style`/
///   `style_name`/`text_override`, so `kind`, `text_rotation`, `normal`, the style
///   and every other point stay bit-identical and the measurement plus the whole
///   display are recomputed from the mutated definition (see
///   `grips/dimension.rs`). A mutation the synthesis cannot express — a `Radial`
///   `point_on_arc` on its centre, lines driven parallel, … — is refused with
///   [`REASON_DIMENSION_DEGENERATE`], never clamped;
/// * everything else, a [`GripId`] that does not name a handle of this geometry,
///   a non-finite target and a drag with no geometric effect are refused with the
///   stable reason codes documented in the module doc.
///
/// The function is pure: it writes nothing, opens no transaction and records no
/// history. The `GRIPSTRETCH` command calls it, and on `Err` skips the
/// transaction entirely — that is exactly why a zero displacement is an error
/// instead of an `Ok` with unchanged geometry (no empty undo entry).
pub fn apply_grip(
    geometry: &SemanticGeometry,
    id: &GripId,
    to: Point3,
) -> CadResult<SemanticGeometry> {
    match geometry {
        SemanticGeometry::Line { start, end } => apply_line(*start, *end, id, to),
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => apply_circle(*center, *normal, *radius, id, to),
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => apply_arc(*center, *normal, *radius, *start, *sweep, id, to),
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => apply_ellipse(
            (*center, *normal, *major_axis, *ratio, *start, *sweep),
            id,
            to,
        ),
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => apply_polyline(points, bulges, *closed, id, to),
        SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            closed,
        } => apply_spline(*degree, knots, control_points, weights, *closed, id, to),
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
            line_spacing,
            mirrored,
        } => apply_text(
            (
                text.as_str(),
                *position,
                *style,
                *height,
                *rotation,
                font.as_deref(),
                *h_align,
                *v_align,
                *wrap_width,
                *width_factor,
                *line_spacing,
                *mirrored,
            ),
            id,
            to,
        ),
        SemanticGeometry::Point(position) => {
            match (id.kind, id.index) {
                (GripKind::Point, 0) => {}
                (GripKind::Point, index) => {
                    return Err(stale_handle(format!(
                        "AcDbPoint has no Point grip at index {index} (only 0)"
                    )));
                }
                (
                    GripKind::Endpoint
                    | GripKind::Midpoint
                    | GripKind::Center
                    | GripKind::Quadrant
                    | GripKind::Vertex
                    | GripKind::ControlPoint
                    | GripKind::Insertion
                    | GripKind::DefinitionPoint,
                    _,
                ) => {
                    return Err(stale_handle(
                        "AcDbPoint exposes a Point grip (0) only".to_string(),
                    ));
                }
            }
            finite_target(to)?;
            if to == *position {
                return Err(zero_displacement("AcDbPoint position"));
            }
            Ok(SemanticGeometry::Point(to))
        }
        SemanticGeometry::Insert {
            block, transform, ..
        } => apply_insert(*block, transform, id, to),
        SemanticGeometry::Dimension(dimension) => {
            super::super::dimension::apply_dimension(dimension, id, to)
        }
        // A TABLE has no grip model in this build (no column/row/edge handles
        // are exposed), so a drag is refused by name rather than treated as an
        // unknown kind.
        SemanticGeometry::Table(_) => Err(CadError::Unsupported(
            "grip.unsupported_table: an AcDbTable has no grippable handle model in this build"
                .into(),
        )),
        other => Err(unsupported_kind(crate::app_drawing::class_name(other))),
    }
}
