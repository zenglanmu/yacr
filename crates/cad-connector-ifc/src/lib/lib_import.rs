#![allow(unused_imports, unused_macros)]
use super::*;

impl Importer for IfcImporter {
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
        // A direct caller can hand this adapter anything. IFC is distinguished
        // from AP203/AP214/AP242 by its FILE_SCHEMA record, so a missing IFC
        // schema is a corrupt/mismatched input, not an empty IFC file.
        let Some(declared_schema) = ifc_file_schema(&request.bytes) else {
            return Err(CadError::CorruptData(format!(
                "{NO_GEOMETRY_PRODUCTS}: the input has no ISO 10303-21 IFC FILE_SCHEMA record; \
                 it is not an IFC file"
            )));
        };

        let started = web_time::Instant::now();
        let identity = compute_identity(&request.bytes);
        progress.report(ImportProgress {
            phase: ImportPhase::Reading,
            entities_done: 0,
            entities_total: None,
            bytes: Some(request.bytes.len() as u64),
            message: None,
        });

        progress.report(ImportProgress::at(ImportPhase::Parsing, 0, None));
        let content: &[u8] = &request.bytes;
        let index = build_entity_index(content);
        let mut decoder = EntityDecoder::with_index(content, index).with_strict_reals();
        let units = resolve_units(&mut decoder);
        let mut void_index = void_index_from_content(content, &mut decoder);
        let _ = propagate_voids_to_parts(&mut void_index, content, &mut decoder);
        // One texture index per document. `build_texture_index` bails out on its
        // own keyword scan when the file holds no `IFCINDEXEDTRIANGLETEXTUREMAP`,
        // so a plain IFC pays only that scan and no texture work happens below.
        let texture_index = build_texture_index(content, &mut decoder);
        let mut textures = texture::TextureCache::default();
        let mut void_texture_fallbacks = 0usize;

        let mut jobs = Vec::<Job>::new();
        let mut styled_items = 0usize;
        let mut undecodable = 0usize;
        let mut orphan_openings = 0usize;
        let cutters: std::collections::BTreeSet<u32> =
            void_index.values().flatten().copied().collect();
        let mut scanner = EntityScanner::new(content);
        while let Some((id, type_name, start, end)) = scanner.next_entity() {
            if cancelled() {
                return Err(CadError::Cancelled);
            }
            if type_name.eq_ignore_ascii_case("IFCSTYLEDITEM") {
                styled_items += 1;
            }
            let record = content.get(start..end).unwrap_or(&[]);
            if !is_geometry_job(type_name, record) {
                continue;
            }
            match decoder.decode_at_with_id(id, start, end) {
                Ok(entity) => {
                    // Openings are cutters, not visible products: their solid is
                    // subtracted from the host and must not be inserted itself.
                    if entity
                        .ifc_type
                        .is_subtype_of(IfcType::IfcFeatureElementSubtraction)
                    {
                        // An opening that no `IfcRelVoidsElement` references has
                        // no host to cut; it is skipped (not a visible product)
                        // and reported, never drawn as a solid.
                        if !cutters.contains(&entity.id) {
                            orphan_openings += 1;
                        }
                        continue;
                    }
                    jobs.push(Job { entity });
                }
                Err(_) => undecodable += 1,
            }
        }

        if jobs.len() > request.limits.max_entities {
            return Err(CadError::InvalidInput(format!(
                "IFC has {} geometry-bearing product(s), over the {} entity import limit \
                 (declared schema: {declared_schema})",
                jobs.len(),
                request.limits.max_entities
            )));
        }
        if jobs.is_empty() {
            return Err(CadError::CorruptData(format!(
                "{NO_GEOMETRY_PRODUCTS}: the {declared_schema} file holds no drawable, \
                 geometry-bearing IFC product ({undecodable} geometry record(s) did not decode)"
            )));
        }

        let router = GeometryRouter::with_units(content, &mut decoder);
        if matches!(units, Units::Refused) || router.length_unit_refused() {
            return Err(CadError::Unsupported(format!(
                "{UNITS_REFUSED}: the IFC project declares a length-unit conversion factor that \
                 is not a positive finite number, so no metre scale is right for this file; it \
                 is refused rather than meshed at a guessed size"
            )));
        }

