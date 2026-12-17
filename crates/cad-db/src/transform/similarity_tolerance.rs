#![allow(unused_imports, unused_macros)]
use super::*;

/// Similarity judgement tolerance for `Transform3::is_uniform_scale`.
pub(crate) const SIMILARITY_TOLERANCE: f64 = 1e-9;
/// Stable reason stored when a body's exact geometry cannot be carried through
/// a transform: a non-uniform scale or shear has no placement representation.
pub(crate) const NONUNIFORM_BODY_REASON: &str = "body.nonuniform_scale";
/// Apply `transform` to `geometry`, returning the transformed geometry.
///
/// Fails with [`CadError::Unsupported`] when this build cannot represent the
/// exact image of the source kind, and with [`CadError::InvalidInput`] when the
/// transform itself is non-finite/singular or when a finite transform overflows a
/// finite coordinate into a non-finite one (a spline's mapped control points are
/// checked, since the result would be unevaluable).
pub fn transform_geometry(
    geometry: &SemanticGeometry,
    transform: &Transform3,
) -> CadResult<SemanticGeometry> {
    if !transform_is_finite(transform) {
        return Err(CadError::InvalidInput(
            "transform matrix contains a non-finite value".to_string(),
        ));
    }
    if transform.determinant().abs() < 1e-12 {
        return Err(CadError::InvalidInput(
            "transform is singular and cannot be applied".to_string(),
        ));
    }
    let out = match geometry {
        SemanticGeometry::Line { start, end } => SemanticGeometry::Line {
            start: transform.apply_point(*start),
            end: transform.apply_point(*end),
        },
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => {
            if bulges.iter().any(|b| b.abs() > 1e-12) {
                require_similarity(transform, "polyline with bulge segments")?;
                // A mirror reverses arc direction: negate the signed bulges.
                let flip = transform.determinant() < 0.0;
                let bulges = bulges.iter().map(|b| if flip { -*b } else { *b }).collect();
                SemanticGeometry::Polyline {
                    points: points.iter().map(|p| transform.apply_point(*p)).collect(),
                    bulges,
                    closed: *closed,
                    width: 0.0,
                }
            } else {
                SemanticGeometry::Polyline {
                    points: points.iter().map(|p| transform.apply_point(*p)).collect(),
                    bulges: bulges.clone(),
                    closed: *closed,
                    width: 0.0,
                }
            }
        }
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            require_similarity(transform, "circle")?;
            let s = uniform_scale(transform);
            // A mirror flips the normal through the linear part automatically,
            // which is the honest representation of the reflected circle.
            let new_normal = mapped_normal(transform, *normal);
            SemanticGeometry::Circle {
                center: transform.apply_point(*center),
                normal: new_normal,
                radius: radius.abs() * s,
            }
        }
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            require_similarity(transform, "arc")?;
            require_orientation_preserving(transform, "arc")?;
            let s = uniform_scale(transform);
            let new_center = transform.apply_point(*center);
            let new_normal = mapped_normal(transform, *normal);
            let new_radius = radius.abs() * s;
            // Recompute the start parameter from the transformed start point in
            // the new plane frame; the sweep magnitude is preserved (positive
            // determinant only).
            let (u, v, _) = arbitrary_axis(*normal);
            let start_point = arc_point(*center, radius.abs(), *start, u, v);
            let (u2, v2, _) = arbitrary_axis(new_normal);
            let new_start = plane_angle(transform.apply_point(start_point), new_center, u2, v2);
            SemanticGeometry::Arc {
                center: new_center,
                normal: new_normal,
                radius: new_radius,
                start: new_start,
                sweep: *sweep,
            }
        }
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            require_similarity(transform, "ellipse")?;
            require_orientation_preserving(transform, "ellipse")?;
            let was_center = *center;
            let new_center = transform.apply_point(was_center);
            let new_normal = mapped_normal(transform, *normal);
            let new_major = apply_vector(transform, *major_axis);
            let major_len = length(new_major);
            let major_unit = scale(new_major, 1.0 / major_len);
            let minor_unit = ellipse_minor_dir(new_normal, major_unit);
            // The transformed source start point, expressed in the new frame.
            let major_unit_src = scale(*major_axis, 1.0 / length(*major_axis));
            let minor_src = scale(
                ellipse_minor_dir(*normal, major_unit_src),
                length(*major_axis) * ratio.abs(),
            );
            let src_start = add(
                was_center,
                add(
                    scale(*major_axis, start.cos()),
                    scale(minor_src, start.sin()),
                ),
            );
            let new_minor_len = major_len * ratio.abs();
            let d = sub(transform.apply_point(src_start), new_center);
            let new_start =
                (dot(d, minor_unit) / new_minor_len).atan2(dot(d, major_unit) / major_len);
            SemanticGeometry::Ellipse {
                center: new_center,
                normal: new_normal,
                major_axis: new_major,
                ratio: *ratio,
                start: new_start,
                sweep: *sweep,
            }
        }
        SemanticGeometry::Point(p) => SemanticGeometry::Point(transform.apply_point(*p)),
        SemanticGeometry::Mesh(mesh) => SemanticGeometry::Mesh(transform_mesh(mesh, transform)),
        // A body's display cache is mapped exactly like a standalone mesh. The
        // exact B-rep is composed through its placement only under a similarity
        // (translation + rotation/reflection + uniform scale): any other
        // transform would make the exact geometry disagree with the displayed
        // geometry, so the display is kept but the exact claim is downgraded to
        // an explicit `Unavailable` — never silently baked and never left stale.
        SemanticGeometry::Body3d(body) => {
            let mut display = body.display.clone();
            display.mesh = transform_mesh(&body.display.mesh, transform);
            display.edges = body
                .display
                .edges
                .iter()
                .map(|polyline| polyline.iter().map(|p| transform.apply_point(*p)).collect())
                .collect();
            // The stored deflection is the mesh's build tolerance. Under a
            // similarity it scales by that one factor; under a non-uniform
            // transform it becomes direction-dependent, so it is recorded as
            // unknown instead of guessed.
            let similarity = transform.is_uniform_scale(SIMILARITY_TOLERANCE);
            display.tolerance = body
                .display
                .tolerance
                .filter(|_| similarity)
                .map(|tolerance| tolerance * uniform_scale(transform));
            let exact = match &body.exact {
                BodyExact::Exact(brep) if similarity => {
                    BodyExact::Exact(Box::new(transform_brep(brep, transform)))
                }
                BodyExact::Exact(_) => BodyExact::Unavailable {
                    reason: NONUNIFORM_BODY_REASON.to_string(),
                },
                BodyExact::Unavailable { reason } => BodyExact::Unavailable {
                    reason: reason.clone(),
                },
            };
            // A solid's `Solid` claim rests on its exact B-rep; once that is
            // gone the topology class is no longer known.
            let kind = match (&exact, &body.kind) {
                (BodyExact::Unavailable { .. }, BodyKind::Solid) => BodyKind::Unknown,
                (_, kind) => kind.clone(),
            };
            SemanticGeometry::Body3d(Box::new(Body3d {
                kind,
                exact,
                display,
            }))
        }
        SemanticGeometry::Insert {
            block,
            transform: insert,
            attributes,
        } => SemanticGeometry::Insert {
            block: *block,
            // Apply the move first, then the instance placement.
            transform: transform.matrix_mul(insert),
            // ADR-0055: values are stored in the block's local frame, which the
            // instance transform already maps; moving the reference must not
            // bake the move into them.
            attributes: attributes.clone(),
        },
        // A raster image is a rigid placement: `origin` transforms as a point,
        // while the edge vectors `u`/`v` transform through the linear part only
        // (they are directions, one pixel wide/high). The pixel size and the
        // logical resource key are not geometry and are preserved verbatim.
        SemanticGeometry::Image {
            origin,
            u,
            v,
            pixels,
            file,
            clip,
            visible,
            adjust,
        } => SemanticGeometry::Image {
            origin: transform.apply_point(*origin),
            u: apply_vector(transform, *u),
            v: apply_vector(transform, *v),
            pixels: *pixels,
            file: file.clone(),
            clip: clip.clone(),
            visible: *visible,
            // Display-only: a transform never changes brightness/contrast/fade
            // or the monochrome flag.
            adjust: *adjust,
        },
        // A point cloud's local bounds stay in local space; the outer
        // transform is composed onto the stored local->world placement.
        SemanticGeometry::PointCloud {
            resource,
            transform: stored,
            bounds_min,
            bounds_max,
            point_count,
            visible,
        } => SemanticGeometry::PointCloud {
            resource: resource.clone(),
            transform: transform.matrix_mul(stored),
            bounds_min: *bounds_min,
            bounds_max: *bounds_max,
            point_count: *point_count,
            visible: *visible,
        },
        // A mask is a world-space polygon: every boundary point moves as a point.
        SemanticGeometry::Mask { boundary, inverted } => SemanticGeometry::Mask {
            boundary: boundary.iter().map(|p| transform.apply_point(*p)).collect(),
            inverted: *inverted,
        },
        // ADR-0055: an `ATTDEF` is a block-local text template, so it accepts the
        // same similarity a standalone `TEXT` does (ADR 0019 decision B).
        // `position` moves as a point, `rotation` accumulates the in-plane angle,
        // `height` and the wrap boundary scale uniformly, and the oblique angle,
        // width factor, style, font and alignment are preserved. A non-uniform
        // scale or a mirror is refused because the flat-text domain cannot
        // represent stretched or reflected glyphs.
        SemanticGeometry::AttributeDefinition(definition) => {
            require_similarity(transform, "attribute definition")?;
            require_orientation_preserving(transform, "attribute definition")?;
            let scale = uniform_scale(transform);
            let mut moved: AttributeDefinition = definition.as_ref().clone();
            moved.text.position = transform.apply_point(definition.text.position);
            moved.text.height *= scale;
            moved.text.rotation += rotation_of(transform);
            moved.text.wrap_width = definition.text.wrap_width.map(|width| width * scale);
            SemanticGeometry::AttributeDefinition(Box::new(moved))
        }
        // A standalone TEXT is a similarity-only entity (ADR 0019 decision B):
        // translation moves `position`, rotation accumulates into `rotation` and a
        // uniform scale multiplies `height`. A non-uniform scale would stretch the
        // glyphs into a shape the flat-text domain cannot express, and a mirror
        // would reflect them, so **both refuse the whole entity** with a named
        // `Unsupported` diagnostic. `cad-geometry`'s snap face applies exactly the
        // same guards so the two transform surfaces cannot disagree.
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
        } => {
            require_similarity(transform, "text")?;
            require_orientation_preserving(transform, "text")?;
            SemanticGeometry::Text {
                text: text.clone(),
                position: transform.apply_point(*position),
                style: *style,
                height: height * uniform_scale(transform),
                rotation: rotation + rotation_of(transform),
                font: font.clone(),
                h_align: *h_align,
                v_align: *v_align,
                // The boundary is a world-space length, so a similarity scales
                // it with the text instead of dropping it.
                wrap_width: wrap_width.map(|width| width * uniform_scale(transform)),
                // The width factor is dimensionless, so a similarity keeps it.
                width_factor: *width_factor,
                // Both halves of the line spacing are dimensionless ratios, so a
                // similarity keeps them.
                line_spacing: *line_spacing,
                // The glyph-mirror bit is orientation state; a similarity keeps it.
                mirrored: *mirrored,
            }
        }
        // A NURBS curve is affinely invariant: the affine image of the curve is
        // the curve through the mapped control points with the very same degree,
        // knot vector and weights. Every vector is copied (never recomputed), so
        // the counts `validate_geometry` relates to each other cannot change and
        // the transformed definition is as indexable as the source. This is an
        // exact map under *any* non-singular affine transform — including a
        // non-uniform scale, a shear and a mirror — because `apply_point` is
        // strictly affine (rows 0..2, no homogeneous divide).
        SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            closed,
        } => {
            let mapped: Vec<Point3> = control_points
                .iter()
                .map(|point| transform.apply_point(*point))
                .collect();
            // A finite transform can still overflow a finite control point
            // (`1e308 * 1e10`). Refuse that here rather than returning a
            // definition whose coordinates are infinite: no consumer can
            // evaluate or bound it, and the caller asked for an exact image.
            if !mapped.iter().all(|point| finite_point(*point)) {
                return Err(CadError::InvalidInput(
                    "transformed spline control point is non-finite".to_string(),
                ));
            }
            SemanticGeometry::Spline {
                degree: *degree,
                knots: knots.clone(),
                control_points: mapped,
                weights: weights.clone(),
                // Closedness is a topological fact about the curve, invariant
                // under any affine map.
                closed: *closed,
            }
        }
        SemanticGeometry::Shape { .. } => {
            return Err(CadError::Unsupported(
                "transform of Shape entities is not supported".to_string(),
            ));
        }
        SemanticGeometry::Opaque { .. } => {
            return Err(CadError::Unsupported(
                "transform of opaque/proxy entities is not supported".to_string(),
            ));
        }
        SemanticGeometry::Compound(_) => {
            return Err(CadError::Unsupported(
                "transform of compound entities is not supported".to_string(),
            ));
        }
        // A dimension transforms its definition points, its display children
        // (including the internal `Text`) and its measurement together, so a
        // MOVE/COPY/ARRAY/ALIGN/STRETCH keeps them in sync (ADR 0017 A.5). A
        // standalone `Text` entity is still refused above; a dimension's own
        // text is not a standalone entity.
        SemanticGeometry::Dimension(dimension) => {
            SemanticGeometry::Dimension(Box::new(dimension.transformed(transform)?))
        }
        // A hatch transforms its loops, plane, seeds and pattern definition and
        // rebuilds its display; a non-similarity is refused for the whole
        // entity (ADR 0018 E).
        SemanticGeometry::Hatch(hatch) => {
            SemanticGeometry::Hatch(Box::new(hatch.transformed(transform)?))
        }
        // A multileader transforms its roots, lines, text and plane frame and
        // rebuilds its display. Only a translation + rotation is accepted: a
        // scale (even uniform) or a mirror is refused for the whole entity,
        // because it would change text height/arrowhead size/dogleg length while
        // the raw `90` override mask keeps its bits (ADR 0019 C.5).
        SemanticGeometry::MultiLeader(multileader) => {
            SemanticGeometry::MultiLeader(Box::new(multileader.transformed(transform)?))
        }
        // A table transforms its plane frame and every stored length together
        // and rebuilds its display; a non-uniform scale or a mirror is refused
        // for the whole entity (the grid + flat-text arrangement cannot express
        // it).
        SemanticGeometry::Table(table) => {
            SemanticGeometry::Table(Box::new(table.transformed(transform)?))
        }
    };
    Ok(out)
}
pub(crate) fn require_similarity(transform: &Transform3, what: &str) -> CadResult<()> {
    if !transform.is_uniform_scale(SIMILARITY_TOLERANCE) {
        return Err(CadError::Unsupported(format!(
            "transform of {what} requires a rotation + uniform scale; \
             non-uniform scale or shear cannot be represented exactly"
        )));
    }
    Ok(())
}
