#![allow(unused_imports, unused_macros)]
use super::*;

/// Stable refusal code: the file is a Revit family/family template whose
/// `PartAtom` metadata / type table cannot be read (a readable family is
/// imported as metadata, or metadata + experimental family geometry).
pub const FAMILY_NO_GEOMETRY: &str = "import.rvt.family_no_geometry";
/// Informational code: family `PartAtom` metadata was read (family name, type
/// count, skipped unnamed entries).
pub const DIAG_FAMILY_METADATA: &str = "import.rvt.family_metadata";
/// Partial reason: a Revit family was imported as metadata only (no geometry).
pub const DIAG_FAMILY_METADATA_ONLY: &str = "import.rvt.family_metadata_only";
/// Partial/diagnostic code: `rvt`'s export pass failed on a family; the
/// readable metadata was still imported.
pub const DIAG_FAMILY_EXPORT_FAILED: &str = "import.rvt.family_export_failed";
/// Stable refusal code: a compound file without the invariant Revit streams.
pub const NOT_A_REVIT_FILE: &str = "import.rvt.not_a_revit_file";
/// Stable refusal code: `rvt` 0.29.0 could not open or export the file.
pub const DECODE_FAILED: &str = "import.rvt.decode_failed";
/// Stable refusal code: a decodable project produced no drawable geometry.
pub const NO_GEOMETRY: &str = "import.rvt.no_geometry";
/// Stable refusal code: the file's Revit release has no element-record reader.
pub const RELEASE_UNSUPPORTED: &str = "import.rvt.release_unsupported";
/// Stable refusal code: `rvt`'s own resource limits were exceeded.
pub const RVT_OPEN_LIMITS: &str = "import.rvt.limits_exceeded";
/// Informational code: stored coordinates are metres (glTF is metres).
pub const DIAG_UNITS_METRES: &str = "import.rvt.units_metres";
/// Always-partial reason: Revit bodies are preview geometry.
pub const DIAG_PREVIEW_GEOMETRY: &str = "import.rvt.preview_geometry";
/// Informational code: the release's status in `rvt`'s support matrix.
pub const DIAG_RELEASE_STATUS: &str = "import.rvt.release_status";
/// Informational code: `rvt`'s export confidence level/score/geometry count.
pub const DIAG_CONFIDENCE: &str = "import.rvt.confidence";
/// Informational code: `rvt`'s source-coverage status/fractions.
pub const DIAG_COVERAGE: &str = "import.rvt.coverage";
/// Diagnostic code: `rvt` left element records out.
pub const DIAG_SKIPPED_ELEMENTS: &str = "import.rvt.skipped_elements";
/// Partial reason: a resource limit left source streams unread.
pub const DIAG_UNREAD_STREAMS: &str = "import.rvt.unread_streams";
/// Diagnostic code: `rvt` listed an unsupported feature.
pub const DIAG_UNSUPPORTED_FEATURES: &str = "import.rvt.unsupported_features";
/// Diagnostic code: `rvt` emitted export warnings.
pub const DIAG_EXPORT_WARNINGS: &str = "import.rvt.export_warnings";
/// Informational code: `rvt`'s per-step export notes.
pub const DIAG_EXPORT_NOTES: &str = "import.rvt.export_notes";
/// Diagnostic code: degenerate triangles were dropped.
pub const DIAG_DEGENERATE_TRIANGLE: &str = "import.rvt.degenerate_triangle";
/// Diagnostic code: an unusable normal list was dropped.
pub const DIAG_NORMALS_DROPPED: &str = "import.rvt.normals_dropped";
/// Diagnostic code: a non-triangle primitive was skipped.
pub const DIAG_PRIMITIVE_MODE_SKIPPED: &str = "import.rvt.primitive_mode_skipped";
/// Diagnostic code: a node's mesh produced no triangle.
pub const DIAG_EMPTY_NODE: &str = "import.rvt.empty_node";
/// Diagnostic code: a glTF material could not become a stored colour, so the
/// affected faces kept the layer colour.
pub const DIAG_MATERIAL_IGNORED: &str = "import.rvt.material_ignored";
/// Diagnostic code: an imported mesh's opacity was chosen by the exporter
/// (`extras.alphaSource = "rvt-rs"`) — a category default (windows, spaces) —
/// rather than read from the element's own material.
pub const DIAG_ALPHA_CHOSEN: &str = "import.rvt.alpha_chosen";
/// Partial reason: the intermediate GLB carries texture references
/// (`TEXCOORD_*`, `images` or `textures`) that this importer does not import.
///
/// `rvt` 0.29.0 emits no textures at all (ADR-0038 D6), so this code firing
/// means the upstream writer changed; decoding images is out of phase-A scope
/// and no texture patch is planned.
pub const DIAG_TEXTURE_NOT_IMPORTED: &str = "import.rvt.texture_not_imported";
/// Note: the imported metallic/roughness values are `rvt`'s **name-based
/// heuristics** (`rvt` `src/ifc/pbr.rs`), not Revit-authored material data
/// (ADR-0039 D4).
///
/// A provenance note, not a loss: the values are imported and stored as-is, so
/// this does not change completeness.
pub const DIAG_PBR_HEURISTIC: &str = "import.rvt.pbr_heuristic";
/// Partial reason: a material's `metallicFactor`/`roughnessFactor` was
/// non-finite or outside glTF's `[0, 1]` range, so no `MeshPbr` was stored for
/// it (ADR-0039 D4: never clamped).
pub const DIAG_PBR_IGNORED: &str = "import.rvt.pbr_ignored";

