//! `PUBLISH PDF <path.pdf> [layout...]` and the current-drawing
//! `PUBLISH DSD <path.dsd> PDF <path.pdf>` subset.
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
//! * `publish.dsd.unsupported` (the `-DSD` spelling and stray DSD tokens) /
//!   `publish.bp3.unsupported` /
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
//! # `PUBLISH DSD <path.dsd> PDF <path.pdf>` (current drawing only)
//!
//! The DSD form is a strict single-document subset of the reference Publish
//! dialog's *Load Sheet List*: the sheet list is parsed read-only with
//! `cad_app::dsd`, and the pages are written in the DSD's sheet order only
//! when **every** sheet can be confirmed to belong to the open drawing:
//!
//! * the open document must have a confirmed local `.dwg` source path (the
//!   host's recorded opened source target; nothing is guessed from the display
//!   name);
//! * every sheet's `DWG=` must normalize to exactly that path, and a present
//!   `OriginalSheetPath=` must confirm the same path;
//! * every sheet's `Setup=` must be empty (a named page setup is never
//!   silently ignored);
//! * `Has3DDWF` / `3DDWFOptions` must not ask for the 3D DWF publisher;
//! * every `Layout=` must exist, be non-empty, not be the model row, and appear
//!   once, in the drawing's layout table.
//!
//! `[Target]` (`Type=`, `DWF=`, `OUT=`) and `[SheetSet Properties]` publish
//! options are **not applied**: the typed command names the PDF destination,
//! and the status line says so. No `.csv` publish log is written (the
//! `-PUBLISH` log semantics are not modeled). Sheet-list refusals:
//!
//! * `publish.dsd.grammar` - missing/extra tokens; the form is exactly
//!   `PUBLISH DSD <path.dsd> PDF <path.pdf>`;
//! * `publish.dsd.path` - empty, control-containing or non-`.dsd` sheet-list
//!   path (`publish.bp3.unsupported` for a `.bp3` file);
//! * `publish.dsd.not_found` / `publish.dsd.unreadable` - the host refused the
//!   read; `unsupported-runtime: publish` when this host has no filesystem;
//! * `publish.dsd.*` parser refusals - malformed, duplicate or missing DSD
//!   sections/keys (`publish.dsd.malformed`, `duplicate_section`,
//!   `duplicate_key`, `missing_section`, `missing_key`, `no_sheets`,
//!   `no_sections`, `not_utf8`, `too_large`, `line_too_long`,
//!   `too_many_sections`);
//! * `publish.dsd.document_unconfirmed` - no confirmed current `.dwg` path;
//! * `publish.dsd.foreign_dwg` - a sheet names a different drawing;
//! * `publish.dsd.setup_unsupported` - a sheet names a page setup;
//! * `publish.dsd.3ddwf_unsupported` - a sheet or option asks for 3D DWF;
//! * `publish.dsd.model_space` / `missing_layout` / `ambiguous_layout` /
//!   `duplicate_layout` / `empty_layout` - the layout cannot become a page.
//!
//! Everything is refused before rendering and before the write, the drawing is
//! never modified (no transaction/revision/history entry), and the PDF bytes
//! come from the same [`cad_host::HostCore::export_pdf_layouts_selected`] and
//! `write_named_file` channel as `PUBLISH PDF`.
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

/// The typed `PUBLISH` arguments: the PDF subset or the current-drawing DSD
/// subset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PublishArguments {
    /// `PUBLISH PDF <path.pdf> [layout...]`.
    Pdf {
        /// The destination path as typed (quotes removed by the tokenizer).
        path: String,
        /// The selected layout names in publishing order; empty = every
        /// non-empty paper layout in database order.
        layouts: Vec<String>,
    },
    /// `PUBLISH DSD <path.dsd> PDF <path.pdf>` (current drawing only).
    Dsd {
        /// The DSD sheet-list path as typed.
        sheet_list: String,
        /// The PDF destination path as typed.
        pdf_path: String,
    },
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
    if format_key == "DSD" {
        return parse_dsd_publish_argument(&tokens);
    }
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
    Ok(PublishArguments::Pdf { path, layouts })
}

