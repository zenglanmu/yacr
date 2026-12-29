
/// Move one planar face region by `delta`, adding side walls.
///
/// The input must be a closed 2-manifold (the same "solid" gate as SketchUp's
/// press/pull). The region is selected by its persisted source keys; the moved
/// cap keeps those keys, while the generated side walls carry no source id.
pub fn move_faces(mesh: &Mesh, keys: &[&str], delta: Point3) -> CadResult<Mesh> {
    if !delta.x.is_finite() || !delta.y.is_finite() || !delta.z.is_finite() {
        return Err(invalid(
            "mesh.edit_non_finite_delta",
            "the move delta is not finite",
        ));
    }
    if delta.x.abs() + delta.y.abs() + delta.z.abs() <= 1e-12 {
        return Err(invalid("mesh.edit_zero_delta", "the move delta is zero"));
    }
    press_pull(mesh, keys, delta)
}

/// The result of erasing one or more source faces from a mesh.
#[derive(Debug, Clone, PartialEq)]
pub struct FaceErase {
    /// The mesh with exactly the selected faces' triangles removed.
    pub mesh: Mesh,
    /// Distinct source faces that were found and removed.
    pub faces_removed: usize,
    /// Triangles removed (every triangle carrying one of the keys).
    pub triangles_removed: usize,
    /// Triangles left in the product.
    pub triangles_remaining: usize,
}

/// Erase whole source faces from a mesh (the Eraser's face behaviour).
///
/// Face identity is the persisted `Mesh.face_sources` key, never a triangle
/// index: the selected key's triangles are removed together, so one face is
/// gone even when it is stored as two triangles. Vertices and per-vertex
/// channels are kept untouched because only whole triangles leave; the
/// per-triangle `face_sources` list is filtered in step with the triangles.
///
/// Erasing the last face is refused by name: this layer has no separate edge
/// geometry, so an empty mesh row would be an invisible object instead of the
/// edges SketchUp leaves behind. Erasing edges (the merge/heal path) is a
/// separate operation and is refused here with its own code.
pub fn erase_faces(mesh: &Mesh, keys: &[&str]) -> CadResult<FaceErase> {
    let mut unique: BTreeSet<&str> = BTreeSet::new();
    for key in keys {
        if key.trim().is_empty() {
            return Err(invalid("mesh.erase_face_key_empty", "a face key is empty"));
        }
        if key.starts_with("mesh:edge:") {
            return Err(unsupported(
                "mesh.erase_edges_not_implemented",
                "this ERASE path removes mesh faces; erasing an edge (and merging the two faces \
                 it bounds) is not implemented",
            ));
        }
        unique.insert(key);
    }
    if unique.is_empty() {
        return Err(invalid(
            "mesh.erase_no_faces",
            "ERASE needs at least one mesh face",
        ));
    }
    if mesh.face_sources.len() != mesh.triangles.len() {
        return Err(unsupported(
            "mesh.face_identity_unavailable",
            "the mesh has no per-triangle face identity to erase",
        ));
    }
    for key in &unique {
        if !mesh
            .face_sources
            .iter()
            .any(|source| source.as_ref().is_some_and(|id| id.source_key == *key))
        {
            return Err(invalid(
                "mesh.erase_face_unknown",
                format!("no triangle carries source face {key:?}"),
            ));
        }
    }
    let triangles_before = mesh.triangles.len();
    let mut triangles = Vec::with_capacity(triangles_before);
    let mut face_sources = Vec::with_capacity(triangles_before);
    for (triangle, source) in mesh.triangles.iter().zip(mesh.face_sources.iter()) {
        let removed = source
            .as_ref()
            .is_some_and(|id| unique.contains(id.source_key.as_str()));
        if removed {
            continue;
        }
        triangles.push(*triangle);
        face_sources.push(source.clone());
    }
    let triangles_removed = triangles_before - triangles.len();
    if triangles.is_empty() {
        return Err(invalid(
            "mesh.erase_last_face",
            "erasing these faces would leave a mesh with no face; erase the object instead",
        ));
    }
    let mut product = mesh.clone();
    product.triangles = triangles;
    product.face_sources = face_sources;
    let triangles_remaining = product.triangles.len();
    Ok(FaceErase {
        mesh: product,
        faces_removed: unique.len(),
        triangles_removed,
        triangles_remaining,
    })
}