// ---- BIM semantics (ADR-0042 D8) ------------------------------------------
/// Note: the RVT BIM mapping is a code contract over `rvt`'s `IfcModel`; no
/// real Revit project has been verified and `rvt` must not be used for
/// measurement or coordination. Provenance, not a loss.
pub const DIAG_BIM_UNVERIFIED: &str = "import.rvt.bim.unverified";
/// Partial reason: an element has no IFC GlobalId, so its BIM source id is
/// empty (the Revit ElementId is kept as `native_id`).
pub const DIAG_BIM_SOURCE_ID_MISSING: &str = "import.rvt.bim.source_id_missing";
/// Partial reason: an element's `storey_index` names no exported storey, so its
/// level is left empty.
pub const DIAG_BIM_STOREY_UNRESOLVED: &str = "import.rvt.bim.storey_unresolved";
/// Partial reason: an element has a Revit type but its name is not
/// `Family:Type`, so no type name can be read and no type row is created.
pub const DIAG_BIM_TYPE_NAME_MISSING: &str = "import.rvt.bim.type_name_missing";
/// Partial reason: an element's `material_index` names no material (or one
/// with no name).
pub const DIAG_BIM_MATERIAL_UNRESOLVED: &str = "import.rvt.bim.material_unresolved";
/// Partial reason: a property value (enumerated, list, unknown logical,
/// non-finite real) has no BIM value form and was left out, not flattened.
pub const DIAG_BIM_PROPERTY_VALUE_UNSUPPORTED: &str = "import.rvt.bim.property_value_unsupported";
/// Partial reason: `IfcEntity::Aggregate` records were not grouped into their
/// whole (Phase 3, ADR-0042 D8); the parts stay as their own elements.
pub const DIAG_BIM_AGGREGATE_PARTS_NOT_GROUPED: &str = "import.rvt.bim.aggregate_parts_not_grouped";
/// Partial reason: a BIM row/property/string exceeded a `cad_db::BIM_*` budget
/// and was dropped; every element reference to a dropped definition is empty.
pub const DIAG_BIM_BUDGET_EXCEEDED: &str = "import.rvt.bim.budget_exceeded";
/// Stable error code: the intermediate GLB is missing the `glTF` magic.
pub const EMPTY_GLB: &str = "import.rvt.invalid_glb";
/// Stable error code: the intermediate GLB failed validation.
pub const GLB_INVALID: &str = "import.rvt.invalid_glb";
/// Stable error code: a GLB accessor carries no buffer view.
pub const MESH_WITHOUT_POSITIONS: &str = "import.rvt.mesh_without_positions";
/// Stable error code: a triangle indexes outside its primitive.
pub const INDEX_OUT_OF_RANGE: &str = "import.rvt.index_out_of_range";
/// Stable error code: a node transform is not finite.
pub const INVALID_TRANSFORM: &str = "import.rvt.invalid_transform";
/// Stable error code: the node hierarchy closes a cycle.
pub const NODE_CYCLE: &str = "import.rvt.node_cycle";
/// Stable error code: the GLB declares no scene.
pub const NO_SCENE: &str = "import.rvt.no_scene";
/// Stable refusal code: a non-finite vertex after the node transform.
pub const NON_FINITE_VERTEX: &str = "import.rvt.non_finite_vertex";
/// Stable refusal code: a sparse accessor is not supported.
pub const SPARSE_ACCESSOR: &str = "import.rvt.sparse_accessor";
/// Stable refusal code: an external (non-BIN) buffer is not fetched.
pub const EXTERNAL_BUFFER: &str = "import.rvt.external_buffer";
/// The entity `type_key` reported in capabilities and stored rows.
pub const RVT_MESH_TYPE_KEY: &str = "RvtPreviewMesh";
/// The Autodesk Revit preview importer.
#[derive(Default)]
pub struct RvtImporter;
impl RvtImporter {
    pub fn new() -> Self {
        Self
    }
}
impl Importer for RvtImporter {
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

