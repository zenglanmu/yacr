#![allow(unused_imports, unused_macros)]
use super::*;

/// Stable diagnostic code: the tessellator refused one face.
pub const DIAG_FACE_REFUSED: &str = "import.step.face_refused";
/// Stable diagnostic code: a face tessellated to no triangle.
pub const DIAG_FACE_EMPTY: &str = "import.step.face_empty";
/// Stable diagnostic code: a repeated-index triangle was dropped.
pub const DIAG_DEGENERATE_TRIANGLE: &str = "import.step.degenerate_triangle";
/// Stable diagnostic code: a body's normals were dropped as unusable.
pub const DIAG_NORMALS_DROPPED: &str = "import.step.normals_dropped";
/// Stable diagnostic code: a body contributed no tessellated triangle.
pub const DIAG_EMPTY_BODY: &str = "import.step.empty_body";
/// Stable diagnostic code: a face was not reachable from any body.
pub const DIAG_FACE_UNATTRIBUTED: &str = "import.step.face_unattributed";
/// Stable diagnostic code: a body's product definition has no occurrence.
pub const DIAG_BODY_UNINSTANTIATED: &str = "import.step.body_uninstantiated";
/// Stable diagnostic code: the declared source length unit is not exposed.
pub const DIAG_UNITS_CANONICALISED: &str = "import.step.units_canonicalised";
/// Stable diagnostic code: the decode could not resolve the length unit.
pub const DIAG_UNITS_UNKNOWN: &str = "import.step.units_unknown";
/// Stable diagnostic code: `EDGE_LOOP` members were reordered to close the loop.
pub const LOOP_ORDER_REPAIRED: &str = "import.step.loop_order_repaired";
/// Stable refusal code: a body placement could not be resolved honestly.
pub const ASSEMBLY_PLACEMENT_UNSUPPORTED: &str = "import.step.assembly_placement_unsupported";
/// Stable refusal code: the file holds no B-rep face to tessellate.
pub const NO_BREP_FACES: &str = "import.step.no_brep_faces";
/// Stable refusal code: every B-rep face was refused by the tessellator.
pub const NO_TESSELLATED_FACES: &str = "import.step.no_tessellated_faces";
/// The STEP entity `type_key` reported in capabilities and stored rows.
pub const STEP_MESH_TYPE_KEY: &str = "StepTessellatedMesh";
/// Decoder loss local codes that make occurrence placement untrustworthy.
pub(crate) const PLACEMENT_LOSS_CODES: &[&str] = &[
    "product.nauo-placement-unresolved",
    "product.nauo-placement-ambiguous",
    "product.body-conflicting-mapped-placements",
    "occurrence.root-placement-not-representable",
    "occurrence.unresolved-parent",
    "occurrence.no-local-product",
    "assembly.graph-invalid",
];
/// The decoder loss local code for an unresolved document length unit.
pub(crate) const LENGTH_UNIT_LOSS: &str = "geometry.document-length-unit-unresolved";
/// The ISO 10303-21 import adapter.
#[derive(Default)]
pub struct StepImporter;
impl StepImporter {
    pub fn new() -> Self {
        Self
    }
}
/// One body's faces and resolved placements.
pub(crate) struct BodyGroup {
    pub(crate) label: String,
    pub(crate) color: EntityColor,
    pub(crate) faces: Vec<FaceId>,
    pub(crate) placements: Vec<Affine>,
    /// Faces reachable from no body at all. They are imported as one entity,
    /// but the lost attribution is reported.
    pub(crate) unattributed: bool,
}
/// Counters shared by the per-body tessellation passes.
#[derive(Default)]
pub(crate) struct TessellationStats {
    refused: usize,
    pub(crate) empty: usize,
    first_refusal: Option<String>,
}
impl TessellationStats {
    pub(crate) fn note_refusal(&mut self, face: &FaceId, reason: &str) {
        self.refused += 1;
        if self.first_refusal.is_none() {
            self.first_refusal = Some(format!("{}: {reason}", face.as_str()));
        }
    }
}
/// One decoded loss, ready to become a diagnostic.
pub(crate) struct LossView {
    pub(crate) code: String,
    pub(crate) local: String,
    pub(crate) severity: Severity,
    pub(crate) message: String,
}
impl Importer for StepImporter {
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
        // IFC shares the ISO 10303-21 container. Detection routes it to
        // `DrawingFormat::Ifc`, but a direct caller can still hand this adapter
        // IFC bytes; refuse by name before cadmpeg is invoked at all.
        if let Some(schema) = ifc_schema(&request.bytes) {
            return Err(CadError::Unsupported(format!(
                "{IFC_SCHEMA_REFUSED}: FILE_SCHEMA names the IFC schema {schema}; IFC import is \
                 a separate lane and the STEP adapter does not decode it"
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

        let (decoded, repair) = salvage::decode(&request.bytes)
            .map_err(|error| CadError::CorruptData(format!("STEP decode failed: {error}")))?;
        if cancelled() {
            return Err(CadError::Cancelled);
        }
        let ir = decoded.ir();
        let report = decoded.report();
        if report.container_only() {
            return Err(CadError::CorruptData(
                "STEP decode stopped at the container layer and transferred no geometry".into(),
            ));
        }

        let losses = decode_losses(report);
        let length_unit_unresolved = losses.iter().any(|loss| loss.local == LENGTH_UNIT_LOSS);
        let units = if length_unit_unresolved {
            UnitContext::drawing_units()
        } else {
            millimetre_units()
        };
        let placed_loss = losses
            .iter()
            .any(|loss| PLACEMENT_LOSS_CODES.iter().any(|code| loss.local == *code));

        if ir.model.faces.is_empty() {
            return Err(CadError::Unsupported(format!(
                "{NO_BREP_FACES}: the file holds {} body/bodies but no B-rep face; AP242 \
                 tessellated-only geometry is not imported by the B-rep tessellation path",
                ir.model.bodies.len()
            )));
        }

        let plan = resolve_body_placements(ir).map_err(|reason| {
            CadError::Unsupported(format!(
                "{ASSEMBLY_PLACEMENT_UNSUPPORTED}: {reason}; the file is not imported rather \
                 than placing bodies at a guessed location"
            ))
        })?;
        let groups = body_groups(ir, &plan);
        let body_count = ir.model.bodies.len();
        if body_count > 1 {
            if placed_loss {
                return Err(CadError::Unsupported(format!(
                    "{ASSEMBLY_PLACEMENT_UNSUPPORTED}: the decode report records an unresolved \
                     or ambiguous occurrence placement while the file has {body_count} bodies; \
                     importing them would stack bodies at the origin"
                )));
            }
            if !plan.uninstantiated.is_empty() {
                return Err(CadError::Unsupported(format!(
                    "{ASSEMBLY_PLACEMENT_UNSUPPORTED}: {} body/bodies are owned by a product \
                     definition that no occurrence instantiates ({}); their placement relative \
                     to the other {} bodies is unknown",
                    plan.uninstantiated.len(),
                    plan.uninstantiated.join(", "),
                    body_count
                )));
            }
        }

        let face_total = ir.model.faces.len();
        progress.report(ImportProgress::at(
            ImportPhase::Parsing,
            0,
            Some(face_total),
        ));

        let mut import = MeshImport::new(request, STEP_MESH_TYPE_KEY)?;
        if let Some(repair) = &repair {
            let detail = format!(
                "{} EDGE_LOOP record(s) were reordered, {} orientation flag(s) flipped, and \
                 {} loop traversal(s) reversed so each loop is a single closed cycle with the \
                 orientation its FACE_OUTER_BOUND/FACE_BOUND requires; coordinates, curves and \
                 face ids were not changed",
                repair.loops, repair.flips, repair.oriented
            );
            import.record(
                Diagnostic {
                    object: None,
                    code: LOOP_ORDER_REPAIRED.into(),
                    message: format!(
                        "the source listed consecutive ORIENTED_EDGE members out of sequence \
                         and/or with a reversed orientation flag: {detail}"
                    ),
                },
                Some(detail),
            );
        }
        if length_unit_unresolved {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_UNITS_UNKNOWN.into(),
                    message: "the STEP document length unit did not resolve; cadmpeg left the \
                              coordinates unscaled and this import cannot know their unit, so \
                              they are reported as drawing units"
                        .into(),
                },
                Some(
                    "the STEP length unit did not resolve; coordinates are drawing units, not \
                     millimetres"
                        .to_string(),
                ),
            );
        } else {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_UNITS_CANONICALISED.into(),
                    message: "cadmpeg-ir stores every STEP length in canonical millimetres and \
                              does not expose the declared source unit; the decoder already \
                              rescaled the coordinates, so they are reported as millimetres"
                        .into(),
                },
                None,
            );
        }
        for loss in &losses {
            let message = format!("[{}] {}", loss.severity, loss.message);
            let partial = (loss.severity >= Severity::Warning).then(|| message.clone());
            import.record(
                Diagnostic {
                    object: None,
                    code: loss.code.clone(),
                    message,
                },
                partial,
            );
        }
        if let Some(group) = groups.iter().find(|group| group.unattributed) {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_FACE_UNATTRIBUTED.into(),
                    message: format!(
                        "{} face(s) are not reachable from any body through region/shell \
                         ownership and were imported as one entity in model space",
                        group.faces.len()
                    ),
                },
                Some("face-to-body attribution was unavailable for at least one face".to_string()),
            );
        }
        for body in &plan.uninstantiated {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_BODY_UNINSTANTIATED.into(),
                    message: format!(
                        "body {body} is owned by a product definition that no occurrence \
                         instantiates; it was imported in its own product frame"
                    ),
                },
                Some(format!(
                    "body {body} has no occurrence placement; its product frame was used"
                )),
            );
        }

        let mut tessellator = Tessellator::new(ir, TessellationOptions::default());
        let mut stats = TessellationStats::default();
        let entity_total: usize = groups.iter().map(|group| group.placements.len()).sum();

        for group in &groups {
            if cancelled() {
                return Err(CadError::Cancelled);
            }
            let Some(mesh) = tessellate_body(
                &mut tessellator,
                group,
                &request.limits,
                &mut import,
                cancelled,
                &mut stats,
            )?
            else {
                import.record(
                    Diagnostic {
                        object: None,
                        code: DIAG_EMPTY_BODY.into(),
                        message: format!(
                            "STEP body '{}' contributed no tessellated triangle from its {} \
                             face(s); wire/vertex-only topology is not imported",
                            group.label,
                            group.faces.len()
                        ),
                    },
                    Some(format!(
                        "STEP body '{}' contributed no tessellated triangle",
                        group.label
                    )),
                );
                continue;
            };
            for matrix in &group.placements {
                if cancelled() {
                    return Err(CadError::Cancelled);
                }
                if import.entity_count() >= request.limits.max_entities {
                    return Err(CadError::InvalidInput(format!(
                        "STEP would insert more than {} mesh entities, over the {} entity import \
                         limit",
                        entity_total, request.limits.max_entities
                    )));
                }
                let placed = place_mesh(&mesh, matrix, &group.label)?;
                if placed.normals_dropped {
                    import.record(
                        Diagnostic {
                            object: None,
                            code: DIAG_NORMALS_DROPPED.into(),
                            message: format!(
                                "body '{}': transformed normals were non-finite or the placement \
                                 is singular, so the mesh was stored without normals",
                                group.label
                            ),
                        },
                        None,
                    );
                }
                let object = import.reserve_object()?;
                import.push_mesh(object, placed.mesh, group.color)?;
                progress.report(ImportProgress::at(
                    ImportPhase::Entities,
                    import.entity_count(),
                    Some(entity_total),
                ));
            }
        }

        if import.entity_count() == 0 {
            let refusal = stats
                .first_refusal
                .as_deref()
                .unwrap_or("no face produced a triangle");
            return Err(CadError::Unsupported(format!(
                "{NO_TESSELLATED_FACES}: none of the {face_total} B-rep face(s) produced a \
                 drawable triangle ({} refused, {} empty; first: {refusal})",
                stats.refused, stats.empty
            )));
        }
        if stats.refused > 0 || stats.empty > 0 {
            import.note_partial(format!(
                "{} of {face_total} STEP face(s) were not tessellated ({} refused, {} \
                 empty)",
                stats.refused + stats.empty,
                stats.refused,
                stats.empty
            ));
        }

        progress.report(ImportProgress::at(
            ImportPhase::Finishing,
            import.entity_count(),
            Some(entity_total),
        ));
        let outcome = import.finish()?;
        let parse_ms = started.elapsed().as_secs_f64() * 1000.0;
        let report = ImportReport {
            identity,
            capabilities: outcome.capabilities,
            completeness: outcome.completeness,
            diagnostics: outcome.diagnostics,
            connector: None,
            parse_ms: Some(parse_ms),
            object_xdata: Vec::new(),
        };
        Ok(ImportedDrawing {
            database: outcome.database,
            units,
            report,
            // STEP has no xrefs and no vendor (Tianzheng) records.
            constraint_rows: Vec::new(),
            vendor_records: Vec::new(),
        })
    }
}
