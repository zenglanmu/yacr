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