/// The result of erasing one mesh edge.
#[derive(Debug, Clone, PartialEq)]
pub struct EdgeErase {
    /// The mesh after the edge's effect (triangles kept for a merge).
    pub mesh: Mesh,
    /// Set when the edge was a boundary edge and its one adjacent face left.
    pub face_removed: bool,
    /// The source key both regions were merged into (`Some` only for a merge).
    pub kept_key: Option<String>,
    /// The source key that disappeared into `kept_key` (`Some` only for a merge).
    pub merged_key: Option<String>,
    /// Triangles removed (a boundary edge takes its face; a merge removes none).
    pub triangles_removed: usize,
}

/// Erase one geometry-derived mesh edge.
///
/// The pick identity is the `mesh:edge:<bits>` key from the welded endpoints,
/// never a triangle index. Three outcomes, all explicit:
///
/// * **boundary edge** (one adjacent triangle): the whole source face that owns
///   it is erased, exactly like the Eraser's face behaviour; erasing the last
///   face still refuses by name;
/// * **coplanar shared edge** (two adjacent triangles with two different source
///   keys): the two faces merge into one key and every triangle stays; a
///   non-coplanar pair refuses rather than pretending a bent face is flat;
/// * **interior edge** (both adjacent triangles already carry the same key) or a
///   **non-manifold** edge (more than two triangles) refuses by name.
///
/// Vertices and per-vertex channels are untouched; only `face_sources` changes.
pub fn erase_edge(mesh: &Mesh, key: &str) -> CadResult<EdgeErase> {
    if key.trim().is_empty() {
        return Err(invalid(
            "mesh.erase_edge_key_empty",
            "the edge key is empty",
        ));
    }
    if !key.starts_with("mesh:edge:") {
        return Err(invalid(
            "mesh.erase_not_an_edge",
            format!("{key:?} is not a geometry-derived mesh edge key"),
        ));
    }
    if mesh.face_sources.len() != mesh.triangles.len() {
        return Err(unsupported(
            "mesh.face_identity_unavailable",
            "the mesh has no per-triangle face identity to merge or erase",
        ));
    }
    let welded = weld(mesh)?;
    let (a, b) = edge_for_key(&welded, key).map_err(|_| {
        invalid(
            "mesh.erase_edge_unknown",
            format!("no welded triangle edge carries the key {key:?}"),
        )
    })?;
    let adjacent: Vec<usize> = welded
        .triangles
        .iter()
        .enumerate()
        .filter(|(_, triangle)| triangle.contains(&a) && triangle.contains(&b))
        .map(|(index, _)| index)
        .collect();
    match adjacent.as_slice() {
        [only] => {
            let source = welded.face_sources[*only]
                .as_ref()
                .ok_or_else(|| {
                    unsupported(
                        "mesh.erase_edge_no_face_identity",
                        "the boundary edge's triangle carries no source face",
                    )
                })?
                .source_key
                .clone();
            let erased = erase_faces(mesh, &[source.as_str()])?;
            Ok(EdgeErase {
                mesh: erased.mesh,
                face_removed: true,
                kept_key: None,
                merged_key: None,
                triangles_removed: erased.triangles_removed,
            })
        }
        [left, right] => {
            let left_key = welded.face_sources[*left]
                .as_ref()
                .ok_or_else(|| {
                    unsupported(
                        "mesh.erase_edge_no_face_identity",
                        "one side of the shared edge carries no source face",
                    )
                })?
                .source_key
                .clone();
            let right_key = welded.face_sources[*right]
                .as_ref()
                .ok_or_else(|| {
                    unsupported(
                        "mesh.erase_edge_no_face_identity",
                        "one side of the shared edge carries no source face",
                    )
                })?
                .source_key
                .clone();
            if left_key == right_key {
                return Err(invalid(
                    "mesh.erase_edge_face_interior",
                    "both sides of this edge already belong to one face; it is a triangulation \
                     edge, not a face boundary",
                ));
            }
            if !triangles_are_coplanar(&welded, *left, *right) {
                return Err(unsupported(
                    "mesh.erase_edge_not_coplanar",
                    "the two faces sharing this edge are not coplanar; merging them would bend \
                     one face across the other",
                ));
            }
            let left_count = welded
                .face_sources
                .iter()
                .filter(|source| source.as_ref().is_some_and(|id| id.source_key == left_key))
                .count();
            let right_count = welded
                .face_sources
                .iter()
                .filter(|source| source.as_ref().is_some_and(|id| id.source_key == right_key))
                .count();
            // Keep the larger region's identity (a tie keeps the smaller key),
            // so the merged face inherits the dominant face's paint/identity.
            let (kept_key, merged_key) = if left_count > right_count
                || (left_count == right_count && left_key < right_key)
            {
                (left_key, right_key)
            } else {
                (right_key, left_key)
            };
            let mut product = mesh.clone();
            for id in product.face_sources.iter_mut().flatten() {
                if id.source_key == merged_key {
                    id.source_key = kept_key.clone();
                }
            }
            Ok(EdgeErase {
                mesh: product,
                face_removed: false,
                kept_key: Some(kept_key),
                merged_key: Some(merged_key),
                triangles_removed: 0,
            })
        }
        _ => Err(unsupported(
            "mesh.erase_edge_non_manifold",
            format!(
                "{} triangles share this edge; a non-manifold edge has no two-face merge",
                adjacent.len()
            ),
        )),
    }
}

