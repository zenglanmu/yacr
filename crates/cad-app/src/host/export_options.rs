//! Host-set Save-As export options: the ACIS payload version and DXF container.
//!
//! These are **not** document state: they are applied to the `ExportRequest` the
//! host builds, so they never touch `cad-db`, never bump a revision and never
//! create a history record. The defaults are the pre-selector behaviour (ACIS 7.0
//! in a R2010 DXF), so a host that never sets them writes the same bytes as
//! before.
//!
//! The container/payload matrix is enforced by the exporter itself, before any
//! writer runs (`export.acis_asm_requires_r2013`, `export.dwg_version_fixed`).
//! This module never rewrites a refused combination into an accepted one.
pub use cad_connector_acadrust::export::{AcisVersion, DxfTarget, ExportOptions};

use cad_connector_acadrust::export::{
    export_with_constraints, ExportFormat, ExportLimits, ExportReport, ExportRequest, ExportSpace,
};
use cad_connector_core::{CompatEntry, ExportOutput, ReportDirection};
use cad_domain::{CadError, CadResult, Completeness, SupportStatus};

use super::HostController;

impl HostController {
    /// Set the export options the next [`Self::export_dxf`]/[`Self::export_dwg`]
    /// uses.
    ///
    /// The value is stored verbatim; an unrepresentable combination is refused by
    /// `export` with a named error rather than silently replaced by another
    /// version.
    pub fn set_export_options(&mut self, options: ExportOptions) {
        self.export_options = options;
    }

    /// The currently configured export options.
    pub fn export_options(&self) -> ExportOptions {
        self.export_options
    }

    /// Reverse-map the active document to lossy DXF bytes plus the export report.
    ///
    /// Host-owned: the platform chooses the path and writes the bytes. This is a
    /// **Save As** whose report records every conversion/drop; a missing document
    /// is an explicit `InvalidInput`, never an empty success.
    pub fn export_dxf(&self) -> CadResult<(Vec<u8>, ExportReport)> {
        self.export_as(ExportFormat::DxfText)
    }

    /// Reverse-map the active document to **experimental** binary DWG bytes.
    ///
    /// Same document/report as [`Self::export_dxf`], written by upstream
    /// `acadrust::DwgWriter`: lossy and NOT verified against AutoCAD/vendor.
    pub fn export_dwg(&self) -> CadResult<(Vec<u8>, ExportReport)> {
        self.export_as(ExportFormat::Dwg)
    }

    /// Export the active document through the connector registry.
    ///
    /// This is the Save-As lane for every format the registry writes beyond
    /// DXF/DWG (neutral mesh, IFC4, SketchUp). The job carries the document's
    /// real [`cad_domain::UnitContext`] because the IFC and SKP writers refuse to
    /// guess a source length unit; a missing document is an explicit
    /// `InvalidInput`, never an empty success.
    ///
    /// The ACIS/DXF settings are handed over unchanged: the mesh/IFC/SKP writers
    /// ignore them, and a future shared writer must decide for itself rather than
    /// read a second copy of the host options.
    pub fn export_connector(&self, format_id: &str) -> CadResult<ExportOutput> {
        let document = self
            .application
            .workspace
            .documents
            .get(&self.document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        // DXF/DWG carry the session-owned file-level header variables
        // (`$CECOLOR`/`$CELTYPE`/`$CELWEIGHT`/`$TEXTSTYLE`/`$TEXTSIZE`) and the
        // named layer-state store (`ACAD_LAYERSTATES`). The database only holds
        // the archive/import seed, so hand the exporter a copy carrying the live
        // session values; other formats do not read them and run on the uncopied
        // database.
        let live_file_settings = self.session.persisted_file_settings();
        let live_layer_states = self.session.persisted_layer_states();
        let synced_database;
        let dxf_or_dwg = format_id == "dxf" || format_id == "dwg";
        let database = if dxf_or_dwg
            && (live_file_settings != *document.drawing.file_settings()
                || live_layer_states != *document.drawing.layer_states())
        {
            synced_database = document
                .drawing
                .with_file_settings(live_file_settings)?
                .with_layer_states(live_layer_states)?;
            &synced_database
        } else {
            document.drawing.as_ref()
        };
        let job = cad_connector_core::ExportJob {
            database,
            document_id: self.document_id,
            units: Some(&document.units),
            space: cad_connector_core::ExportSpace::Model,
            limits: cad_connector_core::ExportLimits::default(),
        };
        let settings = crate::ExportSettings {
            acis_version: self.export_options.acis_version,
            dxf_target: self.export_options.dxf_target,
        };
        let mut output = crate::ConnectorRegistry::builtin().export(format_id, &job, &settings)?;
        if !self.session.constraint_relations.is_empty() {
            let message = format!(
                "{} source constraint(s) are not written by the {} exporter",
                self.session.constraint_relations.len(),
                format_id
            );
            output.report.entries.push(CompatEntry {
                connector: output.report.connector,
                direction: ReportDirection::Export,
                level: output.report.level,
                object: None,
                type_key: Some("constraint".into()),
                status: SupportStatus::Unsupported,
                code: "export.constraint.not_implemented".into(),
                message: message.clone(),
            });
            if matches!(output.report.completeness, Completeness::Complete) {
                output.report.completeness = Completeness::Partial(vec![message]);
            }
        }
        Ok(output)
    }

    /// The one request builder shared by both formats, so they cannot drift.
    fn export_as(&self, format: ExportFormat) -> CadResult<(Vec<u8>, ExportReport)> {
        let document = self
            .application
            .workspace
            .documents
            .get(&self.document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        // A DWG is written as AC1032 by the upstream writer, whose version comes
        // from the document; the configured DXF target is a DXF-only choice, so a
        // DWG request names its own container instead of asking for a version the
        // writer would ignore (the exporter refuses any other DWG target with
        // `export.dwg_version_fixed`).
        let dxf_target = match format {
            ExportFormat::DxfText => self.export_options.dxf_target,
            ExportFormat::Dwg => DxfTarget::R2018,
        };
        // The file-level header variables and the named layer-state store are
        // session-owned while a document is open; hand the exporter a copy
        // carrying the live values (the drawing itself keeps only the
        // archive/import seed).
        let live_file_settings = self.session.persisted_file_settings();
        let live_layer_states = self.session.persisted_layer_states();
        let synced_database;
        let database = if live_file_settings != *document.drawing.file_settings()
            || live_layer_states != *document.drawing.layer_states()
        {
            synced_database = document
                .drawing
                .with_file_settings(live_file_settings)?
                .with_layer_states(live_layer_states)?;
            &synced_database
        } else {
            document.drawing.as_ref()
        };
        let request = ExportRequest {
            database,
            document_id: self.document_id,
            space: ExportSpace::Model,
            format,
            limits: ExportLimits::default(),
            units: Some(document.units.clone()),
            acis_version: self.export_options.acis_version,
            dxf_target,
        };
        let table = if self.session.constraint_relations.is_empty() {
            None
        } else {
            Some(
                crate::constraint::relations_to_table(&self.session.constraint_relations).map_err(
                    |error| CadError::InvalidInput(format!("export.constraint.invalid: {error}")),
                )?,
            )
        };
        let rows = table.as_ref().map(|table| table.rows()).unwrap_or(&[]);
        export_with_constraints(&request, rows)
    }
}
