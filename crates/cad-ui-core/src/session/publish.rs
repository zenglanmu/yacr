//! `PUBLISH PDF <path.pdf> [layout...]`: publish the chosen paper layouts to
//! one multi-page PDF.
//!
//! This is the **PDF subset** of `PUBLISH`: the destination is one path ending
//! in `.pdf`, followed by zero or more paper-space layout names in the required
//! page order (quote a name that contains spaces). With no layout arguments the
//! command publishes every non-empty paper layout in database order, exactly
//! like the existing `EXPORTPDF <path.pdf>` form. With layout arguments it
//! publishes exactly those layouts, in the given order.
//!
//! The rendering and file ownership are reused, not duplicated:
//!
//! * the host renders the bytes purely on the CPU through the same planner and
//!   vector collector `PLOT`/`EXPORTPDF` use
//!   ([`cad_host::HostCore::export_pdf_layouts_selected`] /
//!   [`cad_host::HostCore::export_pdf_layouts`]);
//! * the host strategy owns the file
//!   ([`cad_host::HostResources::write_named_file`]), so a native carrier writes
//!   atomically and a runtime without a filesystem answers the stable
//!   `unsupported-runtime: publish` marker instead of claiming a write;
//! * the drawing is never modified: no transaction, no revision bump, no
//!   history/undo entry, so the command stays Viewer-legal.
//!
//! Grammars and stable refusals (every one **before** the write, so a refusal
//! creates no file and never touches an existing one):
//!
//! * `publish.format` - the first token is not `PDF` (the other `PUBLISH`
//!   forms are named below);
//! * `publish.dsd.unsupported` / `publish.bp3.unsupported` /
//!   `publish.dwf.unsupported` / `publish.multidoc.unsupported` /
//!   `publish.background.unsupported` / `publish.log.unsupported` /
//!   `publish.plotter.unsupported` - the remaining batch-publish surfaces this
//!   build does not model;
//! * `publish.path` - missing destination, NUL, or an extension other than
//!   `.pdf`;
//! * `publish.grammar` - an unterminated quote in the typed argument;
//! * `publish.empty_layout_name` - an empty quoted layout token (`""`);
//! * `publish.option.unsupported` - a `-...` option token after the path;
//! * `publish.unknown_layout` / `publish.ambiguous_layout` - a layout name not
//!   found in the drawing or matching more than one layout;
//! * `publish.model_space` - the reserved model row (`LayoutId(0)` or the name
//!   `MODEL`) is not a page;
//! * `publish.duplicate_layout` - the same layout selected twice;
//! * `publish.empty_layout` - a selected paper layout with no paper entity and
//!   no viewport has no page to publish;
//! * `publish.no_layout` - the drawing has no non-empty paper layout (and no
//!   layout argument was given);
//! * `publish.no_document` - no drawing is open;
//! * `publish.render_failed: <reason>` - planning/collecting/rendering failed;
//! * `unsupported-runtime: publish` - this host has no filesystem for a
//!   user-named file;
//! * `publish.write_failed: <path>: <reason>` - the platform refused the atomic
//!   write.
//!
//! The command-line `-PUBLISH` spelling, bare `PUBLISH`, `AUTOPUBLISH` and the
//! other Wave 6 refusals keep their existing names in
//! `cad-app`/`cad-ui-core` and are not weakened by this subset.

use std::path::Path;

use cad_app::{CommandId, ExtendedCommandId};
use cad_domain::LayoutId;
use cad_platform::NamedFileError;

use super::diagnostics::cad_error_text;
use super::CadSession;

/// The typed `PUBLISH PDF <path.pdf> [layout...]` argument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishArguments {
    /// The destination path as typed (quotes removed by the tokenizer).
    pub path: String,
    /// The selected layout names in publishing order; empty = every non-empty
    /// paper layout in database order.
    pub layouts: Vec<String>,
}

