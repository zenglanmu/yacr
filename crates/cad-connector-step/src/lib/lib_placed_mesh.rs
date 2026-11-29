#![allow(unused_imports, unused_macros)]
use super::*;

/// A mesh plus whether normals had to be dropped while placing it.
pub(crate) struct PlacedMesh {
    pub(crate) mesh: Mesh,
    pub(crate) normals_dropped: bool,
}
/// Canonical millimetres: `cadmpeg-ir`'s documented length unit.
pub(crate) fn millimetre_units() -> UnitContext {
    UnitContext {
        source: Unit::Millimeter,
        display: Unit::Millimeter,
        display_per_source: Some(1.0),
        decimal_places: 3,
    }
}
/// Extract the decode losses as owned, diagnostic-ready views.
pub(crate) fn decode_losses(report: &DecodeReport) -> Vec<LossView> {
    report
        .losses
        .iter()
        .map(|note| {
            let local = note.code.local_code().to_string();
            LossView {
                code: format!("import.step.loss.{local}"),
                local,
                severity: note.severity,
                message: note.message.clone(),
            }
        })
        .collect()
}
/// Attribute every face to its body and resolve that body's placements.
///
/// Faces reachable from no body are kept together in one entity instead of
/// being dropped; that is reported as [`DIAG_FACE_UNATTRIBUTED`] by the caller
/// through the group label.
pub(crate) fn body_groups(ir: &CadIr, plan: &PlacementPlan) -> Vec<BodyGroup> {
    let mut regions = BTreeMap::<&str, &Region>::new();
    for region in &ir.model.regions {
        regions.insert(region.id.as_str(), region);
    }
    let mut shells = BTreeMap::<&str, &Shell>::new();
    for shell in &ir.model.shells {
        shells.insert(shell.id.as_str(), shell);
    }

    let mut attributed = BTreeSet::<String>::new();
    let mut groups = Vec::new();
    for (index, body) in ir.model.bodies.iter().enumerate() {
        let faces = body_faces(body, &regions, &shells);
        for face in &faces {
            attributed.insert(face.as_str().to_string());
        }
        if faces.is_empty() {
            continue;
        }
        groups.push(BodyGroup {
            label: body
                .name
                .clone()
                .unwrap_or_else(|| format!("body {}", index + 1)),
            color: body_color(body),
            faces,
            placements: placements_of(plan, body.id.as_str()),
            unattributed: false,
        });
    }

    let unattributed: Vec<FaceId> = ir
        .model
        .faces
        .iter()
        .filter(|face| !attributed.contains(face.id.as_str()))
        .map(|face| face.id.clone())
        .collect();
    if !unattributed.is_empty() {
        groups.push(BodyGroup {
            label: "unattributed faces".into(),
            color: EntityColor::ByLayer,
            faces: unattributed,
            placements: vec![placement::identity()],
            unattributed: true,
        });
    }
    groups
}
pub(crate) fn body_faces(
    body: &Body,
    regions: &BTreeMap<&str, &Region>,
    shells: &BTreeMap<&str, &Shell>,
) -> Vec<FaceId> {
    let mut seen = BTreeSet::<&str>::new();
    let mut faces = Vec::new();
    for region_id in &body.regions {
        let Some(region) = regions.get(region_id.as_str()) else {
            continue;
        };
        for shell_id in &region.shells {
            let Some(shell) = shells.get(shell_id.as_str()) else {
                continue;
            };
            for face in shell.faces() {
                if seen.insert(face.as_str()) {
                    faces.push(face.clone());
                }
            }
        }
    }
    faces
}
/// Map a body's display colour when it carries one.
pub(crate) fn body_color(body: &Body) -> EntityColor {
    let Some(color) = body.color else {
        return EntityColor::ByLayer;
    };
    let channel = |value: f32| {
        if value.is_finite() {
            (value.clamp(0.0, 1.0) * 255.0).round() as u8
        } else {
            0
        }
    };
    EntityColor::Explicit([channel(color.r()), channel(color.g()), channel(color.b())])
}
/// Tessellate every face of one body into its local-coordinate mesh.
///
/// Returns `None` when no triangle survived (the caller reports the body).
pub(crate) fn tessellate_body(
    tessellator: &mut Tessellator<'_>,
    group: &BodyGroup,
    limits: &ImportLimits,
    import: &mut MeshImport,
    cancelled: &dyn Fn() -> bool,
    stats: &mut TessellationStats,
) -> CadResult<Option<Mesh>> {
    let mut vertices = Vec::<Point3>::new();
    let mut normals = Vec::<Point3>::new();
    let mut normals_usable = true;
    let mut triangles = Vec::<[u32; 3]>::new();
    let mut degenerate = 0usize;

    for face in &group.faces {
        if cancelled() {
            return Err(CadError::Cancelled);
        }
        let face_mesh = match tessellator.face(face) {
            Ok(mesh) => mesh,
            Err(refusal) => {
                stats.note_refusal(face, refusal.reason());
                import.record(
                    Diagnostic {
                        object: None,
                        code: DIAG_FACE_REFUSED.into(),
                        message: format!(
                            "face {} was refused by the STEP tessellator: {}",
                            face.as_str(),
                            refusal.reason()
                        ),
                    },
                    None,
                );
                continue;
            }
        };
        if face_mesh.triangles.is_empty() || face_mesh.positions.is_empty() {
            stats.empty += 1;
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_FACE_EMPTY.into(),
                    message: format!(
                        "face {} tessellated to no triangle and contributed no geometry",
                        face.as_str()
                    ),
                },
                None,
            );
            continue;
        }

        let base = vertices.len();
        let total_vertices = base
            .checked_add(face_mesh.positions.len())
            .ok_or_else(|| CadError::Invariant("STEP vertex count overflow".into()))?;
        if total_vertices > u32::MAX as usize {
            return Err(CadError::InvalidInput(format!(
                "STEP body '{}' needs {total_vertices} vertices, over the u32 mesh index range",
                group.label
            )));
        }
        for position in &face_mesh.positions {
            if !position.is_finite() {
                return Err(CadError::CorruptData(format!(
                    "body '{}': the STEP tessellator produced a non-finite vertex",
                    group.label
                )));
            }
            vertices.push(Point3 {
                x: position.x,
                y: position.y,
                z: position.z,
            });
        }
        if normals_usable {
            if face_mesh.normals.len() == face_mesh.positions.len() {
                for normal in &face_mesh.normals {
                    if !normal.is_finite() {
                        normals_usable = false;
                        break;
                    }
                    normals.push(Point3 {
                        x: normal.x,
                        y: normal.y,
                        z: normal.z,
                    });
                }
            } else {
                normals_usable = false;
            }
        }
        if !normals_usable {
            normals.clear();
        }

        for triangle in &face_mesh.triangles {
            if triangle
                .iter()
                .any(|index| *index >= face_mesh.positions.len())
            {
                return Err(CadError::CorruptData(format!(
                    "body '{}': a STEP face triangle references a vertex outside the face mesh",
                    group.label
                )));
            }
            let placed = [
                index_to_u32(base, triangle[0], &group.label)?,
                index_to_u32(base, triangle[1], &group.label)?,
                index_to_u32(base, triangle[2], &group.label)?,
            ];
            if placed[0] == placed[1] || placed[1] == placed[2] || placed[0] == placed[2] {
                degenerate += 1;
                continue;
            }
            triangles.push(placed);
        }

        if let Some(max) = limits.max_mesh_faces {
            if triangles.len() > max {
                return Err(CadError::InvalidInput(format!(
                    "STEP body '{}' has more than {max} triangle(s) from {} face(s), over the \
                     face import limit",
                    group.label,
                    group.faces.len()
                )));
            }
        }
    }

    if degenerate > 0 {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_DEGENERATE_TRIANGLE.into(),
                message: format!(
                    "body '{}': {degenerate} triangle(s) with repeated vertex indices were \
                     dropped",
                    group.label
                ),
            },
            None,
        );
    }
    if !normals_usable && !vertices.is_empty() {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_NORMALS_DROPPED.into(),
                message: format!(
                    "body '{}': at least one face returned a missing, short or non-finite normal \
                     list; the body was stored without normals",
                    group.label
                ),
            },
            None,
        );
    }
    if triangles.is_empty() {
        return Ok(None);
    }
    if let Some(max) = limits.max_mesh_face_indices {
        let indices = triangles.len().saturating_mul(3);
        if indices > max {
            return Err(CadError::InvalidInput(format!(
                "STEP body '{}' has {indices} face corner indices, over the {max} face-index \
                 import limit",
                group.label
            )));
        }
    }
    if degenerate > 0 {
        import.note_partial(format!(
            "body '{}': {degenerate} degenerate triangle(s) were dropped",
            group.label
        ));
    }
    Ok(Some(Mesh {
        vertices,
        triangles,
        normals,
        face_sources: Vec::new(),
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    }))
}
pub(crate) fn index_to_u32(base: usize, index: usize, label: &str) -> CadResult<u32> {
    u32::try_from(base + index).map_err(|_| {
        CadError::InvalidInput(format!(
            "STEP body '{label}' exceeds the u32 mesh index range"
        ))
    })
}
/// Place one local body mesh in world coordinates.
pub(crate) fn place_mesh(mesh: &Mesh, matrix: &Affine, label: &str) -> CadResult<PlacedMesh> {
    let mut vertices = Vec::with_capacity(mesh.vertices.len());
    for vertex in &mesh.vertices {
        let point = placement::transform_point(matrix, [vertex.x, vertex.y, vertex.z]).ok_or_else(
            || {
                CadError::CorruptData(format!(
                    "body '{label}': the occurrence placement produced a non-finite vertex"
                ))
            },
        )?;
        vertices.push(Point3 {
            x: point[0],
            y: point[1],
            z: point[2],
        });
    }

    let mut normals_dropped = false;
    let normals = if mesh.normals.is_empty() {
        Vec::new()
    } else {
        match placement::normal_matrix(matrix) {
            Some(normal_matrix) => {
                let mut normals = Vec::with_capacity(mesh.normals.len());
                for normal in &mesh.normals {
                    let x = normal_matrix[0][0] * normal.x
                        + normal_matrix[0][1] * normal.y
                        + normal_matrix[0][2] * normal.z;
                    let y = normal_matrix[1][0] * normal.x
                        + normal_matrix[1][1] * normal.y
                        + normal_matrix[1][2] * normal.z;
                    let z = normal_matrix[2][0] * normal.x
                        + normal_matrix[2][1] * normal.y
                        + normal_matrix[2][2] * normal.z;
                    let length = (x * x + y * y + z * z).sqrt();
                    if !length.is_finite() || length == 0.0 {
                        normals_dropped = true;
                        break;
                    }
                    normals.push(Point3 {
                        x: x / length,
                        y: y / length,
                        z: z / length,
                    });
                }
                if normals_dropped {
                    Vec::new()
                } else {
                    normals
                }
            }
            None => {
                normals_dropped = true;
                Vec::new()
            }
        }
    };

    Ok(PlacedMesh {
        mesh: Mesh {
            vertices,
            triangles: mesh.triangles.clone(),
            normals,
            face_sources: Vec::new(),
            colors: Vec::new(),
            // Placement moves the geometry, not the surface parameterisation:
            // the source mesh's UV0 and texture carry over. STEP has neither
            // today, so this stays empty in practice.
            uvs: mesh.uvs.clone(),
            texture: mesh.texture.clone(),
            pbr: mesh.pbr.clone(),
        },
        normals_dropped,
    })
}
