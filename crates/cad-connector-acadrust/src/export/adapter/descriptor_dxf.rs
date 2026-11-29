#![allow(unused_imports, unused_macros)]
use super::*;

/// Descriptor of the DXF connector.
///
/// Import versions are the container range the reader accepts; export versions
/// are the `$ACADVER` targets the exporter can write. Both are documentation
/// strings and are never parsed. `lossy` is `true` because this is a **Save As**
/// of the resolved display model: colour/linetype/lineweight provenance is
/// preserved symbolically, but every other conversion and drop is reported.
///
/// `spec` is [`SpecVisibility::Public`]: the reader/writer follow Autodesk's
/// published DXF reference (see `docs/adr/0017-dimension-family.md`:349 and
/// `docs/hatch-gradient.md`:46, which settle ambiguities against it).
pub const DESCRIPTOR_DXF: ConnectorDescriptor = ConnectorDescriptor {
    id: "dxf",
    name_key: "connector.dxf.name",
    extensions: &["dxf"],
    spec: SpecVisibility::Public,
    import: Some(ImportCapability {
        versions: "AC1009..AC1032 (R12-R2018)",
        container: "dxf",
    }),
    export: Some(ExportCapability {
        versions: "AC1024/AC1027/AC1032 (R2010/R2013/R2018)",
        level: FidelityLevel::L1,
        lossy: true,
        experimental: false,
    }),
    declared_classes: &[
        "AcDbLine",
        "AcDbPolyline",
        "AcDbCircle",
        "AcDbArc",
        "AcDbEllipse",
        "AcDbSpline",
        "AcDbText",
        "AcDbMText",
        "AcDbHatch",
        "AcDbDimension",
        "AcDbBlockReference",
        "AcDb3dSolid",
    ],
};
/// Descriptor of the DWG connector.
///
/// The reader covers the AC1014..AC1032 containers this repository has build
/// evidence for. The writer is the upstream `acadrust::DwgWriter`, always
/// AC1032, and is **experimental**: the only evidence is a synthetic acadrust
/// self-roundtrip, never a vendor opening the file.
///
/// `spec` is [`SpecVisibility::ReverseEngineered`]: the DWG container is read by
/// the independent `acadrust` implementation
/// (`THIRD_PARTY_NOTICES.md`:3-5) — no published DWG specification is used
/// anywhere in this repository — and `docs/compatibility.md`:138 records the
/// writer as experimental with vendor/AutoCAD NOT VERIFIED.
pub const DESCRIPTOR_DWG: ConnectorDescriptor = ConnectorDescriptor {
    id: "dwg",
    name_key: "connector.dwg.name",
    extensions: &["dwg"],
    spec: SpecVisibility::ReverseEngineered,
    import: Some(ImportCapability {
        versions: "AC1014..AC1032",
        container: "dwg",
    }),
    export: Some(ExportCapability {
        versions: "AC1032 (R2018), experimental",
        level: FidelityLevel::L1,
        lossy: true,
        experimental: true,
    }),
    declared_classes: DESCRIPTOR_DXF.declared_classes,
};
/// The existing DXF/DWG writer behind the shared [`Exporter`] contract.
///
/// Held by value: it is the ACIS payload version plus the DXF container choice
/// (the same two fields as `ExportOptions`), not document state.
pub struct AcadrustExporter {
    format: ExportFormat,
    acis_version: AcisVersion,
    dxf_target: DxfTarget,
}
impl AcadrustExporter {
    /// Build an exporter for `format` with the caller's payload/container choice.
    pub fn new(format: ExportFormat, acis_version: AcisVersion, dxf_target: DxfTarget) -> Self {
        AcadrustExporter {
            format,
            acis_version,
            dxf_target,
        }
    }

