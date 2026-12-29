#![allow(unused_imports, unused_macros)]
// file-size-exempt: single impl function exceeds the limit; splitting requires refactoring that function body
use super::*;

impl SceneCache {
    pub(crate) fn build_internal(
        &mut self,
        representation: &DisplayRepresentation,
        stamp: TaskStamp,
        compact: bool,
    ) -> CadResult<SceneDelta> {
        let mut delta = SceneDelta {
            stamp,
            added: Vec::new(),
            images: Vec::new(),
            masks: Vec::new(),
        };
        let mut previous_was_lines = false;
        let mut previous_was_conic = false;
        for fragment in &representation.fragments {
            let paired = matches!(fragment.primitive, DisplayPrimitive::LineSegments(_));
            if let DisplayPrimitive::LineSegments(points) = &fragment.primitive {
                if points.len() % 2 != 0 {
                    return Err(CadError::InvalidInput(
                        "line segments require endpoint pairs".into(),
                    ));
                }
            }
            let line_points = match &fragment.primitive {
                DisplayPrimitive::Lines(p) | DisplayPrimitive::LineSegments(p) if p.len() >= 2 => {
                    Some(p.as_ref())
                }
                _ => None,
            };
            // Unconnected points are encoded as zero-length line pairs; an
            // empty point list contributes no fragment (not an error).
            let point_points = match &fragment.primitive {
                DisplayPrimitive::Points(points) if !points.is_empty() => Some(points.as_ref()),
                _ => None,
            };
            if let Some(points) = point_points.filter(|_| compact && previous_was_lines) {
                let batch = delta.added.last_mut().expect("previous line batch");
                if point_fragment_merges_into(batch, fragment, points, fragment.draw_order) {
                    let relative = |p: &Point3| {
                        [
                            (p.x - batch.local_origin.x) as f32,
                            (p.y - batch.local_origin.y) as f32,
                            (p.z - batch.local_origin.z) as f32,
                        ]
                    };
                    // Each point is a degenerate segment [p, p].
                    for point in points {
                        let vertex = relative(point);
                        batch.vertices.push(vertex);
                        batch.vertices.push(vertex);
                    }
                    if batch.sources.last() != Some(&fragment.source) {
                        batch.sources.push(fragment.source.clone());
                    }
                    continue;
                }
            }
            if let Some(points) = line_points.filter(|_| compact && previous_was_lines) {
                let batch = delta.added.last_mut().expect("previous line batch");
                if line_fragment_merges_into(batch, fragment, paired, points, fragment.draw_order) {
                    let relative = |p: &Point3| {
                        [
                            (p.x - batch.local_origin.x) as f32,
                            (p.y - batch.local_origin.y) as f32,
                            (p.z - batch.local_origin.z) as f32,
                        ]
                    };
                    if paired {
                        batch.vertices.extend(points.iter().map(relative));
                    } else {
                        batch
                            .vertices
                            .extend(points.windows(2).flatten().map(relative));
                    }
                    if batch.sources.last() != Some(&fragment.source) {
                        batch.sources.push(fragment.source.clone());
                    }
                    continue;
                }
            }
            if let DisplayPrimitive::Image {
                resource,
                transform,
                clip,
                adjust,
            } = &fragment.primitive
            {
                // A real image fragment becomes its own draw item; the renderer
                // binds the texture and maps `transform` (or `clip`) next lane.
                // Text/instance fragments below still produce no batch.
                delta.images.push(ImageBatch {
                    resource: resource.clone(),
                    transform: *transform,
                    clip: clip.clone(),
                    alpha: sanitize_alpha(fragment.alpha),
                    // Images are drawn in their own pass after geometry. Their
                    // order is a separate segmentation follow-up (like masks
                    // before this change), so the image item stays at the
                    // neutral `0` rather than silently pretending the pass is
                    // already interleaved. The fragment does carry the real
                    // order for that follow-up.
                    draw_order: 0,
                    sources: vec![fragment.source.clone()],
                    adjust: *adjust,
                });
                previous_was_lines = false;
                previous_was_conic = false;
                continue;
            }
            if let DisplayPrimitive::Mask {
                boundary,
                inverted,
                frame,
            } = &fragment.primitive
            {
                // A WIPEOUT mask is not geometry the frame plan orders: it paints
                // last, with `depth_compare: Always`, in the renderer's clear
                // colour (ADR 0022). It is carried with its **world boundary**
                // polygon so the renderer can tessellate it concave-safely, and
                // with `inverted` so the complement is filled there.
                if boundary.len() < 3 {
                    return Err(CadError::InvalidInput(
                        "mask boundary requires at least three vertices".into(),
                    ));
                }
                delta.masks.push(MaskBatch {
                    polygon: boundary.clone(),
                    inverted: *inverted,
                    frame: frame.then_some(sanitize_color(fragment.color)),
                    draw_order: fragment.draw_order,
                    sources: vec![fragment.source.clone()],
                });
                previous_was_lines = false;
                previous_was_conic = false;
                continue;
            }
            // Slice B: an eligible circle/arc becomes an SDF conic batch (see
            // `docs/adr/0008-sdf-conic-rendering.md`). An ineligible conic — an
            // ellipse (slice 2), a dashed/transparent conic or a degenerate span
            // — keeps the chord draw below, so the scene never silently changes
            // it. The eligibility gate is recomputed here from the fragment's own
            // fields, so a hand-built `build()` (no provider) is still correct.
            if let DisplayPrimitive::Conic(conic) = &fragment.primitive {
                let eligible = fragment.alpha == 1.0
                    && fragment.linetype.is_continuous()
                    && conic.is_sdf_circle_arc();
                if eligible {
                    let record = RenderConic {
                        center: conic.center,
                        major: conic.major,
                        minor: conic.minor,
                        start: conic.start,
                        sweep: if conic.full {
                            std::f64::consts::TAU
                        } else {
                            conic.sweep
                        },
                        full: conic.full,
                    };
                    if compact && previous_was_conic {
                        let batch = delta.added.last_mut().expect("previous conic batch");
                        if conic_fragment_merges_into(batch, fragment, record, fragment.draw_order)
                        {
                            batch.conics.push(record);
                            if batch.sources.last() != Some(&fragment.source) {
                                batch.sources.push(fragment.source.clone());
                            }
                            previous_was_lines = false;
                            continue;
                        }
                    }
                    delta.added.push(RenderBatch {
                        local_origin: record.center,
                        topology: RenderTopology::Conics,
                        vertices: Vec::new(),
                        normals: Vec::new(),
                        colors: Vec::new(),
                        // A conic batch has no surface, hence no UV0, texture or
                        // PBR channel set.
                        uvs: Vec::new(),
                        texture: None,
                        pbr: None,
                        indices: Vec::new(),
                        edges: Vec::new(),
                        conics: vec![record],
                        mirrored: false,
                        alpha: sanitize_alpha(fragment.alpha),
                        color: sanitize_color(fragment.color),
                        color_unresolved: fragment.color_unresolved,
                        lineweight: sanitize_lineweight(fragment.lineweight),
                        lineweight_unresolved: fragment.lineweight_unresolved,
                        linetype: fragment.linetype.clone(),
                        linetype_unresolved: fragment.linetype_unresolved,
                        sources: vec![fragment.source.clone()],
                        draw_order: fragment.draw_order,
                        text_glyph: false,
                    });
                    previous_was_lines = false;
                    previous_was_conic = true;
                    continue;
                }
            }
            previous_was_lines = line_points.is_some() || point_points.is_some();
            previous_was_conic = false;
            let (
                topology,
                vertices,
                normals,
                colors,
                uvs,
                texture,
                pbr,
                indices,
                edges,
                text_glyph,
                origin,
                mirrored,
            ) = match &fragment.primitive {
                DisplayPrimitive::Lines(points) | DisplayPrimitive::LineSegments(points) => {
                    let origin = points.first().copied().unwrap_or(Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    });
                    let relative = |p: &Point3| {
                        [
                            (p.x - origin.x) as f32,
                            (p.y - origin.y) as f32,
                            (p.z - origin.z) as f32,
                        ]
                    };
                    let verts: Vec<[f32; 3]> = if compact && !paired {
                        points.windows(2).flatten().map(relative).collect()
                    } else {
                        points.iter().map(relative).collect()
                    };
                    (
                        RenderTopology::Lines,
                        verts,
                        Vec::new(),
                        Vec::new(),
                        Vec::new(),
                        None,
                        // A polyline has no surface material, hence no PBR set.
                        None,
                        Vec::new(),
                        Vec::new(),
                        false,
                        origin,
                        false,
                    )
                }
                // Unconnected points become one `Lines` batch of zero-length
                // pairs `[p, p]`; the existing line shader renders a degenerate
                // segment as a 1px anti-aliased dot. Each point is duplicated
                // verbatim with no connectors and no indices/normals/UVs.
                DisplayPrimitive::Points(points) => {
                    let origin = points.first().copied().unwrap_or(Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    });
                    let relative = |p: &Point3| {
                        [
                            (p.x - origin.x) as f32,
                            (p.y - origin.y) as f32,
                            (p.z - origin.z) as f32,
                        ]
                    };
                    let mut verts: Vec<[f32; 3]> = Vec::with_capacity(points.len() * 2);
                    for point in points.iter() {
                        let vertex = relative(point);
                        verts.push(vertex);
                        verts.push(vertex);
                    }
                    (
                        RenderTopology::Lines,
                        verts,
                        Vec::new(),
                        Vec::new(),
                        Vec::new(),
                        None,
                        None,
                        Vec::new(),
                        Vec::new(),
                        false,
                        origin,
                        false,
                    )
                }
                // An ineligible conic (ellipse, dashed or degenerate) is
                // chord-expanded exactly like a continuous `Lines` polyline.
                DisplayPrimitive::Conic(conic) => {
                    let points = conic.chord_points();
                    let points: &[Point3] = &points;
                    let origin = points.first().copied().unwrap_or(Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    });
                    let relative = |p: &Point3| {
                        [
                            (p.x - origin.x) as f32,
                            (p.y - origin.y) as f32,
                            (p.z - origin.z) as f32,
                        ]
                    };
                    let verts: Vec<[f32; 3]> = if compact {
                        points.windows(2).flatten().map(relative).collect()
                    } else {
                        points.iter().map(relative).collect()
                    };
                    (
                        RenderTopology::Lines,
                        verts,
                        Vec::new(),
                        Vec::new(),
                        Vec::new(),
                        None,
                        // A polyline has no surface material, hence no PBR set.
                        None,
                        Vec::new(),
                        Vec::new(),
                        false,
                        origin,
                        false,
                    )
                }
                DisplayPrimitive::Mesh(mesh) => {
                    let MeshStreams {
                        origin,
                        verts,
                        kept,
                        normals,
                        colors,
                        uvs,
                        texture,
                        pbr,
                    } = mesh_streams(mesh);
                    // Overlay rule: a plain mesh draws its **surface boundary**,
                    // never its tessellation. [`mesh_boundary_edge_positions`]
                    // keeps an edge only when the kept triangles use it an odd
                    // number of times, so the diagonal shared by the two
                    // triangles of one face cancels and is not drawn. Drawing
                    // every triangle edge painted an unlit anti-aliased line
                    // over the shaded surface along each diagonal — a bright
                    // hairline on every face of an imported mesh.
                    //
                    // ADR-0044 still suppresses the overlay **entirely** for an
                    // imported PBR mesh: `pbr.is_some()` means the shaded
                    // surface is the draw, so even a boundary wireframe would
                    // cover it and the batch takes the no-edge shape. **CAD
                    // bodies keep their stored edges** — a `Body3d` never reaches
                    // this arm; it arrives as `MeshWithStoredEdges` (handled
                    // below) and its independent edge set is unaffected by both
                    // rules.
                    let include_edge_overlay = pbr.is_none();
                    let edge_positions = if include_edge_overlay {
                        mesh_boundary_edge_positions(&kept, &verts)
                    } else {
                        Vec::new()
                    };
                    (
                        RenderTopology::Mesh,
                        verts,
                        normals,
                        colors,
                        uvs,
                        texture,
                        pbr,
                        kept,
                        edge_positions,
                        false,
                        origin,
                        false,
                    )
                }
                // A text glyph omits the boundary the same way it omitted the
                // triangle-edge overlay: its outline is the shaped glyph, so an
                // extra wireframe would expose the tessellation. It is the only
                // primitive that sets `text_glyph`, which is what keeps a
                // boundary-less imported mesh out of the navigation-LOD text
                // class.
                DisplayPrimitive::MeshWithoutEdgeOverlay(mesh) => {
                    let MeshStreams {
                        origin,
                        verts,
                        kept,
                        normals,
                        colors,
                        uvs,
                        texture,
                        pbr,
                    } = mesh_streams(mesh);
                    (
                        RenderTopology::Mesh,
                        verts,
                        normals,
                        colors,
                        uvs,
                        texture,
                        pbr,
                        kept,
                        Vec::new(),
                        true,
                        origin,
                        false,
                    )
                }
                // A body's stored edge set is the wireframe source: the
                // overlay positions come from those independent endpoint
                // pairs, never from the triangle topology. De-duplication
                // and the defensive empty fallback live in
                // [`stored_edge_positions`].
                DisplayPrimitive::MeshWithStoredEdges {
                    mesh,
                    edges,
                    derive_when_empty,
                } => {
                    let MeshStreams {
                        origin,
                        verts,
                        kept,
                        normals,
                        colors,
                        uvs,
                        texture,
                        pbr,
                    } = mesh_streams(mesh);
                    let mut edge_positions = stored_edge_positions(edges, origin);
                    if edge_positions.is_empty() && *derive_when_empty {
                        // Legacy/defensive fallback. A softened body sets the
                        // flag false, so a fully smooth body keeps its fill and
                        // draws no hard edge instead of a tessellation overlay.
                        edge_positions = triangle_edge_positions(&kept, &verts);
                    }
                    (
                        RenderTopology::Mesh,
                        verts,
                        normals,
                        colors,
                        uvs,
                        texture,
                        pbr,
                        kept,
                        edge_positions,
                        false,
                        origin,
                        false,
                    )
                }
                // Text/instance batching is handled by their own subsystems;
                // a scene batch that pretends to draw them would be a fake
                // success. Images are carried as `ImageBatch` above, so this
                // arm is unreachable for them but keeps the match exhaustive.
                DisplayPrimitive::Text { .. }
                | DisplayPrimitive::Instance { .. }
                | DisplayPrimitive::Image { .. }
                | DisplayPrimitive::Mask { .. } => {
                    continue;
                }
            };
            if vertices.is_empty() {
                continue;
            }
            let _ = mirrored; // filled in by the caller when a transform is known
            delta.added.push(RenderBatch {
                local_origin: origin,
                topology,
                vertices,
                normals,
                colors,
                // Texture state, sanitised by `mesh_streams`: both are empty/None
                // unless the mesh carried a valid key and one UV per vertex.
                uvs,
                texture,
                // PBR channels, sanitised by `mesh_streams`: `None` unless the
                // source declared a material with finite in-range factors.
                pbr,
                indices,
                edges,
                // Only `MeshWithoutEdgeOverlay` (a shaped text glyph) is the
                // navigation-LOD text class; every other arm sets `false` in its
                // value tuple above.
                text_glyph,
                conics: Vec::new(),
                mirrored: false,
                alpha: sanitize_alpha(fragment.alpha),
                color: sanitize_color(fragment.color),
                color_unresolved: fragment.color_unresolved,
                lineweight: sanitize_lineweight(fragment.lineweight),
                lineweight_unresolved: fragment.lineweight_unresolved,
                linetype: fragment.linetype.clone(),
                linetype_unresolved: fragment.linetype_unresolved,
                sources: vec![fragment.source.clone()],
                draw_order: fragment.draw_order,
            });
        }
        Ok(delta)
    }
}
