#![allow(unused_imports, unused_macros)]
use super::*;

/// The `BodyDisplay` completeness reason every preview body carries.
pub(crate) const PREVIEW_BODY_REASON: &str =
    "import.skp.preview_geometry: SketchUp supplies display geometry only, no exact B-rep";
/// The `BodyExact::Unavailable` reason of a preview body that carries a mesh.
pub(crate) const PREVIEW_EXACT_REASON: &str = "the SketchUp source supplied display geometry only";
/// The `BodyExact::Unavailable` reason of a wire-only preview body.
pub(crate) const PREVIEW_WIRE_EXACT_REASON: &str = "the SketchUp source supplied edges only";
/// Stable refusal code: the fixed header is missing or truncated, so the file
/// never was a SketchUp model.
pub const NOT_A_SKETCHUP_FILE: &str = "import.skp.not_a_sketchup_file";
/// Stable refusal code: `skpwright` could not read a file whose header matched.
pub const PARSE_FAILED: &str = "import.skp.parse_failed";
/// Stable refusal code: the file reads but its release is outside every
/// container the reader models.
pub const VERSION_UNSUPPORTED: &str = "import.skp.version_unsupported";
/// Stable refusal code: nothing visible has face geometry or edges.
pub const NO_GEOMETRY: &str = "import.skp.no_geometry";
/// Stable refusal code: a caller limit (`max_file_bytes`, `max_entities`,
/// `max_mesh_faces`, `max_mesh_face_indices`, `max_mesh_edges`) was exceeded.
pub const LIMITS_EXCEEDED: &str = "import.skp.limits_exceeded";
/// Informational code: coordinates and translations are metres, `+Z` up.
pub const DIAG_UNITS_METRES: &str = "import.skp.units_metres";
/// Informational code: the file's release, container and model identity.
pub const DIAG_VERSION: &str = "import.skp.version";
/// Informational code: what the scene walk saw (runs, nodes, faces, edges).
pub const DIAG_DOCUMENT: &str = "import.skp.document";
/// Informational code: tags are flattened onto layer `0` (visibility honoured).
pub const DIAG_LAYERS_FLATTENED: &str = "import.skp.layers_flattened";
/// Informational code: what WYSIWYG pruning removed.
pub const DIAG_HIDDEN_PRUNED: &str = "import.skp.hidden_pruned";
/// Partial code: a textured material group still falls back to its average colour
/// (no usable image, so no texture could be attached).
pub const DIAG_TEXTURES_NOT_SAMPLED: &str = "import.skp.textures_not_sampled";
/// Partial code: a textured material references an image file outside the model,
/// whose bytes are not in the `.skp`.
pub const DIAG_TEXTURE_UNAVAILABLE: &str = "import.skp.texture_unavailable";
/// Partial code: a textured face has no §4v UV transform (or no applied size), so
/// its group stays untextured.
pub const DIAG_UV_UNAVAILABLE: &str = "import.skp.uv_unavailable";
/// Informational code: back-face textures are not imported (the front side is).
pub const DIAG_BACK_TEXTURE_NOT_IMPORTED: &str = "import.skp.back_texture_not_imported";
/// Partial code: faces whose rings could not be triangulated were dropped.
pub const DIAG_FACES_DROPPED: &str = "import.skp.faces_dropped";
/// Partial code: the release is read by container equivalence only.
pub const DIAG_VERSION_UNVERIFIED: &str = "import.skp.version_unverified";
/// Always-partial code: this is preview triangle/edge display geometry, not CAD
/// semantics (no exact B-rep, no measurement source).
pub const DIAG_PREVIEW_GEOMETRY: &str = "import.skp.preview_geometry";
/// Informational code: the file's visible geometry is edges only, imported as
/// `Partial` wire bodies (ADR-0049).
pub const DIAG_EDGES_ONLY: &str = "import.skp.edges_only";
/// Informational code: which edge record flags/semantics are not modelled
/// (soft/hidden pruning, smooth smoothing, per-edge material on face boundaries,
/// layer colour). Emitted only when at least one record actually carried such a
/// flag, not merely because records exist.
pub const DIAG_EDGE_FLAGS_NOT_MODELED: &str = "import.skp.edge_flags_not_modeled";
/// Informational code: curve edges are stored as their chord.
pub const DIAG_EDGE_CURVES_FLATTENED: &str = "import.skp.edge_curves_flattened";
/// Informational code: material groups that kept the mesh carrier because a
/// face-ring segment had no `MeshEdge` record.
pub const DIAG_GROUPS_WITHOUT_EDGE_RECORDS: &str = "import.skp.groups_without_edge_records";
/// Partial code: a face group had a complete `MeshEdge` record set but every
/// boundary record was pruned (hidden/soft/invisible tag), so the group fell
/// back to the plain mesh carrier instead of an edge-less body (ADR-0049 D3).
pub const DIAG_EDGES_HIDDEN_FALLBACK: &str = "import.skp.edges_hidden_fallback";
/// Informational code: stored visible display edges are a narrow MEASURE source.
///
/// Endpoint and midpoint snap only, on the stored edges; no face, triangle,
/// center, quadrant or intersection snap and no area/volume.
pub const DIAG_MEASURE_EDGES_PARTIAL: &str = "import.skp.measure_edges_partial";
/// Entity type key every inserted face/material group carries (mesh or body).
pub const SKP_MESH_TYPE_KEY: &str = "SkpPreviewMesh";
/// Entity type key every standalone wire body carries.
pub const SKP_EDGE_TYPE_KEY: &str = "SkpPreviewEdges";
/// SketchUp `.skp` preview importer.
#[derive(Debug, Default, Clone, Copy)]
pub struct SkpImporter;
impl SkpImporter {
    pub fn new() -> Self {
        SkpImporter
    }
}
impl Importer for SkpImporter {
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
        let length = request.bytes.len();
        if length > request.limits.max_file_bytes {
            return Err(CadError::InvalidInput(format!(
                "{LIMITS_EXCEEDED}: {} bytes over the {} byte budget",
                length, request.limits.max_file_bytes
            )));
        }

