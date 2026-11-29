#![allow(unused_imports, unused_macros)]
use super::*;

/// Stable diagnostic code: an n-gon was fan-triangulated.
pub const DIAG_NGON_FAN: &str = "import.obj.ngon_fan_triangulated";
/// Stable diagnostic code: a degenerate triangle was dropped.
pub const DIAG_DEGENERATE_TRIANGLE: &str = "import.obj.degenerate_triangle";
/// Stable diagnostic code: a referenced material library could not be loaded.
pub const DIAG_MTL_NOT_LOADED: &str = "import.obj.mtl_not_loaded";
/// Stable diagnostic code: the file declares texture coordinates and/or a
/// material library, but no texture is imported (the MTL bytes are unavailable).
pub const DIAG_TEXTURE_NOT_IMPORTED: &str = "import.obj.texture_not_imported";
/// Stable diagnostic code: an object produced no usable triangles.
pub const DIAG_EMPTY_OBJECT: &str = "import.obj.empty_object";
/// The OBJ entity `type_key` reported in capabilities and stored rows.
pub const OBJ_MESH_TYPE_KEY: &str = "WavefrontObjMesh";
/// The Wavefront OBJ importer.
#[derive(Default)]
pub struct ObjImporter;
impl ObjImporter {
    pub fn new() -> Self {
        Self
    }
}
/// One object/material group: models split by a mid-object `usemtl` share a
/// name but carry different material ids, so the material is part of the key.
pub(crate) struct Group {
    object: cad_domain::ObjectId,
    name: String,
    material: Option<usize>,
    mesh: Mesh,
}
impl Importer for ObjImporter {
    fn import(
        &self,
        request: &ImportRequest,
        cancelled: &dyn Fn() -> bool,
    ) -> CadResult<ImportedDrawing> {
        self.import_with_progress(request, cancelled, &NoopProgress)
    }

