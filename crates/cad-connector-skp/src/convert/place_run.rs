#![allow(unused_imports, unused_macros)]
use super::*;

#[allow(clippy::too_many_arguments)]
pub(crate) fn place_run(
    model: &skpwright::Model,
    run_index: usize,
    world: &[f64; 16],
    inherited_material: u16,
    layer_visible: &dyn Fn(u16) -> bool,
    limits: &ImportLimits,
    cancelled: &dyn Fn() -> bool,
    import: &mut MeshImport,
    textures: &mut TextureSlots,
    placed: &mut Vec<PlacedMesh>,
    edges: &mut Vec<PlacedEdges>,
    stats: &mut SkpStats,
) -> cad_domain::CadResult<()> {
    let Some(run) = model.geometry.get(run_index) else {
        return Ok(());
    };
    stats.placed_runs += 1;
    // Back-face textures are not imported (the face's front side is the one this
    // adapter paints); count them so the caller can say so once.
    stats.back_textured_faces += run
        .mesh
        .faces
        .iter()
        .filter(|face| !face.hidden && layer_visible(face.layer))
        .filter(|face| texture::has_textured_back(model, face))
        .count();
    let groups = group_faces(&run.mesh, inherited_material, layer_visible, stats);
    let run_edges = RunEdges::new(&run.mesh, layer_visible, &mut stats.edges);
    // Ring pairs a visible face boundary already accounts for, split by the
    // carrier that draws them: a preview body stores its face-ring records, and a
    // mesh-carrier group draws its triangulated surface boundary. Those faces'
    // edges must not also become standalone wires, and each covered record is
    // counted in exactly one bucket.
    let mut covered_by_body: BTreeSet<VertexPair> = BTreeSet::new();
    let mut covered_by_mesh: BTreeSet<VertexPair> = BTreeSet::new();

    for (material, faces) in groups {
        let (color, opacity) = material_style(model, material);
        // Texture planning and boundary detection only need the face records;
        // the source-face index travels alongside so every emitted triangle can
        // name the face it came from.
        let face_refs: Vec<&skpwright::MeshFace> = faces.iter().map(|(_, face)| *face).collect();
        let plan = texture::plan_group(model, material, &face_refs, import, textures);
        stats.external_textures += usize::from(plan.external_image);
        if let Some(refusal) = plan.refusal {
            if stats.texture_refusal.is_none() {
                stats.texture_refusal = Some(refusal);
            }
        }
        stats.uv_unavailable += plan.uv_unavailable;
        let uv_ok = plan.key.is_some();
        // The boundary is decided before triangulation: a group's real edges do
        // not depend on whether its faces tessellate (ADR-0049).
        let boundary = run_edges.boundary(&run.mesh, &face_refs, world);
        let mut out = GroupBuffers::default();
        let mut meshed: BTreeSet<VertexPair> = BTreeSet::new();
        for (index, &(face_index, face)) in faces.iter().enumerate() {
            if cancelled() {
                return Err(CadError::Cancelled);
            }
            let uv = if uv_ok {
                plan.xforms[index].as_ref()
            } else {
                None
            };
            let first_triangle = out.triangles.len();
            match emit_face(&run.mesh, face, world, uv, &mut out) {
                Ok(()) => {
                    stats.faces_emitted += 1;
                    if uv.is_some() {
                        stats.textured_faces += 1;
                    }
                    extend_face_ring_pairs(&mut meshed, face);
                    // One entry per appended triangle, all naming the same source
                    // face. A skipped face appended no triangles and so adds no
                    // entries.
                    let source = SubElementId {
                        source_key: format!("skp:face:{face_index}"),
                        topology_revision: Revision(0),
                    };
                    for _ in first_triangle..out.triangles.len() {
                        out.face_sources.push(Some(source.clone()));
                    }
                }
                Err(FaceSkip::Malformed) => stats.faces_malformed += 1,
                Err(FaceSkip::Untriangulable) => stats.faces_untriangulable += 1,
            }
            check_face_budget(stats, limits)?;
        }
        if out.triangles.is_empty() {
            if plan.material_is_textured {
                stats.untextured_textured_groups += 1;
            }
            // No triangles anywhere in this group: its faces contribute no
            // visible boundary, so their records stay available as wires.
            continue;
        }
        let mut mesh = Mesh {
            vertices: out.vertices,
            triangles: out.triangles,
            normals: out.normals,
            face_sources: out.face_sources,
            colors: Vec::new(),
            uvs: out.uvs,
            texture: None,
            pbr: None,
        };
        debug_assert_eq!(
            mesh.face_sources.len(),
            mesh.triangles.len(),
            "every emitted triangle must name its source face"
        );
        if uv_ok && mesh.uvs.len() == mesh.vertices.len() {
            mesh.texture = plan.key;
            stats.textured_groups += 1;
        } else {
            // A group without a usable texture is exactly what it was before
            // ADR-0038: average colour, no UVs (a UV set with no texture would
            // only be dead weight the renderer has no use for).
            mesh.uvs.clear();
            if plan.material_is_textured {
                stats.untextured_textured_groups += 1;
            }
        }
        let edges = match boundary {
            Boundary::Complete { edges, curves } if !edges.is_empty() => {
                // A body carries the group's whole ring boundary, including a
                // face whose triangulation failed but whose edges are real.
                for (_, face) in &faces {
                    extend_face_ring_pairs(&mut covered_by_body, face);
                }
                stats.edges.curves_flattened += curves;
                edges
            }
            Boundary::Complete { .. } => {
                // Complete records but nothing visible survived the filter: the
                // honest carrier is the mesh (never an edge-less body).
                stats.edges.groups_empty_boundary += 1;
                covered_by_mesh.extend(meshed);
                Vec::new()
            }
            Boundary::MissingRecords(missing) => {
                // A ring segment is not a SketchUp edge: keep the mesh carrier
                // and let ADR-0045 derive the wireframe from the triangles.
                stats.edges.groups_without_records += 1;
                stats.edges.unrecorded_boundary_segments += missing;
                covered_by_mesh.extend(meshed);
                Vec::new()
            }
        };
        stats.edges.emitted += edges.len();
        stats.edges.boundary += edges.len();
        check_edge_budget(stats, limits)?;
        placed.push(PlacedMesh {
            triangles: mesh.triangles.len(),
            mesh,
            edges,
            color,
            opacity,
            material,
        });
    }

    // Visible records no visible face boundary covers: loose line work and the
    // edges of faces whose triangulation failed.
    for (material, wires) in run_edges.wires(
        &run.mesh,
        &covered_by_body,
        &covered_by_mesh,
        world,
        &mut stats.edges,
    ) {
        stats.edges.duplicate_skipped += wires.duplicates;
        stats.edges.zero_length_skipped += wires.degenerate;
        if wires.edges.is_empty() {
            continue;
        }
        stats.edges.curves_flattened += wires.curves;
        stats.edges.emitted += wires.edges.len();
        stats.edges.wire += wires.edges.len();
        check_edge_budget(stats, limits)?;
        let (color, opacity) = material_style(model, material);
        edges.push(PlacedEdges {
            edges: wires.edges,
            color,
            opacity,
            material,
        });
    }
    Ok(())
}
pub(crate) fn check_edge_budget(
    stats: &SkpStats,
    limits: &ImportLimits,
) -> cad_domain::CadResult<()> {
    let max = limits.max_mesh_edges.unwrap_or(DEFAULT_MAX_MESH_EDGES);
    if stats.edges.emitted > max {
        return Err(CadError::InvalidInput(format!(
            "import.skp.limits_exceeded: {} edge segment(s) over the {max} segment budget; \
             raise importMaxMeshEdges in Options > Files (config import.maxMeshEdges) for a \
             larger model",
            stats.edges.emitted
        )));
    }
    Ok(())
}
pub(crate) fn check_face_budget(
    stats: &SkpStats,
    limits: &ImportLimits,
) -> cad_domain::CadResult<()> {
    if let Some(max) = limits.max_mesh_faces {
        if stats.faces_emitted > max {
            return Err(CadError::InvalidInput(format!(
                "import.skp.limits_exceeded: more than {max} faces"
            )));
        }
    }
    if let Some(max) = limits.max_mesh_face_indices {
        if stats.faces_emitted.saturating_mul(3) > max {
            return Err(CadError::InvalidInput(format!(
                "import.skp.limits_exceeded: more than {max} face indices"
            )));
        }
    }
    Ok(())
}
/// Group a run's visible faces by effective material slot (`0` = none).
///
/// Each entry is the face's index in [`skpwright::Mesh::faces`] together with the
/// face itself, so a placed triangle can name the source face it came from even
/// when faces are regrouped by material.
///
/// An instance's inherited material paints only faces that carry no material
/// of their own — the SketchUp §4q composition rule.
pub(crate) fn group_faces<'a>(
    mesh: &'a skpwright::Mesh,
    inherited_material: u16,
    layer_visible: &dyn Fn(u16) -> bool,
    stats: &mut SkpStats,
) -> BTreeMap<u16, Vec<(usize, &'a skpwright::MeshFace)>> {
    let mut groups: BTreeMap<u16, Vec<(usize, &skpwright::MeshFace)>> = BTreeMap::new();
    for (index, face) in mesh.faces.iter().enumerate() {
        if face.hidden {
            stats.hidden_faces_skipped += 1;
            continue;
        }
        if !layer_visible(face.layer) {
            stats.invisible_layer_faces_skipped += 1;
            continue;
        }
        let own = face.front_material.filter(|slot| *slot != 0);
        let effective = own.unwrap_or(inherited_material);
        groups.entry(effective).or_default().push((index, face));
    }
    groups
}
/// `(colour, opacity)` of a material slot; `(None, None)` when it is unknown.
pub fn material_style(model: &skpwright::Model, slot: u16) -> (Option<[u8; 3]>, Option<f32>) {
    style_of(model.material_of(slot))
}
#[derive(Default)]
pub(crate) struct GroupBuffers {
    pub(crate) vertices: Vec<Point3>,
    pub(crate) normals: Vec<Point3>,
    pub(crate) triangles: Vec<[u32; 3]>,
    /// One source-face identity per emitted triangle, parallel to `triangles`
    /// once a group is completed (P-MESH-2). Empty until faces are emitted.
    face_sources: Vec<Option<SubElementId>>,
    /// Per-vertex UV0, 1:1 with `vertices`; filled only when a §4v transform is
    /// supplied, so the group is textured exactly when this is non-empty.
    pub(crate) uvs: Vec<[f64; 2]>,
}
/// `(colour, opacity)` of one material.
///
/// A textured material contributes its average colour (the value SketchUp's own
/// COLLADA export writes as the diffuse colour), which is what a group whose
/// image could not be registered keeps. Opacity is reported only when the
/// material is genuinely translucent; `1.0` and out-of-range values stay
/// `ByLayer`.
pub fn style_of(material: Option<&skpwright::Material>) -> (Option<[u8; 3]>, Option<f32>) {
    let Some(material) = material else {
        return (None, None);
    };
    let (rgba, opacity) = match material {
        skpwright::Material::Solid { rgba, opacity, .. } => (*rgba, *opacity),
        skpwright::Material::Textured {
            avg_rgba, opacity, ..
        } => (avg_rgba.unwrap_or([255, 255, 255, 255]), *opacity),
    };
    let color = Some([rgba[0], rgba[1], rgba[2]]);
    // `contains` is false for NaN, so a non-finite opacity stays `ByLayer`.
    let opacity = (0.0..1.0).contains(&opacity).then_some(opacity as f32);
    (color, opacity)
}
