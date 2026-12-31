#![allow(unused_imports, unused_macros)]
use super::*;

/// Export including the session's driving constraints as an
/// `AcDbAssoc2dConstraintGroup` (empty rows behave exactly like [`export`]).
pub fn export_with_constraints(
    request: &ExportRequest<'_>,
    constraint_rows: &[cad_domain::constraint::ConstraintRow],
) -> CadResult<(Vec<u8>, ExportReport)> {
    // The container/payload matrix is refused here, before a single document
    // record or writer is touched: a refused combination never degrades to
    // another version and never falls back to POLYFACE.
    if request.format == ExportFormat::DxfText
        && request.dxf_target == DxfTarget::R2010
        && request.acis_version == AcisVersion::V21_0
    {
        return Err(CadError::InvalidInput(format!(
            "export.acis_asm_requires_r2013: an ACIS {} (ASM, version {}) payload cannot be \
             written as inline SAT text in a pre-R2013 DXF; choose dxfVersion 2013 or 2018",
            request.acis_version.label(),
            request.acis_version.number()
        )));
    }
    if request.format == ExportFormat::Dwg && request.dxf_target != DxfTarget::R2018 {
        return Err(CadError::InvalidInput(format!(
            "export.dwg_version_fixed: a DWG is written as AC1032 (R2018) by the upstream DWG \
             writer, whose version comes from the document, so dxfVersion {} does not apply; \
             choose 2018",
            request.dxf_target.label()
        )));
    }
    let mut doc = CadDocument::with_version(request.dxf_target.dxf_version());
    let mut report = ExportReport {
        format: request.format,
        counts: ExportCounts::default(),
        entries: Vec::new(),
        notes: Vec::new(),
        completeness: Completeness::Complete,
    };

    if request.format == ExportFormat::Dwg {
        // A global note, not an entry: this is not a per-geometry loss and must
        // not turn a clean mapping into `Partial`. It states the evidence
        // boundary once, in the report the caller shows to the user.
        report.notes.push(ExportDiagnostic {
            object: None,
            code: "export.note.dwg_experimental".into(),
            outcome: report::ExportOutcome::Note,
            message: "DWG output is produced by the bundled DWG writer from the same lossy \
                      reverse-mapped document as the DXF export; the conversion is experimental \
                      and lossy, and it is NOT verified against any third-party CAD application \
                      (the only evidence is a synthetic self-roundtrip)"
                .into(),
        });
    }

    write_units(&mut doc, request, &mut report);
    let georeference_counts =
        georeference::write_georeference(&mut doc, request.database, &mut report);
    write_point_display_style(&mut doc, request.database);
    write_layer_settings(&mut doc, request.database, &mut report);
    write_plot_style(&mut doc, request.database, &mut report);
    let page_setups_dropped = write_page_setups(&mut doc, request.database, &mut report);
    write_linetype_scale(&mut doc, request.database, &mut report);
    write_header_variables(&mut doc, request.database, &mut report);
    write_header_points(&mut doc, request.database, &mut report);
    write_scale_list(&mut doc, request.database, &mut report);
    // Xref attachments are written as real xref BLOCK_RECORDs first, so the
    // table pass can create `<xref>|<name>` dependent rows through
    // `add_xref_linetype`/`add_xref_layer` and a placement INSERT finds the
    // definition already registered. Xref content is never expanded.
    let mut acc = ExportAccumulator::new();
    let xrefs = xref_export::write_xref_definitions(&mut doc, request.database, &mut acc);
    tables::write_tables(&mut doc, request.database, &mut report, &xrefs);
    // Named layer states are XRECORDs under the layer table's extension
    // dictionary; the state rows reference layer (330) and linetype (331)
    // handles, so write them after the table pass. The default document (no
    // stored state) writes no object and leaves the output bytes unchanged.
    let layer_state_counts = write_layer_states(&mut doc, request.database, &mut report);
    // Every stored MLEADERSTYLE row is written before entities, so a style no
    // MULTILEADER references still survives SAVE → OPEN. The entity pass then
    // updates only the creation-read values of the record it names.
    multileader::write_mleader_styles(&mut doc, request.database, &mut report);
    let view_counts = views::write_views(&mut doc, request.database, &mut report);

    // Colour, lineweight, linetype and transparency **provenance** is preserved
    // on import, so all four are written back symbolically where the source was
    // symbolic: acadrust omits group 62 for `Color::ByLayer` (the DXF encoding
    // of 256 / by layer), an entity linetype of `BYLAYER` (group 6) plus an
    // omitted group 370 (acadrust writes group 370 only when the weight is not
    // `LineWeight::ByLayer`, whose DXF code is `-1`) and an omitted group 440
    // (acadrust writes group 440 only when the transparency is not
    // `Transparency::ByLayer`) all mean "take the layer's", and the layer table
    // carries the actual colour, linetype, weight and `AcCmTransparency` XDATA.
    // Byte-identical explicit values are written as explicit values, and an
    // unresolved `ByBlock` stays symbolic.
    report.notes.push(ExportDiagnostic {
        object: None,
        code: "export.note.style_resolved".into(),
        outcome: report::ExportOutcome::Note,
        message: "ByLayer colour, linetype, lineweight and transparency are written symbolically \
                  (no group 62 = DXF colour 256, group 6 = BYLAYER, group 370 omitted = -1, group 440 \
                  omitted = transparency ByLayer), so a layer colour, linetype, lineweight or \
                  transparency change survives a save/load; explicit entity values are written as \
                  stored; unresolved ByBlock values stay symbolic"
            .into(),
    });

    let ctx = EntityContext {
        database: request.database,
        limits: request.limits,
        // The format only picks the ACIS payload encoding for an exact body; it
        // no longer decides *whether* one is written. R2010 DXF carries ACIS 7.0
        // SAT text inline; R2013/R2018 DXF carries the chosen ACIS version as a
        // binary SAB blob in `ACDSDATA`; DWG carries it in the AcDs section. A
        // body outside the planar single-shell subset falls back to its POLYFACE
        // display cache in every combination, under the ACIS writer's own
        // `acis.*_not_written` code.
        format: request.format,
        acis_version: request.acis_version,
        dxf_target: request.dxf_target,
    };
    // Model-space entities, emitted in draw order.
    let mut model: Vec<&DbEntity> = request
        .database
        .entities()
        .filter(|e| e.space == SpaceId::Model)
        .collect();
    model.sort_by_key(|e| e.draw_order);
    for entity in model {
        let mut stack = Vec::new();
        emit(
            &mut doc,
            entity,
            &Transform3::identity(),
            0,
            &ctx,
            &mut acc,
            &mut stack,
            Some(entity.id),
        )?;
    }

    // Paper-space entities are deferred in v1 and never silently omitted.
    for entity in request.database.entities() {
        if let SpaceId::Paper(_) = entity.space {
            acc.record(
                Some(entity.object.id),
                "paper_space",
                MappingOutcome::Dropped(vec![
                    "paper-space entity export is deferred (v1 exports model space)".into(),
                ]),
            );
        }
    }

    // Block definitions not reached by any written block reference are reported,
    // so a block's content is never silently missing from the output. Definitions
    // that were written as `BLOCK_RECORD`s, or that were reached and exploded,
    // are handled. Xref blocks (written or refused, see `xref_export`) and the
    // block definitions owned by an xref (`<xref>$0$...`) are not generic
    // unreferenced host blocks: they are the attachment record or its content.
    for block in request.database.blocks() {
        if acc.written_blocks.contains_key(&block.id)
            || acc.expanded_blocks.contains(&block.id)
            || acc.refused_blocks.contains_key(&block.id)
            || xrefs.is_xref_related(block.id)
        {
            continue;
        }
        acc.record(
            None,
            "unreferenced_block",
            MappingOutcome::Dropped(vec![format!(
                "unreferenced block definition {:?} is not exported",
                block.id
            )]),
        );
    }

    // A written xref definition without a placement INSERT is an attachment
    // with no reference in the drawing; say so instead of reporting success.
    for xref in xrefs.written() {
        if !acc.xref_inserted_blocks.contains(&xref.block) {
            acc.record_dropped_code(
                None,
                "export.xref_insert_missing",
                vec![format!(
                    "external reference '{}' block {:?} is written as an xref BLOCK_RECORD, but \
                     no written INSERT references it; the attachment definition has no placement",
                    xref.name, xref.block
                )],
            );
        }
    }

    report.entries.extend(acc.entries);
    report.notes.extend(acc.notes);
    report.counts = acc.counts;
    // Named-view rows are table data, not entity geometry, so the accumulator
    // above does not know about them: add the counts the view pass recorded after
    // the geometry counts are installed.
    report.counts.converted += view_counts.0;
    report.counts.dropped += view_counts.1;
    // The georeference pass records its dropped entries before the entity
    // accumulator replaced the counters, so fold them in beside the view counts.
    report.counts.converted += georeference_counts.0;
    report.counts.dropped += georeference_counts.1;
    // Page setups that had no output LAYOUT to attach to were reported as
    // dropped entries above; fold their count in beside the other pre-entity
    // passes so the completeness verdict sees them.
    report.counts.dropped += page_setups_dropped;
    // Named-layer-state rows/overrides that could not be written (or were
    // written with a documented substitution) were recorded before the entity
    // accumulator replaced the counters; fold them in as well.
    report.counts.converted += layer_state_counts.0;
    report.counts.dropped += layer_state_counts.1;

    // Add every mapped entity to the document (handles are allocated here, never
    // fabricated by us) and route it to model space. The accumulator already
    // knows whether a `3DSOLID` was queued — including a body emitted inside a
    // block definition and drained into its `BLOCK_RECORD` below, which never
    // passes through this loop.
    let has_solid3d = acc.written_solid3d;
    let mut group_handles: std::collections::BTreeMap<
        cad_domain::EntityId,
        acadrust::types::Handle,
    > = std::collections::BTreeMap::new();
    for (source, entity) in std::mem::take(&mut acc.entities) {
        let handle = doc
            .add_entity(entity)
            .map_err(|error| CadError::InvalidInput(format!("add entity failed: {error}")))?;
        if let Some(source) = source {
            // First written record per source entity is its addressable handle; a
            // source that expands to several records (a derived dimension) keeps
            // the first, which is the record a group should name.
            group_handles.entry(source).or_insert(handle);
        }
    }
    write_groups(&mut doc, request.database, &group_handles, &mut report);
    super::field::write_fields(
        &mut doc,
        request.database,
        &group_handles,
        &acc.block_member_handles,
        &mut report,
    );
    super::hatch::write_hatch_associations(
        &mut doc,
        &group_handles,
        std::mem::take(&mut acc.hatch_assoc),
        &mut report,
    );
    constraints::write_constraints(
        &mut doc,
        request.database,
        &group_handles,
        constraint_rows,
        &mut report,
    );

    // A `3DSOLID` carries its ACIS payload in one of two container forms, and the
    // report names the exact combination instead of leaving the choice implicit:
    //
    // * R2010 (AC1024): inline SAT text, which only ACIS 7.0 can be (an ASM 21800
    //   payload is refused by the matrix at the top of this function);
    // * R2013/R2018 (AC1027/AC1032): a binary SAB blob of the chosen ACIS version
    //   in `ACDSDATA`.
    //
    // The version is a document-wide header, so it is pinned here for a `3DSOLID`
    // in model space *or* in a written block definition.
    //
    // This is a **DXF rule only**. A DWG is always AC1032 (the DWG writer derives
    // its version from the document) precisely so the upstream writer emits the
    // AcDs section, and its payload is the binary SAB blob; the pin must never
    // fire for DWG.
    if request.format == ExportFormat::DxfText && has_solid3d {
        doc.version = request.dxf_target.dxf_version();
        if request.dxf_target.stores_sab() {
            report.notes.push(ExportDiagnostic {
                object: None,
                code: "export.note.acis_sab_dxf".into(),
                outcome: report::ExportOutcome::Note,
                message: format!(
                    "a 3DSOLID was written with its ACIS {acis} payload as a binary SAB blob \
                     (SAB header version {number}) in the DXF {container} ACDSDATA section, which \
                     is where {container} stores modeler geometry. The payload is rebuilt from the \
                     retained exact B-Rep, not the original SAT/SAB byte stream (source records, \
                     history and ACIS attributes are not retained), and no third-party CAD reader \
                     was run to verify it: only this exporter's own ACIS reader round-trips the \
                     file",
                    acis = request.acis_version.label(),
                    number = request.acis_version.number(),
                    container = request.dxf_target.dxf_version().as_str(),
                ),
            });
        } else {
            report.notes.push(ExportDiagnostic {
                object: None,
                code: "export.note.acis_sat_text_version".into(),
                outcome: report::ExportOutcome::Note,
                message: format!(
                    "a 3DSOLID was written with an inline ACIS {acis} SAT text payload (SAT header \
                     version {number}), so the whole file is written as {container} (R2010): from \
                     AC1027 (R2013) on the payload moves into a binary SAB blob in ACDSDATA, and \
                     R2010 carries SAT text only; no third-party CAD reader was run to verify the \
                     payload: only this exporter's own ACIS reader round-trips it",
                    acis = request.acis_version.label(),
                    number = request.acis_version.number(),
                    container = request.dxf_target.dxf_version().as_str(),
                ),
            });
        }
    }

    // The DWG counterpart of the note above: the payload is there, it is binary,
    // and it lives in the AcDs section rather than inline. It names the chosen
    // ACIS payload version and states the same provenance/evidence boundaries.
    //
    // Derivation, and why it is sound rather than a guess: this is decided from
    // (format, a `3DSOLID` was queued), not from acadrust's
    // `needs_acds_section()`, which is `version.r2013_plus(dxf_version)` with
    // `dxf_version == CadDocument::version` (`object_writer/mod.rs:178,570`).
    // A DWG is written from the document this function built: `CadDocument::new()`
    // is AC1032, the matrix above only admits `DxfTarget::R2018` for a DWG and the
    // pin above is `DxfText`-only, so no path lowers a DWG's version — AC1032 is
    // `r2013_plus`, hence `needs_acds_section()` is true whenever this note fires,
    // and the writer's `write_solid3d` then always takes the `write_acis_empty` +
    // `queue_sab_entry` branch (`entities.rs:5187-5198`).
    // Deriving from the bytes instead would not be cheaper: the report is built
    // before the writer runs, and the read-back tests assert the reader's
    // "AcDs: attached N SAB blob(s)" notification, which fails if this ever drifts.
    if request.format == ExportFormat::Dwg && has_solid3d {
        report.notes.push(ExportDiagnostic {
            object: None,
            code: "export.note.acis_sab_dwg".into(),
            outcome: report::ExportOutcome::Note,
            message: format!(
                "a 3DSOLID was written with its ACIS {acis} payload as a binary SAB blob (SAB \
                 header version {number}) in the DWG AC1032 AcDs (AcDsPrototype_1b) section, which \
                 is where R2013 and later store modeler geometry. The payload is rebuilt from the \
                 retained exact B-Rep, not the original SAT/SAB byte stream (source records, \
                 history and ACIS attributes are not retained), and no third-party CAD reader was \
                 run to verify it: only this exporter's own ACIS reader round-trips the file",
                acis = request.acis_version.label(),
                number = request.acis_version.number(),
            ),
        });
    }

    let bytes = match request.format {
        ExportFormat::DxfText => acadrust::io::dxf::DxfWriter::new(&doc)
            .write_to_vec()
            .map_err(|error| CadError::InvalidInput(format!("DXF write failed: {error}")))?,
        // Upstream acadrust DWG writer. The same reverse-mapped, already-lossy
        // document is the input, so DWG inherits every recorded conversion/drop.
        // The version stays the document's own AC1032 (the DXF target above is a
        // DXF-only choice: a DWG carries ACIS in the AcDs section, and the matrix
        // at the top of this function admits only R2018 for a DWG).
        // Experimental: no vendor/AutoCAD verification exists for this output.
        ExportFormat::Dwg => acadrust::DwgWriter::write_to_vec(&doc)
            .map_err(|error| CadError::InvalidInput(format!("DWG write failed: {error}")))?,
    };
    report.counts.bytes = bytes.len();
    report.finish_completeness();
    Ok((bytes, report))
}
pub(crate) fn write_units(
    doc: &mut CadDocument,
    request: &ExportRequest<'_>,
    report: &mut ExportReport,
) {
    let _ = request.space;
    let Some(units) = request.units.as_ref() else {
        report.notes.push(ExportDiagnostic {
            object: None,
            code: "export.note.units_missing".into(),
            outcome: report::ExportOutcome::Note,
            message: "no unit context supplied; $INSUNITS left at Unitless".into(),
        });
        return;
    };
    match tables::unit_insunits(&units.source) {
        Some(code) => doc.header.insertion_units = code,
        None => report.notes.push(ExportDiagnostic {
            object: None,
            code: "export.note.units".into(),
            outcome: report::ExportOutcome::Note,
            message: format!(
                "source unit {:?} has no $INSUNITS code; written as Unitless",
                units.source
            ),
        }),
    }
    // `$INSUNITS` names the source unit and nothing else: a per-document display
    // scale (`display_per_source`) is not expressible there, so a scale other
    // than 1 is stated explicitly instead of being silently dropped. The
    // coordinates are written unscaled (this exporter never rescales), so the
    // note tells the reader what the numbers mean.
    if let Some(factor) = units.display_per_source {
        if (factor - 1.0).abs() > 1e-12 {
            report.notes.push(ExportDiagnostic {
                object: None,
                code: "export.note.units_scale".into(),
                outcome: report::ExportOutcome::Note,
                message: format!(
                    "source unit {:?} is read at {factor} display unit(s) per source unit; \
                     $INSUNITS can only name the source unit, so the display scale is not \
                     written and coordinates stay in source units",
                    units.source
                ),
            });
        }
    }
}
/// Carry the drawing-global POINT display style (`$PDMODE` / `$PDSIZE`) into the
/// output document.
///
/// Both values are the database's **raw** header values (the display layer is the
/// single interpreter of the mode bits and the size's sign), and the acadrust DXF
/// writer emits both header variables from these two fields. Without this the
/// exporter wrote the writer's defaults, so a `PDMODE`/`PDSIZE` write — or an
/// imported style — was dropped by a SAVE→OPEN cycle. Nothing is converted and no
/// diagnostic is emitted: this is a preserved value, not a lossy mapping.
///
/// The boundary is still the acadrust writer plus **our own** reader (internal
/// consistency), never a vendor-compatibility claim.
pub(crate) fn write_point_display_style(doc: &mut CadDocument, database: &DrawingDatabase) {
    doc.header.point_display_mode = database.point_display_mode();
    doc.header.point_display_size = database.point_display_size();
}