        progress.report(ImportProgress::at(ImportPhase::Parsing, 0, None));
        // `rvt::RevitFile::open_bytes` consumes an owned buffer; the import
        // contract hands out an `Arc<[u8]>`, so this is the one deliberate
        // copy. The file-size limit above bounds it.
        let mut decoded = decode_to_glb(request.bytes.to_vec(), &request.limits, cancelled)?;
        if cancelled() {
            return Err(CadError::Cancelled);
        }
        if !decoded.has_geometry {
            if decoded.family.is_some() {
                return import_family_metadata_only(
                    request, decoded, identity, started, progress, cancelled,
                );
            }
            return Err(CadError::Unsupported(format!(
                "{NO_GEOMETRY}: rvt 0.29.0 decoded Revit {} with confidence level {:?} \
                 ({} building element(s), {} with geometry) but produced no drawable body; \
                 this is a metadata/scaffold result, not an empty success",
                decoded
                    .revit_version
                    .map(|version| version.to_string())
                    .unwrap_or_else(|| "unknown".to_string()),
                decoded.confidence_level,
                decoded.building_elements,
                decoded.geometry_elements
            )));
        }

        let scene = read_glb(&decoded.glb, &request.limits, cancelled)?;
        if cancelled() {
            return Err(CadError::Cancelled);
        }
        if scene.meshes.is_empty() {
            if decoded.family.is_some() {
                return import_family_metadata_only(
                    request, decoded, identity, started, progress, cancelled,
                );
            }
            return Err(CadError::Unsupported(format!(
                "{NO_GEOMETRY}: rvt exported Revit {} as geometry ({} element(s) with a body), \
                 but the intermediate GLB has no drawable node/mesh instance",
                decoded
                    .revit_version
                    .map(|version| version.to_string())
                    .unwrap_or_else(|| "unknown".to_string()),
                decoded.geometry_elements
            )));
        }
        let entity_total = scene.meshes.len();
        if entity_total > request.limits.max_entities {
            return Err(CadError::InvalidInput(format!(
                "the Revit file has {entity_total} drawable node/mesh instance(s), over the {} \
                 entity import limit",
                request.limits.max_entities
            )));
        }