        let started = web_time::Instant::now();
        let identity = compute_identity(&request.bytes);
        progress.report(ImportProgress {
            phase: ImportPhase::Reading,
            entities_done: 0,
            entities_total: None,
            bytes: Some(length as u64),
            message: None,
        });
        progress.report(ImportProgress::at(ImportPhase::Parsing, 0, None));

        let (version, _) = skpwright::header_info(&request.bytes).ok_or_else(|| {
            CadError::CorruptData(format!(
                "{NOT_A_SKETCHUP_FILE}: the fixed header is missing or truncated"
            ))
        })?;
        let model = skpwright::Model::parse(&request.bytes).map_err(|error| {
            CadError::CorruptData(format!("{PARSE_FAILED}: {}: {error}", version))
        })?;
        if cancelled() {
            return Err(CadError::Cancelled);
        }

        let ceiling = ceiling_for(&model.version, model.container);
        if ceiling == SupportStatus::Unsupported {
            return Err(CadError::Unsupported(format!(
                "{VERSION_UNSUPPORTED}: release {} ({:?} container) is outside the containers \
                 skpwright models",
                model.version, model.container
            )));
        }

        let mut import = MeshImport::new(request, SKP_MESH_TYPE_KEY)?;
        import.declare_edge_snap_measure(true);
        let scene = read_scene(&model, &request.limits, cancelled, &mut import)?;
        let stats = &scene.stats;
        if scene.placed.is_empty() && scene.edges.is_empty() {
            return Err(CadError::Unsupported(format!(
                "{NO_GEOMETRY}: release {}, {} placed run(s), {} face(s) emitted, {} edge \
                 record(s) with {} stored segment(s), {} face(s) dropped as untriangulable",
                model.version,
                stats.placed_runs,
                stats.faces_emitted,
                stats.edges.records,
                stats.edges.emitted,
                stats.faces_untriangulable + stats.faces_malformed
            )));
        }
        if scene.entity_count() > request.limits.max_entities {
            return Err(CadError::InvalidInput(format!(
                "{LIMITS_EXCEEDED}: {} entities over the {} entity budget",
                scene.entity_count(),
                request.limits.max_entities
            )));
        }