/// The stable refusal for a DSD sheet-list path that cannot be used.
fn parse_dsd_path_argument(token: &str) -> Result<String, String> {
    let trimmed = token.trim();
    if trimmed.is_empty() {
        return Err(
            "publish.dsd.path: an empty sheet-list path cannot be used; nothing was written".into(),
        );
    }
    if trimmed.chars().any(char::is_control) {
        return Err(format!(
            "publish.dsd.path: `{trimmed}` contains a control character; nothing was written"
        ));
    }
    let name = trimmed.rsplit(['/', '\\']).next().unwrap_or(trimmed);
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".bp3") {
        return Err(
            "publish.bp3.unsupported: BP3 batch plot files are not modeled; use `PUBLISH DSD \
             <path.dsd> PDF <path.pdf>`; nothing was written"
                .into(),
        );
    }
    if !lower.ends_with(".dsd") {
        return Err(format!(
            "publish.dsd.path: `{trimmed}` is not a destination ending in `.dsd`; nothing was \
             written"
        ));
    }
    Ok(trimmed.to_string())
}

/// Parse `PUBLISH DSD <path.dsd> PDF <path.pdf>`: exactly two paths and the
/// `PDF` keyword, quote-aware (the tokens already come from the shared
/// tokenizer). No other output form or option is accepted.
fn parse_dsd_publish_argument(tokens: &[String]) -> Result<PublishArguments, String> {
    const FORM: &str = "PUBLISH DSD <path.dsd> PDF <path.pdf>";
    let grammar =
        |detail: &str| format!("publish.dsd.grammar: `{FORM}` {detail}; nothing was written");
    let Some(dsd_token) = tokens.get(1) else {
        return Err(grammar("needs a .dsd sheet-list path"));
    };
    let sheet_list = parse_dsd_path_argument(dsd_token)?;
    let Some(keyword) = tokens.get(2) else {
        return Err(grammar("needs `PDF <path.pdf>` after the sheet-list path"));
    };
    if !keyword.trim().eq_ignore_ascii_case("PDF") {
        if let Some(reason) = unsupported_publish_form(keyword) {
            return Err(reason);
        }
        return Err(grammar(
            "the only supported output form is `PDF <path.pdf>`",
        ));
    }
    let Some(pdf_token) = tokens.get(3) else {
        return Err(grammar("needs a destination path ending in `.pdf`"));
    };
    let Some(pdf_path) = super::exportpdf::parse_exportpdf_argument(pdf_token) else {
        return Err(format!(
            "publish.path: `{}` is not a destination path ending in `.pdf`; nothing was written",
            pdf_token.trim()
        ));
    };
    if let Some(extra) = tokens.get(4) {
        if extra.is_empty() {
            return Err(grammar("an empty token is not supported"));
        }
        if extra.starts_with('-') && extra.len() > 1 {
            let reason = unsupported_publish_form(extra).unwrap_or_else(|| {
                format!(
                    "publish.option.unsupported: `{extra}` is not a supported publish option; \
                     only `{FORM}` is modeled; nothing was written"
                )
            });
            return Err(reason);
        }
        return Err(grammar(&format!("unexpected extra token `{extra}`")));
    }
    Ok(PublishArguments::Dsd {
        sheet_list,
        pdf_path,
    })
}