    fn import_with_progress(
        &self,
        request: &ImportRequest,
        cancelled: &dyn Fn() -> bool,
        progress: &dyn ImportProgressSink,
    ) -> CadResult<ImportedDrawing> {
        if cancelled() {
            return Err(CadError::Cancelled);
        }
        if request.bytes.len() > request.limits.max_file_bytes {
            return Err(CadError::InvalidInput(format!(
                "file is {} bytes, over the {} byte import limit",
                request.bytes.len(),
                request.limits.max_file_bytes
            )));
        }

        let started = web_time::Instant::now();
        let identity = compute_identity(&request.bytes);
        progress.report(ImportProgress {
            phase: ImportPhase::Reading,
            entities_done: 0,
            entities_total: None,
            bytes: Some(request.bytes.len() as u64),
            message: None,
        });

        // `triangulate` is required: it guarantees every `indices` triple is a
        // triangle. `single_index` keeps positions/normals/colours aligned by
        // one index, which is the shape `cad_domain::Mesh` consumes. `tobj`
        // empties `face_arities` when triangulating, so n-gons are detected from
        // the raw text (`count_ngon_faces`) instead.
        let options = LoadOptions {
            single_index: true,
            triangulate: true,
            ..Default::default()
        };
        let (models, materials) = tobj::load_obj_buf(
            &mut Cursor::new(request.bytes.as_ref()),
            &options,
            // Bytes-only import: there is no file source for `mtllib`.
            |_| Err(tobj::LoadError::OpenFileFailed),
        )
        .map_err(|error| CadError::CorruptData(format!("Wavefront OBJ parse failed: {error}")))?;
        if cancelled() {
            return Err(CadError::Cancelled);
        }
        if models.len() > request.limits.max_entities {
            return Err(CadError::InvalidInput(format!(
                "OBJ has {} object/model group(s), over the {} entity import limit",
                models.len(),
                request.limits.max_entities
            )));
        }

        let mut import = MeshImport::new(request, OBJ_MESH_TYPE_KEY)?;
        let materials = match materials {
            Ok(materials) => materials,
            Err(_) => {
                import.record(
                    Diagnostic {
                        object: None,
                        code: DIAG_MTL_NOT_LOADED.into(),
                        message: "the OBJ references a material library, but this bytes-only \
                                  import has no file source for it; material colours were not \
                                  applied"
                            .into(),
                    },
                    Some(
                        "a referenced OBJ material library was not loaded; colours fall back to \
                         ByLayer"
                            .to_string(),
                    ),
                );
                Vec::new()
            }
        };

        // ADR-0038 D6: OBJ texture coordinates and their material library are not
        // imported — the MTL (and therefore the image) bytes are not part of the
        // import bytes. Name that loss once for the whole document instead of
        // dropping `tobj`'s `texcoords` silently; the mesh keeps no UVs because
        // there is no texture to sample.
        if declares_texture_data(&request.bytes) {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_TEXTURE_NOT_IMPORTED.into(),
                    message: "the OBJ declares texture coordinates and/or a material library, but \
                              texture coordinates and materials are not imported because the MTL \
                              is not available as bytes; no base-colour texture or UVs were \
                              stored"
                        .into(),
                },
                Some(
                    "OBJ texture coordinates/materials were not imported; the MTL bytes are \
                     unavailable to a bytes-only import"
                        .to_string(),
                ),
            );
        }

        let ngons = count_ngon_faces(&request.bytes);
        if ngons > 0 {
            let message = format!(
                "{ngons} face(s) with more than 3 vertices were fan-triangulated by the OBJ \
                 reader; concave n-gons may be incorrect"
            );
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_NGON_FAN.into(),
                    message: message.clone(),
                },
                Some(message),
            );
        }

        progress.report(ImportProgress::at(
            ImportPhase::Parsing,
            0,
            Some(models.len()),
        ));

        let mut groups: Vec<Group> = Vec::new();
        for model in &models {
            if cancelled() {
                return Err(CadError::Cancelled);
            }
            let Some(mesh) = build_mesh(model, &request.limits, &mut import)? else {
                import.record(
                    Diagnostic {
                        object: None,
                        code: DIAG_EMPTY_OBJECT.into(),
                        message: format!(
                            "object '{}' contained no valid triangles and was not imported",
                            model.name
                        ),
                    },
                    Some("at least one object contained no valid triangles".to_string()),
                );
                continue;
            };
            let material = model.mesh.material_id;
            if let Some(group) = groups
                .iter_mut()
                .find(|group| group.name == model.name && group.material == material)
            {
                merge_mesh(&mut group.mesh, mesh);
            } else {
                let object = import.reserve_object()?;
                groups.push(Group {
                    object,
                    name: model.name.clone(),
                    material,
                    mesh,
                });
            }
        }

        // Grouping has to see every model before an entity can be inserted, so
        // the entity phase advances once, with the real inserted total.
        let entity_total = groups.len();
        for group in groups {
            check_mesh_limits(&group.name, group.mesh.triangles.len(), &request.limits)?;
            let color = material_color(group.material, &materials);
            import.push_mesh(group.object, group.mesh, color)?;
        }

        if import.entity_count() == 0 {
            return Err(CadError::InvalidInput(
                "OBJ file produced no drawable mesh geometry".into(),
            ));
        }

        progress.report(ImportProgress::at(
            ImportPhase::Entities,
            import.entity_count(),
            Some(entity_total),
        ));
        progress.report(ImportProgress::at(
            ImportPhase::Finishing,
            import.entity_count(),
            Some(entity_total),
        ));

        let outcome = import.finish()?;
        let report = ImportReport {
            identity,
            capabilities: outcome.capabilities,
            completeness: outcome.completeness,
            diagnostics: outcome.diagnostics,
            connector: None,
            parse_ms: Some(started.elapsed().as_secs_f64() * 1000.0),
            object_xdata: Vec::new(),
        };

        Ok(ImportedDrawing {
            database: outcome.database,
            // OBJ is unitless: never assume millimetres.
            units: UnitContext::drawing_units(),
            report,
            constraint_rows: Vec::new(),
            vendor_records: Vec::new(),
        })
    }
}
/// Build one `tobj` model's neutral mesh.
///
/// `tobj` has already fan-triangulated, so every `indices` triple is a face.
/// Returning `Ok(None)` means nothing survived validation.
pub(crate) fn build_mesh(
    model: &Model,
    limits: &ImportLimits,
    import: &mut MeshImport,
) -> CadResult<Option<Mesh>> {
    let raw = &model.mesh;
    if !raw.indices.len().is_multiple_of(3) {
        return Err(CadError::CorruptData(format!(
            "OBJ object '{}' has {} corner indices, not a multiple of 3",
            model.name,
            raw.indices.len()
        )));
    }
    if !raw.positions.len().is_multiple_of(3) {
        return Err(CadError::CorruptData(format!(
            "OBJ object '{}' has {} position component(s), not a multiple of 3",
            model.name,
            raw.positions.len()
        )));
    }
    let vertex_count = raw.positions.len() / 3;
    let triangles_total = raw.indices.len() / 3;
    check_mesh_limits(&model.name, triangles_total, limits)?;

    let mut vertices = Vec::with_capacity(vertex_count);
    let mut non_finite = 0usize;
    for chunk in raw.positions.as_chunks::<3>().0 {
        let point = Point3 {
            x: chunk[0] as f64,
            y: chunk[1] as f64,
            z: chunk[2] as f64,
        };
        if !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite() {
            non_finite += 1;
        }
        vertices.push(point);
    }
    // A non-finite coordinate cannot be "fixed" without inventing geometry.
    if non_finite > 0 {
        return Err(CadError::CorruptData(format!(
            "OBJ object '{}' has {non_finite} non-finite vertex coordinate(s)",
            model.name
        )));
    }

    let mut triangles = Vec::with_capacity(triangles_total);
    let mut degenerate = 0usize;
    for corner in raw.indices.as_chunks::<3>().0 {
        push_triangle(
            [corner[0], corner[1], corner[2]],
            &vertices,
            &mut triangles,
            &mut degenerate,
            &model.name,
        )?;
    }
    if degenerate > 0 {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_DEGENERATE_TRIANGLE.into(),
                message: format!(
                    "object '{}': {degenerate} degenerate triangle(s) (repeated vertex or zero area) were dropped",
                    model.name
                ),
            },
            Some(format!(
                "object '{}': {degenerate} degenerate triangle(s) were dropped",
                model.name
            )),
        );
    }
    if triangles.is_empty() {
        return Ok(None);
    }

    Ok(Some(Mesh {
        vertices,
        triangles,
        // Empty means "no normals"; a partial list would be ambiguous and
        // consumers index it by vertex, so it is dropped as a whole.
        normals: map_normals(raw, vertex_count),
        face_sources: Vec::new(),
        colors: map_colors(raw, vertex_count),
        // ADR-0038 D6: `tobj`'s `texcoords` are deliberately not mapped — the
        // image bytes live in an MTL this importer cannot read, so UVs could not
        // be sampled. The loss is reported per document instead.
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    }))
}
pub(crate) fn check_mesh_limits(
    name: &str,
    triangles: usize,
    limits: &ImportLimits,
) -> CadResult<()> {
    if let Some(max) = limits.max_mesh_faces {
        if triangles > max {
            return Err(CadError::InvalidInput(format!(
                "OBJ object '{name}' has {triangles} triangle(s), over the {max} face import limit"
            )));
        }
    }
    let indices = triangles.saturating_mul(3);
    if let Some(max) = limits.max_mesh_face_indices {
        if indices > max {
            return Err(CadError::InvalidInput(format!(
                "OBJ object '{name}' has {indices} face corner indices, over the {max} face-index import limit"
            )));
        }
    }
    Ok(())
}
/// Reject a triangle that would violate `cad-db`'s mesh invariants.
pub(crate) fn push_triangle(
    triangle: [u32; 3],
    vertices: &[Point3],
    triangles: &mut Vec<[u32; 3]>,
    degenerate: &mut usize,
    object_name: &str,
) -> CadResult<()> {
    let count = vertices.len() as u32;
    if triangle.iter().any(|i| *i >= count) {
        return Err(CadError::CorruptData(format!(
            "OBJ object '{object_name}' face references a vertex outside the {count}-vertex mesh"
        )));
    }
    if triangle[0] == triangle[1] || triangle[1] == triangle[2] || triangle[0] == triangle[2] {
        *degenerate += 1;
        return Ok(());
    }
    if is_zero_area(triangle, vertices) {
        *degenerate += 1;
        return Ok(());
    }
    triangles.push(triangle);
    Ok(())
}
pub(crate) fn is_zero_area(triangle: [u32; 3], vertices: &[Point3]) -> bool {
    let p0 = vertices[triangle[0] as usize];
    let p1 = vertices[triangle[1] as usize];
    let p2 = vertices[triangle[2] as usize];
    let ux = p1.x - p0.x;
    let uy = p1.y - p0.y;
    let uz = p1.z - p0.z;
    let vx = p2.x - p0.x;
    let vy = p2.y - p0.y;
    let vz = p2.z - p0.z;
    let cx = uy * vz - uz * vy;
    let cy = uz * vx - ux * vz;
    let cz = ux * vy - uy * vx;
    cx == 0.0 && cy == 0.0 && cz == 0.0
}
