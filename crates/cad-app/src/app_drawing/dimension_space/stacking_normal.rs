#![allow(unused_imports, unused_macros)]
use super::*;

/// The stacking normal for a linear base: `±rot90(rotation)`, signed away from
/// the base's measured geometry. A base line on its measured points leaves the
/// side undecidable — the command never guesses.
pub(crate) fn stacking_normal(
    location: Point3,
    rotation: f64,
    bases: &[(DbEntity, DimensionBase)],
) -> CadResult<Point3> {
    let (first, second) = match &bases[0].1 {
        DimensionBase::Linear { first, second, .. } => (*first, *second),
        DimensionBase::Angular { .. } => {
            return Err(CadError::Invariant(
                "dimspace: a linear base resolved without linear points".into(),
            ))
        }
    };
    let direction = Point3 {
        x: rotation.cos(),
        y: rotation.sin(),
        z: 0.0,
    };
    let normal = Point3 {
        x: -direction.y,
        y: direction.x,
        z: 0.0,
    };
    let measured_mid = Point3 {
        x: (first.x + second.x) * 0.5,
        y: (first.y + second.y) * 0.5,
        z: (first.z + second.z) * 0.5,
    };
    let side = (location.x - measured_mid.x) * normal.x
        + (location.y - measured_mid.y) * normal.y
        + (location.z - measured_mid.z) * normal.z;
    if !side.is_finite() || side.abs() <= MIN_DIMSPACE_EXTENT {
        return Err(invalid(
            "undecidable_normal",
            "the base dimension line lies on its measured geometry, so the stacking side \
             cannot be decided",
        ));
    }
    Ok(if side > 0.0 {
        normal
    } else {
        Point3 {
            x: -normal.x,
            y: -normal.y,
            z: -normal.z,
        }
    })
}
/// Borrow a directly addressable `DIMENSION` payload.
pub(crate) fn expect_dimension(entity: &DbEntity) -> CadResult<&DimensionGeometry> {
    match &entity.geometry {
        SemanticGeometry::Dimension(dimension) => Ok(dimension),
        other => Err(CadError::Invariant(format!(
            "dimspace: the resolved entity became {other:?}"
        ))),
    }
}
/// Resolve one selected ref to a model-space linear/angular `DIMENSION` and its
/// base values, refusing every other shape by name.
pub(crate) fn resolve_dimension(
    drawing: &DrawingDatabase,
    command: &Command,
    reference: &SelectionRef,
) -> CadResult<(DbEntity, DimensionBase)> {
    if reference.document != command.document {
        return Err(invalid(
            "not_addressable",
            format!(
                "the ref for entity {} belongs to another document",
                reference.entity.0
            ),
        ));
    }
    if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
        return Err(unsupported(
            "not_addressable",
            format!(
                "entity {} is referenced through a block instance or a sub-element; pick the \
                 dimension entity itself",
                reference.entity.0
            ),
        ));
    }
    let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
        invalid(
            "target_missing",
            format!(
                "entity {} does not exist in this drawing",
                reference.entity.0
            ),
        )
    })?;
    if entity.space != SpaceId::Model {
        return Err(unsupported(
            "space",
            format!(
                "entity {} is not in model space; paper-space dimension layout is not \
                 addressable by this build, so DIMSPACE is model-space only",
                reference.entity.0
            ),
        ));
    }
    let SemanticGeometry::Dimension(dimension) = &entity.geometry else {
        return Err(unsupported(
            "not_dimension",
            format!(
                "entity {} is a {} entity, not a DIMENSION",
                reference.entity.0,
                class_name(&entity.geometry)
            ),
        ));
    };
    let style_height = dimension.style().text_height;
    let base = match dimension.kind() {
        DimensionKind::Linear { rotation } => {
            let (first, second, location) = linear_points(dimension, reference.entity)?;
            DimensionBase::Linear {
                first,
                second,
                location,
                rotation,
                style_height,
            }
        }
        DimensionKind::Aligned => {
            let (first, second, location) = linear_points(dimension, reference.entity)?;
            // The base direction: an `Aligned` dimension derives it from the
            // measured segment (the same direction the synthesis uses). A
            // degenerate segment has no direction, so `+X` is used.
            let dx = second.x - first.x;
            let dy = second.y - first.y;
            let rotation = if dx.hypot(dy) <= MIN_DIMSPACE_EXTENT {
                0.0
            } else {
                dy.atan2(dx)
            };
            DimensionBase::Linear {
                first,
                second,
                location,
                rotation,
                style_height,
            }
        }
        DimensionKind::Angular2Ln => {
            let DimensionPoints::Angular2Ln {
                line1_start,
                line1_end,
                line2_start,
                line2_end,
                arc_point,
            } = &dimension.definition().points
            else {
                return Err(CadError::Invariant(format!(
                    "dimspace: entity {} is Angular2Ln without two-line points",
                    reference.entity.0
                )));
            };
            let d1 = Point3 {
                x: line1_end.x - line1_start.x,
                y: line1_end.y - line1_start.y,
                z: 0.0,
            };
            let d2 = Point3 {
                x: line2_end.x - line2_start.x,
                y: line2_end.y - line2_start.y,
                z: 0.0,
            };
            if d1.x.hypot(d1.y) <= MIN_DIMSPACE_EXTENT || d2.x.hypot(d2.y) <= MIN_DIMSPACE_EXTENT {
                return Err(unsupported(
                    "kind",
                    format!(
                        "entity {} is an angular dimension with a degenerate line; no vertex",
                        reference.entity.0
                    ),
                ));
            }
            let vertex =
                line_intersection_xy(*line1_start, d1, *line2_start, d2).ok_or_else(|| {
                    unsupported(
                        "kind",
                        format!(
                            "entity {} is an angular dimension between parallel/collinear lines; \
                         no vertex to space around",
                            reference.entity.0
                        ),
                    )
                })?;
            angular_base(vertex, *arc_point, style_height, reference.entity)?
        }
        DimensionKind::Angular3Pt => {
            let DimensionPoints::Angular3Pt {
                vertex, arc_point, ..
            } = &dimension.definition().points
            else {
                return Err(CadError::Invariant(format!(
                    "dimspace: entity {} is Angular3Pt without three-point points",
                    reference.entity.0
                )));
            };
            angular_base(*vertex, *arc_point, style_height, reference.entity)?
        }
        other => {
            return Err(unsupported(
                "kind",
                format!(
                    "entity {} is {}, not a linear/aligned or angular dimension; DIMSPACE \
                     spaces those families only",
                    reference.entity.0,
                    dimension_kind_name(other)
                ),
            ))
        }
    };
    Ok((entity, base))
}
pub(crate) fn linear_points(
    dimension: &DimensionGeometry,
    entity: EntityId,
) -> CadResult<(Point3, Point3, Point3)> {
    let DimensionPoints::Linear {
        first,
        second,
        dimension_line,
    } = &dimension.definition().points
    else {
        return Err(CadError::Invariant(format!(
            "dimspace: entity {} is a linear-family dimension without linear points",
            entity.0
        )));
    };
    Ok((*first, *second, *dimension_line))
}
pub(crate) fn angular_base(
    vertex: Point3,
    arc_point: Point3,
    style_height: f64,
    entity: EntityId,
) -> CadResult<DimensionBase> {
    let dx = arc_point.x - vertex.x;
    let dy = arc_point.y - vertex.y;
    let radius = dx.hypot(dy);
    if !radius.is_finite() || radius <= MIN_DIMSPACE_EXTENT {
        return Err(unsupported(
            "kind",
            format!(
                "entity {} has an angular arc point at its vertex; there is no arc radius to \
                 space",
                entity.0
            ),
        ));
    }
    Ok(DimensionBase::Angular {
        vertex,
        direction: Point3 {
            x: dx / radius,
            y: dy / radius,
            z: 0.0,
        },
        radius,
        arc_point,
        style_height,
    })
}
/// Intersection of two infinite XY lines through `o1`/`o2` with directions
/// `d1`/`d2`; `None` for parallel/collinear directions.
pub(crate) fn line_intersection_xy(
    o1: Point3,
    d1: Point3,
    o2: Point3,
    d2: Point3,
) -> Option<Point3> {
    let cross = d1.x * d2.y - d1.y * d2.x;
    let scale = d1.x.hypot(d1.y) * d2.x.hypot(d2.y);
    if !cross.is_finite() || scale <= MIN_DIMSPACE_EXTENT || cross.abs() <= scale * 1e-12 {
        return None;
    }
    let offset_x = o2.x - o1.x;
    let offset_y = o2.y - o1.y;
    let t = (offset_x * d2.y - offset_y * d2.x) / cross;
    Some(Point3 {
        x: o1.x + d1.x * t,
        y: o1.y + d1.y * t,
        z: o1.z,
    })
}
/// The stable name of a dimension kind for refusal messages.
pub(crate) fn dimension_kind_name(kind: DimensionKind) -> &'static str {
    match kind {
        DimensionKind::Linear { .. } => "a linear dimension",
        DimensionKind::Aligned => "an aligned dimension",
        DimensionKind::Angular2Ln | DimensionKind::Angular3Pt => "an angular dimension",
        DimensionKind::Radius => "a radius dimension",
        DimensionKind::Diameter => "a diameter dimension",
        DimensionKind::Ordinate { .. } => "an ordinate dimension",
        DimensionKind::ArcLength { .. } => "an arc-length dimension",
        DimensionKind::LargeRadial { .. } => "a jogged large-radius dimension",
    }
}
/// Whether two points hold the same value within the command's extent tolerance.
pub(crate) fn points_equal(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() <= MIN_DIMSPACE_EXTENT
        && (a.y - b.y).abs() <= MIN_DIMSPACE_EXTENT
        && (a.z - b.z).abs() <= MIN_DIMSPACE_EXTENT
}
/// Whether two points share the same XY position within the extent tolerance.
pub(crate) fn points_equal_xy(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() <= MIN_DIMSPACE_EXTENT && (a.y - b.y).abs() <= MIN_DIMSPACE_EXTENT
}
