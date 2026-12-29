#![allow(unused_imports, unused_macros)]
use super::*;

/// The chord-tessellation tolerance a build uses for curve geometry.
///
/// Shared by the provider's chord fallback and by the conic chord expansion so
/// the two can never drift apart. `VIEWRES`
/// ([`RepresentationContext::curve_segments`]) is applied here as a **ceiling**
/// on segments per curve, so every chord path — splines, polyline bulge arcs,
/// the conic chord fallback and the wide-polyline band — reads one budget.
///
/// Two honest facts travel with that:
///
/// * the tolerance is still the display-pixel budget, so raising `VIEWRES`
///   above what the tolerance already asks for changes nothing (it is a
///   ceiling, not a smoothness setting);
/// * circles, arcs and ellipses reach the display as analytic conics and are
///   never chord-tessellated there, so `VIEWRES` cannot make them smoother or
///   coarser. Only the paths that really produce chords are bounded.
pub(crate) fn chord_tessellation_params(context: &RepresentationContext) -> TessellationParams {
    let mut params = TessellationParams {
        tolerance: context.tolerance.display_pixels.max(1e-12),
        ..TessellationParams::default()
    };
    if let Some(ceiling) = context.curve_segments {
        // `arc_segments_for_tolerance` clamps with `min.max(1)..max.max(1)`, so
        // the floor must never exceed the ceiling: a `VIEWRES` ceiling below the
        // default floor lowers the floor with it instead of panicking.
        params.max_segments = ceiling.max(1);
        params.min_segments = params.min_segments.min(params.max_segments);
    }
    params
}
/// Build the analytic conic for a curve entity, or `None` when the source is
/// degenerate or non-finite (the caller then keeps the legacy chord path).
///
/// The semi-diameter vectors mirror the frame [`tessellate_geometry`] uses, so
/// expanding the conic back through that same tessellation reproduces the
/// pre-conic chord output.
pub(crate) fn conic_from_geometry(geometry: &SemanticGeometry) -> Option<ConicSegment> {
    match geometry {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            let (ax, ay, _) = cad_geometry::arbitrary_axis(*normal);
            let conic = ConicSegment {
                center: *center,
                major: cad_geometry::scale(ax, *radius),
                minor: cad_geometry::scale(ay, *radius),
                start: 0.0,
                sweep: std::f64::consts::TAU,
                full: true,
            };
            conic.axes_are_non_degenerate().then_some(conic)
        }
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            let (ax, ay, _) = cad_geometry::arbitrary_axis(*normal);
            let conic = ConicSegment {
                center: *center,
                major: cad_geometry::scale(ax, *radius),
                minor: cad_geometry::scale(ay, *radius),
                start: *start,
                sweep: *sweep,
                full: sweep.abs() >= std::f64::consts::TAU - 1e-9,
            };
            conic.axes_are_non_degenerate().then_some(conic)
        }
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            let major_len = cad_geometry::length(*major_axis);
            if !(major_len.is_finite() && major_len > 0.0) {
                return None;
            }
            let u = cad_geometry::scale(*major_axis, 1.0 / major_len);
            // The minor direction is the in-plane +90° rotation of the major
            // axis, matching `ellipse_minor_dir` in the tessellation frame.
            let minor_dir = {
                let c = cad_geometry::cross(*normal, u);
                let len = cad_geometry::length(c);
                if len >= 1e-12 {
                    cad_geometry::scale(c, 1.0 / len)
                } else {
                    return None;
                }
            };
            let conic = ConicSegment {
                center: *center,
                major: *major_axis,
                minor: cad_geometry::scale(minor_dir, major_len * ratio.abs()),
                start: *start,
                sweep: *sweep,
                full: sweep.abs() >= std::f64::consts::TAU - 1e-9,
            };
            conic.axes_are_non_degenerate().then_some(conic)
        }
        _ => None,
    }
}
/// Push one prepared triangle mesh (for example a wide polyline stroke band)
/// with the same pre-expansion style placeholders every provider fragment
/// carries.
///
/// The placeholders are resolved by `expand_entity` (ByLayer/ByBlock and layer
/// style), so the stroke follows the entity's resolved colour, lineweight,
/// linetype and alpha exactly like the centreline path. The mesh reaches the
/// clip stage as [`DisplayPrimitive::Mesh`], which `emit_clipped` cuts with
/// `clip_mesh_to_rect`, so an `XCLIP` rectangle clips the stroke too.
pub(crate) fn push_mesh_fragment(
    entity: &DbEntity,
    mesh: Mesh,
    source: SelectionRef,
    geometry_source: GeometrySource,
    representation: &mut DisplayRepresentation,
) {
    if mesh.triangles.is_empty() {
        representation.completeness = weaker_completeness(
            &representation.completeness,
            &Completeness::Partial(vec!["the wide polyline stroke produced no triangles".into()]),
        );
        representation.diagnostics.push(Diagnostic {
            object: Some(ObjectId(entity.id.0)),
            code: "representation.polyline_stroke_empty".into(),
            message: "the wide polyline stroke produced no triangles".into(),
        });
        return;
    }
    representation.fragments.push(DisplayFragment {
        source,
        geometry_source,
        precision: Precision::Analytic,
        alpha: 1.0,
        draw_order: entity.draw_order,
        color: DEFAULT_RENDER_COLOR,
        color_unresolved: true,
        lineweight: DEFAULT_LINEWEIGHT_MM,
        lineweight_unresolved: true,
        linetype: LinetypePattern::continuous(),
        linetype_unresolved: true,
        linetype_scale: 1.0,
        primitive: DisplayPrimitive::Mesh(Arc::new(mesh)),
    });
}
/// Emit a [`SemanticGeometry::Body3d`]'s derived display cache with the existing
/// primitives.
///
/// A body reaches the display through the cache `cad-db` stores beside its exact
/// geometry, never by re-tessellating the B-rep here: a filled mesh when the
/// cache has triangles, otherwise its boundary/feature edges as independent
/// segments (the `BodyKind::Wire` / edge-only case). Rebuilding geometry at draw
/// time would be a second source of truth beside the cache.
///
/// Precision and completeness are the body's own and are never assumed or
/// upgraded: an approximate cache stays approximate, and a `Partial`/`Missing`
/// display verdict is carried through unchanged. The geometry source separates a
/// body whose exact B-rep is present ([`GeometrySource::KernelMesh`]: the cache
/// was derived from the kernel) from a display-only body
/// ([`GeometrySource::DirectMesh`]).
///
/// A body with neither a mesh nor drawable edges is missing geometry with an
/// explicit diagnostic — never an empty success.
///
/// When the cache has both triangles and stored edges, the fragment is a
/// [`DisplayPrimitive::MeshWithStoredEdges`]: the stored edge set is the body's
/// wireframe source, so the scene fills `RenderBatch::edges` from it instead of
/// re-deriving an overlay from the triangle topology. A cache with no stored
/// edges keeps the plain [`DisplayPrimitive::Mesh`] (legacy triangle-derived
/// overlay, and the text-LOD classification is unchanged).
///
/// # `VSCURRENT WIREFRAME`
///
/// [`RepresentationContext::body_wireframe`] switches the **body only** to a
/// 2D-wireframe display: the fragment becomes
/// [`DisplayPrimitive::LineSegments`] instead of a mesh.
///
/// * stored body edges are used as they are (the same flattened endpoint pairs
///   the shaded variant carries);
/// * a triangulated body with **no** stored edges (a sphere/torus full primitive
///   has no boundary edges in its cache) gets the unique triangle-edge segments
///   derived from the display mesh, de-duplicated by unordered endpoint pair in
///   first-occurrence order — deterministic, and never an empty fragment that
///   would make the body invisible;
/// * a wire body (no mesh) keeps its [`DisplayPrimitive::LineSegments`], exactly
///   as when shaded;
/// * a body with neither a mesh nor edges stays the explicit `Missing` verdict.
///
/// The flag changes nothing for other entities: there is no hidden-line removal
/// and no DB write.
pub(crate) fn body_fragment(
    entity: &DbEntity,
    body: &Body3d,
    context: &RepresentationContext,
    source: SelectionRef,
    representation: &mut DisplayRepresentation,
    soften: Option<f64>,
) {
    let soften = soften.filter(|angle| angle.is_finite() && (0.0..=180.0).contains(angle));
    let geometry_source = if body.is_exact() {
        GeometrySource::KernelMesh
    } else {
        GeometrySource::DirectMesh
    };
    let edge_color = context.edge_color.map(|rgb| {
        [
            rgb[0] as f32 / 255.0,
            rgb[1] as f32 / 255.0,
            rgb[2] as f32 / 255.0,
        ]
    });
    let fragment = |primitive: DisplayPrimitive, color: [f32; 3], alpha: f32| DisplayFragment {
        source: source.clone(),
        geometry_source: geometry_source.clone(),
        precision: body.display.precision.clone(),
        alpha,
        draw_order: entity.draw_order,
        color,
        color_unresolved: color == DEFAULT_RENDER_COLOR,
        lineweight: DEFAULT_LINEWEIGHT_MM,
        lineweight_unresolved: true,
        linetype: LinetypePattern::continuous(),
        linetype_unresolved: true,
        linetype_scale: 1.0,
        primitive,
    };
    // `VSCURRENT WIREFRAME`: edges only, from the stored body edges when the
    // cache has them, otherwise from the display mesh's unique triangle edges.
    if context.body_wireframe {
        if !context.body_edges {
            // Wireframe with Edges off has no fill and no edges: an explicit
            // style result, not missing geometry.
            representation.completeness = body.display.completeness.clone();
            return;
        }
        let stored = body_edge_segments(&body.display.edges);
        let segments = if stored.is_empty() {
            triangle_edge_segments(&body.display.mesh)
        } else {
            stored
        };
        let segments = match soften {
            Some(angle) => soften_edge_segments(&body.display.mesh, &segments, angle),
            None => segments,
        };
        if !segments.is_empty() {
            representation.fragments.push(fragment(
                DisplayPrimitive::LineSegments(Arc::from(segments.into_boxed_slice())),
                edge_color.unwrap_or(DEFAULT_RENDER_COLOR),
                1.0,
            ));
            representation.completeness = body.display.completeness.clone();
            return;
        }
        // Every stored edge is softened away: a wireframe request with no hard
        // edge left draws nothing (no filled fallback), and the empty result is
        // the soft state, not a missing geometry.
        if soften.is_some() {
            representation.completeness = body.display.completeness.clone();
            return;
        }
        // A triangulated cache whose every edge is degenerate still must not
        // fall back to a filled mesh: the wireframe request was explicit.
        if !body.display.mesh.triangles.is_empty() {
            representation.completeness =
                body.display
                    .completeness
                    .clone()
                    .combine(Completeness::Missing(vec![format!(
                        "the {:?} body's display mesh produced no drawable wireframe segment",
                        body.kind
                    )]));
            representation.diagnostics.push(Diagnostic {
                object: Some(ObjectId(entity.id.0)),
                code: "representation.body_wireframe_empty".into(),
                message: format!(
                    "{} is a {:?} body whose display mesh has no drawable triangle edge; \
                     WIREFRAME draws nothing rather than a filled fallback",
                    entity.object.type_key, body.kind
                ),
            });
            return;
        }
    }
    // `VSCURRENT XRAY`: the shaded fill mesh draws translucent while the edge
    // overlay stays opaque. The fill keeps `MeshWithStoredEdges` with an empty
    // edge set and `derive_when_empty: false`: face-paint splitting still
    // recognizes that variant, and the scene never derives a triangle overlay
    // into the transparent batch. The stored (or triangle-derived) edges leave
    // as their own opaque line fragment.
    if context.body_xray {
        if !body.display.mesh.triangles.is_empty() {
            representation.fragments.push(fragment(
                DisplayPrimitive::MeshWithStoredEdges {
                    mesh: Arc::new(body.display.mesh.clone()),
                    edges: Arc::from([]),
                    derive_when_empty: false,
                },
                DEFAULT_RENDER_COLOR,
                crate::XRAY_BODY_ALPHA,
            ));
            if context.body_edges {
                let stored = body_edge_segments(&body.display.edges);
                let segments = if stored.is_empty() {
                    triangle_edge_segments(&body.display.mesh)
                } else {
                    stored
                };
                let segments = match soften {
                    Some(angle) => soften_edge_segments(&body.display.mesh, &segments, angle),
                    None => segments,
                };
                if !segments.is_empty() {
                    representation.fragments.push(fragment(
                        DisplayPrimitive::LineSegments(Arc::from(segments.into_boxed_slice())),
                        edge_color.unwrap_or(DEFAULT_RENDER_COLOR),
                        1.0,
                    ));
                }
            }
            representation.completeness = body.display.completeness.clone();
            return;
        }
        // A cache with no triangles is a wire body: fall through to the normal
        // edge/missing path, which already emits opaque line segments.
    }
    // A cache with no triangles draws nothing as a filled mesh, and the scene
    // reads an index-less `RenderTopology::Mesh` batch as `vertices.len() / 3`
    // triangles, which would fabricate topology. Only a triangulated cache takes
    // the mesh path; a vertices-only cache falls through to its edges.
    if !body.display.mesh.triangles.is_empty() {
        // Flatten the stored edge polylines to independent endpoint pairs. They
        // travel with the mesh only when at least one segment survives; an empty
        // edge set keeps today's plain `Mesh`, whose overlay is derived from the
        // triangles and whose display class stays "not a text glyph".
        let stored = body_edge_segments(&body.display.edges);
        // A coloured edge overlay is a separate line fragment: the mesh keeps
        // its fill, the stored edges take the session colour.
        if context.body_edges && !stored.is_empty() {
            if let Some(color) = edge_color {
                let edges = match soften {
                    Some(angle) => soften_edge_segments(&body.display.mesh, &stored, angle),
                    None => stored,
                };
                representation.fragments.push(fragment(
                    DisplayPrimitive::MeshWithoutEdgeOverlay(Arc::new(body.display.mesh.clone())),
                    DEFAULT_RENDER_COLOR,
                    1.0,
                ));
                if !edges.is_empty() {
                    representation.fragments.push(fragment(
                        DisplayPrimitive::LineSegments(Arc::from(edges.into_boxed_slice())),
                        color,
                        1.0,
                    ));
                }
                representation.completeness = body.display.completeness.clone();
                return;
            }
        }
        let primitive = if !context.body_edges {
            // Edges off: keep the fill but never emit a stored or derived edge.
            DisplayPrimitive::MeshWithoutEdgeOverlay(Arc::new(body.display.mesh.clone()))
        } else if stored.is_empty() {
            // No stored edge exists to soften: the boundary overlay is the
            // body's own (odd-use) edges, so a `Mesh` is already edge-exact.
            DisplayPrimitive::Mesh(Arc::new(body.display.mesh.clone()))
        } else {
            let edges = match soften {
                Some(angle) => soften_edge_segments(&body.display.mesh, &stored, angle),
                None => stored,
            };
            DisplayPrimitive::MeshWithStoredEdges {
                mesh: Arc::new(body.display.mesh.clone()),
                edges: Arc::from(edges.into_boxed_slice()),
                // A softened body keeps its fill with no hard edge when every
                // stored edge is filtered out; the legacy overlay fallback must
                // not reappear.
                derive_when_empty: soften.is_none(),
            }
        };
        representation
            .fragments
            .push(fragment(primitive, DEFAULT_RENDER_COLOR, 1.0));
        representation.completeness = body.display.completeness.clone();
        return;
    }
    let segments = body_edge_segments(&body.display.edges);
    if !context.body_edges {
        representation.completeness = body.display.completeness.clone();
        return;
    }
    if !segments.is_empty() {
        representation.fragments.push(fragment(
            DisplayPrimitive::LineSegments(Arc::from(segments.into_boxed_slice())),
            edge_color.unwrap_or(DEFAULT_RENDER_COLOR),
            1.0,
        ));
        representation.completeness = body.display.completeness.clone();
        return;
    }
    // No mesh and no drawable edges: the cache carries no display geometry at
    // all, so this is the crate's missing-geometry verdict, never an empty
    // success. `combine` keeps the body's own reasons and appends this one.
    representation.completeness = body
        .display
        .completeness
        .clone()
        .combine(Completeness::Missing(vec![format!(
            "the {:?} body has neither a display mesh nor edge polylines",
            body.kind
        )]));
    representation.diagnostics.push(Diagnostic {
        object: Some(ObjectId(entity.id.0)),
        code: "representation.body_empty".into(),
        message: format!(
            "{} is a {:?} body with no display mesh and no drawable edge polylines",
            entity.object.type_key, body.kind
        ),
    });
}
/// Flatten a body's edge polylines into independent endpoint pairs.
///
/// Each polyline becomes its consecutive segments, and a polyline with fewer
/// than two points has no segment and is dropped — the provider never invents a
/// vertex. The pairs are unordered, which is exactly what
/// [`DisplayPrimitive::LineSegments`] draws.
pub(crate) fn body_edge_segments(edges: &[Vec<Point3>]) -> Vec<Point3> {
    let mut segments = Vec::new();
    for polyline in edges {
        for pair in polyline.windows(2) {
            segments.push(pair[0]);
            segments.push(pair[1]);
        }
    }
    segments
}