    /// The container this exporter writes.
    pub fn format(&self) -> ExportFormat {
        self.format
    }
}
impl Connector for AcadrustExporter {
    fn descriptor(&self) -> &'static ConnectorDescriptor {
        descriptor_for(self.format)
    }
}
impl Exporter for AcadrustExporter {
    fn descriptor(&self) -> &'static ConnectorDescriptor {
        descriptor_for(self.format)
    }

    fn format_id(&self) -> &'static str {
        self.format.extension()
    }

    fn export(&self, format_id: &'static str, job: &ExportJob<'_>) -> CadResult<ExportOutput> {
        // The registry key must name the container this exporter actually
        // writes. Accepting another key would stamp a descriptor into the report
        // that does not describe the bytes, so the mismatch is refused by name.
        if format_id != self.format.extension() {
            return Err(CadError::Unsupported(format!(
                "export.{format_id}.mismatched_descriptor: exporter writes {}",
                self.format.extension()
            )));
        }
        // The shared job and the writer's request are deliberately mapped field
        // by field: no limit or unit is invented, and `None` units stay `None`
        // (the writer then leaves `$INSUNITS` unset and says so in a note).
        let space = match job.space {
            CoreExportSpace::Model => ExportSpace::Model,
        };
        let limits = ExportLimits {
            max_output_entities: job.limits.max_output_entities,
            max_explode_depth: job.limits.max_explode_depth,
        };
        let (bytes, report) = export(&ExportRequest {
            database: job.database,
            document_id: job.document_id,
            space,
            format: self.format,
            limits,
            units: job.units.cloned(),
            acis_version: self.acis_version,
            dxf_target: self.dxf_target,
        })?;
        Ok(ExportOutput {
            bytes,
            report: compat_report(format_id, &report),
        })
    }
}
/// The descriptor of one writer container.
pub(crate) fn descriptor_for(format: ExportFormat) -> &'static ConnectorDescriptor {
    match format {
        ExportFormat::DxfText => &DESCRIPTOR_DXF,
        ExportFormat::Dwg => &DESCRIPTOR_DWG,
    }
}
/// Convert the writer's own report into the shared one.
///
/// `connector` is the validated registry key (`"dxf"`/`"dwg"`), the same string
/// the exporter's descriptor declares as its id.
pub(crate) fn compat_report(connector: &'static str, report: &ExportReport) -> CompatReport {
    let mut entries = Vec::with_capacity(report.entries.len() + report.notes.len());
    for entry in &report.entries {
        entries.push(CompatEntry {
            connector,
            direction: ReportDirection::Export,
            level: FidelityLevel::L1,
            object: entry.object,
            type_key: None,
            status: entry_status(entry.outcome),
            // The writer's own stable marker is the contract and is copied
            // verbatim; status came only from the recorded outcome.
            code: entry.code.clone(),
            message: entry.message.clone(),
        });
    }
    for note in &report.notes {
        entries.push(CompatEntry {
            connector,
            direction: ReportDirection::Export,
            level: FidelityLevel::L1,
            object: note.object,
            type_key: None,
            // A note states a provenance fact or an evidence boundary. It is not
            // a verified conversion and not a loss, so it does not change the
            // verdict below.
            status: entry_status(note.outcome),
            code: note.code.clone(),
            message: note.message.clone(),
        });
    }
    CompatReport {
        connector,
        direction: ReportDirection::Export,
        level: FidelityLevel::L1,
        counts: CompatCounts {
            exact: report.counts.exact,
            converted: report.counts.converted,
            dropped: report.counts.dropped,
            bytes: report.counts.bytes,
        },
        entries,
        // The writer reports per-geometry outcomes, not an entity capability
        // table; an empty list is honest, not "everything verified".
        capabilities: Vec::new(),
        completeness: report.completeness.clone(),
    }
}
/// Status for one writer diagnostic, from its recorded outcome.
///
/// The report's aggregate drop count is deliberately not consulted: one drop
/// elsewhere must never relabel a conversion as `Unsupported`.
pub(crate) fn entry_status(outcome: ExportOutcome) -> SupportStatus {
    match outcome {
        ExportOutcome::Converted => SupportStatus::Partial,
        ExportOutcome::Dropped => SupportStatus::Unsupported,
        ExportOutcome::Note => SupportStatus::Unverified,
    }
}
