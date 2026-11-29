#![allow(unused_imports, unused_macros)]
use super::*;

/// Every model-space mesh the writer projects, with everything else reported.
pub(crate) fn collect_meshes(
    job: &ExportJob<'_>,
    factor: f64,
    drops: &mut Vec<DropRecord>,
    attributes: &mut AttributeLoss,
) -> CadResult<Vec<CollectedMesh>> {
    let mut meshes = Vec::new();
    let mut triangles = 0usize;
    for entity in job.database.entities() {
        let object = entity.object.id;
        let type_key = entity.object.type_key.clone();
        if entity.space != SpaceId::Model {
            let message = format!(
                "entity #{} is outside model space ({:?}); the IFC writer projects model \
                 space only",
                object.0, entity.space
            );
            drops.push(DropRecord {
                object: Some(object),
                type_key: Some(type_key),
                code: SPACE_NOT_EXPORTED,
                message,
            });
            continue;
        }
        let mesh = match &entity.geometry {
            SemanticGeometry::Mesh(mesh) => mesh,
            // A 3D body's derived display mesh is the drawable geometry; the
            // exact B-rep is not written (and the report says so when the cache
            // is empty).
            SemanticGeometry::Body3d(body) => {
                if body.display.mesh.triangles.is_empty() {
                    // A body with stored edges and no triangles is a wire body.
                    // IFC has no edge channel here, so nothing of it can be
                    // written: one drop with its real segment count, never
                    // written-geometry edge loss.
                    if !body.display.edges.is_empty() {
                        let segments = count_edge_segments(&body.display.edges);
                        let message = format!(
                            "entity #{} ({}) carries {segments} stored display edge segment(s) \
                             and no triangles; this format has no edge channel, so the wire body \
                             was not written",
                            object.0, type_key
                        );
                        drops.push(DropRecord {
                            object: Some(object),
                            type_key: Some(type_key),
                            code: WIRE_BODY_NOT_WRITTEN,
                            message,
                        });
                        continue;
                    }
                } else if !body.display.edges.is_empty() {
                    // The face set is written; the stored edge set is not.
                    attributes.stored_edges.push(StoredEdgeLoss {
                        object,
                        type_key: type_key.clone(),
                        polylines: body.display.edges.len(),
                        segments: count_edge_segments(&body.display.edges),
                    });
                }
                &body.display.mesh
            }
            _ => {
                let message = format!(
                    "entity #{} ({}) is not mesh geometry; the IFC writer writes meshes as \
                     IfcTriangulatedFaceSet only",
                    object.0, type_key
                );
                drops.push(DropRecord {
                    object: Some(object),
                    type_key: Some(type_key),
                    code: UNSUPPORTED_GEOMETRY,
                    message,
                });
                continue;
            }
        };
        if mesh.triangles.is_empty() {
            let message = format!(
                "entity #{} ({}) has no triangle; an empty mesh has no IfcTriangulatedFaceSet \
                 to write",
                object.0, type_key
            );
            drops.push(DropRecord {
                object: Some(object),
                type_key: Some(type_key),
                code: EMPTY_MESH,
                message,
            });
            continue;
        }
        // The geometry is written; these attributes are not. Each is reported
        // once by kind, and only when a source entity actually carries it.
        if !mesh.colors.is_empty() {
            attributes.colours += 1;
        }
        if !mesh.normals.is_empty() {
            attributes.normals += 1;
        }
        if carries_layer_attributes(entity, job.database) {
            attributes.layers += 1;
        }
        if let Some(key) = mesh.texture.as_deref() {
            attributes.textures.push(TextureLoss {
                object,
                type_key: type_key.clone(),
                key: key.to_string(),
            });
        }
        meshes.push(CollectedMesh {
            object,
            entity: entity.id,
            type_key,
            positions: mesh
                .vertices
                .iter()
                .map(|point| [point.x * factor, point.y * factor, point.z * factor])
                .collect(),
            triangles: mesh.triangles.clone(),
        });
        triangles = triangles.saturating_add(mesh.triangles.len());
        if meshes.len() > job.limits.max_output_entities {
            return Err(CadError::Unsupported(format!(
                "{ENTITY_LIMIT}: the source has more than {} mesh entities, over the export \
                 limit",
                job.limits.max_output_entities
            )));
        }
        if triangles > job.limits.max_output_triangles {
            return Err(CadError::Unsupported(format!(
                "{TRIANGLE_LIMIT}: the source has more than {} triangles, over the export limit",
                job.limits.max_output_triangles
            )));
        }
    }
    Ok(meshes)
}
/// One export plan plus what the compatibility report needs about it.
pub(crate) struct PlannedExport {
    /// The skeleton the plan is executed against.
    pub(crate) skeleton_bytes: Vec<u8>,
    pub(crate) plan: ExportPlan,
    /// The GlobalId of each collected mesh, in mesh order.
    pub(crate) element_ids: Vec<GlobalId>,
    /// BIM-side conversion entries (`export.ifc.bim.*`); empty without BIM.
    pub(crate) bim_entries: Vec<CompatEntry>,
    /// Whether this plan wrote BIM semantics (storeys and friends).
    pub(crate) bim: bool,
}
/// The project / site / building GlobalIds and the skeleton bytes.
///
/// Shared by the plain and the BIM plan so both write the same spatial root
/// (the BIM path only adds storeys and semantics under it).
pub(crate) fn skeleton_roots() -> CadResult<([GlobalId; 3], Vec<u8>)> {
    let gids = [
        stable_global_id("yacr/project", 0),
        stable_global_id("yacr/site", 0),
        stable_global_id("yacr/building", 0),
    ];
    let mut ids = BTreeSet::new();
    for id in gids {
        if !ids.insert(id.0) {
            return Err(CadError::Invariant(
                "IFC skeleton GlobalIds collided".into(),
            ));
        }
    }

    let source = Skeleton::new(
        SkeletonRoot::new(gids[0]).with_name("yacr project"),
        SkeletonRoot::new(gids[1]).with_name("yacr site"),
        SkeletonRoot::new(gids[2]).with_name("yacr building"),
    )
    .with_file_name("export.ifc");
    let skeleton_bytes = skeleton(&source)
        .map_err(|reason| CadError::Unsupported(format!("{SKELETON_FAILED}: {reason}")))?;
    Ok((gids, skeleton_bytes))
}
/// The original plan: every mesh as an `IfcBuildingElementProxy` in the
/// building, with no BIM semantics (byte-for-byte what this writer always
/// produced, ADR-0042 D10).
pub(crate) fn plain_plan(meshes: &[CollectedMesh]) -> CadResult<PlannedExport> {
    let (gids, skeleton_bytes) = skeleton_roots()?;
    let building = gids[2];
    let mut ids = BTreeSet::new();
    for id in gids {
        ids.insert(id.0);
    }

    let container = ObjectRef::Guid(building.encode());
    let mut dispositions = Vec::with_capacity(meshes.len());
    let mut element_ids = Vec::with_capacity(meshes.len());
    for mesh in meshes {
        let global_id = mesh_global_id(mesh.object);
        if !ids.insert(global_id.0) {
            return Err(CadError::Invariant(format!(
                "IFC export GlobalId collision for object #{}",
                mesh.object.0
            )));
        }
        let mut object = NewObject::new(
            global_id,
            IfcClass::BuildingElementProxy,
            NewPlacement::new(IDENTITY),
        )
        .with_container(container.clone())
        .with_representation(Representation::Mesh(TriangleMesh::new(
            mesh.positions.clone(),
            mesh.triangles.clone(),
        )));
        if !mesh.type_key.trim().is_empty() {
            object = object.with_name(mesh.type_key.clone());
        } else {
            object = object.with_tag(format!("object:{}", mesh.object.0));
        }
        dispositions.push((
            ObjectRef::Guid(global_id.encode()),
            Disposition::Add(Box::new(object)),
        ));
        element_ids.push(global_id);
    }

    let plan =
        ExportPlan::new(dispositions).with_context(PlanContext::new().with_file_name("export.ifc"));
    Ok(PlannedExport {
        skeleton_bytes,
        plan,
        element_ids,
        bim_entries: Vec::new(),
        bim: false,
    })
}
/// The compatibility report for one export.
pub(crate) fn compat_report(
    exact: usize,
    drops: &[DropRecord],
    attributes: &AttributeLoss,
    bim_entries: &[CompatEntry],
    bytes: usize,
) -> CompatReport {
    let mut entries = Vec::with_capacity(drops.len() + 3 + bim_entries.len());
    let mut reasons: Vec<String> = Vec::new();
    for drop in drops {
        entries.push(CompatEntry {
            connector: "ifc",
            direction: ReportDirection::Export,
            level: FidelityLevel::L1,
            object: drop.object,
            type_key: drop.type_key.clone(),
            // Every drop is a named loss: the entity is not in the output.
            status: SupportStatus::Unsupported,
            code: drop.code.to_string(),
            message: drop.message.clone(),
        });
        if !reasons.contains(&drop.message) {
            reasons.push(drop.message.clone());
        }
    }
    // An entity the file does not contain at all is already reported as a drop,
    // so a texture on it must not be reported a second time.
    let dropped_objects: BTreeSet<ObjectId> = drops.iter().filter_map(|drop| drop.object).collect();
    let attribute_entries = attributes.entries(&dropped_objects);
    reasons.extend(attribute_entries.iter().map(|entry| entry.message.clone()));
    // Each attribute entry is one conversion (one per attribute kind actually
    // lost, or one per textured mesh), matching the `Partial` entries above.
    let mut converted = attribute_entries.len();
    entries.extend(attribute_entries);
    // BIM-side losses are conversions too: the geometry is written, a storey,
    // type, property set or GlobalId could not be. Empty without BIM.
    converted += bim_entries.len();
    reasons.extend(bim_entries.iter().map(|entry| entry.message.clone()));
    entries.extend_from_slice(bim_entries);
    CompatReport {
        connector: "ifc",
        direction: ReportDirection::Export,
        level: FidelityLevel::L1,
        counts: CompatCounts {
            exact,
            converted,
            dropped: drops.len(),
            bytes,
        },
        entries,
        capabilities: Vec::new(),
        completeness: if !drops.is_empty() {
            Completeness::Missing(reasons)
        } else if !reasons.is_empty() {
            // Some geometry was written but an attribute on it was not: the
            // report is partial, never a clean `Complete`.
            Completeness::Partial(reasons)
        } else {
            Completeness::Complete
        },
    }
}
/// A deterministic `GlobalId` for one role and index: no clock, no RNG.
///
/// FNV-1a over the role tag and the 128-bit index. The same database therefore
/// always produces the same GlobalIds and byte-identical output.
pub(crate) fn stable_global_id(role: &str, index: u128) -> GlobalId {
    const OFFSET: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    const PRIME: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;
    let mut hash = OFFSET;
    for byte in role.as_bytes().iter().chain(&[0xff]) {
        hash ^= u128::from(*byte);
        hash = hash.wrapping_mul(PRIME);
    }
    let mut remaining = index;
    for _ in 0..16 {
        hash ^= remaining & 0xff;
        hash = hash.wrapping_mul(PRIME);
        remaining >>= 8;
    }
    GlobalId(hash)
}
/// The GlobalId of one exported mesh entity.
pub(crate) fn mesh_global_id(object: ObjectId) -> GlobalId {
    stable_global_id("yacr/mesh", object.0)
}
