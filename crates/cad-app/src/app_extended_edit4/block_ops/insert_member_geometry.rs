#![allow(unused_imports, unused_macros)]
use super::*;

/// Copy one INSERT's visible member geometry into model space, baking the
/// placement transform.
pub(crate) fn insert_member_geometry(
    drawing: &DrawingDatabase,
    block: BlockId,
    transform: &Transform3,
    prefix: &str,
) -> CadResult<Vec<(LayerId, SemanticGeometry)>> {
    if !transform.is_uniform_scale(INSERT_SIMILARITY_TOLERANCE) {
        return Err(unsupported(
            prefix,
            "unsupported",
            "a non-uniformly scaled INSERT cannot be copied exactly",
        ));
    }
    let definition = drawing.block(block).ok_or_else(|| {
        unsupported(
            prefix,
            "unsupported",
            format!("block {block:?} is not in the database"),
        )
    })?;
    let members = match drawing.block_visible_entities(block) {
        Some(visible) => visible,
        None => definition.entities.clone(),
    };
    let mut out = Vec::with_capacity(members.len());
    for member in members {
        let child = drawing.entity(member).ok_or_else(|| {
            unsupported(
                prefix,
                "unsupported",
                format!("block member {} is not in the database", member.0),
            )
        })?;
        let geometry = match &child.geometry {
            SemanticGeometry::Insert {
                block: nested,
                transform: nested_transform,
                attributes: nested_attributes,
            } => SemanticGeometry::Insert {
                block: *nested,
                transform: transform.matrix_mul(nested_transform),
                attributes: nested_attributes.clone(),
            },
            other => transform_geometry(other, transform).map_err(|error| {
                unsupported(
                    prefix,
                    "unsupported",
                    format!(
                        "block member {} ({}) cannot be placed: {error}",
                        member.0,
                        class_name(other)
                    ),
                )
            })?,
        };
        out.push((child.layer, geometry));
    }
    Ok(out)
}
/// Rewrite one supported geometry's z coordinate to 0.
///
/// The representable 2D cases are the analytic 2D primitives plus the
/// annotations whose placement is a single world point (`TEXT`, `SHAPE`), the
/// world-space `MASK` polygon, an `IMAGE` already parallel to world XY, a
/// `COMPOUND` whose members all flatten, and an upright `INSERT` whose block
/// members are already flat (only its insertion z and its attribute text z
/// move; the block definition is never edited). Anything whose flat form would
/// need projected/derived geometry (`Dimension`/`Hatch`/`MultiLeader`/`Table`
/// display caches) or that is genuinely 3D (`MESH`, `Body3d`, opaque proxies) is
/// refused **by name** — never faked into a half-flat entity.
pub(crate) fn flatten_geometry(
    drawing: &DrawingDatabase,
    geometry: &SemanticGeometry,
    visiting: &mut Vec<BlockId>,
) -> CadResult<SemanticGeometry> {
    let flat = |point: Point3| Point3 {
        x: point.x,
        y: point.y,
        z: 0.0,
    };
    match geometry {
        SemanticGeometry::Line { start, end } => Ok(SemanticGeometry::Line {
            start: flat(*start),
            end: flat(*end),
        }),
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => Ok(SemanticGeometry::Polyline {
            points: points.iter().map(|point| flat(*point)).collect(),
            bulges: bulges.clone(),
            closed: *closed,
            width: 0.0,
        }),
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            let normal = flatten_normal(normal, "CIRCLE")?;
            Ok(SemanticGeometry::Circle {
                center: flat(*center),
                normal,
                radius: *radius,
            })
        }
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            let normal = flatten_normal(normal, "ARC")?;
            Ok(SemanticGeometry::Arc {
                center: flat(*center),
                normal,
                radius: *radius,
                start: *start,
                sweep: *sweep,
            })
        }
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            let normal = flatten_normal(normal, "ELLIPSE")?;
            let mut major_axis = *major_axis;
            major_axis.z = 0.0;
            Ok(SemanticGeometry::Ellipse {
                center: flat(*center),
                normal,
                major_axis,
                ratio: *ratio,
                start: *start,
                sweep: *sweep,
            })
        }
        SemanticGeometry::Point(point) => Ok(SemanticGeometry::Point(flat(*point))),
        SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            closed,
        } => Ok(SemanticGeometry::Spline {
            degree: *degree,
            knots: knots.clone(),
            control_points: control_points.iter().map(|point| flat(*point)).collect(),
            weights: weights.clone(),
            // Flattening maps the control polygon, so it keeps the closedness.
            closed: *closed,
        }),
        SemanticGeometry::Text { .. } => {
            let mut out = geometry.clone();
            if let SemanticGeometry::Text { position, .. } = &mut out {
                *position = flat(*position);
            }
            Ok(out)
        }
        SemanticGeometry::Shape { .. } => {
            let mut out = geometry.clone();
            if let SemanticGeometry::Shape { position, .. } = &mut out {
                *position = flat(*position);
            }
            Ok(out)
        }
        SemanticGeometry::Mask { .. } => {
            let mut out = geometry.clone();
            if let SemanticGeometry::Mask { boundary, .. } = &mut out {
                for point in boundary.iter_mut() {
                    *point = flat(*point);
                }
            }
            Ok(out)
        }
        SemanticGeometry::Image { u, v, .. } => {
            // Only an image already parallel to world XY has a z-only flat form;
            // tilting `u`/`v` would be a projection, which this command does not
            // invent.
            if u.z.abs() > FLAT_TOLERANCE || v.z.abs() > FLAT_TOLERANCE {
                return Err(unsupported(
                    "flatten",
                    "unsupported",
                    "the IMAGE plane is not parallel to world XY; flattening it would need a                      projection, which is not implemented",
                ));
            }
            let mut out = geometry.clone();
            if let SemanticGeometry::Image { origin, u, v, .. } = &mut out {
                *origin = flat(*origin);
                u.z = 0.0;
                v.z = 0.0;
            }
            Ok(out)
        }
        SemanticGeometry::Compound(members) => {
            let flattened = members
                .iter()
                .map(|member| flatten_geometry(drawing, member, visiting))
                .collect::<CadResult<Vec<_>>>()?;
            Ok(SemanticGeometry::Compound(flattened))
        }
        SemanticGeometry::Insert {
            block,
            transform,
            attributes,
        } => flatten_insert(drawing, *block, transform, attributes, visiting),
        SemanticGeometry::Mesh(_) => Err(unsupported(
            "flatten",
            "unsupported",
            "MESH geometry is 3D and cannot be flattened to z = 0",
        )),
        SemanticGeometry::Body3d(_) => Err(unsupported(
            "flatten",
            "unsupported",
            "3D body geometry is not a 2D case; FLATTEN does not project B-rep solids",
        )),
        SemanticGeometry::Dimension(_) => Err(unsupported(
            "flatten",
            "unsupported",
            "AcDbDimension's display cache is derived; this build has no dimension rebuild that would keep the annotation correct after a z rewrite",
        )),
        SemanticGeometry::Hatch(_) => Err(unsupported(
            "flatten",
            "unsupported",
            "AcDbHatch's fill/pattern display is derived in the hatch plane; this build has no hatch rebuild after a z rewrite",
        )),
        SemanticGeometry::MultiLeader(_) => Err(unsupported(
            "flatten",
            "unsupported",
            "MULTILEADER's leader/text display is derived from its plane frame; this build has no multileader rebuild after a z rewrite",
        )),
        SemanticGeometry::Table(_) => Err(unsupported(
            "flatten",
            "unsupported",
            "AcDbTable has no z-flatten model in this build",
        )),
        other => Err(unsupported(
            "flatten",
            "unsupported",
            format!("{} is not a flattenable 2D geometry", class_name(other)),
        )),
    }
}
/// Flatten an INSERT reference: zero its insertion z and its attribute text z.
///
/// The block definition's own members are **not** edited (they can be shared by
/// every reference). The reference is therefore only flattenable when its
/// placement keeps the block's XY plane parallel to world XY and every visible
/// member is already flat; otherwise the command refuses by name instead of
/// leaving a half-flat reference behind.
pub(crate) fn flatten_insert(
    drawing: &DrawingDatabase,
    block: BlockId,
    transform: &Transform3,
    attributes: &[cad_domain::AttributeValue],
    visiting: &mut Vec<BlockId>,
) -> CadResult<SemanticGeometry> {
    let m = &transform.matrix;
    let near_zero = |value: f64| value.abs() <= FLAT_TOLERANCE;
    if !near_zero(m[2][0]) || !near_zero(m[2][1]) || !near_zero(m[0][2]) || !near_zero(m[1][2]) {
        return Err(unsupported(
            "flatten",
            "unsupported",
            "the INSERT is rotated out of the world XY plane; only an upright placement has a z-only flat form",
        ));
    }
    if !m[2][2].is_finite() || near_zero(m[2][2]) {
        return Err(unsupported(
            "flatten",
            "unsupported",
            "the INSERT's z scale is zero or non-finite; its placement cannot be flattened",
        ));
    }
    if !insert_members_flat(drawing, block, visiting)? {
        return Err(unsupported(
            "flatten",
            "unsupported",
            format!(
                "block {block:?} has visible member geometry away from z = 0; the block \
                 definition is never edited, so the reference would stay non-flat"
            ),
        ));
    }
    let mut transform = *transform;
    transform.matrix[2][3] = 0.0;
    let mut flattened_attributes = Vec::with_capacity(attributes.len());
    for value in attributes {
        let mut value = value.clone();
        value.text.position.z = 0.0;
        flattened_attributes.push(value);
    }
    Ok(SemanticGeometry::Insert {
        block,
        transform,
        attributes: flattened_attributes,
    })
}
/// Whether every visible member of `block` is already at z = 0 (recursively,
/// with a cycle guard). A member kind FLATTEN cannot express is a named refusal
/// rather than "not flat".
pub(crate) fn insert_members_flat(
    drawing: &DrawingDatabase,
    block: BlockId,
    visiting: &mut Vec<BlockId>,
) -> CadResult<bool> {
    if visiting.contains(&block) {
        return Err(unsupported(
            "flatten",
            "unsupported",
            format!("block {block:?} is recursive; there is no finite flattening"),
        ));
    }
    let definition = drawing.block(block).ok_or_else(|| {
        unsupported(
            "flatten",
            "unsupported",
            format!("block {block:?} is not in the database"),
        )
    })?;
    let members = match drawing.block_visible_entities(block) {
        Some(visible) => visible,
        None => definition.entities.clone(),
    };
    visiting.push(block);
    let result = (|| {
        for member in members {
            let child = drawing.entity(member).ok_or_else(|| {
                unsupported(
                    "flatten",
                    "unsupported",
                    format!("block member {} is not in the database", member.0),
                )
            })?;
            let flattened = flatten_geometry(drawing, &child.geometry, visiting).map_err(
                |error| match error {
                    CadError::Unsupported(message) => unsupported(
                        "flatten",
                        "unsupported",
                        format!(
                            "block member {} ({}) cannot be flattened: {message}",
                            member.0,
                            class_name(&child.geometry)
                        ),
                    ),
                    other => other,
                },
            )?;
            if flattened != child.geometry {
                return Ok(false);
            }
        }
        Ok(true)
    })();
    visiting.pop();
    result
}
pub(crate) fn flatten_normal(normal: &Point3, kind: &str) -> CadResult<Point3> {
    let len = length(*normal);
    if len <= FLAT_TOLERANCE {
        return Err(invalid(
            "flatten",
            "degenerate",
            format!("the {kind} has a zero-length normal"),
        ));
    }
    if normal.x.abs() > FLAT_TOLERANCE || normal.y.abs() > FLAT_TOLERANCE {
        return Err(unsupported(
            "flatten",
            "unsupported",
            format!("the {kind} has a non-Z normal (3D) and cannot be flattened"),
        ));
    }
    let sign = if normal.z < 0.0 { -1.0 } else { 1.0 };
    Ok(Point3 {
        x: 0.0,
        y: 0.0,
        z: sign,
    })
}