/// The stable refusal for a batch-publish form outside the PDF subset, if the
/// token names one. Accepts the leading `-` of a command-line option.
fn unsupported_publish_form(token: &str) -> Option<String> {
    let key = token.trim_start_matches('-').trim().to_ascii_uppercase();
    let reason = match key.as_str() {
        "DSD" => {
            "publish.dsd.unsupported: a DSD sheet list needs the typed form \
             `PUBLISH DSD <path.dsd> PDF <path.pdf>` (current drawing only); nothing was written"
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
    /// Apply one typed `PUBLISH` line (the PDF subset or the current-drawing
    /// DSD subset).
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
        match parsed {
            PublishArguments::Pdf { path, layouts } => self.publish_pdf_subset(path, layouts),
            PublishArguments::Dsd {
                sheet_list,
                pdf_path,
            } => self.publish_dsd_subset(&sheet_list, &pdf_path),
        }
    }

    /// The existing `PUBLISH PDF <path.pdf> [layout...]` subset.
    fn publish_pdf_subset(&self, path: String, layouts: Vec<String>) -> Result<(), String> {
        let export = if layouts.is_empty() {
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
                match resolve_selected_layouts(drawing.as_ref(), &layouts) {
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
            .write_named_file(Path::new(&path), &export.bytes)
        {
            return self.refuse_argument(write_reason(&path, &error));
        }
        self.core.record_command("PUBLISH");
        *self.error.borrow_mut() = None;
        let mut line = format!(
            "PUBLISH: wrote {} page(s) to {} ({} bytes) from layout(s) {}; the drawing was not \
             modified",
            export.page_names.len(),
            path,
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

    /// The current-drawing `PUBLISH DSD <path.dsd> PDF <path.pdf>` subset.
    ///
    /// Every sheet must be confirmed to belong to the open `.dwg` document and
    /// name a unique non-empty non-model layout with an empty `Setup`; only
    /// then does it publish those layouts in DSD order through the same
    /// renderer and atomic write as `PUBLISH PDF`. Any refusal happens before
    /// rendering or writing, and the drawing is never modified.
    fn publish_dsd_subset(&self, sheet_list: &str, pdf_path: &str) -> Result<(), String> {
        let current_dwg = {
            let controller = self.core.controller.borrow();
            if controller.drawing().is_none() {
                return self.refuse_argument(
                    "publish.no_document: no drawing is open; nothing was written".into(),
                );
            }
            drop(controller);
            let Some(path) = self.core.opened_source_path() else {
                return self.refuse_argument(
                    "publish.dsd.document_unconfirmed: the open document has no confirmed local \
                     source path, so DSD sheets cannot be confirmed to match it; this build \
                     publishes only DSD sheets from the current drawing; nothing was written"
                        .into(),
                );
            };
            let Some(normalized) = cad_app::dsd::normalize_drawing_path(&path.to_string_lossy())
            else {
                return self.refuse_argument(
                    "publish.dsd.document_unconfirmed: the open document's source path cannot \
                     be compared reliably; nothing was written"
                        .into(),
                );
            };
            if !cad_app::dsd::normalized_path_is_dwg(&normalized) {
                return self.refuse_argument(
                    "publish.dsd.document_unconfirmed: the open document was not opened from a \
                     .dwg file, so DSD sheets cannot be confirmed to match it; nothing was \
                     written"
                        .into(),
                );
            }
            normalized
        };
        let bytes =
            match self.core.resources.read_named_file(Path::new(sheet_list)) {
                Ok(bytes) => bytes,
                Err(NamedFileError::Unavailable) => return self.refuse_argument(
                    "unsupported-runtime: publish (this host has no filesystem for a user-named \
                     file; PUBLISH DSD reads the sheet list and writes nothing)"
                        .into(),
                ),
                Err(NamedFileError::Missing(reason)) => {
                    return self.refuse_argument(format!(
                        "publish.dsd.not_found: {sheet_list}: {reason}; nothing was written"
                    ))
                }
                Err(NamedFileError::Unreadable(reason)) => {
                    return self.refuse_argument(format!(
                        "publish.dsd.unreadable: {sheet_list}: {reason}; nothing was written"
                    ))
                }
            };
        let document = match cad_app::dsd::parse_dsd(&bytes) {
            Ok(document) => document,
            Err(reason) => return self.refuse_argument(format!("{reason}; nothing was written")),
        };
        let ids = {
            let controller = self.core.controller.borrow();
            let Some(drawing) = controller.drawing() else {
                return self.refuse_argument(
                    "publish.no_document: no drawing is open; nothing was written".into(),
                );
            };
            match resolve_dsd_sheets(drawing.as_ref(), &document, &current_dwg) {
                Ok(ids) => ids,
                Err(reason) => return self.refuse_argument(reason),
            }
        };
        let export = match self.core.export_pdf_layouts_selected(&ids) {
            Ok(export) => export,
            Err(error) => {
                return self.refuse_argument(format!(
                    "publish.render_failed: {}; nothing was written",
                    cad_error_text(&error)
                ))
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
            .write_named_file(Path::new(pdf_path), &export.bytes)
        {
            return self.refuse_argument(write_reason(pdf_path, &error));
        }
        self.core.record_command("PUBLISH");
        *self.error.borrow_mut() = None;
        let sheet_names: Vec<&str> = document
            .sheets
            .iter()
            .map(|sheet| sheet.sheet_name.as_str())
            .collect();
        let mut line = format!(
            "PUBLISH: wrote {} page(s) to {} ({} bytes) from DSD sheet list {} in DSD order \
             (sheet(s) {}; layout(s) {}); the drawing was not modified; DSD [Target] \
             (Type={}) and publish options were ignored; no publish log (.csv) was written",
            export.page_names.len(),
            pdf_path,
            export.bytes.len(),
            sheet_list,
            sheet_names.join(", "),
            export.page_names.join(", "),
            document.target.target_type,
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

/// Resolve every DSD sheet to one authoritative layout of the open drawing, in
/// DSD order. Every sheet must confirm the open document's `.dwg` path, carry
/// no named page setup, not request 3D DWF, and name one non-empty, non-model,
/// unique layout; anything else is a named refusal before any write.
fn resolve_dsd_sheets(
    drawing: &cad_db::DrawingDatabase,
    document: &cad_app::dsd::DsdDocument,
    current_dwg: &str,
) -> Result<Vec<LayoutId>, String> {
    if cad_app::dsd::dsd_3d_options_requested(document) {
        return Err(
            "publish.dsd.3ddwf_unsupported: the sheet-list publish options request 3D DWF, \
             which is not modeled; nothing was written"
                .into(),
        );
    }
    let layouts: Vec<&cad_db::Layout> = drawing.layouts().collect();
    let mut selected: Vec<LayoutId> = Vec::with_capacity(document.sheets.len());
    for sheet in &document.sheets {
        if cad_app::dsd::dsd_sheet_has_3ddwf(sheet) {
            return Err(format!(
                "publish.dsd.3ddwf_unsupported: sheet `{}` requests 3D DWF (`Has3DDWF`), which \
                 is not modeled; nothing was written",
                sheet.sheet_name
            ));
        }
        let Some(dwg) = cad_app::dsd::normalize_drawing_path(&sheet.dwg) else {
            return Err(format!(
                "publish.dsd.document_unconfirmed: sheet `{}` has a DWG path that cannot be \
                 compared reliably; nothing was written",
                sheet.sheet_name
            ));
        };
        if dwg != current_dwg {
            return Err(format!(
                "publish.dsd.foreign_dwg: sheet `{}` refers to a drawing that is not the open \
                 document; this build publishes only DSD sheets from the current drawing; \
                 nothing was written",
                sheet.sheet_name
            ));
        }
        if let Some(original) = &sheet.original_sheet_path {
            if !original.trim().is_empty() {
                match cad_app::dsd::normalize_drawing_path(original) {
                    Some(normalized) if normalized == current_dwg => {}
                    _ => {
                        return Err(format!(
                            "publish.dsd.document_unconfirmed: sheet `{}` has an \
                             OriginalSheetPath that does not confirm the open document; nothing \
                             was written",
                            sheet.sheet_name
                        ))
                    }
                }
            }
        }
        if !sheet.setup.trim().is_empty() {
            return Err(format!(
                "publish.dsd.setup_unsupported: sheet `{}` names page setup `{}`; named page \
                 setups are not applied by this subset, so use an empty Setup; nothing was \
                 written",
                sheet.sheet_name,
                sheet.setup.trim()
            ));
        }
        let name = sheet.layout.as_str();
        if name.eq_ignore_ascii_case("MODEL") {
            return Err(format!(
                "publish.dsd.model_space: sheet `{}` selects the reserved model row (`{name}`); \
                 model space is not a PDF page; nothing was written",
                sheet.sheet_name
            ));
        }
        let id = match layouts.iter().find(|layout| layout.name == name) {
            Some(layout) if layout.id == LayoutId(0) => {
                return Err(format!(
                    "publish.dsd.model_space: sheet `{}` selects the reserved model row; \
                     nothing was written",
                    sheet.sheet_name
                ))
            }
            Some(layout) => layout.id,
            None => {
                let matches: Vec<&&cad_db::Layout> = layouts
                    .iter()
                    .filter(|layout| layout.name.eq_ignore_ascii_case(name))
                    .collect();
                match matches.as_slice() {
                    [] => {
                        return Err(format!(
                            "publish.dsd.missing_layout: sheet `{}` names layout `{name}`, \
                             which this drawing does not have; nothing was written",
                            sheet.sheet_name
                        ))
                    }
                    [layout] => {
                        if layout.id == LayoutId(0) {
                            return Err(format!(
                                "publish.dsd.model_space: sheet `{}` selects the reserved model \
                                 row; nothing was written",
                                sheet.sheet_name
                            ));
                        }
                        layout.id
                    }
                    _ => {
                        return Err(format!(
                            "publish.dsd.ambiguous_layout: sheet `{}` names layout `{name}`, \
                             which matches more than one layout; use the exact spelling; nothing \
                             was written",
                            sheet.sheet_name
                        ))
                    }
                }
            }
        };
        if selected.contains(&id) {
            return Err(format!(
                "publish.dsd.duplicate_layout: sheet `{}` selects a layout that is already \
                 selected by an earlier sheet; each layout can appear once; nothing was written",
                sheet.sheet_name
            ));
        }
        let layout = layouts
            .iter()
            .find(|layout| layout.id == id)
            .expect("the resolved layout id came from this drawing's layout table");
        if drawing.layout_entities(id).is_empty() && layout.viewports.is_empty() {
            return Err(format!(
                "publish.dsd.empty_layout: layout `{}` (sheet `{}`) has no paper entity and no \
                 viewport, so it has no page to publish; nothing was written",
                layout.name, sheet.sheet_name
            ));
        }
        selected.push(id);
    }
    Ok(selected)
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