        let mut import = MeshImport::new(request, IFC_MESH_TYPE_KEY)?;
        record_units(&mut import, units);
        // ADR-0042 D7: a second pass reads identity/relations/property sets for
        // the products the geometry lane scheduled. The geometry path below is
        // unchanged; this pass only produces the BIM side tables.
        let product_ids: Vec<u32> = jobs.iter().map(|job| job.entity.id).collect();
        let length_scale = match units {
            Units::Canonical(scale) => Some(scale),
            Units::Refused | Units::Unknown => None,
        };
        let mut semantics = IfcSemantics::scan(content, &mut decoder, &product_ids, length_scale);
        import.set_bim_definitions(semantics.take_definitions())?;
        import.set_bim_relations(semantics.take_relations())?;
        semantics.record(&mut import);
        if styled_items > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_STYLE_NOT_IMPORTED.into(),
                    message: format!(
                        "the IFC file carries {styled_items} IfcStyledItem record(s); surface \
                         colours and materials are not imported, so geometry falls back to ByLayer"
                    ),
                },
                Some(format!(
                    "{styled_items} IFC style record(s) were not imported; colours fall back to \
                     ByLayer"
                )),
            );
        }
        if undecodable > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_ENTITY_UNDECODABLE.into(),
                    message: format!(
                        "{undecodable} geometry-bearing IFC record(s) could not be decoded and \
                         were not imported"
                    ),
                },
                Some(format!(
                    "{undecodable} geometry-bearing IFC record(s) could not be decoded"
                )),
            );
        }
        if orphan_openings > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_OPENING_WITHOUT_HOST.into(),
                    message: format!(
                        "{orphan_openings} IFC opening/voiding element(s) are referenced by no \
                         IfcRelVoidsElement and were not inserted; an opening has no visible \
                         geometry of its own"
                    ),
                },
                Some(format!(
                    "{orphan_openings} IFC opening(s) had no host to cut"
                )),
            );
        }

        let entity_total = jobs.len();
        progress.report(ImportProgress::at(
            ImportPhase::Parsing,
            0,
            Some(entity_total),
        ));

        let mut stats = Stats::default();
        for job in &jobs {
            if cancelled() {
                return Err(CadError::Cancelled);
            }
            let label = job.label();
            // The texture index is keyed by face set, so an element only knows it
            // is textured after walking its representation items. Only a
            // non-void host may take the textured router: upstream's void path
            // never passes a texture index because a CSG cut rebuilds vertices
            // and would orphan the UVs.
            let textured = !texture_index.is_empty()
                && texture::element_has_textured_face_set(&job.entity, &mut decoder, &|id| {
                    texture_index.contains_key(&id)
                });
            let has_openings = void_index.contains_key(&job.entity.id);
            // One (part, texture, uvs) tuple per part: a textured product keeps
            // its sub-meshes apart (each carries its own image), an untextured
            // one merges into a single entity exactly as before.
            let parts: Vec<(IfcMesh, Option<TextureAttachment>, Option<Vec<f32>>)> =
                if textured && !has_openings {
                    match router.process_element_with_submeshes_textured(
                        &job.entity,
                        &mut decoder,
                        &texture_index,
                    ) {
                        Ok(collection) => collection
                            .sub_meshes
                            .into_iter()
                            .map(|sub| (sub.mesh, sub.texture, sub.uvs))
                            .collect(),
                        Err(error) => {
                            let reason = error.to_string();
                            stats.note_failure(&label, reason.clone());
                            import.record(
                                Diagnostic {
                                    object: None,
                                    code: DIAG_ELEMENT_FAILED.into(),
                                    message: format!(
                                        "IFC product {label} could not be meshed and was not \
                                         imported: {reason}"
                                    ),
                                },
                                None,
                            );
                            continue;
                        }
                    }
                } else {
                    if textured {
                        // The element really carries a texture map but an opening
                        // cuts it, so it takes the void path and stays untextured.
                        void_texture_fallbacks += 1;
                    }
                    match router.process_element_with_voids_parts(
                        &job.entity,
                        &mut decoder,
                        &void_index,
                    ) {
                        Ok(parts) => parts.into_iter().map(|mesh| (mesh, None, None)).collect(),
                        Err(error) => {
                            let reason = error.to_string();
                            stats.note_failure(&label, reason.clone());
                            import.record(
                                Diagnostic {
                                    object: None,
                                    code: DIAG_ELEMENT_FAILED.into(),
                                    message: format!(
                                        "IFC product {label} could not be meshed and was not \
                                         imported: {reason}"
                                    ),
                                },
                                None,
                            );
                            continue;
                        }
                    }
                };

            if parts.iter().any(|(_, attachment, _)| attachment.is_some()) {
                // One entity per textured sub-mesh, so each mesh samples exactly
                // one image; a sub-mesh with no triangles contributes nothing.
                let mut emitted = 0usize;
                let mut entities = Vec::<cad_domain::EntityId>::new();
                for (part, attachment, uvs) in parts {
                    let Some(mut mesh) = element_mesh(
                        std::slice::from_ref(&part),
                        &label,
                        &request.limits,
                        &mut import,
                    )?
                    else {
                        continue;
                    };
                    if let Some(attachment) = attachment {
                        let key = textures.key_for(&attachment, &label, &mut import);
                        // The parameterisation is independent of the image: it is
                        // kept whenever it pairs with the vertices, so a missing
                        // image loses the texture, not the UVs.
                        match uvs
                            .as_deref()
                            .and_then(|uvs| texture::uvs_from_f32(uvs, mesh.vertices.len()))
                        {
                            Some(converted) => {
                                mesh.uvs = converted;
                                mesh.texture = key;
                            }
                            None => import.record(
                                Diagnostic {
                                    object: None,
                                    code: DIAG_UVS_DROPPED.into(),
                                    message: format!(
                                        "IFC product {label}: the texture coordinates did not pair \
                                         one-to-one with its {} vertex/vertices, so the UV set and \
                                         the texture reference were dropped; the mesh is stored \
                                         untextured",
                                        mesh.vertices.len()
                                    ),
                                },
                                Some(
                                    "an IFC product's texture coordinates did not match its vertex \
                                     count"
                                        .to_string(),
                                ),
                            ),
                        }
                    }
                    let object = import.reserve_object()?;
                    let entity = import.push_mesh(object, mesh, EntityColor::ByLayer)?;
                    entities.push(entity);
                    emitted += 1;
                    progress.report(ImportProgress::at(
                        ImportPhase::Entities,
                        import.entity_count(),
                        Some(entity_total),
                    ));
                }
                if emitted == 0 {
                    stats.empty += 1;
                    import.record(
                        Diagnostic {
                            object: None,
                            code: DIAG_ELEMENT_EMPTY.into(),
                            message: format!(
                                "IFC product {label} produced no triangle; a curve/axis-only \
                                 representation is not drawable mesh geometry"
                            ),
                        },
                        None,
                    );
                } else if let Some(bim) = semantics.element(job.entity.id) {
                    // Every geometry row of one IFC product shares the same BIM
                    // block: the logical component is `bim.source`, and a split
                    // into several sub-meshes never creates a second component.
                    for entity in entities {
                        import.set_entity_bim(entity, bim.clone())?;
                    }
                }
                continue;
            }

            let merged: Vec<IfcMesh> = parts.into_iter().map(|(mesh, _, _)| mesh).collect();
            let Some(mesh) = element_mesh(&merged, &label, &request.limits, &mut import)? else {
                stats.empty += 1;
                import.record(
                    Diagnostic {
                        object: None,
                        code: DIAG_ELEMENT_EMPTY.into(),
                        message: format!(
                            "IFC product {label} produced no triangle; a curve/axis-only \
                             representation is not drawable mesh geometry"
                        ),
                    },
                    None,
                );
                continue;
            };
            let object = import.reserve_object()?;
            let entity = import.push_mesh(object, mesh, EntityColor::ByLayer)?;
            if let Some(bim) = semantics.element(job.entity.id) {
                import.set_entity_bim(entity, bim.clone())?;
            }
            progress.report(ImportProgress::at(
                ImportPhase::Entities,
                import.entity_count(),
                Some(entity_total),
            ));
        }

        drain_router_diagnostics(&router, &mut import);

        if void_texture_fallbacks > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_TEXTURED_VOID_FALLBACK.into(),
                    message: format!(
                        "{void_texture_fallbacks} textured IFC product(s) are hosts of an \
                         IfcRelVoidsElement opening. ifc-lite subtracts the opening by rebuilding \
                         vertices, which would orphan the texture coordinates, so those products \
                         are cut on the void path and stored without a texture"
                    ),
                },
                Some(format!(
                    "{void_texture_fallbacks} textured IFC product(s) are cut by an opening and \
                     could not keep their texture"
                )),
            );
        }

        if import.entity_count() == 0 {
            let first = stats
                .first_failure
                .as_deref()
                .unwrap_or("no product produced a triangle");
            return Err(CadError::Unsupported(format!(
                "{ALL_ELEMENTS_FAILED}: none of the {entity_total} geometry-bearing IFC \
                 product(s) produced a drawable triangle ({} failed, {} empty; first: {first})",
                stats.failed, stats.empty
            )));
        }
        if stats.failed > 0 || stats.empty > 0 {
            let reason = format!(
                "{} of {entity_total} IFC product(s) contributed no drawable mesh ({} failed, \
                 {} empty)",
                stats.failed + stats.empty,
                stats.failed,
                stats.empty
            );
            import.note_partial(reason);
        }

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
            units: unit_context(units),
            report,
            // IFC has no Tianzheng records and no CAD external references.
            constraint_rows: Vec::new(),
            vendor_records: Vec::new(),
        })
    }
}