/// Parse the typed `PUBLISH PDF <path.pdf> [layout...]` form.
///
/// The argument is tokenized quote-aware: a double-quoted token may contain
/// spaces (paths and layout names), and every other token ends at whitespace.
/// Any batch-publish form outside the PDF subset is refused with its own
/// stable code rather than being coerced into a PDF publish.
pub fn parse_publish_argument(argument: &str) -> Result<PublishArguments, String> {
    let trimmed = argument.trim();
    if trimmed.is_empty() {
        return Err(
            "publish.format: PUBLISH needs `PDF <path.pdf> [layout...]`; nothing was written"
                .into(),
        );
    }
    let tokens = crate::session::commands::split_quoted_tokens(trimmed).ok_or_else(|| {
        "publish.grammar: unterminated quote in the PUBLISH argument; nothing was written"
            .to_string()
    })?;
    let Some(format_token) = tokens.first() else {
        return Err(
            "publish.format: PUBLISH needs `PDF <path.pdf> [layout...]`; nothing was written"
                .into(),
        );
    };
    let format_key = format_token.trim().to_ascii_uppercase();
    if let Some(reason) = unsupported_publish_form(&format_key) {
        return Err(reason);
    }
    if format_key != "PDF" {
        return Err(format!(
            "publish.format: `{}` is not supported; PUBLISH publishes PDF only \
             (`PUBLISH PDF <path.pdf> [layout...]`); nothing was written",
            format_token.trim()
        ));
    }
    // A leading `-...` option before the path that names another batch form
    // (`-BACKGROUND`, `-LOG`, `-PLOTTER`, ...) keeps that form's own refusal;
    // a plain keyword there that is not a `.pdf` path (`PUBLISH PDF DWF`) also
    // names that form instead of being reported as a broken path.
    let option_reason = tokens.get(1).and_then(|token| {
        if token.starts_with('-') {
            unsupported_publish_form(token)
        } else if super::exportpdf::parse_exportpdf_argument(token).is_none() {
            unsupported_publish_form(token)
        } else {
            None
        }
    });
    if let Some(reason) = option_reason {
        return Err(reason);
    }
    let Some(path_token) = tokens.get(1) else {
        return Err(
            "publish.path: PUBLISH PDF needs one destination path ending in `.pdf` \
             (`PUBLISH PDF <path.pdf> [layout...]`); nothing was written"
                .into(),
        );
    };
    let Some(path) = super::exportpdf::parse_exportpdf_argument(path_token) else {
        return Err(format!(
            "publish.path: `{}` is not a destination path ending in `.pdf`; nothing was written",
            path_token.trim()
        ));
    };
    let mut layouts = Vec::new();
    for token in &tokens[2..] {
        if token.is_empty() {
            return Err(
                "publish.empty_layout_name: an empty layout name cannot be published; nothing \
                 was written"
                    .into(),
            );
        }
        if token.starts_with('-') && token.len() > 1 {
            let reason = unsupported_publish_form(token).unwrap_or_else(|| {
                format!(
                    "publish.option.unsupported: `{token}` is not a supported publish option; \
                     only `PUBLISH PDF <path.pdf> [layout...]` is modeled; nothing was written"
                )
            });
            return Err(reason);
        }
        layouts.push(token.clone());
    }
    Ok(PublishArguments { path, layouts })
}

/// The stable refusal for a batch-publish form outside the PDF subset, if the
/// token names one. Accepts the leading `-` of a command-line option.
fn unsupported_publish_form(token: &str) -> Option<String> {
    let key = token.trim_start_matches('-').trim().to_ascii_uppercase();
    let reason = match key.as_str() {
        "DSD" => {
            "publish.dsd.unsupported: DSD sheet-list publishing is not modeled; use \
             `PUBLISH PDF <path.pdf> [layout...]`; nothing was written"
        }
        "BP3" => {
            "publish.bp3.unsupported: BP3 batch plot files are not modeled; use \
             `PUBLISH PDF <path.pdf> [layout...]`; nothing was written"
        }
        "DWF" | "DWFX" => {
            "publish.dwf.unsupported: DWF/DWFx publishing is not modeled; this build publishes \
             PDF only (`PUBLISH PDF <path.pdf> [layout...]`); nothing was written"
        }
        "MULTIDOC" | "MULTI" | "MULTIDOCUMENT" | "MULTI-DOC" => {
            "publish.multidoc.unsupported: multi-document publishing is not modeled; one \
             drawing can be published to PDF; nothing was written"
        }
        "BACKGROUND" | "BG" => {
            "publish.background.unsupported: background publishing is not modeled; PUBLISH PDF \
             renders on the session thread; nothing was written"
        }
        "LOG" | "LOGFILE" => {
            "publish.log.unsupported: publish log files are not modeled; nothing was written"
        }
        "PLOTTER" | "PLOTTERMANAGER" => {
            "publish.plotter.unsupported: plotter/device publish is not modeled; PUBLISH PDF \
             uses the stored layout page setups; nothing was written"
        }
        _ => return None,
    };
    Some(reason.to_string())
}

/// The stable refusal for an empty/unknown/ambiguous layout argument.
fn model_reason(name: &str) -> String {
    format!(
        "publish.model_space: `{name}` is the reserved model row (layout id 0); model space is \
         not a PDF page; nothing was written"
    )
}