        let base_ceiling = ceiling_for(&decoded.release_status);
        let ceiling = if decoded.family.is_some() {
            // Family geometry is new in this adapter: never rate it above
            // Unverified, whatever the export release matrix says.
            weaker(base_ceiling, SupportStatus::Unverified)
        } else {
            base_ceiling
        };
        if ceiling == SupportStatus::Unsupported {
            // `decode_to_glb` refuses the known `unsupported` value; this also
            // covers a status word 0.29.0 did not document.
            return Err(CadError::Unsupported(format!(
                "{RELEASE_UNSUPPORTED}: rvt 0.29.0 reports release status {:?}, which this \
                 adapter cannot rate above Unsupported",
                decoded.release_status
            )));
        }
        let mut import = MeshImport::new(request, RVT_MESH_TYPE_KEY)?;
        record_decode(&mut import, &decoded);
        record_family_diagnostics(&mut import, &decoded);
        record_scene(&mut import, &scene);
        // Source views/sheets/viewports are metadata from the same file. A
        // catalog failure is reported, never folded into "no views".
        if let Some(reason) = decoded.source_views_unavailable.as_deref() {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_SOURCE_VIEWS_UNAVAILABLE.into(),
                    message: reason.to_string(),
                },
                None,
            );
        } else if !decoded.source_surfaces.is_empty() {
            let views = decoded
                .source_surfaces
                .rows()
                .iter()
                .filter(|row| row.kind == cad_domain::SourceSurfaceKind::View)
                .count();
            let sheets = decoded
                .source_surfaces
                .rows()
                .iter()
                .filter(|row| row.kind == cad_domain::SourceSurfaceKind::Sheet)
                .count();
            let viewports = decoded
                .source_surfaces
                .rows()
                .iter()
                .filter(|row| row.kind == cad_domain::SourceSurfaceKind::Viewport)
                .count();
            let cropped = decoded
                .source_surfaces
                .rows()
                .iter()
                .filter(|row| row.view.is_some())
                .count();
            let pending = decoded.pending_views.len();
            let derived = cropped + pending;
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_SOURCE_VIEWS_STORED.into(),
                    message: format!(
                        "stored {views} source view(s), {sheets} sheet(s) and {viewports} \
                         viewport(s); {derived} canonical world-XY plan view(s) open through a \
                         derived 2D camera ({cropped} from an active crop, {pending} fitted to \
                         the decoded bounds because the crop region was off), restorable through \
                         VIEWSOURCE; section/elevation/drafting and other non-plan rows stay \
                         informational (the 2D path is world-XY and the 3D path has no \
                         orthographic projection); camera-bearing 3D views restore through \
                         VIEW RESTORE"
                    ),
                },
                None,
            );
            if derived > 0 {
                import.record(
                    Diagnostic {
                        object: None,
                        code: crate::source_views::DIAG_SOURCE_VIEWS_DERIVED.into(),
                        message: "the derived 2D camera is fitted from the source view's own \
                                  plane and active crop (800-logical-pixel reference); the source \
                                  view range, crop clipping, V/G overrides and sheet content are \
                                  not applied; the 2D render path is a true world-XY \
                                  orthographic `Camera2d` (no perspective or finite-distance \
                                  deformation), and only a canonical plan (right +X, up +Y, \
                                  viewDir +Z) is mapped"
                            .into(),
                    },
                    None,
                );
            }
        }
        // ADR-0042 D8: the BIM side tables come from the same `IfcModel` the GLB
        // was made from. Definitions are independent of the geometry rows, so
        // the whole table can be installed before they are inserted.
        let mut semantics = std::mem::take(&mut decoded.semantics);
        import.set_bim_definitions(semantics.take_definitions())?;
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_UNITS_METRES.into(),
                message: "rvt 0.29.0 writes glTF with one root matrix of 0.3048 that scales its \
                          feet-based body coordinates to metres and swaps to +Y up; this adapter \
                          applies every node's world transform and maps the glTF +Y-up frame to \
                          CAD +Z up, so stored coordinates are metres"
                    .into(),
            },
            None,
        );

        progress.report(ImportProgress::at(
            ImportPhase::Entities,
            0,
            Some(entity_total),
        ));
        for placed in scene.meshes {
            if cancelled() {
                return Err(CadError::Cancelled);
            }
            let object = import.reserve_object()?;
            // A usable glTF `baseColorFactor`/alpha becomes the entity's own
            // colour/opacity; no material keeps `ByLayer`, exactly as before
            // material support existed. `ByLayer` opacity resolves to opaque
            // because this import writes no layer attribute row (see
            // `MeshImport::new`), so an opaque material stores no explicit 1.0.
            let entity = import.push_mesh_with_attributes(
                object,
                placed.mesh,
                EntityRenderAttributes {
                    clip: None,
                    color: placed
                        .color
                        .map_or(EntityColor::ByLayer, EntityColor::Explicit),
                    transparency: placed
                        .opacity
                        .map_or(EntityTransparency::ByLayer, EntityTransparency::Explicit),
                    ..Default::default()
                },
            )?;
            // One source element split into several nodes keeps its own
            // `EntityId` per row but stores the same BIM block on each
            // (ADR-0042 D2/D5); the block's `bim.source` is the grouping key.
            if let Some(bim) = semantics.element_for_index(placed.entity_index) {
                import.set_entity_bim(entity, bim.clone())?;
            }
            progress.report(ImportProgress::at(
                ImportPhase::Entities,
                import.entity_count(),
                Some(entity_total),
            ));
        }

        // A bounding-box preview can never be a lossless Revit import: the
        // release status caps the capability rows, and the completeness is
        // always Partial for the reason below.
        let preview_reason = format!(
            "Revit bodies are preview geometry (bounding boxes on Revit 2008-2023, partial on \
             2024/2025, experimental on 2026/2027); rvt 0.29.0's release status is {:?} and its \
             documentation says not to rely on the output for measurement or coordination",
            decoded.release_status
        );
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_PREVIEW_GEOMETRY.into(),
                message: preview_reason.clone(),
            },
            Some(preview_reason),
        );

        // BIM reading losses and the Unverified provenance note; this adds no
        // partial reason of its own beyond the losses it reports (an RVT import
        // is already Partial for preview geometry).
        semantics.record(&mut import);

        progress.report(ImportProgress::at(
            ImportPhase::Finishing,
            import.entity_count(),
            Some(entity_total),
        ));
        let mut outcome = import.finish()?;
        outcome
            .database
            .set_source_surfaces(std::mem::take(&mut decoded.source_surfaces))?;
        let bounds = outcome.database.bounds();
        // Crop-less plan/section/drafting views need the decoded bounds before
        // their derived 2D camera can be fitted.
        for pending in std::mem::take(&mut decoded.pending_views) {
            if let Some(view) = crate::source_views::derived_view_without_crop(&pending, bounds) {
                outcome
                    .database
                    .set_source_surface_view(pending.id, Some(view))?;
            }
        }
        // Camera-bearing 3D views with a target become real named views, so the
        // source rows can restore them through the ordinary `VIEW RESTORE`. The
        // projection FOV and the plan fallback are derived; the diagnostic says so.
        let cameras = std::mem::take(&mut decoded.view_cameras);
        let (named_views, skipped_cameras) =
            crate::source_views::named_views(&cameras, bounds).map_err(CadError::InvalidInput)?;
        let named_count = named_views.len();
        for id in &skipped_cameras {
            outcome.database.clear_source_restore(*id);
        }
        if !named_views.is_empty() {
            outcome.database.set_named_views(named_views)?;
        }
        let mut capabilities = outcome.capabilities;
        apply_ceiling(&mut capabilities, ceiling);
        let mut diagnostics = outcome.diagnostics;
        if named_count > 0 || !skipped_cameras.is_empty() {
            diagnostics.push(Diagnostic {
                object: None,
                code: crate::source_views::DIAG_SOURCE_VIEWS_NAMED.into(),
                message: format!(
                    "created {named_count} named view(s) from source 3D cameras; {} camera(s) had no usable target and stay informational; the vertical FOV uses the documented 45° default (rvt 0.29.0 does not expose it) and the saved plan camera is a fitted fallback",
                    skipped_cameras.len()
                ),
            });
        }
        let report = ImportReport {
            identity,
            capabilities,
            completeness: outcome.completeness,
            diagnostics,
            connector: None,
            parse_ms: Some(started.elapsed().as_secs_f64() * 1000.0),
            object_xdata: Vec::new(),
        };

        Ok(ImportedDrawing {
            database: outcome.database,
            // Stored coordinates are metres (see DIAG_UNITS_METRES above).
            // Never assume the Revit display unit or millimetres.
            units: UnitContext::from_meter(),
            report,
            // Revit projects carry no Tianzheng records and the import contract
            // has no xref source; `ImportRequest::xref` is ignored.
            constraint_rows: Vec::new(),
            vendor_records: Vec::new(),
        })
    }
}
/// Emit the family metadata / export-failure diagnostics (none for a project).
fn record_family_diagnostics(import: &mut MeshImport, decoded: &RvtDecode) {
    let Some(family) = decoded.family.as_ref() else {
        return;
    };
    import.record(
        Diagnostic {
            object: None,
            code: DIAG_FAMILY_METADATA.into(),
            message: format!(
                "read Revit family {:?} from PartAtom: {} named type(s), {} skipped unnamed type(s), \
                 {} skipped unnamed parameter(s), {} category term(s); installed as BIM FamilyType \
                 definitions (family support ceiling is Unverified/experimental)",
                family.name,
                family.types.len(),
                family.skipped_unnamed_types,
                family.skipped_unnamed_parameters,
                family.categories.len()
            ),
        },
        None,
    );
    if let Some(error) = decoded.family_export_error.as_deref() {
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_FAMILY_EXPORT_FAILED.into(),
                message: format!(
                    "rvt could not export this family's geometry; the import continues with \
                     PartAtom metadata only: {error}"
                ),
            },
            Some(DIAG_FAMILY_EXPORT_FAILED.to_string()),
        );
    }
}