        let entity_total = scene.entity_count();
        progress.report(ImportProgress::at(
            ImportPhase::Entities,
            0,
            Some(entity_total),
        ));
        record_version(&mut import, &model);
        // The walk is complete: nothing below needs the parsed source again.
        // Dropping it before the database/representation work releases the
        // reader's trees (hundreds of MiB on a large site model) instead of
        // holding them across insertion and publication.
        let version = model.version.clone();
        drop(model);
        record_document(&mut import, stats);
        record_edges(&mut import, stats);
        record_losses(&mut import, stats);
        if stats.edges.emitted > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_MEASURE_EDGES_PARTIAL.into(),
                    message: format!(
                        "{} stored visible display edge segment(s) are a MEASURE source for \
                         endpoint and midpoint snap only; there is no face, triangle, center, \
                         quadrant or intersection snap and no area/volume.",
                        stats.edges.emitted
                    ),
                },
                None,
            );
        }
        let edge_only = scene.placed.is_empty();
        let wire_groups = scene.edges.len();

        for placed in scene.placed {
            if cancelled() {
                return Err(CadError::Cancelled);
            }
            let object = import.reserve_object()?;
            let attributes = EntityRenderAttributes {
                clip: None,
                color: placed
                    .color
                    .map_or(EntityColor::ByLayer, EntityColor::Explicit),
                transparency: placed
                    .opacity
                    .map_or(EntityTransparency::ByLayer, |opacity| {
                        EntityTransparency::Explicit(opacity)
                    }),
                ..Default::default()
            };
            if placed.edges.is_empty() {
                import.push_mesh_with_attributes(object, placed.mesh, attributes)?;
            } else {
                import.push_body_with_attributes(
                    object,
                    preview_body(placed.mesh, placed.edges, BodyKind::Unknown),
                    SKP_MESH_TYPE_KEY,
                    attributes,
                )?;
            }
            progress.report(ImportProgress::at(
                ImportPhase::Entities,
                import.entity_count(),
                Some(entity_total),
            ));
        }

        for wires in scene.edges {
            if cancelled() {
                return Err(CadError::Cancelled);
            }
            let object = import.reserve_object()?;
            import.push_body_with_attributes(
                object,
                preview_body(Mesh::default(), wires.edges, BodyKind::Wire),
                SKP_EDGE_TYPE_KEY,
                EntityRenderAttributes {
                    clip: None,
                    color: wires
                        .color
                        .map_or(EntityColor::ByLayer, EntityColor::Explicit),
                    transparency: wires
                        .opacity
                        .map_or(EntityTransparency::ByLayer, |opacity| {
                            EntityTransparency::Explicit(opacity)
                        }),
                    ..Default::default()
                },
            )?;
            progress.report(ImportProgress::at(
                ImportPhase::Entities,
                import.entity_count(),
                Some(entity_total),
            ));
        }

        import.record(
            Diagnostic {
                object: None,
                code: DIAG_PREVIEW_GEOMETRY.into(),
                message: "SketchUp preview: triangles, real boundary/standalone edges, instance \
                          transforms, tags, materials and front-face base-colour textures are \
                          read as display geometry; back-face textures, scenes, sections, \
                          annotations and any exact B-rep are not. Triangles are not a \
                          measurement source; stored visible edges allow endpoint/midpoint \
                          snap only."
                    .into(),
            },
            Some(
                "SketchUp preview geometry: display meshes and edges only, no exact B-rep, scenes \
                 or CAD measurement semantics beyond endpoint/midpoint snap on stored edges"
                    .into(),
            ),
        );
        if edge_only {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_EDGES_ONLY.into(),
                    message: format!(
                        "the visible geometry is edges only ({} stored segment(s) in {} wire \
                         group(s)); it is imported as Partial wire bodies, not as an empty \
                         document.",
                        stats.edges.emitted, wire_groups
                    ),
                },
                None,
            );
        }
        if ceiling == SupportStatus::Unverified {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_VERSION_UNVERIFIED.into(),
                    message: format!(
                        "release {} is read through container equivalence only; no sample of \
                         releases 2021-2025 was observed.",
                        version
                    ),
                },
                Some("SketchUp 2021-2025 files are read by container equivalence only".into()),
            );
        }
        if stats.faces_untriangulable + stats.faces_malformed > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_FACES_DROPPED.into(),
                    message: format!(
                        "{} face(s) could not be triangulated ({} malformed, {} degenerate); \
                         they are omitted rather than approximated.",
                        stats.faces_untriangulable + stats.faces_malformed,
                        stats.faces_malformed,
                        stats.faces_untriangulable
                    ),
                },
                Some("some SketchUp faces could not be triangulated and are omitted".into()),
            );
        }

        progress.report(ImportProgress::at(
            ImportPhase::Finishing,
            import.entity_count(),
            Some(entity_total),
        ));
        let outcome = import.finish()?;
        let mut capabilities = outcome.capabilities;
        apply_ceiling(&mut capabilities, ceiling);
        let report = ImportReport {
            identity,
            capabilities,
            completeness: outcome.completeness,
            diagnostics: outcome.diagnostics,
            connector: None,
            parse_ms: Some(started.elapsed().as_secs_f64() * 1000.0),
            object_xdata: Vec::new(),
        };
        Ok(ImportedDrawing {
            database: outcome.database,
            units: UnitContext::from_meter(),
            report,
            constraint_rows: Vec::new(),
            vendor_records: Vec::new(),
        })
    }
}
/// The display-only body ADR-0049 inserts for a group with real boundary edges
/// (`BodyKind::Unknown`) or for standalone wire edges (`BodyKind::Wire`).
pub(crate) fn preview_body(mesh: Mesh, edges: Vec<Vec<Point3>>, kind: BodyKind) -> Body3d {
    let reason = if kind == BodyKind::Wire {
        PREVIEW_WIRE_EXACT_REASON
    } else {
        PREVIEW_EXACT_REASON
    };
    Body3d {
        kind,
        exact: BodyExact::Unavailable {
            reason: reason.into(),
        },
        display: BodyDisplay {
            mesh,
            edges,
            tolerance: None,
            precision: Precision::Unknown,
            completeness: Completeness::Partial(vec![PREVIEW_BODY_REASON.into()]),
        },
    }
}
/// Strongest status a file of this release and container may claim.
///
/// Releases with observed corpus files: 3–8 and 2013–2020 in the stream
/// container, 2026 and 2027 in the ZIP container. Releases 2021–2025 share the
/// ZIP container but have **no observed sample**, so they are `Unverified`.
/// Anything else (a header this reader cannot place) is `Unsupported`.
pub fn ceiling_for(version: &str, container: skpwright::Container) -> SupportStatus {
    let Some(major) = major_release(version) else {
        return SupportStatus::Unsupported;
    };
    match container {
        skpwright::Container::Stream => match major {
            3..=8 | 13..=20 => SupportStatus::Verified,
            9..=12 | 21..=25 => SupportStatus::Unverified,
            _ => SupportStatus::Unsupported,
        },
        skpwright::Container::Zip => match major {
            26 | 27 => SupportStatus::Verified,
            21..=25 => SupportStatus::Unverified,
            _ => SupportStatus::Unsupported,
        },
        skpwright::Container::Unknown => SupportStatus::Unsupported,
    }
}
/// `"{17.3.116}"` -> `17`.
pub fn major_release(version: &str) -> Option<u32> {
    let inner = version.trim().trim_start_matches('{').trim_end_matches('}');
    inner.split('.').next()?.trim().parse().ok()
}
