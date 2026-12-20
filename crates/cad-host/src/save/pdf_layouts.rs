//! Multi-page PDF export for `EXPORTPDF <path.pdf>`.
//!
//! This is the host-owned **bytes** half of the command: it renders every
//! non-empty paper-space layout of the active drawing through the same vector
//! collector, page planner and PDF writer `PLOT` uses (one page per layout, in
//! the database's layout order), and returns the bytes plus enough report data
//! for the session to put an honest status line on screen. The session owns
//! the typed argument grammar and the file write, through
//! `HostResources::write_named_file`; this module never touches the filesystem
//! and never modifies the drawing.
//!
//! ## Which layouts become pages
//!
//! * The reserved synthetic model row (`LayoutId(0)`) is **never** a page.
//!   Model-space geometry reaches a page only through a paper layout's
//!   viewports, exactly like a single-layout plot.
//! * A paper layout is **non-empty** when it has at least one paper-space
//!   entity or at least one viewport. A layout with neither is skipped and
//!   named in [`PdfLayoutsExport::skipped_empty`] rather than silently dropped
//!   or written as a surprise blank page.
//! * Every selected layout uses its own `PLOTSETTINGS` record: paper width and
//!   height, margins, rotation and scale all feed `plan_plot_for_record`, so a
//!   rotated or differently-sized sheet gets its own `/MediaBox` and geometry.
//! * The PDF `Include layer information` preference
//!   (`ui.export.pdfIncludeLayers`) applies to every page of the export, just
//!   as it applies to a single PDF `PLOT`.
//!
//! The renderer is pure CPU (no GPU device, window or surface). A drawing with
//! no non-empty paper layout returns an empty selection with the skipped list;
//! the session turns that into `exportpdf.no_layout` before any write.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_domain::LayoutId;

/// What `HostCore::export_pdf_layouts` produced: one multi-page PDF and its
/// report data.
pub struct PdfLayoutsExport {
    /// The complete PDF bytes. Empty exactly when [`Self::page_names`] is empty
    /// (no non-empty paper-space layout exists), never a zero-page PDF.
    pub bytes: Vec<u8>,
    /// Display names of the exported layouts, in page order (one name per page).
    pub page_names: Vec<String>,
    /// Display names of paper layouts skipped because they had no paper entity
    /// and no viewport, in database order.
    pub skipped_empty: Vec<String>,
    /// Vector diagnostics reported across every page (items the path model
    /// could not represent, e.g. unshaped text or images). Non-zero means the
    /// export is partial and the status line says so.
    pub dropped: usize,
}

impl HostCore {
    /// Render every non-empty paper-space layout of the active drawing to one
    /// multi-page PDF. Pure CPU and read-only: no drawing revision, history
    /// entry, file write or picker.
    pub fn export_pdf_layouts(&self) -> CadResult<PdfLayoutsExport> {
        let database = {
            let controller = self.controller.borrow();
            controller
                .drawing()
                .ok_or_else(|| CadError::InvalidInput(self.message("plot.no_document", &[])))?
                .clone()
        };
        let mut selected: Vec<(LayoutId, String)> = Vec::new();
        let mut skipped_empty: Vec<String> = Vec::new();
        for layout in database.layouts() {
            // The reserved synthetic model row is not a sheet. A paper layout
            // always has a non-zero id.
            if layout.id == LayoutId(0) {
                continue;
            }
            let empty =
                database.layout_entities(layout.id).is_empty() && layout.viewports.is_empty();
            if empty {
                skipped_empty.push(layout.name.clone());
            } else {
                selected.push((layout.id, layout.name.clone()));
            }
        }
        if selected.is_empty() {
            return Ok(PdfLayoutsExport {
                bytes: Vec::new(),
                page_names: Vec::new(),
                skipped_empty,
                dropped: 0,
            });
        }
        let registry = cad_representation::ProviderRegistry::with_default_provider();
        let context = self.plot_context()?;
        let include_layers = self.pdf_include_layers();
        let viewport_layer_overrides = self.vplayer_overrides_mode();
        let target = cad_representation::PlotTarget::Dpi(96.0);
        let mut documents = Vec::with_capacity(selected.len());
        let mut dropped = 0usize;
        for (layout, _name) in &selected {
            let record = database.plot_settings_for(*layout);
            let page = cad_representation::plan_plot_for_record(&record, target)?;
            let representation =
                cad_representation::build_paper_space_plot_with_viewport_overrides(
                    &registry,
                    &database,
                    *layout,
                    &context,
                    &|entity| cad_representation::entity_effectively_visible(&database, entity),
                    viewport_layer_overrides,
                )?;
            let document = if include_layers {
                cad_representation::build_vector_document_with_layers(
                    &representation,
                    &page,
                    &database,
                )?
            } else {
                cad_representation::build_vector_document(&representation, &page)?
            };
            dropped += document.diagnostics.len();
            documents.push(document);
        }
        let bytes = cad_representation::render_pdf_pages(&documents)?;
        Ok(PdfLayoutsExport {
            bytes,
            page_names: selected.into_iter().map(|(_layout, name)| name).collect(),
            skipped_empty,
            dropped,
        })
    }
}
