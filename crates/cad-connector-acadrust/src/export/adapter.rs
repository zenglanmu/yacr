//! Adapter from the shared export contract onto the existing DXF/DWG writer.
//!
//! The writer itself ([`super::export`]) is unchanged: this module only builds
//! its [`ExportRequest`](super::ExportRequest) from a shared
//! [`ExportJob`](cad_connector_core::ExportJob) and converts the writer's own
//! [`ExportReport`](super::ExportReport) into the format-neutral
//! [`CompatReport`](cad_connector_core::CompatReport).
//!
//! # Per-entry status comes from the recorded outcome, never from the code
//!
//! The legacy report records one [`ExportDiagnostic`](super::ExportDiagnostic)
//! per converted or dropped geometry plus its global notes, and keeps the
//! *counts* separately. Each diagnostic now carries the
//! [`ExportOutcome`](super::ExportOutcome) of the decision that produced it, so
//! this adapter reads the status straight from that field:
//!
//! * [`ExportOutcome::Converted`] → `Partial` (a reported approximation);
//! * [`ExportOutcome::Dropped`] → `Unsupported` (a named loss);
//! * [`ExportOutcome::Note`] → `Unverified` (a provenance fact or an evidence
//!   boundary, not a per-geometry verdict).
//!
//! A code namespace cannot carry this. The ACIS payload writer's own `acis.*`
//! codes name a conversion when a refused body is written as its display mesh
//! (`export/body.rs`) and a drop when it has no display geometry at all;
//! `export.xclip_*` codes are drops while `export.converted.*` codes are
//! conversions. The outcome is therefore recorded at the decision site and is
//! copied verbatim here; this module never re-derives it from the string.
//!
//! Status is **per entry** and never considers the report's aggregate counts: a
//! conversion sharing a report with an unrelated drop must not be upgraded to
//! `Unsupported`. `Exact` geometries emit no diagnostic at all; they exist only
//! in `counts.exact`, so no entry is ever `Verified`.

#![allow(unused_imports, unused_macros)]
use cad_connector_core::{
    CompatCounts, CompatEntry, CompatReport, Connector, ConnectorDescriptor, ExportCapability,
    ExportJob, ExportOutput, ExportSpace as CoreExportSpace, Exporter, FidelityLevel,
    ImportCapability, ReportDirection, SpecVisibility,
};
use cad_domain::{CadError, CadResult, SupportStatus};