fn triangles_are_coplanar(mesh: &WeldedMesh, left: usize, right: usize) -> bool {
    let Some((left_normal, left_point)) = triangle_plane(mesh, left) else {
        return false;
    };
    let Some((right_normal, right_point)) = triangle_plane(mesh, right) else {
        return false;
    };
    let dot = left_normal.x * right_normal.x
        + left_normal.y * right_normal.y
        + left_normal.z * right_normal.z;
    if dot.abs() < 1.0 - 1e-9 {
        return false;
    }
    let offset = (right_point.x - left_point.x) * left_normal.x
        + (right_point.y - left_point.y) * left_normal.y
        + (right_point.z - left_point.z) * left_normal.z;
    let scale = mesh.vertices.iter().fold(1.0_f64, |max, p| {
        max.max(p.x.abs()).max(p.y.abs()).max(p.z.abs())
    });
    offset.abs() <= 1e-7 * scale
}

fn triangle_plane(mesh: &WeldedMesh, triangle: usize) -> Option<(Point3, Point3)> {
    let tri = *mesh.triangles.get(triangle)?;
    let a = *mesh.vertices.get(tri[0] as usize)?;
    let b = *mesh.vertices.get(tri[1] as usize)?;
    let c = *mesh.vertices.get(tri[2] as usize)?;
    let u = Point3 {
        x: b.x - a.x,
        y: b.y - a.y,
        z: b.z - a.z,
    };
    let v = Point3 {
        x: c.x - a.x,
        y: c.y - a.y,
        z: c.z - a.z,
    };
    let n = Point3 {
        x: u.y * v.z - u.z * v.y,
        y: u.z * v.x - u.x * v.z,
        z: u.x * v.y - u.y * v.x,
    };
    let length = (n.x * n.x + n.y * n.y + n.z * n.z).sqrt();
    if length <= 1e-12 {
        return None;
    }
    Some((
        Point3 {
            x: n.x / length,
            y: n.y / length,
            z: n.z / length,
        },
        a,
    ))
}

/// Press/pull one planar face region by `distance` along its outward normal.
pub fn extrude_faces(mesh: &Mesh, keys: &[&str], distance: f64) -> CadResult<Mesh> {
    if !distance.is_finite() {
        return Err(invalid(
            "mesh.edit_non_finite_distance",
            "the press/pull distance is not finite",
        ));
    }
    if distance.abs() <= 1e-12 {
        return Err(invalid(
            "mesh.edit_zero_distance",
            "the press/pull distance is zero",
        ));
    }
    let welded = weld(mesh)?;
    let region = face_region_union(&welded, keys)?;
    let delta = Point3 {
        x: region.normal.x * distance,
        y: region.normal.y * distance,
        z: region.normal.z * distance,
    };
    press_pull(&welded_to_mesh(&welded), keys, delta)
}