/// Build a metadata-only document for a family: real BIM definitions, no
/// entities, no fake mesh. Completeness is Partial for the named reasons.
fn import_family_metadata_only(
    request: &ImportRequest,
    mut decoded: RvtDecode,
    identity: cad_domain::DocumentIdentity,
    started: web_time::Instant,
    progress: &dyn ImportProgressSink,
    cancelled: &dyn Fn() -> bool,
) -> CadResult<ImportedDrawing> {
    if cancelled() {
        return Err(CadError::Cancelled);
    }
    let mut import = MeshImport::new(request, RVT_MESH_TYPE_KEY)?;
    record_decode(&mut import, &decoded);
    record_family_diagnostics(&mut import, &decoded);
    import.record(
        Diagnostic {
            object: None,
            code: DIAG_FAMILY_METADATA_ONLY.into(),
            message: "the Revit family yielded no reproducible geometry; the document stores \
                      its PartAtom family/type/parameter metadata with zero entities rather \
                      than inventing geometry"
                .into(),
        },
        None,
    );
    import.note_partial(DIAG_FAMILY_METADATA_ONLY);
    let mut semantics = std::mem::take(&mut decoded.semantics);
    // Record before taking the definitions: `is_empty` is false for rows that
    // are still mapped, so a metadata-only family (no elements) still reports
    // its BIM provenance and loss counters.
    semantics.record(&mut import);
    import.set_bim_definitions(semantics.take_definitions())?;

    progress.report(ImportProgress::at(ImportPhase::Entities, 0, Some(0)));
    progress.report(ImportProgress::at(ImportPhase::Finishing, 0, Some(0)));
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
        units: UnitContext::from_meter(),
        report,
        constraint_rows: Vec::new(),
        vendor_records: Vec::new(),
    })
}

