//! The named page-setup library read: the bounded drawing-level library.
//!
//! Host content only: the projection walks the session's bounded
//! [`cad_app::PageSetupLibrary`] store and never mutates it. The library is
//! persisted with the drawing (`document.json` → `variables.page_setups`), so an
//! opened archive lists the page setups it saved; the read itself writes
//! nothing. The store exists even with no drawing open, so no document is an
//! empty list with the real cap (`32`), never an error; a carrier with no seam
//! still answers the kind's own refusal at the wire layer.
//!
//! Every field is real stored data: the paper name/dimensions, the margins, the
//! custom scale, the rotation, the plot area and the paper unit come from what
//! the page setup itself carries, never from the active layout.

use super::HostCore;

/// Largest source archive the page-setup import will read and decode.
///
/// The platform read hands over the complete file bytes (native hosts use their
/// own file reader, not the 1 MiB `read_named_file` limit); this bound is
/// applied **before** the archive decode, so a mistyped huge file is refused
/// (`psetupin.source_too_large`) without running the decoder on it.
pub const PAGE_SETUP_IMPORT_MAX_BYTES: u64 = 128 * 1024 * 1024;

/// Maximum accepted source path length, in bytes.
pub const PAGE_SETUP_IMPORT_PATH_MAX_BYTES: usize = 4096;

/// One stored named page setup the Page Setup Manager and the Plot dialog list.
#[derive(Debug, Clone, PartialEq)]
pub struct PageSetupSummary {
    /// Stored name, trimmed.
    pub name: String,
    /// Paper-size name exactly as stored (a printed name may contain spaces).
    pub paper_size_name: String,
    /// Physical paper width in `paper_units`.
    pub paper_width: f64,
    /// Physical paper height in `paper_units`.
    pub paper_height: f64,
    /// Unprintable margins, in the paper's own units.
    pub margin_left: f64,
    pub margin_bottom: f64,
    pub margin_right: f64,
    pub margin_top: f64,
    /// Rotation as one of the four quarter turns in degrees.
    pub rotation: i16,
    /// Custom scale numerator.
    pub scale_numerator: f64,
    /// Custom scale denominator.
    pub scale_denominator: f64,
    /// Plot-area token (`layout`, `extents`, `limits`, `view`, `window`,
    /// `display`).
    pub plot_type: String,
    /// Paper-unit token (`mm`, `in`, `px`).
    pub paper_units: String,
    /// Captured read-only plot device name, when the named row carries one.
    pub device_name: Option<String>,
    /// Captured read-only plot style sheet name, when the named row carries one.
    pub plot_style_sheet: Option<String>,
}

/// One layout→named-page-setup binding stored on the layout's plot row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageSetupBinding {
    /// Layout display name.
    pub layout: String,
    /// Named page setup the layout is bound to.
    pub page_setup: String,
}

/// The stored named page setups plus the store's fixed cap.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PageSetupList {
    /// Entries in save order (oldest first).
    pub setups: Vec<PageSetupSummary>,
    /// The maximum number of entries the store retains.
    pub cap: u32,
    /// The last cross-drawing import/listing state, when the host has run one.
    /// `None` on a fresh session so the existing read's wire shape is unchanged.
    pub import: Option<PageSetupImportStatus>,
    /// Layout→named-setup bindings of the open drawing, in `LayoutId` order.
    /// Empty for a document with no binding (or no document).
    pub bindings: Vec<PageSetupBinding>,
}

/// The source archive whose named page setups were last listed/imported.
#[derive(Debug, Clone, PartialEq)]
pub struct PageSetupImportSource {
    pub path: String,
    pub setups: Vec<PageSetupSummary>,
}

/// The cross-drawing page-setup import state the Manager polls.
///
/// Every field is real host state: `active` is a read/decode in flight,
/// `error` is the stable refusal text of the last attempt, `imported` /
/// `redefined` are the names a completed import actually wrote, and
/// `source_path`/`setups` are the most recently decoded source library.
#[derive(Debug, Clone, PartialEq)]
pub struct PageSetupImportStatus {
    pub active: bool,
    /// Monotonic counter incremented when a request is admitted and when it
    /// settles, so the UI can correlate its poll with the request it sent.
    pub revision: u64,
    pub source_path: Option<String>,
    pub setups: Vec<PageSetupSummary>,
    pub error: Option<String>,
    pub imported: Vec<String>,
    pub redefined: Vec<String>,
    /// Whether the last settled operation was a successful import.
    pub applied: bool,
}

impl HostCore {
    /// The session's named page-setup library and the store cap.
    ///
    /// The library is session state and exists even before a drawing is opened:
    /// no document answers an empty list with the real cap, never an error.
    pub fn page_setups(&self) -> PageSetupList {
        let controller = self.controller.borrow();
        let store = &controller.session.page_setups;
        let bindings = controller
            .drawing()
            .map(|drawing| page_setup_bindings(drawing.as_ref()))
            .unwrap_or_default();
        PageSetupList {
            setups: store.setups().map(page_setup_summary).collect(),
            cap: store.cap() as u32,
            import: self.page_setup_import_status(),
            bindings,
        }
    }
}

/// Project the open drawing's layout→named-setup bindings in `LayoutId` order.
pub(crate) fn page_setup_bindings(drawing: &cad_db::DrawingDatabase) -> Vec<PageSetupBinding> {
    drawing
        .layouts()
        .filter_map(|layout| {
            drawing
                .plot_settings(layout.id)
                .and_then(|record| record.page_setup_name.as_deref())
                .map(|page_setup| PageSetupBinding {
                    layout: layout.name.clone(),
                    page_setup: page_setup.to_string(),
                })
        })
        .collect()
}

/// Project one stored setup onto the shared listing shape.
pub(crate) fn page_setup_summary(setup: &cad_db::NamedPageSetup) -> PageSetupSummary {
    PageSetupSummary {
        name: setup.name.clone(),
        paper_size_name: setup.paper_size_name.clone(),
        paper_width: setup.paper_width,
        paper_height: setup.paper_height,
        margin_left: setup.margins.left,
        margin_bottom: setup.margins.bottom,
        margin_right: setup.margins.right,
        margin_top: setup.margins.top,
        rotation: setup.rotation.to_degrees() as i16,
        scale_numerator: setup.scale_numerator,
        scale_denominator: setup.scale_denominator,
        plot_type: cad_db::plot_type_token(setup.plot_type).to_string(),
        paper_units: cad_db::paper_units_token(setup.paper_units).to_string(),
        device_name: setup.device_name.clone(),
        plot_style_sheet: setup.plot_style_sheet.clone(),
    }
}