fn press_pull(mesh: &Mesh, keys: &[&str], delta: Point3) -> CadResult<Mesh> {
    let welded = weld(mesh)?;
    let input = classify(&welded);
    if !input.class.is_closed() {
        return Err(unsupported(
            "mesh.edit_requires_closed",
            format!(
                "a face move needs a closed 2-manifold input; this mesh is {} ({} boundary, {} \
                 non-manifold edge(s))",
                input.class.as_str(),
                input.boundary_edges,
                input.non_manifold_edges
            ),
        ));
    }
    let region = face_region_union(&welded, keys)?;
    let mut vertices = welded.vertices.clone();
    let mut region_map: BTreeMap<u32, u32> = BTreeMap::new();
    let mut region_vertices = BTreeSet::new();
    for index in &region.triangles {
        for corner in welded.triangles[*index] {
            region_vertices.insert(corner);
        }
    }
    for old in &region_vertices {
        let point = welded.vertices[*old as usize];
        let next = vertices.len() as u32;
        vertices.push(Point3 {
            x: point.x + delta.x,
            y: point.y + delta.y,
            z: point.z + delta.z,
        });
        region_map.insert(*old, next);
    }

    let mut triangles = Vec::with_capacity(welded.triangles.len() + region.triangles.len() * 2);
    let mut sources = Vec::with_capacity(triangles.capacity());
    for (index, triangle) in welded.triangles.iter().enumerate() {
        if region.triangles.contains(&index) {
            continue;
        }
        triangles.push(*triangle);
        sources.push(welded.face_sources[index].clone());
    }
    // The moved cap keeps the region's winding and source ids.
    for index in &region.triangles {
        let triangle = welded.triangles[*index];
        triangles.push([
            region_map[&triangle[0]],
            region_map[&triangle[1]],
            region_map[&triangle[2]],
        ]);
        sources.push(welded.face_sources[*index].clone());
    }
    // One quad per boundary edge: [a,b,b'] + [a,b',a']. This pairs the old edge
    // with the adjacent (b->a) use, the new edge with the cap (a'->b'), and the
    // vertical edge with the neighbouring side quad.
    for index in 0..region.boundary.len() {
        let a = region.boundary[index];
        let b = region.boundary[(index + 1) % region.boundary.len()];
        let a2 = region_map[&a];
        let b2 = region_map[&b];
        triangles.push([a, b, b2]);
        triangles.push([a, b2, a2]);
        sources.push(None);
        sources.push(None);
    }
    let (vertices, triangles, sources) = compact(&vertices, &triangles, &sources)?;
    let output = build_mesh(vertices, triangles, sources);
    let welded_out = weld(&output)?;
    let report = classify(&welded_out);
    if !report.class.is_closed() {
        return Err(unsupported(
            "mesh.edit_not_closed",
            format!(
                "the edit produced a {} mesh ({} boundary, {} non-manifold edge(s)); a face move \
                 must leave a closed product",
                report.class.as_str(),
                report.boundary_edges,
                report.non_manifold_edges
            ),
        ));
    }
    Ok(output)
}

/// Move one or more mesh edges by translating both endpoints.
///
/// Unlike a face move this adds no side walls: the incident triangles simply
/// deform, preserving the mesh's topology. The edge is addressed by the same
/// geometry-derived key the pick produces ([`cad_domain::mesh_edge_key`]); a key
/// that no longer matches a welded edge is refused as `mesh.edge_not_found`.
pub fn move_edges(mesh: &Mesh, keys: &[&str], delta: Point3) -> CadResult<Mesh> {
    if !delta.x.is_finite() || !delta.y.is_finite() || !delta.z.is_finite() {
        return Err(invalid(
            "mesh.edit_non_finite_delta",
            "the edge move delta is not finite",
        ));
    }
    if delta.x.abs() + delta.y.abs() + delta.z.abs() <= 1e-12 {
        return Err(invalid(
            "mesh.edit_zero_delta",
            "the edge move delta is zero",
        ));
    }
    if keys.is_empty() {
        return Err(invalid("mesh.edit_no_edges", "no mesh edge was selected"));
    }
    let welded = weld(mesh)?;
    let mut moved = BTreeSet::new();
    for key in keys {
        let (a, b) = edge_for_key(&welded, key)?;
        moved.insert(a);
        moved.insert(b);
    }
    let mut vertices = welded.vertices.clone();
    for id in moved {
        let point = vertices[id as usize];
        vertices[id as usize] = Point3 {
            x: point.x + delta.x,
            y: point.y + delta.y,
            z: point.z + delta.z,
        };
    }
    let (vertices, triangles, sources) =
        compact(&vertices, &welded.triangles, &welded.face_sources)?;
    let output = build_mesh(vertices, triangles, sources);
    validate_same_class(&welded, &output, "move edge")?;
    Ok(output)
}