use super::{
    export, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportOutcome, ExportReport,
    ExportRequest, ExportSpace,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::accumulator::ExportAccumulator;
    use crate::export::report::ExportDiagnostic;
    use cad_connector_core::ExportLimits as CoreExportLimits;
    use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
    use cad_domain::{
        Completeness, DatabaseId, DocumentId, EntityId, LayerId, ObjectId, Point3, Revision,
        SemanticGeometry, SpaceId,
    };

    fn one_line_db() -> DrawingDatabase {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .unwrap();
        builder
            .insert_entity(DbEntity {
                object: DbObject {
                    id: ObjectId(1),
                    type_key: "AcDbLine".into(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: EntityId(1),
                layer: LayerId(0),
                space: SpaceId::Model,
                geometry: SemanticGeometry::Line {
                    start: Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    end: Point3 {
                        x: 10.0,
                        y: 0.0,
                        z: 0.0,
                    },
                },
                draw_order: 0,
            })
            .unwrap();
        builder.finish().unwrap()
    }

    /// Build the writer's own report from a hand-driven accumulator, so the
    /// status tests run against the exact record the writer emits without a
    /// full export.
    fn report_from(acc: &mut ExportAccumulator) -> ExportReport {
        let mut report = ExportReport {
            format: ExportFormat::DxfText,
            counts: acc.counts,
            entries: std::mem::take(&mut acc.entries),
            notes: std::mem::take(&mut acc.notes),
            completeness: Completeness::Complete,
        };
        report.finish_completeness();
        report
    }

    #[test]
    fn status_follows_the_recorded_outcome() {
        assert_eq!(
            entry_status(ExportOutcome::Converted),
            SupportStatus::Partial
        );
        assert_eq!(
            entry_status(ExportOutcome::Dropped),
            SupportStatus::Unsupported
        );
        assert_eq!(entry_status(ExportOutcome::Note), SupportStatus::Unverified);
    }

    /// `export/body.rs` reports the ACIS refusal code as a **drop** on the
    /// empty-body path and as a **conversion** when the same body is written as
    /// its display mesh. The status must follow the recorded outcome, so a drop
    /// is never `Partial` merely because its code is also used for conversions.
    #[test]
    fn a_dropped_entry_is_unsupported_even_when_it_shares_a_converted_code() {
        const CODE: &str = "acis.curved_face_not_written";
        let mut acc = ExportAccumulator::new();
        acc.record_dropped_code(
            Some(ObjectId(7)),
            CODE,
            vec!["3D body has no display mesh or edge polylines to write".into()],
        );
        acc.record_converted_code(
            Some(ObjectId(8)),
            CODE,
            vec!["body written as its display polyface mesh".into()],
        );
        let report = report_from(&mut acc);
        assert_eq!(report.counts.dropped, 1);
        assert_eq!(report.counts.converted, 1);

        let compat = compat_report("dxf", &report);
        assert!(compat.counts.dropped > 0);
        let status_of = |object: ObjectId| {
            compat
                .entries
                .iter()
                .find(|entry| entry.object == Some(object))
                .unwrap_or_else(|| panic!("no entry for {object:?}"))
                .status
        };
        let dropped = status_of(ObjectId(7));
        assert_eq!(dropped, SupportStatus::Unsupported);
        assert_ne!(dropped, SupportStatus::Partial);
        assert_eq!(status_of(ObjectId(8)), SupportStatus::Partial);
        assert!(
            compat
                .entries
                .iter()
                .any(|entry| entry.status == SupportStatus::Unsupported),
            "a report with counts.dropped > 0 must carry an Unsupported entry"
        );
    }

    #[test]
    fn notes_are_unverified() {
        let mut acc = ExportAccumulator::new();
        acc.notes.push(ExportDiagnostic {
            object: None,
            code: "export.note.units_missing".into(),
            message: "no unit context supplied".into(),
            outcome: ExportOutcome::Note,
        });
        let report = report_from(&mut acc);
        let compat = compat_report("dxf", &report);
        assert_eq!(compat.entries.len(), 1);
        assert_eq!(compat.entries[0].status, SupportStatus::Unverified);
        // A note is not a loss, so it never moves the aggregate verdict.
        assert_eq!(compat.counts.dropped, 0);
        assert_eq!(compat.counts.converted, 0);
    }

    #[test]
    fn a_mismatched_format_id_is_refused_by_name() {
        let database = one_line_db();
        let exporter = AcadrustExporter::new(
            ExportFormat::DxfText,
            AcisVersion::default(),
            DxfTarget::default(),
        );
        let error = exporter
            .export(
                "dwg",
                &ExportJob {
                    database: &database,
                    document_id: DocumentId(1),
                    units: None,
                    space: CoreExportSpace::Model,
                    limits: CoreExportLimits::default(),
                },
            )
            .expect_err("a DXF exporter must not accept the DWG registry key");
        match error {
            CadError::Unsupported(message) => assert_eq!(
                message,
                "export.dwg.mismatched_descriptor: exporter writes dxf"
            ),
            other => panic!("expected Unsupported, got {other:?}"),
        }
    }

    #[test]
    fn dxf_export_produces_bytes_and_a_shared_report() {
        let database = one_line_db();
        let exporter = AcadrustExporter::new(
            ExportFormat::DxfText,
            AcisVersion::default(),
            DxfTarget::default(),
        );
        let output = exporter
            .export(
                "dxf",
                &ExportJob {
                    database: &database,
                    document_id: DocumentId(1),
                    units: None,
                    space: CoreExportSpace::Model,
                    limits: CoreExportLimits::default(),
                },
            )
            .expect("a one-line model exports");
        assert!(!output.bytes.is_empty(), "the writer produced no bytes");
        assert_eq!(output.report.connector, "dxf");
        assert_eq!(output.report.direction, ReportDirection::Export);
        assert_eq!(output.report.level, FidelityLevel::L1);
        assert_eq!(output.report.counts.exact, 1);
        assert_eq!(output.report.counts.dropped, 0);
        assert_eq!(output.report.counts.bytes, output.bytes.len());
        assert!(
            !matches!(output.report.completeness, Completeness::Unverified),
            "the completeness verdict is carried over, not invented"
        );
        // `units: None` must stay a declared boundary, not a silent unit.
        assert!(
            output
                .report
                .entries
                .iter()
                .any(|entry| entry.code == "export.note.units_missing"),
            "the missing unit context must be reported with its own stable code"
        );
        for entry in &output.report.entries {
            assert_eq!(entry.connector, "dxf");
            assert_eq!(entry.direction, ReportDirection::Export);
        }
        assert_eq!(exporter.format_id(), "dxf");
        // Both `Connector` and `Exporter` expose `descriptor`; the name is the
        // same on purpose, so the test names the trait explicitly.
        assert_eq!(Exporter::descriptor(&exporter).id, "dxf");
        assert_eq!(Connector::descriptor(&exporter).id, "dxf");
    }

    #[test]
    fn dwg_export_reports_the_experimental_gap_instead_of_silence() {
        let database = one_line_db();
        let exporter =
            AcadrustExporter::new(ExportFormat::Dwg, AcisVersion::default(), DxfTarget::R2018);
        let output = exporter
            .export(
                "dwg",
                &ExportJob {
                    database: &database,
                    document_id: DocumentId(1),
                    units: None,
                    space: CoreExportSpace::Model,
                    limits: CoreExportLimits::default(),
                },
            )
            .expect("a one-line model exports");
        assert!(!output.bytes.is_empty());
        assert_eq!(output.report.connector, "dwg");
        assert!(
            output
                .report
                .entries
                .iter()
                .any(|entry| entry.code == "export.note.dwg_experimental"),
            "the DWG evidence boundary must stay in the report"
        );
    }
}
mod descriptor_dxf;
pub(crate) use descriptor_dxf::{compat_report, descriptor_for, entry_status};
pub use descriptor_dxf::{AcadrustExporter, DESCRIPTOR_DWG, DESCRIPTOR_DXF};
