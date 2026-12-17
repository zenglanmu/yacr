//! Affine transform implementation for [`DefaultGeometryEngine`].

use super::*;

/// Apply one affine transform to a semantic geometry.
///
/// Split out of the trait method so `engine.rs` stays a thin dispatcher; the
/// body is unchanged.
pub(super) fn transform_geometry(
    engine: &DefaultGeometryEngine,
    geometry: &SemanticGeometry,
    t: &Transform3,
) -> CadResult<SemanticGeometry> {
    use SemanticGeometry as G;
    let tp = |p: Point3| apply_point(t, p);
    let td = |v: Point3| apply_vector(t, v);
    let ok = match geometry {
        G::Line { start, end } => G::Line {
            start: tp(*start),
            end: tp(*end),
        },
        G::Polyline {
            points,
            bulges,
            closed,
            width,
        } => {
            let has_bulge = bulges.iter().any(|b| b.abs() > 1e-12);
            if is_uniform(t) || !has_bulge {
                // A similarity keeps a bulge a circular arc; a mirror flips
                // which side of the chord it bows to, so the sign follows
                // the determinant (audit B23).
                let flip = t.determinant() < 0.0;
                G::Polyline {
                    points: points.iter().map(|p| tp(*p)).collect(),
                    bulges: if flip {
                        bulges.iter().map(|b| -b).collect()
                    } else {
                        bulges.clone()
                    },
                    closed: *closed,
                    // The width is a physical distance, so a scaled copy
                    // (SCALE/INSERT) scales it. `max_scale` is the exact
                    // uniform factor for a similarity; a non-uniform scale
                    // of a **straight** polyline has no single-width image,
                    // so the upper-bound factor keeps the stroke visible
                    // (the anisotropic band is outside the v1 uniform model).
                    width: *width * t.max_scale(),
                }
            } else {
                // A non-uniform scale turns every bulge arc into an
                // elliptical arc. Dropping the bulge would draw a straight
                // segment, so the polyline becomes an explicit compound of
                // its exact line and elliptical-arc segments (audit B23).
                engine.transform_polyline_affine(points, bulges, *closed, t)?
            }
        }
        G::Circle {
            center,
            normal,
            radius,
        } => {
            // A circle only stays a circle under a similarity transform;
            // under a non-uniform scale or shear it is a genuine ellipse
            // and must be reported as one rather than mis-drawn as a
            // circle (audit B23).
            if t.is_uniform_scale(1e-9) {
                G::Circle {
                    center: tp(*center),
                    normal: normalize(td(*normal)),
                    radius: radius * uniform_scale(t),
                }
            } else {
                circle_to_geometry(*center, *normal, *radius, t)
            }
        }
        G::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            if t.is_uniform_scale(1e-9) && t.determinant() > 0.0 {
                // A proper similarity rotates the OCS frame: the arc stays
                // an arc, but its start angle shifts by the in-plane
                // rotation between the old and new `arbitrary_axis` frames
                // (audit B23).
                let n_out = normalize(td(*normal));
                let (ax_in, _, _) = arbitrary_axis(*normal);
                let (ax_out, ay_out, _) = arbitrary_axis(n_out);
                let ax_img = td(ax_in);
                let phi = dot(ax_img, ay_out).atan2(dot(ax_img, ax_out));
                G::Arc {
                    center: tp(*center),
                    normal: n_out,
                    radius: radius * uniform_scale(t),
                    start: start + phi,
                    sweep: *sweep,
                }
            } else {
                // A mirror or a non-uniform affine maps the arc to an
                // elliptical arc; map it through the general conic path
                // (audit B23).
                arc_to_geometry(*center, *normal, *radius, *start, *sweep, t)
            }
        }
        G::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            if t.is_uniform_scale(1e-9) {
                // Similarity: the axis directions follow the linear map and
                // the ratio is unchanged; a mirror flips the parameter
                // direction.
                let (start, sweep) = oriented_after_reflection(t, *start, *sweep);
                G::Ellipse {
                    center: tp(*center),
                    normal: normalize(td(*normal)),
                    major_axis: td(*major_axis),
                    ratio: ratio.abs(),
                    start,
                    sweep,
                }
            } else {
                // General affine image: re-derive the principal axes so the
                // result is still an ellipse with a true normal, never the
                // old circle with an averaged radius (audit B23).
                affine_ellipse_arc(
                    *center,
                    *normal,
                    *major_axis,
                    ratio.abs(),
                    *start,
                    *sweep,
                    t,
                )
            }
        }
        G::Spline {
            degree,
            knots,
            control_points,
            weights,
            closed,
        } => G::Spline {
            degree: *degree,
            // Source knots and weights are geometry: transforming a spline
            // must not re-invent them. A non-finite control point is
            // reported rather than silently produced (audit B23).
            knots: knots.clone(),
            control_points: control_points.iter().map(|p| tp(*p)).collect::<Vec<_>>(),
            weights: weights.clone(),
            // An affine map preserves whether the curve joins up.
            closed: *closed,
        },
        G::Point(p) => G::Point(tp(*p)),
        G::Mesh(m) => {
            let mut m2 = m.clone();
            m2.vertices = m.vertices.iter().map(|p| tp(*p)).collect();
            if is_uniform(t) {
                m2.normals = m.normals.iter().map(|n| td(*n)).collect();
            } else {
                // Normals must be recomputed under non-uniform scaling.
                m2.normals = mesh::compute_vertex_normals(&m2);
            }
            G::Mesh(m2)
        }
        G::Body3d(body) => {
            let mut display = body.display.clone();
            display.mesh = {
                let mut m2 = body.display.mesh.clone();
                m2.vertices = body.display.mesh.vertices.iter().map(|p| tp(*p)).collect();
                if is_uniform(t) {
                    m2.normals = body.display.mesh.normals.iter().map(|n| td(*n)).collect();
                } else {
                    m2.normals = mesh::compute_vertex_normals(&m2);
                }
                m2
            };
            display.edges = body
                .display
                .edges
                .iter()
                .map(|polyline| polyline.iter().map(|p| tp(*p)).collect())
                .collect();
            let similarity = is_uniform(t);
            display.tolerance = body
                .display
                .tolerance
                .filter(|_| similarity)
                .map(|tolerance| tolerance * uniform_scale(t));
            let exact = match &body.exact {
                BodyExact::Exact(brep) if similarity => BodyExact::Exact(Box::new(BrepData {
                    shells: brep.shells.clone(),
                    placement: Some(
                        brep.placement
                            .unwrap_or_else(BrepPlacement::identity)
                            .composed_with(t),
                    ),
                    // A B-rep tolerance is a model-space length and the model
                    // coordinates are untouched here (only the composed
                    // placement changes), so it stays put. Baking the
                    // placement into a record scales geometry and tolerance
                    // together; scaling it here too would count it twice.
                    tolerance: brep.tolerance,
                    kernel_record: None,
                })),
                BodyExact::Exact(_) => BodyExact::Unavailable {
                    reason: "body.nonuniform_scale".to_string(),
                },
                BodyExact::Unavailable { reason } => BodyExact::Unavailable {
                    reason: reason.clone(),
                },
            };
            let kind = match (&exact, &body.kind) {
                (BodyExact::Unavailable { .. }, BodyKind::Solid) => BodyKind::Unknown,
                (_, kind) => kind.clone(),
            };
            G::Body3d(Box::new(Body3d {
                kind,
                exact,
                display,
            }))
        }
        G::Insert {
            block,
            transform: inner,
            attributes,
        } => G::Insert {
            block: *block,
            transform: t.matrix_mul(inner),
            // ADR-0055: value text is block-local, so the instance transform
            // maps it; the values themselves are not rewritten here.
            attributes: attributes.clone(),
        },
        G::Text {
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
            // ADR 0019 decision B: this is the **second** transform surface
            // (the snap path); `cad-db::transform_geometry` is the other. Both
            // must apply the same guards, or one input would produce two
            // different `Text` results. A non-uniform scale/shear would
            // stretch the glyphs and a mirror would reflect them; neither is
            // representable by the flat-text domain, so each is refused
            // explicitly instead of silently returning skewed text.
            if !is_uniform(t) {
                return Err(CadError::Unsupported(
                    "transform of Text requires a rotation + uniform scale; \
                         non-uniform scale or shear cannot be represented exactly"
                        .to_string(),
                ));
            }
            if t.determinant() < 0.0 {
                return Err(CadError::Unsupported(
                    "transform of Text would mirror it; use MIRROR (which toggles the \
                         stored `mirrored` bit) instead of a generic reflection"
                        .to_string(),
                ));
            }
            G::Text {
                text: text.clone(),
                position: tp(*position),
                style: *style,
                height: height * uniform_scale(t),
                rotation: rotation + rotation_of(t),
                font: font.clone(),
                h_align: *h_align,
                v_align: *v_align,
                // A world-space boundary scales with the text, exactly like
                // `height`; dropping it would silently re-flow the text.
                wrap_width: wrap_width.map(|width| width * uniform_scale(t)),
                // A dimensionless stretch is invariant under a similarity.
                width_factor: *width_factor,
                // Both halves of the spacing are dimensionless ratios; a
                // similarity keeps them, exactly like `cad-db`'s surface.
                line_spacing: *line_spacing,
                // Mirroring is an orientation bit; a similarity keeps it.
                mirrored: *mirrored,
            }
        }
        G::Shape {
            shape_name,
            code,
            position,
            size,
            rotation,
            font,
        } => G::Shape {
            shape_name: shape_name.clone(),
            code: *code,
            position: tp(*position),
            size: size * uniform_scale(t),
            rotation: rotation + rotation_of(t),
            font: font.clone(),
        },
        G::Opaque {
            type_key,
            version,
            payload,
        } => G::Opaque {
            type_key: type_key.clone(),
            version: *version,
            payload: payload.clone(),
        },
        // A raster image is a rigid placement: `origin` transforms as a
        // point, `u`/`v` as direction vectors; the pixel size, resource key
        // and display adjustment are not geometry and are preserved.
        G::Image {
            origin,
            u,
            v,
            pixels,
            file,
            clip,
            visible,
            adjust,
        } => G::Image {
            origin: tp(*origin),
            u: td(*u),
            v: td(*v),
            pixels: *pixels,
            file: file.clone(),
            clip: clip.clone(),
            visible: *visible,
            adjust: *adjust,
        },
        // A mask is a world-space polygon: every boundary point moves.
        G::Mask { boundary, inverted } => G::Mask {
            boundary: boundary.iter().map(|p| tp(*p)).collect(),
            inverted: *inverted,
        },
        // ADR-0055: an `ATTDEF` accepts the same similarity as a `TEXT`
        // (this is the second transform surface; `cad-db` is the other), so
        // both guards and the field mapping match exactly.
        G::AttributeDefinition(definition) => {
            if !is_uniform(t) {
                return Err(CadError::Unsupported(
                    "transform of attribute definition requires a rotation + uniform \
                         scale; non-uniform scale or shear cannot be represented exactly"
                        .to_string(),
                ));
            }
            if t.determinant() < 0.0 {
                return Err(CadError::Unsupported(
                    "transform of attribute definition would mirror it; a reflected \
                         text is not represented by this build and is refused rather \
                         than dropped"
                        .to_string(),
                ));
            }
            let mut moved = definition.as_ref().clone();
            moved.text.position = tp(definition.text.position);
            moved.text.height *= uniform_scale(t);
            moved.text.rotation += rotation_of(t);
            moved.text.wrap_width = definition
                .text
                .wrap_width
                .map(|width| width * uniform_scale(t));
            G::AttributeDefinition(Box::new(moved))
        }
        G::Compound(children) => {
            let mut out = Vec::with_capacity(children.len());
            for child in children {
                out.push(engine.transform(child, t)?);
            }
            G::Compound(out)
        }
        // A dimension moves its definition points, display children and
        // measurement together (ADR 0017 A.5). This is the second transform
        // surface (the snap path); `cad-db::transform_geometry` is the other
        // and both delegate to the same domain method.
        G::Dimension(dimension) => G::Dimension(Box::new(dimension.transformed(t)?)),
        // A hatch delegates to its domain transform: loops, plane, seeds and
        // the pattern definition move together and the display is rebuilt
        // (ADR 0018 E). Both transform surfaces share that method.
        G::Hatch(hatch) => G::Hatch(Box::new(hatch.transformed(t)?)),
        // A multileader delegates to its domain transform: leader roots,
        // lines, text and plane move together and the display is rebuilt. It
        // accepts a translation + rotation only; uniform/non-uniform scale
        // and mirroring are refused (ADR 0019 C.5). Both transform surfaces
        // share that method.
        G::MultiLeader(multileader) => G::MultiLeader(Box::new(multileader.transformed(t)?)),
        // A table delegates to its domain transform: the plane frame and
        // every stored length move together and the display is rebuilt. A
        // non-uniform scale or a mirror is refused. Both transform surfaces
        // share that method.
        G::Table(table) => G::Table(Box::new(table.transformed(t)?)),
        // A point cloud composes the outer transform onto its placement matrix;
        // the local AABB and content-addressed resource stay unchanged.
        G::PointCloud {
            resource,
            transform,
            bounds_min,
            bounds_max,
            point_count,
            visible,
        } => G::PointCloud {
            resource: resource.clone(),
            transform: t.matrix_mul(transform),
            bounds_min: *bounds_min,
            bounds_max: *bounds_max,
            point_count: *point_count,
            visible: *visible,
        },
    };
    // A transform that maps a finite source to a non-finite point is not a
    // usable result; report it instead of returning poisoned geometry
    // (audit B12/B23).
    if !geometry_is_finite(&ok) {
        return Err(CadError::InvalidInput(
            "transform produced non-finite geometry".to_string(),
        ));
    }
    Ok(ok)
}