/// Resolve the typed layout names to authoritative layout ids, in argument
/// order, refusing unknown, ambiguous, duplicate, model-row and empty layouts.
fn resolve_selected_layouts(
    drawing: &cad_db::DrawingDatabase,
    names: &[String],
) -> Result<Vec<LayoutId>, String> {
    let layouts: Vec<&cad_db::Layout> = drawing.layouts().collect();
    let mut selected: Vec<LayoutId> = Vec::with_capacity(names.len());
    for name in names {
        if name.is_empty() {
            return Err(
                "publish.empty_layout_name: an empty layout name cannot be published; nothing \
                 was written"
                    .into(),
            );
        }
        if name.eq_ignore_ascii_case("MODEL") {
            return Err(model_reason(name));
        }
        // Exact spelling wins; otherwise a single case-insensitive match is
        // accepted. Two case-insensitive matches are an explicit refusal rather
        // than a first-match guess.
        let id = match layouts.iter().find(|layout| layout.name == *name) {
            Some(layout) if layout.id == LayoutId(0) => return Err(model_reason(name)),
            Some(layout) => layout.id,
            None => {
                let matches: Vec<&&cad_db::Layout> = layouts
                    .iter()
                    .filter(|layout| layout.name.eq_ignore_ascii_case(name))
                    .collect();
                match matches.as_slice() {
                    [] => {
                        return Err(format!(
                            "publish.unknown_layout: this drawing has no layout named `{name}`; \
                             nothing was written"
                        ))
                    }
                    [layout] => {
                        if layout.id == LayoutId(0) {
                            return Err(model_reason(name));
                        }
                        layout.id
                    }
                    _ => {
                        return Err(format!(
                            "publish.ambiguous_layout: `{name}` matches more than one layout; \
                             use the exact spelling; nothing was written"
                        ))
                    }
                }
            }
        };
        if selected.contains(&id) {
            return Err(format!(
                "publish.duplicate_layout: `{name}` names a layout that is already selected; \
                 each layout can appear once; nothing was written"
            ));
        }
        let layout = layouts
            .iter()
            .find(|layout| layout.id == id)
            .expect("the resolved layout id came from this drawing's layout table");
        let empty = drawing.layout_entities(id).is_empty() && layout.viewports.is_empty();
        if empty {
            return Err(format!(
                "publish.empty_layout: layout `{}` has no paper entity and no viewport, so it \
                 has no page to publish; nothing was written",
                layout.name
            ));
        }
        selected.push(id);
    }
    Ok(selected)
}

impl CadSession {
    /// Apply one typed `PUBLISH PDF <path.pdf> [layout...]` line.
    pub(super) fn publish_argument(&self, argument: &str, _text: &str) -> Result<(), String> {
        let parsed = match parse_publish_argument(argument) {
            Ok(parsed) => parsed,
            Err(reason) => return self.refuse_argument(reason),
        };
        // Authorize through the same gate the command layer uses before any
        // rendering or host I/O.
        if let Err(error) = self
            .core
            .controller
            .borrow()
            .session
            .authorize(CommandId::Extended(ExtendedCommandId::Publish))
        {
            return Err(cad_error_text(&error));
        }
        let export = if parsed.layouts.is_empty() {
            match self.core.export_pdf_layouts() {
                Ok(export) => export,
                Err(error) => {
                    return self.refuse_argument(format!(
                        "publish.render_failed: {}; nothing was written",
                        cad_error_text(&error)
                    ))
                }
            }
        } else {
            let ids = {
                let controller = self.core.controller.borrow();
                let Some(drawing) = controller.drawing() else {
                    return self.refuse_argument(
                        "publish.no_document: no drawing is open; nothing was written".into(),
                    );
                };
                match resolve_selected_layouts(drawing.as_ref(), &parsed.layouts) {
                    Ok(ids) => ids,
                    Err(reason) => return self.refuse_argument(reason),
                }
            };
            match self.core.export_pdf_layouts_selected(&ids) {
                Ok(export) => export,
                Err(error) => {
                    return self.refuse_argument(format!(
                        "publish.render_failed: {}; nothing was written",
                        cad_error_text(&error)
                    ))
                }
            }
        };
        if export.page_names.is_empty() {
            let skipped = skipped_suffix(&export.skipped_empty);
            return self.refuse_argument(format!(
                "publish.no_layout: this drawing has no non-empty paper-space layout to publish\
                 {skipped} (layout id 0 is the reserved model row, never a PDF page); nothing \
                 was written"
            ));
        }
        if let Err(error) = self
            .core
            .resources
            .write_named_file(Path::new(&parsed.path), &export.bytes)
        {
            return self.refuse_argument(write_reason(&parsed.path, &error));
        }
        self.core.record_command("PUBLISH");
        *self.error.borrow_mut() = None;
        let mut line = format!(
            "PUBLISH: wrote {} page(s) to {} ({} bytes) from layout(s) {}; the drawing was not \
             modified",
            export.page_names.len(),
            parsed.path,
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
            "unsupported-runtime: publish (this host has no filesystem for a user-named file; \
             PUBLISH writes nothing)"
                .to_string()
        }
        NamedFileError::Missing(reason) | NamedFileError::Unreadable(reason) => {
            format!("publish.write_failed: {path}: {reason}")
        }
    }
}
