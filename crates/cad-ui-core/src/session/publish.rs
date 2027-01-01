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
//! * `publish.page_budget` - more than
//!   [`cad_host::save::MAX_PDF_LAYOUT_PAGES`] (64) pages were selected or would
//!   be published; the refusal happens before the host plans or renders any
//!   page and before the write. The batch is bounded **synchronous** work on
//!   the session thread (like `EXPORTPDF`/`PLOT`; there is no worker, progress
//!   channel or cancellation) and is never silently truncated;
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
//! The command-line `-PUBLISH` spelling, `AUTOPUBLISH` and the other Wave 6
//! refusals keep their existing names in `cad-app`/`cad-ui-core` and are not
//! weakened by this subset. Bare `PUBLISH` in the host dispatch is a read-only
//! report (`publish.needs_payload`, no file write); the chrome's bare command
//! opens the Publish Sheets dialog, which submits the typed
//! `PUBLISH PDF <path.pdf> [layout...]` line through the same command funnel.

use std::path::Path;

use cad_app::{CommandId, ExtendedCommandId};
use cad_domain::LayoutId;
use cad_platform::NamedFileError;

use super::diagnostics::cad_error_text;
use super::CadSession;
include!("publish_arguments.rs");
include!("publish_argument.rs");
