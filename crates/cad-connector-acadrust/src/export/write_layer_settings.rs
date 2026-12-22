#![allow(unused_imports, unused_macros)]
use super::*;

/// Carry the stored Layer Settings into the DXF/DWG output document.
///
/// `VISRETAIN` maps one-to-one to acadrust's `$VISRETAIN`
/// (`doc.header.retain_xref_visibility`), which both the DXF and the DWG
/// writer emit; a `true` default keeps the writer default and a `false`
/// writes an explicit `0`. The other three stored-only values (`LAYEREVAL`,
/// `LAYERNOTIFY`, `XREFOVERRIDE`) have no header field in acadrust and are
/// **not written**: each non-default value is declared once in a
/// `export.layer_settings.not_written` Note, never silently dropped.
pub(crate) fn write_layer_settings(
    doc: &mut CadDocument,
    database: &DrawingDatabase,
    report: &mut ExportReport,
) {
    let settings = database.file_settings();
    doc.header.retain_xref_visibility = settings.visretain;
    let mut not_written: Vec<&str> = Vec::new();
    if settings.layereval != 0 {
        not_written.push("LAYEREVAL");
    }
    if settings.layernotify != 0 {
        not_written.push("LAYERNOTIFY");
    }
    if settings.xrefoverride {
        not_written.push("XREFOVERRIDE");
    }
    if !not_written.is_empty() {
        report.notes.push(ExportDiagnostic {
            object: None,
            code: "export.layer_settings.not_written".into(),
            outcome: report::ExportOutcome::Note,
            message: format!(
                "{} not written: the DXF/DWG writer has no header field for it; only VISRETAIN \
                 maps to the drawing header (`retain_xref_visibility`). These Layer Settings \
                 values round-trip in the native .ymodel archive only.",
                not_written.join(", ")
            ),
        });
    }
}
