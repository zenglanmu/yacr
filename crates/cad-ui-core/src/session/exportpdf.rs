//! `EXPORTPDF <path.pdf>`: write every non-empty paper layout to one PDF.
//!
//! The typed form is the file half of the command (a bare `EXPORTPDF` keeps its
//! read-only report and opens the chrome's path prompt): the destination is one
//! path ending in `.pdf`, and the session writes **one multi-page PDF** whose
//! pages are the drawing's non-empty paper-space layouts, in layout order. Each
//! page uses that layout's own page setup (paper, margins, rotation and scale)
//! through the same planner and vector collector `PLOT` uses; the reserved
//! model row is never a page, and model-space geometry appears only through a
//! paper layout's viewports. A paper layout with no paper entity and no
//! viewport is skipped and named in the report.
//!
//! The division of ownership matches `TABLEEXPORT`/`BOMEXPORT`:
//!
//! * the session owns the grammar and authorizes the command through the
//!   command layer;
//! * the host renders the bytes purely on the CPU
//!   ([`cad_host::HostCore::export_pdf_layouts`]);
//! * the host strategy owns the file
//!   ([`cad_host::HostResources::write_named_file`]), so a native carrier writes
//!   atomically (temp file + rename) and a runtime without a filesystem answers
//!   the stable `unsupported-runtime: exportpdf` marker instead of claiming a
//!   write.
//!
//! Stable refusals, every one **before** the write (so a refusal creates no file
//! and never touches an existing one):
//!
//! * `exportpdf.path` - missing destination, NUL, or an extension other than
//!   `.pdf`;
//! * `exportpdf.no_layout` - the drawing has no non-empty paper-space layout
//!   (model space alone is not a page); skipped empty layouts are named;
//! * `exportpdf.render_failed: <reason>` - planning/collecting/rendering failed;
//! * `unsupported-runtime: exportpdf` - this host has no filesystem for a
//!   user-named file;
//! * `exportpdf.write_failed: <path>: <reason>` - the platform refused the
//!   atomic write (missing directory, permissions, size bound).
//!
//! A successful export reports the path, written byte count, page count and
//! layout names on the status line, plus the skipped empty layouts and any
//! vector diagnostics (a non-zero count means the PDF is partial). It never
//! modifies the drawing: no transaction, no revision bump, no history/undo
//! entry, and it is therefore Viewer-legal like the other read-only exports.

use std::path::Path;

use cad_app::{CommandId, ExtendedCommandId};
use cad_platform::NamedFileError;

use super::diagnostics::cad_error_text;
use super::CadSession;

/// Parse `EXPORTPDF <path.pdf>`: the whole trimmed remainder is the path.
///
/// The path is one argument, so it may contain spaces. The `.pdf` extension is
/// required by name: a destination with another extension would make the writer
/// guess a format, so it is refused here instead.
pub fn parse_exportpdf_argument(argument: &str) -> Option<String> {
    let path = argument.trim();
    if path.is_empty() || path.contains('\0') {
        return None;
    }
    let extension = Path::new(path).extension()?.to_str()?;
    extension
        .eq_ignore_ascii_case("pdf")
        .then(|| path.to_string())
}

/// The stable refusal for an argument outside the `EXPORTPDF` grammar.
pub fn exportpdf_path_reason(text: &str) -> String {
    format!(
        "exportpdf.path: `{}` has no destination path; EXPORTPDF needs one path ending in `.pdf` \
         (`EXPORTPDF <path.pdf>` exports every non-empty paper layout to one multi-page PDF)",
        text.trim()
    )
}

impl CadSession {
    /// Apply one typed `EXPORTPDF <path.pdf>` line.
    pub(super) fn exportpdf_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(path) = parse_exportpdf_argument(argument) else {
            return self.refuse_argument(exportpdf_path_reason(text));
        };
        // Authorize through the same gate the command layer uses before any
        // rendering or host I/O.
        if let Err(error) = self
            .core
            .controller
            .borrow()
            .session
            .authorize(CommandId::Extended(ExtendedCommandId::ExportPdf))
        {
            return Err(cad_error_text(&error));
        }
        let export = match self.core.export_pdf_layouts() {
            Ok(export) => export,
            Err(error) => {
                return self.refuse_argument(format!(
                    "exportpdf.render_failed: {}; nothing was written",
                    cad_error_text(&error)
                ))
            }
        };
        if export.page_names.is_empty() {
            let skipped = skipped_suffix(&export.skipped_empty);
            return self.refuse_argument(format!(
                "exportpdf.no_layout: this drawing has no non-empty paper-space layout to \
                 export{skipped} (layout id 0 is the reserved model row, never a PDF page); nothing \
                 was written"
            ));
        }
        if let Err(error) = self
            .core
            .resources
            .write_named_file(Path::new(&path), &export.bytes)
        {
            return self.refuse_argument(write_reason(&path, &error));
        }
        self.core.record_command("EXPORTPDF");
        *self.error.borrow_mut() = None;
        let mut line = format!(
            "EXPORTPDF: wrote {} page(s) to {path} ({} bytes) from layout(s) {}; the drawing was \
             not modified",
            export.page_names.len(),
            export.bytes.len(),
            export.page_names.join(", "),
        );
        if !export.skipped_empty.is_empty() {
            line.push_str(&format!(
                "; skipped {} empty paper layout(s): {}",
                export.skipped_empty.len(),
                export.skipped_empty.join(", "),
            ));
        }
        if export.dropped > 0 {
            line.push_str(&format!(
                "; {} vector item(s) were reported as not representable, so the PDF is partial",
                export.dropped,
            ));
        }
        let _ = self.core.set_external_status(line);
        Ok(())
    }
}

fn skipped_suffix(skipped_empty: &[String]) -> String {
    if skipped_empty.is_empty() {
        String::new()
    } else {
        format!(
            "; skipped {} empty paper layout(s): {}",
            skipped_empty.len(),
            skipped_empty.join(", "),
        )
    }
}

/// The stable refusal for a failed write, or the host-less runtime marker.
fn write_reason(path: &str, error: &NamedFileError) -> String {
    match error {
        NamedFileError::Unavailable => {
            "unsupported-runtime: exportpdf (this host has no filesystem for a user-named file; \
             EXPORTPDF writes nothing)"
                .to_string()
        }
        NamedFileError::Missing(reason) | NamedFileError::Unreadable(reason) => {
            format!("exportpdf.write_failed: {path}: {reason}")
        }
    }
}