/// Map `rvt`'s release status to the strongest status this import may claim.
///
/// `verified` is the only value that maps to [`SupportStatus::Verified`];
/// `partial` maps to `Partial`, `experimental`/`unknown` to `Unverified`, and
/// anything else (including `unsupported`) to `Unsupported`.
pub fn ceiling_for(status: &str) -> SupportStatus {
    match status {
        "verified" => SupportStatus::Verified,
        "partial" => SupportStatus::Partial,
        "experimental" | "unknown" => SupportStatus::Unverified,
        _ => SupportStatus::Unsupported,
    }
}
pub(crate) fn apply_ceiling(capabilities: &mut [EntityCapability], ceiling: SupportStatus) {
    for capability in capabilities {
        capability.read = weaker(capability.read, ceiling);
        capability.semantic = weaker(capability.semantic, ceiling);
        capability.render = weaker(capability.render, ceiling);
        capability.pick = weaker(capability.pick, ceiling);
        // A mesh is never a MEASURE target, whatever the release status says.
        capability.measure = SupportStatus::Unsupported;
    }
}
pub(crate) fn weaker(left: SupportStatus, right: SupportStatus) -> SupportStatus {
    let rank = |status: &SupportStatus| match status {
        SupportStatus::Verified => 4,
        SupportStatus::Partial => 3,
        SupportStatus::Unverified => 2,
        SupportStatus::Unsupported => 1,
        SupportStatus::NotImplemented => 0,
    };
    if rank(&left) <= rank(&right) {
        left
    } else {
        right
    }
}
